"""In-memory real-deadline return visit; never installs or launches a scheduler.

A manager may retain this ticket only with the same owned engine and transient
canary binding. Logical expiry may use injection; the residual window never does.
"""
import hmac
import math
import time
from receipts import edge_exited

RESIDUAL_S = 3600  # V2-META-040; do not substitute U6's shorter observed cleanup.


class ReturnVisit:
    def __init__(self, host):
        now=time.monotonic()
        conservative_end=host.expiry_end
        if (host.backend!='postgres' or not host.info or host.canary is None or
                conservative_end is None or not math.isfinite(conservative_end) or conservative_end<0 or conservative_end>now):
            raise ValueError('invalid return-visit binding')
        self.host=host
        self.process=host.proc
        self.folder=host.info['folder']
        self.token=host.canary
        self.due=conservative_end+RESIDUAL_S

    def visit(self):
        if time.monotonic()<self.due:
            return dict(schema=1,state='not-due',residual_s=RESIDUAL_S,scan=None)
        if (self.host.proc is not self.process or self.host.info['folder']!=self.folder or (self.process.returncode is not None or edge_exited(self.process.pid, timeout=0)) or
                not hmac.compare_digest(self.token,self.host.canary)):
            raise ValueError('return-visit binding lost')
        return dict(schema=1,state='visited',residual_s=RESIDUAL_S,
                    scan=self.host.canary_scan('post-expiry'))
