//! STORE-ACTIVATION L5 (C6a): the segmented root `root.enc` (design §1.2, §1.9, §1.15; API freeze
//! §§5, 6 and 9). SRV2ENC v3 is the reference root and v4 the network root. Both carry two AEAD
//! sections under `K_root`: H (the seven heads of every view and the S digest) and S (authority,
//! the SRV2MSG v2 view states, the v4 bundle revision and the receive-section frame).
//!
//! Decoding keeps today's discipline: every count and length is bounded against the remaining
//! input before allocating, no trailing bytes, and the whole account is validated after decoding.
//! Outer recognition is read-only. Lifecycle Open must also authenticate H/S and validate
//! the understood account under its guards before allowing any durability operation. The
//! low-level ambiguous settle syncs first and requires prior Open classification. Refused
//! publication can leave staging bytes that require settle.
//!
//! Dormant: only the L5 tests call it until L6 wires the account.
use crate::pending::{PendingEntry, PendingHead, ENTRY_LEN, MAX_ROWS};
use crate::reader::Reader;
use crate::{log, trie, Error, P};
use sigrelay_protocol::messaging::{valid_id, Position, ReceiveCore};
use zeroize::Zeroizing;

#[cfg(any(test, feature = "test-memory"))]
pub mod memory;
mod publish;
mod seal;
pub use publish::{create, publish, read, settle, Opened, PublishError};
pub use seal::{guard, open, recognize, seal, Subkeys, Unsealed};

/// The root and its staging copy (design §1.1).
pub const ROOT: &str = "root.enc";
pub const NEXT: &str = "root.next";
/// The 82-byte Create/Reset guard.
pub const GUARD: &str = "state.next";
/// Plaintext caps of H and S (design §1.2).
pub const MAX_H: usize = 32 * 1024;
pub const MAX_S: usize = 1024 * 1024 + 128 * 1024;
/// The v1 receive-section payload cap (API freeze §9).
pub const RECEIVE_V1_CAP: u32 = 65_536;
/// Bounds checked before materializing an authority (API freeze §5).
pub const NETWORK_AUTHORITY_MAX: usize = 1_990;
pub const REFERENCE_AUTHORITY_MAX: usize = 1024 * 1024;
/// One SRV2MSG v2 view state at its maximum (design §1.2).
pub const VIEW_STATE_MAX: usize = 50 + 82 + 2 + MAX_ROWS * ENTRY_LEN + COUNTERS_LEN;
const COUNTERS_LEN: usize = 34;
const VIEW_MAGIC: &[u8; 8] = b"SRV2MSG\0";
const NETWORK_MAGIC: &[u8; 9] = b"SRNETBND\0";

/// Which root: the profile fixes the SRV2ENC version and the views.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    /// SRV2ENC v3: one view, 0.
    Reference,
    /// SRV2ENC v4: views 1 (outgoing) and 2 (incoming), and the bundle revision.
    Network,
}
impl Profile {
    pub const fn version(self) -> u16 {
        match self {
            Profile::Reference => 3,
            Profile::Network => 4,
        }
    }
    pub const fn views(self) -> &'static [u8] {
        match self {
            Profile::Reference => &[0],
            Profile::Network => &[1, 2],
        }
    }
}

/// One view's seven heads, in H order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Heads {
    pub h: log::Head,
    pub q: log::Head,
    pub e: log::Head,
    pub j: log::Head,
    pub x: trie::Head,
    pub y: trie::Head,
    pub p: PendingHead,
}

/// The 34-byte quarantine counters (design §1.6, §1.15).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counters {
    pub q_repeats: u64,
    pub j_repeats: u64,
    pub j_unrecorded: u64,
    pub j_day: u32,
    pub j_day_records: u16,
    pub j_day_bytes: u32,
}

/// The SRV2MSG v2 view state in S.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewState {
    pub revision: u64,
    pub core: ReceiveCore,
    pub cursor: Position,
    pub directory: Vec<PendingEntry>,
    pub counters: Counters,
}
impl ViewState {
    /// Revision 0, floor 0, empty positions, no pending rows and zero counters.
    pub fn empty(context: [u8; 32], direction: u16) -> Self {
        let zero = Position { seq: 0, ordinal: 0 };
        Self {
            revision: 0,
            core: ReceiveCore {
                context,
                direction,
                floor: 0,
                processed: zero,
            },
            cursor: zero,
            directory: Vec::new(),
            counters: Counters::default(),
        }
    }
}

