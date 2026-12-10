//! Malformed references and stored rows (design §1.13, §1.14; API freeze §2): a bad image is
//! refused before any I/O, the digest is checked before decryption, and a frame that is
//! authentic but moved, substituted or bound elsewhere is corrupt. Every failure is
//! [`Error::Corrupt`] (8), never "absent"; an operational read failure keeps its cause.
use super::*;
use crate::fs::model::Effect;
use PendingOp::{Put, Remove};

/// Three committed rows in generation 0 of view 1.
fn fixture() -> (PendingRows, FaultFs, PendingImage) {
    let r = rows(1);
    let mut fs = FaultFs::new(3);
    let mut random = Counter::default();
    let mut image = PendingImage::default();
    for l in 0..3 {
        let d = delta(vec![Put(row(l))]);
        image = commit(&mut fs, &mut random, |io| r.apply(io, &image, &d)).unwrap();
    }
    (r, fs, image)
}

/// Every image-taking method refuses `image` as corrupt without a single file system call.
fn refused_without_io(r: &PendingRows, fs: &FaultFs, image: &PendingImage, what: &str) {
    let calls = fs.calls();
    let mut fs2 = fs.clone();
    let mut random = Counter::default();
    let mut touched = Touched::default();
    let mut io = fs::Io {
        fs: &mut fs2,
        random: &mut random,
        touched: &mut touched,
    };
    assert_eq!(
        r.get(fs, image, &id(0, 0)).err(),
        Some(Error::Corrupt),
        "{what}: get"
    );
    assert_eq!(r.at(fs, image, 0).err(), Some(Error::Corrupt), "{what}: at");
    let d = delta(vec![Remove(id(0, 0))]);
    assert_eq!(
        r.apply(&mut io, image, &d).err(),
        Some(Error::Corrupt),
        "{what}: apply"
    );
    assert_eq!(
        r.compact(&mut io, image).err(),
        Some(Error::Corrupt),
        "{what}: compact"
    );
    assert!(touched.is_empty(), "{what}");
    assert_eq!(fs.calls(), calls, "{what}: no I/O");
}

#[test]
fn bad_references_are_refused_before_any_io() {
    let (r, fs, good) = fixture();
    let committed = good.head.committed_length;
    let edit = |f: &dyn Fn(&mut PendingImage)| {
        let mut i = good.clone();
        f(&mut i);
        i
    };
    let cases: Vec<(&str, PendingImage)> = vec![
        (
            "end past the committed length",
            edit(&|i| i.head.committed_length = committed - 1),
        ),
        (
            "offset inside the header",
            edit(&|i| i.directory[0].offset = HEADER_LEN - 1),
        ),
        (
            "length over the maximum",
            edit(&|i| i.directory[2].length = MAX_FRAME_L + 1),
        ),
        (
            "overlapping frames",
            edit(&|i| i.directory[1].offset = i.directory[0].offset + 4),
        ),
        ("live bytes too high", edit(&|i| i.head.live_bytes += 1)),
        ("live bytes too low", edit(&|i| i.head.live_bytes -= 1)),
        (
            "duplicate id",
            edit(&|i| i.directory[1].identity = i.directory[0].identity),
        ),
        (
            "rows in an empty generation",
            edit(&|i| i.head = PendingHead::default()),
        ),
        (
            "257 rows",
            edit(&|i| {
                let e = i.directory[0];
                i.directory = vec![e; 257];
            }),
        ),
        (
            "invalid identity",
            edit(&|i| i.directory[0].identity.payload_id = [0; 32]),
        ),
    ];
    for (what, image) in cases {
        refused_without_io(&r, &fs, &image, what);
    }
}

#[test]
fn digest_is_checked_before_decryption() {
    let (r, fs, good) = fixture();
    // A wrong digest on an intact frame that decrypts: refused by the digest check, which
    // alone makes the `Verified` frame decryption needs.
    let mut i = good.clone();
    i.directory[1].digest[0] ^= 1;
    let e = i.directory[1];
    assert!(r
        .decrypt(0, &e, r.fetch(&fs, &good.head, &good.directory[1]).unwrap())
        .is_ok());
    assert_eq!(r.fetch(&fs, &i.head, &e).err(), Some(Error::Corrupt));
    assert_eq!(r.at(&fs, &i, 1).err(), Some(Error::Corrupt));
    // A flipped ciphertext byte whose digest the directory is made to match: the digest
    // passes and the AEAD fails.
    let e = good.directory[1];
    let name = r.file_name(0);
    let tampered = fs.fork();
    tampered.corrupt(&name, (e.offset + 40) as usize, 1);
    let frame = &tampered.get(&name).unwrap()[e.offset as usize..e.end().unwrap() as usize];
    let mut i = good.clone();
    i.directory[1].digest = r.digest(0, e.offset, frame).unwrap();
    let verified = r.fetch(&tampered, &i.head, &i.directory[1]).unwrap();
    assert_eq!(
        r.decrypt(0, &i.directory[1], verified).err(),
        Some(Error::Corrupt)
    );
    assert_eq!(r.at(&tampered, &i, 1).err(), Some(Error::Corrupt));
    // A frame whose length field disagrees with the reference.
    let tampered = fs.fork();
    tampered.corrupt(&name, (e.offset + 3) as usize, 1);
    assert_eq!(r.at(&tampered, &good, 1).err(), Some(Error::Corrupt));
    assert!(
        r.at(&tampered, &good, 0).unwrap().is_some(),
        "other rows still read"
    );
}

