//! A1 public-key-only relay surface: Base seal to a public device share binding,
//! transient OS-random challenge/secret, strict-AND verification. No client signer.
use super::*;
use crate::{boxes, hybrid_signing_public_key::HybridSigningPublicKey};
use sigrelay_wire::{
    codec::Object, contexts::login_tbs, HybridSignatureSet, SelectedWireProfile as P,
};
use zeroize::Zeroizing;
pub struct Challenge {
    bytes: Vec<u8>,
    header: LoginHeader,
    secret: Zeroizing<[u8; 32]>,
    exporter: Zeroizing<[u8; 32]>,
    auth: AuthPin,
    created_at: u64,
    used: bool,
}
impl Challenge {
    pub fn issue(
        share: &SharePin,
        auth: AuthPin,
        exporter: Zeroizing<[u8; 32]>,
        clock: u64,
        b: Boundary<'_>,
    ) -> Result<Self, Rejected> {
        if share.device != auth.device
            || auth.generation != share.generation
            || !provisioning::matches_auth(&auth, b)?
        {
            return Err(Rejected);
        }
        HybridSigningPublicKey::parse_exact(&auth.public_key).map_err(|_| Rejected)?;
        let challenge =
            crate::private_os_random::login_challenge_randomness().map_err(|_| Rejected)?;
        let secret = crate::private_os_random::login_secret_randomness().map_err(|_| Rejected)?;
        let header = LoginHeader {
            device: share.device,
            challenge,
            share_key_id: share.key_id,
            generation: share.generation,
            expires_at: clock.checked_add(CHALLENGE_LIFETIME_MS).ok_or(Rejected)?,
        };
        let (info, aad) = context(&header, share, b)?;
        let mut plain = Zeroizing::new(P::TUPLE.to_vec());
        plain.extend(challenge);
        plain.extend(secret.as_ref());
        let plain = framing::object(Kind::LoginSharePlaintext, &plain, b)?;
        let (enc, ct) = boxes::seal(&share.public_key, &info, &aad, &plain, None)?;
        // A.14a (A6): the transmitted challenge omits the header's share key selectors.
        let mut body = header.challenge_fields(b).map_err(|_| Rejected)?.to_vec();
        body.extend(enc);
        body.extend(ct);
        let bytes = framing::object(Kind::LoginChallenge, &body, b)?.to_vec();
        Ok(Self {
            bytes,
            header,
            secret,
            exporter,
            auth,
            created_at: clock,
            used: false,
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Last relay time at which this challenge can be accepted.
    pub fn expires_at(&self) -> u64 {
        self.header.expires_at
    }
    /// The inclusive relay-clock window, independent of proof consumption.
    pub fn live_at(&self, clock: u64) -> bool {
        (self.created_at..=self.expires_at()).contains(&clock)
    }
    /// Consumes the challenge on any presented proof. Caller provides the exporter
    /// from this actual TLS connection. When serving, the relay advances the wall
    /// time sampled at connection start by the suspend-aware elapsed clock.
    pub fn verify(
        &mut self,
        proof: &[u8],
        exporter: &[u8; 32],
        clock: u64,
        b: Boundary<'_>,
    ) -> Result<(), Rejected> {
        if self.used {
            return Err(Rejected);
        }
        self.used = true;
        if !self.live_at(clock) || !framing::equal(self.exporter.as_ref(), exporter) {
            return Err(Rejected);
        }
        let object = Object::decode(proof, b).map_err(|_| Rejected)?;
        if object.core().kind() != Kind::LoginProof {
            return Err(Rejected);
        }
        let body = object.core().body();
        if body.get(40..72) != Some(self.header.challenge.as_slice())
            || body.get(72..104) != Some(self.auth.device.as_slice())
            || body.get(104..112) != Some(self.auth.generation.to_be_bytes().as_slice())
        {
            return Err(Rejected);
        }
        if !framing::equal(body.get(120..152).ok_or(Rejected)?, exporter)
            || !framing::equal(body.get(152..184).ok_or(Rejected)?, self.secret.as_ref())
        {
            return Err(Rejected);
        }
        let end = proof.len().checked_sub(48).ok_or(Rejected)?;
        if !framing::equal(
            &framing::raw_digest(proof.get(..end).ok_or(Rejected)?),
            proof.get(end..).ok_or(Rejected)?,
        ) {
            return Err(Rejected);
        }
        let core = Core::decode(Kind::LoginProofCore, body.get(..184).ok_or(Rejected)?, b)
            .map_err(|_| Rejected)?;
        let tbs = login_tbs(
            &self.auth.device,
            &self.auth.keyset_id,
            self.auth.generation,
            &framing::digest(&core)?,
        )
        .map_err(|_| Rejected)?;
        let sig = HybridSignatureSet::parse_exact(body.get(184..3561).ok_or(Rejected)?)
            .map_err(|_| Rejected)?;
        HybridSigningPublicKey::parse_exact(&self.auth.public_key)
            .map_err(|_| Rejected)?
            .verify_signature_tbs(&tbs, &sig)
            .map_err(|_| Rejected)
    }
}
