//! The `p` generation file of one view (design §1.8, §1.11, §1.13, §1.15; API freeze §2).
//!
//! A generation `v<V>-p-<GGGGGGGG>.pnd` is the 120-byte header followed by frames
//! `u32 L ‖ nonce ‖ ciphertext ‖ tag` under the view's `pnd` key, AAD = generation header ‖
//! `u64` offset ‖ `u32` L. A frame's plaintext is `u8(1)` and the legacy row layout. The
//! directory in S holds each frame's reference and digest, the first 32 bytes of
//! SHA-384(`"SRV2PEND"` ‖ view ‖ `u32` generation ‖ `u64` offset ‖ frame).
//!
//! Every method checks the image it is given before any I/O ([`PendingImage::validate`]), and
//! a read checks the digest before decrypting, then the row and its identity. Writes record
//! what they touched; the caller syncs and publishes the returned image, and deletes
//! [`PendingRows::obsolete`] files only once that root is durable.
use super::{
    Error, Id, PendingDelta, PendingEntry, PendingHead, PendingImage, PendingOp, PendingStore,
    HEADER_LEN, MAX_FRAME_L,
};
use crate::fs::{self, Fs, FsError};
use crate::reader::Reader;
use crate::trie::{FileContext, VIEW_LIMIT};
use crate::Pending;
use chacha20poly1305::{
    aead::{AeadInOut, KeyInit},
    Tag, XChaCha20Poly1305, XNonce,
};
use sha2::{Digest, Sha384};
use sigrelay_protocol::messaging::{valid_id, SendIdentity};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"SRV2PND\0";
/// Nonce (24) and tag (16).
const SEAL_LEN: usize = 40;
/// `u32 L`, nonce and tag around the ciphertext.
const FRAME_OVERHEAD: usize = 44;
const MAX_CONTENT: usize = 16_460;
const MAX_ATTEMPTS: usize = 1024;
const MAX_ENVELOPE: usize = 17_888;

/// A frame whose length field and digest matched its directory reference. Only
/// [`PendingRows::fetch`] makes one, and only a `Verified` frame is decrypted, so the digest
/// is always checked before decryption (§1.13).
pub(super) struct Verified(Vec<u8>);

/// The pending component of one view: its file context, messaging binding and `pnd` key.
pub struct PendingRows {
    context: FileContext,
    binding: [u8; 32],
    direction: u16,
    key: Zeroizing<[u8; 32]>,
}

impl PendingRows {
    /// Binds the account view (namespace, incarnation, view), the messaging context and
    /// direction rows must carry, and the `pnd` key. A view outside §1.1, an invalid context
    /// or a direction other than 0x8300/0x8301 is [`Error::Invalid`].
    pub fn new(
        account_view: &FileContext,
        context: [u8; 32],
        direction: u16,
        key: Zeroizing<[u8; 32]>,
    ) -> Result<Self, Error> {
        if account_view.view() >= VIEW_LIMIT
            || !valid_id(&context)
            || ![0x8300, 0x8301].contains(&direction)
        {
            return Err(Error::Invalid);
        }
        Ok(Self {
            context: *account_view,
            binding: context,
            direction,
            key,
        })
    }

    /// `v<V>-p-<GGGGGGGG>.pnd`, lowercase hex.
    pub fn file_name(&self, generation: u32) -> String {
        format!("v{}-p-{generation:08x}.pnd", self.context.view())
    }

    /// `SRV2PND\0` ‖ `u16(1)` ‖ tuple ‖ environment ‖ namespace ‖ incarnation ‖ `u8` view ‖
    /// `p` ‖ `u32` generation = 120 B; also the frames' AAD prefix.
    pub fn header(&self, generation: u32) -> Vec<u8> {
        let c = &self.context;
        let mut out = Vec::with_capacity(120);
        out.extend(MAGIC);
        out.extend(1u16.to_be_bytes());
        for part in [&c.tuple[..], &c.environment, &c.namespace, &c.incarnation] {
            out.extend(part);
        }
        out.extend([c.view(), b'p']);
        out.extend(generation.to_be_bytes());
        out
    }

