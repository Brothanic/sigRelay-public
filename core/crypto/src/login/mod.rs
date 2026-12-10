//! LOGIN_SHARE and LoginProof. Relay builds select `relay-login` with default
//! features disabled: they expose no client secret import or signing capability.
use crate::{boxes::Rejected, framing};
pub mod provisioning;
pub mod rotation;
#[cfg(any(feature = "client", feature = "relay-login"))]
use sigrelay_wire::contexts::{hpke_aad, LoginHeader};
#[cfg(feature = "client")]
pub mod client;
#[cfg(feature = "relay-login")]
pub mod relay;
use sigrelay_wire::codec::{Boundary, Core, Kind};
/// V2-RELAY-010: relay lifetime and client monotonic attempt budget.
pub const CHALLENGE_LIFETIME_MS: u64 = 60_000;

/// Verified current share binding, pinned before processing a challenge.
#[non_exhaustive]
#[derive(Clone)]
pub struct SharePin {
    pub device: [u8; 32],
    pub key_id: [u8; 32],
    pub generation: u64,
    pub public_key: [u8; 1216],
    pub binding_digest: [u8; 48],
    #[cfg(any(feature = "client", feature = "relay-login"))]
    initial_authority: Option<provisioning::InitialAuthority>,
}
/// Verified current provisioning-auth binding, never selected by LoginProof.
#[derive(Clone)]
pub struct AuthPin {
    pub device: [u8; 32],
    pub keyset_id: [u8; 32],
    pub generation: u64,
    pub public_key: [u8; 1988],
    initial_authority: Option<provisioning::InitialAuthAuthority>,
}
impl AuthPin {
    /// Caller supplies verified local authority for a certified generation >= 2.
    pub fn certified(
        device: [u8; 32],
        keyset_id: [u8; 32],
        generation: u64,
        public_key: [u8; 1988],
    ) -> Result<Self, Rejected> {
        if generation < 2 {
            return Err(Rejected);
        }
        Ok(Self {
            device,
            keyset_id,
            generation,
            public_key,
            initial_authority: None,
        })
    }
}
#[cfg(any(feature = "client", feature = "relay-login"))]
fn context(
    h: &LoginHeader,
    pin: &SharePin,
    b: Boundary<'_>,
) -> Result<([u8; 182], [u8; 72]), Rejected> {
    if pin.generation == 0
        || (pin.generation == 1 && !provisioning::matches(pin, b)?)
        || h.device != pin.device
        || h.share_key_id != pin.key_id
        || h.generation != pin.generation
    {
        return Err(Rejected);
    }
    let bytes = h.encode(b).map_err(|_| Rejected)?;
    let core = Core::decode(Kind::LoginChallengeHeader, &bytes, b).map_err(|_| Rejected)?;
    let info = h.info(&pin.binding_digest, b).map_err(|_| Rejected)?;
    let aad = hpke_aad(&core, &framing::digest(&core)?).map_err(|_| Rejected)?;
    Ok((info, aad))
}
#[cfg(all(test, feature = "client", feature = "relay-login"))]
mod tests;
