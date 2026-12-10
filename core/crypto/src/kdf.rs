//! V2-KDF-001 labelled HKDF-SHA-384. A pure derivation over caller-supplied inputs:
//! no randomness, no stored state and no protocol call site (those land with their
//! consumers). Fresh inputs and role-specific secret types are chunk 1b.
use crate::boxes::Rejected;
use hkdf::Hkdf;
use sha2_011::Sha384;
pub use sigrelay_wire::kdf_info::{KdfInfo, KdfPurpose, KDF_INFO_LEN};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// The `L` derived octets of one KDF evaluation (V2-CRY-040). Opaque: the only field is
/// private and wiped on drop; there is no `Clone`, `Copy`, equality or `Display`, and
/// `Debug` prints only the fixed `[redacted]`.
pub struct KdfOutput<const L: usize>(Zeroizing<[u8; L]>);
impl<const L: usize> KdfOutput<L> {
    /// Borrow the derived octets. Do not copy them into a buffer that is not wiped.
    pub fn expose(&self) -> &[u8; L] {
        &self.0
    }
}
impl<const L: usize> core::fmt::Debug for KdfOutput<L> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("[redacted]")
    }
}
/// Wipes the octets now; dropping the value wipes them as well.
impl<const L: usize> Zeroize for KdfOutput<L> {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}
/// The single field is `Zeroizing`, which wipes it on drop.
impl<const L: usize> ZeroizeOnDrop for KdfOutput<L> {}

/// `KDF(purpose, salt, ikm, context, a, b, L)`: RFC 5869 HKDF-SHA-384 whose `info` is the
/// exact A.17 object of `info` for the selected profile. An empty `salt` means 48 zero
/// octets. `L` must equal the purpose's `out_len`; any mismatch or invalid info rejects
/// before HMAC runs. The only branches are on public lengths (V2-CRY-042), and the
/// single error carries no input-derived value (V2-CRY-043).
pub fn derive<const L: usize>(
    info: &KdfInfo,
    salt: &[u8],
    ikm: &[u8],
) -> Result<KdfOutput<L>, Rejected> {
    if usize::from(info.purpose.out_len()) != L {
        return Err(Rejected);
    }
    let info = info.encode().map_err(|_| Rejected)?;
    let zero_salt = [0; 48];
    let salt = if salt.is_empty() {
        zero_salt.as_slice()
    } else {
        salt
    };
    let mut out = KdfOutput(Zeroizing::new([0; L]));
    Hkdf::<Sha384>::new(Some(salt), ikm)
        .expand(&info, out.0.as_mut_slice())
        .map_err(|_| Rejected)?;
    Ok(out)
}
#[cfg(test)]
mod tests;