    /// The generation file `head` names, if any; an invalid head is [`Error::Corrupt`].
    pub fn named(&self, head: &PendingHead) -> Result<Option<String>, Error> {
        head.validate()?;
        Ok((!head.is_empty()).then(|| self.file_name(head.generation)))
    }

    /// The file `old` names that `new` no longer names (§1.11 predecessor rule).
    pub fn obsolete(&self, old: &PendingHead, new: &PendingHead) -> Result<Option<String>, Error> {
        let new = self.named(new)?;
        Ok(self.named(old)?.filter(|name| new.as_ref() != Some(name)))
    }

    /// A pending generation name of this view that `head` does not name (settle step 5).
    pub fn is_orphan(&self, name: &str, head: &PendingHead) -> Result<bool, Error> {
        let named = self.named(head)?;
        let prefix = format!("v{}-p-", self.context.view());
        let generation = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".pnd"))
            .filter(|hex| {
                hex.len() == 8 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            });
        Ok(generation.is_some() && named.as_deref() != Some(name))
    }

    /// First 32 bytes of SHA-384(`"SRV2PEND"` ‖ view ‖ `u32` generation ‖ `u64` offset ‖ frame).
    pub(super) fn digest(
        &self,
        generation: u32,
        offset: u64,
        frame: &[u8],
    ) -> Result<[u8; 32], Error> {
        let mut h = Sha384::new();
        h.update(b"SRV2PEND");
        h.update([self.context.view()]);
        h.update(generation.to_be_bytes());
        h.update(offset.to_be_bytes());
        h.update(frame);
        h.finalize()
            .first_chunk::<32>()
            .copied()
            .ok_or(Error::Corrupt)
    }

    /// Encrypts one row plaintext into its frame at `offset` and returns it with its entry.
    pub(super) fn seal(
        &self,
        generation: u32,
        offset: u64,
        nonce: [u8; 24],
        identity: SendIdentity,
        plain: &[u8],
    ) -> Result<(Vec<u8>, PendingEntry), Error> {
        let length = plain
            .len()
            .checked_add(SEAL_LEN)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|l| *l <= MAX_FRAME_L)
            .ok_or(Error::Invalid)?;
        // Sized exactly, and zeroized if encryption fails with the plaintext still in it.
        let mut frame = Zeroizing::new(Vec::with_capacity(
            plain.len().saturating_add(FRAME_OVERHEAD),
        ));
        frame.extend(length.to_be_bytes());
        frame.extend(nonce);
        frame.extend(plain);
        let cipher = XChaCha20Poly1305::new_from_slice(&*self.key).map_err(|_| Error::Corrupt)?;
        let aad = aad(&self.header(generation), offset, length);
        let body = frame.get_mut(28..).ok_or(Error::Corrupt)?;
        let tag = cipher
            .encrypt_inout_detached(&XNonce::from(nonce), &aad, body.into())
            .map_err(|_| Error::Corrupt)?;
        frame.extend(tag.as_slice());
        let frame = std::mem::take(&mut *frame);
        let entry = PendingEntry {
            identity,
            offset,
            length,
            digest: self.digest(generation, offset, &frame)?,
        };
        Ok((frame, entry))
    }

    /// Reads the frame `entry` names in `head`'s generation and checks its length field and
    /// digest. A missing file or a short read is corrupt: the root names this file.
    pub(super) fn fetch<F: Fs>(
        &self,
        fs: &F,
        head: &PendingHead,
        entry: &PendingEntry,
    ) -> Result<Verified, Error> {
        let end = entry.end().ok_or(Error::Corrupt)?;
        if entry.offset < HEADER_LEN || end > head.committed_length || entry.length > MAX_FRAME_L {
            return Err(Error::Corrupt);
        }
        let mut frame = vec![0u8; usize::try_from(entry.size()).map_err(|_| Error::Corrupt)?];
        let name = self.file_name(head.generation);
        fs.read_at(&name, entry.offset, &mut frame)
            .map_err(|e| match e {
                FsError::NotFound | FsError::Rejected => Error::Corrupt,
                e => Error::Fs(e),
            })?;
        let digest = self.digest(head.generation, entry.offset, &frame)?;
        if frame.first_chunk::<4>() != Some(&entry.length.to_be_bytes())
            || !bool::from(digest.ct_eq(&entry.digest))
        {
            return Err(Error::Corrupt);
        }
        Ok(Verified(frame))
    }

    /// Decrypts a verified frame of `generation` into a zeroizing buffer.
    pub(super) fn decrypt(
        &self,
        generation: u32,
        entry: &PendingEntry,
        frame: Verified,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        let Verified(frame) = frame;
        let (_, rest) = frame.split_first_chunk::<4>().ok_or(Error::Corrupt)?;
        let (nonce, sealed) = rest.split_first_chunk::<24>().ok_or(Error::Corrupt)?;
        let (body, tag) = sealed.split_last_chunk::<16>().ok_or(Error::Corrupt)?;
        let (nonce, tag) = (*nonce, *tag);
        // Decrypted in place into its own buffer; the frame is released first.
        let mut plain = Zeroizing::new(body.to_vec());
        drop(frame);
        let cipher = XChaCha20Poly1305::new_from_slice(&*self.key).map_err(|_| Error::Corrupt)?;
        cipher
            .decrypt_inout_detached(
                &XNonce::from(nonce),
                &aad(&self.header(generation), entry.offset, entry.length),
                plain.as_mut_slice().into(),
                &Tag::from(tag),
            )
            .map_err(|_| Error::Corrupt)?;
        Ok(plain)
    }

    /// The verified plaintext of the frame `entry` names: [`Self::fetch`], then decryption.
    fn open<F: Fs>(
        &self,
        fs: &F,
        head: &PendingHead,
        entry: &PendingEntry,
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        let frame = self.fetch(fs, head, entry)?;
        self.decrypt(head.generation, entry, frame)
    }

    /// A verified row: decoded, valid for this view's binding, and carrying the directory's
    /// identity. Anything else is [`Error::Corrupt`].
    fn row(&self, plain: &[u8], entry: &PendingEntry) -> Result<Pending, Error> {
        let row = decode_row(plain)?;
        row.validate(&self.binding, self.direction)
            .map_err(|_| Error::Corrupt)?;
        if row.identity != entry.identity {
            return Err(Error::Corrupt);
        }
        Ok(row)
    }

    fn read<F: Fs>(
        &self,
        fs: &F,
        head: &PendingHead,
        entry: &PendingEntry,
    ) -> Result<Pending, Error> {
        let plain = self.open(fs, head, entry)?;
        self.row(&plain, entry)
    }
}