/// One view: its id (§1.1), heads and state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub id: u8,
    pub heads: Heads,
    pub state: ViewState,
}

/// The decoded plaintext of H and S. The authority stays encoded: it is materialized only by the
/// bounded authority reads (`NetworkRoot`, `ReferenceRoot`).
pub struct Account {
    pub profile: Profile,
    pub authority: Zeroizing<Vec<u8>>,
    /// Network only: outgoing + incoming revision + Ready. 0 for a reference root.
    pub bundle_revision: u64,
    /// In [`Profile::views`] order.
    pub views: Vec<View>,
}

impl Account {
    /// The empty account of a fresh Create: empty heads, empty views, zero revisions.
    pub fn empty(
        profile: Profile,
        authority: Zeroizing<Vec<u8>>,
        bindings: &[([u8; 32], u16)],
    ) -> Self {
        let views = profile
            .views()
            .iter()
            .zip(bindings)
            .map(|(id, (context, direction))| View {
                id: *id,
                heads: Heads::default(),
                state: ViewState::empty(*context, *direction),
            })
            .collect();
        Self {
            profile,
            authority,
            bundle_revision: 0,
            views,
        }
    }

    /// The whole-account check run after decoding and before every encoding (design §1.2,
    /// API freeze §5): view ids, heads, each view's bindings and positions, pending references
    /// inside their generation, the authority bound and, for a network root, the authority's
    /// direction bindings and `bundle_revision = outgoing + incoming + Ready`.
    pub fn validate(&self) -> Result<(), Error> {
        let ids: Vec<u8> = self.views.iter().map(|v| v.id).collect();
        if ids != self.profile.views() || self.authority.is_empty() {
            return Err(Error::Rejected);
        }
        for v in &self.views {
            validate_view(v)?;
        }
        match self.profile {
            Profile::Reference => {
                if self.authority.len() > REFERENCE_AUTHORITY_MAX || self.bundle_revision != 0 {
                    return Err(Error::Rejected);
                }
                Ok(())
            }
            Profile::Network => self.validate_network(),
        }
    }

    #[cfg(feature = "proto-network")]
    fn validate_network(&self) -> Result<(), Error> {
        use crate::network_authority::{NetworkAuthority, Phase};
        if self.authority.len() > NETWORK_AUTHORITY_MAX {
            return Err(Error::Rejected);
        }
        let a = NetworkAuthority::decode(&self.authority)?;
        let [out, inc] = self.views.as_slice() else {
            return Err(Error::Rejected);
        };
        let sum = out
            .state
            .revision
            .checked_add(inc.state.revision)
            .and_then(|n| n.checked_add(u64::from(a.phase == Phase::Ready)))
            .ok_or(Error::Rejected)?;
        let bound = |v: &View, d: &crate::network_authority::Descriptor| {
            v.state.core.context == d.context && v.state.core.direction == d.direction
        };
        if sum != self.bundle_revision || !bound(out, &a.outgoing) || !bound(inc, &a.incoming) {
            return Err(Error::Rejected);
        }
        Ok(())
    }
    /// A network root needs the network authority codec, which only proto-network builds have.
    #[cfg(not(feature = "proto-network"))]
    fn validate_network(&self) -> Result<(), Error> {
        Err(Error::Rejected)
    }

    pub fn view(&self, id: u8) -> Option<&View> {
        self.views.iter().find(|v| v.id == id)
    }
    pub fn view_mut(&mut self, id: u8) -> Option<&mut View> {
        self.views.iter_mut().find(|v| v.id == id)
    }
}

