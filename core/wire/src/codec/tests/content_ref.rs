//! A.6 schema 0x8001 carries the bare A.18 large-content reference in PROTO only
//! (V2-WIRE-006, V2-WIRE-019, V2-LC-005, V2-LC-007, V2-ENC-003).
use super::*;

/// The accepted A.18 fields in order, so that each refusal case changes exactly one of them.
fn reference_fields() -> Vec<Vec<u8>> {
    vec![
        SelectedWireProfile::TUPLE.to_vec(),
        be16(0x9021),
        vec![1; 32], // Content id
        vec![2; 32], // Synthetic content key
        vec![3; 48], // Fingerprint
        be64(123),
        be32(65_536),
        be32(1),
        bytes(b"text/plain"),
        be16(1), // Absent file name
    ]
}
const FILE_NAME: usize = 9;

fn bytes(value: &[u8]) -> Vec<u8> {
    let mut out = be32(u32::try_from(value.len()).unwrap());
    out.extend(value);
    out
}
fn be16(value: u16) -> Vec<u8> {
    value.to_be_bytes().to_vec()
}
fn be32(value: u32) -> Vec<u8> {
    value.to_be_bytes().to_vec()
}
fn be64(value: u64) -> Vec<u8> {
    value.to_be_bytes().to_vec()
}
/// Opt present (`0x0002`) followed by the Bytes<255> file name.
fn present(name: &[u8]) -> Vec<u8> {
    [be16(2), bytes(name)].concat()
}

/// The A.6 frame whose payload is exactly `reference`, in the minimal 256 bucket.
fn content(reference: &[u8]) -> Vec<u8> {
    let mut padded = reference.to_vec();
    assert!(padded.len() <= 256);
    padded.resize(256, 0);
    let mut body = SelectedWireProfile::TUPLE.to_vec();
    body.extend(0x8001u16.to_be_bytes());
    body.extend([4; 32]); // Logical payload id
    body.extend(0u64.to_be_bytes());
    body.extend(u32::try_from(reference.len()).unwrap().to_be_bytes());
    body.extend(0x8700u16.to_be_bytes());
    body.extend(256u32.to_be_bytes());
    body.extend(padded);
    frame(Kind::EncryptedContent, &body)
}

fn decode(fields: &[Vec<u8>]) -> Result<Kind, Error> {
    Object::decode(&content(&fields.concat()), boundary()).map(|object| object.core().kind())
}

#[test]
fn a6_large_content_ref_accepted_only_in_proto() {
    let expected = if cfg!(feature = "v2-dev-2-proto") {
        Ok(Kind::EncryptedContent)
    } else {
        Err(BAD)
    };
    assert_eq!(decode(&reference_fields()), expected);
    let mut named = reference_fields();
    named[FILE_NAME] = present(b"notes.txt");
    assert_eq!(decode(&named), expected, "a present file name");
}

#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn a6_large_content_ref_refuses_each_invalid_field() {
    // Indices into reference_fields().
    const TUPLE: usize = 0;
    const CONTENT_KIND: usize = 1;
    const CONTENT_ID: usize = 2;
    const FINGERPRINT: usize = 4;
    const PLAINTEXT_LENGTH: usize = 5;
    const CHUNK_SIZE: usize = 6;
    const CHUNK_COUNT: usize = 7;
    const MEDIA_TYPE: usize = 8;
    // The default profile's tuple; this test runs only in PROTO.
    let other_tuple = [0x00, 0x01, 0x00, 0x03, 0x80, 0x03, 0x00, 0x01];
    assert_ne!(other_tuple, SelectedWireProfile::TUPLE);
    // A nested outer prefix: the first 16 octets of an A.6 frame, then the reference itself.
    let mut nested = content(&reference_fields().concat())[..16].to_vec();
    assert_eq!(nested[..4], *b"SRB1");
    nested.extend(SelectedWireProfile::TUPLE);
    // An absent file name, then one more octet that payload_length still covers.
    let trailing = [be16(1), vec![0x5a]].concat();
    let cases = vec![
        ("other profile tuple", TUPLE, other_tuple.to_vec()),
        ("nested outer prefix", TUPLE, nested),
        ("content kind 0x9023", CONTENT_KIND, be16(0x9023)),
        ("zero content id", CONTENT_ID, vec![0; 32]),
        ("zero fingerprint", FINGERPRINT, vec![0; 48]),
        ("plaintext length 0", PLAINTEXT_LENGTH, be64(0)),
        ("chunk size 65,535", CHUNK_SIZE, be32(65_535)),
        ("chunk count 2 for 123 octets", CHUNK_COUNT, be32(2)),
        ("upper-case type", MEDIA_TYPE, bytes(b"Text/plain")),
        ("parameter", MEDIA_TYPE, bytes(b"text/plain;x=y")),
        ("second slash", MEDIA_TYPE, bytes(b"a/b/c")),
        ("empty type", MEDIA_TYPE, bytes(b"/plain")),
        ("Opt discriminator 3", FILE_NAME, be16(3)),
        ("trailing octet", FILE_NAME, trailing),
        ("invalid UTF-8 file name", FILE_NAME, present(b"\xff")),
    ];
    for (name, field, value) in cases {
        let mut fields = reference_fields();
        assert_ne!(fields[field], value, "{name} changes its field");
        fields[field] = value;
        let expected = if name.starts_with("invalid UTF-8") {
            Error::InvalidUtf8
        } else {
            BAD
        };
        assert_eq!(decode(&fields), Err(expected), "{name}");
    }
}
