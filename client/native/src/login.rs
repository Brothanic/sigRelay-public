//! Connection-bound, memory-only login orchestration. The transport supplies its
//! actual RFC 9266 exporter and handles session I/O.
use crate::Error;
use sigrelay_crypto::{
    login::{
        client::{open_challenge, LoginSigner},
        AuthPin, SharePin, CHALLENGE_LIFETIME_MS,
    },
    XWingSecret,
};
use sigrelay_store::boundary;
use zeroize::Zeroizing;
// Numeric stages of the local login diagnostic record.
pub(crate) mod stage {
    pub(crate) const CONNECT_TLS: u32 = 1;
    pub(crate) const CHALLENGE_EXCHANGE: u32 = 2;
    pub(crate) const EXPORTER: u32 = 3;
    pub(crate) const CHALLENGE_VALIDATION: u32 = 4;
    pub(crate) const PROOF_PREPARATION: u32 = 5;
    pub(crate) const PROOF_SUBMISSION: u32 = 6;
    pub(crate) const LOCAL_STORAGE: u32 = 7;
    pub(crate) const ACCOUNT_BUSY: u32 = 8;
    pub(crate) const BUDGET_CLOCK: u32 = 9;
    pub(crate) const BUDGET_EXPIRED: u32 = 10;
    #[cfg(feature = "proto-network-app")]
    pub(crate) const WRAPPER_ERROR: u32 = 11;
}
pub trait LoginEmitter {
    fn login(&mut self, proof: &[u8]) -> Result<(), Error>;
}
/// Complete randomized proof bytes are retained before first submission. Exact
/// retry within the live challenge never signs again. No file backend is involved.
pub struct LoginAttempt {
    proof: Zeroizing<Vec<u8>>,
    budget: AttemptBudget,
}
pub struct LoginIdentity<'a> {
    pub share: &'a SharePin,
    pub private: &'a XWingSecret,
    pub auth: &'a AuthPin,
    pub signer: &'a LoginSigner,
}
/// One request on one live connection. Never serialized, cloned or reconstructed.
/// Start before requesting its challenge; discard on connection replacement.
pub struct AttemptBudget {
    started_ns: u64,
    clock: fn() -> Result<u64, Error>,
}
impl AttemptBudget {
    pub fn start() -> Result<Self, Error> {
        Self::with_clock(crate::login_clock::now)
    }
    pub(crate) fn with_clock(clock: fn() -> Result<u64, Error>) -> Result<Self, Error> {
        Ok(Self {
            started_ns: clock()?,
            clock,
        })
    }
    /// Elapsed milliseconds, rejecting an exhausted budget or a clock failure.
    pub fn elapsed_ms(&self) -> Result<u64, Error> {
        let elapsed = (self.clock)()?
            .checked_sub(self.started_ns)
            .ok_or(Error::Unavailable)?;
        let ms = elapsed.checked_div(1_000_000).ok_or(Error::Unavailable)?;
        if ms >= CHALLENGE_LIFETIME_MS {
            return Err(Error::Rejected);
        }
        Ok(ms)
    }
    fn observed(&self, stage: &mut impl FnMut(u32)) -> Result<u64, Error> {
        self.elapsed_ms().inspect_err(|error| {
            stage(if matches!(error, Error::Rejected) {
                stage::BUDGET_EXPIRED
            } else {
                stage::BUDGET_CLOCK
            })
        })
    }
}
impl LoginAttempt {
    pub fn prepare(
        challenge: &[u8],
        identity: LoginIdentity<'_>,
        exporter: &[u8; 32],
        budget: AttemptBudget,
    ) -> Result<Self, Error> {
        Self::prepare_observed(challenge, identity, exporter, budget, |_| {})
    }
    pub(crate) fn prepare_observed(
        challenge: &[u8],
        identity: LoginIdentity<'_>,
        exporter: &[u8; 32],
        budget: AttemptBudget,
        mut stage: impl FnMut(u32),
    ) -> Result<Self, Error> {
        stage(stage::CHALLENGE_VALIDATION);
        let opened = open_challenge(
            challenge,
            identity.share,
            identity.private,
            budget.observed(&mut stage)?,
            boundary(),
        )
        .map_err(|_| Error::Rejected)?;
        stage(stage::PROOF_PREPARATION);
        let proof = opened
            .proof(
                identity.signer,
                identity.auth,
                exporter,
                budget.observed(&mut stage)?,
                boundary(),
            )
            .map_err(|_| Error::Rejected)?;
        budget.observed(&mut stage)?;
        Ok(Self { proof, budget })
    }
    pub fn submit(&self, emitter: &mut impl LoginEmitter) -> Result<(), Error> {
        self.submit_observed(emitter, |_| {})
    }
    pub(crate) fn submit_observed(
        &self,
        emitter: &mut impl LoginEmitter,
        mut stage: impl FnMut(u32),
    ) -> Result<(), Error> {
        self.budget.observed(&mut stage)?;
        emitter.login(&self.proof)?;
        self.budget.observed(&mut stage)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