fn validate_view(v: &View) -> Result<(), Error> {
    let h = &v.heads;
    for (head, kind) in [
        (&h.h, log::Kind::History),
        (&h.q, log::Kind::Quarantine),
        (&h.e, log::Kind::Receive),
        (&h.j, log::Kind::Junk),
    ] {
        head.validate(kind)?;
    }
    h.x.validate()?;
    h.y.validate()?;
    crate::receive_log::indexed(&h.e, &h.y)?;
    h.p.validate()?;
    let s = &v.state;
    let records = u32::from(s.counters.j_day_records);
    let bytes = s.counters.j_day_bytes;
    let min = records.saturating_mul(log::Kind::Junk.min_len().saturating_add(4));
    let max = records.saturating_mul(log::Kind::Junk.max_len().saturating_add(4));
    if records > 256 || bytes > 1 << 20 || !(min..=max).contains(&bytes) {
        return Err(Error::Rejected);
    }
    let c = &s.core;
    let positions =
        c.processed.is_valid() && s.cursor.is_valid() && c.processed.has_valid_delta_from(s.cursor);
    if !valid_id(&c.context)
        || ![0x8300, 0x8301].contains(&c.direction)
        || !positions
        || s.directory.len() > MAX_ROWS
    {
        return Err(Error::Rejected);
    }
    let mut ids = std::collections::BTreeSet::new();
    for e in &s.directory {
        e.validate()?;
        let inside = e.end().is_some_and(|end| end <= h.p.committed_length);
        if !inside || !ids.insert(e.identity.logical_id) {
            return Err(Error::Rejected);
        }
    }
    Ok(())
}

/// Version dispatch of one authenticated or bounded field: the supported version, version 0
/// (no writer emits it) is integrity, anything else is a recognized unsupported format.
fn version(found: u16, supported: u16) -> Result<(), Error> {
    match found {
        f if f == supported => Ok(()),
        0 => Err(Error::Rejected),
        _ => Err(Error::FormatResetRequired),
    }
}

fn put_u32_len(out: &mut Vec<u8>, n: usize) -> Result<(), Error> {
    out.extend(u32::try_from(n).map_err(|_| Error::Rejected)?.to_be_bytes());
    Ok(())
}

/// H plaintext: `u16(1)`, `u8` view count, per view `u8` id and the seven heads, S digest (48).
pub(crate) fn encode_h(a: &Account, s_digest: &[u8; 48]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    out.extend(1u16.to_be_bytes());
    out.push(u8::try_from(a.views.len()).map_err(|_| Error::Rejected)?);
    for v in &a.views {
        let h = &v.heads;
        out.push(v.id);
        for (head, kind) in [
            (&h.h, log::Kind::History),
            (&h.q, log::Kind::Quarantine),
            (&h.e, log::Kind::Receive),
            (&h.j, log::Kind::Junk),
        ] {
            head.encode(kind, &mut out)?;
        }
        out.extend(h.x.encode());
        out.extend(h.y.encode());
        h.p.encode(&mut out)?;
    }
    out.extend(s_digest);
    if out.len() > MAX_H {
        return Err(Error::Rejected);
    }
    Ok(out)
}

/// The views' heads in order and the S digest.
pub(crate) type DecodedH = (Vec<(u8, Heads)>, [u8; 48]);

/// Decodes H for `profile`: the views in order, their heads, and the S digest, exactly.
pub(crate) fn decode_h(profile: Profile, bytes: &[u8]) -> Result<DecodedH, Error> {
    if bytes.len() > MAX_H {
        return Err(Error::Rejected);
    }
    let mut r = Reader::new(bytes);
    version(r.u16()?, 1)?;
    let count = usize::from(u8::from_be_bytes(r.array()?));
    if count != profile.views().len() {
        return Err(Error::Rejected);
    }
    let mut views = Vec::with_capacity(count);
    let mut input = r.remaining();
    for id in profile.views() {
        let (found, rest) = input.split_first().ok_or(Error::Rejected)?;
        if found != id {
            return Err(Error::Rejected);
        }
        input = rest;
        let heads = Heads {
            h: log::Head::decode(log::Kind::History, &mut input)?,
            q: log::Head::decode(log::Kind::Quarantine, &mut input)?,
            e: log::Head::decode(log::Kind::Receive, &mut input)?,
            j: log::Head::decode(log::Kind::Junk, &mut input)?,
            x: trie_head(&mut input)?,
            y: trie_head(&mut input)?,
            p: PendingHead::decode(&mut input)?,
        };
        views.push((*id, heads));
    }
    let digest: [u8; 48] = input.try_into().map_err(|_| Error::Rejected)?;
    Ok((views, digest))
}

