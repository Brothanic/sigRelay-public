//! OS key wrapping only; no portable fallback key is provided.
use zeroize::Zeroizing;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyError {
    Missing,
    Rejected,
    Unavailable,
}
/// Explicit creation only. Open/seal must never regenerate missing keys. Implementors
/// authenticate context, keep roots out of backup, and return fixed errors only.
/// Only 32-byte data roots cross this boundary, never entire account snapshots.
pub trait PlatformKeys: Send {
    /// Probe for an orphan alias without opening, creating or deleting it.
    fn has_alias(&mut self, _namespace: &[u8; 32]) -> Result<bool, KeyError> {
        Err(KeyError::Unavailable)
    }
    /// MUST generate a fresh key and reject an existing namespace alias.
    /// Lifecycle create/destroy must be serialized across app processes by U8-K.
    fn create(&mut self, namespace: &[u8; 32]) -> Result<(), KeyError>;
    fn seal(
        &mut self,
        namespace: &[u8; 32],
        context: &[u8],
        plaintext: &[u8],
    ) -> Result<Vec<u8>, KeyError>;
    fn open(
        &mut self,
        namespace: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, KeyError>;
    fn destroy(&mut self, namespace: &[u8; 32]) -> Result<(), KeyError>;
}
