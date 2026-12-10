# M8-023 requalification-v3 Mac-local closure

Date: 2026-07-27

Status: `SHIP_AS_INCOMPLETE_SUCCESSOR_EVIDENCE`

## Closed on this machine

The typed parser/crypto package and fail-closed platform/combiner scaffolds are
independently `SHIP` at checkpoint `b3f1c2c`. The package remains bounded,
ordinary-runtime `REJECT`, and unaccepted:

`2074dc42da357c498993618cf01af509355ae190831820af89f04d95e8ddf43aaea338a011add902f6550c177529405e`

Fresh retained provider roots were recorded against source baseline
`40b2fd913824c333b5e1a6a4a7139b88e20b781a` and committed at `8bdd474`:

- CIRCL checked subset:
  `37fe0f82a1a8614e29235b42f1691c10edbc1323c6e782a219b2ba488678fe63d143dcba5f8fdff8112085958f27e8b4`;
- Rust provenance:
  `b6d6c594b020e6632111b849727d0b87fb240cbf6a58c2fb9b901b88dff797a47bc3eda00e9d281717179ef16d4a8245`.

The Rust provenance verifier was hardened before recording. Independent review
closed dirty-tree, replacement-ref, source/tool snapshot, symlink/path-swap,
exclusive-create, and late-mutation races. Its 29 tests include real temporary
Git repositories.

Fresh macOS source baseline
`85ac860fd7d5bd0f2dd686eb634ff09380a37990` and evidence-only commit
`79dd72471caa200110bb389aadd6feaa6aaf7718` produced:

`3aeb26b2d6f69b1138413b451e8a14293f41e8da37deaccbeba06b1e22f6e1735382c1663348bf176d73e9c948418426  LIVE_MACOS`

The final public verifier passed from that exact evidence commit:

- exact canonical eight-file evidence closure;
- clean rebuild launch and retained-app replay;
- ad-hoc hardened-runtime signing with no team or entitlements;
- exactly one static in-process FFI symbol and no dynamic
  sigRelay/provider/qualification library;
- package, CIRCL, provenance, source, and historical-base bindings;
- 14 families, 29 authenticated instances, 56 canonical cores, 37 proof
  slots, 28 HPKE instances, and 502 categorized rejection/limit/helper checks;
- signing, canonical/path/symlink/tamper, replay, semantic, handshake, process,
  and cleanup gates.

Mac publication was hardened and independently reviewed before the final
record. Candidate evidence is assembled outside Git, source cleanliness is
checked while the canonical destination is absent, publication is an exclusive
same-filesystem atomic rename, and parent/entry cleanup is device/inode-safe
under path swaps.

No parser, provider, provenance, or macOS review finding remains pending or
rejected within these bounded claims.

## Still open

- Android/arm64 live evidence on the actual Android device;
- Windows/x64 live evidence on the actual Windows machine;
- pinning the Windows-evidence commit and running the complete six-root
  combiner/full-successor review;
- The project owner's separate acceptance of the eventual exact canonical digest.

The combiner remains read-only and cannot emit a digest while either device
root is absent. The 22-carrier bootstrap-control census remains unchanged;
adding separate receiver-readiness carriers still requires an explicit
contract decision.

Crypto Wave 2 remains stopped.
