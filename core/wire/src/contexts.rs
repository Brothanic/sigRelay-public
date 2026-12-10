//! Exact C frame layouts for the two U3 HPKE rows and LOGIN's signature row.
//! All context selectors are fixed here; key binding digests come from verified state.
use crate::{
    codec::{Boundary, Core, Kind},
    Error, SelectedWireProfile as Profile,
};
const BAD: Error = Error::NonCanonicalEncoding;
fn nonzero(input: &[u8]) -> Result<(), Error> {
    if input.iter().any(|b| *b != 0) {
        Ok(())
    } else {
        Err(BAD)
    }
}
fn parts<const N: usize>(pieces: &[&[u8]]) -> Result<[u8; N], Error> {
    let mut out = [0; N];
    let mut offset = 0usize;
    for piece in pieces {
        let end = offset.checked_add(piece.len()).ok_or(BAD)?;
        out.get_mut(offset..end).ok_or(BAD)?.copy_from_slice(piece);
        offset = end;
    }
    if offset != N {
        return Err(BAD);
    }
    Ok(out)
}
fn prefix(frame: u16, kind: Kind, body: u32) -> [u8; 16] {
    let mut out = [0; 16];
    for (dst, src) in out.iter_mut().zip(
        b"SRB1"
            .iter()
            .copied()
            .chain(1u16.to_be_bytes())
            .chain(frame.to_be_bytes())
            .chain((kind as u16).to_be_bytes())
            .chain(kind.schema().to_be_bytes())
            .chain(body.to_be_bytes()),
    ) {
        *dst = src;
    }
    out
}
/// Metadata shared by header, HPKE info and PSK id. Values never select a private key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MessageHeader {
    pub context: [u8; 32],
    pub direction: u16,
    pub item: [u8; 48],
    pub slot: u16,
    pub key_id: [u8; 32],
    pub k_p0: u64,
    pub k_p1: u64,
    pub sender_generation: u64,
    pub logical_id: [u8; 32],
    pub attempt_id: [u8; 32],
    pub deadline: u64,
    pub bucket: u16,
}
impl MessageHeader {
    pub fn decode(core: &Core<'_>) -> Result<Self, Error> {
        if core.kind() != Kind::MessageHeader {
            return Err(BAD);
        }
        let mut r = Read(core.body());
        r.take(8)?;
        Ok(Self {
            context: r.array()?,
            direction: r.u16()?,
            item: r.array()?,
            slot: r.u16()?,
            key_id: r.array()?,
            k_p0: r.u64()?,
            k_p1: r.u64()?,
            sender_generation: r.u64()?,
            logical_id: r.array()?,
            attempt_id: r.array()?,
            deadline: r.u64()?,
            bucket: {
                r.u16()?;
                r.u16()?
            },
        })
    }
    pub fn encode(&self, b: Boundary<'_>) -> Result<[u8; 224], Error> {
        let out = parts(&[
            &Profile::TUPLE,
            &self.context,
            &self.direction.to_be_bytes(),
            &self.item,
            &self.slot.to_be_bytes(),
            &self.key_id,
            &self.k_p0.to_be_bytes(),
            &self.k_p1.to_be_bytes(),
            &self.sender_generation.to_be_bytes(),
            &self.logical_id,
            &self.attempt_id,
            &self.deadline.to_be_bytes(),
            &0x8001u16.to_be_bytes(),
            &self.bucket.to_be_bytes(),
        ])?;
        Core::decode(Kind::MessageHeader, &out, b)?;
        Ok(out)
    }
    pub fn psk_id(&self, b: Boundary<'_>) -> Result<[u8; 72], Error> {
        self.encode(b)?;
        let body = parts::<56>(&[
            &Profile::TUPLE,
            &self.context,
            &self.k_p0.to_be_bytes(),
            &self.k_p1.to_be_bytes(),
        ])?;
        let core = Core::decode(Kind::PskId, &body, b)?;
        let mut out = [0; 72];
        core.encode_into(&mut out)?;
        Ok(out)
    }
    pub fn info(&self, binding: &[u8; 48], b: Boundary<'_>) -> Result<[u8; 182], Error> {
        self.encode(b)?;
        info(
            Info {
                kind: Kind::EncryptedContent,
                purpose: 0x8006,
                scope: 0x8003,
                id: &self.context,
                direction: self.direction,
                operation: &self.attempt_id,
                role: 0x8003,
                key: &self.key_id,
                generation: 1,
            },
            binding,
        )
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoginHeader {
    pub device: [u8; 32],
    pub challenge: [u8; 32],
    pub share_key_id: [u8; 32],
    pub generation: u64,
    pub expires_at: u64,
}
impl LoginHeader {
    pub fn decode(core: &Core<'_>) -> Result<Self, Error> {
        if core.kind() != Kind::LoginChallengeHeader {
            return Err(BAD);
        }
        let mut r = Read(core.body());
        r.take(40)?;
        Ok(Self {
            device: r.array()?,
            challenge: r.array()?,
            share_key_id: r.array()?,
            generation: r.u64()?,
            expires_at: r.u64()?,
        })
    }
    pub fn encode(&self, b: Boundary<'_>) -> Result<[u8; 152], Error> {
        let out = parts(&[
            &Profile::TUPLE,
            b.environment_id,
            &self.device,
            &self.challenge,
            &self.share_key_id,
            &self.generation.to_be_bytes(),
            &self.expires_at.to_be_bytes(),
        ])?;
        Core::decode(Kind::LoginChallengeHeader, &out, b)?;
        Ok(out)
    }
    /// A.14a `LoginChallengeCore` (A6) visible fields: this header without
    /// `share_key_id` and `share_generation`, followed only by `sealed_secret`.
    pub fn challenge_fields(&self, b: Boundary<'_>) -> Result<[u8; 112], Error> {
        self.encode(b)?;
        parts(&[
            &Profile::TUPLE,
            b.environment_id,
            &self.device,
            &self.challenge,
            &self.expires_at.to_be_bytes(),
        ])
    }
    /// V2-WIRE-015/V2-CRY-011 (A6): rebuild the header of one candidate generation from
    /// a validated challenge and that candidate's own verified share key id and generation.
    pub fn for_candidate(
        challenge: &Core<'_>,
        share_key_id: [u8; 32],
        generation: u64,
    ) -> Result<Self, Error> {
        if challenge.kind() != Kind::LoginChallenge {
            return Err(BAD);
        }
        let mut r = Read(challenge.body());
        r.take(40)?;
        Ok(Self {
            device: r.array()?,
            challenge: r.array()?,
            share_key_id,
            generation,
            expires_at: r.u64()?,
        })
    }
    pub fn info(&self, binding: &[u8; 48], b: Boundary<'_>) -> Result<[u8; 182], Error> {
        self.encode(b)?;
        info(
            Info {
                kind: Kind::LoginSharePlaintext,
                purpose: 0x800a,
                scope: 0x8004,
                id: &self.device,
                direction: 0x8302,
                operation: &self.challenge,
                role: 0x8005,
                key: &self.share_key_id,
                generation: self.generation,
            },
            binding,
        )
    }
}
struct Info<'a> {
    kind: Kind,
    purpose: u16,
    scope: u16,
    id: &'a [u8; 32],
    direction: u16,
    operation: &'a [u8; 32],
    role: u16,
    key: &'a [u8; 32],
    generation: u64,
}
fn info(i: Info<'_>, binding: &[u8; 48]) -> Result<[u8; 182], Error> {
    nonzero(binding)?;
    parts(&[
        &prefix(3, i.kind, 166),
        Profile::TUPLE.get(..6).ok_or(BAD)?,
        &i.purpose.to_be_bytes(),
        &i.scope.to_be_bytes(),
        i.id,
        &i.direction.to_be_bytes(),
        i.operation,
        &i.role.to_be_bytes(),
        i.key,
        &i.generation.to_be_bytes(),
        binding,
    ])
}
/// Caller recomputes this digest over the exact validated header's ObjectDigestFrame.
pub fn hpke_aad(header: &Core<'_>, digest: &[u8; 48]) -> Result<[u8; 72], Error> {
    let purpose: u16 = match header.kind() {
        Kind::MessageHeader => 0x8006,
        Kind::LoginChallengeHeader => 0x800a,
        _ => return Err(BAD),
    };
    nonzero(digest)?;
    parts(&[
        &prefix(4, header.kind(), 56),
        Profile::TUPLE.get(..6).ok_or(BAD)?,
        &purpose.to_be_bytes(),
        digest,
    ])
}
/// Expected-context LOGIN signing/verification input, never chosen by a transmitted proof.
pub fn login_tbs(
    device: &[u8; 32],
    keyset: &[u8; 32],
    generation: u64,
    digest: &[u8; 48],
) -> Result<[u8; 152], Error> {
    auth_tbs(
        Kind::LoginProofCore,
        0x8414,
        device,
        keyset,
        generation,
        digest,
    )
}
/// A.12: both generations sign the same core with their own expected key tuple.
pub fn rotation_tbs(
    device: &[u8; 32],
    keyset: &[u8; 32],
    generation: u64,
    digest: &[u8; 48],
) -> Result<[u8; 152], Error> {
    auth_tbs(
        Kind::DeviceRotationCore,
        0x8412,
        device,
        keyset,
        generation,
        digest,
    )
}
fn auth_tbs(
    kind: Kind,
    purpose: u16,
    device: &[u8; 32],
    keyset: &[u8; 32],
    generation: u64,
    digest: &[u8; 48],
) -> Result<[u8; 152], Error> {
    nonzero(device)?;
    nonzero(keyset)?;
    nonzero(digest)?;
    if generation == 0 {
        return Err(BAD);
    }
    parts(&[
        &prefix(2, kind, 136),
        Profile::TUPLE.get(..6).ok_or(BAD)?,
        &0x8000u16.to_be_bytes(),
        &purpose.to_be_bytes(),
        &0x8004u16.to_be_bytes(),
        device,
        &0x8302u16.to_be_bytes(),
        &0x8507u16.to_be_bytes(),
        keyset,
        &generation.to_be_bytes(),
        digest,
    ])
}
/// Bounded, allocation-free read access for the owning codecs' typed views.
struct Read<'a>(&'a [u8]);
impl<'a> Read<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (a, b) = self.0.split_at_checked(n).ok_or(BAD)?;
        self.0 = b;
        Ok(a)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.take(N)?.try_into().map_err(|_| BAD)
    }
    fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_be_bytes(self.array()?))
    }
    fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_be_bytes(self.array()?))
    }
}

#[cfg(test)]
mod tests;
