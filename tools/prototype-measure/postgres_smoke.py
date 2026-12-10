"""Qualified development smoke on hardened adapter (cabf6c7); not measurement."""
import argparse
import json
import os
from pathlib import Path
import selectors
import signal
import shutil
import resource
import subprocess
import sys
import time
from registry import scenario, schedule, receivers, digest, load
from clock import Exchange, calibrate
from accounting import Observation, summarize as measured_summary, lifecycle_counts, fanout
from scanner import Inventory, Artifact, scan
from resources import snapshot, Sampler
from postgres_schema import sanitize, validate_block
from receipts import write_receipt, edge_exited, process_identity
from diagnostics import HostError, error_category

ROOT = Path(__file__).resolve().parents[2]


class Host:
    def __init__(self, binary, output, backend="postgres"):
        self.binary, self.output = binary, Path(output)
        if backend not in ("postgres","reference"):
            raise ValueError("backend vocabulary")
        self.backend=backend
        self.proc = self.info = self.errors = None
        self.canary = None
        self.expiry_end = None
        self.closed=False
        self.failed=False
        self.block_index=0
        self.event_budget=0
        self.reply_limit=262144
        self.edge_pid=None
        self.reply_buffer=bytearray()

    def __enter__(self):
        resource.setrlimit(resource.RLIMIT_CORE,(0,0))
        # Public cluster helper owns exact qualified engine build/config checks.
        sys.path.insert(0, str(ROOT/'relay/postgres'))
        import cluster
        self.cluster = cluster
        if self.backend=='postgres':
            self.info = cluster.start()
            arguments=[self.info['socket'],str(self.info['port']),'relay_maintenance']
        else:
            arguments=['-', '0', '-']
        try:
            if self.info:
                write_receipt(self.output/'owned-cluster.json',self.info)
            self.errors = (self.output/'host.console').open('wb')
            self.proc = subprocess.Popen([str(self.binary)]+arguments+[self.backend],
                                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors, start_new_session=True, bufsize=0)
            self.identity=process_identity(self.proc.pid)
            self.record_host()
            ready=self.startup()
            if (set(ready)!={'ready','edge_pid'} or ready['ready'] is not True or
                    type(ready['edge_pid']) is not int or ready['edge_pid']!=self.edge_pid):
                raise ValueError('host startup')
            self.edge_pid=ready['edge_pid']
            self.record_host()
            return self
        except BaseException as error:
            try:
                self.__exit__(None, None, None)
            except BaseException as cleanup_error:
                category=error_category(cleanup_error)
                error.cleanup_error_class=category
                try:
                    (self.output/'startup-cleanup.json').write_text(json.dumps({'error_class':category})+'\n')
                except OSError:
                    pass
                raise error from None
            raise

    def record_host(self):
        write_receipt(self.output/'owned-host.json',dict(client_pid=self.proc.pid,
                      edge_pid=self.edge_pid or 0,identity=self.identity))

    def startup(self):
        # Four senders + eight receivers, plus public fixture and edge setup.
        # Bound each independent initialization's inactivity, rather than charging
        # all 14 operations to one transport-response deadline under CPU load.
        for step in range(1,15):
            (self.output/'startup.json').write_text(json.dumps({'waiting_step':step})+'\n')
            row=self.reply(45)
            expected={'startup_step','edge_pid'} if step==2 else {'startup_step'}
            if set(row)!=expected or type(row['startup_step']) is not int or row['startup_step']!=step:
                raise ValueError('startup progress')
            if step==2:
                if type(row['edge_pid']) is not int or row['edge_pid']<=0:
                    raise ValueError('startup edge')
                self.edge_pid=row['edge_pid']
                self.record_host()
        (self.output/'startup.json').write_text(json.dumps({'waiting_step':15})+'\n')
        row=self.reply(45)
        (self.output/'startup.json').write_text(json.dumps({'waiting_step':None})+'\n')
        return row

    def reply(self, timeout=5):
        deadline=time.monotonic()+timeout
        while True:
            end=self.reply_buffer.find(b'\n')
            if end>=0:
                line=bytes(self.reply_buffer[:end+1])
                del self.reply_buffer[:end+1]
                if len(line)>=self.reply_limit:
                    raise HostError('host-frame-bound')
                try:
                    return json.loads(line)
                except ValueError:
                    raise HostError('host-json') from None
            if len(self.reply_buffer)>=self.reply_limit:
                raise HostError('host-frame-bound')
            if time.monotonic()>=deadline:
                raise TimeoutError('host response')
            with selectors.DefaultSelector() as ready:
                ready.register(self.proc.stdout, selectors.EVENT_READ)
                if not ready.select(max(0,deadline-time.monotonic())):
                    raise TimeoutError('host response')
            chunk=os.read(self.proc.stdout.fileno(),min(65536,self.reply_limit-len(self.reply_buffer)))
            if not chunk:
                raise HostError('host-eof')
            self.reply_buffer.extend(chunk)

    def command(self, line, timeout=5):
        if len(line)>64 or not line.split() or line.split()[0] not in {
                'limits','clock','counts','events','send','activate','reconnect','pause','resume','restart','metrics','expire','stop'}:
            raise ValueError('control vocabulary')
        ok=False
        category=None
        try:
            self.proc.stdin.write(line.encode()+b'\n')
            self.proc.stdin.flush()
            result=self.reply(timeout)
            if line=='expire' and result=={'injected_expiry_empty':True} and self.expiry_end is None:
                self.expiry_end=time.monotonic()
            ok=True
            return result
        except (OSError,ValueError,TimeoutError) as error:
            category=error_category(error)
            raise
        finally:
            with (self.output/'commands.jsonl').open('a') as log:
                row=dict(operation=line.split()[0],ok=ok)
                if category is not None:
                    row['error_class']=category
                log.write(json.dumps(row)+'\n')

    def configure(self, cell, duration):
        # Budget every scheduled send, including unknown admissions; receiver buffers
        # are drained each block, but late prior-block events may still arrive.
        self.event_budget += len(schedule(cell,duration))
        self.reply_limit = max(262144, 1024 + 12*self.event_budget*64)
        if self.command('limits %d'%max(1,self.event_budget)) != {'configured':True}:
            raise ValueError('scenario capacity refused')

    def calibration(self):
        result=[]
        for _ in range(load()['clock']['exchanges']):
            t0=time.monotonic_ns()/1e6
            r=self.command('clock')
            t3=time.monotonic_ns()/1e6
            result.append(Exchange(t0,r['t1_us']/1000,r['t2_us']/1000,t3))
        return result

    def canary_scan(self, phase):
        if self.canary is None:
            raise ValueError('missing positive canary')
        # Scan the entire owned cluster including data, WAL, logs and temp files.
        # Category attribution, swap and engine-association disposition are open.
        # Never advertise this deliberately incomplete inventory as a residual pass.
        inventory=Inventory('postgres',(Artifact('data',Path(self.info['folder'])),),
                            frozenset(),False,False,False)
        # META-042 C4a: the permanent slot pool adds about 16,000 relation files to the owned cluster.
        return scan(inventory,{'expired':self.canary},phase,max_files=50000)

    def resources(self):
        start=time.monotonic()
        parent_check=subprocess.run(['ps','-p',str(self.edge_pid),'-o','ppid='],capture_output=True,timeout=3,check=True)
        if int(parent_check.stdout)!=self.proc.pid:
            raise ValueError('edge process ownership lost')
        groups={'client':[self.proc.pid],'edge':[self.edge_pid],'engine':[]}
        roots=[]
        if self.backend=='postgres':
            parent=int((Path(self.info['folder'])/'data/postmaster.pid').read_text().splitlines()[0])
            children=subprocess.run(['pgrep','-P',str(parent)],capture_output=True,timeout=3,check=True)
            groups['engine']=[parent]+[int(v) for v in children.stdout.split()]
            roots=[self.info['folder']]
        pids=[p for group in groups.values() for p in group]
        result=snapshot(pids,roots,groups)
        result['sampling_overhead_ms']=(time.monotonic()-start)*1000
        return result

    def __exit__(self, *_):
        try:
            if self.proc:
                try:
                    if self.proc.returncode is None and not edge_exited(self.proc.pid, timeout=0):
                        self.closed=self.command('stop',40)=={'listener_closed':True}
                    # Observe exit without wait/poll: the unreaped leader reserves
                    # its pid/pgid until the owned edge group has been swept.
                    if self.proc.returncode is None and not edge_exited(self.proc.pid, timeout=5):
                        raise TimeoutError('host exit')
                finally:
                    if self.proc.returncode is None:
                        try:
                            os.killpg(self.proc.pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                        except PermissionError as denied:
                            try:
                                self.proc.wait(timeout=5)
                            except subprocess.TimeoutExpired:
                                raise denied from None
                        self.proc.wait(timeout=5)
                    # Retire ownership immediately after reap, before edge/cluster cleanup.
                    (self.output/'owned-host.json').unlink(missing_ok=True)
                    self.proc.stdin.close()
                    self.proc.stdout.close()
                if self.proc.returncode:
                    raise HostError('host-exit')
        finally:
            if self.errors:
                self.errors.close()
            exited=edge_exited(self.edge_pid)
            write_receipt(self.output/'host-cleanup.json',{'edge_exited':exited})
            if self.info:
                self.cluster.stop(self.info['folder'])
                folder=Path(self.info['folder'])
                receipt=json.loads((folder/'refused.json').read_text())
                Path(self.info['socket']).rmdir()
                shutil.rmtree(folder)
                receipt.update(folder=str(folder),socket=self.info['socket'],
                               folder_removed=not folder.exists(),
                               socket_removed=not Path(self.info['socket']).exists(),edge_exited=exited)
                write_receipt(self.output/'cluster-cleanup.json',receipt)
            if not exited:
                raise ValueError('edge process did not exit')


def summarize(rows, deadline_ms):
    counts=measured_summary(rows,deadline_ms)
    counts['duplicates']=counts['conflicts']=None  # Next ignores these outcomes.
    return counts


def drain_deadline(cell, now):
    # A full declared delivery window after resume/last send. Earlier arrivals
    # beyond each message's own deadline remain distinct as late, never on-time.
    return now + cell['deadline_s']


ROUTES = {'A-B': 1, 'B-A': 2, 'M-Y': 3, 'X-P': 4}


def receiver_slot(route, receiver):
    if route == 1:
        slots = {'B': 0, 'W': 1}
    elif route == 2:
        slots = {'A': 0}
    else:
        slots = {'A': 0, 'B': 1, 'W': 2}
    return (route - 1) * 3 + slots[receiver]


def observation_rows(transient, events, cell, calibration):
    rows=[]
    submit=[]
    for ordinal,kind,bucket,direction,route,result,sent in transient:
        submit.append(result['submit_us']/1000)
        for receiver in receivers(direction,cell):
            event=dict(events.get(receiver_slot(route, receiver),[])).get(result['seq'])
            processed=result['admitted'] is True and event is not None
            latency=calibration.latency(sent,event/1000) if processed else None
            rows.append(Observation(ordinal,kind,bucket,direction,receiver,result['attempted'],result['admitted'],True,
                                    latency,processed=processed,answer=result.get('answer','unspecified')))
    return rows,submit


def send_schedule(host,cell,duration,start):
    transient=[]
    expected = [0]*12
    admitted = attempted = 0
    pacing=[]
    for due, ordinal, kind, bucket, direction in schedule(cell, duration):
        time.sleep(max(0, start+due/1e9-time.monotonic()))
        route = ROUTES[direction]
        sent_ms=time.monotonic_ns()/1e6
        pacing.append(max(0,sent_ms-start*1000-due/1e6))
        attempted_this=not host.failed
        result=dict(admitted=None,seq=0,submit_us=0)
        if attempted_this:
            try:
                result=host.command('send %d %d' % (route,bucket))
            except (OSError,ValueError,TimeoutError):
                host.failed=True
        result['attempted']=attempted_this
        if result['admitted']:
            host.canary=host.canary or bytes.fromhex(result['canary'])
        transient.append((ordinal,kind,bucket,direction,route,result,sent_ms))
        attempted += int(attempted_this)
        admitted += int(result['admitted'] is True)
        for receiver in receivers(direction, cell):
            expected[receiver_slot(route, receiver)] += int(result['admitted'] is True)
    return transient,expected,attempted,admitted,pacing


def pending_sequences(transient, cell):
    pending=set()
    for _,_,_,direction,route,result,_ in transient:
        if result['admitted'] is not True:
            continue
        for receiver in receivers(direction,cell):
            pending.add((receiver_slot(route, receiver),result['seq']))
    return pending


def block(host, cell_id, duration=2, before_drain=None, retain_rows=False, cell_override=None):
    cell = cell_override or scenario(cell_id)
    try:
        host.configure(cell,duration)
        for direction in cell['directions']:
            route=ROUTES[direction]
            host.command('activate %d'%route)
        pre=host.calibration()
        before=host.command('counts')['committed']
    except (OSError,ValueError,TimeoutError):
        host.failed=True
        pre,before=[],[0]*12
    start = time.monotonic()
    transient,expected,attempted,admitted,pacing=send_schedule(host,cell,duration,start)
    if before_drain is not None and not host.failed:
        before_drain()
    deadline = drain_deadline(cell, time.monotonic())
    completed=[0]*12
    events={}
    pending=pending_sequences(transient,cell)
    post=[]
    while not host.failed:
        try:
            now=host.command('counts')['committed']
            completed=[a-b for a,b in zip(now,before)]
            for slot,batch in host.command('events')['events']:
                events.setdefault(slot,[]).extend(batch)
                pending.difference_update((slot,seq) for seq,_ in batch)
            if not pending or time.monotonic()>=deadline:
                break
            time.sleep(.02)
        except (OSError,ValueError,TimeoutError):
            host.failed=True
    elapsed_ms=(time.monotonic()-start)*1000
    if not host.failed:
        try:
            post=host.calibration()
            for slot,batch in host.command('events')['events']:
                events.setdefault(slot,[]).extend(batch)
        except (OSError,ValueError,TimeoutError):
            host.failed=True
    calibration=calibrate(pre,post,elapsed_ms)
    rows,submit=observation_rows(transient,events,cell,calibration)
    groups=[]
    for key in sorted({(r.kind,r.bucket,r.direction,r.receiver) for r in rows}):
        group=[r for r in rows if (r.kind,r.bucket,r.direction,r.receiver)==key]
        groups.append(dict(kind=key[0],bucket=key[1],direction=key[2],receiver=key[3],
                           counts=summarize(group,cell['deadline_s']*1000)))
    fanout_counts=fanout(rows,cell['receivers'],cell['deadline_s']*1000) if cell['family']=='stream' else None
    report=dict(groups=groups,fanout=fanout_counts,duration_s=duration,pacing_lag_sum_ms=sum(pacing),pacing_lag_max_ms=max(pacing,default=0),failure='transport' if host.failed else 'none',scenario=cell_id,scheduled=len(schedule(cell,duration)),attempted=attempted,
                admitted=admitted,expected=expected,completed=completed,
                clock_valid=calibration.valid,clock_error_ms=calibration.error_ms,
                counts=summarize(rows,cell['deadline_s']*1000),
                submit_total_ms=sum(submit),submit_n=len(submit),
                delivery_complete=not host.failed and all(r.processed for r in rows if r.admitted is True))
    validate_block(report,cell_id)
    host.block_index+=1
    (host.output/('block-%03d.json'%host.block_index)).write_text(json.dumps(report,allow_nan=False)+'\n')
    return (report,rows) if retain_rows else report


def lifecycle_smoke(host, cell_id, state=None, repeat=0):
    """Mac simulations only: preserve stores; never attest a mobile OS state."""
    from dataclasses import replace
    cell=dict(scenario(cell_id),duration_s=2)
    if cell['family']=='background':
        cell['rates']={'ordinary':1}  # explicitly accelerated smoke, not registry rate
    elif cell['family']=='stop-restart' and state not in cell['states']:
        raise ValueError('invalid restart state')
    host.command('pause',40)
    paused=host.command('counts')
    def resume():
        if host.command('counts') != paused:
            raise ValueError('paused client processed messages')
        host.command('restart' if state in ('os-death','force-stop') else 'resume',40)
    result,rows=block(host,cell_id,before_drain=resume,retain_rows=True,cell_override=cell)
    if cell['family']=='background':
        states={r:load()['background_states'][r][repeat] for r in cell['receivers']}
        observations=[replace(r,phase='pre-resume',state=states[r.receiver],processed=False,latency_ms=None)
                      for r in rows]
        observations += [replace(r,phase='post-resume',state=states[r.receiver]) for r in rows]
    else:
        observations=[replace(r,phase='post-resume',state=state or 'outage') for r in rows]
    records=[dict(scenario=cell_id,repeat=repeat,simulation=True,duration_s=2,rate_hz=1,
                  clock_valid=result['clock_valid'],clock_error_ms=result['clock_error_ms'],**row)
             for row in lifecycle_counts(observations,cell,repeat,state)]
    for record in records:
        record['counts']['duplicates']=record['counts']['conflicts']=None
    return result,records


def run(binary, output, backend="postgres"):
    output.mkdir(parents=True, exist_ok=True)
    with Host(binary, output, backend) as host:
        with Sampler(host.resources) as sampler:
            resource_before=host.resources()
            ordinary = block(host, 'ordinary-baseline')
            stream = block(host, 'stream-normal')
            reconnect = host.command('reconnect', 40)
            after = block(host, 'ordinary-baseline')
            outage,lifecycle=lifecycle_smoke(host,'reconnect')
            restart=None
            for state in scenario('stop-restart')['states']:
                cell_result,records=lifecycle_smoke(host,'stop-restart',state)
                lifecycle.extend(records)
                if state=='os-death':
                    restart=cell_result
            _,records=lifecycle_smoke(host,'background-60')
            lifecycle.extend(records)
            counters=host.command('metrics')
            admission_scan=host.canary_scan('post-admission') if backend=='postgres' else None
            if admission_scan is not None and not admission_scan['hits']:
                raise ValueError('real-engine positive control absent')
            expiry=host.command('expire',35)
            expiry_scan=host.canary_scan('post-expiry') if backend=='postgres' else None
            resource_after=host.resources()
    report = dict(schema=1,mode='smoke',adapter=backend,registry_sha384=digest(),listener_closed=host.closed,
                  qualification='hardened-cabf6c7-development-smoke' if backend=='postgres' else 'reference-selfcheck',ordinary=ordinary,stream=stream,
                  reconnect_requested=reconnect['reconnected'],after_reconnect=after,
                  injected_expiry_empty=expiry['injected_expiry_empty'],
                  lifecycle=lifecycle,outage=outage,restart=restart,counters=counters,resources_periodic=sampler.summary(),
                  admission_scan=admission_scan,expiry_scan=expiry_scan,
                  resources_before=resource_before,resources_after=resource_after,
                  unavailable=['render','energy','tls-wire-bytes','physical-expiry-deadline',
                               'category-scan-attribution','association-qualification'])
    report=sanitize(report)
    (output/'smoke.json').write_text(json.dumps(report,indent=2)+'\n')
    lifecycle_ok=all(r['clock_valid'] and r['counts']['admitted']==r['counts']['scheduled'] and
                     (r['phase']=='pre-resume' or r['counts']['on_time']==r['counts']['eligible'])
                     for r in lifecycle)
    if not lifecycle_ok or not all(r['delivery_complete'] and r['clock_valid'] and r['admitted']==r['scheduled'] for r in (ordinary,stream,after,outage,restart)):
        raise ValueError('incomplete smoke')


if __name__ == '__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    p.add_argument('--backend',choices=['postgres','reference'],default='postgres')
    args=p.parse_args()
    try:
        run(args.binary.resolve(),args.output.resolve(),args.backend)
    except Exception as error:
        from diagnostics import failure_summary
        category=error_category(error)
        args.output.mkdir(parents=True,exist_ok=True)
        (args.output/'failure.json').write_text(json.dumps({'error_class':category})+'\n')
        print('smoke-diagnostic '+json.dumps(failure_summary(args.output),sort_keys=True),file=sys.stderr)
        sys.exit(1)