fn aad(header: &[u8], offset: u64, length: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(header.len().saturating_add(12));
    out.extend(header);
    out.extend(offset.to_be_bytes());
    out.extend(length.to_be_bytes());
    out
}

/// `u8(1)` ‖ logical id ‖ payload id ‖ `u64` deadline ‖ `u32`-prefixed content ‖ `u32` count and
/// attempts ‖ `u32`-prefixed envelope (§1.15), sized exactly before secrets are copied in.
pub(crate) fn encode_row(p: &Pending) -> Result<Zeroizing<Vec<u8>>, Error> {
    if p.content.len() > MAX_CONTENT
        || p.attempts.len() > MAX_ATTEMPTS
        || p.envelope.len() > MAX_ENVELOPE
    {
        return Err(Error::Invalid);
    }
    let attempts = p.attempts.len().saturating_mul(32);
    let size = [77, p.content.len(), 4, attempts, 4, p.envelope.len()]
        .iter()
        .try_fold(0usize, |a, n| a.checked_add(*n))
        .ok_or(Error::Invalid)?;
    let mut out = Zeroizing::new(Vec::with_capacity(size));
    let count = |n: usize| {
        u32::try_from(n)
            .map(u32::to_be_bytes)
            .map_err(|_| Error::Invalid)
    };
    out.push(1);
    out.extend(p.identity.logical_id);
    out.extend(p.identity.payload_id);
    out.extend(p.identity.deadline.to_be_bytes());
    out.extend(count(p.content.len())?);
    out.extend_from_slice(&p.content);
    out.extend(count(p.attempts.len())?);
    for a in &p.attempts {
        out.extend(a);
    }
    out.extend(count(p.envelope.len())?);
    out.extend_from_slice(&p.envelope);
    if out.len() != size {
        return Err(Error::Invalid);
    }
    Ok(out)
}

