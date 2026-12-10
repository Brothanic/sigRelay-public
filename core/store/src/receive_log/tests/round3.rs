//! Round-3 regression (independent review, L3-ASTRA-02): the 16-entry cap on one key counts
//! entries of every domain, so a mixed-domain collision at the cap is refused before the
//! first write.
use super::*;
use crate::trie::Domain;

/// Every `lid` identity, and the one chosen `rpl` pair, derive the same key K.
struct MixedKey;
impl KeyFn for MixedKey {
    fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], trie::Error> {
        let chosen = pair(&pair_record(99, 40 * DAY));
        match domain {
            Domain::Lid => HmacKeys(&FP).key(Domain::Lid, &[0x5a; 32]),
            Domain::Rpl if identity == chosen.as_slice() => {
                HmacKeys(&FP).key(Domain::Lid, &[0x5a; 32])
            }
            _ => HmacKeys(&FP).key(domain, identity),
        }
    }
}

#[test]
fn a_mixed_domain_collision_at_the_cap_writes_nothing() {
    let (view, mut dir) = (View::with_keys(Box::new(MixedKey)), Dir::new());
    let log = view.at(0);
    let mut heads = ReceiveHeads::default();
    // Sixteen distinct logical ids share K (lid domain); their lpl and rpl keys differ.
    for n in 0..16 {
        heads = dir.processed(&log, &heads, &records(n, n, 40 * DAY));
    }
    assert_eq!(heads.y.entries, 48);
    // A replay-only record whose rpl key is K would make a seventeenth entry at K.
    let replay = pair_record(99, 40 * DAY);
    let (calls, mutations) = (dir.fs.calls(), dir.mutations());
    let files = (
        dir.fs.get(E_FILE),
        dir.fs.get(Y_FILE),
        dir.fs.get("v2-e.meta"),
    );
    let mut touched = Touched::default();
    let refused = {
        let mut io = Io {
            fs: &mut dir.fs,
            random: &mut dir.rng,
            touched: &mut touched,
        };
        log.stage(&mut io, &heads, &EMPTY, None, Some(&replay))
    };
    assert_eq!(refused, Err(Error::Trie(trie::Error::Invalid)));
    assert!(
        touched.is_empty(),
        "{:?}",
        touched.files().collect::<Vec<_>>()
    );
    assert_eq!(dir.mutations(), mutations);
    assert_eq!(
        files,
        (
            dir.fs.get(E_FILE),
            dir.fs.get(Y_FILE),
            dir.fs.get("v2-e.meta")
        )
    );
    assert!(
        dir.fs.calls() > calls,
        "the refusal is decided by reading the leaf"
    );
    // A pair whose key differs is accepted on the same heads.
    let other = pair_record(98, 40 * DAY);
    let next = dir.replay(&log, &heads, &other);
    assert_eq!(next.y.entries, 49);
}
