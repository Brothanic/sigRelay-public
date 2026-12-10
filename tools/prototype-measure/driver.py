"""Shortened ordinary and stream reference smokes. No device or engine claims."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import socket
import subprocess
import time

from accounting import Observation, summarize
from clock import Exchange, calibrate
from registry import scenario, schedule, digest, load
from sanitize import sanitize


class ReferenceDriver:
    """Observation seam for synthetic and adapter-backed measurement drivers.

    NativeHost handles the protocol. This socket transports workload control and
    numerical observations only. It is not a TLS/relay socket.
    """
    def __init__(self, binary):
        self.binary = str(Path(binary).resolve())
        self.closed = False
        self.proc = self.conn = self.file = self.server = self.address = None

    def __enter__(self):
        try:
            self.server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            self.server.bind(('127.0.0.1', 0))
            self.address = self.server.getsockname()
            self.server.listen(1)
            self.server.settimeout(5)
            self.proc = subprocess.Popen([self.binary, '--reference-measure', str(self.address[1])],
                                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            self.conn, _ = self.server.accept()
            self.conn.settimeout(5)
            self.file = self.conn.makefile('rb')
            return self
        except BaseException:
            self.__exit__(None, None, None)
            raise

    def calibration(self, management_path='unshaped-management'):
        cfg = load()['clock']
        if management_path != cfg['path'] or management_path != 'unshaped-management':
            raise ValueError('calibration requires unshaped management path')
        exchanges = []
        for _ in range(cfg['exchanges']):
            t0 = time.monotonic_ns()/1e6
            self.conn.sendall(b'clock\n')
            data = self.file.readline(256)
            t3 = time.monotonic_ns()/1e6
            if not data.endswith(b'\n') or len(data) >= 256:
                raise ValueError('invalid calibration reply')
            row = json.loads(data)
            if (set(row) != {'t1_us','t2_us'} or
                    any(type(v) is not int or not 0 <= v <= 30000000 for v in row.values())):
                raise ValueError('invalid calibration reply')
            exchanges.append(Exchange(t0,row['t1_us']/1000,row['t2_us']/1000,t3))
        return exchanges

    def sample(self, ordinal, bucket):
        self.conn.sendall(('sample %d %d\n' % (ordinal, bucket)).encode())
        data = self.file.readline(512)
        if not data.endswith(b'\n') or len(data) >= 512:
            raise ValueError('invalid driver response')
        row = json.loads(data)
        if (set(row) != {'ordinal','admitted','processed','admission_us','completed_us'} or
                row['ordinal'] != ordinal or type(row['admitted']) is not bool or
                type(row['processed']) is not bool or
                any(type(row[k]) is not int or not 0 <= row[k] <= 30000000
                    for k in ('admission_us','completed_us')) or
                row['completed_us'] < row['admission_us'] or
                (row['processed'] and not row['admitted'])):
            raise ValueError('invalid driver response')
        return row

    def __exit__(self, *_):
        if self.conn:
            try:
                self.conn.sendall(b'stop\n')
            except OSError:
                pass
        if self.file:
            try:
                self.file.close()
            except OSError:
                pass
        if self.conn:
            self.conn.close()
        if self.server:
            self.server.close()
        if self.proc:
            try:
                self.proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                try:
                    self.proc.kill()
                except PermissionError as denied:
                    try:
                        self.proc.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        raise denied from None
                self.proc.wait(timeout=5)
        # A failed connection attempt is a closure receipt; port is never retained.
        if self.address:
            with socket.socket() as probe:
                probe.settimeout(.5)
                self.closed = probe.connect_ex(self.address) != 0


def smoke(binary, cell_id, duration_s=2):
    cell = scenario(cell_id)
    if cell['family'] not in ('ordinary','stream') or not 0 < duration_s <= 5:
        raise ValueError('smoke scope only')
    workload = schedule(cell, duration_s)
    rows, groups = [], defaultdict(list)
    failure = 'none'
    driver = ReferenceDriver(binary)
    with driver:
        before = driver.calibration()
        start = time.monotonic_ns()
        for due, ordinal, kind, bucket, direction in workload:
            wait = (start+due-time.monotonic_ns())/1e9
            if wait > 0:
                time.sleep(wait)
            if failure == 'none':
                try:
                    result = driver.sample(ordinal, bucket)
                    latency = (time.monotonic_ns()-start-due)/1e6 if result['processed'] else None
                    row = Observation(ordinal,kind,bucket,direction,'R',True,result['admitted'],True,
                                      latency,processed=result['processed'])
                    if not result['processed']:
                        failure = 'native'
                except (OSError,ValueError):
                    failure = 'transport'
                    row = Observation(ordinal,kind,bucket,direction,'R',True,None,True)
            else:
                row = Observation(ordinal,kind,bucket,direction,'R',False,None,True)
            rows.append(row)
            groups[(kind,bucket,direction,'R')].append(row)
        wait = (start+round(duration_s*1e9)-time.monotonic_ns())/1e9
        if wait > 0:
            time.sleep(wait)
        elapsed = (time.monotonic_ns()-start)/1e9
        try:
            after = driver.calibration() if failure == 'none' else []
        except (OSError,ValueError):
            after = []
            failure = 'transport'
    if driver.proc.returncode != 0 or not driver.closed:
        failure = 'closure' if failure == 'none' else failure
    clock = calibrate(before,after,max(1,elapsed*1000))
    report = dict(schema=1,failure=failure,mode='smoke',adapter='reference',scenario=cell_id,registry_sha384=digest(),
                  duration_s=elapsed,receiver_count=1,clock_valid=clock.valid,clock_error_ms=clock.error_ms,
                  counts=summarize(rows,cell['deadline_s']*1000),
                  groups=[dict(kind=k,bucket=b,direction=d,receiver=r,
                               counts=summarize(v,cell['deadline_s']*1000))
                          for (k,b,d,r),v in sorted(groups.items())],
                  listener_closed=driver.closed,
                  metrics_unavailable=['tls-login','durability','render','resources','three-devices'])
    return sanitize(report)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--sender', required=True)
    p.add_argument('--scenario',choices=['ordinary-baseline','stream-normal'],required=True)
    p.add_argument('--output',type=Path,required=True)
    args = p.parse_args()
    try:
        result = smoke(args.sender,args.scenario)
        args.output.write_text(json.dumps(result,indent=2,allow_nan=False)+'\n')
        if result['failure'] != 'none' or not result['clock_valid'] or result['counts']['timeout'] or result['counts']['rejected']:
            raise SystemExit('measurement smoke failed; sanitized counts retained')
    except (OSError,ValueError,subprocess.SubprocessError):
        raise SystemExit('measurement smoke failed (details suppressed)') from None


if __name__ == '__main__':
    main()