fn decode_row(plain: &[u8]) -> Result<Pending, Error> {
    let c = |_| Error::Corrupt;
    let mut r = Reader::new(plain);
    if r.take(1).map_err(c)? != [1] {
        return Err(Error::Corrupt);
    }
    let identity = SendIdentity {
        logical_id: r.array().map_err(c)?,
        payload_id: r.array().map_err(c)?,
        deadline: r.u64().map_err(c)?,
    };
    let content = Zeroizing::new(r.blob(MAX_CONTENT).map_err(c)?.to_vec());
    let n = r.count(MAX_ATTEMPTS, 32).map_err(c)?;
    let mut attempts = Vec::with_capacity(n);
    for _ in 0..n {
        attempts.push(r.array().map_err(c)?);
    }
    let envelope = r.blob(MAX_ENVELOPE).map_err(c)?.to_vec();
    if !r.remaining().is_empty() {
        return Err(Error::Corrupt);
    }
    Ok(Pending {
        identity,
        content,
        attempts,
        envelope,
    })
}

impl<F: Fs> PendingStore<F> for PendingRows {
    fn new(
        account_view: &FileContext,
        context: [u8; 32],
        direction: u16,
        key: Zeroizing<[u8; 32]>,
    ) -> Result<Self, Error> {
        PendingRows::new(account_view, context, direction, key)
    }
    fn named(&self, head: &PendingHead) -> Result<Option<String>, Error> {
        PendingRows::named(self, head)
    }
    fn obsolete(&self, old: &PendingHead, new: &PendingHead) -> Result<Option<String>, Error> {
        PendingRows::obsolete(self, old, new)
    }
    fn is_orphan(&self, name: &str, head: &PendingHead) -> Result<bool, Error> {
        PendingRows::is_orphan(self, name, head)
    }

    /// Settle step 3: the named generation exists with exactly its header and at least its
    /// committed length (longer is trimmed by step 5). Anything else is [`Error::Corrupt`].
    fn check_prefix(&self, fs: &F, head: &PendingHead) -> Result<(), Error> {
        let Some(name) = self.named(head)? else {
            return Ok(());
        };
        let named = |e: FsError| match e {
            FsError::NotFound | FsError::Rejected => Error::Corrupt,
            e => Error::Fs(e),
        };
        if fs.size(&name).map_err(named)? < head.committed_length {
            return Err(Error::Corrupt);
        }
        let expected = self.header(head.generation);
        let mut stored = vec![0u8; expected.len()];
        fs.read_at(&name, 0, &mut stored).map_err(named)?;
        if stored != expected {
            return Err(Error::Corrupt);
        }
        Ok(())
    }

    /// Settle step 5: truncate the named generation to its committed length and sync it,
    /// whether or not this call shortened it.
    fn trim(&self, fs: &mut F, head: &PendingHead) -> Result<(), Error> {
        self.check_prefix(&*fs, head)?;
        if let Some(name) = self.named(head)? {
            if fs.size(&name)? > head.committed_length {
                fs.truncate(&name, head.committed_length)?;
            }
            fs.sync(&name)?;
        }
        Ok(())
    }

    fn get(&self, fs: &F, old: &PendingImage, id: &Id) -> Result<Option<Pending>, Error> {
        old.validate()?;
        match old.directory.iter().find(|e| e.identity.logical_id == *id) {
            Some(e) => self.read(fs, &old.head, e).map(Some),
            None => Ok(None),
        }
    }

    fn at(&self, fs: &F, old: &PendingImage, index: u16) -> Result<Option<Pending>, Error> {
        old.validate()?;
        match old.directory.get(usize::from(index)) {
            Some(e) => self.read(fs, &old.head, e).map(Some),
            None => Ok(None),
        }
    }

