//! K1 structural decoder proofs. All inputs are synthetic public bytes.
mod canonical;
mod profile;

use crate::codec::Kind;
use crate::HybridSignatureSet;

const MAX_INPUT: usize = 32_768;

fn bounded_input<const N: usize>(bytes: &[u8; N]) -> &[u8] {
    &bytes[..bounded_length(N)]
}

fn bounded_length(maximum: usize) -> usize {
    let length = usize::from(kani::any::<u16>());
    kani::assume(length <= maximum);
    length
}

fn cover_widths<const WIDTH: usize>(length: usize, accepted: bool) {
    kani::cover!(length < WIDTH && !accepted, "short input rejected");
    kani::cover!(length > WIDTH && !accepted, "long input rejected");
    kani::cover!(length == MAX_INPUT && !accepted, "maximum input rejected");
}

// Keep the wrong-length domain separate so the exact-width proof does not
// encode large backing arrays along with the typed value and its components.
fn prove_wrong_width<const WIDTH: usize>(accepts: impl FnOnce(&[u8]) -> bool) {
    let bytes: [u8; MAX_INPUT] = kani::any();
    let input = bounded_input(&bytes);
    if input.len() != WIDTH {
        let accepted = accepts(input);
        assert!(!accepted);
        cover_widths::<WIDTH>(input.len(), accepted);
    }
}

#[kani::proof]
#[kani::unwind(3)]
fn hybrid_signature_set_wrong_width() {
    prove_wrong_width::<3377>(|input| HybridSignatureSet::parse_exact(input).is_ok());
}

#[kani::proof]
#[kani::unwind(3)]
fn hybrid_signature_set() {
    const WIDTH: usize = 3377;
    let input: [u8; WIDTH] = kani::any();
    let first_tag_ok = input[..2] == [0, 1];
    let second_tag_ok = input[66..68] == [0, 2];
    let result = HybridSignatureSet::parse_exact(&input);
    assert_eq!(result.is_ok(), first_tag_ok && second_tag_ok);
    // One independent symbolic index checks every position without a byte loop.
    let index = usize::from(kani::any::<u16>());
    if let Ok(signature) = result {
        if index < WIDTH {
            assert_eq!(signature.encode()[index], input[index]);
        }
    }
    let accepted = result.is_ok();
    kani::cover!(accepted, "valid tags and exact width accepted");
    kani::cover!(
        !accepted && !first_tag_ok && second_tag_ok,
        "first tag rejected independently"
    );
    kani::cover!(
        !accepted && first_tag_ok && !second_tag_ok,
        "second tag rejected independently"
    );
    kani::cover!(
        !accepted && !first_tag_ok && !second_tag_ok,
        "both tags wrong rejected"
    );

    let ed25519: [u8; 64] = kani::any();
    let ml_dsa_65: [u8; 3309] = kani::any();
    let value = HybridSignatureSet::from_provider_components(ed25519, ml_dsa_65);
    let encoded = value.encode();
    assert!(encoded[..2] == [0, 1] && encoded[66..68] == [0, 2]);
    if index < 64 {
        assert_eq!(encoded[2 + index], ed25519[index]);
    }
    if index < 3309 {
        assert_eq!(encoded[68 + index], ml_dsa_65[index]);
    }
    let decoded = HybridSignatureSet::parse_exact(&encoded);
    assert!(decoded.is_ok());
    if let Ok(decoded) = decoded {
        if index < WIDTH {
            assert_eq!(decoded.encode()[index], encoded[index]);
        }
    }
}

