#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "production panic restrictions do not apply to test fixtures and assertions"
)]
use super::*;
use sha2::{Digest as _, Sha384};
use std::collections::BTreeSet;
pub(crate) const ORACLE_BYTES: &[u8] =
    include_bytes!("../../../test-vectors/conformance/ed25519_parity/ed25519_oracle.json");
const EXPECTED_ORACLE_SHA384: &str =
    "86e4019723ffd58b6c12e52895ce05b523eb6b9660cdc00ffe3297892fbe832885f35b27c870c1ab090f97f3815bf45d";
const EXPECTED_CASE_COUNT: usize = 47;

#[derive(Debug)]
pub(crate) struct Baseline {
    pub(crate) public_key: [u8; 32],
    pub(crate) message: Vec<u8>,
    pub(crate) signature: [u8; 64],
}

#[derive(Debug)]
pub(crate) struct OracleCase {
    pub(crate) id: String,
    mutation: String,
    value: Vec<u8>,
    offset: usize,
    xor: u8,
    pub(crate) expected_accept: bool,
}

#[test]
fn shared_oracle_matches_strict_rust_acceptance() {
    let (baseline, cases) = parse_oracle(ORACLE_BYTES).expect("oracle must be canonical");
    assert_eq!(cases.len(), EXPECTED_CASE_COUNT);

    for case in cases {
        let mut public_key = baseline.public_key;
        let mut message = baseline.message.clone();
        let mut signature = baseline.signature;
        apply_mutation(&case, &mut public_key, &mut message, &mut signature)
            .unwrap_or_else(|error| panic!("{}: {error}", case.id));

        let accepted = StrictEd25519PublicKey::parse(&public_key)
            .and_then(|key| key.verify(&message, &signature))
            .is_ok();
        assert_eq!(accepted, case.expected_accept, "case {}", case.id);
    }
}

#[test]
fn oracle_digest_rejects_any_byte_change() {
    let mut changed = ORACLE_BYTES.to_vec();
    let index = changed
        .iter()
        .position(|byte| *byte == b'p')
        .expect("oracle contains a p byte");
    changed[index] = b'q';
    assert!(parse_oracle(&changed).is_err());
}

pub(crate) fn parse_oracle(bytes: &[u8]) -> Result<(Baseline, Vec<OracleCase>), String> {
    let digest = hex_encode(&Sha384::digest(bytes));
    if digest != EXPECTED_ORACLE_SHA384 {
        return Err(format!("oracle SHA-384 mismatch: {digest}"));
    }

    let text = core::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != EXPECTED_CASE_COUNT + 11
        || lines[0] != "{"
        || lines[1] != "  \"format\": \"sigrelay.m8-023.ed25519-provider-parity-oracle.v1\","
        || lines[2] != "  \"case_count\": 47,"
        || lines[3] != "  \"baseline\": {"
        || lines[7] != "  },"
        || lines[8] != "  \"cases\": ["
        || lines[lines.len() - 2] != "  ]"
        || lines[lines.len() - 1] != "}"
    {
        return Err("oracle envelope is not canonical".to_owned());
    }

    let public_key = parse_named_hex_line(lines[4], "public_key_hex", true)?;
    let message = parse_named_hex_line(lines[5], "message_hex", true)?;
    let signature = parse_named_hex_line(lines[6], "signature_hex", false)?;
    let baseline = Baseline {
        public_key: public_key
            .try_into()
            .map_err(|_| "baseline public key width".to_owned())?,
        message,
        signature: signature
            .try_into()
            .map_err(|_| "baseline signature width".to_owned())?,
    };

    let mut cases = Vec::with_capacity(EXPECTED_CASE_COUNT);
    let mut ids = BTreeSet::new();
    for (case_index, raw_line) in lines[9..lines.len() - 2].iter().enumerate() {
        let should_have_comma = case_index + 1 != EXPECTED_CASE_COUNT;
        let line = if should_have_comma {
            raw_line
                .strip_suffix(',')
                .ok_or_else(|| "missing case comma".to_owned())?
        } else {
            if raw_line.ends_with(',') {
                return Err("trailing final case comma".to_owned());
            }
            raw_line
        };
        let case = parse_case_line(line)?;
        if !ids.insert(case.id.clone()) {
            return Err(format!("duplicate case id: {}", case.id));
        }
        cases.push(case);
    }
    if cases.len() != EXPECTED_CASE_COUNT {
        return Err("case count mismatch".to_owned());
    }

    Ok((baseline, cases))
}

