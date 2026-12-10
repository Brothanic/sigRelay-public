use super::BAD;
use crate::{Error, SelectedWireProfile};

macro_rules! kinds {
    ($($name:ident = $value:expr),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u16)]
        pub enum Kind { $($name = $value),+ }
        impl TryFrom<u16> for Kind {
            type Error = Error;
            fn try_from(value: u16) -> Result<Self, Error> {
                match value { $($value => Ok(Self::$name),)+ _ => Err(BAD) }
            }
        }
    };
}
kinds! {
    RequestSealTarget=0x8000, InvitationCapability=0x8001, PreludeSeed=0x8002, ResponderSeed=0x8003, Prelude=0x800b,
    BootstrapInstance=0x800c, EncryptedContent=0x8012, ReplyPublicKey=0x8027,
    PublicKeyMaterial=0x8029, ReleaseItemCore=0x8100, ReleaseItem=0x8101,
    SenderControlContinuity=0x8102, ReserveRelease=0x8103, ReleaseMarker=0x8104,
    MessageHeader=0x8105, MessageEnvelope=0x8106, PskId=0x8107,
    RevisionManifestCore=0x8108, RevisionManifest=0x8109, CheckpointCore=0x810a, Checkpoint=0x810b,
    DeviceRotationCore=0x810c, DeviceRotationCert=0x810d,
    AccountInternalHeader=0x810e, AccountInternalPayloadCore=0x810f, AccountInternalPayload=0x8110,
    AccountInternalEnvelope=0x8111,
    LoginChallenge=0x8112, LoginProofCore=0x8113, LoginProof=0x8114,
    CheckpointLeaf=0x8115, CheckpointNode=0x8116,
    KdfInfo=0x8117, ContributionPlaintext=0x8118, ContributionHeader=0x8119,
    BootstrapContributionPlaintext=0x811a, BootstrapContributionHeader=0x811b,
    RemovalRecordCore=0x811c, RemovalRecord=0x811d,
    LoginSharePlaintext=0x811e, LoginChallengeHeader=0x811f,
    RelayRequest=0x8120, RelayResponse=0x8121, Ref=0x8122, SubmitResult=0x8123,
    Fetch=0x8124, PageHeader=0x8125, SequencedEntry=0x8126, Upload=0x8127,
    UploadResult=0x8128, HighWater=0x8129, Cursor=0x812a, Settings=0x812b,
    SinkFlag=0x812c, RouteAssignment=0x812d,
    LargeContentRef=0x8130, ChunkAad=0x8131, CapabilityPointer=0x8132,
    RequestMessageHeader=0x8133, RequestMessage=0x8134, RequestMessageEnvelope=0x8135,
    LcLeaf=0x8136, LcNode=0x8137, ProvisioningIdentityBinding=0x8138,
}
impl Kind {
    /// V2-VER-004: changed W layouts and the A6 `LoginChallengeCore` (A.14a) take 0x8001.
    pub const fn schema(self) -> u16 {
        if matches!(self, Self::EncryptedContent | Self::LoginChallenge) {
            0x8001
        } else {
            0x8000
        }
    }
    /// True for cores that use ObjectDigestFrame exclusively.
    pub const fn hash_only(self) -> bool {
        matches!(self.framing(), Framing::Digest)
    }

    /// Whether a kind has ObjectDigestFrame framing in the spec.
    pub const fn supports_digest_frame(self) -> bool {
        matches!(self.framing(), Framing::Digest | Framing::Both)
    }

    pub const fn is_container(self) -> bool {
        matches!(self, Self::RelayRequest | Self::RelayResponse)
    }

    // The spec declares framing even for kinds whose body codecs are pending.
    const fn framing(self) -> Framing {
        match self {
            Self::ProvisioningIdentityBinding
            | Self::DeviceRotationCore
            | Self::MessageHeader
            | Self::LoginChallengeHeader
            | Self::LoginProofCore
            | Self::ReleaseItemCore
            | Self::ContributionHeader
            | Self::BootstrapContributionHeader
            | Self::PreludeSeed
            | Self::ResponderSeed
            | Self::Prelude
            | Self::BootstrapInstance
            | Self::ReplyPublicKey
            | Self::SenderControlContinuity
            | Self::RevisionManifestCore
            | Self::CheckpointCore
            | Self::AccountInternalHeader
            | Self::AccountInternalPayloadCore
            | Self::CheckpointLeaf
            | Self::CheckpointNode
            | Self::RemovalRecordCore
            | Self::RequestMessageHeader
            | Self::LcLeaf
            | Self::LcNode => Framing::Digest,

            Self::RequestSealTarget
            | Self::InvitationCapability
            | Self::PublicKeyMaterial
            | Self::ReleaseMarker
            | Self::ReserveRelease => Framing::Both,

            Self::EncryptedContent
            | Self::ReleaseItem
            | Self::MessageEnvelope
            | Self::PskId
            | Self::RevisionManifest
            | Self::Checkpoint
            | Self::DeviceRotationCert
            | Self::AccountInternalPayload
            | Self::AccountInternalEnvelope
            | Self::LoginChallenge
            | Self::LoginProof
            | Self::KdfInfo
            | Self::ContributionPlaintext
            | Self::BootstrapContributionPlaintext
            | Self::RemovalRecord
            | Self::LoginSharePlaintext
            | Self::RelayRequest
            | Self::RelayResponse
            | Self::Ref
            | Self::SubmitResult
            | Self::Fetch
            | Self::PageHeader
            | Self::SequencedEntry
            | Self::Upload
            | Self::UploadResult
            | Self::HighWater
            | Self::Cursor
            | Self::Settings
            | Self::SinkFlag
            | Self::RouteAssignment
            | Self::LargeContentRef
            | Self::ChunkAad
            | Self::CapabilityPointer
            | Self::RequestMessage
            | Self::RequestMessageEnvelope => Framing::Transmitted,
        }
    }

    /// V2-VER-008: A.20 uses the request tuple in both builds. Retained W kinds,
    /// including RequestSealTarget, bind the selected relationship profile.
    pub(super) const fn tuple(self) -> &'static [u8; 8] {
        const REQUEST_TUPLE: [u8; 8] = [0x80, 0x01, 0x80, 0x01, 0x80, 0x03, 0x00, 0x01];
        match self {
            Self::RequestMessageHeader | Self::RequestMessage | Self::RequestMessageEnvelope => {
                &REQUEST_TUPLE
            }
            _ => &SelectedWireProfile::TUPLE,
        }
    }

    /// The signed core type and the fixed proof/digest trailer width (V2-CRY-005).
    pub(super) const fn signed_wrapper(self) -> Option<(Self, usize)> {
        const PROOF: usize = crate::HYBRID_SIGNATURE_SET_LEN;
        const DIGEST: usize = 48;
        match self {
            Self::ReleaseItem => Some((Self::ReleaseItemCore, PROOF + DIGEST)),
            Self::DeviceRotationCert => Some((Self::DeviceRotationCore, 2 * PROOF + DIGEST)),
            Self::LoginProof => Some((Self::LoginProofCore, PROOF + DIGEST)),
            _ => None,
        }
    }
}

enum Framing {
    Transmitted,
    Digest,
    Both,
}