fn trie_head(input: &mut &[u8]) -> Result<trie::Head, Error> {
    let (bytes, rest) = input
        .split_at_checked(trie::HEAD_LEN)
        .ok_or(Error::Rejected)?;
    let head = trie::Head::decode(bytes)?;
    *input = rest;
    Ok(head)
}

/// S plaintext (design §1.15, API freeze §9): v3 `u16(2)`, `u32`-prefixed authority, the view
/// state; v4 `SRNETBND\0\x02`, tuple, environment, `u64` bundle revision, then the `u32`-prefixed
/// authority and the two view states. Both end with the receive frame `00 01 00 00 00 00`.
pub(crate) fn encode_s(a: &Account) -> Result<Zeroizing<Vec<u8>>, Error> {
    let states: Vec<Zeroizing<Vec<u8>>> = a
        .views
        .iter()
        .map(|v| encode_view(&v.state))
        .collect::<Result<_, _>>()?;
    let size = states
        .iter()
        .try_fold(a.authority.len().checked_add(76), |n, s| {
            Some(n.and_then(|n| n.checked_add(4)?.checked_add(s.len())))
        })
        .flatten()
        .ok_or(Error::Rejected)?;
    if size > MAX_S {
        return Err(Error::Rejected);
    }
    // Sized before any secret is copied in; the plaintext never grows.
    let mut out = Zeroizing::new(Vec::with_capacity(size));
    match a.profile {
        Profile::Reference => {
            out.extend(2u16.to_be_bytes());
            put_u32_len(&mut out, a.authority.len())?;
            out.extend(a.authority.iter());
            for s in &states {
                out.extend(s.iter());
            }
        }
        Profile::Network => {
            out.extend(NETWORK_MAGIC);
            out.push(2);
            out.extend(P::TUPLE);
            out.extend(P::ENVIRONMENT_ID);
            out.extend(a.bundle_revision.to_be_bytes());
            put_u32_len(&mut out, a.authority.len())?;
            out.extend(a.authority.iter());
            for s in &states {
                put_u32_len(&mut out, s.len())?;
                out.extend(s.iter());
            }
        }
    }
    out.extend([0, 1, 0, 0, 0, 0]);
    if out.len() > MAX_S {
        return Err(Error::Rejected);
    }
    Ok(out)
}

fn encode_view(s: &ViewState) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut out = Zeroizing::new(Vec::with_capacity(VIEW_STATE_MAX));
    out.extend(VIEW_MAGIC);
    out.extend(2u16.to_be_bytes());
    out.extend(P::TUPLE);
    out.extend(P::ENVIRONMENT_ID);
    out.extend(s.revision.to_be_bytes());
    out.extend(s.core.context);
    out.extend(s.core.direction.to_be_bytes());
    out.extend(s.core.floor.to_be_bytes());
    for p in [s.core.processed, s.cursor] {
        out.extend(p.seq.to_be_bytes());
        out.extend(p.ordinal.to_be_bytes());
    }
    if s.directory.len() > MAX_ROWS {
        return Err(Error::Rejected);
    }
    out.extend(
        u16::try_from(s.directory.len())
            .map_err(|_| Error::Rejected)?
            .to_be_bytes(),
    );
    for e in &s.directory {
        e.encode(&mut out)?;
    }
    let c = &s.counters;
    for v in [c.q_repeats, c.j_repeats, c.j_unrecorded] {
        out.extend(v.to_be_bytes());
    }
    out.extend(c.j_day.to_be_bytes());
    out.extend(c.j_day_records.to_be_bytes());
    out.extend(c.j_day_bytes.to_be_bytes());
    Ok(out)
}

