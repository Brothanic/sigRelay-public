//! STORE-FIX-2 regressions for root format and classification: bound retired envelopes at the
//! byte and file entry points (DR-02, SOL-05), assembled-account precedence over the trailing
//! receive frame (DR-06), a live `e` without its `y` index (DR-04, root side), junk admission
//! counters (DR-13) and peer initialization of a reference account (DR-21).
//!
//! Status mapping as asserted elsewhere in the root tests: [`Error::Rejected`] is 8,
//! [`Error::FormatResetRequired`] 18, [`Error::Unavailable`] 7.
use super::*;
use crate::account::Store;
use crate::fs::Fs;
use crate::receive_log::{ReceiveHeads, ReceiveLog};
use sigrelay_protocol::messaging::{ReplayRecord, DAY};

/// The length of the common binding every root starts with, spelled out here independently of the
/// reader's own constant.
const BINDING: usize = 82;

type Handle = memory::MemoryAccount<FaultFs, Keys, Seq>;

/// A namespace other than [`NS`], the one every vector is bound to.
const OTHER_NS: [u8; 32] = [9; 32];
/// The context length and the offset of the wrapped-key length word (SRV2ENC header).
const CONTEXT: usize = 114;
/// The valid empty v1 and a well-framed future v2 receive-section frame (API freeze §9).
const V1_FRAME: [u8; 6] = [0, 1, 0, 0, 0, 0];
const V2_FRAME: [u8; 9] = [0, 2, 0, 0, 0, 3, 1, 2, 3];

fn unhex(value: &str) -> Vec<u8> {
    let digit = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    value
        .trim()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| (digit(p[0]) << 4) | digit(p[1]))
        .collect()
}

