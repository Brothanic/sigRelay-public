/// Transcript roles retain their signed registry values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u16)]
pub enum TranscriptRole {
    P0 = 0x8200,
    P1 = 0x8201,
}

/// V2-SCHED-028 (A6): the item index ceiling, so that `4*j + r` (V2-KDF-005) fits a u64.
pub(crate) const J_MAX: u64 = (1 << 62) - 1;
