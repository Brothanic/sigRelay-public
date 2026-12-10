//! A.17 `KdfInfoCore` (V2-WIRE-018): the exact HKDF `info` object of V2-KDF-001.
//! Encoding only; sigrelay-crypto performs the derivation. Every field is public.
use crate::{
    codec::{Boundary, Core, Kind},
    registry::J_MAX,
    Error, SelectedWireProfile as Profile,
};
const BAD: Error = Error::NonCanonicalEncoding;

/// The closed Appendix B KDF purposes. Each purpose fixes its output length.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum KdfPurpose {
    /// V2-KDF-002.
    AChainInit = 0x9400,
    /// V2-KDF-003: context is X's incoming direction context id, a = k >= 1 (A6).
    AChainStep = 0x9401,
    /// V2-KDF-004.
    ADirection = 0x9402,
    /// V2-KDF-005.
    SeedReceive = 0x9403,
    SeedReserve = 0x9404,
    SeedATransport = 0x9405,
    SeedContribution = 0x9406,
    /// V2-KDF-006: 64 octets, Ed25519 seed first, then ML-DSA-65 seed.
    SeedControlReceive = 0x9407,
    SeedControlSender = 0x9408,
    /// V2-SINK-002: 8 octets.
    Q8Delay = 0x9409,
    /// V2-LC-002.
    LcChunkKey = 0x940a,
}
impl KdfPurpose {
    /// `out_len` of A.17 for this purpose (Appendix B, V2-KDF-002..006).
    pub const fn out_len(self) -> u16 {
        match self {
            Self::SeedControlReceive | Self::SeedControlSender => 64,
            Self::Q8Delay => 8,
            _ => 32,
        }
    }
    /// Stateless parameters from V2-KDF-002..006, V2-SINK-002 and V2-LC-002.
    fn parameters_valid(self, a: u64, b: u64) -> bool {
        match self {
            Self::AChainInit | Self::Q8Delay | Self::LcChunkKey => a == 0 && b == 0,
            Self::AChainStep => a > 0 && b == 0,
            Self::ADirection => true,
            Self::SeedReceive => b <= J_MAX,
            // Reserve indices are 4*j+r, r=1..3. Every u64 / 4 is at most J_MAX.
            Self::SeedReserve => !b.is_multiple_of(4),
            // Bootstrap contributions are random (V2-KDF-007), with no seed derivation.
            Self::SeedContribution => (a != 0 || b != 0) && b <= J_MAX,
            Self::SeedATransport => a > 0 && b == 0,
            // V2-SCHED-001/003: slots start at one, with rotation every seventh slot.
            Self::SeedControlReceive | Self::SeedControlSender => {
                a > 0 && a.is_multiple_of(7) && b == 0
            }
        }
    }
}

/// Length of the complete A.17 object, prefix included ("Object 76").
pub const KDF_INFO_LEN: usize = 76;
const BODY_LEN: usize = 60;

/// The public KDF parameters of V2-KDF-001 other than salt and IKM. `context` is the
/// rule's context id; `a` and `b` are the rule's two indices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KdfInfo {
    pub purpose: KdfPurpose,
    pub context: [u8; 32],
    pub a: u64,
    pub b: u64,
}
impl KdfInfo {
    /// The SRBE object for the selected profile, checked by the A.17 decoder before
    /// it is returned. `out_len` always comes from the purpose. An all-zero context
    /// and parameters outside the purpose's domain are rejected.
    pub fn encode(&self) -> Result<[u8; KDF_INFO_LEN], Error> {
        if !self.purpose.parameters_valid(self.a, self.b) {
            return Err(BAD);
        }
        let pieces: [&[u8]; 6] = [
            Profile::TUPLE.as_slice(),
            &(self.purpose as u16).to_be_bytes(),
            &self.context,
            &self.a.to_be_bytes(),
            &self.b.to_be_bytes(),
            &self.purpose.out_len().to_be_bytes(),
        ];
        let mut body = [0; BODY_LEN];
        let end = pieces.iter().try_fold(0usize, |at, piece| {
            let end = at.checked_add(piece.len()).ok_or(BAD)?;
            body.get_mut(at..end).ok_or(BAD)?.copy_from_slice(piece);
            Ok::<usize, Error>(end)
        })?;
        if end != BODY_LEN {
            return Err(BAD);
        }
        // The info object is built locally, so the selected profile is its own boundary.
        let boundary = Boundary {
            environment_id: &Profile::ENVIRONMENT_ID,
            relationship_route: false,
            next_entry_is_envelope: false,
            relay_namespace: Profile::RELAY_NAMESPACE,
        };
        let core = Core::decode(Kind::KdfInfo, &body, boundary)?;
        let mut out = [0; KDF_INFO_LEN];
        if core.encode_into(&mut out)? != KDF_INFO_LEN {
            return Err(BAD);
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests;