/// Decodes S for `profile` with the heads from H; the account is validated before it is returned.
pub(crate) fn decode_s(
    profile: Profile,
    bytes: &[u8],
    heads: Vec<(u8, Heads)>,
) -> Result<Account, Error> {
    if bytes.len() > MAX_S {
        return Err(Error::Rejected);
    }
    let mut r = Reader::new(bytes);
    let (bundle_revision, authority, states) = match profile {
        Profile::Reference => {
            version(r.u16()?, 2)?;
            let authority = r.count(REFERENCE_AUTHORITY_MAX, 1)?;
            let authority = Zeroizing::new(r.take(authority)?.to_vec());
            let mut rest = r.remaining();
            let state = decode_view(&mut rest)?;
            r = Reader::new(rest);
            (0, authority, vec![state])
        }
        Profile::Network => {
            if r.take(9)? != NETWORK_MAGIC {
                return Err(Error::Rejected);
            }
            version(u16::from(u8::from_be_bytes(r.array()?)), 2)?;
            if r.take(8)? != P::TUPLE || r.take(32)? != P::ENVIRONMENT_ID {
                return Err(Error::Rejected);
            }
            let bundle_revision = r.u64()?;
            let n = r.count(NETWORK_AUTHORITY_MAX, 1)?;
            let authority = Zeroizing::new(r.take(n)?.to_vec());
            let mut states = Vec::with_capacity(2);
            for _ in 0..2 {
                let n = r.count(VIEW_STATE_MAX, 1)?;
                let mut field = r.take(n)?;
                states.push(decode_view(&mut field)?);
                if !field.is_empty() {
                    return Err(Error::Rejected);
                }
            }
            (bundle_revision, authority, states)
        }
    };
    let receive = receive_frame(r.remaining());
    let views = heads
        .into_iter()
        .zip(states)
        .map(|((id, heads), state)| View { id, heads, state })
        .collect();
    let account = Account {
        profile,
        authority,
        bundle_revision,
        views,
    };
    account.validate()?;
    receive?;
    Ok(account)
}

fn decode_view(input: &mut &[u8]) -> Result<ViewState, Error> {
    let mut r = Reader::new(input);
    if r.take(8)? != VIEW_MAGIC {
        return Err(Error::Rejected);
    }
    version(r.u16()?, 2)?;
    if r.take(8)? != P::TUPLE || r.take(32)? != P::ENVIRONMENT_ID {
        return Err(Error::Rejected);
    }
    let revision = r.u64()?;
    let context = r.array()?;
    let direction = r.u16()?;
    let floor = r.u64()?;
    let mut position = || -> Result<Position, Error> {
        Ok(Position {
            seq: r.u64()?,
            ordinal: r.u64()?,
        })
    };
    let processed = position()?;
    let cursor = position()?;
    let count = usize::from(r.u16()?);
    if count > MAX_ROWS
        || count
            .checked_mul(ENTRY_LEN)
            .is_none_or(|n| n > r.remaining().len())
    {
        return Err(Error::Rejected);
    }
    let mut rest = r.remaining();
    let mut directory = Vec::with_capacity(count);
    for _ in 0..count {
        directory.push(PendingEntry::decode(&mut rest)?);
    }
    let mut r = Reader::new(rest);
    let counters = Counters {
        q_repeats: r.u64()?,
        j_repeats: r.u64()?,
        j_unrecorded: r.u64()?,
        j_day: u32::from_be_bytes(r.array()?),
        j_day_records: r.u16()?,
        j_day_bytes: u32::from_be_bytes(r.array()?),
    };
    *input = r.remaining();
    Ok(ViewState {
        revision,
        core: ReceiveCore {
            context,
            direction,
            floor,
            processed,
        },
        cursor,
        directory,
        counters,
    })
}

/// The account-level receive frame at the end of S (API freeze §9): `u16` version, `u32`
/// length, exactly that many bytes. The total, declared length, cap and exact end are checked
/// before dispatching. Version 1 is supported and must be empty; version 0 and any malformed
/// frame are Rejected; a well-framed version >= 2 is FormatResetRequired.
pub(crate) fn receive_frame(bytes: &[u8]) -> Result<(), Error> {
    let mut r = Reader::new(bytes);
    let found = r.u16()?;
    let length = u32::from_be_bytes(r.array()?);
    if usize::try_from(length).ok() != Some(r.remaining().len()) {
        return Err(Error::Rejected);
    }
    match found {
        1 if length > RECEIVE_V1_CAP || length != 0 => Err(Error::Rejected),
        found => version(found, 1),
    }
}

#[cfg(test)]
mod tests;