#[kani::proof]
#[kani::unwind(2)]
fn kind() {
    let discriminant: u16 = kani::any();
    // Handwritten registry for c5ce7f8f: all Kind::try_from successes,
    // including registered kinds that Core rejects.
    let expected = match discriminant {
        0x8000 => Some(Kind::RequestSealTarget),
        0x8001 => Some(Kind::InvitationCapability),
        0x8002 => Some(Kind::PreludeSeed),
        0x8003 => Some(Kind::ResponderSeed),
        0x800b => Some(Kind::Prelude),
        0x800c => Some(Kind::BootstrapInstance),
        0x8012 => Some(Kind::EncryptedContent),
        0x8027 => Some(Kind::ReplyPublicKey),
        0x8029 => Some(Kind::PublicKeyMaterial),
        0x8100 => Some(Kind::ReleaseItemCore),
        0x8101 => Some(Kind::ReleaseItem),
        0x8102 => Some(Kind::SenderControlContinuity),
        0x8103 => Some(Kind::ReserveRelease),
        0x8104 => Some(Kind::ReleaseMarker),
        0x8105 => Some(Kind::MessageHeader),
        0x8106 => Some(Kind::MessageEnvelope),
        0x8107 => Some(Kind::PskId),
        0x8108 => Some(Kind::RevisionManifestCore),
        0x8109 => Some(Kind::RevisionManifest),
        0x810a => Some(Kind::CheckpointCore),
        0x810b => Some(Kind::Checkpoint),
        0x810c => Some(Kind::DeviceRotationCore),
        0x810d => Some(Kind::DeviceRotationCert),
        0x810e => Some(Kind::AccountInternalHeader),
        0x810f => Some(Kind::AccountInternalPayloadCore),
        0x8110 => Some(Kind::AccountInternalPayload),
        0x8111 => Some(Kind::AccountInternalEnvelope),
        0x8112 => Some(Kind::LoginChallenge),
        0x8113 => Some(Kind::LoginProofCore),
        0x8114 => Some(Kind::LoginProof),
        0x8115 => Some(Kind::CheckpointLeaf),
        0x8116 => Some(Kind::CheckpointNode),
        0x8117 => Some(Kind::KdfInfo),
        0x8118 => Some(Kind::ContributionPlaintext),
        0x8119 => Some(Kind::ContributionHeader),
        0x811a => Some(Kind::BootstrapContributionPlaintext),
        0x811b => Some(Kind::BootstrapContributionHeader),
        0x811c => Some(Kind::RemovalRecordCore),
        0x811d => Some(Kind::RemovalRecord),
        0x811e => Some(Kind::LoginSharePlaintext),
        0x811f => Some(Kind::LoginChallengeHeader),
        0x8120 => Some(Kind::RelayRequest),
        0x8121 => Some(Kind::RelayResponse),
        0x8122 => Some(Kind::Ref),
        0x8123 => Some(Kind::SubmitResult),
        0x8124 => Some(Kind::Fetch),
        0x8125 => Some(Kind::PageHeader),
        0x8126 => Some(Kind::SequencedEntry),
        0x8127 => Some(Kind::Upload),
        0x8128 => Some(Kind::UploadResult),
        0x8129 => Some(Kind::HighWater),
        0x812a => Some(Kind::Cursor),
        0x812b => Some(Kind::Settings),
        0x812c => Some(Kind::SinkFlag),
        0x812d => Some(Kind::RouteAssignment),
        0x8130 => Some(Kind::LargeContentRef),
        0x8131 => Some(Kind::ChunkAad),
        0x8132 => Some(Kind::CapabilityPointer),
        0x8133 => Some(Kind::RequestMessageHeader),
        0x8134 => Some(Kind::RequestMessage),
        0x8135 => Some(Kind::RequestMessageEnvelope),
        0x8136 => Some(Kind::LcLeaf),
        0x8137 => Some(Kind::LcNode),
        0x8138 => Some(Kind::ProvisioningIdentityBinding),
        _ => None,
    };
    let result = Kind::try_from(discriminant);
    assert_eq!(result.ok(), expected);
    if let Some(value) = expected {
        assert_eq!(value as u16, discriminant);
        assert!(Kind::try_from(value as u16) == Ok(value));
    }
    kani::cover!(result.is_ok(), "registered kind accepted");
    kani::cover!(discriminant == 0 && result.is_err(), "zero kind rejected");
    kani::cover!(
        discriminant == u16::MAX && result.is_err(),
        "maximum reserved kind rejected"
    );
    kani::cover!(
        discriminant == 0x8004 && result.is_err(),
        "unregistered kind gap rejected"
    );
}
