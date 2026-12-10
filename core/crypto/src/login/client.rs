use super::*;
use crate::{
    boxes::{self, XWingSecret},
    bundle5_provider::{derive_hybrid_signing_keypair_from_seeds, HybridSigningPrivateKey},
};
use sigrelay_wire::{
    codec::Object, contexts::login_tbs, SelectedWireProfile as P, HYBRID_SIGNATURE_SET_LEN,
};
use zeroize::Zeroizing;

/// Independent provisioning-auth keypair; never available through relay-login.
pub struct LoginSigner(pub(super) HybridSigningPrivateKey);
impl LoginSigner {
    pub fn generate() -> Result<Self, Rejected> {
        crate::private_os_random::hybrid_signing_key_generation_randomness()
            .map_err(|_| Rejected)?
            .derive_provider_keypair()
            .map(Self)
            .map_err(|_| Rejected)
    }
    pub fn from_seed(seed: Zeroizing<[u8; 64]>) -> Result<Self, Rejected> {
        let ed = seed
            .get(..32)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?;
        let ml = seed
            .get(32..)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?;
        derive_hybrid_signing_keypair_from_seeds(ed, ml)
            .map(Self)
            .map_err(|_| Rejected)
    }
    pub fn public_key(&self) -> [u8; 1988] {
        self.0.public_key().encode()
    }
}
/// A decrypted share secret is not exportable through this interface: only the
/// exact LoginProof can consume it. It is never formatted or compared normally.
pub struct OpenedLogin {
    header: LoginHeader,
    secret: Zeroizing<[u8; 32]>,
}
/// `elapsed_ms` is measured from before the request on this connection, including sleep.
/// Native callers use an in-memory AttemptBudget; no wall time is accepted here.
/// One open for one candidate generation (A.14a, A6): the header is rebuilt from the
/// challenge's fields and this pin's verified share key id and generation, never from the wire.
pub fn open_challenge(
    bytes: &[u8],
    pin: &SharePin,
    key: &XWingSecret,
    elapsed_ms: u64,
    b: Boundary<'_>,
) -> Result<OpenedLogin, Rejected> {
    let object = Object::decode(bytes, b).map_err(|_| Rejected)?;
    if object.core().kind() != Kind::LoginChallenge {
        return Err(Rejected);
    }
    let body = object.core().body();
    let header = LoginHeader::for_candidate(object.core(), pin.key_id, pin.generation)
        .map_err(|_| Rejected)?;
    if elapsed_ms >= CHALLENGE_LIFETIME_MS
        || header
            .expires_at
            .checked_sub(CHALLENGE_LIFETIME_MS)
            .is_none()
        || key.public_key()?.as_slice() != pin.public_key
    {
        return Err(Rejected);
    }
    let (info, aad) = context(&header, pin, b)?;
    let plaintext = boxes::open(
        key,
        body.get(112..1232).ok_or(Rejected)?,
        &info,
        &aad,
        body.get(1232..).ok_or(Rejected)?,
        None,
    )?;
    let object = Object::decode(&plaintext, b).map_err(|_| Rejected)?;
    if object.core().kind() != Kind::LoginSharePlaintext
        || object.core().body().get(8..40) != Some(header.challenge.as_slice())
    {
        return Err(Rejected);
    }
    let secret = Zeroizing::new(
        object
            .core()
            .body()
            .get(40..72)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
    );
    Ok(OpenedLogin { header, secret })
}
/// A.14a (A6): the newest share generation first, then the previous one only if that
/// open fails and the device still holds its share private key; at most two opens,
/// each after a budget check. The proof must use the opened generation's auth keyset.
pub fn open_challenge_newest_then_previous(
    bytes: &[u8],
    newest: (&SharePin, &XWingSecret),
    previous: Option<(&SharePin, &XWingSecret)>,
    mut elapsed_ms: impl FnMut() -> Result<u64, Rejected>,
    b: Boundary<'_>,
) -> Result<OpenedLogin, Rejected> {
    let first = open_challenge(bytes, newest.0, newest.1, elapsed_ms()?, b);
    match (first, previous) {
        (Ok(opened), _) => Ok(opened),
        (Err(_), Some((pin, key)))
            if pin.device == newest.0.device
                && pin.generation.checked_add(1) == Some(newest.0.generation) =>
        {
            open_challenge(bytes, pin, key, elapsed_ms()?, b)
        }
        (Err(rejected), _) => Err(rejected),
    }
}
impl OpenedLogin {
    /// The share generation that opened the challenge, whose auth keyset signs the proof.
    pub fn generation(&self) -> u64 {
        self.header.generation
    }
    pub fn proof(
        self,
        signer: &LoginSigner,
        pin: &AuthPin,
        exporter: &[u8; 32],
        elapsed_ms: u64,
        b: Boundary<'_>,
    ) -> Result<Zeroizing<Vec<u8>>, Rejected> {
        if !provisioning::matches_auth(pin, b)?
            || pin.generation != self.header.generation
            || elapsed_ms >= CHALLENGE_LIFETIME_MS
            || pin.device != self.header.device
            || signer.public_key() != pin.public_key
        {
            return Err(Rejected);
        }
        let mut body = Self::proof_buffer();
        self.encode_proof_body(signer, pin, exporter, b, &mut body)?;
        let mut proof = framing::object(Kind::LoginProof, &body, b)?;
        let end = proof.len().checked_sub(48).ok_or(Rejected)?;
        let digest = framing::raw_digest(proof.get(..end).ok_or(Rejected)?);
        proof
            .get_mut(end..)
            .ok_or(Rejected)?
            .copy_from_slice(&digest);
        Ok(proof)
    }

    pub(super) fn proof_buffer() -> Zeroizing<Vec<u8>> {
        // LoginProofCore, HybridSignature and the final digest (A.14).
        const PROOF_BODY_LEN: usize = 184 + HYBRID_SIGNATURE_SET_LEN + 48;
        Zeroizing::new(Vec::with_capacity(PROOF_BODY_LEN))
    }

    pub(super) fn encode_proof_body(
        &self,
        signer: &LoginSigner,
        pin: &AuthPin,
        exporter: &[u8; 32],
        b: Boundary<'_>,
        body: &mut Zeroizing<Vec<u8>>,
    ) -> Result<(), Rejected> {
        body.extend(P::TUPLE);
        body.extend(b.environment_id);
        body.extend(self.header.challenge);
        body.extend(pin.device);
        body.extend(pin.generation.to_be_bytes());
        // Informational relay issuance estimate; never the client wall clock.
        let issued_at = self
            .header
            .expires_at
            .checked_sub(CHALLENGE_LIFETIME_MS)
            .ok_or(Rejected)?;
        body.extend(issued_at.to_be_bytes());
        body.extend(exporter);
        body.extend(self.secret.as_ref());
        let core = Core::decode(Kind::LoginProofCore, body, b).map_err(|_| Rejected)?;
        let tbs = login_tbs(
            &pin.device,
            &pin.keyset_id,
            pin.generation,
            &framing::digest(&core)?,
        )
        .map_err(|_| Rejected)?;
        let signature = signer.0.sign_tbs(&tbs).map_err(|_| Rejected)?;
        body.extend(signature.encode());
        body.extend([1; 48]);
        Ok(())
    }
}
