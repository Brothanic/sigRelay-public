"""Owned-PID macOS resource snapshots; no system-wide process or packet capture."""
from pathlib import Path
import subprocess
import math
import time


def cpu_seconds(value):
    parts = value.split(':')
    if len(parts) not in (2,3):
        raise ValueError('CPU format')
    total = 0
    for part in parts:
        total = 60*total+float(part)
    if not math.isfinite(total) or total < 0:
        raise ValueError('negative CPU')
    return total


def snapshot(pids, roots, groups=None):
    """PIDs must come from child handles or the owned cluster's postmaster.pid.

    CPU is cumulative user+system, RSS in KiB. No energy or physical peak claim.
    Disk includes owned engine files only; client stores here remain in memory.
    """
    start = time.monotonic()
    if not pids or any(type(p) is not int or p <= 0 for p in pids):
        raise ValueError('owned PID set required')
    result = subprocess.run(['ps','-p',','.join(map(str,pids)),'-o','pid=,rss=,time='],
                            capture_output=True,timeout=3,check=True)
    rows = [line.split() for line in result.stdout.decode().splitlines()]
    if len(rows) != len(set(pids)) or {int(r[0]) for r in rows} != set(pids):
        raise ValueError('incomplete resource coverage')
    logical = allocated = 0
    for root in roots:
        for path in Path(root).rglob('*'):
            if path.is_symlink():
                raise ValueError('external storage coverage unavailable')
            if path.is_file():
                st=path.stat()
                logical += st.st_size
                allocated += st.st_blocks*512
    result=dict(cpu_s=sum(cpu_seconds(r[2]) for r in rows),rss_kib=sum(int(r[1]) for r in rows),
                disk_logical_bytes=logical,disk_allocated_bytes=allocated,
                sampling_overhead_ms=(time.monotonic()-start)*1000)
    if groups is not None:
        if set(groups)!={'client','edge','engine'} or {p for group in groups.values() for p in group}!=set(pids):
            raise ValueError('resource group coverage')
        values={int(r[0]):(cpu_seconds(r[2]),int(r[1])) for r in rows}
        for name,group in groups.items():
            result[name+'_cpu_s']=sum(values[p][0] for p in group) if group else None
            result[name+'_rss_kib']=sum(values[p][1] for p in group) if group else None
    return result


class Sampler:
    """One-second owned-resource samples; missed samples are retained as gaps."""
    def __init__(self, snapshot_fn, interval=1):
        import threading
        if not math.isfinite(interval) or not 0<interval<=60:
            raise ValueError("resource interval")
        self.snapshot_fn,self.interval=snapshot_fn,interval
        self.stop=threading.Event()
        self.thread=threading.Thread(target=self._run)
        self.rows=[]
        self.unavailable=0

    def _run(self):
        deadline=time.monotonic()
        while not self.stop.is_set():
            try:
                if len(self.rows)>=10000:
                    self.unavailable+=1
                else:
                    self.rows.append(self.snapshot_fn())
            except (OSError,ValueError,subprocess.SubprocessError):
                self.unavailable+=1
            deadline+=self.interval
            if deadline<time.monotonic():
                self.unavailable+=1
                deadline=time.monotonic()+self.interval
            self.stop.wait(max(0,deadline-time.monotonic()))

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self,*_):
        self.stop.set()
        self.thread.join(timeout=10)
        if self.thread.is_alive():
            raise RuntimeError('resource sampler failed to stop')

    def summary(self):
        return dict(interval_s=self.interval,samples=len(self.rows),unavailable=self.unavailable,
                    sampled_peak_rss_kib=max((r['rss_kib'] for r in self.rows),default=None),
                    overhead_ms=sum(r['sampling_overhead_ms'] for r in self.rows))