    /// One D-1 batch. The image and the whole delta are checked first (the old row is read
    /// verified only for a refresh); removes drop entries and their live bytes without I/O;
    /// only the put appends a frame, creating generation 0 for an empty image.
    fn apply(
        &self,
        io: &mut fs::Io<'_, F>,
        old: &PendingImage,
        delta: &PendingDelta,
    ) -> Result<PendingImage, Error> {
        old.validate()?;
        let put = delta.as_slice().iter().find_map(|op| match op {
            PendingOp::Put(p) => Some(p),
            PendingOp::Remove(_) => None,
        });
        let old_put = match put {
            Some(p) => self.get(&*io.fs, old, &p.identity.logical_id)?,
            None => None,
        };
        delta.check(
            &old.identities(),
            old_put.as_ref(),
            &self.binding,
            self.direction,
        )?;
        drop(old_put);
        let removed: Vec<&Id> = delta
            .as_slice()
            .iter()
            .filter_map(|op| match op {
                PendingOp::Remove(id) => Some(id),
                PendingOp::Put(_) => None,
            })
            .collect();
        let mut next = old.clone();
        next.directory
            .retain(|e| !removed.contains(&&e.identity.logical_id));
        let Some(p) = put else {
            if !next.head.is_empty() {
                next.head.live_bytes = live(&next)?;
            }
            next.validate()?;
            return Ok(next);
        };
        let plain = encode_row(p)?;
        let (generation, offset) = if old.head.is_empty() {
            (0, HEADER_LEN)
        } else {
            (old.head.generation, old.head.committed_length)
        };
        let mut nonce = [0u8; 24];
        io.random.fill(&mut nonce).map_err(|_| Error::Random)?;
        let (frame, entry) = self.seal(generation, offset, nonce, p.identity, &plain)?;
        drop(plain);
        let same = |e: &&mut PendingEntry| e.identity.logical_id == p.identity.logical_id;
        match next.directory.iter_mut().find(same) {
            Some(slot) => *slot = entry,
            None => next.directory.push(entry),
        }
        next.head = PendingHead {
            generation,
            committed_length: entry.end().ok_or(Error::Invalid)?,
            live_bytes: 0,
        };
        next.head.live_bytes = live(&next)?;
        next.validate()?;
        let name = self.file_name(generation);
        if old.head.is_empty() {
            io.touched.created(&name);
            let mut data = self.header(generation);
            data.extend(&frame);
            io.fs.create(&name, &data)?;
        } else {
            io.touched.wrote(&name);
            io.fs.append(&name, offset, &frame)?;
        }
        Ok(next)
    }

    /// Streams the live rows in directory order into generation G+1: each is read verified,
    /// checked as a row, re-encrypted under its new AAD and appended before the next is read.
    /// The directory keeps its order and identities; `committed_length = live_bytes`.
    fn compact(&self, io: &mut fs::Io<'_, F>, old: &PendingImage) -> Result<PendingImage, Error> {
        old.validate()?;
        if old.head.is_empty() {
            return Ok(old.clone());
        }
        let generation = old.head.generation.checked_add(1).ok_or(Error::Invalid)?;
        let name = self.file_name(generation);
        io.touched.created(&name);
        io.fs.create(&name, &self.header(generation))?;
        let mut next = PendingImage {
            head: PendingHead::default(),
            directory: Vec::with_capacity(old.directory.len()),
        };
        let mut offset = HEADER_LEN;
        for e in &old.directory {
            let plain = self.open(&*io.fs, &old.head, e)?;
            drop(self.row(&plain, e)?);
            let mut nonce = [0u8; 24];
            io.random.fill(&mut nonce).map_err(|_| Error::Random)?;
            let (frame, entry) = self.seal(generation, offset, nonce, e.identity, &plain)?;
            drop(plain);
            io.fs.append(&name, offset, &frame)?;
            offset = entry.end().ok_or(Error::Corrupt)?;
            next.directory.push(entry);
        }
        next.head = PendingHead {
            generation,
            committed_length: offset,
            live_bytes: offset,
        };
        next.validate()?;
        Ok(next)
    }
}

/// The header plus Σ(4 + L) of the image's frames.
fn live(image: &PendingImage) -> Result<u64, Error> {
    image
        .directory
        .iter()
        .try_fold(HEADER_LEN, |a, e| a.checked_add(e.size()))
        .ok_or(Error::Corrupt)
}