/// Both rows of the pinned SRV2ENC v1 reference vectors, by build name.
fn reference_rows() -> Vec<(String, Vec<u8>)> {
    include_str!("../../../../../test-vectors/protected-v1.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(name, value)| (name.to_string(), unhex(value)))
        .collect()
}

/// The pinned SRV2ENC v2 network envelope.
fn network_v2() -> Vec<u8> {
    unhex(include_str!("../../protected/network/v1.hex"))
}

/// The envelope carries this build's tuple and environment.
fn this_build(v: &[u8]) -> bool {
    v.get(10..18) == Some(&P::TUPLE[..]) && v.get(18..50) == Some(&P::ENVIRONMENT_ID[..])
}

/// The genuine retired envelopes this build is bound to, with their profile.
fn bound_retired() -> Vec<(Vec<u8>, Profile)> {
    let mut v: Vec<(Vec<u8>, Profile)> = reference_rows()
        .into_iter()
        .filter(|(name, _)| name == P::NAME)
        .map(|(_, bytes)| (bytes, Profile::Reference))
        .collect();
    assert_eq!(v.len(), 1);
    assert!(this_build(&v[0].0));
    let network = network_v2();
    #[cfg(feature = "proto-network")]
    assert!(this_build(&network));
    if this_build(&network) {
        v.push((network, Profile::Network));
    }
    v
}

fn word(v: &[u8], at: usize) -> usize {
    u32::from_be_bytes(v[at..at + 4].try_into().unwrap()) as usize
}
/// The offset of a retired envelope's ciphertext length word: wrapped R, then a 24-byte nonce.
fn length_at(v: &[u8]) -> usize {
    CONTEXT + 4 + word(v, CONTEXT) + 24
}
fn with_word(v: &[u8], at: usize, value: u32) -> Vec<u8> {
    let mut b = v.to_vec();
    b[at..at + 4].copy_from_slice(&value.to_be_bytes());
    b
}
fn with_version(v: &[u8], version: u16) -> Vec<u8> {
    let mut b = v.to_vec();
    b[8..10].copy_from_slice(&version.to_be_bytes());
    b
}
fn flip(v: &[u8], at: usize) -> Vec<u8> {
    let mut b = v.to_vec();
    b[at] ^= 1;
    b
}
/// A retired layout over `v`'s genuine 114-byte context: `wrapped` bytes of wrapped R, a
/// nonce and a `ciphertext`-byte body, each preceded by its declared length.
fn retired(v: &[u8], wrapped: u32, ciphertext: u32) -> Vec<u8> {
    let mut b = v[..CONTEXT].to_vec();
    b.extend(wrapped.to_be_bytes());
    b.extend(vec![0x5a; wrapped as usize]);
    b.extend([0x6b; 24]);
    b.extend(ciphertext.to_be_bytes());
    b.extend(vec![0x7c; ciphertext as usize]);
    b
}

/// Every entry point over `bytes`: `recognize` and a keyed `open` (byte entry), `read` and
/// `settle` (file entry). Each returns `want`. The key provider fails every unwrap with 12, so
/// any other status shows the key was never used; no lifecycle call, no mutation, and the
/// stored bytes are unchanged.
fn entries(bytes: &[u8], namespace: &[u8; 32], profile: Profile, want: Error, label: &str) {
    assert_eq!(
        recognize(bytes, namespace, profile).err(),
        Some(want),
        "recognize: {label}"
    );
    let keys = Keys::created();
    keys.fail(Some(KeyError::Missing));
    let r = open(bytes, namespace, profile, &mut keys.clone());
    assert_eq!(r.map(|_| ()).err(), Some(want), "open: {label}");
    let fs = FaultFs::new(51);
    fs.put(ROOT, bytes);
    assert_eq!(
        read(&fs, namespace, profile).err(),
        Some(want),
        "read: {label}"
    );
    let r = settle(
        &mut fs.clone(),
        &mut false,
        namespace,
        profile,
        &mut keys.clone(),
    );
    assert_eq!(r.err(), Some(want), "settle: {label}");
    assert!(fs.trace().iter().all(|c| !c.op.mutates()), "{label}");
    assert_eq!(fs.get(ROOT).unwrap(), bytes, "{label}");
    let k = keys.0.lock().unwrap();
    assert_eq!((k.lifecycle, k.created), (0, true), "{label}");
}

fn other_profile(p: Profile) -> Profile {
    match p {
        Profile::Reference => Profile::Network,
        Profile::Network => Profile::Reference,
    }
}

/// The DR-02 matrix over one genuine bound retired envelope of `profile`.
fn retired_matrix(v: &[u8], profile: Profile) {
    use Error::{FormatResetRequired as Reset, Rejected};
    let other = other_profile(profile);
    let wrapped = word(v, CONTEXT);
    let at = length_at(v);
    let ciphertext = word(v, at);
    // The pinned framing: exact end, a nonempty wrapped R, a ciphertext holding a tag.
    assert_eq!(at + 4 + ciphertext, v.len());
    assert!((1..=4096).contains(&wrapped) && ciphertext >= 16);
    entries(v, &NS, profile, Reset, "genuine");

    // Swapped namespace (argument or stored bytes) and swapped profile.
    entries(v, &OTHER_NS, profile, Rejected, "namespace argument");
    for byte in [50, 81] {
        entries(
            &flip(v, byte),
            &NS,
            profile,
            Rejected,
            &format!("namespace byte {byte}"),
        );
    }
    entries(v, &NS, other, Rejected, "swapped profile");
    // Wrong tuple or environment.
    for byte in [10, 17, 18, 49] {
        let label = format!("tuple/environment byte {byte}");
        entries(&flip(v, byte), &NS, profile, Rejected, &label);
    }
    // Version 0, the other profile's supported version and the other profile's retired
    // version over the retired framing are integrity.
    let other_retired = match profile {
        Profile::Reference => 2,
        Profile::Network => 1,
    };
    for version in [0, other.version(), other_retired] {
        let label = format!("version {version}");
        entries(&with_version(v, version), &NS, profile, Rejected, &label);
    }
    // This profile's supported version over the retired framing is a malformed supported
    // root: the file entry reads it whole (it does not parse) and every parse refuses it.
    let supported = with_version(v, profile.version());
    assert_eq!(recognize(&supported, &NS, profile).err(), Some(Rejected));
    let keys = Keys::created();
    keys.fail(Some(KeyError::Missing));
    let r = open(&supported, &NS, profile, &mut keys.clone());
    assert_eq!(r.map(|_| ()).err(), Some(Rejected));
    let fs = FaultFs::new(56);
    fs.put(ROOT, &supported);
    assert_eq!(read(&fs, &NS, profile).unwrap(), supported);
    let r = settle(&mut fs.clone(), &mut false, &NS, profile, &mut keys.clone());
    assert_eq!(r.err(), Some(Rejected));
    assert_eq!(keys.0.lock().unwrap().lifecycle, 0);

    // Cuts through the common binding, incarnation, wrapped length, wrapped key, nonce,
    // ciphertext length, ciphertext and tag.
    let cuts = [
        0,
        9,
        10,
        18,
        50,
        81,
        82,
        100,
        CONTEXT,
        CONTEXT + 1,
        CONTEXT + 3,
        CONTEXT + 4,
        CONTEXT + 4 + wrapped / 2,
        CONTEXT + 4 + wrapped,
        CONTEXT + 4 + wrapped + 12,
        at,
        at + 2,
        at + 4,
        v.len() - 16,
        v.len() - 1,
    ];
    for cut in cuts {
        entries(&v[..cut], &NS, profile, Rejected, &format!("cut at {cut}"));
    }
    // Zero and oversized wrapped lengths.
    for n in [0, 4097, u32::MAX] {
        let label = format!("wrapped length {n}");
        entries(&with_word(v, CONTEXT, n), &NS, profile, Rejected, &label);
    }
    // A declared ciphertext past the end or short of it, and a too-short ciphertext.
    let declared = ciphertext as u32;
    for (n, size) in [
        (declared + 1, v.len()),
        (declared - 1, v.len()),
        (15, at + 4 + 15),
    ] {
        let mut b = with_word(v, at, n);
        b.truncate(size);
        let label = format!("ciphertext length {n}, {size} bytes");
        entries(&b, &NS, profile, Rejected, &label);
    }
    let mut trailing = v.to_vec();
    trailing.push(0);
    entries(&trailing, &NS, profile, Rejected, "trailing byte");
    entries(&v[..10], &NS, profile, Rejected, "bare magic and version");
    // Exact framing at the length bounds over the genuine binding is still 18.
    for (w, c, want) in [
        (1, 16, Reset),
        (4096, 16, Reset),
        (wrapped as u32, 16, Reset),
        (0, 16, Rejected),
        (4097, 16, Rejected),
        (1, 15, Rejected),
    ] {
        let label = format!("framed wrapped {w}, ciphertext {c}");
        entries(&retired(v, w, c), &NS, profile, want, &label);
    }

    // Bound future controls on either side of MAX_ROOT, and a wrong-namespace future.
    for version in [5, u16::MAX] {
        let future = with_version(v, version);
        entries(&future, &NS, profile, Reset, &format!("future v{version}"));
        entries(
            &future,
            &OTHER_NS,
            profile,
            Rejected,
            "future, other namespace",
        );
        entries(
            &flip(&future, 81),
            &NS,
            profile,
            Rejected,
            "future, namespace byte",
        );
    }
    for size in [seal::MAX_ROOT, seal::MAX_ROOT + 1] {
        let mut future = with_version(v, 5);
        future.resize(size, 0);
        entries(
            &future,
            &NS,
            profile,
            Reset,
            &format!("future of {size} bytes"),
        );
        entries(
            &future,
            &OTHER_NS,
            profile,
            Rejected,
            "large future, other namespace",
        );
    }
}

/// DR-02: genuine v1 reference and v2 network retired envelopes are 18 only under their own
/// namespace, profile, tuple and environment and with exact framing; every swap, cut, bad
/// length or trailing byte is 8, at the byte and file entries alike, with no key lifecycle
/// call and the bytes preserved. Bound future headers are 18 on both sides of MAX_ROOT.
#[test]
fn dr02_bound_retired_envelopes_need_their_binding_and_exact_framing() {
    for (v, profile) in bound_retired() {
        retired_matrix(&v, profile);
    }
}

/// DR-02: the other build's genuine envelopes carry a foreign tuple and environment: 8.
#[test]
fn dr02_retired_envelopes_of_another_build_are_misbound() {
    let foreign: Vec<Vec<u8>> = reference_rows()
        .into_iter()
        .filter(|(name, _)| name != P::NAME)
        .map(|(_, bytes)| bytes)
        .collect();
    assert_eq!(foreign.len(), 1);
    assert!(!this_build(&foreign[0]));
    for profile in [Profile::Reference, Profile::Network] {
        entries(
            &foreign[0],
            &NS,
            profile,
            Error::Rejected,
            "foreign reference row",
        );
    }
    let network = network_v2();
    if !this_build(&network) {
        for profile in [Profile::Reference, Profile::Network] {
            entries(
                &network,
                &NS,
                profile,
                Error::Rejected,
                "foreign network row",
            );
        }
    }
}

/// The file entry over `bytes` with `error` planned at each listed call, counted from the
/// first call of `read` (0 is the size probe, 1 the 82-byte binding read). Returns the
/// result and the traced operations; the stored bytes are unchanged.
fn read_faulted(
    bytes: &[u8],
    profile: Profile,
    at: &[u64],
    error: FsError,
) -> (Option<Error>, Vec<Op>) {
    let (r, ops, _) = read_ranges(bytes, profile, at, error);
    (r, ops)
}

/// [`read_faulted`], also returning the `(offset, length)` of every `read_at` the read issued
/// (successful or failed), so a test can tell which bytes a decision needed.
fn read_ranges(
    bytes: &[u8],
    profile: Profile,
    at: &[u64],
    error: FsError,
) -> (Option<Error>, Vec<Op>, Vec<(u64, usize)>) {
    let fs = FaultFs::new(52);
    fs.put(ROOT, bytes);
    let start = fs.calls();
    for i in at {
        fs.fail_at(start + i, error, Effect::None);
    }
    let recorder = Recorder {
        fs: fs.clone(),
        size: None,
        reads: std::cell::RefCell::new(Vec::new()),
    };
    let r = read(&recorder, &NS, profile).err();
    let ops = fs
        .trace()
        .iter()
        .filter(|c| c.index >= start)
        .map(|c| c.op)
        .collect();
    assert_eq!(fs.get(ROOT).unwrap(), bytes);
    (r, ops, recorder.reads.into_inner())
}

/// The fault model, recording the range of every `read_at`, and reporting `size` (when set) for
/// every file, as a sparse file of that length would. Reads only: `read` never mutates.
struct Recorder {
    fs: FaultFs,
    size: Option<u64>,
    reads: std::cell::RefCell<Vec<(u64, usize)>>,
}
impl Fs for Recorder {
    type Lock = crate::fs::model::Held;
    fn lock(&self, name: &str) -> Result<Self::Lock, FsError> {
        self.fs.lock(name)
    }
    fn list(&self) -> Result<Vec<crate::fs::Entry>, FsError> {
        self.fs.list()
    }
    fn size(&self, name: &str) -> Result<u64, FsError> {
        let real = self.fs.size(name)?;
        Ok(self.size.unwrap_or(real))
    }
    fn read_at(&self, name: &str, offset: u64, buf: &mut [u8]) -> Result<(), FsError> {
        self.reads.borrow_mut().push((offset, buf.len()));
        self.fs.read_at(name, offset, buf)
    }
    fn create(&mut self, name: &str, data: &[u8]) -> Result<(), FsError> {
        self.fs.create(name, data)
    }
    fn append(&mut self, name: &str, offset: u64, data: &[u8]) -> Result<(), FsError> {
        self.fs.append(name, offset, data)
    }
    fn truncate(&mut self, name: &str, len: u64) -> Result<(), FsError> {
        self.fs.truncate(name, len)
    }
    fn sync(&mut self, name: &str) -> Result<(), FsError> {
        self.fs.sync(name)
    }
    fn sync_dir(&mut self) -> Result<(), FsError> {
        self.fs.sync_dir()
    }
    fn rename(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        self.fs.rename(from, to)
    }
    fn remove(&mut self, name: &str) -> Result<(), FsError> {
        self.fs.remove(name)
    }
}

/// SF2-SOL-01: a bound retired file is recognized up to 66 MiB. Exactly framed at that size it is
/// 18 after the binding and the two length words. One byte longer, still exactly framed, it is 8
/// from the binding alone. (A file this large would hold zeros after its length word. The model
/// stores only the header and reports the size.)
#[test]
fn dr02_a_retired_file_is_bounded_by_the_retired_size_cap() {
    use Error::{FormatResetRequired as Reset, Rejected};
    let cap: u64 = 66 * 1024 * 1024;
    for (v, p) in bound_retired() {
        let at = length_at(&v);
        let all = vec![(0, BINDING), (114, 4), (at as u64, 4)];
        let first = vec![(0, BINDING)];
        for (size, want, reads) in [(cap, Reset, all), (cap + 1, Rejected, first)] {
            let length = u32::try_from(size - at as u64 - 4).unwrap();
            let mut bytes = with_word(&v, at, length);
            bytes.truncate(at + 4);
            let fs = FaultFs::new(53);
            fs.put(ROOT, &bytes);
            let recorder = Recorder {
                fs: fs.clone(),
                size: Some(size),
                reads: std::cell::RefCell::new(Vec::new()),
            };
            assert_eq!(read(&recorder, &NS, p).err(), Some(want), "{size}");
            assert_eq!(recorder.reads.into_inner(), reads, "{size}");
            assert_eq!(fs.get(ROOT).unwrap(), bytes);
            assert!(fs.mutation_points().is_empty());
        }
    }
}

/// SOL-05: with every read after the binding planned to fail (the first of them is the read
/// that crosses byte 82), a bound future header is still 18 and a misbound or oversized
/// supported header 8, each decided from the 82-byte binding alone. A failure of the binding
/// read itself keeps its operational status (7).
#[test]
fn sol05_future_and_misbound_roots_are_decided_from_the_binding() {
    use Error::{FormatResetRequired as Reset, Rejected, Unavailable};
    use Op::{Read, Size};
    let past_binding: [u64; 3] = [2, 3, 4];
    for a in accounts() {
        let p = a.profile;
        let good = sealed(&a);
        // Controls: the supported root reads its body in one call starting at byte 82, and
        // the planned failure there is reported.
        assert_eq!(
            read_faulted(&good, p, &[], FsError::Io),
            (None, vec![Size, Read, Read])
        );
        assert_eq!(
            read_faulted(&good, p, &past_binding, FsError::Io),
            (Some(Unavailable), vec![Size, Read, Read])
        );
        let future = with_version(&good, 5);
        let mut big_future = future.clone();
        big_future.resize(seal::MAX_ROOT + 1, 0);
        let mut oversized = good.clone();
        oversized.resize(seal::MAX_ROOT + 1, 0);
        let cases = [
            (future.clone(), Reset, "future"),
            (with_version(&good, u16::MAX), Reset, "future u16::MAX"),
            (big_future, Reset, "oversized future"),
            (flip(&future, 50), Rejected, "misbound future"),
            (flip(&good, 50), Rejected, "misbound supported"),
            (flip(&good, 10), Rejected, "supported, wrong tuple"),
            (oversized, Rejected, "oversized supported"),
        ];
        for (bytes, want, label) in cases {
            assert_eq!(
                read_faulted(&bytes, p, &past_binding, FsError::Io),
                (Some(want), vec![Size, Read]),
                "{label}"
            );
            // The decision needs exactly the 82-byte common binding, nothing past it.
            assert_eq!(
                read_ranges(&bytes, p, &[], FsError::Io).2,
                vec![(0, BINDING)],
                "{label}"
            );
            assert_eq!(
                read_faulted(&bytes, p, &[1], FsError::Io),
                (Some(Unavailable), vec![Size, Read]),
                "binding read failure: {label}"
            );
        }
    }
}

/// SOL-05: a matching retired header reads exactly two more length words (wrapped R at 114,
/// the ciphertext length after the nonce). A failure of either read keeps its operational
/// status (7) instead of becoming 8 or 18; misbound retired headers read neither.
#[test]
fn sol05_retired_length_reads_keep_their_operational_error() {
    use Error::{FormatResetRequired as Reset, Rejected, Unavailable};
    use Op::{Read, Size};
    for (v, p) in bound_retired() {
        assert_eq!(
            read_faulted(&v, p, &[], FsError::Io),
            (Some(Reset), vec![Size, Read, Read, Read])
        );
        // The binding, then exactly the two length words at their offsets.
        let ranges = read_ranges(&v, p, &[], FsError::Io).2;
        assert_eq!(
            ranges,
            vec![(0, BINDING), (114, 4), (length_at(&v) as u64, 4)]
        );
        for error in [FsError::Io, FsError::Unavailable, FsError::StorageFull] {
            assert_eq!(
                read_faulted(&v, p, &[2], error),
                (Some(Unavailable), vec![Size, Read, Read]),
                "wrapped length read {error:?}"
            );
            assert_eq!(
                read_faulted(&v, p, &[3], error),
                (Some(Unavailable), vec![Size, Read, Read, Read]),
                "ciphertext length read {error:?}"
            );
        }
        // A zero wrapped length is refused after the first length read; the second is never
        // made, so its planned failure is not reported.
        assert_eq!(
            read_faulted(&with_word(&v, CONTEXT, 0), p, &[3], FsError::Io),
            (Some(Rejected), vec![Size, Read, Read])
        );
        let other = other_profile(p);
        for (bytes, profile, label) in [
            (flip(&v, 50), p, "namespace"),
            (flip(&v, 10), p, "tuple"),
            (v.clone(), other, "profile"),
        ] {
            assert_eq!(
                read_faulted(&bytes, profile, &[2, 3], FsError::Io),
                (Some(Rejected), vec![Size, Read]),
                "misbound {label}"
            );
        }
    }
}

/// The L4-valid pending image of the populated vector: two disjoint 1,000-byte frames at 120
/// and 1,124, ending at the declared 2,128.
fn with_pending(v: &mut View) {
    let entry = |l: u8, deadline, offset| PendingEntry {
        identity: SendIdentity {
            logical_id: [l; 32],
            payload_id: [l + 1; 32],
            deadline,
        },
        offset,
        length: 1000,
        digest: [l + 2; 32],
    };
    v.heads.p = PendingHead {
        generation: 1,
        committed_length: 120 + 2 * 1004,
        live_bytes: 120 + 2 * 1004,
    };
    v.state.directory = vec![entry(0x71, 5000, 120), entry(0x74, 6000, 1124)];
    let image = crate::pending::PendingImage {
        head: v.heads.p,
        directory: v.state.directory.clone(),
    };
    assert!(image.validate().is_ok());
    assert_eq!(v.heads.p.committed_length, 2128);
}

/// `a`'s authenticated root with the trailing receive frame replaced by `frame`.
fn with_frame(a: &Account, frame: &[u8]) -> Vec<u8> {
    super::forge_s(a, |s| {
        s.truncate(s.len() - 6);
        s.extend(frame);
    })
}

/// Open of the root `bytes` by the L5 oracle over a provisioned directory.
fn open_account(bytes: &[u8], profile: Profile) -> (FaultFs, Result<Vec<Handle>, Error>) {
    let fs = FaultFs::new(53);
    fs.put("state.lock", b"");
    fs.put(ROOT, bytes);
    let r = memory::MemoryAccount::open(fs.clone(), Keys::created(), Seq(100), NS, profile);
    (fs, r)
}

/// Asserts the DR-06 precedence for one invalid account `bad` and its valid twin `good`.
fn precedence(good: &Account, bad: &Account, label: &str) {
    use Error::{FormatResetRequired as Reset, Rejected};
    let p = good.profile;
    assert!(good.validate().is_ok(), "{label}");
    assert_eq!(bad.validate().err(), Some(Rejected), "{label}");
    // Same pending head and directory in every case.
    for (g, b) in good.views.iter().zip(&bad.views) {
        assert_eq!(
            (&g.heads.p, &g.state.directory),
            (&b.heads.p, &b.state.directory)
        );
    }
    assert!(same(
        &opened(&with_frame(good, &V1_FRAME), p).unwrap(),
        good
    ));
    assert_eq!(opened(&with_frame(good, &V2_FRAME), p).err(), Some(Reset));
    for frame in [&V1_FRAME[..], &V2_FRAME[..]] {
        let bytes = with_frame(bad, frame);
        assert_eq!(opened(&bytes, p).err(), Some(Rejected), "{label} {frame:?}");
        assert_eq!(open_account(&bytes, p).1.err(), Some(Rejected), "{label}");
    }
    let bytes = with_frame(good, &V2_FRAME);
    assert_eq!(open_account(&bytes, p).1.err(), Some(Reset), "{label}");
}

/// DR-06 (reference): an invalid direction constant is 8 under the valid v1 frame and under a
/// well-framed future v2 frame; the valid account with that future frame is 18.
#[test]
fn dr06_an_invalid_reference_account_is_8_whatever_the_trailing_frame() {
    let mut good = reference();
    with_pending(&mut good.views[0]);
    let mut bad = sealed_account(&good);
    bad.views[0].state.core.direction = 0x8302;
    precedence(&good, &bad, "reference direction constant");
}

/// DR-06 (network): an invalid bundle revision sum, or a view direction that no longer
/// matches the authority's binding, is 8 under the valid v1 frame and under a well-framed
/// future v2 frame; the valid account with that future frame is 18.
#[cfg(feature = "proto-network")]
#[test]
fn dr06_an_invalid_network_account_is_8_whatever_the_trailing_frame() {
    let mut good = network();
    for v in &mut good.views {
        with_pending(v);
    }
    let mut sum = sealed_account(&good);
    sum.bundle_revision = 1;
    precedence(&good, &sum, "bundle revision sum");
    let mut binding = sealed_account(&good);
    binding.views[0].state.core.direction = 0x8301;
    precedence(&good, &binding, "outgoing direction binding");
    let mut binding = sealed_account(&good);
    binding.views[1].state.core.direction = 0x8300;
    precedence(&good, &binding, "incoming direction binding");
}

/// One view-0 receive trie over the fixture context.
struct Index {
    context: trie::FileContext,
    fp: [u8; 32],
    page: [u8; 32],
}
impl Index {
    fn new() -> Self {
        Self {
            context: trie::FileContext::new(P::TUPLE, P::ENVIRONMENT_ID, NS, INC, 0).unwrap(),
            fp: [0x55; 32],
            page: [0x66; 32],
        }
    }
}

/// A Targets that must never be asked: a fresh `jnk` key has no candidates.
struct NoTargets;
impl trie::Targets<FaultFs> for NoTargets {
    fn same(
        &self,
        _: &FaultFs,
        _: trie::Domain,
        _: u64,
        _: &[u8],
    ) -> Result<Option<trie::Status>, trie::Error> {
        Err(trie::Error::Invalid)
    }
}

/// Real heads of one staged replay-only receive frame (Duplicate at a new position).
fn replay_only_heads() -> ReceiveHeads {
    let index = Index::new();
    let keys = trie::HmacKeys(&index.fp);
    let y = trie::Trie {
        kind: trie::Kind::Y,
        context: &index.context,
        page_key: &index.page,
        keys: &keys,
    };
    let scope = log::Scope::new(NS, INC, 0, log::Kind::Receive).unwrap();
    let receive = ReceiveLog::new(log::Log::new(scope, Zeroizing::new([0x42; 32])), y, 0).unwrap();
    let mut fs = FaultFs::new(54);
    let mut random = Seq::default();
    let mut touched = crate::fs::Touched::default();
    let mut io = crate::fs::Io {
        fs: &mut fs,
        random: &mut random,
        touched: &mut touched,
    };
    let replay = ReplayRecord {
        key_id: [0x21; 32],
        attempt_id: [0x22; 32],
        deadline: 5 * DAY,
    };
    let empty = log::Head::default();
    receive
        .stage(
            &mut io,
            &ReceiveHeads::default(),
            &empty,
            None,
            Some(&replay),
        )
        .unwrap()
}

/// Real heads of one junk frame in `j` and its `jnk` entry alone in `y`.
fn junk_only_heads() -> (log::Head, trie::Head) {
    let index = Index::new();
    let keys = trie::HmacKeys(&index.fp);
    let y = trie::Trie {
        kind: trie::Kind::Y,
        context: &index.context,
        page_key: &index.page,
        keys: &keys,
    };
    let scope = log::Scope::new(NS, INC, 0, log::Kind::Junk).unwrap();
    let j = log::Log::new(scope, Zeroizing::new([0x43; 32]));
    let mut fs = FaultFs::new(55);
    let mut random = Seq::default();
    let mut touched = crate::fs::Touched::default();
    let empty = log::Head::default();
    let (j_head, _) = j
        .append_junk(&mut fs, &mut random, &empty, &[0x77; 40], &mut touched)
        .unwrap();
    let ranges = trie::Ranges::from_heads(&empty, &empty, &empty, &j_head).unwrap();
    let junk = [trie::Insert {
        domain: trie::Domain::Jnk,
        identity: &[0x99; 48],
        index: 0,
    }];
    let mut io = crate::fs::Io {
        fs: &mut fs,
        random: &mut random,
        touched: &mut touched,
    };
    let y_head = y
        .insert(&mut io, &trie::Head::default(), &ranges, &junk, &NoTargets)
        .unwrap();
    (j_head, y_head)
}

/// DR-04 (root side): an assembled account holding a real replay-only `e` head with an empty
/// `y` is 8 at validation, at seal, through the authenticated byte entry and at Open. The
/// real `e`/`y` pair and an empty `e` with a genuine junk-only `y` remain valid.
#[test]
fn dr04_a_live_receive_log_without_its_index_is_corrupt() {
    let heads = replay_only_heads();
    assert_eq!(heads.e.n, 1);
    assert!(heads.y.entries > 0);
    let mut a = reference();
    with_pending(&mut a.views[0]);
    a.views[0].heads.e = heads.e.clone();
    a.views[0].heads.y = heads.y;
    assert!(a.validate().is_ok());
    assert!(same(&opened(&sealed(&a), a.profile).unwrap(), &a));

    a.views[0].heads.y = trie::Head::default();
    assert_eq!(a.validate().err(), Some(Error::Rejected));
    let mut random = Seq::default();
    let r = seal(&a, &NS, &INC, &wrapped(a.profile), &R, &mut random);
    assert_eq!(r.err(), Some(Error::Rejected));
    assert_eq!(random.0, 0, "refused before any nonce draw");
    let bytes = super::forge_s(&a, |_| ());
    assert_eq!(opened(&bytes, a.profile).err(), Some(Error::Rejected));
    let (fs, r) = open_account(&bytes, a.profile);
    assert_eq!(r.err(), Some(Error::Rejected));
    assert_eq!(fs.get(ROOT).unwrap(), bytes);

    // Control: an empty e with a genuine junk-only y.
    let (j, y) = junk_only_heads();
    assert_eq!((j.n, y.entries), (1, 1));
    let mut b = reference();
    with_pending(&mut b.views[0]);
    b.views[0].heads.j = j;
    b.views[0].heads.y = y;
    assert!(b.validate().is_ok());
    assert!(same(&opened(&sealed(&b), b.profile).unwrap(), &b));
}

/// A reference account with the L4 pending image and these junk day counters (day 0).
fn junk_day(records: u16, bytes: u32) -> Account {
    let mut a = reference();
    with_pending(&mut a.views[0]);
    a.views[0].state.counters = Counters {
        j_day: 0,
        j_day_records: records,
        j_day_bytes: bytes,
        ..Counters::default()
    };
    a
}

/// DR-13: authenticated junk admission totals outside the per-count frame interval or the
/// daily caps are 8 at validation, at seal, through the byte entry and at Open, so no budget
/// lookup can run on them.
#[test]
fn dr13_malformed_junk_totals_are_refused_before_any_budget_lookup() {
    let min = log::Kind::Junk.min_len() + 4;
    let max = log::Kind::Junk.max_len() + 4;
    assert_eq!((min, max), (67, 32_834));
    let mib = 1u32 << 20;
    let cases: [(u16, u32, &str); 8] = [
        (257, 257 * min, "257 records"),
        (u16::MAX, mib, "u16::MAX records"),
        (256, mib + 1, "over 1 MiB"),
        (0, 1, "zero records with bytes"),
        (1, min - 1, "one record, one byte below the minimum"),
        (
            256,
            256 * min - 1,
            "256 records, one byte below the minimum",
        ),
        (1, max + 1, "one record, one byte above the maximum"),
        (31, 31 * max + 1, "31 records, one byte above the maximum"),
    ];
    for (records, bytes, label) in cases {
        let a = junk_day(records, bytes);
        assert_eq!(a.validate().err(), Some(Error::Rejected), "{label}");
        let r = seal(&a, &NS, &INC, &wrapped(a.profile), &R, &mut Seq::default());
        assert_eq!(r.err(), Some(Error::Rejected), "{label}");
        let forged = super::forge_s(&a, |_| ());
        assert_eq!(
            opened(&forged, a.profile).err(),
            Some(Error::Rejected),
            "{label}"
        );
        let (fs, r) = open_account(&forged, a.profile);
        assert_eq!(r.err(), Some(Error::Rejected), "{label}");
        assert_eq!(fs.get(ROOT).unwrap(), forged, "{label}");
    }
}

/// DR-13 controls: zero, the exact per-count minimum and maximum, and the daily maxima are
/// valid. Daily exhaustion (by records or by bytes) is a budget result, not a refusal, and the
/// next receiver day starts a fresh budget.
#[test]
fn dr13_valid_junk_totals_and_daily_exhaustion_are_budget_results() {
    let mib = 1u32 << 20;
    let cases: [(u16, u32, (u16, u32)); 7] = [
        (0, 0, (256, mib)),
        (1, 67, (255, mib - 67)),
        (1, 32_834, (255, mib - 32_834)),
        (31, 31 * 32_834, (225, mib - 31 * 32_834)),
        (256, 256 * 67, (0, mib - 256 * 67)),
        (32, mib, (224, 0)),
        (256, mib, (0, 0)),
    ];
    for (records, bytes, budget) in cases {
        let a = junk_day(records, bytes);
        assert!(a.validate().is_ok(), "{records} records, {bytes} bytes");
        let (_, views) = open_account(&sealed(&a), a.profile);
        let views = views.unwrap();
        let (left, _) = views[0]
            .read(|_, l| Ok((l.junk_budget_left(0), l.junk_budget_left(DAY))))
            .unwrap();
        assert_eq!(
            left,
            (budget, (256, mib)),
            "{records} records, {bytes} bytes"
        );
    }
}

/// A Ready network authority with the peer's public bytes, its outgoing key id and bytes.
#[cfg(feature = "proto-network")]
fn ready() -> (Zeroizing<Vec<u8>>, [u8; 32], [u8; 1216]) {
    let public = [1u8; 1216];
    let mut auth = authority();
    auth.phase = crate::network_authority::Phase::Ready;
    auth.peer_receive_public = Some(public);
    (auth.encode().unwrap(), auth.outgoing.key_id, public)
}

/// DR-21: valid Ready network authority bytes inside an authenticated reference account do
/// not make it a network account: initialize_peer with the matching key id and public bytes
/// is 8 and publishes nothing.
#[cfg(feature = "proto-network")]
#[test]
fn dr21_peer_initialization_of_a_reference_account_is_refused() {
    use crate::account::NetworkRoot;
    let (authority, key_id, public) = ready();
    let a = Account::empty(Profile::Reference, authority, &[([1; 32], 0x8300)]);
    assert!(a.validate().is_ok());
    let bytes = sealed(&a);
    assert!(same(&opened(&bytes, Profile::Reference).unwrap(), &a));
    let (fs, views) = open_account(&bytes, Profile::Reference);
    let views = views.unwrap();
    views[0].barrier().unwrap();
    let calls = fs.calls();
    for expected in [0, 1] {
        assert_eq!(
            views[0].initialize_peer(expected, key_id, public).err(),
            Some(Error::Rejected)
        );
    }
    assert_eq!(views[0].network_state().err(), Some(Error::Rejected));
    assert!(fs.trace()[calls as usize..].iter().all(|c| !c.op.mutates()));
    assert_eq!(fs.get(ROOT).unwrap(), bytes);
    assert!(fs.get(NEXT).is_none());
}

/// DR-21 control: a genuine Ready network account stays idempotent for the identical record.
#[cfg(feature = "proto-network")]
#[test]
fn dr21_a_ready_network_account_stays_idempotent() {
    use crate::account::NetworkRoot;
    let (authority, key_id, public) = ready();
    let mut a = Account::empty(
        Profile::Network,
        authority,
        &[([1; 32], 0x8300), ([2; 32], 0x8301)],
    );
    a.bundle_revision = 1;
    let bytes = sealed(&a);
    let (fs, views) = open_account(&bytes, Profile::Network);
    let views = views.unwrap();
    views[0].barrier().unwrap();
    let calls = fs.calls();
    for v in &views {
        for expected in [0, 1] {
            assert_eq!(v.initialize_peer(expected, key_id, public), Ok(1));
        }
    }
    assert!(fs.trace()[calls as usize..].iter().all(|c| !c.op.mutates()));
    assert_eq!(fs.get(ROOT).unwrap(), bytes);
}