fn parse_named_hex_line(line: &str, name: &str, trailing_comma: bool) -> Result<Vec<u8>, String> {
    let prefix = format!("    \"{name}\": \"");
    let suffix = if trailing_comma { "\"," } else { "\"" };
    let value = line
        .strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .ok_or_else(|| format!("invalid baseline field {name}"))?;
    decode_hex(value)
}

fn parse_case_line(line: &str) -> Result<OracleCase, String> {
    let line = line
        .strip_prefix("    {\"id\":\"")
        .and_then(|value| value.strip_suffix("\"}"))
        .ok_or_else(|| "invalid case envelope".to_owned())?;
    let (id, line) = split_once(line, "\",\"mutation\":\"")?;
    let (mutation, line) = split_once(line, "\",\"value_hex\":\"")?;
    let (value_hex, line) = split_once(line, "\",\"offset\":")?;
    let (offset, line) = split_once(line, ",\"xor\":")?;
    let (xor, expected) = split_once(line, ",\"expected\":\"")?;
    let expected_accept = match expected {
        "accept" => true,
        "reject" => false,
        _ => return Err("unknown expected result".to_owned()),
    };
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err("invalid case id".to_owned());
    }

    Ok(OracleCase {
        id: id.to_owned(),
        mutation: mutation.to_owned(),
        value: decode_hex(value_hex)?,
        offset: offset.parse::<usize>().map_err(|error| error.to_string())?,
        xor: xor.parse::<u8>().map_err(|error| error.to_string())?,
        expected_accept,
    })
}

fn split_once<'a>(value: &'a str, delimiter: &str) -> Result<(&'a str, &'a str), String> {
    value
        .split_once(delimiter)
        .ok_or_else(|| format!("missing delimiter {delimiter}"))
}

pub(crate) fn apply_mutation(
    case: &OracleCase,
    public_key: &mut [u8; 32],
    message: &mut [u8],
    signature: &mut [u8; 64],
) -> Result<(), String> {
    match case.mutation.as_str() {
        "none" if case.value.is_empty() && case.offset == 0 && case.xor == 0 => Ok(()),
        "replace_public_key" if case.offset == 0 && case.xor == 0 => {
            if case.value.len() != public_key.len() {
                return Err("replacement public-key width".to_owned());
            }
            public_key.copy_from_slice(&case.value);
            Ok(())
        }
        "replace_r" if case.offset == 0 && case.xor == 0 => {
            if case.value.len() != 32 {
                return Err("replacement R width".to_owned());
            }
            signature[..32].copy_from_slice(&case.value);
            Ok(())
        }
        "replace_s" if case.offset == 0 && case.xor == 0 => {
            if case.value.len() != 32 {
                return Err("replacement S width".to_owned());
            }
            signature[32..].copy_from_slice(&case.value);
            Ok(())
        }
        "xor_message" if case.value.is_empty() && case.xor != 0 => {
            let byte = message
                .get_mut(case.offset)
                .ok_or_else(|| "message mutation offset".to_owned())?;
            *byte ^= case.xor;
            Ok(())
        }
        "xor_signature" if case.value.is_empty() && case.xor != 0 => {
            let byte = signature
                .get_mut(case.offset)
                .ok_or_else(|| "signature mutation offset".to_owned())?;
            *byte ^= case.xor;
            Ok(())
        }
        _ => Err(format!(
            "unknown or noncanonical mutation: {}",
            case.mutation
        )),
    }
}

pub(crate) fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if !value.len().is_multiple_of(2) {
        return Err("odd hex width".to_owned());
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = decode_nibble(pair[0])?;
            let low = decode_nibble(pair[1])?;
            Ok((high << 4) | low)
        })
        .collect()
}

fn decode_nibble(value: u8) -> Result<u8, String> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        _ => Err("noncanonical hex".to_owned()),
    }
}

pub(crate) fn hex_encode(value: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(value.len() * 2);
    for byte in value {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}
