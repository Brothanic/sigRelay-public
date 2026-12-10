"""Monotonic four-timestamp calibration. No wall clock or raw timestamps in reports."""
from dataclasses import dataclass
import math


@dataclass(frozen=True)
class Exchange:
    t0: float
    t1: float
    t2: float
    t3: float

    def estimate(self):
        if not all(math.isfinite(v) for v in (self.t0, self.t1, self.t2, self.t3)):
            raise ValueError('invalid calibration')
        rtt = (self.t3 - self.t0) - (self.t2 - self.t1)
        if self.t3 < self.t0 or self.t2 < self.t1 or rtt < 0:
            raise ValueError('invalid calibration')
        return ((self.t1 - self.t0) + (self.t2 - self.t3)) / 2, rtt / 2


@dataclass(frozen=True)
class Calibration:
    offset_ms: float
    error_ms: float
    valid: bool
    post_offset_ms: float = 0
    pre_ms: float = 0
    post_ms: float = 0

    def latency(self, sent_ms, received_ms):
        if not self.valid:
            return None
        if not self.pre_ms <= sent_ms <= self.post_ms:
            return None
        fraction = (sent_ms - self.pre_ms) / (self.post_ms - self.pre_ms)
        offset = self.offset_ms + fraction * (self.post_offset_ms - self.offset_ms)
        value = received_ms - sent_ms - offset
        # An interval spanning zero is reported as zero with the same uncertainty.
        return max(0, value) if value >= -self.error_ms else None


def calibrate(before, after, duration_ms, settings=None, management_path='unshaped-management'):
    from registry import load
    cfg = load()['clock'] if settings is None else settings
    if management_path != cfg['path'] or management_path != 'unshaped-management':
        raise ValueError('calibration requires unshaped management path')
    minimum = cfg['exchanges']
    if (len(before) < minimum or len(after) < minimum or duration_ms <= 0 or
            not math.isfinite(duration_ms)):
        return Calibration(0, 0, False)
    try:
        pre_e = min(before, key=lambda e: e.estimate()[1])
        post_e = min(after, key=lambda e: e.estimate()[1])
        pre, post = pre_e.estimate(), post_e.estimate()
    except ValueError:
        return Calibration(0, 0, False)
    start, end = (pre_e.t0 + pre_e.t3) / 2, (post_e.t0 + post_e.t3) / 2
    span = end - start
    drift = abs(post[0] - pre[0])
    # Linear drift is corrected at each send time, not charged again as error.
    error = max(pre[1], post[1]) + cfg['residual_wander_ms']
    valid = (span > 0 and span >= duration_ms and
             drift <= span * cfg['max_drift_ppm'] / 1e6 + pre[1] + post[1] and
             error <= cfg['max_error_ms'])
    return Calibration(pre[0], error, valid, post[0], start, end)
