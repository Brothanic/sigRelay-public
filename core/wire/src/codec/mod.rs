//! V2_DEV_2 codecs (U2). Pure structural validation; no authentication or state transition.
//!
//! All data are borrowed, including login secrets and decrypted payloads. These types
//! deliberately have no Debug, Display or equality implementation. Crypto callers must
//! check public-key mathematics, signatures, commitments and final digests separately.
//! No decoder allocates. Writers validate completely and check capacity before mutation.
use crate::{Error, SelectedWireProfile};
mod bootstrap;
mod cursor;
mod entry_types;
mod invitations;
mod kind;
mod messages;
mod operations;
mod provisioning;
mod relay;
mod sessions;
use cursor::{require, Cursor, BAD};
pub use kind::Kind;
pub use relay::{FetchPage, FetchPosition};

pub const MAX_OBJECT: usize = 32768;
pub const MAX_ENVELOPE: usize = 17888;
pub const MAX_CONTAINER: usize = 2097152;
pub const MAX_FETCH_ENVELOPES: usize = 64;
pub const MAX_FETCH_BYTES: usize = 1048576;

/// Host-supplied metadata, checked against the selected build profile on every decode.
#[derive(Clone, Copy)]
pub struct Boundary<'a> {
    pub environment_id: &'a [u8],
    /// A.16 context supplied by the caller's requested route, not attacker input.
    pub relationship_route: bool,
    /// For a standalone SequencedEntry; pages derive it from the following object.
    pub next_entry_is_envelope: bool,
    pub relay_namespace: &'a str,
}
impl Boundary<'_> {
    fn validate(self, tuple: &[u8]) -> Result<(), Error> {
        SelectedWireProfile::validate_boundary(tuple, self.environment_id, self.relay_namespace)
            .map(|_| ())
            .map_err(|_| BAD)
    }
    fn with_environment(self, environment: &[u8]) -> Result<(), Error> {
        SelectedWireProfile::validate_boundary(
            &SelectedWireProfile::TUPLE,
            environment,
            self.relay_namespace,
        )
        .map(|_| ())
        .map_err(|_| BAD)
    }
}
/// A completely validated body. Raw bytes are preserved for hashing and sealing.
pub struct Core<'a> {
    kind: Kind,
    body: &'a [u8],
    page: Option<FetchPage<'a>>,
}
impl<'a> Core<'a> {
    pub fn decode(kind: Kind, body: &'a [u8], boundary: Boundary<'_>) -> Result<Self, Error> {
        boundary.validate(&SelectedWireProfile::TUPLE)?;
        let overhead = 16;
        let limit: usize = if kind.is_container() {
            MAX_CONTAINER
        } else if kind == Kind::MessageEnvelope {
            MAX_ENVELOPE
        } else {
            MAX_OBJECT
        };
        require(body.len() <= limit.checked_sub(overhead).ok_or(BAD)?)?;
        let mut c = Cursor(body);
        let mut page = None;
        match kind {
            Kind::ProvisioningIdentityBinding => provisioning::validate(&mut c, boundary)?,
            Kind::RequestSealTarget | Kind::InvitationCapability => {
                invitations::validate(kind, &mut c, boundary)?
            }
            Kind::MessageHeader => {
                messages::header(&mut c, boundary)?;
            }
            Kind::MessageEnvelope => messages::envelope(&mut c, boundary)?,
            Kind::EncryptedContent => messages::content(&mut c, boundary)?,
            Kind::DeviceRotationCore
            | Kind::DeviceRotationCert
            | Kind::LoginChallengeHeader
            | Kind::LoginSharePlaintext
            | Kind::LoginChallenge
            | Kind::LoginProofCore
            | Kind::LoginProof => sessions::validate(kind, &mut c, boundary)?,
            Kind::PreludeSeed
            | Kind::ResponderSeed
            | Kind::Prelude
            | Kind::BootstrapInstance
            | Kind::ReplyPublicKey
            | Kind::PublicKeyMaterial
            | Kind::ReleaseItemCore
            | Kind::ReleaseItem
            | Kind::BootstrapContributionPlaintext
            | Kind::BootstrapContributionHeader
            | Kind::ContributionPlaintext
            | Kind::ContributionHeader => bootstrap::validate(kind, &mut c, boundary)?,
            Kind::RelayRequest | Kind::RelayResponse => {
                page = relay::validate(kind, &mut c, boundary)?;
            }
            // CC-OPUS-05: registered Appendix A kinds whose codecs have not landed reject
            // here, as an unknown type value rejects in try_from. Each codec lane replaces
            // its kinds' entries in this arm with its own dispatch arm.
            Kind::SenderControlContinuity
            // A.10 reserve material must be generation-one X-Wing (V2-CRY-012).
            | Kind::ReserveRelease
            | Kind::RevisionManifestCore
            | Kind::RevisionManifest
            | Kind::CheckpointCore
            | Kind::Checkpoint
            | Kind::AccountInternalHeader
            | Kind::AccountInternalPayloadCore
            | Kind::AccountInternalPayload
            | Kind::AccountInternalEnvelope
            | Kind::CheckpointLeaf
            | Kind::CheckpointNode
            | Kind::RemovalRecordCore
            | Kind::RemovalRecord
            | Kind::LargeContentRef
            | Kind::ChunkAad
            | Kind::CapabilityPointer
            | Kind::RequestMessageHeader
            | Kind::RequestMessage
            | Kind::RequestMessageEnvelope
            | Kind::LcLeaf
            | Kind::LcNode => return Err(BAD),
            _ => operations::validate(kind, &mut c, boundary)?,
        }
        c.finish()?;
        Ok(Self { kind, body, page })
    }
    pub const fn kind(&self) -> Kind {
        self.kind
    }
    pub const fn body(&self) -> &'a [u8] {
        self.body
    }
    /// Write the canonical prefix and exact body. Insufficient output leaves it unchanged.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, Error> {
        require(!self.kind.hash_only())?;
        self.write_frame(output, false)
    }
    /// Encode an ObjectDigestFrame hash preimage, never a transmitted container entry.
    pub fn encode_digest_into(&self, output: &mut [u8]) -> Result<usize, Error> {
        require(self.kind.supports_digest_frame())?;
        self.write_frame(output, true)
    }
    fn write_frame(&self, output: &mut [u8], digest: bool) -> Result<usize, Error> {
        let body_len = self
            .body
            .len()
            .checked_add(if digest { 12 } else { 0 })
            .ok_or(BAD)?;
        let total = body_len.checked_add(16).ok_or(BAD)?;
        require(!digest || total <= MAX_OBJECT)?;
        if output.len() < total {
            return Err(Error::WrongLength {
                expected: total,
                actual: output.len(),
            });
        }
        let body_len = u32::try_from(body_len).map_err(|_| BAD)?;
        let core_len = u32::try_from(self.body.len()).map_err(|_| BAD)?;
        let frame = if digest { 1 } else { self.kind as u16 };
        let prefix = b"SRB1"
            .iter()
            .copied()
            .chain(1u16.to_be_bytes())
            .chain(frame.to_be_bytes())
            .chain((self.kind as u16).to_be_bytes())
            .chain(self.kind.schema().to_be_bytes())
            .chain(body_len.to_be_bytes());
        let context = if digest {
            self.kind.tuple().get(..6).ok_or(BAD)?
        } else {
            &[]
        };
        let purpose = (self.kind as u16).to_be_bytes();
        let core_len = core_len.to_be_bytes();
        let frame_body = context
            .iter()
            .copied()
            .chain(purpose.into_iter().take(if digest { 2 } else { 0 }))
            .chain(core_len.into_iter().take(if digest { 4 } else { 0 }))
            .chain(self.body.iter().copied());
        for (slot, value) in output.iter_mut().zip(prefix.chain(frame_body)) {
            *slot = value;
        }
        Ok(total)
    }
}
/// A validated complete SRBE object. Authentication remains a separate crypto step.
pub struct Object<'a> {
    bytes: &'a [u8],
    core: Core<'a>,
}
impl<'a> Object<'a> {
    pub fn decode(input: &'a [u8], boundary: Boundary<'_>) -> Result<Self, Error> {
        Self::decode_inner(input, boundary, true)
    }
    fn decode_inner(
        input: &'a [u8],
        boundary: Boundary<'_>,
        containers: bool,
    ) -> Result<Self, Error> {
        Self::decode_frame(input, boundary, containers, false)
    }
    fn decode_frame(
        input: &'a [u8],
        boundary: Boundary<'_>,
        containers: bool,
        digest: bool,
    ) -> Result<Self, Error> {
        boundary.validate(&SelectedWireProfile::TUPLE)?;
        require(input.len() <= MAX_CONTAINER)?;
        let mut c = Cursor(input);
        require(c.take(4)? == b"SRB1" && c.u16()? == 1)?;
        let frame = c.u16()?;
        let kind = Kind::try_from(c.u16()?)?;
        require((containers && !digest) || !kind.is_container())?;
        require(c.u16()? == kind.schema())?;
        let len = usize::try_from(c.u32()?).map_err(|_| BAD)?;
        require(len == c.0.len())?;
        require(kind.is_container() || input.len() <= MAX_OBJECT)?;
        require(digest || kind != Kind::MessageEnvelope || input.len() <= MAX_ENVELOPE)?;
        if digest {
            require(frame == 1 && kind.supports_digest_frame())?;
            require(Some(c.take(6)?) == kind.tuple().get(..6))?;
            require(c.u16()? == kind as u16)?;
            let core_len = usize::try_from(c.u32()?).map_err(|_| BAD)?;
            require(core_len == c.0.len())?;
        } else {
            require(frame == kind as u16 && !kind.hash_only())?;
        }
        let core = Core::decode(kind, c.0, boundary)?;
        Ok(Self { bytes: input, core })
    }
    pub const fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
    pub const fn core(&self) -> &Core<'a> {
        &self.core
    }
    /// Borrow the exact signed bytes of a structurally validated fixed-proof wrapper.
    /// Proofs and the final digest still require cryptographic verification.
    pub fn signed_core(&self) -> Option<Core<'a>> {
        let (kind, trailer) = self.core.kind.signed_wrapper()?;
        let end = self.core.body.len().checked_sub(trailer)?;
        let body = self.core.body.get(..end)?;
        Some(Core {
            kind,
            body,
            page: None,
        })
    }
    /// Bind a response to the host's outstanding request operation (A.15 carries
    /// a request id, not a response operation selector). Empty generic failures
    /// are accepted; successful responses must have the operation's exact shape.
    pub fn validate_response_for(&self, operation: u16, b: Boundary<'_>) -> Result<(), Error> {
        require(self.core.kind == Kind::RelayResponse)?;
        b.validate(&SelectedWireProfile::TUPLE)?;
        if let Some(page) = self.core.page {
            return entry_types::fetch_response(operation, page);
        }
        let mut c = Cursor(self.core.body);
        c.take(72)?;
        let status = c.u16()?;
        let count = c.u16()?;
        if status != 0x9200 {
            return require(count == 0);
        }
        let mut kinds = [Kind::Ref; 129];
        require(usize::from(count) <= kinds.len())?;
        for slot in kinds.iter_mut().take(usize::from(count)) {
            *slot = Object::decode_inner(c.bytes(32768)?, b, false)?.core.kind;
        }
        entry_types::response(operation, kinds.get(..usize::from(count)).ok_or(BAD)?)
    }
    /// Get the structurally validated page using the established-message
    /// operation's grammar. Generic failure responses have no page.
    pub fn fetch_page(&self, operation: u16) -> Result<FetchPage<'a>, Error> {
        let page = self.core.page.ok_or(BAD)?;
        entry_types::fetch_response(operation, page)?;
        Ok(page)
    }
    /// Context required by A.16: only a relationship-route admission has an ordinal.
    pub fn validate_submission(&self, relationship_route: bool) -> Result<(), Error> {
        require(self.core.kind == Kind::SubmitResult)?;
        let mut c = Cursor(self.core.body);
        c.take(8)?;
        let admitted = c.u16()? == 0x9201;
        c.opt_u64()?;
        require(c.opt_u64()?.is_some() == (admitted && relationship_route))
    }
}
/// A validated ObjectDigestFrame for hashing, distinct from transmitted objects.
/// Accepts only kinds with digest framing, including PublicKeyMaterial and ReleaseMarker.
/// This wrapper cannot be decoded as a relay-container entry.
pub struct DigestFrame<'a>(Object<'a>);
impl<'a> DigestFrame<'a> {
    pub fn decode(input: &'a [u8], boundary: Boundary<'_>) -> Result<Self, Error> {
        Object::decode_frame(input, boundary, false, true).map(Self)
    }
    pub const fn as_bytes(&self) -> &'a [u8] {
        self.0.as_bytes()
    }
    pub const fn core(&self) -> &Core<'a> {
        self.0.core()
    }
}
#[cfg(test)]
mod tests;