#[test]
fn authentic_frames_out_of_place_are_corrupt() {
    let (r, fs, good) = fixture();
    // Swapped references: each frame verifies at its own offset, but its row names the
    // other identity.
    let mut i = good.clone();
    let (a, b) = (i.directory[0], i.directory[1]);
    (
        i.directory[0].offset,
        i.directory[0].length,
        i.directory[0].digest,
    ) = (b.offset, b.length, b.digest);
    (
        i.directory[1].offset,
        i.directory[1].length,
        i.directory[1].digest,
    ) = (a.offset, a.length, a.digest);
    assert_eq!(r.get(&fs, &i, &id(0, 0)).err(), Some(Error::Corrupt));
    // The directory identity differs from the row's (the digest does not cover identity).
    let mut i = good.clone();
    i.directory[2].identity.deadline += 1;
    assert_eq!(r.at(&fs, &i, 2).err(), Some(Error::Corrupt));
    // The same bytes as generation 1: the digest and AAD bind the generation.
    let moved = fs.fork();
    let mut bytes = moved.get(&r.file_name(0)).unwrap();
    bytes[..120].copy_from_slice(&r.header(1));
    moved.put(&r.file_name(1), &bytes);
    let mut i = good.clone();
    i.head.generation = 1;
    assert_eq!(r.at(&moved, &i, 0).err(), Some(Error::Corrupt));
    // Another view's or another key's component cannot read them.
    let other_view = rows(2);
    let both = fs.fork();
    let bytes = fs.get(&r.file_name(0)).unwrap();
    both.put(&other_view.file_name(0), &bytes);
    assert_eq!(other_view.at(&both, &good, 0).err(), Some(Error::Corrupt));
    let other_key =
        PendingRows::new(&context(1), BINDING, DIRECTION, Zeroizing::new([7; 32])).unwrap();
    assert_eq!(other_key.at(&fs, &good, 0).err(), Some(Error::Corrupt));
    // A row bound to another messaging context fails Pending::validate on read.
    let other_binding =
        PendingRows::new(&context(1), [2; 32], DIRECTION, Zeroizing::new(KEY)).unwrap();
    assert_eq!(other_binding.at(&fs, &good, 0).err(), Some(Error::Corrupt));
}

#[test]
fn missing_or_short_files_are_corrupt_and_io_keeps_its_cause() {
    let (r, fs, good) = fixture();
    let name = r.file_name(0);
    let short = fs.fork();
    let bytes = short.get(&name).unwrap();
    short.put(&name, &bytes[..bytes.len() - 1]);
    assert_eq!(r.at(&short, &good, 2).err(), Some(Error::Corrupt));
    let gone = fs.fork();
    gone.delete(&name);
    assert_eq!(r.at(&gone, &good, 0).err(), Some(Error::Corrupt));
    // A device error is operational, not corruption; compaction stops on it too.
    let failing = fs.fork();
    failing.fail_at(failing.calls(), FsError::Io, Effect::None);
    assert_eq!(r.at(&failing, &good, 0).err(), Some(Error::Fs(FsError::Io)));
    // A corrupt row aborts compaction before the next row is read; G+1 is left for the sweep.
    let mut bad = fs.fork();
    let e = good.directory[1];
    bad.corrupt(&name, (e.offset + 50) as usize, 1);
    let mut random = Counter::default();
    let mut touched = Touched::default();
    let got = r.compact(
        &mut fs::Io {
            fs: &mut bad,
            random: &mut random,
            touched: &mut touched,
        },
        &good,
    );
    assert_eq!(got.err(), Some(Error::Corrupt));
    assert_eq!(touched.files().collect::<Vec<_>>(), [r.file_name(1)]);
    assert!(touched.created_any());
    let g1 = bad.get(&r.file_name(1)).unwrap();
    assert_eq!(
        g1.len() as u64,
        HEADER_LEN + good.directory[0].size(),
        "one row copied"
    );
    assert!(r.is_orphan(&r.file_name(1), &good.head).unwrap());
}
