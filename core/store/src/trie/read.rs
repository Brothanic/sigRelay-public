//! Verified page reads and lookups (design §1.7, §1.13). Bounds are checked before any
//! allocation or I/O; the digest before decryption; the decoded page before use.
use super::crypt::{open, page_digest};
use super::format::{
    generation_header, nibble, Head, Page, Ranges, Ref, HEADER_END, MAX_PAGE_L, MIN_PAGE_L,
};
use super::{Domain, Error, Hit, Targets, Trie};
use crate::fs::{Fs, FsError};
use subtle::ConstantTimeEq;

/// Reads pages of one committed generation.
pub(super) struct Reader<'s, 't, F: Fs> {
    pub(super) trie: &'t Trie<'t>,
    pub(super) fs: &'s F,
    pub(super) head: Head,
    pub(super) name: String,
    pub(super) header: Vec<u8>,
    pub(super) ranges: Ranges,
}
impl<'s, 't, F: Fs> Reader<'s, 't, F> {
    pub(super) fn new(
        trie: &'t Trie<'t>,
        fs: &'s F,
        head: &Head,
        ranges: &Ranges,
    ) -> Result<Self, Error> {
        head.validate()?;
        Ok(Self {
            trie,
            fs,
            head: *head,
            name: trie.file_name(head.generation)?,
            header: generation_header(trie.context, trie.kind, head.generation)?,
            ranges: *ranges,
        })
    }

    fn frame_size(&self, r: &Ref) -> Result<u64, Error> {
        let size = r.size()?;
        let end = r.offset.checked_add(size).ok_or(Error::Corrupt)?;
        if r.offset < HEADER_END
            || end > self.head.committed_length
            || !(MIN_PAGE_L..=MAX_PAGE_L).contains(&r.length)
        {
            return Err(Error::Corrupt);
        }
        Ok(size)
    }

    /// Load the page and check all reference coordinates before following any branch.
    pub(super) fn load(&self, r: &Ref, depth: u8, path: &[u8; 16]) -> Result<Page, Error> {
        let size = self.frame_size(r)?;
        let mut frame = vec![0u8; usize::try_from(size).map_err(|_| Error::Corrupt)?];
        // The root names this file: missing or short is corruption.
        self.fs
            .read_at(&self.name, r.offset, &mut frame)
            .map_err(|e| match e {
                FsError::NotFound | FsError::Rejected => Error::Corrupt,
                e => Error::Fs(e),
            })?;
        if frame.first_chunk::<4>() != Some(&r.length.to_be_bytes()) {
            return Err(Error::Corrupt);
        }
        let digest = page_digest(
            self.trie.kind,
            self.trie.context,
            self.head.generation,
            r.offset,
            &frame,
        )?;
        if !bool::from(digest.ct_eq(&r.digest)) {
            return Err(Error::Corrupt);
        }
        let plain = open(self.trie.page_key, &self.header, r.offset, &frame)?;
        let page = Page::decode(&plain, depth, path, self.trie.kind, &self.ranges)?;
        if let Page::Internal(children) = &page {
            for child in children.iter().flatten() {
                self.frame_size(child)?;
            }
        }
        Ok(page)
    }
}

/// Walk from the root by the key's nibbles; at the leaf, compare every live entry with
/// that key and tag through `targets`. Two matching identities are `Corrupt`. Also returns
/// how many entries of the leaf, in any domain, share the key and lie in their log's live
/// range: the entries an insert at that key keeps, which the per-key cap counts.
pub(super) fn find<F: Fs>(
    trie: &Trie<'_>,
    fs: &F,
    head: &Head,
    ranges: &Ranges,
    domain: Domain,
    identity: &[u8],
    targets: &dyn Targets<F>,
) -> Result<(Option<Hit>, usize), Error> {
    let key = trie.key(domain, identity)?;
    let Some(mut r) = head.root() else {
        head.validate()?;
        return Ok((None, 0));
    };
    let reader = Reader::new(trie, fs, head, ranges)?;
    let live = ranges.of(domain);
    let mut depth = 0u8;
    loop {
        match reader.load(&r, depth, &key)? {
            Page::Internal(children) => {
                let slot = children
                    .get(usize::from(nibble(&key, depth)?))
                    .ok_or(Error::Corrupt)?;
                let Some(child) = slot else {
                    return Ok((None, 0));
                };
                r = *child;
                depth = depth.checked_add(1).ok_or(Error::Corrupt)?;
            }
            Page::Leaf(entries) => {
                let mut hit = None;
                for e in entries
                    .iter()
                    .filter(|e| e.key == key && e.tag == domain.tag() && live.contains(e.index))
                {
                    if let Some(status) = targets.same(fs, domain, e.index, identity)? {
                        if hit.is_some() {
                            return Err(Error::Corrupt);
                        }
                        hit = Some(Hit {
                            index: e.index,
                            status,
                        });
                    }
                }
                let sharing = entries
                    .iter()
                    .filter(|e| {
                        e.key == key && e.domain().is_some_and(|d| ranges.of(d).contains(e.index))
                    })
                    .count();
                return Ok((hit, sharing));
            }
        }
    }
}
