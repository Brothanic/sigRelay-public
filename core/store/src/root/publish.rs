//! Reading, publishing and creating the root (design §1.10, §1.11; API freeze §6): the
//! `root.next` primitive, settle steps 1 (durability) and 2 (authenticate), and Create with the
//! guard first. The account mutex, the two flags and settle steps 3-5 are L6's.
use super::seal::{self, parse, Layout, BINDING_LEN, MAX_ROOT};
use super::{Account, Profile, GUARD, NEXT, ROOT};
use crate::account::fs_error;
use crate::fs::{Fs, FsError};
use crate::keys::PlatformKeys;
use crate::protected::Random;
use crate::Error;
use zeroize::Zeroizing;

/// An authenticated root: the account, its incarnation and wrapped R, and R itself for the
/// operation's subkeys. Nothing of it survives the operation.
pub struct Opened {
    pub account: Account,
    pub incarnation: [u8; 32],
    pub wrapped: Vec<u8>,
    pub root: Zeroizing<[u8; 32]>,
}

/// Why a publication did not become durable (design §1.10 outcome classes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishError {
    /// Before the rename took effect (including a rename error while `root.next` provably still
    /// exists): the previous root stands and the cause is reported.
    Refused(Error),
    /// The rename may have taken effect but the directory sync did not confirm it (or the
    /// replacement cannot be excluded): Indeterminate (15) until settle step 1.
    Indeterminate,
}

/// Reads the whole committed root. A missing or short root is integrity (8); an operational
/// read failure is 7. Recognize bound incompatible layouts before applying the current cap.
pub fn read<F: Fs>(fs: &F, namespace: &[u8; 32], profile: Profile) -> Result<Vec<u8>, Error> {
    let read_error = |e: FsError| match e {
        FsError::Io | FsError::Unavailable | FsError::StorageFull => Error::Unavailable,
        FsError::NotFound | FsError::Exists | FsError::Rejected => Error::Rejected,
    };
    let size = fs.size(ROOT).map_err(read_error)?;
    if size < BINDING_LEN as u64 {
        return Err(Error::Rejected);
    }
    let mut prefix = [0; BINDING_LEN];
    fs.read_at(ROOT, 0, &mut prefix).map_err(read_error)?;
    if let Layout::Retired = seal::layout(&prefix, size, namespace, profile)? {
        let word = |at: usize| {
            let at = at as u64;
            if at.checked_add(4).is_none_or(|end| end > size) {
                return Err(Error::Rejected);
            }
            let mut field = [0; 4];
            fs.read_at(ROOT, at, &mut field).map_err(read_error)?;
            Ok(field)
        };
        let at = seal::retired_length_at(word(seal::WRAP_LENGTH_AT)?)?;
        return Err(seal::retired_error(at, word(at)?, size));
    }
    let size = usize::try_from(size)
        .ok()
        .filter(|n| *n <= MAX_ROOT)
        .ok_or(Error::Rejected)?;
    let mut bytes = vec![0u8; size];
    let (binding, body) = bytes.split_at_mut(BINDING_LEN);
    binding.copy_from_slice(&prefix);
    fs.read_at(ROOT, BINDING_LEN as u64, body)
        .map_err(read_error)?;
    Ok(bytes)
}

/// Step 6 of §1.10: create `root.next` exclusively, sync it, rename it over `root.enc`, sync the
/// directory. A leftover `root.next` is refused (settle sweeps it).
pub fn publish<F: Fs>(fs: &mut F, bytes: &[u8]) -> Result<(), PublishError> {
    let refused = |e: FsError| PublishError::Refused(fs_error(e));
    fs.create(NEXT, bytes).map_err(refused)?;
    fs.sync(NEXT).map_err(refused)?;
    if let Err(e) = fs.rename(NEXT, ROOT) {
        // Refused only while the staging name provably survives; otherwise the replacement
        // cannot be excluded and every predecessor must be retained.
        return Err(match fs.size(NEXT) {
            Ok(_) => refused(e),
            Err(_) => PublishError::Indeterminate,
        });
    }
    fs.sync_dir().map_err(|_| PublishError::Indeterminate)
}

/// Settle steps 1 and 2 (§1.10). Step 1 runs only while `ambiguous`: sync `root.enc`, then the
/// directory; a failure there is 15 and the flag stays set. Step 2 reads and authenticates the
/// selected root: 12 (key missing), 16 (rejected wrapped root), 8 (corrupt root), 18
/// (unsupported format), never 15. Neither step changes bytes or names.
///
/// Precondition with `ambiguous` set: the caller has already classified the visible root as a
/// supported account, under the lifecycle lease and `state.lock`. Step 1's two syncs make the
/// visible root durable before step 2 looks at it, so calling this as a first check could make an
/// incompatible replacement permanent and only then report 18.
pub fn settle<F: Fs, K: PlatformKeys>(
    fs: &mut F,
    ambiguous: &mut bool,
    namespace: &[u8; 32],
    profile: Profile,
    keys: &mut K,
) -> Result<Opened, Error> {
    if *ambiguous {
        fs.sync(ROOT).map_err(|_| Error::Indeterminate)?;
        fs.sync_dir().map_err(|_| Error::Indeterminate)?;
        *ambiguous = false;
    }
    let bytes = read(fs, namespace, profile)?;
    let wrapped = parse(&bytes, namespace, profile)?.wrapped.to_vec();
    let (account, incarnation, root) = seal::open(&bytes, namespace, profile, keys)?;
    Ok(Opened {
        account,
        incarnation,
        wrapped,
        root,
    })
}

/// Create of an empty root (§1.11 Create row), with the guard first: the directory holds only
/// the lock files → guard → sync → directory sync → `PlatformKeys::create` → seal R →
/// `root.next` → sync → rename → directory sync. The account is checked before any I/O and must
/// be empty (zero revisions, empty heads and directories, zero counters). The caller holds
/// the lifecycle and state locks and has established that the namespace alias is absent.
pub fn create<F: Fs, K: PlatformKeys>(
    fs: &mut F,
    keys: &mut K,
    random: &mut dyn Random,
    namespace: &[u8; 32],
    account: &Account,
) -> Result<Opened, Error> {
    account.validate()?;
    let fresh = account.views.iter().all(|v| {
        v.heads == super::Heads::default()
            && v.state == super::ViewState::empty(v.state.core.context, v.state.core.direction)
    });
    let ready = account.bundle_revision != 0;
    if !fresh || ready {
        return Err(Error::Rejected);
    }
    let entries = fs.list().map_err(fs_error)?;
    if entries.iter().any(|e| {
        e.kind != crate::fs::EntryKind::Private
            || !matches!(e.name.as_str(), "state.lock" | "lifecycle.lock")
    }) {
        return Err(Error::Rejected);
    }
    fs.create(GUARD, &seal::guard(namespace))
        .map_err(fs_error)?;
    fs.sync(GUARD).map_err(fs_error)?;
    fs.sync_dir().map_err(fs_error)?;
    let mut incarnation = [0u8; 32];
    random.fill(&mut incarnation)?;
    let mut root = Zeroizing::new([0u8; 32]);
    random.fill(root.as_mut_slice())?;
    let wrapped = seal::wrap(keys, account.profile, namespace, &incarnation, &root)?;
    let bytes = seal::seal(account, namespace, &incarnation, &wrapped, &root, random)?;
    // The returned account comes from the provider's own unwrap, before publication: once the
    // directory sync confirms the root, nothing else can fail (L5-ASTRA-02).
    let (account, incarnation, root) = seal::open(&bytes, namespace, account.profile, keys)?;
    publish(fs, &bytes).map_err(|e| match e {
        PublishError::Refused(cause) => cause,
        PublishError::Indeterminate => Error::Indeterminate,
    })?;
    Ok(Opened {
        account,
        incarnation,
        wrapped,
        root,
    })
}
