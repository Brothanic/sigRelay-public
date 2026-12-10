# M8-023 - Implement native v2 application-suite runtime

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../../docs/frozen-references.md#retired-c07-state-machines).

> This ledger retains the compressed wording of some machine-written development records.

## 2026-08-26 Bundle 4 bootstrap-reply structural closure

- The third approved Bundle 4 slice is implemented in the private,
  release-excluded native runtime. A prerequisite repair captures the exact
  authenticated 222-byte reply header, its typed digest, the complete variable
  reply plaintext and typed digest once at the pre-transcript boundary, then
  carries that authority by value through Bundles 2-4.
- The one-time bootstrap-reply recipient key remains the same authority already
  derived from the retained invitation and admitted to the nine-role collision
  closure. The caller supplies only one envelope byte string; no header,
  plaintext, key, binding, info, AAD, or digest authority can be substituted.
- The private validator supports the full canonical variable range rather than
  one retained fixture: plaintext 9,618-16,368 bytes, ciphertext
  9,634-16,384 bytes, and envelope 11,092-17,842 bytes, always under the exact
  `BYTES_16384` bucket. It validates the exact retained header, ciphertext
  length relation, typed ciphertext digest, final self-digest, and reviewed
  182-byte HPKE context plus 72-byte AAD topology.
- There is no canonical predecessor-authenticated bootstrap-reply envelope
  claim. The final digest therefore proves self-consistency only. The private,
  non-copyable result preserves the unchanged predecessor and its three earlier
  pending HPKE results, then adds one pending bootstrap-reply result. It makes
  no X-Wing/HPKE authentication, decryption, plaintext comparison, private-key
  possession, discharge, deadline/currentness, replay/state, or relationship-
  open claim.
- Initial independent review found one medium authority-surface defect: the
  previously indivisible bootstrap-reply HPKE context had been split into
  sibling-visible info and AAD fields. The repair restores their private fields
  and moves one complete opaque context into the pending result. No production
  getter, component copy, or cross-context mixing surface remains. Fresh
  independent re-review is final `ACCEPT` with no high, medium, or low findings.
- Worker, manager, and reviewer gates pass 8 focused checkpoint tests in both
  ordinary and single-threaded harnesses, all 257 core tests, all 87 integration
  tests, all 8 FFI tests, formatting, locked/offline check and warnings-denied
  Clippy, locked/offline release build, provenance verification, and diff
  hygiene. Private provenance SHA-384 is
  `e29374edac379a0d1fd9d31b2c4a01af807ac9e1c4d2e951e34b887a051151a2df797c6717858fa77f1fe836c1aefa8b`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- No provider/private state, registry, dependency, public API, FFI/ABI, Dart,
  app, loader, package, ordinary-runtime, release, or shipping surface is
  enabled. No new owner decision is required. The next bounded phase is a
  fresh read-only map of the 26 bootstrap-control carrier structures while all
  four HPKE results remain pending.

## 2026-08-26 Bundle 4 sealed-invitation structural closure

- The second approved Bundle 4 slice is implemented in the private,
  release-excluded native runtime. A prerequisite repair now captures the
  complete authenticated sealed-invitation authority once at the
  pre-transcript boundary and carries it by value through Bundle 2, Bundle 3,
  and the existing Bundle 4 terminal.
- The repair retains the exact request-seal target, 2,898-byte invitation
  plaintext, 190-byte sealed header, request-attempt binding and authenticated
  envelope claim, request-target digest, and request-seal key authority. The
  collision entry and retained structural authority derive from the same typed
  target in one validation path, so no duplicate or caller-selected key path
  exists.
- The new checkpoint consumes the complete prior Bundle 4 terminal by value
  and validates one exact 4,340-byte sealed-invitation envelope: canonical
  SRBE-1 framing, retained header, 1,120-byte encapsulation, exact 2,914-byte
  ciphertext, typed ciphertext digest, final envelope digest, and equality to
  the retained authenticated request-binding claim. Exact 182-byte info and
  72-byte AAD derive solely from retained authority.
- The private, non-copyable result preserves the unchanged predecessor,
  including both pending receive-possession HPKE results, and adds one pending
  sealed-invitation HPKE result. It proves structural and authenticated digest
  binding only; it does not run X-Wing/HPKE, decrypt or compare plaintext,
  prove private-key possession, discharge any pending result, trust a clock,
  apply replay/state rules, or open a relationship.
- Independent review is final `ACCEPT` with no high, medium, or low findings.
  Worker, manager, and reviewer gates pass 6 focused sealed-invitation tests,
  all 249 core tests, all 87 integration tests, all 8 FFI tests, formatting,
  locked/offline check and warnings-denied Clippy, locked/offline release build,
  provenance verification, and diff hygiene. Private provenance SHA-384 is
  `a30fd32b0b8873adb4168625fd5173fd49b82547c353f6903b3b023071e73acbd3ccc94a4395f4348c81176d4597ac23`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- No provider/private state, registry, public API, FFI/ABI, Dart, app, loader,
  package, ordinary-runtime, release, or shipping surface is enabled. No new
  owner decision is required. The next bounded phase is a fresh read-only
  Bundle 4 bootstrap-reply structural-envelope seam review.

## 2026-08-26 Bundle 4 receive-possession structural closure

- The first approved Bundle 4 slice is implemented in the private,
  release-excluded native runtime. It consumes the complete Bundle 3
  conditional terminal by value and atomically validates the P0-to-P1 then
  P1-to-P0 receive-possession challenge-envelope candidates against the two
  response-authenticated obligations retained by Bundle 3.
- Each exact 2,130-byte envelope must contain canonical SRBE-1 framing, the
  direction's exact authenticated 436-byte challenge header, a 1,120-byte
  encapsulation, an exact 458-byte ciphertext, the typed ciphertext digest,
  and the final envelope digest. The final digest must equal the independent
  authenticated claim already owned by the predecessor graph.
- Exact 182-byte HPKE info and 72-byte AAD are reconstructed solely from
  retained relationship, direction, challenge, receive-key, manifest, and
  header authority. The caller supplies only the two envelope byte strings;
  no header, plaintext, key, digest, purpose, direction, info, or AAD authority
  can be substituted.
- The private, non-copyable structural terminal owns the complete unchanged
  Bundle 3 predecessor plus two nominally direction-typed
  `PendingHpkeAuthentication` results. This proves canonical structure and
  authenticated digest binding only. It does not validate X-Wing
  encapsulation, run HPKE, decrypt or compare plaintext, prove recipient-key
  possession, discharge either obligation, trust a clock, apply state, or
  declare the relationship open.
- Independent adversarial review is final `ACCEPT` with no high, medium, or low
  findings. Worker, manager, and reviewer gates pass 7 focused structural
  tests, all 243 core tests, all 87 integration tests, all 8 FFI tests,
  formatting, locked/offline check and warnings-denied Clippy, locked/offline
  release build, provenance verification, and diff hygiene. Private provenance
  SHA-384 is
  `3b63bf320ba2dbc8e38699340acd6f1f17cdedccf866dcb3ad9bd236eb9d44465733730a82be5aba4bbf71bad7d27732`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- No provider/private state, registry, public API, FFI/ABI, Dart, app, loader,
  package, ordinary-runtime, release, or shipping surface is enabled. No new
  owner decision is required. The next bounded Bundle 4 phase is a fresh
  read-only seam review for the sealed-invitation structural envelope while
  both receive-possession obligations remain pending later HPKE authentication
  and atomic discharge.

## 2026-08-26 Bundle 3 checkpoint 5 and Bundle 3 closure

- The fifth and final approved Bundle 3 slice is implemented in the private,
  release-excluded native runtime. It repairs the finalization projection to
  derive the retained bootstrap-instance ID solely from authenticated Bundle 2
  transcript authority, then consumes the complete readiness terminal by value
  and atomically validates the P0 endpoint followed by the P1 endpoint
  `RelationshipOpenFinalization` object.
- Each exact 7,548-byte wrapper contains a 730-byte core and two ordered strict
  hybrid proofs. P0 proves with its outgoing sender-control and incoming
  receiver-control; P1 uses the mirrored pair. The core binds the retained
  bootstrap/relationship, both complete activation chains, all four readiness
  terminals, endpoint role, an arbitrary strictly increasing open interval,
  and endpoint-typed nonzero finalization ID and nonce.
- The private, non-copyable `Bundle3ConditionalTerminal` owns the complete
  unchanged readiness predecessor and both typed endpoint results. It retains
  exact cores, typed digests, both TBS values, terminal digests, and dynamic
  fields. The complete Bundle 1-3 authority graph and both unresolved
  possession-envelope obligations remain owned unchanged by value.
- This is a conditional semantic terminal, not an unconditional open
  relationship. It applies no state, trusts no clock, makes no currentness
  claim, authenticates or decrypts no envelope, and discharges neither
  obligation. It has no accessor or consumer yet; only a future private Bundle
  4 structural-envelope checkpoint may consume it by value.
- Independent review is final `ACCEPT` with no high, medium, or low findings.
  Worker, manager, and reviewer gates pass 9 focused finalization tests, all
  236 core tests, all 87 integration tests, all 8 FFI tests, formatting,
  locked/offline check and warnings-denied Clippy, locked/offline release build,
  provenance verification, and diff hygiene. Private provenance SHA-384 is
  `9f361a34909068ce83e133f917ce7dec7c5275f5c4b54d8d2443defacb7ee33b518d8bbc6a28b63db73ac12cc7d1e09f`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- Bundle 3's five-checkpoint implementation is therefore closed without
  enabling any public API, FFI/ABI, Dart, provider, carrier, app, loader,
  package, ordinary-runtime, release, or shipping surface. No new owner
  decision is required. The next bounded phase is a fresh read-only Bundle 4
  seam review selecting the smallest provider-free structural validation that
  can bind the two retained envelope candidates to the two unresolved
  obligations without authenticating/decrypting HPKE or claiming discharge.

## 2026-08-26 Bundle 3 checkpoint 4 closure

- The fourth approved Bundle 3 slice is implemented in the private,
  release-excluded native runtime. It consumes the complete possession terminal
  by value and atomically authenticates exactly twelve objects in fixed order:
  four sender/receiver readiness declarations followed by
  proposal -> armed -> commit -> acknowledgment for each relationship
  direction.
- The resulting non-copyable readiness terminal owns the unchanged possession
  terminal, four nominal readiness results, and two direction-typed activation
  lanes. All authenticated IDs, nonces, arbitrary proposed activation times,
  exact cores, typed digests, TBS values, and terminal digests are retained.
  The complete prior relationship graph and both unresolved possession-envelope
  obligations remain owned unchanged by value.
- Initial adversarial review found one high checkpoint-5 handoff defect: the
  finalization projection omitted four readiness terminals and the four exact
  bootstrap controls needed by the endpoint proof maps, and it was inaccessible
  to a sibling checkpoint module. The repair adds a borrow-only sibling-private
  projection derived solely from the readiness terminal. It contains complete
  relationship binding, all four readiness terminals, both complete activation
  chains, and four direction/role-typed controls with the exact P0 and P1 proof
  maps. No caller input, reparsing, substitute authority, or public escape is
  possible.
- The repaired regression uses a fully authenticated alternate relationship and
  control graph under both canonical role maps, then proves all checkpoint-5
  dependencies, the complete prior graph, and both unresolved obligations
  survive exactly. Fresh independent re-review is final `ACCEPT` with no high,
  medium, or low findings pending.
- Worker, manager, and reviewer gates pass 7 focused readiness groups, all 227
  core tests, all 87 integration tests, all 8 FFI tests, formatting,
  locked/offline check and warnings-denied Clippy, locked/offline release build,
  provenance verification, and diff hygiene. Private provenance SHA-384 is
  `660724035e75fb318a003885c1dff5c24fb1adf6e9a863011902e33d344143f4e206423c1748850e85a99d0b488db049`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- This checkpoint proves authenticated readiness and activation graph closure;
  it does not apply state, trust a clock, declare either direction open,
  authenticate or decrypt an envelope, discharge either obligation, or enable
  transport, provider, ordinary-runtime, release, or shipping behavior. No new
  owner decision is required. The next bounded continuation is checkpoint 5:
  both endpoint `RelationshipOpenFinalization` objects and one private
  conditional Bundle 3 terminal that still owns the two unresolved obligations
  for Bundle 4 structural-envelope validation.

## 2026-08-26 Bundle 3 checkpoint 3 closure

- The third approved Bundle 3 slice is implemented in the private,
  release-excluded native runtime. It consumes the complete checkpoint-2
  terminal by value, authenticates the P0-to-P1 then P1-to-P0
  `ReceiveKeyPossessionResponse` objects, and reconstructs each exact challenge
  header/plaintext semantic pair before publishing one opaque internal
  possession terminal.
- Each direction becomes one nominally typed unresolved envelope obligation.
  The obligation retains the authenticated semantic pair, complete fixed HPKE
  tuple, manifest and receive-key binding, response-authenticated envelope
  digest claim, and response terminal. This checkpoint does not parse,
  authenticate, decrypt, or claim currentness for an envelope; that remains the
  approved Bundle 4 boundary.
- Initial adversarial review found one high authority-preservation defect: a
  narrowed handoff discarded relationship, sender-head/key, and manifest
  authority needed by later readiness and established-envelope stages. The
  repair keeps the complete non-copyable `Bundle3InitialTerminal` unchanged by
  value, uses only a scoped sibling-private borrowed projection during
  validation, and moves the original authority into the possession terminal.
  No caller re-supply, reparsing, accessor, clone, or partial result exists.
- The repaired regression proves a fully authenticated alternate relationship,
  sender-head ID, sender-key ID, sender-auth public-key graph, intervals, and
  terminal digests survive the move exactly and that downstream relationship
  binding derives solely from retained authority. Fresh independent re-review
  is final `ACCEPT` with no high, medium, or low findings pending.
- Worker, manager, and reviewer gates pass 8 focused possession tests, all 220
  core tests, all 87 integration tests, all 8 FFI tests, formatting,
  locked/offline check and warnings-denied Clippy, locked/offline release build,
  provenance verification, and diff hygiene. Private provenance SHA-384 is
  `7e6933192cc7d19c1fc00994aa75478c1b4072d82615149fd0e04a6bd95ffce19b319163190b211116d342aae95d1165`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- No registry, collision implementation, public API, FFI/ABI, Dart, carrier,
  provider, loader, package, app, ordinary-runtime, release, or shipping surface
  is enabled. No new owner decision is required. The next exact bounded
  continuation is Bundle 3 checkpoint 4: receiver readiness and activation,
  consuming the complete retained relationship and possession authority by
  value before checkpoint 5 finalization/conditional terminal.

## 2026-08-26 Bundle 3 checkpoint 2 closure

- The second approved Bundle 3 slice is implemented in the private,
  release-excluded native runtime. It consumes the authenticated Bundle 2
  terminal by value and atomically validates both directional
  `SenderAuthHead` objects plus both directional `ReceiveEpochManifest`
  objects before publishing one opaque internal continuation terminal.
- The validator accepts arbitrary contract-conformant authenticated
  relationship, head, epoch, and key identifiers rather than retaining sample
  evidence values as authority. All typed identifiers must be nonzero, each
  validity interval must increase, all four objects must share one relationship
  identifier, and the fixed direction, generation, manifest-limit,
  predecessor, Bundle 2 binding, hybrid-authentication, and prior/new key
  collision rules remain enforced.
- `RECEIVE_MANIFEST/0x800B` and `RECEIVER_READINESS/0x800C` are admitted to the
  private registry in exact append-only order. This checkpoint parses only the
  receive manifests; receiver-readiness semantics remain deliberately deferred
  until possession authority exists at the later approved checkpoint.
- Initial adversarial review found one high fixture-specific-runtime defect and
  one medium causal-negative coverage gap. Both are handled. Fresh independent
  re-review is final `ACCEPT` with no high, medium, or low findings pending.
- Worker and manager verification pass 10 focused Bundle 3/collision tests,
  all 212 core tests, all 87 integration tests, all 8 FFI tests, formatting,
  locked/offline check and warnings-denied Clippy, locked/offline release build,
  provenance verification, and diff hygiene. Private provenance SHA-384 is
  `7f1d39430aee0ad29ffe2e478b82e3e5be08253410f44fbd576c2105ba5f8b5e72a46beffd576df00c5b82a2c9d96e1a`.
  FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release library exports no symbols.
- No FFI/ABI, Dart, carrier/HPKE, loader, package, ordinary-runtime, release, or
  shipping surface is enabled. No new owner decision is required. The next
  exact bounded continuation is Bundle 3 checkpoint 3: both authenticated
  possession responses and the two still-unresolved envelope obligations,
  followed by the same independent review and confinement gates.

## 2026-08-26 v5 evidence closure and owner-gate correction

- The complete v5 qualification closure is technically final. Windows passed
  the reviewed writer-race premise, two consecutive fast runs, one full
  acceptance run, one record, an evidence-only commit, fixed read-only verify,
  and fresh retained-evidence review. The independently reconstructed Windows
  root is
  `17ca8e053461f93dfffe497eed679a44274eeaed77bf8197acdbbe6abe252b2b14f03e88acf262397aa350a568a06934`.
- The reviewed v5 owner combiner source is retained in
  `22c6f385dc1714ce1a344351fbdd3fa54b547517`. The canonical two-file output is
  retained in exact output-only commit
  `d1d3fdbb41df6c765f5e3c1990141ac29be66940`. Generated-byte and final
  retained-byte reviews both returned `ACCEPT` with zero findings, and fixed
  read-only verification preserved both files' bytes and metadata.
- Exact evidence digest
  `ca513dd5229d0a6cc1e7af604e628f0ca1e0a0040eb9b695761928653b20674cb9c86a6c3fb02f2055e23afb22891bb8`
  is recorded for traceability. It is a technical checkpoint against the
  already-approved product and architecture contract, not a product choice for
  The project owner to ratify. The development manager records this closure as
  `CONTRACT_CONFORMANT` under the standing owner direction.
- This supersedes older current-state text requiring the project owner to separately
  repeat or accept the literal digest before internal work can continue. A new
  owner gate is required only if later evidence exposes a materially changed
  product, privacy, protocol, architecture, risk, cost, or shipping choice.
- Product direction is unchanged: public contact identifiers remain
  user-rotatable aliases rather than exposed permanent account identifiers;
  richer multi-alias/expiry/retire/block management remains planned product
  scope; and hybrid post-quantum confidentiality/authentication remains a `v2`
  requirement using the reviewed X-Wing/ML-KEM plus strict
  Ed25519-and-ML-DSA posture.
- Ordinary/release runtime remains `REJECT`. This closure does not ship product
  behavior, enable release selection, claim provider production readiness, or
  close M8-023. It unlocks only the next approved release-excluded internal
  Bundle 3 implementation for `RECEIVE_MANIFEST/0x800B` and
  `RECEIVER_READINESS/0x800C`, followed by the existing review and conformance
  gates.

## 2026-08-25 v5 Windows/x64 run ledger

- Android/arm64 is closed and independently accepted. Windows/x64 is the final
  live platform root required before the dormant six-root combiner can run.
- The Windows lane is development-only qualification of the same sealed v5
  package. It does not enable ordinary runtime selection, change protocol or
  product behavior, or accept the final successor.
- The Mac source gate runs against the exact clean synchronized checkpoint.
  Live Windows rungs require Syncthing to deliver that exact source closure to
  the Windows host before the first NTFS premise or build runs.
- The device-free source gate passed. The Windows PC is online and Syncthing
  reports the `sigrelay` folder at 100% completion with zero missing bytes,
  items, or deletes. The reviewed mcp-app-inspector project
  `sigrelay-m8-022-application-requalification-v5-windows-live` exposes only
  fixed qualification targets and artifacts. The project owner supplies the scoped
  temporary capability lease; the development manager invokes and monitors the bounded Windows
  ladder without using the project owner as a PowerShell or log relay.

| Run ID | Target | Expected duration | Hypothesis / new information | Ladder rung | Result | Record/verify state |
|---|---|---:|---|---|---|---|
| `M8-023-V5-WINDOWS-SOURCE-001` | `source-self-test` | under 2 minutes | Exact synchronized Windows source and all device-free mutation/lifecycle fences pass on the activation checkpoint. | source/static | `PASS` | locked |
| `M8-023-V5-WINDOWS-WRITER-RACE-001` | `writer-race-self-test` | under 45 seconds | The Windows NTFS host satisfies the exact exclusive-writer and owned publication/cleanup race premises. | NTFS premise | `PASS` in 9,581 ms | locked |
| `M8-023-V5-WINDOWS-FAST-001` | first `fast-self-test` | about 10 minutes | One clean native x64 build executes the shared positive path and exact ordered twelve-case runtime-negative registry without evidence. | targeted fast 1/2 | `PASS` in 115,530 ms | locked |
| `M8-023-V5-WINDOWS-FAST-002` | second `fast-self-test` | about 10 minutes | The identical synchronized source/host path repeats the full fast registry consecutively. | targeted fast 2/2 | `PASS` in 112,783 ms | locked |
| `M8-023-V5-WINDOWS-FULL-001` | `self-test.ps1` | about 20 minutes | The complete Windows acceptance suite passes after the source, NTFS premise, and both fast gates. | full acceptance | `PASS` in 468,421 ms | locked |
| `M8-023-V5-WINDOWS-PRE-RECORD-001` | fresh adversarial pre-record review | read-only | The exact ladder and clean captured closure are safe for one record invocation. | pre-record review | `ACCEPT`; 0 pending / 0 rejected findings | locked |
| `M8-023-V5-WINDOWS-RECORD-001` | `record.ps1` | about 20 minutes | Publish only the canonical exact six-file Windows evidence set after all bound-input rechecks. | record | `PASS`; evidence-only commit `a5b555f` | published |
| `M8-023-V5-WINDOWS-VERIFY-001` | `verify.ps1` | about 20 minutes | Rebuild, compare, and replay the retained Windows evidence without changing bytes or metadata. | verify | `PASS` in 86,873 ms; retained bytes/metadata unchanged | verified |
| `M8-023-V5-WINDOWS-RETAINED-REVIEW-001` | fresh retained-evidence review | read-only | Independently reconstruct the committed Windows root and bounded claim. | retained review | `ACCEPT`; root `17ca8e05...6934`; 0 pending / 0 rejected findings | verified |

## 2026-08-25 v5 Android live run ledger

- The project owner confirmed the qualification phone is connected and authorized.
  The exact SDK ADB sees one device, serial `<device-serial>`, in `device` state;
  it reports Android API 36 and primary ABI `arm64-v8a` while awake/unlocked.
- The source checkpoint before the ledger update was clean and synchronized at
  `3d8cc9f`. This ledger update is the only planned source-state change before
  running the reviewed ladder; the resulting clean synchronized commit is the
  exact activation commit for every Android rung.
- This is development-only qualification of the sealed v5 package. It does not
  enable an ordinary runtime, accept the package, alter protocol semantics, or
  publish evidence before the record rung.

| Run ID | Target | Expected duration | Hypothesis / new information | Ladder rung | Result | Record/verify state |
|---|---|---:|---|---|---|---|
| `M8-023-V5-ANDROID-SOURCE-001` | `source-self-test` | under 2 minutes | Exact synchronized source and lifecycle fences still pass after the device wait. | source/static | `PASS` | locked |
| `M8-023-V5-ANDROID-PREMISE-001` | `premise-microprobe` | under 10 seconds | The one selected phone satisfies the real ADB/device/API/ABI/awake/unlocked/absence premises. | premise microprobe | `PASS` | locked |
| `M8-023-V5-ANDROID-FAST-001` | first `fast` | about 5 minutes | One clean APK build executes the canonical thirteen-scenario registry without evidence publication. | targeted fast 1/2 | `PASS` | locked |
| `M8-023-V5-ANDROID-FAST-002` | second `fast` | about 5 minutes | The identical synchronized source/device path repeats the full fast registry consecutively. | targeted fast 2/2 | `PASS` | locked |
| `M8-023-V5-ANDROID-FULL-001` | `self-test` | about 15 minutes | The acceptance suite, including retained-seal negatives and the same live registry, passes only after both fast runs. | full acceptance | `NEGATIVE_MATRIX_INSTALL_TIMEOUT` after 180 seconds | locked |
| `M8-023-V5-ANDROID-SOURCE-002` | repaired `source-self-test` | under 2 minutes | The reviewed timeout/cleanup repair and its device-free adversarial regressions pass on the new synchronized checkpoint. | repaired source/static | `PASS` | locked |
| `M8-023-V5-ANDROID-PREMISE-002` | repaired `premise-microprobe` | under 10 seconds | The selected phone still satisfies the exact transport/device/API/ABI/awake/unlocked/absence premises. | repaired premise | `PASS` | locked |
| `M8-023-V5-ANDROID-INSTALL-CYCLE-001` | `install-cycle-microprobe` | up to 12 minutes | One APK completes absent -> install/bind -> uninstall/absence -> reinstall/bind -> final cleanup under the reviewed soft/hard supervisor. | repaired install lifecycle premise | `PASS` in 6.093 seconds | locked |
| `M8-023-V5-ANDROID-FAST-003` | first repaired `fast` | about 5 minutes | The repaired synchronized source executes the canonical thirteen-scenario registry once without evidence. | repaired fast 1/2 | `PASS` | locked |
| `M8-023-V5-ANDROID-FAST-004` | second repaired `fast` | about 5 minutes | The identical repaired source/device path repeats the registry consecutively. | repaired fast 2/2 | `PASS` | locked |
| `M8-023-V5-ANDROID-FULL-002` | repaired `self-test` | about 15 minutes | Full acceptance passes after the repaired premise and both repaired fast runs. | repaired full acceptance | `PASS` | locked |
| `M8-023-V5-ANDROID-PRE-RECORD-001` | fresh adversarial pre-record review | read-only | The repaired ladder and exact clean synchronized source are safe for one record invocation. | pre-record review | `ACCEPT`; 0 pending / 0 rejected findings | locked |
| `M8-023-V5-ANDROID-RECORD-001` | `record` | about 15 minutes | Publish only the canonical exact six-file Android evidence set after all bound-input rechecks. | record | `PASS`; evidence-only commit `9d4622d` | published |
| `M8-023-V5-ANDROID-VERIFY-001` | `verify` | about 15 minutes | Rebuild, compare, and replay the committed evidence without changing retained bytes or metadata. | verify | `PASS` | verified |
| `M8-023-V5-ANDROID-RETAINED-REVIEW-001` | fresh retained-evidence review | read-only | Independently reconstruct the evidence closure and documented claim from committed bytes. | retained review | `ACCEPT`; root `a985033d...fc925`; 0 pending / 0 rejected findings | verified |

- Any live failure is classified as `production`, `harness`, or `environment`
  before another run. The same commit/target/environment is not repeated unless
  a materially new hypothesis is recorded. Record remains locked until all five
  rows above pass and a fresh adversarial pre-record review approves it; verify
  remains locked until the exact six-file evidence-only commit is synchronized.

### Full-run failure classification and repair hypothesis

- The full run reached the shared thirteen-scenario helper after both clean
  builds. Its positive install/launch/receipt chain passed. The immediately
  following negative-matrix `adb install -t` then exceeded the host's
  180-second timeout before any negative app scenario began.
- Device Package Manager logs prove this was a late environment completion:
  session `1422735837` began at 19:12:08 local, the host timeout and immediate
  cleanup ran at 19:15:08, then Android continued the same session and
  successfully installed the exact qualification package at 19:15:52. The
  package verifier therefore completed about 44 seconds after the host timeout.
- Classification is primary `environment`, secondary `harness`, with no
  production failure evidence. Fast/full app-scenario parity is mechanically
  intact; the missed surface is package-install lifecycle liveness and cleanup.
- Immediate cleanup raced the still-active device-side install and initially
  left the isolated qualification package installed after the harness exited.
  The development manager force-stopped/uninstalled that exact test package and confirmed package,
  process, owned scratch, and stable-source absence. The repository remains
  clean and no evidence was published.
- Fresh read-only adversarial review returned `REPAIR_REQUIRED` with no owner
  gate. Before another live run, the harness must translate timeouts to stable
  operation IDs, preserve the primary failure while reporting cleanup outcomes,
  test fake timeouts without a device, and add one bounded exact install-cycle
  premise probe: absent -> install/bind -> uninstall/absence -> reinstall/bind
  -> cleanup. Merely increasing the timeout or repeating the full suite is
  forbidden.
- Any repaired synchronized commit restarts the ladder from source/static,
  existing premise plus the new install-cycle probe, two consecutive fast
  passes, one full self-test, and fresh adversarial pre-record review. Record
  and verify remain locked.

### Timeout-harness repair closeout

- The reviewed repair adds stable timeout IDs, bounded diagnostics, exact-child
  soft/hard install supervision, strict selected-device/package/process
  observations, checked cleanup commands, structured primary/cleanup
  causality, and the exact install-cycle premise probe.
- A host `adb` process exit is not treated as proof that Android's device-side
  installer is terminal. Only exact recognized install success earns that
  classification. Offline, malformed, nonzero, hard-timeout, kill/reap, and
  unexpected post-launch paths remain `UNPROVEN`; device diagnostics and
  cleanup are skipped whenever the exact host child itself is not proven
  terminal.
- Four independent read-only passes found and closed the handler-barrier,
  ambiguous observation, cleanup-result, causality, self-cause, kill/reap,
  post-launch escape, and device-installer terminal-state defects. Final
  acceptance review is `ACCEPT` with zero pending findings and explicitly
  clears the live install-cycle probe. Manager `py_compile`, device-free
  `source-self-test`, and `git diff --check` pass. The reviewed `qualify.py`
  SHA-384 is
  `dcc1079961a2574220e7da466225d5bd4b49fef918b6c6f20810eff9627066def01671f7d4a72b454d2cb895290ba2d7`.
  No repair or review pass ran ADB or touched the phone.

### Android/arm64 evidence closure

- The repaired promotion ladder passed on exact clean synchronized source
  commit `8ba2adc9763f7118dbdb7c75c20c88595bbbd525`: source, phone premise,
  exact install-cycle microprobe, two consecutive thirteen-scenario fast runs,
  and one full acceptance self-test. The full run passed its live checkpoint,
  10 seal/tamper cases, 13 resealed semantic cases, and 12 live/race cases.
- Fresh adversarial pre-record review returned `ACCEPT` with zero pending and
  zero rejected findings. One record invocation published exactly the six
  canonical Android evidence files; the evidence-only commit is
  `9d4622d2130eaec4337eb058a2e10c1608c61f3b` and is synchronized upstream.
- Public read-only `verify` passed after rebuilding, comparing, and replaying
  the retained APK/evidence. Fresh retained-evidence review independently
  checked the six-file census and modes, canonical JSON and cross-links, all
  39 source plus 976 package bindings, APK contents/signature, source/evidence
  ancestry, and the bounded nonclaims. It returned `ACCEPT` with zero pending
  and zero rejected findings.
- The independently reconstructed Android/arm64 evidence SHA-384 is
  `a985033d7eec7e2399509ed28cd998ffddc20e3b62e16e8152bcf2ee3ecebec84aa034557192b9d1466f2a79336fc925`.
  The exact qualification package/process, scratch, and harness/build
  processes are absent. This closes only the documented development Android
  evidence claim; Windows, the six-root combiner, final successor review, and
  separate owner acceptance remain mandatory.

## 2026-08-25 v5 platform-source and macOS evidence closure

- The source-only macOS, Android, Windows, and dormant six-root combiner
  checkpoint landed at `52385bd`; its truthful macOS closure documentation
  followed at `c869029`. The checkpoint contains exactly 29 source files and
  no copied platform evidence or owner output. All source-safe gates pass.
- Manager verification caught two stale Android JNI v4 namespaces before
  commit. Both were repaired and a permanent source assertion now binds the
  Java package/class, Gradle namespace/application ID, manifest activity, and
  both JNI exports. Independent source review is final `SHIP` with no pending
  findings. Two later low documentation-accuracy findings were also handled;
  final re-review is `SHIP` with 0 pending and 0 rejected.
- The macOS source gate, two consecutive fast live passes, full self-test,
  reviewed record, evidence-only commit, and read-only verify all passed. The
  exact eight-file evidence closure landed at `6a1ddd9`; independent retained-
  evidence review is final `SHIP` with no findings. Its SHA-384 root is
  `f385b491a33546ed052ecd8b8dcf5746d22e0963faf0ed0eba54f5885d0b5d398ec02d69e6e334947cc56036fba0fefb`.
  No app process, scratch directory, publication stage, or other residue
  remains.
- Android/arm64 qualification is complete and independently accepted at
  evidence-only commit `9d4622d` with evidence SHA-384 `a985033d...fc925`, as
  recorded above. Windows/x64 qualification is the next platform gate before
  the six-root combiner and final owner digest.

## 2026-08-25 v5 package and portable-evidence closure

- The deterministic v5 successor is retained at package SHA-384
  `a16b1cc80bdf8bf0b0afee0698f9ad7ce48c3dc2a4de54175dd7a7662797994994212c9389443c55df2cff3e212b6705`.
  It contains 974 manifest records and 976 files: all 897 v4 predecessor
  vectors remain byte-identical and exactly 72 new paths cover the four new
  `RECEIVE_MANIFEST` / `RECEIVER_READINESS` carriers. Independent generation
  and retained-byte review are final `SHIP` with no findings.
- The v5 provider source landed at `fc7d2d9`, the fresh CIRCL receipt landed at
  `416ddaf`, and the Rust provenance receipt landed alone at `5856bc7`.
  Independent retained-evidence review is final `SHIP` with no findings. The
  checked-artifact-set SHA-384 is
  `5f33869ba8c0d7ad14b09a008eee7b4d7aefed5cc6320a34f9283f0738f2f5a5f75672d13aa921ce21bd8362285bced3`;
  Rust provenance SHA-384 is
  `9009e11c39ceb9a2bccf9da4555bb85189cc8ca8730ecbd71963132890f73d3b4340954e5d2bcdd993b042ddee5563fb`.
- These are development qualification inputs, not owner acceptance or a
  shipping/runtime change. macOS, Android, Windows, the six-root combiner, and
  final full-successor review remain fresh mandatory work before the project owner is
  shown the exact digest whose acceptance can unlock parsing tags `0x800B` and
  `0x800C`.

## 2026-08-25 Bundle 3 checkpoint 1 closure

- The first owner-approved Bundle 3 slice is implemented: the authenticated
  bootstrap graph now retains a private, typed nine-role prior-key collision
  set before any Bundle 3 parser is introduced.
- All 36 cross-role raw key-ID pairs and all 16 possible same-width public-key
  material pairs reject equality. The remaining 20 cross-family material pairs
  are structurally distinct by fixed width. Equal generation counters remain
  valid, and the existing nonce rules are unchanged.
- The set is constructed only after authentication and canonical role mapping,
  then moves by value through the pre-transcript and transcript projections
  into the existing opaque terminal. It has no clone path, public accessor,
  parser, provider, FFI, public API, or runtime acceptance effect.
- Independent adversarial review is final `SHIP` with no findings. Manager
  verification passes the four focused tests, all 201 core tests, all 87
  integration tests, all 8 FFI tests, formatting, provenance verification, and
  diff hygiene. Private provenance SHA-384 is
  `5a15b3f5bb39c9198889792049ed79cb034b12ef3b3e68c0fe3daea4535e707e5fd54fe22a826ce508a1b71cbb725c61`.
- Parsing `RECEIVE_MANIFEST` (`0x800B`) and `RECEIVER_READINESS` (`0x800C`)
  remains locked. The next safe phase is to materialize and fully qualify the
  v5 successor, then present its exact digest for the separate owner acceptance
  required before those tags can enter the runtime.

## 2026-08-25 reviewed diagnostic launcher closure / live pass

- The four-file development-only launcher checkpoint landed and was pushed at
  `f7ba15e`. It contains one fixed Cargo `Popen` call per invocation, exact
  parser/adapter SHA-384 and 302-row/148-ID registry gates before execution,
  non-blocking distinct-pipe drainage, a 120-second deadline, bounded JSON-only
  output, process-group TERM/KILL/reap cleanup, and disposable Cargo state.
- Seven focused test groups pass without Cargo, Rust, or generator execution.
  They include fake failure and signal-phase injection, source-hash mutations,
  setup rollback, real Python-only stdout/stderr EOF-order traces, exact first
  diagnostic classification, and a real SIGTERM-ignoring descendant cleanup.
  Initial adversarial review found five issues; all five are handled and final
  independent re-review is `SHIP`, with 0 pending and 0 rejected findings.
- The sole live invocation ran against synchronized commit `f7ba15e` with
  `python3 -I -S -B scripts/run_stage3_diagnostic_attempt.py` from the frozen
  requalification-v5 suite. It made one Cargo/generator start and returned in
  about 50 seconds with exact bounded result
  `{"diagnostic_id":null,"status":"CHILD_PASS"}`. The repaired generator
  therefore produced the accepted v4 prefix plus the exact v5 additions under
  the comparator exercised by this checkpoint.
- No retry occurred. No raw child output or candidate bytes were retained, no
  Git or ordinary-runtime acceptance changed, no temporary launcher directory
  remained, and no launcher/Cargo/generator process remained. This is a
  development qualification result, not a shipping or owner-acceptance claim.
  Work may now continue toward Bundle 3 from this reviewed passing checkpoint.

## 2026-08-25 non-blocking diagnostic adapter closure / launcher continuation

- The bounded process-adapter contract landed and was pushed at `1b97c07`.
  Initial adversarial review found five design gaps; the corrected contract is
  final `SHIP` with all 5 handled, 0 pending, and 0 rejected.
- The exact four-file implementation landed and was pushed at `e03e96e`. It
  adds one private non-blocking stdout/stderr pump, exact fail-closed child
  result coupling, focused tests, and schema/README truth. It contains no child
  launch, Cargo/generator invocation, timeout/signal supervisor, slot, marker,
  reservation, candidate retention, successor byte, or acceptance capability.
- The focused suite passes 11/11. It covers simultaneous-ready fairness,
  sustained post-poison drainage, selector/read interruption, selector setup/
  register/read/close failure, parser feed/end failure, exactly-once EOF,
  both real-pipe EOF orders, descriptor ownership/flag preservation, valid-
  state duplicate exit, observable `OPEN`/`DRAINED`/`ADAPTER_FAILED`/
  `TERMINAL` transitions, and hostile classifier types. Independent
  implementation review initially found four gaps; final re-review is `SHIP`
  with all 4 handled, 0 pending, and 0 rejected.
- At this adapter-only checkpoint, historical attempt slots / supervisor-owned
  Cargo starts / generator executions remained `2/2/2`; retained successor
  bytes remained zero. No Rust
  test, v5 generator, live supervisor, VM, container, or platform suite ran.
- The project owner confirmed continuation after the conventional-VM reset. The next
  development step is a separately bounded launcher/state checkpoint followed
  by one deliberate v5 generator/comparator invocation. Each invocation may
  start Cargo at most once and may not retry automatically after an ambiguous
  or failed result. A diagnosed failure may use a fresh attempt identity after
  repair/review when risk, cost, and side effects remain inside the already
  approved development boundary; the old permanent non-retry rule and repeated
  owner gate are abandoned as workflow ceremony.

## 2026-08-25 owner-directed halt and conventional VM reset

- The project owner explicitly halted the custom proof-grade VM custody/recovery
  successor chain. The final-bv capture premise and every final-b* successor
  are permanently abandoned and must not be constructed, reviewed, installed,
  or executed.
- The project owner authorized straightforward cleanup of the exact temporary state
  created by this development-only workflow and a restart using a conventional
  isolated VM approach. This changes only development-test infrastructure; it
  does not change shipping sigRelay code, protocol/privacy/security semantics,
  or ordinary-runtime disposition.
- Cleanup is restricted to the authenticated `_sigrelaybuild` temporary
  account, the exact root-owned M8-023 protected-build directories/anchor and
  installed launcher, the mounted custom source-construction image, and the
  untracked top-level `.m8-023-linux-vm-*` construction/review artifacts. The
  tracked repository, staged M8-022 work, the existing unrelated default VM
  profile, and all unrelated user data are out of scope.
- The replacement route is a dedicated, separately stoppable Colima VM profile with no
  host-directory mounts. The candidate runs as a non-root process in a
  read-only Node 22.23.1 container with no network, no Linux capabilities,
  `no-new-privileges`, bounded CPU/memory/PIDs, and only temporary in-guest
  scratch space. The profile is separate from the existing unrelated VM;
  each qualification container is destroyed after its run and the profile is
  stopped when idle.
- This route provides practical development isolation, not a proof against a
  Linux kernel or hypervisor escape. That narrower claim is intentional and
  accepted in place of the abandoned byte-for-byte custom-kernel custody proof.
- Cleanup removed the exact mounted custom source image, root-owned protected-
  build state/launcher, and all 898 top-level untracked
  `.m8-023-linux-vm-*` targets. Approximately 46 GB was recovered. Absence was
  verified, and the existing unrelated default Colima profile was not modified.
  The one cleanup residue is the inert hidden account
  `_sigrelaybuild`: it has no processes, home data, or secure token, but macOS
  OpenDirectory repeatedly hung while deleting its record and SIP prevented
  direct record removal. No reboot or security-control bypass was attempted.
- Conventional profile `sigrelay-m8-023` was created in about 34 seconds with
  2 CPUs, 2 GiB RAM, a 10 GiB disk, Apple Virtualization, and no host mounts.
  Guest inspection confirmed that host user paths were absent. Official
  `node:22.23.1-bookworm-slim` at digest
  `sha256:6c74791e557ce11fc957704f6d4fe134a7bc8d6f5ca4403205b2966bd488f6b3`
  was selected for the bounded run.
- A non-root, read-only, no-network/no-capabilities smoke passed, including
  blocked outbound networking and absent host paths. The exact historical
  candidate and payload bytes were then recovered from preserved execution
  records and independently matched their frozen SHA-384 values before use.
  The tracked Linux harness ran once and returned:
  `PASS|EVALUATIONS=1|REALM_LOCAL_STUB_EXEC_CALLS=2|REALM_LOCAL_STUB_WRITE_CALLS=2|ZERO_INPUT_POLLS=2/2`.
  Candidate SHA-384 was
  `33198dc01d4d92bf3d0df455ee3173652f64e31dc343ede297636126e67c0bf795ba84b2aa4218fffbf18fc8aacbc9ad`;
  payload SHA-384 was
  `3c5bf74457f7240371f2376beda4a102b8a45392fbaa06e0a1bb7efe8532324b6bdbddf3516441d08282ef0021ae1667`.
- The exact test container was removed and the dedicated VM profile was
  stopped. It remains installed and can be restarted without repeating the
  discarded custom-kernel build. This conventional-VM reset and bounded
  qualification workflow is `COMPLETE`; broader M8-023 implementation remains
  in progress.

## 2026-08-25 final-bu review rejection / final-bv evidence-input gate

- Fresh review rejected final-bu before any live action. Its exact-fence
  harness rewrote the production sequence-44 size/digest constants to accept a
  synthetic 10,874-byte journal instead of the frozen 11,159-byte journal at
  SHA-384
  `fc0b0e490eebdef1d825fe94b9989caf3943a68a74a5f174684765d8aa6fc6d517d6bb6fcfea8bdf4775922e31e018cb`.
  Its 13 external-read shims were also argument-blind and order-blind. Final-bu
  and every predecessor are frozen and unconditionally nonactionable.
- `REJECT_CONSTRUCTION`: final-bv was not constructed. A bounded search of the
  repository and preserved session evidence found the authenticated size,
  digest, 41-row structure summary, and post-failure observations, but no copy
  of the exact 11,159 journal bytes. No 11,159-byte repository, home-directory,
  Trash, or temporary `journal.json` copy was found. Synthesizing different
  bytes or intercepting SHA-384 would counterfeit the production authority, so
  no final-bv artifact, identity, census, self-hash, authority, or lifecycle
  claim exists.
- A future final-bv construction first requires a separately reviewed,
  descriptor-bound, read-only capture of the existing frozen journal bytes.
  The capture must bind Application Support, stage, journal, both images, and
  installed-launcher name-to-descriptor identities before/after; prove the
  exact journal size/digest and canonical domain authentication; and preserve
  the raw bytes for an authenticated non-live fixture. The fixture must then
  bind every external-read shim to exact call order, positional/keyword
  arguments, paths, mountpoints/devices, descriptor/stat custody, and result
  shape, with adversarial drift cases. That capture requires its own review;
  no live/root/admin command is currently authorized.
- No shipping sigRelay source or semantic changed. No final-bv artifact was
  created, no heavy gate was needed, and no verifier process remains. No
  microprobe, `sudo`, root/admin query, retained or terminal preflight, OD or
  account operation, helper/launcher action, lifecycle, cleanup, image/mount/VM
  operation, build, inspection, rollback, `dscl`, `hdiutil`, or commit ran.

## 2026-08-25 final-bt review rejection / final-bu bounded evidence successor construction

- Fresh review rejected final-bt before any live action because its claimed
  retained-preflight execution substituted modeled namespaces and validator
  stubs at the exact final-bc-verifier/final-bm-transaction boundary that had
  failed live in final-bs. Final-bt and every predecessor are frozen and
  unconditionally nonactionable.
- `ACCEPT_CONSTRUCTION`: final-bu is a distinct 18-artifact, development-only
  successor. Production and lifecycle semantics are preserved from final-bt;
  only family/identity bindings and the bounded evidence harness changed. No
  shipping sigRelay application/backend, protocol, privacy, security, or
  milestone semantic changed.
- The exact documented retained-preflight heredoc now executes authenticated,
  dispatcher-free frozen final-bc, frozen final-bm, and final-bu AST prefixes.
  It installs the real final-bu adapter, invokes the original final-bc
  installed-launcher verifier with its exact final-bc globals, and invokes the
  real final-bu `validate_final_bm_post_detach_state` against a
  production-derived 41-row sequence-44 model. Only 13 bounded external/live
  read boundaries are replaced; all namespace, adapter, verifier, classifier,
  and retained-validator production functions are real.
- Sixteen actual-fence namespace/provenance mutations reject, including bare
  final-bm, final-bc as main namespace, altered globals/wrappers, final-bm or
  final-bu verifier substitution, wrong final-bc full/normalized identity,
  wrong final-bm rollback/checkpoint/parser provenance, prior adapter sentinel,
  omitted/substituted terminal-classifier adapter, and wrong destination.
- The complete inherited/static suite passes with three real prefixes, one real
  adapter call, one real final-bc verifier call, one real retained-validator
  call, seven exact lifecycle Python executions, five parsed nonexecuted later
  commands, nine descriptor/mutation negatives, and all 60 actual-section
  mutations across 12 command/predecessor edges plus the distinct review node.
  Exact authority reconstruction passes 229755 rows at 17179869184 capacity;
  default and explicit strict replays each pass 1175 files / 1174 assignments /
  zero failures. Shell, Python AST, canonical JSON, plist, C syntax, arm64
  helper/sole `ODRecordDelete` import/ad-hoc signature, normalized self,
  UID/GID/mode/nlink, distinct-inode, final-bt census preservation, scoped
  diff, and whitespace gates pass.
- Exact final-bu identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `c77526857cf29b28c076f8aabf8e9e81e6dc257f87bb8bfcf4252900b946633bb54eda7730703ad82bba2642011bc118`;
  - execution authority: 10835 / `987ac5212c387985fb21c02a1603f8a5968e1e923ccad038b4194d2561ad99745ccf455dd5fa82e999467dc54eadf807`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 363116 / `74cc792971691190df0882fe8ea5d3aa62441840a378650f6ea6b93df3da06890edc867db6ca16ff36ab3f28071ba1d8`;
  - authority generator: 59354 / `900c5292b30797e81c63a7de0c0b3773cf0b7669be05e10a0fcd59ab33381ed8a16b4c7a031824a2b2a81a9d79b4f3d8`;
  - protected-input authority: 78581782 / `25dc24b58c761da3fbaf4e93ee7c0fe11e141b9cce0469d5ee6865c05491985d21cf06280aff7c7701c48fd5df8ac155`;
  - receipt helper: 50101 / `c91aed788fdb2322f4bcc652cfb787698879b094b8ae28272cfd296d86022589db9ef846a43ff5d5816a721750c76de9`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `203906a988362c5db49355873dcb349b740db629d3d56e20ceae47dda1aa00cc99bb24ab85b5fb9cc2c25ac73e59eac9`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 317707 / `fa3bd75dac2366bf8725dc5a7a0926205a53c807b13a539a71cffa63f7415159f6cc569238182408e1a7e3732acd4e88`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted 18-artifact census SHA-384 is
  `8d6b1c76a22c7dbb6c9478779001b2cd1542fb5ddd48053274a67ae934a81686026ed2870db47a4909c23f9aed05eccb`.
  Installer normalized self is
  `29e33eaee56b3a89751ade41ac002a6ddc213be6346cc6f0aae6c9a1c06293791a8ef4b0989e0319fbf4a3a8cb558a9c`.
  Final-bt's exact census remains preserved. Manager reproduction independently
  passed the complete real-fence and inherited fixture suite, exact 229755-row
  authority, both strict replays, exact census/self, syntax/AST/JSON/plist/C,
  helper custody, owner/mode/nlink/distinct-inode, final-bt preservation, and
  whitespace gates. Final-bu remains uninstalled, unexecuted, nonactionable,
  and `NOT_QUALIFIED` pending one different fresh independent recovery review.
  No verifier remains and no live/root/admin, account/OD, helper, launcher,
  image/mount/VM, lifecycle, build, inspection, rollback, cleanup, or commit
  action ran.

## 2026-08-25 final-bt bounded namespace/ABI successor construction checkpoint

- `ACCEPT_CONSTRUCTION`: final-bt is a distinct 18-artifact,
  development-only successor. Final-bs and every predecessor remain frozen and
  unconditionally nonactionable. No shipping sigRelay application/backend,
  protocol, privacy, security, or milestone semantic changed, and no
  live/root/admin/account/OD/image/VM/helper/launcher/lifecycle action ran.
- The exact preflight and recovery heredocs authenticate and AST-prefix-load
  frozen final-bc, frozen final-bm, and final-bt. A one-shot sentinel adapter
  preserves final-bm's transaction namespace while installing only final-bc's
  original `verify_installed_launcher` callable with its exact final-bc globals
  and provenance. It rejects bare final-bm, final-bc as the main namespace,
  altered verifier globals/wrappers, final-bt/final-bm verifier substitution,
  wrong source identities or function/parser provenance, prior sentinels,
  double adaptation, and wrong destinations before any live read.
- Exact final-bt sequence 44 -> durable consumed attempt 45 -> exact absence ->
  completion 46 is mapped through a second provenance-checked one-shot adapter
  to frozen final-bm's terminal classifier ABI: complete, absent, no pending
  process recovery, exactly eight post-complete rows, and exact terminal phase.
  The displaced final-bm classifier is retained as a sentinel. Duplicated,
  omitted, substituted, drifted, wrong-phase, present-account, and wrong-
  destination cases reject.
- The installed final-bt dispatcher calls ordinary `rollback()`. Retained
  final-m recovery exists only in the authenticated lifecycle heredoc; no
  `recover_final_bm_post_detach(globals(), ...)` dispatcher edge remains.
  Production helper/OD semantics, durable sequence-45 one-shot behavior,
  protected-root receipt binding, terminal-evidence review gate, and later
  build semantics remain unchanged.
- The complete monolithic inherited/static suite passes. Exact real AST-prefix
  fixtures cover three namespaces, nine namespace/provenance negatives, four
  terminal-classifier mutations, durable 45 before the helper with no deletion,
  sequence-45 absence through 46 and the real adapted classifier, seven exact
  Python lifecycle bodies, five exact parsed nonexecuted commands, nine
  descriptor/mutation negatives, and all 60 actual-section mutations across
  12 command/predecessor edges plus the distinct review node.
- Exact final-bt identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `4f06640a17ee6e3d9f3a412bf97104b049828bc55edce75705b979058816cd0a21831d59644bd6015815f0c2604ffd32`;
  - execution authority: 10835 / `fb2bdd87f423ff70f70268e1c62c85e5a6739e8715b1a3a8f861b1218fa54f0ade874be681010a01a671429f7340a9ab`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 363116 / `c0e2387a271893cd4143aa77536024a540423d8340b8e36e665f803778858f068df366d0f36a82dc9e1c8ee7c959d1a9`;
  - authority generator: 59354 / `4970f8bc0dad7eab321f39ffb6f7323dd73926af6ed70367fde897c38df79f83b7b8e1edc5c55c2375e1bcee4e353307`;
  - protected-input authority: 78581782 / `4503036f8fd151fe32de6bfef737160f36782427c16a853ea1c5032347f1ca237b7d5ab0eb69dcd9e9e6fbc74dd25b06`;
  - receipt helper: 50101 / `951840a46c188fd58c29c41820b5e3052ca65ca113ebc8af6d4de45b00e4cc3499614aecc507e488b5de16339d696750`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `8189b107c5d0e8c8f4155e34179f75cbd2d5a90b3995bceb68b8748ae2395db89d881b3dad9151a1fcc0d23a3509e430`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 284156 / `4908f51f0d916490e33e0852d2a485a41f73aee053847cd8053f63587dfb867f397546c48889689ae6d7be4e4270c863`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted 18-artifact census SHA-384 is
  `d09351919b9b7567628a8c3b50729611e065c678dbec13f3871c4352e8ab03892cc62e1ca67a672e4554a712805983b8`.
  Installer normalized self is
  `81f9f1c69587e59a96049e73690ef384f439b3a4050cc86ffdb6397aecc4cc14992be72aba2dba057a39461aaf4d070d`.
  Authority verification passes at 229755 rows and 17179869184 capacity;
  default and explicit strict replays both pass 1175 files / 1174 assignments /
  zero failures. Syntax/AST/canonical JSON/plist, arm64 Mach-O, exact sole
  `ODRecordDelete` import, source/binary custody, normalized self, mode/owner/
  nlink, distinct-inode, final-bs census preservation, and whitespace gates
  pass. A temp-path production-helper rebuild was deliberately not treated as
  deterministic evidence because Mach-O UUID/signature bytes bind the output
  path; final-bt instead preserves the exact already-qualified final-bo helper
  source and binary bytes, UUID, ad-hoc signature, and no-TeamIdentifier state.
- Final-bt remains uninstalled, unexecuted, nonactionable, and `NOT_QUALIFIED`
  pending one different fresh independent recovery review. Manager reproduction
  independently passed the complete low-priority fixture chain, exact
  229755-row authority verification, both 1175/1174/0 strict replays, exact
  census/self and final-bs preservation, syntax/AST/JSON/plist/helper custody,
  owner/mode/nlink/distinct-inode, and whitespace gates. No verifier remains
  and no live/root/admin command is current.

## 2026-08-25 final-bs live retained-preflight rejection / final-bt required

- After manager reproduction and fresh `ACCEPT`, the exact final-bs lifecycle
  fence 1 passed once with
  `FINAL_BS_UNPRIVILEGED_NATIVE_ISHIDDEN_MICROPROBE_PASS`.
- Exact fence 2 then ran once as a privileged read-only retained-state
  preflight and failed non-retriably with
  `installed root launcher identity/normalized self SHA-384 rejected`. No helper
  installation, recovery, account/OD mutation, journal/image/mount/VM action,
  cleanup, launcher replacement, build, inspection, or rollback followed.
- The source mismatch is bounded: final-bs calls its retained validator with a
  final-bm namespace, so `verify_installed_launcher` expects final-bm normalized
  self although the preserved installed launcher is the authenticated frozen
  final-bc object. The valid retained topology is therefore unrepresentable.
- Final-bs and every predecessor are frozen and nonactionable. Final-bt requires
  a reviewed installed-final-bc namespace/ABI binding that preserves final-bm
  sequence-44 transaction authority and final-bs's one-shot deletion/lifecycle
  semantics. Existing development-only owner authorization applies; no live
  command is current.

## 2026-08-25 final-bs fresh review acceptance / lifecycle authorized once

- A different fresh independent reviewer reproduced final-bs's exact
  census/self/authority, actual 12-edge lifecycle graph, all 60 real section
  mutations, seven exact Python executions, five exact parsed nonexecuted
  commands, nine descriptor negatives, helper/production one-shot semantics,
  custody, full authority, both strict replays, and predecessor censuses.
- `ACCEPT`: no Critical, High, Medium, or Low findings. Final-bs is the sole
  actionable successor. Its exact lifecycle may begin once under the project owner's
  existing development-only authorization; every predecessor remains frozen.
- Only the exact unprivileged first fence is initially authorized. Each later
  fence requires its exact predecessor marker. Any failure or unexpected output
  is non-retriable and freezes the remainder. Cleanup and all later build fences
  remain additionally blocked on the separately mandated fresh terminal-evidence
  review marker. No command had run when this acceptance was recorded.

## 2026-08-25 final-bs bounded actual-section successor construction checkpoint

- `ACCEPT_CONSTRUCTION`: final-bs is a distinct 18-artifact,
  development-only successor. Final-br and every predecessor remain frozen and
  unconditionally nonactionable. No shipping sigRelay application/backend,
  protocol, privacy, security, or milestone semantics changed, and no
  live/root/admin/VM/account/image/helper/lifecycle action ran.
- Final-bs preserves final-br production, exact protected-root receipt binding,
  lifecycle commands, seven exact Python executions, five exact parsed later
  nonexecuted commands, and nine descriptor/mutation negatives. Its repair
  derives the graph from the actual sole final-bs section: twelve exact command
  body digests, twelve exact required-predecessor text bindings, and one
  distinct non-command fresh terminal-evidence review node.
- The exact section accepts. Sixty genuine mutated copies reject for their
  expected structural/binding reason: 12 predecessor-marker removals, 12
  adjacent reorderings, 12 marker substitutions, 12 marker
  duplication/cardinality violations, and 12 later-fence bypass insertions.
  No hand-written event tuple or shortened-prefix set model remains in the
  final-bs gate.
- Exact final-bs identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `a2743999e129d3376bce76731b6f55af6317118d2fc57ea7526c3de6730b71f537a96c6e25ceb1e2651e11f86cb6d59b`;
  - execution authority: 10835 / `d16552112c6edfc36fdb042bcd85b4864fca855e661a13214d3caedb8a5578c8217fcc57865032dd3653d27326ab98db`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 352539 / `979dbebef80f7a632860e875671213915ea3982e58318b7031f72f775972dd5bfaa568e5d4ddd5ee94a3f901a6f28025`;
  - authority generator: 59354 / `8347f3261ca9b1887206332fd6428f5b60c928e8160a443d23454e89eaad69d582888c224c1b1ce86d810f144383618f`;
  - protected-input authority: 78581782 / `c092498895d73bf531a0c2c20129b2a089d7c00cb2ee8b4a823802333daf33883cab978bd7301090b9a6e1a7d385150a`;
  - receipt helper: 50101 / `ed141da3fd631a68197a7ef2c2cc7a5c3ddd5c0d5e5bd8616ebd86f4b4b76c20cb83fba58b61ab58ce10f39f8633d906`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `df2d53b6b5df45283a78adf69208337714a2facadf983cad73d9fde5969da8e4c2eda5e43a94a394bb211156d236230f`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 248427 / `e76302fc2501e89bd6d66c5d9d60126bdf23f1fba455ffc4c5f44b61e6292431a55a8953086678d1757e6203a9d5ccbd`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted 18-artifact census SHA-384 is
  `13ffafaaf83a48c10a002e56597735171d070914b7478923402e2cb471826c1b755d7dcd236a74771d7118b17413cef0`.
  Installer normalized self is
  `4ca9b01c6d302fe6edbf4886302383e4a7180404def7606e63fcaf5087a5d62629ee12dbe0b1cbf177b2c905cb38b2a4`.
  The authority records 229755 rows, 9200246784 allocated 4-K bytes,
  2300061696 headroom bytes, and 17179869184 capacity bytes.
- Manager reproduction independently matches complete low-priority fixtures,
  all 60 actual-section mutations, seven exact Python executions, five exact
  parsed nonexecuted commands, nine descriptor/mutation negatives, exact
  authority reconstruction, both strict 1175/1174/0 replays, exact census/self,
  frozen final-br preservation, syntax/AST/JSON/plist/custody, and whitespace
  gates. Final-bs remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending one different fresh independent recovery review. No
  administrator command is current.

## 2026-08-25 final-br review rejection / final-bs required

- Fresh independent review reproduced final-br's exact identities and focused
  suite, found no separate production-semantic defect, and rejected final-br
  before any live/root/admin action because its claimed twelve marker-order
  negatives are not lifecycle mutations.
- The fixture uses a hand-written distinct event tuple and proves each target
  is absent from a deliberately shortened prefix. It never removes, reorders,
  substitutes, duplicates, or bypasses markers in the actual sole final-br
  handoff section. The emitted `marker_order_rejections=12` and matching
  task/board/handoff claims are therefore false-positive authority.
- Final-br and every predecessor are frozen and nonactionable. Final-bs is the
  bounded fixture successor: preserve final-br production/lifecycle semantics,
  derive the exact marker/fence graph from the actual final-bs handoff, and
  mutation-test removal, reorder, substitution, duplication, and later-fence
  bypass for every edge. Regenerate only dependent identities/authority/docs,
  then repeat manager reproduction and fresh review. No owner gate or shipping
  sigRelay change is introduced.

## 2026-08-25 final-br bounded fixture successor construction checkpoint

- `ACCEPT_CONSTRUCTION`: final-br is a distinct 18-artifact,
  development-only successor. Final-bq and every predecessor remain frozen and
  unconditionally nonactionable. No shipping sigRelay application/backend,
  protocol, privacy, security, or milestone semantics changed, and no
  live/root/admin/VM/account/image/helper/lifecycle action ran.
- Final-br preserves final-bq production functions and exact protected-root
  receipt binding. Its only substantive repair is fixture truthfulness: the
  exact extracted microprobe and all six actual Python heredoc bodies execute
  under fake authenticated descriptors, installer namespaces, and mutation
  traps. The five later privileged shell commands remain parsed exact but are
  explicitly reported as nonexecuted; the fresh terminal-review gate remains a
  separate non-command gate.
- Exact-payload negatives reject source/custody races, short writes, terminal
  validator failure, cleanup rebinding, the second cleanup unlink failure, and
  the consumed sequence-45 deletion retry. Marker-order mutations reject all
  twelve attempted later-fence bypasses. The positive recovery trap records
  exact sequence 44 -> durable `account-od-delete-attempt` 45 ->
  `account-delete-complete` 46 with one deletion edge; cleanup executes both
  actual unlink edges.
- Exact final-br identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `a2743999e129d3376bce76731b6f55af6317118d2fc57ea7526c3de6730b71f537a96c6e25ceb1e2651e11f86cb6d59b`;
  - execution authority: 10835 / `1ac93480666f9aa92f781e59d5268ff1ac367c3d9dd475d4bb9ae121ad263d3a0c822c7a1a31435edde74d23e9e4a183`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 352539 / `ccd97731754ee9f5a2c5bbd5473ab6100ce2c49a73b9b8f715f13eaebfbe91f1ec6b7365d055a280d9bb2d335984ba22`;
  - authority generator: 59354 / `fc702fbd14c2d1dd3d036bd3f357ba2e78d5f9d40c2d2f3c9b329f40388cbde519dc86c081494eec7c3d3e4b830165ad`;
  - protected-input authority: 78581782 / `8658ddfca07215b5f50a26115cf94ee793986193694a435b72c528a1d212677959e40867456a011a449088b8f26e4a06`;
  - receipt helper: 50101 / `dd450422e25783dc371918e10ad61ab7c924785b7966c1c0e439cc075365f92dbd5ae271777e4672103bc4962b08a78b`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `1b98a2f50e9d47ff275ed5c65ce145e628743ccbf700c104477117554064cc843cbe8bf139218c48b20b95a5e509d74e`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 228782 / `6b1d09681647ef7a365f55132864c4066f6debd5e9ccc2286bcb2af453108b1bf07721d15faa4914b93b263573886663`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted 18-artifact census SHA-384 is
  `5c9449e88130db54b4b81cabe2171167baa19cea5b76745b2d00e3b9dc80623e2d582193aea0e7b8a89b0ad1424ae849`.
  Installer normalized self is
  `d5df8794d94a5271d6e8d28a1da49370c1a8d7a8c5d621abdb05d68264efa1e3a8390cf75ca242b86856ffdf43174e65`.
  The authority records 229755 rows, 9200226304 allocated 4-K bytes,
  2300056576 headroom bytes, and 17179869184 capacity bytes.
- Manager reproduction independently matches the complete low-priority static
  suite, seven exact Python payload executions, five exact parsed nonexecuted
  commands, nine descriptor/mutation rejections, twelve marker-order
  rejections, full authority reconstruction, both strict 1175/1174/0 replays,
  exact census/self, syntax/AST/canonical JSON/plist, frozen final-bq
  preservation, and scoped whitespace gates. Final-br remains uninstalled,
  unexecuted, nonactionable, and `NOT_QUALIFIED` pending one different fresh
  independent recovery review. No administrator command is current.

## 2026-08-25 final-bq construction self-review rejection / final-br required

- Final-bq's source, authority, replay, census, and documented lifecycle gates
  pass, but final construction reconciliation rejects it before manager review
  or any live/root/admin action.
- The bounded defect is fixture truthfulness: the final-bq fixture parses all
  twelve actual fences and executes the microprobe plus an abstract marker
  state model, but the five remaining Python lifecycle payloads are only
  AST/string inspected. It therefore does not execute the actual helper
  install/custody, recovery, terminal-evidence, and two-object cleanup fences
  through their claimed modeled edges. The emitted
  `executable_fence_models=12` claim is overstated.
- Final-bq and every predecessor are frozen and nonactionable. Final-br is the
  bounded successor: preserve final-bq production/docs semantics, replace only
  the lifecycle fixture with descriptor/mutation-trap models that execute each
  actual final-br heredoc fence, then regenerate dependent authority/self/census
  once and repeat manager reproduction plus fresh review. No owner gate or
  shipping sigRelay change is introduced.

## 2026-08-25 final-bq bounded successor construction checkpoint

- `ACCEPT_CONSTRUCTION`: final-bq is a distinct 18-artifact
  development-only successor. Final-bp and every predecessor remain frozen and
  unconditionally nonactionable. No shipping sigRelay application/backend,
  protocol, privacy, security, or milestone semantics changed, and no
  live/root/admin/VM/account/image/helper/lifecycle action ran.
- The receipt helper now accepts protected authority only at the exact resolved
  `<protected-root>/installer/execution-authority.json` path supplied through
  the parse flow and derives only the exact
  `<protected-root>/installer/runtime-authority.json` sibling. Default
  accepted replay remains bound to final-bq's exact repository manifests.
- The handoff now contains the sole final-bq lifecycle: twelve exact
  one-command fences covering the unprivileged microprobe, root read-only
  retained preflight, exclusive authenticated helper install, independent
  helper custody, exact 44 -> durable consumed 45 -> 46 recovery, terminal
  evidence, fresh-review gate, launcher/helper cleanup, and later
  install/hash/build/inspect/rollback. Every failure is non-retriable.
  Production-derived fixtures parse that actual section and model all twelve
  fences plus thirteen marker-gate transitions.
- Exact final-bq identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `a2743999e129d3376bce76731b6f55af6317118d2fc57ea7526c3de6730b71f537a96c6e25ceb1e2651e11f86cb6d59b`;
  - execution authority: 10835 / `75f847b290580f64c2c89b2d11a629b288aa198ac6f7d92de34ce7f113a6a0035c7bb4d89a7b6da59bdf1d141f8eaf15`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 352539 / `96f2d6847673ae127c6b6a62450a61061a813818e41a26bcea1e479770529ea9f1d164392142ef5fe61432a059b95b61`;
  - authority generator: 59354 / `6bcc911286a5197cdc53407a8b1d9a3ff37252ecf4b7d201af6590e74876373b9a3111cda45caff5547e46e0164e6637`;
  - protected-input authority: 78581782 / `0bb2fb7047ccdc2c43f30ae701fa43e6d90d15af114cc2f503de231971daef1f750917a26dcf8fa8f95eb75d179200bf`;
  - receipt helper: 50101 / `e053a76240869178b5e59b4bedbccf31cc6c003a2585235dbb2990268fb17c3663438c5058d98b6198bfa9b60983e93e`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `ce8adc7d96453cf11b5e5994968ec4d18fed3da4c36ad3150c781cbf1ea90961829a62c9c78f0f98976183b17e2ed458`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 205104 / `7cabb2814a906a25756b8c9bcb709f5aaa8325c90e47d97ba6de4daa5f27c538d4726ef5f46ca7b9c9c019aed7c1d38d`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted 18-artifact census SHA-384 is
  `3b52742ff6aa75d082943a16dda5fafeee5403f914f4149a5b4770beff5d6e8e7eaf930296286e270b2a49ca5d81f657`.
  Installer normalized self is
  `36834e73d2bd81214c9aa35f11d603cafc2eefaf1f8e744de4fb60f7c0a32a0a5e035c7bec887c8db2b3b74775542d25`.
  The authority records 229755 rows, 9200205824 allocated 4-K bytes,
  2300051456 headroom bytes, and 17179869184 capacity bytes.
- Complete low-priority static fixtures, full authority reconstruction,
  default and explicit strict 1175/1174/0 replay, shell/Python/C syntax and
  AST, canonical JSON, plist, normalized self, arm64/helper import identity,
  exact census, final-bp preservation, and scoped whitespace gates pass.
  Final-bq remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending manager reproduction and one different fresh
  independent recovery review. No administrator command is current.

## 2026-08-25 final-bp recovery review rejection / final-bq required

- Fresh independent review reproduced final-bp's exact census/self, complete
  fixtures, 229755-row authority, both 1175/1174/0 strict replays, helper
  identity, and final-bo preservation, then rejected final-bp before any live
  or administrator action.
- The fatal gap is lifecycle authority: final-bp has no exact command sequence
  that installs/authenticates its new root-owned helper, performs retained-state
  preflight, enters recovery, and marker-gates sequence 44 -> consumed attempt
  45 -> completion 46. Its reported ten-fence coverage still executes the
  historical frozen final-bm section rather than a final-bp lifecycle.
- The receipt helper also accepts any resolved protected authority path named
  `execution-authority.json` instead of requiring the exact
  `<protected-root>/installer/execution-authority.json` path its documentation
  claims.
- Final-bp and every predecessor are frozen and nonactionable. Final-bq is the
  bounded successor: exact helper install/hash/custody, retained preflight and
  recovery entry, marker-gated terminal evidence/cleanup/build fences,
  executable fixtures against its actual lifecycle, and exact protected-root
  authority-path binding. The project owner's existing development-only authorization
  covers construction and review; no live/root/admin command is current.

## 2026-08-25 final-bp manager reproduction checkpoint

- `ACCEPT_CONSTRUCTION`: final-bp is constructed as a distinct 18-artifact
  development-only successor. Final-bo is manager-rejected and frozen;
  final-bm and every earlier predecessor remain frozen at the exact retained
  sequence-44 state. No shipping application/backend, protocol, privacy,
  security, or milestone semantics changed, and no live/root/admin action ran.
- The receipt helper now binds its docstring, diagnostics, default execution
  authority, command graph, command overlay, and runtime authority only to
  final-bp. Accepted replay permits only the exact final-bp execution path;
  protected replay permits only an exact `execution-authority.json` manifest
  with its exact `runtime-authority.json` sibling. Explicit final-bm/final-bo
  accepted-family paths reject before any sibling derivation.
- Runtime authority differs from final-bo only at three mechanically dependent
  final-bp helper source/binary/installed paths. Execution authority differs
  only at those same three paths, its final-bp runtime path/digest, and its
  final-bp command-graph/overlay accepted paths. The command graph and overlay
  bytes remain exact. Installer production functions are AST-identical to
  final-bo; only seven artifact/installed-helper/authority/self constant lines
  differ.
- Exact final-bp identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `a2743999e129d3376bce76731b6f55af6317118d2fc57ea7526c3de6730b71f537a96c6e25ceb1e2651e11f86cb6d59b`;
  - execution authority: 10835 / `92b5aa87c4bd75ef367fdd028d960b75afeaeb93535aacdac4c44721436e8287214def8fc88c7964b85e7e9c06dde7e2`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 352539 / `e21b4b6f3aba3571b22bf4ef2ea380ea3c48be574103d142867f0abd988df78bb163f2d868f1834dd44b8a762303d11b`;
  - authority generator: 59354 / `2fe14af03e30d7ac49d0204887fe3ec47e4dc4c309cbdbb13c26dc68bd889da23b232e9afcdf85482713190970a86b94`;
  - protected-input authority: 78581782 / `727cd1e821c6c27a9e45452f72d743eb8fefc4756770fddb3a130e0a8783d7e08e414f33e0afe97ba2c4cc67c0db20e3`;
  - receipt helper: 49768 / `e7b0796a8d79d70b4778003b935ebfaec734590cec7683159d5ab8ce98950a8d1cec11a3e21466635023af487d359a6a`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `4afcf6515234348f405d0440e2a23fb94307d187b7dd950f666a92f7b86d960c866800cbfc133d1f5f60ceb3cbc35b57`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 192902 / `d25e15e39f14ce02170e2825309a51bbd2ac3b89802c66ae2939ae60f576dba19620b35ec5bf6c34e9730a0fbbff3b49`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `24079571daea078d458cd3b4cd3c8f86411058f31d33f4ade3c8eb09dac15f1714c67539ba39016768bddba4849f5a9e`.
  Installer normalized self is
  `7147b7a6b6f27ab85370ef4636fccee4fcac6ad72fc944946497600452829ef050bae2ca3c96bb84f43b0701f7fd41da`.
  The authority records 229755 rows, 9200193536 allocated 4-K bytes,
  2300048384 headroom bytes, and 17179869184 capacity bytes.
- Shell/Python/C syntax and AST, canonical JSON, plist fixtures, normalized
  self, new default/explicit/stale-family fixtures, executable 32-case helper
  matrix, exact 44/45/46 transition and 13-state crash/resume fixtures,
  authority generation/structural scan, distinct artifact custody/census,
  frozen final-bo census, and diff whitespace pass. Both default replay and the
  exact explicit final-bp replay return
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`.
  The monolithic static-fixture invocation reached its late helper compile
  after all preceding inherited gates, but sandboxed clang could not create its
  internal temporary file; the identical helper gate then passed standalone
  and every subsequent fixture passed separately. This is recorded as
  partitioned coverage, not a monolithic fixture-pass claim.
- Manager reproduction now independently matches the exact identities, census,
  normalized self, frozen final-bo preservation, complete fixture suite,
  229755-row authority reconstruction, both 1175/1174/0 strict replays,
  syntax/AST/canonical JSON, custody, and whitespace gates. The manager-side
  complete fixture invocation passed monolithically with authenticated
  `/private/tmp` compiler scratch space.
- Final-bp remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending one fresh independent recovery review of these exact
  frozen bytes. Only that review may authorize the documented marker-gated
  lifecycle; no live/root/admin command is current.

## 2026-08-25 final-bo manager rejection / final-bp successor required

- Manager reproduction passed the complete inherited final-bo fixture suite and
  the full 229755-row protected-input authority reconstruction, then rejected
  final-bo at strict execution replay before any live or administrator action.
- The defect is exact and bounded: the cloned final-bo receipt helper still
  names final-bm as its default execution, command-graph, command-overlay, and
  runtime-authority family. When replay is given final-bo's execution authority,
  the helper therefore rejects final-bo's own runtime-manifest custody as
  malformed. This is a real self-family binding failure, not a retained-state or
  shipping sigRelay defect.
- Final-bo and every predecessor are frozen and nonactionable. A distinct
  final-bp successor may change only the receipt-helper family binding and the
  mechanically dependent manifests, authority rows, self/census identities,
  fixtures, and documentation. It must make strict replay against final-bp pass
  before manager reproduction can continue. No live/admin, cleanup, install,
  build, inspection, rollback, account, image, or VM command is current.

## 2026-08-25 final-bo development-only successor construction checkpoint

- `ACCEPT_CONSTRUCTION`: final-bo is constructed as a distinct 18-artifact
  development-only successor. It changes only the failed sequence-44 account
  deletion edge. Final-bm and every predecessor remain frozen and
  nonactionable; final-bn still has no artifacts. No shipping application,
  backend, protocol, privacy, or qualification boundary changed.
- The root-only arm64 helper accepts no arguments, embeds `/Local/Default` and
  `_sigrelaybuild`, imports `ODRecordDelete` exactly once, performs at most one
  delete call, and succeeds only after an OD absence query. The parent owns
  exact Search/local, UID/process, backing-plist, helper-custody, journal, and
  durability authentication before and after the helper. Raw plist unlink,
  `sysadminctl`, caller-controlled configuration, PATH lookup, and runtime
  compilation are absent.
- Runtime execution is bound to the exact root:wheel mode-`0500` installed
  helper path
  `/private/var/tmp/sigrelay-m8-023-account-od-delete-helper.final-bo` beneath
  the authenticated root:wheel sticky parent. A read-only `/dev/fd` execution
  probe was rejected by macOS before OD access, so final-bo does not use that
  nonfunctional route; it reauthenticates the root-owned installed object and
  parent immediately before and after pathname execution.
- The only new journal row is durable sequence 45
  `account-od-delete-attempt`; exact absence can advance once to the existing
  sequence-46 `account-delete-complete`. Sequence 44 permits one helper edge,
  sequence 45 never retries, and sequence 46 only resumes frozen
  terminalization. Presence, partial state, ambiguity, replacement, OD/Search
  disagreement, helper error/crash, unexpected row, or fsync failure freezes
  the consumed attempt. Detach replay is not added.
- Exact final-bo identities (bytes / SHA-384) are:
  - helper fixtures source: 7820 / `b09ff45654effe9191b2b5e45f971d8b179053c442671facfbfa6be2e29c42993652514e6b91d4720b420a557d318a26`;
  - helper binary: 36640 / `2c18f121990f110a319da771f129e1df90985e8831ebfc4b77be532bc3815fdc94cb02f857866d0308fb3a4409df947a`;
  - helper source: 13908 / `3debd48f63fd5b1623355197d8abf25ff185a25011dcd45f54e48038ec35d0fc044dea6a25c4f8a9be78e24edab187d7`;
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `a2743999e129d3376bce76731b6f55af6317118d2fc57ea7526c3de6730b71f537a96c6e25ceb1e2651e11f86cb6d59b`;
  - execution authority: 10835 / `b56ea429736337beafadc2ba58b33ab3cae06ba80bc277258f5a4e503643bb9f9dfaf94961c01c80442ac969c97a0b50`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 352539 / `9048d7911f2fd1120443f4dc97f5203116523f73f5aba20944adc10946a4973ef4383cb4f447d235e799ff55a065e587`;
  - authority generator: 59354 / `eab35414f48e21dd446f0a8e270a43ded80847564e01af55b30658c138e6b13f500978c28aafb046af040ce9f6e9c62a`;
  - protected-input authority: 78581782 / `3544cd940020228f929bae61a881fb4260545a96f9000897cc15d88ee8d975acd7191543ac080fa5ca88f5a3b3ad0a10`;
  - receipt helper: 49600 / `80d0a70b659ccad2f9ab8a798821acc9d6f9e2016f068a5615899e4de37d9e8cfbef4b96eac2758b743e844d8550f5d4`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 27923 / `8689f389b840f8c53441229c205a175dcc5374bddc22497d4543b7d550fa7a6334f417b8b6382803d954d24f64c46dae`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 186480 / `01aa0abf68997d72e6f51fe8a249a636053e82d57cfff94cc69829fd9a295b3f0fb2601b7533093f2aa614dcbac4cf5b`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The byte-sorted 18-artifact census is
  `4c9559a939f772427c9ffcff481c2d28f32048b9d59c44da4d13c252b45b6a3e329b6943ec5b453f3e9f8086949ad938`.
  Installer normalized self is
  `0d5d942079c06cac18074c6bd08637e676904032a62e7cc5e432d17735da0a69eb2932ab7d2fe21a595157b424b8e85d`.
  The authority records 229755 rows, 9200185344 allocated 4-K bytes,
  2300046336 headroom bytes, and 17179869184 capacity bytes.
- Low-cost construction gates pass: shell/Python/C syntax and AST, canonical
  JSON and normalized self, deterministic exact-path helper compile identity,
  arm64 Mach-O/linker-signature inspection, exact one-delete import, the
  executable 32-case helper matrix, the targeted 44/45/46 transition and
  13-state crash/resume fixtures, exact artifact census, final-bm preservation,
  and diff whitespace. The 78-MB full authority reconstruction/scan, complete
  inherited fixture suite, strict execution replay, and every live/root/admin
  path were intentionally not run.
- The deterministic build identity is Apple clang 21.0.0
  (`clang-2100.0.123.102`), target `arm64-apple-darwin25.5.0`, C17, `-Os`,
  `-Wall -Wextra -Werror -fno-ident`, with CoreFoundation and OpenDirectory as
  the explicit frameworks, at the exact accepted output path. Two exact-path
  builds were
  byte-identical. The Mach-O UUID is
  `5EBF92B4-4A38-34A3-BAC4-E9D8853B4519`; its embedded signature is linker-
  signed ad hoc with no TeamIdentifier.
- Final-bo remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED`. Manager reproduction must independently rebuild the helper,
  reconstruct the 229755-row authority and full fixture/replay results, and
  match every identity/census/self value. A fresh independent recovery review
  must then accept the exact artifacts before any live command can become
  actionable. The real root `/Local/Default` positive deletion behavior remains
  explicitly unproven; no command is current.

## 2026-08-25 final-bo unpremised deletion successor authorized

- The project owner explicitly chose continuation over parking: sigRelay quality remains
  the governing priority, and the development manager may construct and review a distinct
  final-bo recovery successor despite the lack of an isolated positive account-
  deletion proof. This is development-only recovery infrastructure and does not
  change shipping sigRelay behavior, protocol semantics, privacy boundaries, or
  milestone claims.
- The authorization is narrow. Final-bm and every predecessor remain frozen and
  nonactionable; final-bn still has no artifacts. Final-bo may target only the
  authenticated temporary `_sigrelaybuild` record retained at sequence 44, must
  preserve the exact retained-state and fail-closed custody contracts, and must
  pass construction, manager reproduction, and fresh independent review before
  any live command becomes actionable.
- No live/admin command, cleanup, install, build, inspection, or rollback is
  current. The immediate next phase is a high-assurance read-only design review
  of the smallest exact-account deletion contract and its executable fences.

## 2026-08-25 final-bo deletion-contract design accepted

- A high-reasoning read-only design pass returned `ACCEPT_DESIGN`. The bounded
  successor replaces only the failed whole-record `dscl` mutation edge with a
  minimal root-only native helper that obtains the exact `_sigrelaybuild` record
  from `/Local/Default` and calls `ODRecordDelete` exactly once. Raw backing-
  plist unlink is rejected because it bypasses OpenDirectory semantics/caches;
  broad account tools such as `sysadminctl` are rejected because they can add
  unrelated account/home side effects.
- Before invocation final-bo must reauthenticate the final-bm sequence-44
  journal, exact account/search uniqueness, zero UID-502 processes, and the
  backing record descriptor/path/stat, 568-byte size, SHA-384
  `b6f58a3524192b191d2abfca60aa7f24025856310a047e61d49d65905e35c12b75a58f4f63ae48bb961d7d4376eac399`,
  list-one schema, scalar values, and forbidden credential-key absence.
- The sole new transition is a durable `account-od-delete-attempt` checkpoint
  after sequence 44. Exact absence after that attempt may be reconciled to the
  existing account-delete-complete transition; exact presence, partial record,
  helper/OD/Search disagreement, crash, unexpected journal row, or durability
  failure consumes the attempt and freezes final-bo without retry.
- Construction must include executable fixtures proving every negative reaches
  zero delete calls, the exact positive reaches one, and crash-before/during/
  after, replacement races, post-success visibility, and directory-fsync
  failures cannot synthesize completion. The real `/Local/Default` positive
  behavior remains deliberately unproven until the single reviewed live edge.
- Final-bo remains unconstructed, uninstalled, unexecuted, and nonactionable.
  A bounded implementation sidecar is the next phase; manager reproduction and
  a fresh independent review remain mandatory before any live command.

## 2026-08-25 final-bn isolated deletion premise blocked / owner gate

- Final-bm remains frozen at the authenticated post-detach sequence-44 state.
  A final-bn successor was permitted only if the distinct OpenDirectory account
  deletion mechanism could first be proven against an isolated clone of the
  exact temporary build-account record. This is recovery-harness work only; it
  does not change shipping sigRelay behavior.
- The premise authenticated the real backing record descriptor/path/stat and
  exact 568 bytes at SHA-384
  `b6f58a3524192b191d2abfca60aa7f24025856310a047e61d49d65905e35c12b75a58f4f63ae48bb961d7d4376eac399`,
  its exact list-one key shape, and absence of password/hash/authentication
  keys. It copied only those bytes descriptor-to-descriptor onto a disposable
  ownership-enabled HFS volume as root:wheel mode `0600`, with file and
  directory fsync. The real record was never queried or mutated through the
  deletion helper.
- Every wrong-session/node/name/UID/GID/home/shell/IsHidden/extra-argument and
  absent-record case rejected first while the isolated clone remained exact.
  The first exact positive clone query then crashed the premise helper with
  exit 139 before `ODRecordDelete`, before a delete call, and before any success
  marker. It was not retried or patched.
- Post-failure evidence reauthenticated both the isolated clone and real source
  unchanged. The exact premise disk detached, its temporary root moved
  recoverably to Trash, and no premise association, process, thermal warning,
  `.final-bn` artifact, repository edit, or live M8/account mutation remained.
- This exhausts the reviewed isolated premise routes. Final-bn was not
  constructed and no live successor is authorized. M8-023 is now blocked on a
  genuine owner choice: park the VM build at the preserved recoverable state,
  or authorize construction/review of an OpenDirectory deletion successor
  without an isolated positive deletion proof. The development manager recommends parking;
  using an unproven platform deletion path against the real temporary build
  account adds live risk merely to rescue development infrastructure.

## 2026-08-25 final-bm recovery rejection / post-detach diagnosis

- After manager reproduction and fresh independent review accepted final-bm,
  its exact microprobe and retained read-only preflight passed once. The
  distinct recovery ran once, durably detached both images, recorded exact
  detach reconciliation and account-delete intent, then stopped when frozen
  final-bc's whole-record `dscl` deletion returned macOS DirectoryService error
  `-14987 (eUndefinedError)`. No recovery completion marker or later fence ran;
  final-bm must not be retried.
- Read-only evidence authenticates a bounded partial state: journal is 11,159
  bytes, SHA-384
  `fc0b0e490eebdef1d825fe94b9989caf3943a68a74a5f174684765d8aa6fc6d517d6bb6fcfea8bdf4775922e31e018cb`,
  41 mutations, sequence 44, phase `process-reconciled-root-command`. Sequences
  39-42 are the two detach intent/reconciled pairs, 43 is account-delete intent,
  and 44 is process reconciliation. Both mountpoints and target associations
  are absent; active-stage images and the installed launcher remain; recovery
  root is absent. The exact build account and all protected scalar attributes
  remain present.
- Final-bm and every predecessor are frozen and nonactionable. Bounded read-only
  diagnosis must define a distinct successor that authenticates this exact
  post-detach/account-delete-intent state, never replays detach, and uses a
  reviewed exact-account deletion contract. Cleanup, installation, and build
  remain unauthorized. No owner gate exists unless diagnosis discovers a new
  product/security consequence.

## 2026-08-25 final-bm fresh recovery review acceptance

- Fresh independent review accepts the exact manager-reproduced final-bm
  checkpoint with no P0-P3 finding, drift, ambiguity, infrastructure blocker,
  or owner gate. It independently confirmed the parser-only production delta,
  exact native plist state machine, target/alias isolation, journal authority,
  authentic 35/37-row histories, real retained validator, genuine frozen-
  final-bc first mutation, descriptor closure, and ten lifecycle fences.
- Independent pressure testing accepted exactly one of 17 separator boundaries.
  Target-looking XML string content remained inert; a second plist document,
  altered DOCTYPE/entity form, physical target row in the payload, and both
  post-separator substitutions rejected. Six exact DirectoryService display-
  order permutations yielded the same authenticated target dictionary.
- Custody/census/self, frozen final-bl preservation, syntax/plist, document and
  lifecycle checks, diff hygiene, descendant cleanup, and thermal state pass.
  The reviewer proportionally relied on manager-reproduced 229,753-row static
  authority and strict `1175/1174/0` execution replay instead of duplicating
  those expensive scans.
- The exact documented final-bm microprobe is now the sole actionable command.
  Only its exact marker permits retained read-only preflight, and only that
  marker permits one distinct recovery. Any failure freezes the remainder.
  Successful recovery permits only terminal/residue read-only preflight pending
  another fresh acceptance; cleanup and build remain unauthorized. Overall
  remains `NOT_QUALIFIED`.

## 2026-08-25 final-bm manager reproduction checkpoint

- Manager reproduction independently matches all 15 artifact sizes, SHA-384
  identities, distinct mode-`0600` UID 501/GID 20 nlink-1 custody, ordered
  census, normalized self, and frozen final-bl preservation.
- Syntax (`3` shells / `5` Python ASTs / `4` JSON objects), plist fixtures,
  complete `FINAL_BM_STATIC_FIXTURES_PASS`, static protected-input authority
  (`rows=229753 capacity=17179869184`), strict execution replay
  (`files=1175 assignments=1174 failures=0`), and diff hygiene pass.
  The full fixture reproduces the exact account-policy plist positive, all 16
  alternate blank boundaries, 41 record-contract mutations, six target
  permutations, real retained validator, genuine frozen-final-bc first
  mutation, complete 35/37 histories/non-image drift, and ten fence models.
- No microprobe, sudo, live retained/terminal preflight, recovery, cleanup,
  installation, build, inspection, rollback, launcher verb, `dscl`, `hdiutil`,
  `diskutil`, mount, root-only inspection, or live VM/account/image/process
  mutation ran. Final-bm remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED`; one fresh independent recovery review is the sole remaining
  gate before any final-bm command can become actionable. No owner gate exists.

## 2026-08-25 final-bm exact account-policy plist successor checkpoint

- Final-bm is constructed as a distinct 15-artifact successor to frozen
  final-bl. It is uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED`; complete manager reproduction recorded above now passes and
  one fresh independent recovery review remains mandatory. Final-bl and every predecessor are frozen
  and unconditionally nonactionable. No owner gate exists.
- The sole family-normalized production-function delta from final-bl is
  `parse_account_record`. The native form now requires the exact row-zero
  `dsAttrTypeNative:accountPolicyData:` header, exact first continuation/XML
  declaration and plist boundaries, a fully parsed dictionary-root plist with
  no trailing bytes, the sole blank immediately after `</plist>`, and exact
  `dsAttrTypeNative:IsHidden: 1` immediately afterward. The plist span cannot
  supply protected targets; target/alias-shaped physical payload rows reject.
  Strict framing/value/alias/duplicate/missing-target contracts remain, while
  physical target display order is removed as false authority and exact target
  permutations produce the same dictionary. Journal prefix/canonical binding
  remains mutation authority.
- Production-derived fixtures cover the supplied row-0 plist shape, complete
  plist parsing with target-looking data, the flat positive, all 16 alternate
  blank boundaries, 41 labeled record-contract mutations, six exact target
  permutations, the real account assertion, and genuine frozen-final-bc
  rollback through the first `rollback-detach-intent`. Final-bk's authentic
  35/37 histories/non-image drift, final-bi mount-overlay/descriptor close,
  final-bh terminal/imageinfo/sparse/cleanup, and all ten fence models remain
  preserved.
- Exact final-bm artifacts (bytes / SHA-384):
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `a2743999e129d3376bce76731b6f55af6317118d2fc57ea7526c3de6730b71f537a96c6e25ceb1e2651e11f86cb6d59b`;
  - execution authority: 9952 / `aec7a1ec09861315e3812d42adbf1a2009bf2c6f4d7d6688da4647e4b3551945f8badf7ad6153b29600d4f2861a344c3`;
  - plist fixtures: 3657 / `c8dbc4f35b80e90a4891c9ca108f6ad3e5aa797d504b54baf41025fce460f3d782bec20ae3833024f21f171c517deacc`;
  - driver: 13216 / `3a11a616f3d386eba360d9c4005f4ac86686dbef69ef58190a7947b140a6b1be487d570ee22b45809ffda8517dc0e001`;
  - installer: 324259 / `424894fdaf9ea5e4f30dda92cd05c86b770757803281f02e8278020210851fb75fc1274e560ab53651440743d71a0d65`;
  - authority generator: 57258 / `4110054c9746c85fb67df5fb5e3a759f32c89f0783120dec1e295e7447aa72531f3335f3c3258810218a19cd829b8795`;
  - protected-input authority: 78581261 / `09640580676b335901b92fe97878a9b9d550a8ae32a9b7e060a0f0f7fa5ab40c0038a004fdc88dc42222cde82313e2b8`;
  - receipt helper: 49600 / `80d0a70b659ccad2f9ab8a798821acc9d6f9e2016f068a5615899e4de37d9e8cfbef4b96eac2758b743e844d8550f5d4`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 26693 / `d3eed5d102bed0e3a67a5e70a71a4236d67a929e9f158636ad89dd5e9dd987931cf213762eeb084e71ca150fb493c1ee`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 171392 / `49ebe366a8c51a104ddead3f71a59fb2e3745c8f24d29153093c31b707837f8b88c049628d8c7d3d4d7bb48fc7e101aa`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- Ordered census is
  `89820ffc2e820aedb843f83f62d95c24d48e56fb208f41365f421fc02dd79661712533c821a76b5f807635e75f4d0f27`;
  installer normalized self is
  `b1065a4dff04c7927196a8f7d32191a66afd53f77ad6b8166267d6cfa5a505406d17785edc2b74e21dfedbc2f76117ad`;
  frozen final-bl census remains
  `7bbc9a9416b32077e289932eff955ab6f39354bb374365767f81a62bfd1180502673dd0df2418e9a61ec0b1ab0cb67fe`.
- Construction gates pass: `FINAL_BM_STATIC_SYNTAX_PASS`, plist fixtures,
  complete `FINAL_BM_STATIC_FIXTURES_PASS`, static authority
  (`229753` rows / 16 GiB), strict execution replay (`1175/1174/0`), exact
  custody/census/self/predecessor preservation, and the ten-fence model. No
  microprobe, sudo, live preflight, recovery, cleanup, install, build,
  inspection, rollback, launcher verb, `dscl`, `hdiutil`, `diskutil`, mount,
  root-only inspection, or VM/account/image/process mutation ran.

## 2026-08-25 final-bl recovery rejection / successor diagnosis

- After manager reproduction and fresh independent review accepted final-bl,
  its exact microprobe and retained read-only preflight both passed once. The
  distinct recovery then ran once and stopped inside the pre-mutation account
  assertion with `dscl account record empty row position rejected`. No recovery
  completion marker appeared; no terminal preflight, cleanup, installation,
  build, inspection, rollback retry, or later fence ran.
- Final-bl and every predecessor are frozen and nonactionable. The preserved
  retained journal remains exactly 11,302 bytes with 35 mutations, sequence 38,
  phase `account-created`, and SHA-384
  `68a66632ad0fa8451ebcd48f258f389816440872952ed546ddf04e6e91ea63459c328f136048f9685928eab2efbe7380`,
  corroborating no mutation from the failed final-bl recovery entry.
- Bounded read-only structural evidence shows the native multiline plist value
  contains unindented XML rows before its single separator and is followed
  immediately by the exact `IsHidden` target header. Final-bl's fixture instead
  indented every XML row and placed an unrelated header after the separator.
  A distinct successor must authenticate the actual plist block as one value,
  preserve target/alias exactness outside that block, and pass manager
  reproduction plus fresh review before any live command. No owner gate exists.

## 2026-08-25 final-bl fresh recovery review acceptance

- A fresh independent reviewer accepts the exact manager-reproduced final-bl
  checkpoint with no P0-P3 finding, drift, ambiguity, infrastructure blocker,
  or owner gate. It reproduced final-bl custody/census/self, frozen final-bk
  preservation, syntax/plist/diff gates, the native multiline parser boundary,
  both valid multiline forms, all 27 labeled negatives, the real rollback
  account assertion, the genuine frozen-final-bc first detach mutation, both
  complete 35/37-row traces, non-image drift control, mount-overlay custody,
  terminal imageinfo/sparse authority, and all ten lifecycle fences.
- Independent boundary enumeration accepted exactly the one intended separator
  among 13 native-record boundaries and none in the flat record. Target/alias
  adjacency, continuation smuggling, malformed framing, duplicate/order/value
  drift, CRLF, and missing-final-newline cases remain fail-closed.
- The preserved 11,302-byte, 35-mutation, sequence-38 `account-created` journal
  still corroborates that final-bk failed before every recovery mutation site.
  No live, privileged, root-only, launcher, VM, account, image, mount, or process
  command ran during review.
- The exact documented final-bl microprobe is now the sole actionable command.
  Only its exact marker permits the retained read-only preflight, and only that
  marker permits one distinct recovery attempt. Any failure freezes the
  remainder. Successful recovery permits only terminal/residue read-only
  preflight pending another fresh acceptance; cleanup and build remain
  unauthorized. Overall remains `NOT_QUALIFIED`.

## 2026-08-25 final-bl manager reproduction checkpoint

- Manager reproduction independently passes syntax/plist, the complete
  `FINAL_BL_STATIC_FIXTURES_PASS` with realistic native separators, two valid
  multiline forms, 27 parser negatives, real rollback account assertion,
  genuine final-bc first mutation, both complete call-graph histories and
  non-image drift control, strict execution authority (`1175/1174/0`), and
  static protected-input authority (`rows=229753 capacity=17179869184`).
- All 15 final-bl artifacts are exact distinct mode-`0600`, UID 501/GID 20,
  nlink-1 inodes. Census is
  `7bbc9a9416b32077e289932eff955ab6f39354bb374365767f81a62bfd1180502673dd0df2418e9a61ec0b1ab0cb67fe`,
  normalized self is
  `b4042ec16942c1f3b77d46bf3975c2a4554552e7357fe5056bb9cd657774ccf381a1260a696d110352f1d9a0d611491b`,
  and frozen final-bk census remains
  `2ec66b561b662c3d49244a49cb74cfdceb344e875c2d91754ac4f45863e15bf34ef4a6ddba5151bf29030bcf1ca96357`.
  Diff hygiene is clean, no verifier remains, and macOS reports no thermal or
  performance warning.
- No microprobe, sudo, live preflight, recovery, cleanup, installation, build,
  inspection, rollback, launcher verb, `dscl`, `hdiutil`, `diskutil`, mount,
  root-only inspection, or live VM/account/image/process mutation ran.
  Final-bl remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending one fresh independent recovery review. No owner gate
  exists.

## 2026-08-25 final-bl bounded native-record parser successor checkpoint

- Final-bl is constructed as a distinct 15-artifact successor to frozen
  final-bk. It is uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending complete manager reproduction and one fresh
  independent recovery review. Final-bk and every predecessor are historical,
  frozen, and unconditionally nonactionable. No owner gate exists.
- The failed final-bk recovery made no mutation. The preserved retained
  final-bc journal remains exactly 11,302 bytes with 35 mutations, terminal
  sequence 38, phase `account-created`, and SHA-384
  `68a66632ad0fa8451ebcd48f258f389816440872952ed546ddf04e6e91ea63459c328f136048f9685928eab2efbe7380`.
- The sole normalized production-function delta from final-bk is
  `parse_account_record`. Strict UTF-8, final-newline, carriage-return, flat
  no-blank, target continuation, suffix alias, duplicate, scalar value,
  whitespace, and physical-order contracts remain unchanged. One interior
  empty row is permitted only after at least one continuation of a valid
  unknown multiline attribute and before a valid unknown non-target/non-alias
  header. Start/end, adjacent/multiple, target-adjacent, body-internal,
  missing-continuation, scalar-row, alias, and malformed-next forms reject.
- Production-derived fixtures execute a realistic native plist/multiline
  record through the real final-bl rollback account assertion, preserve the
  flat record positive and parser regressions, reject 27 labeled mutations,
  and execute the genuine frozen-final-bc rollback through the exact first
  `rollback-detach-intent` mutation. Final-bk's complete authenticated
  35/37-row call-graph traces, 52 trace-derived image mutations, non-image
  source-drift control, mount-overlay/rebound/descriptor-close contracts,
  final-bh terminal/imageinfo/sparse/cleanup authority, and ten lifecycle
  fence models remain intact.
- Exact final-bl artifacts (bytes / SHA-384):
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `2de7a6a2b6c5affdd7ea6bfa8cfc2c7333877a975abbd7b205d2fe7b2f0112c8699d67b0f5ac27066796a09b3c88b15d`;
  - execution authority: 9952 / `64e865b5b4be7343c5b1599f056783ed6bf3bd5e1133b6fbe71f879e0e3ec90c02b17def9ebb5347ca67bcbf54c4fb29`;
  - plist fixtures: 3657 / `d062939589cadcf0087e6daae4be14a641f1eb500f3eb9dd9edcd65b45dac6654c80d397277a28c98633393fa13d11d4`;
  - driver: 13216 / `8318f50ad2ce9787b355ff40d3b0f22ea358c01ab8ef87649371e0515435603847c1b9c4eaedde7d7be7eab5359cbceb`;
  - installer: 324398 / `591308dd5ebbc19152b380d97a5fdfdcd615fc72829cf26b4cbfd7eb34d18abb3ad1b1641465bd9cc668794424838408`;
  - authority generator: 57258 / `9c58279af12f0a42ad5c37b9747b58f7dca60c20656256e6e82b1b7810971db16c9c74861f480a8761a788856680999c`;
  - protected-input authority: 78581261 / `5d12e493fcdb4201f71cfcbe789c886ecdcf336facb5e404ed554503e7e7f6c306c20f7cf6dee0c6b45312e829091c08`;
  - receipt helper: 49600 / `a20ac5f147cec81f36fdbea6a5b6acd9d1855901174d9f13c024efaac58a4116d741e7552768fc50492f03e882d199bb`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 26693 / `143c314447062eb5e99345a143c6bd07989b478f105c62b9b3604120064c6a84839c0602b98f70d0df1a366e7c4fb21d`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 166741 / `37f43476d40401fe32f7afd044beb98bc91c5f79e41a69b7e2a516fed4081fa6549e66c091dd4d62ee97a1300d72955d`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- Ordered 15-artifact census is
  `7bbc9a9416b32077e289932eff955ab6f39354bb374365767f81a62bfd1180502673dd0df2418e9a61ec0b1ab0cb67fe`;
  installer normalized self is
  `b4042ec16942c1f3b77d46bf3975c2a4554552e7357fe5056bb9cd657774ccf381a1260a696d110352f1d9a0d611491b`;
  frozen final-bk census remains
  `2ec66b561b662c3d49244a49cb74cfdceb344e875c2d91754ac4f45863e15bf34ef4a6ddba5151bf29030bcf1ca96357`.
- Construction gates pass: syntax/plist, complete
  `FINAL_BL_STATIC_FIXTURES_PASS`, static protected-input authority
  (`rows=229753 capacity=17179869184`), strict execution replay
  (`files=1175 assignments=1174 failures=0`), exact 15-artifact custody/census,
  normalized self, frozen final-bk preservation, ten fence models, and thermal/
  descendant cleanup. No microprobe, sudo, live preflight, recovery, cleanup,
  installation, build, inspection, rollback, launcher verb, `hdiutil`,
  `diskutil`, `dscl`, mount, root-only inspection, or live VM/account/image/
  process mutation ran. No live authorization is claimed. Complete manager
  reproduction recorded above now passes; fresh independent review is the sole
  remaining gate before any final-bl command can become actionable.

## 2026-08-25 final-bk recovery rejection / successor diagnosis

- After manager reproduction and fresh independent review accepted final-bk,
  its exact unprivileged microprobe and privileged retained read-only preflight
  both passed once. The distinct recovery then ran once and stopped inside the
  pre-mutation account assertion with `dscl account record empty row rejected`.
  No recovery completion marker appeared; no terminal preflight, cleanup,
  installation, build, inspection, rollback retry, or later fence ran.
- Final-bk and every predecessor are now frozen and nonactionable. A bounded
  read-only diagnosis must authenticate the native `dscl` record framing and
  preserved retained journal, then define a distinct successor parser/fixture
  repair. Any successor requires manager reproduction and fresh independent
  review before live use. No owner gate exists.

## 2026-08-25 final-bk fresh recovery review acceptance

- Fresh independent review accepts the exact manager-reproduced final-bk
  checkpoint with no P0-P3 finding, drift, ambiguity, infrastructure blocker,
  or owner gate. It independently reproduced all artifact custody/identities,
  census/self/predecessor preservation, syntax/plist/full fixtures, diff
  hygiene, descendant cleanup, and thermal state.
- Deep audit confirmed the fixture authenticates and compiles frozen final-bc's
  actual production functions, reaches the first `build_one` through the
  genuine call path, traps every reached effect fail-closed, generates the
  complete 35/37 histories from authentic checkpoint semantics, feeds them
  unchanged to real classifiers/validators, derives all 52 mutations from
  those traces, and detects a meaningful non-image source drift. Final-bk has
  no normalized production-function drift from final-bj.
- The exact final-bk microprobe may now run once. Only its marker permits the
  retained read-only preflight; only that marker permits distinct recovery.
  Any failure freezes the remainder. Successful recovery permits only the
  terminal/residue read-only preflight pending new independent acceptance.
  Cleanup and build remain unauthorized. No owner decision is required.

## 2026-08-25 final-bk manager reproduction checkpoint

- Manager reproduction independently passes syntax/plist, the complete
  `FINAL_BK_STATIC_FIXTURES_PASS` including two complete frozen-final-bc
  call-graph traces and the non-image trace-drift control, strict execution
  authority (`files=1175 assignments=1174 failures=0`), and static
  protected-input authority (`rows=229753 capacity=17179869184`).
- All 15 final-bk artifacts are exact, distinct mode-`0600`, UID 501/GID 20,
  nlink-1 inodes. Ordered census is
  `2ec66b561b662c3d49244a49cb74cfdceb344e875c2d91754ac4f45863e15bf34ef4a6ddba5151bf29030bcf1ca96357`,
  normalized self is
  `d4c11f0b4eff2adfdd30949e3d9071eaa9ddd745da80d274c4bc3db3f700ea24e9e128419ef52afda45c2ced1e476fc6`,
  and frozen final-bj census remains
  `834f6e8996a45d674c5db4f762089292586467c2ba38aa64917a6bc2ac8864e73bc749983f72b5e543b81d8abdd6518b`.
  Diff hygiene is clean, no verifier remains, and macOS reports no thermal or
  performance warning.
- No microprobe, sudo, live preflight, recovery, cleanup, installation, build,
  inspection, rollback, launcher verb, `hdiutil`, `diskutil`, `dscl`, mount,
  root-only inspection, or live VM/account/image/process mutation ran.
  Final-bk remains uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending one fresh independent recovery review. No owner gate
  exists.

## 2026-08-25 final-bk complete frozen-production trace checkpoint

- Final-bk is constructed as a distinct 15-artifact successor to frozen
  final-bj. It is uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending complete manager reproduction and one fresh
  independent recovery review. Final-bj and every predecessor are
  unconditionally historical/nonactionable; no administrator command ran and
  no owner gate exists.
- The production repair remains the bounded final-bj intent/completion
  contract. The replacement fixture authenticates frozen final-bc and executes
  its actual `install_and_build`, `attach`, `detach`, and `create_account`
  functions under fully trapped in-memory filesystem, command, account, image,
  mount, and journal models, stopping at the first `build_one` boundary. The
  two traces independently produce the complete 35-row auto-removed and
  37-row retained-then-removed mutation histories and feed the real final-bk
  classifier and real retained-state validator positives.
- All 52 input/output image intent/completion mutations now derive from those
  complete traces. A negative control changes frozen final-bc's non-image
  terminal account checkpoint; the trace changes and the real classifier
  rejects it with stable `retained mutation order` evidence. Mount-overlay
  identity separation, initial/rebound path binding, mounted-root descriptor
  closure before rollback, genuine final-bc ABI and first detach-intent trap,
  final-bh terminal/imageinfo/sparse/cleanup authority, and the ten lifecycle
  fence models remain preserved.
- Exact final-bk artifacts (bytes / SHA-384):
  - command graph: 260276 / `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  - command overlay: 385865 / `28a5c099e884a57b71487a3b0e31f45e2647007bdd67deb804b0cbd5c31164807e689d918a10aa076c955e48d4344f08`;
  - execution authority: 9952 / `382c88a97789fb741f17f5e7fc08ca19ecb2e7c0aeb539e0544774b805a44b72d462acad73f883bf95f4af8589d140bb`;
  - plist fixtures: 3657 / `7abeea7aabd738947c1d8be422196c1a1bab29d2c53a95248053ceeca3b811509830b52772360ccc7028481d8143f13e`;
  - driver: 13216 / `9ff9e3c197a6b7f136eeef81e75f52aad4e0742c03b5bea88b53b4ba73d3ac90d02918ae64e6aa7833ed3366cb4e10ca`;
  - installer: 322323 / `1cf93efc95b304648e9de00dd7354cb6f72d79f3558fc91e525090ddca58c7c4229c8b72449aab621f509db8315f1fdf`;
  - authority generator: 57258 / `771983224da4869ea24b6fdd1bbd63abb9123359c68fbdc43d5baafb23f45b1f576f719eedcb3c77c3cf3df1abffebd2`;
  - protected-input authority: 78581261 / `4592d73257c57f0b40c92dbf9d033688b105b56c201b5b13e6d85d5018622cd2a53b564146213c0a8250d0d9b52a8d15`;
  - receipt helper: 49600 / `0b803628499bf9bd560ef136200d7ed7a22d21172b0fa817c183d9acecc4def8c49333abc634ccdec3b647b0be26f443`;
  - tool wrapper: 2401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  - runtime authority: 26693 / `fa3641b04250b829c28083a0b6a6b4e317b3da8047231fce13b9cd1e7586b8049fb1733ffed40dc13d89ce7a476a84de`;
  - Sandbox A: 7810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`;
  - Sandbox B: 7810 / `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  - static fixtures: 161568 / `037842845cb121414c11f251fea0c865b43b47cea64b555eed866909b8af9723b34937a1740ddb3f7d3a526e689d7d42`;
  - transformed config: 46874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- Byte-sorted 15-artifact census is
  `2ec66b561b662c3d49244a49cb74cfdceb344e875c2d91754ac4f45863e15bf34ef4a6ddba5151bf29030bcf1ca96357`;
  installer normalized self is
  `d4c11f0b4eff2adfdd30949e3d9071eaa9ddd745da80d274c4bc3db3f700ea24e9e128419ef52afda45c2ced1e476fc6`.
- Construction-side gates pass sequentially at reduced priority:
  `FINAL_BK_STATIC_SYNTAX_PASS`, `PLIST_FIXTURES_PASS`, the complete
  `FINAL_BK_STATIC_FIXTURES_PASS` including both call-graph traces and the
  non-image drift control, `STATIC_AUTHORITY_PASS rows=229753
  capacity=17179869184`, and `STRICT_EXECUTION_AUTHORITY_PASS files=1175
  assignments=1174 failures=0`. All 15 files are distinct mode-`0600`, UID
  501/GID 20, nlink-1 inodes; frozen final-bj census remains
  `834f6e8996a45d674c5db4f762089292586467c2ba38aa64917a6bc2ac8864e73bc749983f72b5e543b81d8abdd6518b`;
  `git diff --check` is clean. No workflow-owned verifier remains and macOS
  reports no thermal/performance warning. No microprobe, sudo, live preflight,
  recovery, cleanup, installation, build, inspection, rollback, launcher verb,
  `hdiutil`, `diskutil`, `dscl`, mount, root-only inspection, or live
  VM/account/image/process mutation ran. No commit was created. Complete
  manager reproduction recorded above now passes; fresh independent review is
  the sole remaining gate before any final-bk command can become actionable.

## 2026-08-24 final-bj review rejection / final-bk requirement

- Fresh independent review rejected final-bj before any live command. The
  production intent/completion repair is correct, but the fixture's complete
  35/37-row “mechanically source-derived” claim is false: it extracts only
  image rows 5/6/8/9 from frozen final-bc AST and manually constructs the
  remaining 31/33 rows. Both real-validator positives and all derived mutations
  therefore inherit a partly circular baseline.
- No final-bj microprobe, sudo, live preflight, recovery, cleanup, installation,
  build, inspection, rollback, launcher verb, or VM/account/image/process
  mutation ran. Final-bj and every predecessor are now unconditionally frozen
  and nonactionable.
- Final-bk must generate both complete histories by executing or symbolically
  tracing the authenticated frozen final-bc production/helper call graph under
  fully trapped in-memory I/O; feed those independent traces into the real
  classifier and real retained-validator positives; derive the 52 mutations
  from those traces; and prove a non-image checkpoint/branch drift breaks the
  derivation gate. Manager reproduction and fresh independent review remain
  required. No owner gate exists.

## 2026-08-24 final-bj manager reproduction checkpoint

- Manager reproduction independently passes final-bj shell/Python/JSON syntax,
  plist fixtures, the complete production-derived fixture suite, strict
  execution authority (`files=1175 assignments=1174 failures=0`), and static
  protected-input authority (`rows=229753 capacity=17179869184`). The fixture
  proves two source-derived retained histories, 70 classifier mutations, 52
  image-contract mutations, two genuine retained-validator positives,
  descriptor closure, genuine final-bc rollback through its first mutation,
  bounded predecessor ASTs, and all ten lifecycle fence models.
- All 15 final-bj artifacts are distinct mode-`0600` inodes with exact recorded
  sizes and SHA-384 values. Ordered census is
  `834f6e8996a45d674c5db4f762089292586467c2ba38aa64917a6bc2ac8864e73bc749983f72b5e543b81d8abdd6518b`,
  normalized self is
  `2bdda4dae31bcfc4040e4f38f8d8825aa4cdedc1d409f9b16c83ca2b99a5e1adbf8cbde3345e90b78677f99072c2009a`,
  and frozen final-bi census remains
  `530a46adfd46f53dd979e1d43b4c32524a8daf9982e3b46eb55366ca23d095812bfa301fe4e527c197cb48e23be61910`.
  `git diff --check` is clean; no verifier remains and macOS reports no thermal
  warning.
- No microprobe, sudo, live preflight, recovery, cleanup, installation, build,
  inspection, rollback, launcher verb, `hdiutil`, `diskutil`, `dscl`, mount,
  or VM/account/process mutation ran. Final-bj remains uninstalled,
  unexecuted, nonactionable, and `NOT_QUALIFIED` pending one fresh independent
  recovery review of this exact checkpoint. No owner gate exists.

## 2026-08-24 final-bj source-derived retained-history construction checkpoint

- Final-bj is constructed as a distinct 15-artifact successor to frozen
  final-bi. It is uninstalled, unexecuted, nonactionable, and `NOT_QUALIFIED`
  pending complete manager reproduction and a fresh independent recovery
  review. No administrator command ran and no owner gate is introduced.
- The retained history validator now defines each image completion base as
  exactly `path`, `intended_bytes`, and `hdiutil_sectors`. Each creation intent
  is that base plus the exact `volume_name`; each completion is that base plus
  exact sparse `identity`. The validator compares only the base at completion
  and accepts neither a completion carrying `volume_name` nor any alternate
  keyset.
- Fixtures mechanically extract the intent/completion keysets and sequence
  positions from frozen final-bc production and both frozen history
  classifiers, derive the exact 35-row auto-removed and 37-row retained-removed
  histories, execute the real classifier for both, and execute the genuine
  `validate_final_bc_retained_state` for both live-shaped overlay forms.
  Fifty-two explicit input/output image-contract mutations cover extra
  `volume_name`, missing/extra intent and completion keys, wrong volume name,
  and path/size/sector/identity substitutions with stable failure IDs.
- Distinct covered root-owned `0700` directories and mounted `0555`/`0755`
  roots, initial/rebound descriptor and path binding, mounted-root descriptor
  closure before rollback, genuine frozen final-bc rollback through its first
  detach-intent mutation, final-bh terminal/imageinfo/sparse/cleanup authority,
  and all ten lifecycle fence models remain enforced.
- Final-bj frozen artifact identities are:
  - `.m8-023-linux-vm-command-graph.final-bj.json`: 260276 bytes,
    SHA-384 `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`.
  - `.m8-023-linux-vm-command-overlay.final-bj.json`: 385865 bytes,
    SHA-384 `6f9f223e40b0368dca70f4968c1031d4925884dc3866e1d6b316a75754edce0a704f0efc9c1dd47268bf57280f0d24f9`.
  - `.m8-023-linux-vm-execution-authority.final-bj.json`: 9952 bytes,
    SHA-384 `702199424d11c8d58d28acb0d5fc2ff1095a023236823c87b3b77aca980246136ec2a2ad74af4903f636c17c799d09a2`.
  - `.m8-023-linux-vm-plist-fixtures.final-bj.py`: 3657 bytes,
    SHA-384 `1e36ff116f3d387bb5e4a0d2cf8282b7e7e76c1fa2e393efcd6e97369d5039b8d58ab1cfbeddd44cf241f183ab9bd2d7`.
  - `.m8-023-linux-vm-protected-build-driver.final-bj`: 13216 bytes,
    SHA-384 `f3f066d2c3ea21c371170bef37830edb6190b0f2d354db9e407ad930f5ba2742b7b24dd8a66a49c3214ca849e5910c35`.
  - `.m8-023-linux-vm-protected-build-installer.final-bj`: 322323 bytes,
    SHA-384 `80128790dd33582e7e2080cbe97bd18e9a8cf79d3f50f51b4d68a7ea902b6669b02a7e9fe80772c86eb93aa3be77f612`.
  - `.m8-023-linux-vm-protected-input-authority-generator.final-bj.py`: 57258 bytes,
    SHA-384 `3aa26b0624a46f7a5a787805480d8589ab4663350cce14e3186c4520b87a9e5a25d6f0500c581f573fad2b1652052f9a`.
  - `.m8-023-linux-vm-protected-input-authority.final-bj.tsv`: 78581261 bytes,
    SHA-384 `2db06f7b42dd9d10c216ca124c6c5231cbf4c6689f7711e015708d17834f45cfee78c1a48d7523b59b788a92c9a3fba7`.
  - `.m8-023-linux-vm-protected-receipt-helper.final-bj.py`: 49600 bytes,
    SHA-384 `fe7a48ea0a5c84e36bb50bdaa7938e57c6b255ffc15c466139dd9dd54c2a8d73b8b28489a749126b99c15639d9447a75`.
  - `.m8-023-linux-vm-protected-tool-wrapper.final-bj`: 2401 bytes,
    SHA-384 `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`.
  - `.m8-023-linux-vm-runtime-authority.final-bj.json`: 26693 bytes,
    SHA-384 `7501cc01757713e9a97831e15c69efaf6b8a8dbfa1d1d896b81c48e836a12c2b19048ee11f55a777d450e68f62b191ce`.
  - `.m8-023-linux-vm-sandbox-A.final-bj.sb`: 7810 bytes,
    SHA-384 `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`.
  - `.m8-023-linux-vm-sandbox-B.final-bj.sb`: 7810 bytes,
    SHA-384 `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`.
  - `.m8-023-linux-vm-static-fixtures.final-bj.py`: 151133 bytes,
    SHA-384 `72b8ce6c7dff65c9a72e31ad74637cf21eb702ca7bacd83cbfca0021ca0136d7dc36bf59818372a0e3edd802958ca7df`.
  - `.m8-023-linux-vm-transformed-linux-config.final-bj`: 46874 bytes,
    SHA-384 `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The ordered 15-artifact census is
  `834f6e8996a45d674c5db4f762089292586467c2ba38aa64917a6bc2ac8864e73bc749983f72b5e543b81d8abdd6518b`;
  installer normalized self is
  `2bdda4dae31bcfc4040e4f38f8d8825aa4cdedc1d409f9b16c83ca2b99a5e1adbf8cbde3345e90b78677f99072c2009a`.
- Worker-side gates pass: shell/Python/JSON syntax, plist fixtures, the complete
  production-derived fixture suite, strict execution authority
  (`files=1175 assignments=1174 failures=0`), static protected-input authority
  (`rows=229753 capacity=17179869184`), exact final-bi preservation, ordered
  census/self identity, and diff hygiene. No live/root-only preflight,
  microprobe, recovery, cleanup, install, build, inspection, rollback, launcher
  verb, `hdiutil`, `diskutil`, `dscl`, or mount action ran. Exact next action is
  complete manager reproduction recorded above now passes; fresh independent
  review is the sole remaining gate before any final-bj command can become
  actionable.

## 2026-08-24 final-bi retained preflight rejection / final-bj requirement

- After manager reproduction and fresh independent review accepted final-bi,
  its exact unprivileged native-`IsHidden` microprobe passed once. The exact
  privileged retained-state preflight then ran once, read-only, and rejected
  with `final-bc retained mutation history rejected: final-bc input image
  completion keyset rejected | retained mutation count`. No recovery, cleanup,
  installation, build, inspection, rollback, or other state-changing command
  ran. Final-bi and every earlier family are now frozen and nonactionable.
- A distinct bounded read-only diagnostic authenticated the exact final-bc
  journal (`11302` bytes, `35` mutations, terminal sequence `38`). Its image
  creation intents at sequences 5/8 include `volume_name`, while the image
  completion rows at sequences 6/9 correctly contain only `path`,
  `intended_bytes`, `hdiutil_sectors`, and `identity`.
- Frozen final-bc production and its own source-derived history both establish
  that completion shape. Final-bi instead reused each intent dictionary when
  demanding the completion keyset, incorrectly requiring `volume_name`; its
  positive fixture repeated that false synthetic shape. This is a bounded
  retained-validator/fixture defect, not retained-state drift or a VM failure.
- Exact next action is final-bj construction with source-derived 35/37-row
  histories, separate intent/completion contracts for both images, a genuine
  retained-validator positive case matching frozen final-bc, and adversarial
  keyset fixtures. Manager reproduction and fresh independent recovery review
  remain required before any successor command can become actionable. No owner
  gate is introduced.

## 2026-08-24 final-bi fresh recovery review acceptance

- A fresh independent recovery reviewer accepts the exact manager-reproduced
  final-bi checkpoint with no P0-P3 finding, drift, ambiguity, infrastructure
  blocker, or owner decision. The reviewer reproduced all 15 final-bi
  identities/census/normalized self, the frozen final-bh census, syntax/plist,
  the complete production-derived fixture suite at reduced priority, clean diff
  hygiene, and zero remaining verifier descendants.
- The reviewer confirmed the separated covered-directory/mounted-root model,
  initial and rebound descriptor/name binding, mounted-root descriptor closure
  before frozen final-bc rollback, the exact final-bc ABI and first trapped
  detach-intent mutation, preservation of final-bh terminal/imageinfo/sparse/
  cleanup authority, and the truthful ten-command marker-gated lifecycle.
- The exact final-bi unprivileged microprobe may now run once. Only its marker
  permits the retained read-only preflight; only that marker permits the
  distinct recovery. Any failure is non-retriable and freezes the remainder.
  Successful recovery permits only terminal/residue read-only preflight, whose
  evidence requires a new independent acceptance before cleanup or build.
  No owner gate exists.

## 2026-08-24 final-bi manager reproduction checkpoint

- Manager reproduction independently passes final-bi's complete static gate:
  shell/Python/JSON syntax, plist fixtures, the full production-derived fixture
  suite, strict execution authority (`files=1175 assignments=1174 failures=0`),
  and static protected-input authority (`rows=229753 capacity=17179869184`).
- All 15 final-bi artifact sizes and SHA-384 identities match the frozen task
  record. The ordered census is
  `530a46adfd46f53dd979e1d43b4c32524a8daf9982e3b46eb55366ca23d095812bfa301fe4e527c197cb48e23be61910`,
  normalized self is
  `0e53b5368ea8e70403af699c955fa60efb9cfbf32c8b0fcb5561dd9f351082796c04e52ed840752dffaa05d704f128e1`,
  and the frozen final-bh 15-artifact census remains
  `2b7aab2c07d478294813f86969c3e776fc00b18f6f97c873fdd79bc5581fa8b6f4b40634864b6950b3eccd48930af433`.
  `git diff --check` is clean and no workflow-owned verifier remains.
- No microprobe, sudo, live retained/terminal preflight, recovery, cleanup,
  installation, build, inspection, rollback, launcher verb, `hdiutil`, or live
  VM/account/process mutation ran during reproduction. Final-bi remains
  uninstalled, unexecuted, nonactionable, and `NOT_QUALIFIED` pending one fresh
  independent recovery review of this exact checkpoint. No owner gate is
  introduced.

## 2026-08-24 final-bi mount-overlay successor construction checkpoint

- Final-bi is constructed as a distinct 15-artifact successor to frozen
  final-bh. It is uninstalled, unexecuted, nonactionable, and
  `NOT_QUALIFIED` pending complete manager reproduction and a fresh independent
  recovery review. No administrator command ran and no owner gate is
  introduced.
- The retained preflight now keeps the authenticated journaled root-owned
  `0700` covered host directories distinct from the live mounted HFSX roots.
  The live input root must be root:wheel `0555`; the live output root must be
  root:wheel `0755`; each is descriptor/name bound, stable across the two
  read-only snapshots, distinct from its covered directory and from the other
  mounted root, and still bound to the exact image association, disk contract,
  and 16/24-GiB virtual size.
- Mounted-root descriptors are closed and removed from recovery custody before
  the frozen final-bc rollback enters detach. Historical covered-directory
  identity remains authenticated by the exact retained journal and is left to
  frozen final-bc's post-detach validation when the covered object is visible
  again. Terminal validation, imageinfo, sparse-history, ABI, cleanup, and
  lifecycle semantics remain bounded to final-bh.
- Production-derived fixtures execute the real retained validator with
  distinct overlay identities, reject path substitution, rebound drift,
  association/contract/size drift, wrong mode/owner, and historical identity
  mutation, prove mounted-root descriptor closure before rollback, and execute
  the genuine final-bc rollback through its first authorized detach-intent
  mutation.
- Final-bi frozen artifact identities are:
  - `.m8-023-linux-vm-command-graph.final-bi.json`: 260276 bytes,
    SHA-384 `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`.
  - `.m8-023-linux-vm-command-overlay.final-bi.json`: 385865 bytes,
    SHA-384 `64a9c59227233ed45c092002a84f380d60563a2594e115bd7e86a8e10ae957ce17549ee7c3f1412217b2a4ae5128c642`.
  - `.m8-023-linux-vm-execution-authority.final-bi.json`: 9952 bytes,
    SHA-384 `c9409b9eeeac5f7a11918ffb57a1aa09c20d236fcac4548bf0b346f99d7f233db0a0a0219f47b7d3614f6fffc93d283b`.
  - `.m8-023-linux-vm-plist-fixtures.final-bi.py`: 3657 bytes,
    SHA-384 `3dcaab380f0fc0fc2d7ea950b6a3a6faa7e2ba49183dcd09aa2b2d53dcdef2d98ede8e887fdf41d15fd6693f3b9dae07`.
  - `.m8-023-linux-vm-protected-build-driver.final-bi`: 13216 bytes,
    SHA-384 `918da61dddeadce2762cf5a7682ab5800998e6d0a5a970baa1c91755a7279617b5722a99d5612be901c47313f8cbdb29`.
  - `.m8-023-linux-vm-protected-build-installer.final-bi`: 321822 bytes,
    SHA-384 `5d7076fde803cf947bf636f101d92942c8d2fc40dd88bca75abe98e58017f228142291da11a20e425cbc687ecbbd201c`.
  - `.m8-023-linux-vm-protected-input-authority-generator.final-bi.py`: 57258 bytes,
    SHA-384 `2420f62ed53108a66d444611e993ef23244979e38bc26cc233cb3d1f452f475b4eaa3bf6a711c4b673fdf53c1a6257ce`.
  - `.m8-023-linux-vm-protected-input-authority.final-bi.tsv`: 78581261 bytes,
    SHA-384 `9c581ebbf65d055340e245d624a059da30a527ad589250106f17bf6b451c92f1a8db7be59db9c7c66d75fc9c878d792f`.
  - `.m8-023-linux-vm-protected-receipt-helper.final-bi.py`: 49600 bytes,
    SHA-384 `99af8d7843e6e7a120587698eab431e798bdd7ab21731373acab944cca036b40f251ea1e5c2cff502916d0cad9ec8186`.
  - `.m8-023-linux-vm-protected-tool-wrapper.final-bi`: 2401 bytes,
    SHA-384 `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`.
  - `.m8-023-linux-vm-runtime-authority.final-bi.json`: 26693 bytes,
    SHA-384 `80cca916844c7b3b22aef1be32e19ff823db78e5414d7694a3dd3fb5cdf993224381f8162ffa90e7debd4efc093b3ef9`.
  - `.m8-023-linux-vm-sandbox-A.final-bi.sb`: 7810 bytes,
    SHA-384 `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`.
  - `.m8-023-linux-vm-sandbox-B.final-bi.sb`: 7810 bytes,
    SHA-384 `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`.
  - `.m8-023-linux-vm-static-fixtures.final-bi.py`: 141418 bytes,
    SHA-384 `b13d09393ccee989a47aef0f4c03664cdf52ddd1e076bde24b3ec60a77cd525e864df8b3a2af3ccefbd788f8afbf3958`.
  - `.m8-023-linux-vm-transformed-linux-config.final-bi`: 46874 bytes,
    SHA-384 `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The ordered 15-artifact final-bi census is
  `530a46adfd46f53dd979e1d43b4c32524a8daf9982e3b46eb55366ca23d095812bfa301fe4e527c197cb48e23be61910`.
  The installer normalized-self SHA-384 is
  `0e53b5368ea8e70403af699c955fa60efb9cfbf32c8b0fcb5561dd9f351082796c04e52ed840752dffaa05d704f128e1`.
- Worker-side gates pass: `FINAL_BI_STATIC_SYNTAX_PASS shells=3
  python_asts=5 json_objects=4`; `PLIST_FIXTURES_PASS xml=1 binary=1
  nonseekable=1 recovery=1 bool_types=1`; the complete
  `FINAL_BI_STATIC_FIXTURES_PASS`; and `STATIC_AUTHORITY_PASS rows=229753
  capacity=17179869184 authority_sha384=9c581ebb...d792f`. The complete manager
  reproduction recorded above now passes; a fresh recovery reviewer is the
  sole remaining gate before any final-bi command can become actionable.

## 2026-08-24 final-bh retained preflight live rejection / final-bi diagnosis

- Manager reproduction and fresh independent review accepted final-bh. The
  exact unprivileged native-`IsHidden` microprobe then passed once.
- The exact privileged retained-state preflight ran once, read-only, and
  rejected before recovery with `final-bc retained media/mount evidence
  rejected`. No recovery payload, cleanup, installation, build, inspection,
  rollback, or other state-changing command ran.
- A distinct bounded read-only diagnostic reproduced the aggregate failure and
  isolated the sole mismatch. Both exact image associations, both current disk
  contracts, and both 16/24-GiB virtual sizes matched the journal. Final-bh
  instead compared each journaled `mountpoint_identity`—the root-owned `0700`
  host directory recorded before `hdiutil attach`—with the current mounted
  HFSX root visible at the same pathname. The mounted roots correctly had
  different device/inode identities and modes (`0555` input, `0755` output).
- This is a retained-state validator/fixture premise defect, not retained-state
  drift and not a VM build failure. Final-bh and every earlier family are now
  frozen, nonactionable, and must not be retried.
- Final-bi now implements that bounded successor repair and is frozen at the
  exact checkpoint above. Exact next action is manager reproduction followed
  by a fresh independent recovery review. No administrator command is current
  and no owner gate is introduced. Overall remains `NOT_QUALIFIED`.

## 2026-08-24 final-bg recovery review rejection / final-bh successor

- Fresh recovery review rejected final-bg before any command ran. Its terminal
  association census queried the obsolete active-stage image paths instead of
  the detached recovery paths, and its historical sparse identities lacked
  complete virtual-size and physical-allocation validation at every journaled
  edge. Every final-bg command is frozen, nonactionable, and must not be
  retried.
- Final-bh checks exact recovery input/output and obsolete stage input/output
  paths at both initial and rebound terminal association censuses. Exact or
  alternate mountpoints, duplicate rows/entities, both-path sets, and mixed
  stage/recovery combinations all reject. Exact recovery-path imageinfo and
  descriptor/name custody remain unchanged.
- All eight historical sparse identity occurrences—input/output creation,
  input backing checkpoint, detach backing, seal predecessor/successor, and
  final input/output journal identities—now require canonical integer-not-bool
  allocation fields, nonnegative values, exact 16/24-GiB bounds, and a
  physically possible `st_blocks`/`st_size` relationship. Historical mutable
  evidence is authenticated but never equated with post-detach mutable state.
- Production-derived fixtures apply seven mutation classes to every historical
  occurrence with self-consistent journal/anchor updates, and execute the
  actual terminal validator against exact no-association plus recovery, stage,
  alternate-mount, duplicate, both-path, mixed-path, and rebound-only residue
  cases. Existing compaction, ABI, two/eight history, imageinfo, cleanup,
  TOCTOU, and ten-fence coverage remains.
- Final-bh is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Manager reproduction plus fresh independent recovery review
  is next. No administrator command is current before both accept, and no
  owner gate is introduced.
- Final-bh frozen artifact identities are:
  - `.m8-023-linux-vm-command-graph.final-bh.json`: 260276 bytes,
    SHA-384 `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`.
  - `.m8-023-linux-vm-command-overlay.final-bh.json`: 385865 bytes,
    SHA-384 `42e29c18db22536ee95fe385f38f38109898736c3c2dc2fc3955b0944cffde5eb9b99c6962f8b7a7c0c7cade2e2bc553`.
  - `.m8-023-linux-vm-execution-authority.final-bh.json`: 9952 bytes,
    SHA-384 `432ba1ca621abe08ce6d0649e10062000786b4ccdde5d2ed5524744291b39f9ee4380b7c417bd083bc9b11f77d6c7b13`.
  - `.m8-023-linux-vm-plist-fixtures.final-bh.py`: 3657 bytes,
    SHA-384 `cdac4dea0895871fa8c929418675c3e4d8ad2fc9d1dbb9e37cd786eed683bf4e93407b28c07fac5c886e863072421e32`.
  - `.m8-023-linux-vm-protected-build-driver.final-bh`: 13216 bytes,
    SHA-384 `12733d0db7ec31585d4eded1be66e95ce7bc3f7905e073f3b9ebb4095b5151fa218eaeda649b980c9519d46bb9424246`.
  - `.m8-023-linux-vm-protected-build-installer.final-bh`: 319657 bytes,
    SHA-384 `c9ea1b3895263ff389cb5c0a70fec10961db95a6e97c897d7e4458df2a7a96dadf67dc95227e8321eae94a28f24d17e1`.
  - `.m8-023-linux-vm-protected-input-authority-generator.final-bh.py`: 57258 bytes,
    SHA-384 `29243e8d4af90941f9f7b325d2d1ee9d422064fb8a4b3fe0215ca0bf0bd3d07b03c1328aa2a2c8290832d3a1f76a9404`.
  - `.m8-023-linux-vm-protected-input-authority.final-bh.tsv`: 78581261 bytes,
    SHA-384 `ab90fd4da26683f36cee0d3ac9848db190cea6dd6ab804a9ebc47c0c33faf25011ae0c6910386600ac510ca64efecd48`.
  - `.m8-023-linux-vm-protected-receipt-helper.final-bh.py`: 49600 bytes,
    SHA-384 `2b731efe7675b0fb36b63666c2af6e4410b86d5b7a75ef326d1942d5f0109f2ec6ade5c1cd186ab973ae810195d07053`.
  - `.m8-023-linux-vm-protected-tool-wrapper.final-bh`: 2401 bytes,
    SHA-384 `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`.
  - `.m8-023-linux-vm-runtime-authority.final-bh.json`: 26693 bytes,
    SHA-384 `a88a4de264c22fc67e546d8da7fbde3d13ec34f03754d874b963d71b907cd1c74c38e00567819d60535fa9b00816ac2e`.
  - `.m8-023-linux-vm-sandbox-A.final-bh.sb`: 7810 bytes,
    SHA-384 `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`.
  - `.m8-023-linux-vm-sandbox-B.final-bh.sb`: 7810 bytes,
    SHA-384 `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`.
  - `.m8-023-linux-vm-static-fixtures.final-bh.py`: 122151 bytes,
    SHA-384 `eb5d5893cded10484c147b964a8af433255530eedb611239b8134a437ee2c7667f73152edb94c9cf0c20395a97b80ef9`.
  - `.m8-023-linux-vm-transformed-linux-config.final-bh`: 46874 bytes,
    SHA-384 `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The ordered 15-artifact final-bh census is
  `2b7aab2c07d478294813f86969c3e776fc00b18f6f97c873fdd79bc5581fa8b6f4b40634864b6950b3eccd48930af433`.
- The installer normalized-self SHA-384 is
  `32de3e93afea76909960cd4bd8f8f5f9f5a3f70d93945a80beb9879a28e758af40f7a68db1a74326000c2cee8e92a8f3`.
- Static gates passed: final-bh syntax, plist fixtures, strict execution
  authority, static authority, the full inherited/final-bh fixture suite, and
  `git diff --check`. No sudo, lifecycle command, installed launcher verb,
  `hdiutil`, or root-state inspection ran during construction or validation.

## 2026-08-24 final-bf recovery review rejection / final-bg successor

- Fresh recovery review rejected final-bf before any command ran. Final-bf
  compared the journal's complete sparse backing identity with post-detach
  descriptors even though detach may compact `st_size` and `st_blocks`. It
  also rebuilt the retained prefix using those post-detach allocation fields
  and did not authenticate each detached recovery image's exact imageinfo
  contract. Every final-bf command is frozen, nonactionable, and must not be
  retried.
- Final-bg reconstructs the retained prefix solely from the authenticated
  journal's pre-detach identities. Terminal comparison requires equality only
  across `st_dev`, `st_ino`, `st_mode`, `st_uid`, `st_gid`, and `st_nlink`.
  Current `st_size` and `st_blocks` remain strict canonical nonnegative values
  within physically possible sparse-file bounds, but never become historical
  authority.
- Both detached recovery paths are authenticated twice by exact read-only
  `hdiutil imageinfo -plist`: input 16 GiB and output 24 GiB; exact
  `CSparseDiskImage` / `SPRS`, single exact recovery-path segment,
  `CBSDBackingStore` with exact leaf, 512-byte sector/block metadata,
  unencrypted, uncompressed, kernel-compatible, descriptor/path bound, and
  unassociated. Aliases and live-learned alternatives are rejected.
- Production-derived fixtures accept input-only, output-only, and both-image
  compaction when only mutable allocation fields change. They reject every
  stable-field drift, invalid allocation relationship, wrong virtual size,
  format, type, segment, backing, association, path/device binding, and
  absent/malformed plist. The actual terminal validator runs with exact mocked
  imageinfo outputs in both its initial and rebound passes.
- Final-bg preserves the frozen final-bc ABI adapter, exactly two retained and
  eight terminal histories, non-circular anchor, cleanup custody, and all ten
  lifecycle stages. It is statically constructed, uninstalled, unexecuted,
  and `NOT_QUALIFIED`. Manager reproduction plus fresh independent recovery
  review is next. No administrator command is current before both accept, and
  no owner gate is introduced.
- Frozen final-bg identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `a49eee366c2fbb3500695c8522ee80f8d7d4fa5d0265fb428c6eb37cff2e333ba39a252ed3954447b4cc6bed4021195e`;
  execution 9,952 /
  `13c0fcfdcfe46194d0fca0e0804337995757f7a6b303c7550fdf7491d6bc5c75406b76a6e592547f210353e02df0b573`;
  plist 3,657 /
  `fcd216af34da5e4ec51954441dd3ded3a25964f1ad6e0d8240cf07a967194f4f9ee7db5afb2927b30060c7887c88773d`;
  driver 13,216 /
  `8fc9795e3affcab59c4b4d1e3072c3d3e79fab362676735e37d12ec34721f7582f90d1b4d447ebe758e074589003fe6c`;
  installer 318,481 /
  `8f44d35feb0d2e20b48913506fc488761f6d5941fd17358a0d83905cba5c46aac3742cf44c783111de81cd6c286744ba`,
  normalized
  `dd5ba627d94aa87f07cbcb72ab699ec57a7fe99ca65ea81d8f1f1a69125342bc56481c2d365e9d3afc27f6dbb7375471`;
  generator 57,258 /
  `b3a82c016f7f97b61944adce18c4572374b451aa6623a70ee24de9a04683db0b881329c5179be0bd13aae93a2c8deb96`;
  authority 78,581,261 /
  `617fdc4a2c8d2c8356f1c04bb732aef186d4bbbf72544144673d268d74cf992e63893bca35b5870fe14df006ab20e4b7`;
  helper 49,600 /
  `52808435763431aa6475c33484c412feba6c0a2963c6c125aaec6fab49c28994a963a55cd252bea24cbc538352b21913`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `a88a4de264c22fc67e546d8da7fbde3d13ec34f03754d874b963d71b907cd1c74c38e00567819d60535fa9b00816ac2e`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 114,680 /
  `47f1cf7e58f81ddaf6d6f46de640d7570fa0970f42d2193f1f162935d4b4270586a421877f6942c898b9fab321383239`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-bg census:
  `fc5df810a451f5c5e98ece596856e1f5caea4875f1bacc0683619939a824fa53607de177e45f7e4b0228d478cae82533`.
- Gates pass: `FINAL_BG_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS xml=1 binary=1 nonseekable=1
  recovery=1 bool_types=1`; `FINAL_BG_STATIC_FIXTURES_PASS`, including
  inherited custody gates, exact two/eight histories, three compaction
  variants, all stable/allocation/imageinfo mutation matrices, direct actual
  terminal-validator imageinfo execution, the frozen final-bc ABI rollback
  trap, bounded AST authority, and ten executed lifecycle fences;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  `STATIC_AUTHORITY_PASS rows=229753 capacity=17179869184
  authority_sha384=617fdc4a...20e4b7`; exact final-bg and frozen predecessor
  censuses; normalized self; text hygiene; and `git diff --check`.

## 2026-08-24 final-be recovery review rejection / final-bf successor

- Fresh recovery review rejected final-be before any final-be command ran. Its
  recovery patch exported a strict state-argument function where the frozen
  final-bc rollback calls `assert_rollback_partial_account` with the boolean
  keyword `allow_missing_uid`. Its checkpoint classifiers also authenticated
  selected fields rather than the complete two-history retained state and its
  exact terminal descendants. Every final-be command is frozen,
  nonactionable, and must not be retried.
- Final-bf keeps the strict state parser for its normal rollback and adds a
  dedicated final-bc ABI adapter. The adapter derives the exact UniqueID-intent
  boolean from the already-authenticated complete journal, proves it equals
  the legacy keyword, and delegates to the strict parser. Only the exact native
  physical label `dsAttrTypeNative:IsHidden` remains accepted.
- The retained classifier accepts exactly the two source-derived forward
  histories: sequence 38 after an auto-removed input-write mountpoint, or
  sequence 40 after the exact remove intent/complete pair. It authenticates the
  complete schema, keysets, mutation order/details, parent/stage namespaces,
  launcher, journal, receipt, images, mounts, device and HFSX contracts,
  capacities, account, process census, and execution flags.
- The terminal classifier derives only the original final-bc rollback suffix
  from either retained prefix. Output and input mountpoints may each be
  auto-removed or require the exact removal pair, yielding exactly eight
  terminal histories at sequence 45/47/49/51. The authenticated anchor is
  bound to the independently reconstructed canonical journal digest, so a
  self-consistent alternative journal/anchor pair is rejected.
- The production-derived harness executes the actual frozen final-bc rollback
  through the adapter and traps exactly its first authorized mutation,
  `rollback-detach-intent` / `detach-intent`, rather than trapping at entry.
  Retained and terminal mutation matrices exercise the actual production
  classifiers. The ten-stage microprobe, retained preflight, one-shot recovery,
  terminal preflight, new independent acceptance, cleanup, install/hash,
  build, inspection, and rollback order remains unchanged; every failure is
  non-retriable. No owner gate is introduced.
- Final-bf is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Manager reproduction plus fresh independent recovery review
  is the next action. No administrator command is current before both accept.
- Frozen final-bf identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `4c99ef5136ebd5fb4a1e5c435822397ea4c35cb300fa2283dbadbfc4b553a1e0473d1a61c0170cbaf8a97422ab7511a6`;
  execution 9,952 / `fceb4c67fa569fa96795da49c53cb94a10d9cf937610ec0e3435a980900cea4a421b2fd944b65fd677edae06501e836b`;
  plist 3,657 / `7e01c47d3280d82d72590c297d67dcb2d85194460a52c6a0ba90135666ad44b887b8e751f7f5fd066a83df1e17c7a139`;
  driver 13,216 / `dfbf15e3328b6d237527207bc784814dab2fc878d62c2b2c9c85b3e805b7c6706d6f33cf37d099626dce8a94e67058a2`;
  installer 311,702 / `902f1530d93037c4aaa31ab985f93700090177e88d605fe1d2f750e72c50aa4fe0845e54c272d57bac32a3e8640f1263`,
  normalized `3feaebdc67b7478adb5352b9262639a8d6cbdd7323774c1c5e13569b70a901db0f43733e6a3340ccb669cc5aef939619`;
  generator 57,258 / `252599cfb1c586d6fe0d165f3e05ed7da99b7fe88a303028b3bdd5c918b462323c0b7cd2e7cfab1d2b71a7272f39a9ba`;
  authority 78,581,260 / `da9554938e7b181c48524ff5bdc2bc50cd32b33b08af4639a4b811236b207af71d32fff6a168fbc60cc4a5fa77130291`;
  helper 49,600 / `54b52b9dd8c624646953b7d74402a3c4b99aad1576b561a1e393fa6c2a610ec0b222a54811e3c7a436383e6d04913949`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `a88a4de264c22fc67e546d8da7fbde3d13ec34f03754d874b963d71b907cd1c74c38e00567819d60535fa9b00816ac2e`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 97,576 / `76d3cb9b93ff2ce8e45ba2a9f20aee5fa605301925b2c0f608e1023587534d2a103fb0e8beabbfc4ac519546cb5196e2`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-bf census:
  `246686dea588b34947ef11035843e24a4e8d432d9f9dfe3e3b093a11627b0103092fca7986877777eb9e49ede5d8694e`.
  Frozen final-bc/final-bd/final-be censuses remain
  `619b30e4038bbe22bff7b00eeffcfc540422f34becfa168c35898176fea691e370c81ceff099a309a2743b936a7d803b`,
  `52983326353f92f4aac8acc7083b94686cb1e26e6d3a09d00527ec8e829b2077a15ef24fafed9e6c97a6ec9aa3527971`,
  and `8d1e841ee45337cdbb2e459892ff822e72e54c6728d7dee6ed4dfdc3fd7a939e9ebbc0d96d792826e834f6b17abc3496`.
- Gates pass: `FINAL_BF_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS xml=1 binary=1 nonseekable=1
  recovery=1 bool_types=1`; `FINAL_BF_STATIC_FIXTURES_PASS` with inherited
  final-ay production coverage, exact native-label repair, two retained and
  eight terminal histories, 18 retained and five terminal classifier
  mutations, ABI mismatch and post-authentication mutation rejection, actual
  frozen final-bc rollback execution through its first authorized mutation,
  bounded BC-to-BF AST diff, ten executed lifecycle fence models, namespace
  closure, and cleanup unlink/TOCTOU tests; `STRICT_EXECUTION_AUTHORITY_PASS
  files=1175 assignments=1174 failures=0`; `STATIC_AUTHORITY_PASS rows=229753
  capacity=17179869184 authority_sha384=da955493...130291`; exact frozen
  predecessor and final-bf censuses; normalized self; text hygiene; and
  `git diff --check` (no output).

## 2026-08-24 final-bd recovery review rejection / final-be successor

- Fresh recovery review rejected final-bd before any final-bd command ran. Its
  recovery payload transplanted the normal final-bd rollback, which requires
  already-terminal final-bc evidence and referenced an undefined final-bd
  global in the final-bc namespace. Its terminal-history validator, launcher
  cleanup custody, and dead lifecycle fixture were also insufficient. Every
  final-bd command is frozen, nonactionable, and must not be retried.
- Final-be adds one dedicated retained-final-bc recovery entry. Both frozen
  sources receive stable before/after descriptor and named-path authentication;
  only eight account-parser functions and four exact account constants are
  rebound with static and runtime closure proofs. The same recovery fence
  authenticates the exact retained launcher/stage/journal/images/mounts/
  account/process state, then invokes only the original final-bc rollback.
- Final-be terminal validation retains and rebinds Application Support, parent,
  recovery, anchor, and every leaf descriptor, enforces root:wheel custody and
  size bounds, rereads authenticated bytes, and revalidates every path at
  completion. Cleanup uses the reviewed `/private/var` -> `tmp` descriptor
  chain, immediate name-to-FD proof, unlink-edge identity/nlink checks, fsync,
  absence, and final recovery/path revalidation.
- Frozen final-be identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `bfd2df6ce4a40eb6d41a002ed2f6bd93443a4b284df0f75deca913949f23950fb94da7c9b61dfe6f4f4b3b677eb265a3`;
  execution 9,952 / `d74cb5e960ef8401c2f3bc7de80764fd773dbdcb101d2ea0bbb3c9402e6a073bc84272a425f94b1604cb03685d63c379`;
  plist 3,657 / `414103c647eae2103f9d0b99a40b6aa80498fa41f3f0760970ef2198134f8b1811e7045242fd773f2ea20c48ced7b9e6`;
  driver 13,216 / `20ab59c46d6c20397574cba01c73c8932685b88470f909c2608304b315cd930379b1a16b1a133fc26bba8ef16ab8410e`;
  installer 255,187 / `9de826cdcfa1b69f6790134fd44bdea6834ed219f5b36856cf0e97ba412c83e69856d5f7412f8a2c22da7e05c300a818`,
  normalized `3157f71566a6c6a9df7416d88140d5a18ffdfec962debfd7668ad96daa02f312df637f14188d5d477f2f42f2a1c1027c`;
  generator 57,258 / `fc3f822532505763fbb1d561bbbebcffbc76ff972dac1f0994333a053639db83f1f51e37cbe92ec9a168f89db4ffd6d7`;
  authority 78,581,260 / `d650a383dd54203da5390ccdb18e8889240286fbcb532449feac80a4cde570a0e9aa119b53590da671e8b8fa5e152706`;
  helper 49,600 / `9e536dd9ef199318e14e20629b29c7d0c25b1933a52f0212ffa6d43a6dc819d557917d240452c41947733b09d035d4a6`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `3020630f2b2d0e92cf7b8d87193442fdf607877162e1437f74e9371f9375ff1097ca4a696dbdf37ff6f5fdf8775e641c`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 66,824 / `de6f651a2c39de55e4ae07cbdebb2436a0edea2977a06aa092000a4b7e96e21ef85bf98569248edffef125fb3f09a2c5`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-be census:
  `8d1e841ee45337cdbb2e459892ff822e72e54c6728d7dee6ed4dfdc3fd7a939e9ebbc0d96d792826e834f6b17abc3496`.
  Frozen final-bd census remains
  `52983326353f92f4aac8acc7083b94686cb1e26e6d3a09d00527ec8e829b2077a15ef24fafed9e6c97a6ec9aa3527971`;
  final-bc remains
  `619b30e4038bbe22bff7b00eeffcfc540422f34becfa168c35898176fea691e370c81ceff099a309a2743b936a7d803b`.
- Gates pass: `FINAL_BE_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS xml=1 binary=1 nonseekable=1
  recovery=1 bool_types=1`; `FINAL_BE_STATIC_FIXTURES_PASS` with inherited
  final-ay production coverage, exact final-bc rejection/prefix-gap
  reproduction, all account-parser/journal mutations, bounded final-bc AST
  diff, 10 lifecycle fences, 10 executed fence models, namespace closure,
  recovery mutation trap, cleanup unlink/TOCTOU models, and 1,080 source-kind
  substitutions; `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174
  failures=0`; `STATIC_AUTHORITY_PASS rows=229753 capacity=17179869184
  authority_sha384=d650a383...52706`; exact final-bc/final-bd/final-be census
  reauthentication; text hygiene; and `git diff --check` (no output).
- Final-be is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Exact next action is manager reproduction plus fresh
  independent recovery review. No administrator command is current before
  both accept. No owner gate is introduced. M8-023 remains in progress.

## 2026-08-24 final-bc native-label live rejection / final-bd recovery successor

- Final-bc passed its privileged preflight and installed at exact SHA-384
  `8cf0122a8ffc5e3db4bc86a6e2260ed212d7e2136d1e90faf7e5cdc1a12d957b47b2b503c3d81a83552c56234d5b9919`.
  Its one `install-and-build` invocation created the exact temporary account,
  then stopped before `build_one` because current macOS renders queried
  `IsHidden` as `dsAttrTypeNative:IsHidden: 1`, while final-bc required the
  bare logical label. No inspect-complete or rollback ran. The installed
  launcher, active stage/journal, images, mounts, and account remain retained.
  Every final-bc command is frozen, nonactionable, and must not be retried.
- Final-bd keeps the approved hidden-account invariant and the unqualified
  `IsHidden` create/read query, but accepts only the exact physical output
  label `dsAttrTypeNative:IsHidden`. It rejects every bare/standard/arbitrary
  alias, duplicate, multivalue, wrong value, whitespace, and non-LF framing.
  Its full-record parser maps exact physical labels to logical attributes; its
  partial-prefix authority is derived solely from ordered authenticated
  intent/completion journal rows, including every before/after mutation edge.
- Final-bd contains a distinct recovery contract: unprivileged microprobe;
  privileged read-only final-bc retained-state authentication; one reviewed
  final-bd parser-patched final-bc-prefix rollback payload; read-only terminal
  and residue authentication; fresh acceptance; exact final-bc launcher-only
  cleanup; then final-bd install/hash, install-and-build, inspect-complete, and
  rollback. Each failure is non-retriable. Final-bd production authenticates
  and preserves the final-bc terminal recovery+anchor beside all predecessors.
- Frozen final-bd identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `b3271bd1321aedcdc7c68de24960e5b02ba15a7afd5296a6ba7106a92fde45f307b373785e0a9b1a83c98a6f49501c70`;
  execution 9,952 / `765335ed1bf10ef07b0b899f399b496dc153a9692f88b963e96225ef702ada624c6a3d721e64689934e11ecd6b1406b4`;
  plist 3,657 / `fbc9891a34f8f418a7cc3b8cad03291751946807e408168ad00f729fa96978f9dbedab0ee0a7f7969e892b43a1ac61fc`;
  driver 13,216 / `be2ca9467786c77813d96308b53189bea5fb18e9a040cfe2f76a0a1e80fb157770e329dcf8ab23b0ba6bd3d211978334`;
  installer 242,864 / `316006ea3a908bfb082bd0a553c403dca626bed765c6b4ebdf48c291cc24632a8a122321befe7421b43cf5d02b2154cd`,
  normalized `88258fb259dd4b4c7fdb861c03186b1d41c5182d87f9963ea457fdf1c5ea24b57e812fe961ced12e308ab00499b5fc32`;
  generator 57,258 / `540a439b14b68e76c2b99cafc034a7e9d8e7293b51b4671a3febd5928987f8f8f5eb55c983bb7f4627738babec56f632`;
  authority 78,581,260 / `52ff640a3a384053be5c619e7982297b2a68bf362adf04af27cc3b6f9872535d58cff537d0389e8c60a0671482a164f5`;
  helper 49,600 / `96b0e110900775344497422df98f362d80cf2f558c175fbf4a64ded8de92e3b81e5204b24334a43b605ad9518b1ebc5c`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `3020630f2b2d0e92cf7b8d87193442fdf607877162e1437f74e9371f9375ff1097ca4a696dbdf37ff6f5fdf8775e641c`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 53,739 / `7fd88ee0f83e6639a678241d29f7b687e3064773362fe364d0775a970e70459e57e0a5ddfd7985fce0b130976d4079c1`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-bd census:
  `52983326353f92f4aac8acc7083b94686cb1e26e6d3a09d00527ec8e829b2077a15ef24fafed9e6c97a6ec9aa3527971`.
  Frozen final-bc census remains
  `619b30e4038bbe22bff7b00eeffcfc540422f34becfa168c35898176fea691e370c81ceff099a309a2743b936a7d803b`;
  all 525 earlier predecessors remain
  `76629dc56eab43656e6aa37a0b999e44ce8cc955d1ef2e29f5d22c188537e0eab31a93a9ee8321cf71012c7924c7432f`.
- Gates pass: `FINAL_BD_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS xml=1 binary=1 nonseekable=1
  recovery=1 bool_types=1`; `FINAL_BD_STATIC_FIXTURES_PASS` with exact
  final-bc rejection/prefix-gap reproduction, 10 scalar mutations, 11
  full-record mutations, all 11 journal edges, six invalid journals,
  production rollback acceptance, bounded AST diff, inherited 1,080 source
  substitutions, and 10 lifecycle fences; `STRICT_EXECUTION_AUTHORITY_PASS
  files=1175 assignments=1174 failures=0`; `STATIC_AUTHORITY_PASS rows=229753
  capacity=17179869184 authority_sha384=52ff640a...a164f5`;
  `FINAL_BD_UNPRIVILEGED_NATIVE_ISHIDDEN_MICROPROBE_PASS`; and
  `git diff --check` (no output).
- Final-bd is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Exact next action is manager reproduction plus fresh
  independent recovery review. No administrator command is current before
  both accept. No owner gate is introduced. M8-023 remains in progress.

## 2026-08-21 final-bb cleanup complete / preflight rejection / final-bc successor

- Final-bb passed manager reproduction and fresh independent review. Its exact
  launcher-only cleanup ran once and passed, removing only the installed
  final-av launcher. The following absence preflight ran once and failed before
  its marker because unprivileged `test` could not traverse the root-only
  final-av recovery and anchor. No install, hash, build, inspection, rollback,
  account, image, mount, recovery, or journal mutation followed. Every
  final-bb command is frozen and nonactionable and must not be retried.
- Final-bc begins from the authenticated launcher-absent final-av terminal
  state and contains no cleanup command. Its first step is an exact sudo Python
  read-only preflight that authenticates the frozen source, all four preserved
  recovery histories, the final-av terminal anchor, external-residue absence,
  and descriptor-bound installed-launcher absence.
- The production-derived fixture executes the exact documented preflight under
  sudo and requires its pass marker, then executes the byte-identical payload
  unprivileged and requires rejection before the marker. Six authority
  mutations reject. The inherited no-stage base-pair, single lockdown
  vocabulary, eight recovery states, three crash/retry points, and all 1,080
  source-kind substitutions remain intact.
- Frozen final-bc identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `1afd85fcd837d56bbc3a1f3cba731daeca5692ad6d488f781bb2ee005b0340297c33e45faacaf084971f4574e3e122e5`;
  execution 9,952 / `395d45b80161bb50173d847e47fba4b9f221155dc35a5362fe6dc0c4be8fb7a989f35b00294e7f0976febb5886689831`;
  plist 3,657 / `c471e7c3aab71cc597e562d34d96f18a66df7c2a03da619d7842de4931ce4d7416cf5756c8c3fe8dd8771c99eda19e14`;
  driver 13,216 / `3f1e1c761362e0a0f7cac85b348c8bdbbab4bee7c470699643e1ef7e03a1ab48e78386d5d2541df45f391a125f014705`;
  installer 229,802 / `8cf0122a8ffc5e3db4bc86a6e2260ed212d7e2136d1e90faf7e5cdc1a12d957b47b2b503c3d81a83552c56234d5b9919`,
  normalized `1891faf43c91075cc98f3321067546ccb4ad89c0fafbd6b50c8f58dcb8b77191a07ebef7616b0c87a63a956569e0f1e3`;
  generator 57,258 / `361c81ce57ee3b795d0cef6e28b2bcede8a63dbb866bbc3546d9424adb2610de2d715de339a0a2861e60a8a053fe3cde`;
  authority 78,581,260 / `92b6e1b53fa706caa2dc3ef2345983429e66cf9ac669a54bc05f32b207a0b8dfde4a9296ad6c7c8ec78a683121c8ecea`;
  helper 49,600 / `99cfaa48d3dcec629451e85787bf488ebeb7a3ce86821eb07b09cdc08471cfcbe8579b45c192ee7820b578c8ffe3a15f`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `dfb88f379cf591c07f5e53e1bcdbb64e2ec86f4f9754eb239f8e8fe7aebcaf2ceb8b5620596bdb05aebb9b5ae2d0ee3a`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 38,339 / `0cf8d327f5cccd7d8f6ec74e33aeba3361fd3381fab18e38988085fb36e22c1a29e8eb3f5813f5fbad69f2bc7042c3a1`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-bc census: `619b30e4038bbe22bff7b00eeffcfc540422f34becfa168c35898176fea691e370c81ceff099a309a2743b936a7d803b`.
  All 525 final-t through final-bb predecessors remain at census
  `76629dc56eab43656e6aa37a0b999e44ce8cc955d1ef2e29f5d22c188537e0eab31a93a9ee8321cf71012c7924c7432f`.
- Gates pass: `FINAL_BC_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_BC_STATIC_FIXTURES_PASS`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  and `STATIC_AUTHORITY_PASS rows=229753 capacity=17179869184
  authority_sha384=92b6e1b5...c8ecea`.
- Exact next action: final-bc remains uninstalled, unexecuted, and
  `NOT_QUALIFIED` pending manager reproduction and fresh independent review.
  No administrator command is current before both accept. No owner gate is
  introduced.

## 2026-08-21 final-ba review rejection / final-bb exact recovery repair

- Fresh review rejected final-ba before any administrator command. Its
  stage-absent rollback branch required the retained parent to be empty even
  though that exact root-only parent necessarily preserves the authenticated
  final-av recovery and anchor. Its lockdown recovery also invented
  `rollback-stage-lockdown-*` mutation names instead of resuming the existing
  `stage-lockdown-intent` / `stage-lockdown-complete` journal vocabulary.
  Final-ba is frozen, uninstalled, unexecuted, and nonactionable.
- Final-bb authenticates the exact final-av recovery+anchor base pair when no
  current stage exists, requires every final-bb current-transaction name to be
  absent, and classifies that state as an authorized no-current-transaction
  boundary. The retained parent stays root:wheel `0700` throughout.
- Forward and rollback lockdown now use one exact state machine only: sequence
  zero with stage `0701` durably checkpoints `stage-lockdown-intent`; sequence
  one resumes before or after the stage-only chmod and durably checkpoints
  `stage-lockdown-complete`; sequence two requires stage `0700` and proceeds
  idempotently. No parent chmod and no alternate rollback vocabulary remain.
- The executed production-derived model runs the actual initial-journal,
  parent-entry, bootstrap-state, and lockdown functions across no-stage,
  post-mkdir, partial temp, durable temp, sequence-zero, intent-before-chmod,
  intent-after-chmod, and complete states. It injects repeated crashes after
  durable intent, after chmod, and after durable completion, then proves exact
  retry convergence and exactly two checkpoint rows.
- Frozen final-bb identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `3745cf7a69e1da2e583d21a6cf64aaff0092d58e1f678d0f7130120e81664a3b9114671d299e60f91782878adafdde7e`;
  execution 9,952 / `e0f2299100c06301002f77fb8c5676d60e8627903c92e8377da2793ff4ec18bdd9ff2a1748e410fe7043b8abd752f3c1`;
  plist 3,657 / `49116973570744e64ac5ed4c3098d4ace7c1ad0bce0286e90f65b741da510257e45e3bf4ef2672152d0fbf8c324519ca`;
  driver 13,216 / `c96c70757144b702c1b0cf9275529a860019496f6867dd89219f65144c5246657c3a35bd859edf59458f2fd367962961`;
  installer 229,802 / `acd4eaaa76d50ee6fa0bdd77b4fa415fbd5e8267873aa5fde306832a661f9383ccaa13b8fb971ca284b5c8156113c622`,
  normalized `181234966b5b4380e05627200f446d4910945defcad9f27aaaf15eab8f5b525c9dadaa437297a65dc9ced73e9d7aa5a5`;
  generator 57,258 / `90a79bd00ca8ff4d94d0bdf91cfe08ec006fd2dc28dc655dbdddd237ba0b1dd178aacea8f92473884e8a96df84ab8a14`;
  authority 78,581,260 / `551bd234baa6ecb42d7e9cd65575786379865a243d63083347a082d33379a2f6d784fc449e08135167c8fe6c68170238`;
  helper 49,600 / `1182ddd77ada2fd6a3fca98540b457dcad961287a58985f97f061ca574e536973022f2c490512f1da41265d39323b167`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `bc7536f6ddcb97e73b0428feeba1d7809abefb7bfe2dc37cf4aa9e36d2dced5bbc82cea885b64fed704652e76fcd1ea2`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 37,476 / `139014ef1e246c314ac590e0fed920226986c8032d08b77c815ffff766c1974536c4f4a6853467957f25bc8276d85ffb`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-bb census: `f0e45b28d6623a55264290dea9a3e784c07c3725b151937dc0fde3231ebba1cda21dbbfeb92ef284fc4c9f37f7196d29`.
  All 510 final-t through final-ba predecessors remain at census
  `d1fba3f277db6386a614af09cb497dc5004ce69aa588c88aff5a580afb5baca5131f098b3fbdca79fb2590cfd69270af`.
- Gates pass: `FINAL_BB_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_BB_STATIC_FIXTURES_PASS`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  and `STATIC_AUTHORITY_PASS rows=229753 capacity=17179869184
  authority_sha384=551bd234...170238`. Live production validation and the
  exact cleanup-to-trapped-unlink gate remain read-only.
- Exact next action: final-bb remains uninstalled, unexecuted, and
  `NOT_QUALIFIED` pending manager reproduction and fresh independent review.
  No administrator command is current before both accept. No owner gate is
  introduced.

## 2026-08-21 final-az review rejection / final-ba reused-parent repair

- Fresh review rejected final-az before any administrator command. The exact
  retained final-av parent is root:wheel `0700`, while a fresh transaction
  correctly creates its stage as root:wheel `0701`. Final-az's initial-journal
  reconciler still required both objects to be `0701`, so a crash after stage
  creation or during the initial temp write could not resume. Final-az is
  frozen, uninstalled, unexecuted, and nonactionable.
- Final-ba retains the exact final-av parent descriptor and reauthenticates its
  recovery+anchor pair. Its production-derived classifier executes seven exact
  states: empty, partial temp, durable temp, sequence zero, lockdown intent
  before and after the stage chmod, and lockdown complete. The parent remains
  root:wheel `0700` throughout; only the fresh stage transitions `0701` ->
  `0700`. Eleven identity/mode/device/history mutations and all inherited
  missing/foreign predecessor-entry cases reject.
- The accepted final-az launcher-only cleanup and six-step lifecycle are
  preserved byte-for-semantics with the exact final-ba source/size/digest and
  final-ba markers. All final-ay schema/detach-replay repairs, 1,080 source-kind
  substitutions, eight Homebrew callsites, and 11 wrapper rows remain inherited.
- Frozen final-ba identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `9c8fff74e65f121528796f6cd54fa5d162bfa5aeb1b4c9bb1b79fc8104a52529f67bf11fe35d11d50bd8d863377b0640`;
  execution 9,952 / `527a691d4c9fe60341e425d30e44501c837a748425da8d78c3be866133a5afd0000e73111f5b782022e8d472a8860032`;
  plist 3,657 / `a1d6ec1751fb01c1fe362a2235076cd79a3917a5f40b4c4b70e93572cad637dce61d4214cd53689fb1368c23afc02611`;
  driver 13,216 / `f63d39ee8bcdd441a81d87ec034c0076c842dc3332f3f77eea26655b2439e150fb902a55a51de309ffc6aa7f941e0f50`;
  installer 227,659 / `78994985775bb85c1869cc62847e586098b1b9b0b6cddfadaa1b98e621459e2ba85601d9510daf6e98bbe36d7c2f1982`,
  normalized `7b4acc9c8e3a57bef56464dd4cd62d3b4571126c816b7cea24f06c35093da70a981a5cbb6069cd9edd4d827b993a9282`;
  generator 57,258 / `75cdf9d0f81222d57673812d7989b99e319c97343ebe5682c06cc48ffa72a25a653f2870bbca1e21547c3699e34ce54d`;
  authority 78,581,260 / `f41aa4120d65b786d1f27f477fa8552066a747eaf48e5c04bdefc64324e58d7b113bf8d951b41c61fcae81a44cd9fa4f`;
  helper 49,600 / `5cf4c883935b8e24f9c74c92b623a9799590e4810bbb6f30143bb07b47ebc9c310763b32f0b8ba8d28e239d5ffa1de24`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `c018e5ccafaa2d9946db30c11829bcac336aa9ed03248b0d5df46cfb3984f49c42443496dd01d868c719cf994c8bb922`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 27,000 / `d96e8c87461d677a956b7ae060cc73a49a4d5c85966306e87af7d9ca770e469bca2cc0e5ad6de9a2b0342ec9cd097604`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-ba census: `7b4cd989c8fd33564eba24242d3a69f577f9ae5529abc1bce09e6113e25403045e6ee9e0e40a7a5a52da514e755674cb`.
  All 495 final-t through final-az predecessors remain at census
  `fc966310bf6ef52d00c7cb45d6e1c45c2a9feed0584a7158952b3245b35983d27b195fc87289ea41789bf4059d68a3da`.
- Gates pass: `FINAL_BA_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_BA_STATIC_FIXTURES_PASS`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  and `STATIC_AUTHORITY_PASS rows=229753 capacity=17179869184
  authority_sha384=f41aa412...cd9fa4f`. Live production validation and the
  exact cleanup-to-trapped-unlink gate remain read-only.
- Exact next action: final-ba remains uninstalled, unexecuted, and
  `NOT_QUALIFIED` pending manager reproduction and fresh independent review.
  No administrator command is current before both accept. No owner gate is
  introduced.

## 2026-08-21 final-ay recovery complete / final-az fresh lifecycle successor

- Final-ay passed manager reproduction and fresh review, then its sole recovery
  payload ran exactly once and completed the interrupted final-av rollback.
  The root-only final-av recovery now contains the exact sequence-21 terminal
  journal, sealed input, output, receipt, and final-av launcher copy; its durable
  anchor binds the retained parent/stage/journal/installer identities. The
  installed final-av launcher remains solely for reviewed cleanup. No mounts,
  image associations, account/UID 502, or UID-502 processes remain.
- Final-az preserves all final-ae/final-ah/final-an/final-av recovery evidence.
  It adds an exact final-av terminal validator, permits only the predecessor
  evidence pair plus final-az's own active/terminal names, and reuses that
  retained root-only parent for the fresh transaction. It inherits final-ay's
  initial `input_readonly=false` schema and exact detach-replay repair.
- The sole documented cleanup authenticates the actual frozen final-az source,
  all four recovery histories, `/private/var/tmp`, and the exact installed
  final-av launcher. It keeps the launcher descriptor through unlink, requires
  `st_nlink == 0`, fsyncs/rebinds the parent, and revalidates every recovery.
  No recovery evidence is removed. The sole later order is absence preflight,
  final-az install/hash, `install-and-build`, read-only `inspect-complete`, and
  `rollback`.
- Frozen final-az identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `6ae6b20af0e8a60d8351f49e8bcedb48be607ad8dfc4669f8ca7c6b5334c68fae446b9e361b2a069c17ef732a25c3825`;
  execution 9,952 / `6098161141242e5ee7619b0ac4a6632f8e88d85d54e3438ba8c8518ff84af94daa268f6434815b24d02db4fa70c18fd1`;
  plist 3,657 / `efa3d55edf16f709c5ea2a7d2f27ff2ce20f906f0373fbe565299e7b8c453026b76e5dc8a86b8aeee8c3a152ee6e1cd1`;
  driver 13,216 / `1caa9f194bcc57fe3c0fe373dc6cba08ea0fbedc561967bde24821424d5952b38f04b00be4c9d29d7f1498918f1843ff`;
  installer 223,687 / `1ceb063768495e9e1280e7475f7a79ffceecc4160a148034ca74ca678da4c79ef9fd3d2e45ef9b0a329acc8769812da0`,
  normalized `8e6511c951f10ec0c45e1a899ff94d22a8a5bfbb5bbf2352a70279886f71336c239b24f708f5f12671534c04d35c706f`;
  generator 57,258 / `d782362cd176c2d67666920bb9ed2ea2930e613ef88c856ab5754a5638e2bef1b165687f810c2912ff931c88839c945c`;
  authority 78,581,260 / `c44977ff70bbf69ef2e007e180783046216aaa73365d1e7959499354f6fa6de7823efd094e7bbec4bc9824763f7ba91b`;
  helper 49,600 / `9270eedc9c0d9725a9a403a86ee7a98f44f1a69488f6b7f9696ff62b43ca616642f9d5752d57b2c60b31b1045905b65c`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `cc82e30a90c40a617d4336c3f498a731666eba7be07a17366befa0a8357d0794128a7329f473fb40a2b1d49903f5e4d5`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 20,482 / `37d2122e237372646f3acf7eea92675d1b89394b64b9c86810bd9a92f4e071918b44b19ffd5f3ad742ed7e2f0a2ef29e`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-az census: `b167907fc2edd80d77341fef7d9ba3baffdf1a3cd365fe873b5031287b9f2f5e6550c896a7c02a3e810d0346cf8dc12b`.
  All 480 final-t through final-ay predecessors remain at census
  `84767447b22bb18d1383375970ce24e3e82e847b7a924f8a071397b9a5929a7f190171a756e60a93cc6bd4d7ecd9a6ee`.
- Gates pass: `FINAL_AZ_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_AZ_STATIC_FIXTURES_PASS`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  and `STATIC_AUTHORITY_PASS rows=229753 capacity=17179869184
  authority_sha384=c44977ff...f7ba91b`. Full live read-only production
  validation passed, and a trapped cleanup execution reached the precise unlink
  edge without mutation.
- Exact next action: final-az remains frozen, uninstalled, unexecuted, and
  `NOT_QUALIFIED` pending manager reproduction and fresh independent review.
  No administrator command is current before both accept. No owner gate is
  introduced.

## 2026-08-21 final-ax review rejection / final-ay bounded successor

- Fresh review rejected final-ax before any live action. The payload executed
  the complete final-av body before installing hooks, so the unguarded
  dispatcher raised usage with `argv=['-']`; rollback also requires the frozen
  installed-launcher path at `sys.argv[1]`. Production detach replay also
  derived `already_detached=true` after restart and rejected a valid durable
  `already_detached=false` row from an attached -> detached -> checkpoint
  crash. Final-ax remains frozen and nonactionable; live sequence 18 is
  unchanged.
- Final-ay AST-parses the authenticated final-av body, proves exactly two
  dispatcher nodes, executes only the prefix through signal-handler setup,
  freezes argv as `[INSTALLED, INSTALLED, "rollback"]`, then installs the two
  exact hooks and calls rollback. An executed macOS Python 3.9 no-write fixture
  using the actual final-av bytes reaches that rollback edge.
- Production detach replay now finds rows by `details.image`. With current
  association absent, it accepts either exact recorded boolean. A recorded
  `false` additionally requires the immediately preceding, sequence-adjacent
  detach intent with exact image, mountpoint, and `/dev/disk...` device.
  Present/changed association, missing or reordered intent, malformed device or
  boolean, and duplicate rows reject in executed source-derived fixtures.
- Frozen final-ay identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `141bc635a1b3caab4b9eef2e9caa3da81e952f618d2f372b177b547e2ac0a1c24282196f342a0d9e64983f249597c091`;
  execution 9,952 / `123380a3a3560efac730401da9e62038c3f743cae0566ab6f674408526ec271b998e5197b2cfc709496e05b4c847cf0d`;
  plist 3,657 / `27c1407434ea8d2e4bb1e1ded0cba3a6e3a42b706c2527a117995da18667cd009cea131f6cbe529de7ec2b6b5dcb9cb8`;
  driver 13,216 / `32a08154a788a1ad3e168f098061185581e9049aa204d66c47858073f177b3e187ccfdcd780cfa803627828d94161a7a`;
  installer 210,950 / `5a7e2a6cadeb6a71c583198aba7aa13c1104412dd6ee86512458240de31cdd42e39e22876ce8bc997a6e8a27514b6384`,
  normalized `057bdbf6642ccc8394a39777561446136a89d947c9fba0fd3f9a9a803b0d054ffd4d00aadc04d497de0660a96f4f328e`;
  generator 57,076 / `e58d33ee24deba120d70b141f2176e9e4178f72be177de9f89d7d8e51d53b73df32ac1337fec1cd86787d2e1ceafa3bb`;
  authority 78,580,994 / `87d57f56a70efa70bd2e76ed49619c95cdc571be13af42493d12ff6b027048e4385d314db71b5ebedcf157c44d55504e`;
  helper 49,600 / `aeeae456f5f7b77ce9e8c50f397259458bca68feadccae1354732399267c0c979d468d2b7e0914b3cdc26b7414b49eac`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `6e4867d4af099f5d2a3eff9520111a24e3ef31e875801320a56c99d42290c9e3f133270da07a0b38d336c0d019de6ba9`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 19,060 / `e0d3cc360e6b13569c74574099b545947d9baded0186a86fc18fe27fafaf9b1db38612220038ca66cd976b351a94f240`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-ay census: `df69e4baf7608081e2498ab8cf6b010d81263ce6cca239e5cbf78476048b616aadabda6c1e62d508fdc1839a4ec9b752`.
  All 465 final-t through final-ax predecessors remain at census
  `17ff1a37fd09ab57ee4b2526bfaae72244e50b2eef15fe5b25e78cd10914ee5e102ae2c02c3caba920afcdcc1ddd9f86`.
- Gates pass: `FINAL_AY_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_AY_STATIC_FIXTURES_PASS`
  with inherited final-ax production, Python 3.9 no-write reachability, two
  excluded dispatcher nodes, signal preservation, frozen argv, both detach
  replay forms, six replay mutations, eight legacy mutations, 1,080 source
  substitutions, eight Homebrew callsites, and 11 wrapper rows;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184
  authority_sha384=87d57f56...d55504e`.
- Exact next action: final-ay remains frozen, unexecuted, and `NOT_QUALIFIED`
  pending manager reproduction and fresh independent review. No administrator
  command is current. If both accept, run only the single final-ay recovery
  payload. Any failure is non-retriable. No owner gate is introduced.

## 2026-08-21 final-aw accepted / live rollback failure / final-ax successor

- Final-aw passed manager reproduction and fresh independent review. Its exact
  read-only preflight passed, then the installed final-av `rollback` ran once
  and failed non-retriably with `requested journal checkpoint is not exact
  sequence+1`. It must not be retried.
- Read-only post-failure authentication found exactly one durable mutation:
  `journal.json` advanced from sequence 17 to sequence 18,
  `rollback-detach-reconciled`, recording the already-detached output image.
  The stage still has exactly four entries; input remains root:wheel `0400`,
  output root:wheel `0600`; mountpoints, protected associations, account/UID
  502, terminal recovery, and journal temporaries are absent; the exact
  root:wheel `0500` final-av launcher remains installed.
- Precise cause: `reconcile_input_image_mode()` adds `input_readonly=true`
  before sequence 19, but final-av never placed that key in the initial journal
  schema and `allowed_journal_successor()` requires identical key sets. The
  same latent defect would reject ordinary forward seal completion. Restarting
  rollback also attempted to replay the already-durable output-detach
  checkpoint rather than recognizing it idempotently.
- Final-ax puts `input_readonly=false` in every fresh initial state, requires
  that exact value during the `0600` -> `0400` transition, and recognizes one
  exact already-durable per-image rollback detach reconciliation. Its sole
  recovery payload authenticates the exact sequence-18 state and frozen
  root-owned final-av launcher, executes that launcher’s production Python
  body, skips only the exact durable output checkpoint once, and permits only
  the exact sequence-19 legacy `input_readonly=true` schema extension. Eight
  independent semantic mutations reject.
- Frozen final-ax identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `53e7bed1a5ea77f1ac4d530b3ba7049e2fc6e0c5b0a0103032f5aae76ab1acdf7a641185b2ef29d9844e38d8a168f908`;
  execution 9,952 / `94708add5e7cd104b96ab2b908b3ec7f6f89458cb29ebd0e7df5867909b362bc737a4ecc42ddd71043bc8f9ddedd1c95`;
  plist 3,657 / `c637349b7e688ea2c56f2f4de5d9f3d550cd547d59127ce5fc92af42888039f1eda1f14bf27fd6353206993e32ba765f`;
  driver 13,216 / `b198c07c4f8a3bbf73fe317e036213ce11b334cd9d912699ce73266dc94edc49169f075b611a1df1a274e94d40081a86`;
  installer 209,753 / `7de406ddff0ed8fa36f257c3c35dc2d724d28279acb1fe544dc80a6fe5d0f510a0cdd91b84653b75843fd506433e2146`,
  normalized `31875938946c63ac287a5b4b083a80c195af2fa78be75ff9be541072349efd44dc699881dc7b25f43e3e822a0c3809fe`;
  generator 57,076 / `0e71797a90acf2569726c51d0dd78a2edcf945f1a448d3b7033d5f9a65a6fb48ecbc25ece83c4d9481f10f554c9aab17`;
  authority 78,580,994 / `dd0bbcebc468aa345fd0b38d0d83227118f3655b0e274257d3b44e66abbdf2f1b94517c2c3c8fc40bdfbc4b288c968d4`;
  receipt helper 49,600 / `f65430ec91b2b9e088a13b45c09d3ca3c10c413ba937ad73e439ae5e851369f29981e5017f569a64c74122a75f4d73ab`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `0fb36465ab8a3d3cae80f7d6dc1f9ebf672a78186fbd3a28f5c1ad3b26070d970766b17eec85cce06a47b547d477f18e`;
  Sandbox A/B 7,810 / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 13,455 / `9b64a7fac201dc9d8d5ef1cf3f4c0ea8ef54d58c918b2043ecf868f490508c69a6a4c6cdd11d3ddbbe94878bd6bc1480`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Final-ax census: `460f32d78fa7b05163748f5c641d88024bf892e7c9a9c43ff55cf43da06e6bb74c2391d68e32e82a858c67c6d3fd3e5c`.
  All 450 final-t through final-aw predecessors remain at census
  `355247336297abb88ed06c704d3da3b02eab307224f5ce10c4e62eac610c51079d947fe84c79bb7bf7b085e968e8ea41`.
- Gates pass: `FINAL_AX_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_AX_STATIC_FIXTURES_PASS`
  with inherited final-aw, exact failure reproduction, fresh schema,
  idempotent detach replay, eight legacy-successor mutations, 1,080 source
  substitutions, eight direct Homebrew callsites, and 11 wrapper rows;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184
  authority_sha384=dd0bbceb...8c968d4`.
- Exact next action: final-ax remains frozen, unexecuted, and `NOT_QUALIFIED`
  pending manager reproduction and fresh independent review. No administrator
  command is current. If both accept, run only the single final-ax recovery
  payload. Any failure is non-retriable. No owner gate is introduced.

## 2026-08-21 final-av live interruption / final-aw bounded recovery successor

- The exact final-av cleanup, absence preflight, install/hash, and sole
  `install-and-build` invocation ran once. That build was externally
  interrupted during the usage-limit handoff. The separately authorized sole
  `inspect-complete` invocation then failed once with `complete checkpoint
  active stage entry set rejected`; it must not be retried. This was not a
  foreign-entry or custody failure: inspection requires a completed build,
  while the durable journal is sequence 17 / `input-image-seal-intent`.
- Read-only root inspection classified the live state as the exact authorized
  post-detach, post-`chmod(0400)`, pre-seal-complete checkpoint. The input image
  is detached and root:wheel `0400`; its journaled predecessor was root:wheel
  `0600`. The output image remains root:wheel `0600`. Both mountpoints, both
  protected image associations, `_sigrelaybuild`, UID 502 processes, recovery
  copy, and terminal anchor are absent. The active stage has exactly the
  journal, receipt, input image, and output image. The installed final-av
  launcher remains root:wheel `0500`, one link, 209,174 bytes, SHA-384
  `11bded5c83407dc5e6b640ace82546a124d5280e96b8ffe29cf390895efbd7ea1dd2a06395f92c87f9e2a69dfdf1c841`.
- Final-av's production rollback already contains an exact reconciliation for
  this interrupted seal transition: it accepts only the journal-bound
  `0600` -> `0400` identity-preserving change, checkpoints the reconciliation,
  and proceeds through the inherited root-only terminal recovery transfer.
  Final-aw therefore changes only family/self/authority bindings, adds a
  production-derived interrupted-seal fixture, and freezes one read-only
  preflight plus the existing installed final-av launcher's `rollback` verb.
  It authorizes no cleanup, reinstall, build, inspect, or fresh lifecycle.
- Frozen final-aw identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `a678577e99fadd1b787261c04f0a1242baf46499d0915811e1e092ef78fd7857f79b5367ecc5dccdf075d36281d7553b`;
  execution 9,952 /
  `3676a97fbf1b897c89159f66feda4e1f012cc789e720e33cbe22d739053beee130fff60e3428e4b7a50cff5aee3777f4`;
  plist 3,657 /
  `43d80eae89b26db8495ca5c94fc3815d3489e06e8c9c30d024e29df45edaae47fc2f40a98ddc8602b0b1c1f3ce436807`;
  driver 13,216 /
  `da873934d3781a27ac0e4ba6cae29514942dc1ad0028c3ca30d82bda209b2ddb910959d33859e2ff3e6cdee00ad40f10`;
  installer 209,174 /
  `9e0e0af68b52977e1cd8918735ec1a6adc5604b03ee92790a24b6a46f55c4ee169135b109ebbb6aef5ce1de1f8d0933d`,
  normalized-self
  `837de3f5a09c952ba98af0c9dfbcd36ab317717ce1c36751b58957b42e51e013b587ab5be879354cc13fe5a600dd509d`;
  generator 57,076 /
  `16076e29171c5fa053d14aa75cca3c771ce3f6a2b8b09d7a58191cfba5ab6dbff3ef5bfe4f9e615f4c0131f1c3d03252`;
  authority 78,580,994 /
  `9e83f6530fe0f2cc892409613899ee097f776ce8c0cb1b4a2800da430a2de386390bfee00417e970b27d3d0c52af7ecf`;
  receipt helper 49,600 /
  `bfb6c77b1fa8e7c5397071632dfb2a7d7b3f8658eab1af4c573dd44257321f317ef5ce97b12470e0bf90cae8b0408409`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `9b3f9a2e0d22b76ee68a2def927c465c88ff9f64897bdbbe3086ea492f2696bcedea8db0bbfa4be2f94c92c71e7769dc`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 15,090 /
  `95594a753eb6e0b932f8220ab7d646002852512b226a72b5842e08bb1f9ddcf6ba513aa0cf7165077003833481111603`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  The final-aw census is
  `0244273ce5c652bc5ed0ae485b9f3830cda718e54e40d3d73068d8a7001a2887b845fc5cb18475d102e13abfa1b657c2`;
  all 435 final-t through final-av predecessors remain at census
  `a315338e767a097f74c16950187039aad56e9c1d6dcc521eb03b51f8155079f4262124a543a67668ee09f975c8e8b9b8`.
- Gates pass: `FINAL_AW_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4`; `PLIST_FIXTURES_PASS`; `FINAL_AW_STATIC_FIXTURES_PASS`
  with the inherited final-av production gate, three explicitly superseded
  final-av handoff-command gates, 1,080 source substitutions, eight direct
  Homebrew callsites, exact interrupted-seal reconciliation, five invalid-state
  rejections, and seven command-authority mutations;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  and `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184
  authority_sha384=9e83f653...2af7ecf`.
- Exact next action: final-aw remains uninstalled, unexecuted, frozen, and
  `NOT_QUALIFIED` while manager reproduction and a fresh independent static
  review run. If both accept, execute only the final-aw read-only preflight and
  the installed final-av launcher's single `rollback`; require
  `FINAL_AW_FINAL_AV_INTERRUPTED_SEAL_PREFLIGHT_PASS` before rollback and both
  terminal recovery markers afterward. Any failure is non-retriable pending
  exact inspection and another reviewed successor. No owner gate is introduced.

## 2026-08-21 final-au review rejection / final-av bounded successor

- Fresh review rejected final-au before any administrator action. Final-au is
  uninstalled, unexecuted, frozen as `REPAIR_REQUIRED`, and permanently
  nonactionable. Its technical cleanup, live-evidence, lifecycle, and
  crash-state controls were accepted; the sole finding was structural. The
  handoff line was literally `+## Sole final-au predecessor launcher cleanup
  and lifecycle`, while substring extraction accepted it as if it were a real
  heading. Markdown therefore left the commands inside final-at's section.
- Frozen final-au identities remain graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `929247ae73d4eb2f64b172f75f3439ad4ab7b9adcf1ec6f5977e4ecc3b307eca4b535e969cf4a91406c3b80f0523274d`;
  execution 9,952 /
  `96c3b0ce418a9e67129859b297adcd22c6d17e3cab765d239264519bb2c40e61123df60171c450a638b6c90b9d0c1f5f`;
  plist 3,658 /
  `602b98e729b7472ffdb5138b45892f6c44af70f39ad65ed89731dc0bc89d67863bfe0668c9d019549e616f9bfe0be120`;
  driver 13,216 /
  `96a985d33c5da3ea8745b274160d4ba849161f379f92a006a0812ced3831ff79d1d59bd86196b2dd4e7f664195f380b8`;
  installer 209,174 /
  `91521da8e0ec45cb02f8a4d86876f780995a6808ed3745d7ddc6f753e669968499b665ca1509ea42697d32894b3ec345`,
  normalized `f09cf10aae6aeae1a50d2ff3c428162b5beb1cf4e3e590d501f578672a15ca867c278f716bd5b3a0ee331f77f00614cd`;
  generator 57,076 /
  `6478e3ebd55824b175037aa3e20206dec9835a19b70586015529eea5f13a088be0a3d1df0a1041c28bad0fea1359a37d`;
  authority 78,580,995 /
  `f399523ccd00cb535cdd7f2c68c6672331e48d11eba7a7c5e11cba430b249158fca6f34c3ac52819cdd9bf389e9e353b`;
  receipt helper 49,600 /
  `af5f8f4b78d3a00673a8510385740c51808889b5f2a21faf9fc414ec155a456b99c168126bc08b4a964dfbdad2e9a328`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `d99caaf75e61738c5dc2baa67c1645d5cb77ea90ba36f90d71a55065bad520a714f27a4394e91f19edfb4af676b91600`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 242,339 /
  `8a2c0bd308faf7637fbe8b993a7f14c5487caf8a2db46fb8acb15ad8f63c279c666fcc5dcc4162192a59be670ece7675`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their frozen census is
  `b79ee961e27a0555e94ab81cead6c4f1398add5ec5ccc40e21d17fa234e5e9ec60fd298326266b0a06682a549919be91`.
- Final-av changes only family/self/authority bindings and the heading contract.
  The handoff contains exactly one whole line equal to `## Sole final-av
  predecessor launcher cleanup and lifecycle` at column 1, outside every
  fence, with normal blank-line bounds. Extraction is Markdown-structural and
  rejects `+##`, leading space/tab, an extra hash, trailing text, duplication,
  and a heading inside a fence. The final-av installer path cannot occur in a
  predecessor section.
- Final-av preserves final-au's exact authenticated embedded evidence bytes,
  real SHA-384, complete Python 3.9 cleanup path to the AST-derived production
  unlink edge with zero pre-mutations, nine cleanup mutation rejections, six
  semantic lifecycle fences with 29 negatives, all crash assertions, source
  type custody, eight Homebrew callsites, protected wrapper closure, journal,
  account, terminal, and two-step lifecycle controls. Cleanup body: 24,762 /
  `098c3e8c8f8e34f129986da5b63b2c0a5165cbfe66c25e3671ad5d7deecf0ba3481f45dcc41c3168a42183ded39cc278`;
  conventional payload: 24,765 /
  `60a4587cf00dab03a7c2ad0630271dce62964840d7c251aafdb11bd55f459e585138d79b309e430db6c6738a56b9904c`.
- Frozen final-av identities are graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `e6117a95599ea8979b0bbe02e43dbd43a29735e74b1d758791dac27b63b6792226d00ddaf5381e0cc1be3b949a1feb5d`;
  execution 9,952 /
  `f6cbe5f5e95ed6907cddc34235152d5e43b8837d5d55c5f4f11d4f04f869ad1243cd4fcc983e8702578eba39af1e6f0a`;
  plist 3,657 /
  `8359938542ff3f92a15c3910ddab991067f8be4d53106778d82bbfec5e08d595a6a0430ffe708071db0f5a069e1138be`;
  driver 13,216 /
  `c9f5d74b437a8082747c0c694dc65dfd332002bbd9aacc5f551d141d9be97ef87df22cb8a16b4aef377e8a067ef1c980`;
  installer 209,174 /
  `11bded5c83407dc5e6b640ace82546a124d5280e96b8ffe29cf390895efbd7ea1dd2a06395f92c87f9e2a69dfdf1c841`,
  normalized `6edc7569e890b2b43d0bc1684cdd0acd19968baab5d8a8e3e8d4d1b157a4ae405d035e95ce9eb3f254e62c5cf741561d`;
  generator 57,076 /
  `6908836c3d696cbbb5b1188ce093721b098b4a57e71d07c700bc5777493e6c55a0b992c320dce473997d148d38b25f23`;
  authority 78,580,995 /
  `d8f7189ec120b51c48603bb68105d4702c51032217817335f067eaa43c376fc8add8d3dd3d85cb9a3de67995367e2153`;
  receipt helper 49,600 /
  `e1dd2997efb8e888c2d7c2b5486a9967f6173120838e965ac7055b96ee6202fefc83cf0fa092126bbb9c2e5191cc2e8a`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `6d01f2f680c01d6b960a0658e16e8a5c55b5307aa7b9398834cc3218c5ff9eb7f9a16e50764f7a201428d973538efddd`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 244,960 /
  `bbe73680b0411e1bcb6009bd337b9a79f67495e74e2f3362beb16224f7dcacd2e500e9ba56438381d3c765632502dccf`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their census is
  `c27f7fc387ea9d31df82910dd46b9d588e5af5e5ab1dc4ad1ee888899614bb8fe3258d4e652aed9dfa6f3aae8c49be45`.
  All 420 final-t through final-au predecessors remain unchanged at census
  `a97e06a30d3c42bd0e0f53b84d29da159897616f1dd91f43f205d578e98e4641f0736d8b8e05c6ab4fc526993f44e8be`.
- Gates pass: `FINAL_AV_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4 production_annotation_bitor=0`; `PLIST_FIXTURES_PASS`;
  `FINAL_AV_STATIC_FIXTURES_PASS` with `exact_top_level_headings=1
  heading_prefix_mutation_rejections=7 predecessor_section_absorption_rejections=1
  complete_cleanup_main_paths=1 production_unlink_callsites_reached=1
  pre_unlink_mutations=0 cleanup_full_path_mutation_rejections=9
  lifecycle_fences_semantically_validated=6
  lifecycle_negative_mutation_rejections=29
  recovery_crash_state_assertions_executed=8
  publication_crash_state_assertions_executed=4
  durability_state_assertions_executed=4 fixture_unreachable_blocks=0
  source_type_substitutions=1080 direct_driver_homebrew_callsites=8`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184
  authority_sha384=d8f7189e…67e2153`; and identity/diff/whitespace/cache
  gates pass.
- Exact next action: final-av remains uninstalled, unexecuted, frozen, and
  `NOT_QUALIFIED` while manager reproduction and a fresh independent static
  review run. No administrator command is current and no owner gate exists.


## 2026-08-21 final-at review rejection / final-au bounded successor

- Fresh review rejected final-at before any administrator action. Final-at
  remains uninstalled and unexecuted, is frozen as `REPAIR_REQUIRED`, and is
  permanently nonactionable. The high finding was stale highest-precedence
  authority: the handoff still made final-as current, the task metadata still
  named final-as, and no final-at construction/rejection checkpoint existed.
  Three medium findings were also valid: cleanup reachability truncated before
  `retained = []` and called a stub unlink directly; the six lifecycle fences
  were mostly checked only with `sh -n`; and an unconditional early return
  suppressed the reported crash-state/durability assertions.
- Final-at itself remains frozen at these exact identities (bytes / SHA-384):
  graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `43c1bd4d2216b5243f3ec17dc2ea76bf28dd134f0f25a1f7169c569eba47e9d29edacd37a8d4723783f63373b06b8da9`;
  execution 9,952 /
  `46774fd268969dda0aa3f489648f697c65b0b147709aa803025f2a901a1200d3548024ecf3657e47cd6c5e345565ce52`;
  plist 3,658 /
  `34eb7143451a6b02f605174faecb14713fccfac2b54afeb0afdce48c023d3784ea5798e47cddc75523a5b759ecb11ab5`;
  driver 13,216 /
  `5221efb728fa37a5cedd10eda2a6e0f393ebb55fa30cf7ae0d6518395d96c27449b7dd2c3bca9419b773cde503816b28`;
  installer 209,174 /
  `550abdb4e4a7f4d10495520fc728766e06a21deea2ff11695a4cba3a49710af6d9115781079c6890c5cc716adfb64005`,
  normalized-self
  `0e73a601fdfa8fd603dc12f580c40259c47eb09a5b6fb032266a6e717ad68fc570cfa8e873fbb826276107ef48ead1f3`;
  generator 57,076 /
  `8c9f4f971994a6a17ea486a3d0bafe5aa6f5a620c84be0eaf8ec072d7a60208f0493ca6d1be7b714f0d35d148157be81`;
  authority 78,580,995 /
  `517adb01485f924370fd82c17806fc3de1e84c9e8cdeab9913e8d8a5c0f9a836d033dafe29670bda6263cf794c411032`;
  receipt helper 49,600 /
  `d7b364ad51807e9652167e4641c8254f5b7598849ab32a83a5376458c635d8e06657f736d722c921a541379a4cd4153f`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `761169f5bd22d11cf016156bfac49d3d6965323651d03b539a5267f68b95bdd0ea513d2d887cfe4a3c6cb0024b8a66c1`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 193,927 /
  `a18455e44ffb93aeffb9034107b72455271abb45bde375e4ecc8d346f445a103c2fffb08dac0f230dc451d9e9f56e5b9`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their exact 15-artifact census is
  `b30060b09de37e9c69b4e0d0288a71180fda9f01ba05be9f2771e4252ec282c2b78de2c4f9ca8d2124c36473a30d4ceb`.
- Final-au preserves final-at's accepted production installer semantics,
  including the exact six-entry final-an predecessor validator, source-kind
  custody, eight direct Homebrew callsites, LLVM/zstd strip wrapper, journal,
  account, two-step lifecycle, root-only terminal transfer, and retained
  launcher policy. The cleanup body remains byte-semantically identical except
  for final-au marker/family text: 24,762 bytes /
  `c90337d289eada2648e950361f2b437e533f4b99764d2ec0cc29454aee7f460bb5e4a4d03e0237d05716a946384a1ea3`;
  conventional payload through closing `PY`: 24,765 bytes /
  `c42f9bfdde4d48ed82fca1f4f3777bd3ecb2558378bcb3753157e7a18024b37867c447075fc1e5e2fcff93ea2e0b0a24`.
- The formerly unreachable production-derived block now executes eight recovery
  crash states, four publication outcomes, and four durability outcomes; an AST
  gate rejects every direct statement after an unconditional return/raise/
  break/continue in the fixture. The lifecycle gate extracts exactly the six
  post-cleanup final-au fences and validates their exact order, absence and
  sibling predicates, source/destination, sudo/install owner/group/mode,
  SHA-384 algorithm/path/digest, verbs, markers, real newline, and single
  continuation backslashes. Twenty-nine syntactically valid semantic mutations
  reject; `sh -n` remains supplemental.
- The complete cleanup body is extracted without truncation and executed under
  actual macOS `/usr/bin/python3 -I -S -B` 3.9.6. A descriptor-relative
  in-memory OS facade walks all three sibling contracts and reaches the exact
  AST-derived production `os.unlink(INSTALLED, dir_fd=tmp_fd)` call with zero
  prior mutators. Nine sibling-entry, current/latest-anchor, launcher,
  NUL-domain, and canonical-newline mutations reject before that edge.
  The facade is non-circular: narrowly scoped read-only sudo authenticated the
  exact three root-only sibling/stage entry sets and seven live journal/anchor
  leaves before embedding only those generated evidence bytes. Each retained
  leaf was descriptor/path rebound before and after its exact read, required
  root ownership, `0400`, one link, canonical JSON, its evaluated NUL-domain
  internal digest, and every available frozen external size/SHA-384. A
  sensitive-key and user-data scan rejected unsafe content before embedding.
  Real `hashlib` validates all cleanup inputs, and the three recovery launcher
  copies plus installed final-ar launcher come from their exact repository
  bytes. No fabricated digest map or injected `hashlib` module remains.
- Frozen final-au identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `929247ae73d4eb2f64b172f75f3439ad4ab7b9adcf1ec6f5977e4ecc3b307eca4b535e969cf4a91406c3b80f0523274d`;
  execution 9,952 /
  `96c3b0ce418a9e67129859b297adcd22c6d17e3cab765d239264519bb2c40e61123df60171c450a638b6c90b9d0c1f5f`;
  plist 3,658 /
  `602b98e729b7472ffdb5138b45892f6c44af70f39ad65ed89731dc0bc89d67863bfe0668c9d019549e616f9bfe0be120`;
  driver 13,216 /
  `96a985d33c5da3ea8745b274160d4ba849161f379f92a006a0812ced3831ff79d1d59bd86196b2dd4e7f664195f380b8`;
  installer 209,174 /
  `91521da8e0ec45cb02f8a4d86876f780995a6808ed3745d7ddc6f753e669968499b665ca1509ea42697d32894b3ec345`,
  normalized-self
  `f09cf10aae6aeae1a50d2ff3c428162b5beb1cf4e3e590d501f578672a15ca867c278f716bd5b3a0ee331f77f00614cd`;
  generator 57,076 /
  `6478e3ebd55824b175037aa3e20206dec9835a19b70586015529eea5f13a088be0a3d1df0a1041c28bad0fea1359a37d`;
  authority 78,580,995 /
  `f399523ccd00cb535cdd7f2c68c6672331e48d11eba7a7c5e11cba430b249158fca6f34c3ac52819cdd9bf389e9e353b`;
  receipt helper 49,600 /
  `af5f8f4b78d3a00673a8510385740c51808889b5f2a21faf9fc414ec155a456b99c168126bc08b4a964dfbdad2e9a328`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `d99caaf75e61738c5dc2baa67c1645d5cb77ea90ba36f90d71a55065bad520a714f27a4394e91f19edfb4af676b91600`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 242,339 /
  `8a2c0bd308faf7637fbe8b993a7f14c5487caf8a2db46fb8acb15ad8f63c279c666fcc5dcc4162192a59be670ece7675`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their exact census is
  `b79ee961e27a0555e94ab81cead6c4f1398add5ec5ccc40e21d17fa234e5e9ec60fd298326266b0a06682a549919be91`.
- All 405 final-t through final-at predecessors remain unchanged at exact
  census
  `4e39cc623ef2a973a2fadd7a2d2a12ee86ee8c5dcd01ed509fb9e3fa737f78d2109e93410b4aeeadf769d88d90bb3039`;
  the prior 390-artifact sub-census independently remains
  `325450ec037574030e7d8ac4fba60e8b7ea46388bfb3019aaf003bc46d30c2881d79063a6ff270079fe6144012fe638b`.
- Gates pass: `FINAL_AU_STATIC_SYNTAX_PASS shells=3 python_asts=5
  json_objects=4 production_annotation_bitor=0`; `PLIST_FIXTURES_PASS
  xml=1 binary=1 nonseekable=1 recovery=1 bool_types=1`;
  `FINAL_AU_STATIC_FIXTURES_PASS` with
  `complete_cleanup_main_paths=1 production_unlink_callsites_reached=1
  pre_unlink_mutations=0 recovery_crash_state_assertions_executed=8
  publication_crash_state_assertions_executed=4
  durability_state_assertions_executed=4 fixture_unreachable_blocks=0
  lifecycle_fences_semantically_validated=6
  lifecycle_negative_mutation_rejections=29 source_type_substitutions=1080
  direct_driver_homebrew_callsites=8 protected_tool_wrapper_rows=11
  latest_predecessor_v3_mutations=6 python39_classifier_histories=2
  account_deletion_states=9 inspect_readonly=1`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  and `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184
  authority_sha384=f399523c…9e353b`.
- The live-evidence acquisition was narrowly scoped and read-only. It used sudo
  only to authenticate/read the seven approved generated JSON evidence leaves;
  no launcher copy, sparse image content, secret, account, mount, or unrelated
  path was read, and no live namespace or repository byte was mutated by that
  inspection.
- Exact next action: keep final-au uninstalled, unexecuted, frozen, and
  nonactionable while the manager reproduces these identities and a fresh
  independent static review evaluates the exact non-circular cleanup gate. No
  administrator mutation command is current, no owner gate is introduced, and
  overall remains `NOT_QUALIFIED`.

## Metadata

- **Status:** in-progress
- **Current checkpoint:** `BUNDLE_7_STAGED_REDACTED_AUTHORITY_CORE_SLICE_READY`
- **Qualification state:** `BUNDLE_5_ACCEPTED`; `MLDSA_SIGRELAY_2_INTEGRATED_CORE_ACCEPTED`; `BUNDLE_6A_CODEC_ACCEPTED`; `BUNDLE_6B_CONTRACT_ACCEPTED`; `V7_FULL_SUCCESSOR_ACCEPTED`; `BUNDLE_6B_ENCRYPTED_CONTENT_CODEC_ACCEPTED`; `BUNDLE_6B_ENDPOINT_LIFECYCLE_ACCEPTED`; `BUNDLE_6B_INVITATION_REPLY_ACCEPTED`; `BUNDLE_6B_BOOTSTRAP_CONTROL_FAMILY_ACCEPTED`; `BUNDLE_6B_RECEIVE_POSSESSION_ESTABLISHED_ACCEPTED`; `BUNDLE_6B_Q01_Q32_QUALIFICATION_ACCEPTED`; `BUNDLE_6B_PORTABLE_QUALIFICATION_ACCEPTED`; `BUNDLE_6B_MACOS_ARM64_ACCEPTED`; `BUNDLE_6B_ANDROID_ARM64_ACCEPTED`; `BUNDLE_6B_ANDROID_PROVIDER_CSPRNG_PREMISE_ACCEPTED`; `BUNDLE_6B_WINDOWS_X64_ACCEPTED`; `BUNDLE_6B_PLATFORM_CADENCE_ACCEPTED`; `BUNDLE_7_ABI_DART_CONTRACT_ACCEPTED`; `BUNDLE_7_AUTHORITY_CARRIER_ADDENDUM_ACCEPTED_PREDECESSOR`; `BUNDLE_7_STAGE_FACT_OWNERSHIP_REPAIR_ACCEPTED`; `DEVELOPMENT_ONLY_NOT_DELIVERABLE`; `ORDINARY_RUNTIME_REJECT`
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-023-implement-native-v2-application-suite-runtime
- **Depends on:** M8-022 explicit assignment approval
- **Unblocks:** M8-025 and M8-026
- **Multi-Agent:** required
- **Created:** 2026-07-22
- **Updated:** 2026-09-04

The complete retained v5 package, six-root evidence bundle, fixed verification,
and independent final review supersede the earlier in-memory-only `f7ba15e`
`CHILD_PASS`. Bundles 1-4 are closed. Bundle 5 is accepted: the exact immutable
development-only ML-DSA downstream source is consumed by one private native-core
path, and crate-private X-Wing/hybrid key generation plus randomized
empty-context hybrid signing are implemented and independently reviewed. The
private Bundle 6A aggregate-state codec is also accepted, but no production
state construction, lookup, mutation, HPKE seal/open operation, ABI/app
consumer, ordinary runtime, release selection, or delivery path uses this
capability.

## Objective

Implement the exact assigned M8-022 package as a dedicated native Rust runtime
with authoritative SRBE framing, a language-neutral core, and a replaceable
opaque Dart binding over a narrow C-compatible byte-buffer ABI.

## Scope

- Add a dedicated application-suite crate/module; do not fold epoch behavior
  into the existing libsignal engine or depend on qualification fixtures.
- Implement runtime CSPRNG, the assigned X-Wing HPKE tuple, strict Ed25519 plus
  ML-DSA-65 `AND` verification, canonical codecs, typed hashes, and role/key
  separation exactly as assigned.
- Expose only typed operations such as bootstrap seal/open, transcript
  confirmation, epoch seal/open, digest, and verification.
- Keep the authoritative runtime core free of Dart/Flutter dependencies.
- Expose opaque canonical byte arrays through a small C-compatible byte-buffer
  ABI so Dart is the current replaceable consumer rather than a protocol
  dependency. Future Kotlin/JNI, Swift, or C# bindings may reuse the same core.
- Dart must not reconstruct authenticated protocol structures.
- Preserve hard rejection of `0x8001`, `0x8002`, unknown revisions, roles,
  schemas, and suites outside their permitted target.

## Approved Implementation Boundary

The project owner explicitly approved this boundary on 2026-07-26 after the
architecture/redev discussion and independent security review:

- use a self-contained `native/v2_dev_application_suite/` Rust workspace with
  a safe authoritative core and a tiny separate FFI crate;
- keep the library name, exported symbols, dispatch, state, and build path
  separate from `native/libsignal_bridge`;
- use binary length-delimited operations only; no maps, JSON, hex-field DTOs,
  or authenticated-structure reconstruction in Dart;
- hardcode and validate the exact approved
  `0x0001 / 0x0002 / 0x8000 / SRBE-1` profile and reject `0x8001`, `0x8002`,
  object `0x0006`, unknown revisions, and illegal tuples;
- keep all assigned canonical formats and cryptographic validation native;
- secret keys may cross the language boundary only inside one opaque,
  versioned state blob for later OS-protected persistence, never as individual
  key fields;
- use the operating-system CSPRNG at runtime; deterministic randomness remains
  private to tests;
- compile/conformance scripts must not stage the library into Android
  `jniLibs`, Windows `third_party`, ordinary loaders, or release bundles;
- M8-024 retains backend relay/persistence and custody namespace work, M8-025
  retains client state-machine, protected-record, and OS-custody semantics, and
  M8-026 retains development packaging/selection and live integration.

The client shell remains an evidence-driven later decision. Flutter is the
phase-one consumer, not a permanent dependency. Before final client-stack
commitment, measure installed release-mode cold start and time-to-interactive
on real devices, separate rendering from blocking initialization, optimize the
current path, and compare with a small platform-native shell if Flutter still
misses the required native feel.

## Approved ABI Foundation Contract

The independent ABI review returned `REVISE` on 2026-07-26 because the initial
handoff did not assign ABI-local framing, operation IDs, status semantics, or
buffer ownership. The finding is handled by deliberately not creating a second
wire protocol beside SRBE:

- library name: `sigrelay_v2dev_application_suite`;
- exported symbol namespace: `sigrelay_v2dev_abi_v1_<typed_operation>`;
- explicit C calling convention;
- one exported function per typed operation; no generic dispatcher, ABI
  operation registry, ABI magic/header/revision bytes, or synthesized ABI
  request/response encoding;
- inputs and outputs are pointer-plus-length opaque canonical bytes only;
- caller-owned output buffers; no Rust allocator/free pairing and no handles in
  Wave 1;
- stable coarse `uint32_t` statuses only:
  - `0` `OK`;
  - `1` `INVALID_ARGUMENT` for C-boundary misuse;
  - `2` `INVALID_CANONICAL_INPUT` for malformed, noncanonical, wrong
    profile/tuple/type, or authentication failure where no public distinction
    is assigned;
  - `3` `OUTPUT_TOO_SMALL`;
  - `4` `INTERNAL_FAILURE`, including a contained panic;
- no error strings, parse locations, attacker-derived text, secret-derived
  data, or ABI error-response object;
- on `OK`, `output_len` is bytes written; on `OUTPUT_TOO_SMALL`, it is required
  capacity; on every other failure, it is zero; output remains untouched unless
  status is `OK`;
- per-operation normative caps apply before allocation/parsing. Do not turn the
  profile's largest cap into a universal ABI cap;
- sizing must never execute RNG, mutate state, advance counters, or generate
  secrets twice. Prefer operation-specific maximum allocations and single
  execution for stateful/randomized operations;
- copy foreign input exactly once into Rust-owned memory, never reread it, use
  checked range arithmetic, reject overlapping input/output/output-length
  regions, and never construct aliased Rust shared/mutable slices;
- every export contains panics and maps them to `INTERNAL_FAILURE`; no panic may
  cross C and no partial output may escape on failure;
- only complete assigned typed validators may be exported in Wave 1. No generic
  SRBE validator or placeholder/profile-query operation may be invented.

The `_abi_v1_` symbol generation is native compatibility versioning, not an
SRBE/wire revision. Breaking ABI changes require new symbols; additive typed
operations add symbols. Later handles, callbacks, semantic status distinctions,
or secret-bearing operations require their own reviewed lifetime/custody
contract.

## Approved Closure Roadmap and Runtime Boundary

The project owner explicitly approved this closure contract on 2026-08-04 after a
blind, identical-charter planning pass by two agents from different model
families, reconciliation by the development manager, and a corrective owner review of platform-gate symmetry. This
section fixes the M8-023 finish line; internal review checkpoints do not become
new numbered micro-slices.

The remaining work is exactly eight top-level closure bundles:

1. **Freeze closure contract and platform cadence.** Record this operation,
   state, provider, ABI/Dart, conformance, and three-platform gate boundary.
2. **Complete the provider-free bootstrap/transcript graph.** Finish exact
   canonical reconstruction, typed digest relations, role maps, and complete
   pre-provider validation for invitation possession, reply, contribution,
   transcript confirmation, and `PinAck`. Receive-key possession and the other
   eight bootstrap-control semantics remain Bundle 3; carrier/info/AAD/envelope
   topology remains Bundle 4.
3. **Complete the provider-free relationship/epoch graph.** Finish the exact
   relationship, direction, epoch, sender, recipient, and terminal-result graph
   without providers, state mutation, ABI, or runtime enablement.
4. **Close the provider-free 32-instance HPKE topology.** Bind all and only the
   exact contract-conformant append-only v5 successor's HPKE instances to
   exact purpose, sender/recipient role, key role, info, AAD, plaintext/
   ciphertext bounds, and terminal typed results.
5. **Add exact providers and OS randomness.** Integrate the reviewed pinned
   `hpke 0.14.0` X-Wing Base-mode reference with HKDF-SHA-256 and
   ChaCha20-Poly1305, operating-system CSPRNG only, strict public-key and
   encapsulation validation, and separately reviewed Ed25519 plus ML-DSA-65
   empty-context signing provenance.
6. **Add aggregate secret state and complete private operations.** Implement
   one opaque state boundary and all complete typed seal/open transformations
   inside safe Rust before any ABI exposure.
7. **Add the reviewed C ABI and opaque Dart binding.** Export only complete
   typed operations through caller-owned buffers, keep Dart byte-opaque, and
   keep all build/binding integration release-excluded.
8. **Close conformance and M8-023.** Replay the exact contract-conformant
   append-only v5 successor corpus through the runtime, run the full portable/
   platform/regression matrix, independently review the result, and close only
   with no pending or rejected findings. The accepted v4 corpus remains a
   byte-identical predecessor subset and the immutable historical authority.

### Frozen typed operation set

The public native boundary contains exactly 17 typed transport variants, each
with one atomic `seal` and one atomic `open` transformation:

- sealed invitation;
- bootstrap reply;
- the thirteen bootstrap-control contents: `CONTRIBUTION`,
  `TRANSCRIPT_CONFIRMATION`, `PIN_ACK`, `INITIAL_HEADS`,
  `RECEIVE_MANIFEST`, `RECEIVE_POSSESSION_RESPONSE`, `RECEIVER_READINESS`,
  `READINESS`, `ACTIVATION_PROPOSAL`, `ACTIVATION_ARMED`,
  `ACTIVATION_COMMIT`, `ACTIVATION_COMMIT_ACK`, and `OPEN_FINALIZATION`;
- receive-key-possession challenge;
- established-epoch message.

`RECEIVE_MANIFEST/0x800B` and `RECEIVER_READINESS/0x800C` are authorized only
inside the release-excluded append-only v5 successor. That successor is now
fully qualified and recorded as contract-conformant, so internal operations and
parsers using those tags may proceed through the remaining implementation and
conformance gates. Ordinary runtime and release selection remain rejected.

Each `open` operation must decrypt, authenticate, validate the complete assigned
graph, and return only its typed terminal result. No plaintext or partial parser
result may escape. Digest, signature, HPKE, key-generation, generic validation,
component, and profile-query APIs remain crate-private implementation machinery.
There is one reviewed C symbol per complete typed seal/open operation; there is
no generic dispatcher.

### Frozen opaque state boundary

M8-023 owns one versioned, normatively capped, duplicate-free opaque state blob
containing only private material for the four assigned HPKE key-role namespaces
and seven assigned hybrid-signer role namespaces. It contains no public graph
state, clocks, replay history, counters, outbox data, persistence metadata, or
backend material. Every update is atomic; temporary and replaced secret bytes
are zeroized on every success and failure path. Unknown versions, duplicate
roles, inconsistent generations, and malformed or noncanonical state fail
closed.

Durable rollback detection, retry/freeze policy, protected-record storage,
crash recovery, and OS-custody lifecycle remain M8-025. M8-023 must not add
handles, per-key ABI fields, multiple independently replaceable secret blobs, or
an invented native wrapping-key layer.

### Frozen ABI, Dart, and conformance boundary

The existing ABI foundation contract remains authoritative. Multi-output
operations publish atomically, reject overlapping foreign regions, and expose
only coarse statuses. Dart may pass and receive opaque canonical bytes and the
single opaque state blob; it must not reconstruct authenticated fields or gain
individual secret-key access. Ordinary loaders, Android `jniLibs`, Windows
`third_party`, release bundles, and live selection remain untouched in M8-023.

Conformance must externally replay the exact contract-conformant append-only v5
successor corpus and bind inputs and expected results by pinned digests. The
accepted v4 corpus remains a byte-identical predecessor subset and immutable
historical authority. Runtime correctness may not depend on copying or
importing qualification fixtures as runtime modules. App packaging, live
runtime selection, and Android-to-Windows product-flow validation remain M8-026.

### Approved three-platform integration cadence

Platform qualification is explicit for macOS, Android, and Windows. Windows
requires separately scheduled remote gates because it uses Syncthing, the
Windows host, MCP capability leases, and fixed inspector targets. Android is
locally available and cheaper to exercise; that makes its gates more frequent,
not optional.

1. **After provider-free graph/topology closure (Bundles 2-4):** run portable
   gates plus locked macOS/arm64, Android/arm64, and Windows/x64 release builds.
2. **After providers, state, and private operations (Bundles 5-6):** rerun all
   three native builds and run a bounded real-Android provider/CSPRNG premise
   microprobe before any larger device qualification.
3. **After ABI/Dart closure (Bundle 7):** run release-excluded real-Android
   Dart-to-native round trips, corresponding Windows ABI round trips, and
   macOS host coverage without staging ordinary app/release artifacts.
4. **At final closure (Bundle 8):** run synchronized macOS, Android, and Windows
   acceptance gates plus unchanged ordinary-runtime, release-packaging, export,
   and existing-libsignal regressions.

The promotion ladder and live-test circuit breaker remain mandatory for every
new platform premise. The rejected alternatives are Windows qualification after
every bundle, which spends remote leases without proportional information gain;
Windows only at final closure, which defers target-specific failures too long;
and any cadence that names Windows while leaving Android implicit.

## Current Exact Next Step

`BUNDLE_7_STAGED_REDACTED_AUTHORITY_CORE_SLICE`.
The accepted Bundle 7 ABI/Dart contract at SHA-384
`32e9bfa29c609df4ea793715ad06072b0b9054861e7576177c5a9cbfb6e0b99d8a47968ce93d77aadc85f735f1f17b15`
remains authoritative. The previously accepted authority-carrier addendum at
SHA-384
`b21843744676ea035e85fb8fd53379a86f28a68b2ac8e759130174a1df13d84997246574d2eba101ee3a97405bb64ec0`
proved insufficient during implementation because a shared digest could be
paired with caller-substituted source/transcript/relationship facts. The
docs-only superseding stage-owned-fact contract at SHA-384
`5c3b9e739ca757fbfe83239d70694da2b11c70226f967b0dc1c0b93e16b78e5c8f4556e66ce54c9c9a7b2563ddf6db1f`
is now independently accepted with no High, Medium, or Low finding. Implement
only the revised core Slice 1: staged authority constructors/transitions,
narrow replacement of legacy terminal-backed consumers, the reply-reservation
seam, and isolated dual-path equivalence/mutation tests. This exact contract
includes the follow-up review repairs: seal-derived unsigned construction is
distinct from open candidate authentication, and stage provenance commits the exact
wrapper/core/proof-terminal/result facts rather than only ordinary digests. It
also carries the latest role/origin repair: four reply-complete nominal owners,
an exact two-role/two-origin contribution matrix, retained responder C2
construction, and one-time initiator contribution identifiers generated only
inside the applicable local contribution seal.

Do not freeze an ABI manifest, header, prototype, export, or Dart binding in
this slice.
Do not reconstruct or retain `Bundle3ConditionalTerminal` in a Bundle 7 path,
change `SRV2SECR`, or touch app/loaders/backend/staging/packaging/runtime/
release paths. Abandon and retirement remain unimplemented
`DEFERRED_M8_025_AUTHORITY` rows; a separate reviewed M8-025 authority contract
must be pulled forward before the final exact-37 ABI or M8-023 closeout.

## Primary Seams

- Dedicated, language-neutral native Rust application-suite core.
- Tiny C-compatible opaque byte-buffer ABI.
- Replaceable Dart binding and release-excluded build integration.

## Multi-Agent Execution Plan

1. **Native foundation worker — bounded implementation.** Create the isolated
   Rust workspace, safe core/FFI crate split, runtime-owned profile/type/error
   foundation, strict opaque ABI boundary, and focused fail-closed tests without
   touching ordinary loaders or release packaging.
2. **Protocol/crypto workers — bounded implementation slices.** Implement the
   assigned canonical codecs, hashes, HPKE, hybrid signatures, state blob, and
   typed operations in reviewable waves against the approved M8-022 package.
3. **Adversarial protocol/security reviewer — read-only.** Inspect each
   reconciled runtime/FFI diff for tuple confusion, canonicalization gaps,
   component stripping, secret exposure, unsafe ABI behavior, and accidental
   ordinary-runtime enablement.
4. **Platform/build reviewers and workers.** Add release-excluded native build
   and Dart round-trip gates without staging the library into ordinary app or
   release paths; retain live packaging/selection for M8-026.

## Completion Criteria

- [ ] Runtime behavior matches every accepted M8-022 positive vector.
- [ ] Wrong-suite/revision/role/key, truncation, extension, reorder, component-
      stripping, and tamper negatives fail closed.
- [ ] Runtime randomness and secret handling meet the assigned provider profile.
- [ ] Dart round trips opaque canonical bytes without authenticated-byte
      reconstruction.
- [ ] macOS, Windows, and Android native build/test gates pass.
- [ ] Existing libsignal/fanout behavior and builds remain unchanged by default.
- [ ] Independent protocol/security review has no pending or rejected findings.

## Deferred Platform Boundary

The macOS, Windows, and Android gates above are the current qualification
matrix, not the permanent product-platform matrix. Linux and iOS are not
M8-023 completion blockers, and M8-023 makes no support claim for either.
Current work must preserve the language-neutral core and replaceable binding
boundary; future enablement and evidence requirements are defined in
`docs/deferred-linux-ios-enablement-qualification.md`.

## Historical Qualification and Implementation Ledger

Stage 3 is independently final `SHIP` at provisional, unaccepted digest
`f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`.
The append-only stage-order correction and public-CLI root-symlink hardening
are recorded in
`project/handoffs/m8-023-requalification-v4-stage-order-clarification-2026-07-31.md`;
the exact July 30 completed-core authority remains byte-identical.

Stage 4 is independently final `SHIP`. The macOS, Android, and Windows platform
sources are activated with the exact reviewed package root
`f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`,
CIRCL checked-subset root
`462c3ac8da558ff8b14b14009b47a3e82d54cb74255c6769fa61c56d1acf077779f6f47424d7fae0756c7a8792c91730`,
and Rust provenance root
`e69af52a4c3c62cc053a03fcfbb8ee53a3099331c2d91ef4c890973081cbdff58915732ef0f02672de75d4459d4b9fcb`.
All three activated source-self-tests pass. macOS completed two consecutive
fast passes, one full self-test, record, evidence-only commit, read-only verify,
and independent retained review at exact root
`02cff95a59d15f231e14e842961a9c64386191f582b2c11075afc4e845448d324c2d6ef87bc96c22d70cdb89cabc5cc7`.
Android then completed its premise microprobe, two consecutive fast passes, one
full self-test, independently approved record, evidence-only commit, read-only
verify, and independent retained review at exact root
`bd90b5804e1b846e49e52c0fa3bb5c0e66d0eef276a9fd845e080fd76d6f0c0ef3afda907a0bef2ea9149b5a40afb4c9`
and evidence commit `7e163bf4318d7f2fe6f325716141c0f301612cf8`.
Windows then completed a repaired-source writer-race premise, two consecutive
fast passes, one full self-test, independently approved one-shot record,
evidence-only commit, clean read-only verify, and independent retained review
at exact root
`9b95ec6101a930193a9b9dd36f9b34c155bc1a729d6506d70b5d32176a7594af3123e5eeff4566915d22cdff54746098`
and evidence commit `83e99313ce013970f2e10d8e4e7ec3b4a5d49239`.

Stage 6 is independently final `SHIP`. The reviewed source activation is
`a69d0bcbb3c50f81e5933fe8ab46b18032af4d7d`; the canonical
two-file output-only commit is `ebc935260cc066b54d7d557cef2c72a6086212fa`;
and both generated-byte and full-successor reviews reconstruct exact digest
`f9addb4acf3fdd9bf8ddbf50a8753a4d991e13a15b42aa1724c2effe606549fdb1fc7544a1deff9d005dcb114b96e41d`
with no findings. The project owner separately accepted that exact digest on
2026-08-01. The append-only decision is recorded in
`project/handoffs/m8-023-requalification-v4-owner-acceptance-2026-08-01.md`;
the canonical manifest remains byte-identical and intentionally says
`PENDING_OWNER_ACCEPTANCE`, while ordinary runtime remains `REJECT`.

Runtime slice 16 is independently final `SHIP` against only the accepted v4
closure. The exact 400-byte `InvitationPossessionProofInputCore`, 428-byte
typed ObjectDigestFrame, and SHA-384
`f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`
match accepted v4 bytes. The completed `BootstrapPreludeCore` and
`ContributionCore` digest domains remain type-separated from the exact
forbidden v3 seed-domain predecessor `8fcb94af...59f78e`.

The fresh read-only Crypto Wave 2 dependency/seam review is complete. Three
independent lanes selected and wrote the smallest implementation-sequence
item-3 slice: the exact provider-free, core-only 152-byte typed
`InvitationPossessionProofSignatureTbsFrame` construction and caller-expected
context validation. Its contract is recorded in
`project/handoffs/m8-023-invitation-possession-tbs-slice-contract-2026-08-01.md`.
That bounded implementation is now independently final `SHIP`. The fresh
strict hybrid-auth component/provider-boundary review is also complete. Three
independent lanes selected the exact opaque provider-free 3,377-byte
`HybridSignatureSet` codec as Slice 18; its contract is recorded in
`project/handoffs/m8-023-hybrid-signature-set-slice-contract-2026-08-01.md`.
That bounded implementation is now independently final `SHIP`: the exact
accepted 3,377-byte component block replays at SHA-384
`1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb`,
and all manager and adversarial gates pass with zero Slice 18 findings.

The correction/seam review is complete and the append-only result is recorded
in
`project/handoffs/m8-023-ed25519-provider-parity-contract-2026-08-01.md`.
Slice 19 implements only the crate-private strict
Ed25519 parity primitive plus one shared 47-case Rust/CIRCL oracle. Rust,
CIRCL, provenance, macOS/arm64, and Android/arm64 gates are independently
SHIP-quality after one handled provenance finding. The contract-required
Windows/x64 gate also passed through the separately scoped MCP inspector path:
the accepted oracle digest matched, the locked target dependency fetch passed,
and the exact locked/offline release core build succeeded. Slice 19 is ready to
land. Signing,
cryptographic verification, complete
authenticated wrappers, providers, private keys, RNG, HPKE, secret-bearing
runtime ABI/state work, qualification evidence/record/verify, ordinary and
release paths, `BootstrapReplyPayloadCore`, and receiver-readiness expansion
remain locked until their separate reviewed slices.

## Last Confirmed Checkpoint

- The project owner separately accepted exact v4 canonical digest
  `f9addb4acf3fdd9bf8ddbf50a8753a4d991e13a15b42aa1724c2effe606549fdb1fc7544a1deff9d005dcb114b96e41d`
  on 2026-08-01. The separate append-only acceptance record preserves the
  canonical manifest bytes and ordinary-runtime `REJECT`. Runtime slice 16 is
  unlocked only for the exact 400-byte completed-core
  `InvitationPossessionProofInputCore` with 428-byte frame and SHA-384
  `f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`;
  later signing, provider, state, ABI, qualification, ordinary/release, and
  receiver-readiness gates remain locked.
- Runtime slice 16 implements only the exact fixed-size v4
  `InvitationPossessionProofInputCore` codec and typed object digest. Exact
  400/428/48-byte external conformance passes at SHA-384
  `f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`.
  The initial adversarial review's two test-only findings are handled; final
  re-review is `SHIP` with no pending or rejected findings. Manager gates pass
  105 core unit, 71 core integration, and eight unchanged FFI tests plus
  formatting, locked check/release build, warning-free Clippy, exact v3/v4
  regression, unchanged FFI SHA-384, and diff hygiene.
- Runtime slice 17 implements only the exact 152-byte family-specific
  `InvitationPossessionProofSignatureTbsFrame`. Construction recomputes the
  typed v4 signed-core digest internally; validation reconstructs the complete
  caller-expected invitation-attempt/keyset/generation/core context and requires
  byte equality, so input bytes never select authority. Exact external v4 TBS
  replay passes at SHA-384
  `055f488f59ca9bc066e0a587f6a83ae59d4d8626f32989f6e0d1faf432e2e2dbae36ce1804153602c75049c11a3e5e35`.
  Independent adversarial review is final `SHIP` with zero findings. Manager
  gates pass 105 core unit, 81 core integration including ten focused slice
  tests, and eight unchanged FFI tests plus formatting, locked check/release,
  warning-free Clippy, unchanged FFI SHA-384, empty release symbol export,
  external conformance, and diff/reference hygiene.
- Runtime slice 18 implements only the exact opaque 3,377-byte
  `HybridSignatureSet` codec. It validates the fixed `0x0001`/`0x0002` tags at
  offsets `0`/`66`, preserves all component payload bytes, and exposes no
  public component getter, constructor, provider, or authentication claim.
  Exact external v4 replay passes at SHA-384
  `1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb`.
  Independent adversarial review is final `SHIP` with zero findings. Manager
  gates pass 105 core unit, 87 core integration including six focused tests,
  and eight unchanged FFI tests plus formatting, locked check/release,
  warning-free Clippy, unchanged FFI SHA-384, empty release symbol export,
  external conformance, and diff/reference hygiene. The separate provider-
  parity gate remains pending outside this slice.
- Stage 3 is independently final `SHIP`. The exact 904-file package at
  provisional, unaccepted digest
  `f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`
  regenerated byte-identically from an absent target: all 902 manifest
  records, exact historical tree OIDs, 355/542 and 27/147/181 differentials,
  path closure, and actual symlink/special-entry absence pass. The Stage 3
  order defect is handled append-only, the comparator public CLI rejects both
  relative and absolute root-symlink aliases, and both source-hash anchors
  close exactly. Exact source/inactive locks, formatting, 15 Rust tests, Clippy,
  release self-test/verification, artifact-backed offline Go test/vet, 29
  provenance tests, the 50-case combiner source self-test, deterministic
  regeneration, and final hygiene pass. No finding is pending or rejected.
  The candidate package was retained at `9fd3870`. The hardened CIRCL source
  activation is retained at `905725c`; its exact one-file evidence successor is
  `6a77dff`, with checked-subset root
  `462c3ac8da558ff8b14b14009b47a3e82d54cb74255c6769fa61c56d1acf077779f6f47424d7fae0756c7a8792c91730`.
  The exact two-file Rust provenance successor is `b159daf`, with root
  `e69af52a4c3c62cc053a03fcfbb8ee53a3099331c2d91ef4c890973081cbdff58915732ef0f02672de75d4459d4b9fcb`.
  All three Stage 4 roots are independently final `SHIP`; no finding is pending
  or rejected. Platform activation is retained at `3c4d0ac`, and the reviewed
  macOS live-layout successor is `d328109`. All three activated source-self-tests
  pass. The exact macOS evidence-only successor is `27008a2`, with retained root
  `02cff95a59d15f231e14e842961a9c64386191f582b2c11075afc4e845448d324c2d6ef87bc96c22d70cdb89cabc5cc7`;
  both fast passes, full self-test, record, postcommit verify, and independent
  retained review are final `SHIP`. The exact Android evidence-only successor
  is `7e163bf4318d7f2fe6f325716141c0f301612cf8`, with retained root
  `bd90b5804e1b846e49e52c0fa3bb5c0e66d0eef276a9fd845e080fd76d6f0c0ef3afda907a0bef2ea9149b5a40afb4c9`;
  premise, two fast passes, full self-test, pre-record review, record,
  postcommit verify, and independent retained-evidence review are final `SHIP`,
  with no pending or rejected findings. Windows evidence, owner output, and
  runtime work remain absent.
- The project owner explicitly approved v4 metadata-authority Option A on 2026-07-31.
  The diagnostic candidate digest remains unaccepted. The bounded three-source
  repair is independently final `SHIP` and pushed at `52105e8`. It adds exactly
  three correction entries and one v3 digest-semantics supersession entry,
  preserves the byte-identical typed census, binds the July 27/30/31 decisions
  under separate exact authority roles, and enforces six changed versus one
  unchanged non-vector package paths. Checker verification and mutation probes,
  50 source-only combiner cases, formatting, 15 Rust tests, warning-free
  Clippy, offline Go test/vet, 29 provenance tests, diff hygiene, and the
  forbidden-output audit pass. Both original reviewers returned final `SHIP`;
  the prior HIGH authority-conflation finding is handled, with nothing pending
  or rejected. Generate and independently re-review the complete Stage 3
  package before any evidence or live gate opens.
- Stage 3 generated a deterministic 904-file diagnostic candidate at
  provisional package digest
  `dadf4741f06f534b20e73cefcb5640be15605599308394b7c1f6532e129ef26cfc568bd4d95e8bbb8b4c1a0174df6b32`.
  Generation, verification, byte-identical regeneration, inventory, census,
  and exact 355/542 plus 27/147/181 vector counts pass. A first comparator
  defect incorrectly classified established-message header/info/AAD versus
  plaintext/envelope paths; two independent reviews confirmed the generator
  bytes are correct and the focused harness repair is included in `52105e8`.
  The next comparator gate exposed a reviewer disagreement over whether the
  freshly generated but v3-identical correction/supersession matrices should
  remain layered predecessor facts or expand to enumerate Option A. The project owner
  chose expansion; the diagnostic candidate was discarded and the reviewed
  source repair landed. No later evidence or live gate ran.
- V4 Stage 2 generator topology is final `SHIP`. Initial independent review
  returned `REVISE` for an unbound checker, missing embedded reply-payload seed
  coupling, and shallow negatives that rejected before reaching the intended
  semantic edge. The focused two-file repair cross-binds checker/Rust source
  without a hash cycle, couples both embedded seed/typed-digest pairs to exact
  standalone authority, and propagates nonce/key/role mutations through every
  dependent outer binding before exact-error rejection. Both original
  reviewers returned final `SHIP`; no finding remains pending or rejected.
  Source verification, checker mutation probes, formatting, 14 Rust tests,
  warning-free Clippy, offline Go test/vet, 29 provenance tests, and diff
  hygiene pass. Candidate artifacts, evidence, owner outputs, and suite-local
  build output remain absent.
- The project owner explicitly approved Option A on 2026-07-30: preserve completed
  `BootstrapPreludeCore` plus `ContributionCore` proof semantics and recover
  through a full immutable append-only successor with fresh qualification.
  Option B is rejected for this recovery. No candidate successor bytes or
  digest are owner-accepted by this decision, and runtime slice 16 remains
  stopped until the successor closes.
- Three independent read-only Option A lanes completed. The generator lane
  returned `SHIP` for staged source work; protocol/security and
  qualification/immutability returned `REVISE` before generator mutation. The
  reconciled v4 contract handles every finding: exact semantic-projection
  validation, full two-role negatives, frozen public fixture derivation, exact
  355-vector differential, immutable v3 authority, fresh ordered roots,
  macOS/Android fast/full parity, distinct v4 app/scratch identities, and
  separate owner acceptance.
- Initial final review found two high-severity wording/contract defects: it
  separated the 400-byte proof core from the 3,841-byte nested authenticated
  wrapper and replaced a false literal seed-extension claim with exact direct
  and seed-only graph projections. Both findings are handled. Focused final
  re-review returned `SHIP`; no finding is pending or rejected.
- The v4 Stage 1 source-only scaffold is complete. Its first worker stalled and
  was interrupted at a safe boundary; recovery review returned `REVISE` for
  Android package/JNI binding, stale provider roots, contradictory combiner
  authority/schema, an underconstrained 355-path comparator, and artifact-
  dependent Go tests. A focused recovery worker handled every finding.
- Manager replay and independent final re-review now return `SHIP`: the
  scaffold binds the immutable accepted v3 Git tree, exact 897-vector path
  equality, exact 355/542 differential with the 27/147/181 split, exact seven
  non-vector package paths, ordered 181-row equality, Option A authority,
  source-only inventory, inactive platform/combiner gates, package-wide
  symlink rejection, and frozen public v3 fixture literals. Checker mutation
  probes, Rust format/test/Clippy, offline Go test/vet, and 29 provenance tests
  pass. No actionable, pending, or rejected finding remains; no candidate
  artifact, evidence root, owner output, runtime, FFI, provider secret, state,
  loader, or release path was introduced.
- M8-022 is closed at `0a679fc`; its exact 179-row assignment and all nonclaims
  remain authoritative.
- A post-recovery native-agent relay smoke passed before this task started.
- The project owner approved the complete M8-023 runtime/custody/FFI boundary on
  2026-07-26, including the language-neutral Rust core and replaceable Dart
  binding refinement.
- Branch `task/m8-023-implement-native-v2-application-suite-runtime` was created
  from clean `0a679fc`.
- No M8-023 runtime code existed when the branch was created.
- The Wave 1 worker correctly paused before inventing unassigned ABI-local
  framing. Independent ABI review returned `REVISE`; the finding is fully
  handled by the per-typed-symbol, caller-owned-buffer contract above. No
  generic ABI protocol or handle lifetime is authorized.
- Wave 1 implemented the isolated safe core/FFI foundation under
  `native/v2_dev_application_suite/`. Manager and independent review gates pass:
  formatting, locked check/build/test, 26 tests, Clippy with warnings denied,
  diff hygiene, and no exported placeholder C symbols.
- The first adversarial review found that structural `SignatureTbsFrame`
  parsing rejected assigned signed-core object `0x800A`. A focused worker fixed
  the parser to accept already-assigned object IDs structurally while leaving
  complete tuple legality to future typed codecs. Independent re-review
  returned `SHIP`; the Wave 1 code finding is handled.
- Evidence reconciliation found a separate upstream qualification conflict.
  Normative TBS identity is `0x800A` for `InvitationPossessionProof`, `0x800D`
  for `ContributionProofBundle`, and wrapper IDs `0x801A` through `0x8025` for
  the other twelve inline signed cores. The generic standalone positives use
  wrappers `0x8018`/`0x8019` for the first two, while the embedded invitation
  proof correctly uses `0x800A`.
- The exact 179 registry assignments and approved allocation receipt remain
  valid; no value is reallocated and
  `OWNER_ALLOCATION_INPUT.json` remains byte-for-byte historical
  `PENDING_OWNER`.
- The project owner approved the full append-only M8-022 requalification on 2026-07-26:
  the exact fourteen-row mapping is authoritative, the two incorrect
  standalone positive families are superseded, all historical allocation and
  evidence artifacts remain immutable, and the complete Rust/CIRCL/provenance/
  macOS/Android/Windows successor evidence set is required. The weaker narrow
  erratum is parked.
- Crypto Wave 2 was blocked on the corrected successor evidence and the project owner's
  separate digest acceptance. That gate is now closed; no Wave 1 or
  requalification finding remains pending.
- The Mac-side successor implementation and independent review are now `SHIP`.
  All four review findings are handled; none are pending or rejected. Exact
  roots are recorded in
  `project/handoffs/m8-023-wave1-closure-and-tbs-erratum-decision-2026-07-26.md`.
  Android/arm64 live evidence is now independently `SHIP` at root
  `117d317e0c0a53addc4fe3c97b43ab6ca49ed5d044bfcc7d2700d5d19a5e63c1fc513fcc75354d4bfc918dab862df2f6`.
  Windows/x64 is independently `SHIP` at root
  `e5eb1b91d407122cf21f2b74d446d4120d8f309b882fa32a1bb8b7459515a05118276062d07861a9aef6b44f7637be07`.
  The complete successor and repaired canonical owner-evidence combiner are
  independently `SHIP`. The project owner separately accepted exact digest
  `5b7fb340960f42a01f4fce77b5e4f5f55ba809901978e0eeb26066370523e39714a31f1404224818cdb73c41e220bdfb`
  on 2026-07-26, unblocking Crypto Wave 2 against only the corrected positive
  set.
- The Crypto Wave 2 read-only contract/seam gate then found that the accepted
  successor still preserves canonical-field and exact-direction defects
  outside the previously corrected TBS object-type mapping. Independent
  reproduction and adversarial review both returned `REVISE`. Exact bytes,
  offsets, causes, additional affected vectors, and the recommended append-only
  recovery are recorded in
  `project/handoffs/m8-023-crypto-wave2-preimplementation-blocker-2026-07-26.md`.
  No runtime implementation was started; Wave 1 remains clean and `SHIP`.
- The project owner approved the recommended full append-only recovery on 2026-07-26.
  Historical M8-022 packages, evidence, seals, and accepted digests remain
  immutable. The recovery starts with parallel read-only generator and
  protocol/assignment audits; implementation remains stopped until their exact
  correction contract is reconciled and independently reviewable.
- Two independent read-only recovery audits returned `REVISE` on 2026-07-27.
  They expanded the inherited defect set to detached TBS/HPKE graph bindings,
  incoherent lengths/buckets, synthetic child digests, missing required
  instances, non-executable advertised negatives, invalid timing intervals,
  and five direction mismatches including newly identified
  `ActivationProposal`. The exact findings and required 29-instance/37-slot
  typed coverage are recorded in
  `project/handoffs/m8-023-requalification-v3-contract-audit-2026-07-27.md`.
- The audit found one remaining owner-level assignment gap. The original 179
  rows do not assign request protocol family or request envelope version.
  The project owner explicitly approved the recommended independent-registry
  development assignments on 2026-07-27:
  `M8_022_REQUEST_INBOX_HPKE = 0x8000` and
  `M8_022_REQUEST_ENVELOPE_V1 = 0x8000`, both ordinary-runtime `REJECT`.
  They append after the exact historical 179 rows without mutating the accepted
  owner input or digest. This closes the owner-assignment gate and authorizes
  v3 successor implementation; Crypto Wave 2 remains stopped until the
  successor evidence digest is independently reviewed and separately accepted.
- A bounded typed-v3 implementation checkpoint now exists only under
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/**`. It preserves the
  exact historical 179-row prefix, appends only the two approved rows, and
  materializes fourteen authenticated families, 29 positive instances, 37
  proof slots, and 28 HPKE instances under both phase-role maps.
- The first independent implementation review returned `REVISE` with two
  critical and five high/medium findings. Focused workers repaired canonical
  envelope/terminal digest construction, receiver-produced control mapping,
  transcript/material graph completeness, both role-map execution, and
  overstated claims. A focused re-review then found and repaired one exact
  `BootstrapTranscriptCore` field-order defect. Final re-review returned `SHIP`
  for preserving the explicitly incomplete checkpoint; no review finding
  remains pending or rejected within that bounded claim.
- The checkpoint package SHA-384 is
  `1ae6901111e9c3775350f916af459c9b6670d6e0e0203005cfc134cec5685e04c32b6d8636db4af707570d0a0a170706`.
  At that bounded checkpoint it was not complete successor evidence or an
  owner-accepted digest.
- Current local gates pass: formatting, 12 Rust tests, Clippy with warnings
  denied, release self-test, deterministic generation/verification, Go CIRCL
  test/vet plus 28-HPKE/37-proof comparison, provenance, official-source
  hashes, and historical-tree immutability/OID checks.
- Independent typed parser/crypto review is now final `SHIP`. The executable
  rejection corpus contains 346 parser-malformed, 20 semantic, 112
  authentication/crypto, 18 limit, and 6 helper checks under both role maps.
  The package component root later bound by the six-root bundle is
  `2074dc42da357c498993618cf01af509355ae190831820af89f04d95e8ddf43aaea338a011add902f6550c177529405e`.
- Fail-closed macOS/Android/Windows harness sources, deterministic CIRCL receipt
  verification, and the six-root combiner scaffold are independently final
  `SHIP`. At that scaffold checkpoint the combiner had no record/digest action
  and rejected every absent root; its 21 self-tests closed exact-value,
  canonical/path/symlink/tamper, dirty-input, baseline-mismatch, and
  replacement-ref cases.
- Fresh retained CIRCL and Rust provenance roots are independently `SHIP` at
  evidence commit `8bdd474`. Fresh macOS live evidence is independently `SHIP`
  at root
  `3aeb26b2d6f69b1138413b451e8a14293f41e8da37deaccbeba06b1e22f6e1735382c1663348bf176d73e9c948418426`
  and exact evidence-only commit `79dd724`. Its postcommit public verification
  passed clean rebuild, retained replay, signing, static FFI/linkage, lifecycle,
  tamper/path, and cleanup gates.
- The Android/arm64 harness was finalized and adversarially hardened before
  recording. Repair commit `c43e763` closes exact package/provider constants,
  the eighteen-file provenance closure, clean/upstream/replacement-ref source
  binding, historical owner and 904-artifact binding, exact-six atomic
  publication, path-swap-safe cleanup, and operation-scoped exact-ADB binding.
  Commit `7771991` tracks the exact Gradle launcher and wrapper JAR that the
  qualification build executes so all 941 source paths are commit-bound.
- Fresh Android/arm64 live evidence is independently `SHIP` at root
  `a77e0e88835868752bb88e6da1a35b7c890906d7898826e50f1200c3d6a532f0587139f49f67db0bb93f4164ee0a0292`
  and evidence-only commit `7016428`. Public postcommit verification passed the
  exact Git lifecycle, byte-identical clean rebuild, retained APK replay,
  receipt/root reconstruction, immutability, and cleanup gates. The independent
  retained-evidence review found no pending or rejected Android findings.
- At the Android-only closure checkpoint, the actual Windows/x64 root, the
  complete six-root full-successor review/canonical digest, any separately
  approved receiver-readiness carrier expansion, and separate owner digest
  acceptance still remained; Crypto Wave 2 was therefore stopped.
- Fresh Windows/x64 evidence is independently `SHIP` at root
  `f92d62517d18c88eb7e253a0fed80679366c210c75d3159d85e53ecdf46c5c5faaa726419b73c0d551c7fea618c4c5f6`
  and evidence-only commit `1918be436686e826662eb1b6b654b9da933777cd`.
  Its targeted diagnostic, two consecutive exact-commit fast passes,
  environment-corrected full self-test, record, read-only verify, receipt-chain
  reconstruction, and independent retained-evidence review all passed.
- The reviewed owner combiner was activated in source-only commit
  `25da8e31489cd8705b34077e525f21bd25df787a`. An initial postimplementation
  review returned `REVISE` for snapshot consistency, output-slot
  prevalidation, and historical-hash validation; every finding was repaired,
  the expanded 46-case self-test passes, and final re-review returned `SHIP`
  with nothing pending or rejected.
- The canonical two-file owner bundle is retained in output-only commit
  `990462374f051d9993f0fcf971936889b5881c89`. Independent generated-byte and
  full-successor review reconstructed all six roots, 18 pinned source bindings,
  historical authority, the exact 179-plus-two assignment closure, correction
  and supersession matrices, the 14/29/37/28 census, carrier limitation,
  privacy boundary, and domain-separated receipt; verdict is `SHIP` with no
  severity findings.
- The project owner separately accepted exact canonical digest
  `511fd44e5e5df0dda2a9d1881967ab634bfaf7e1aed18e355ef95740c2c6ef06934a1f3eff232521d2d5b74dd158d3f3`
  on 2026-07-30. The manifest bytes intentionally remain
  `PENDING_OWNER_ACCEPTANCE`; acceptance attaches through this exact digest and
  the separate closure record rather than rewriting the accepted bytes.
- The v3 successor-evidence gate is closed. Crypto Wave 2 may resume against
  only this exact accepted closure. Ordinary-runtime disposition remains
  `REJECT`; production readiness, complete state-machine execution,
  authenticated/hermetic build attestation, cross-host reproducibility, and
  separate receiver-readiness transport qualification remain nonclaims. The
  optional receiver-readiness carrier expansion is still a separate unapproved
  contract decision.
- Three fresh read-only Crypto Wave 2 lanes mapped codec/authentication,
  HPKE/state, and ABI/sequencing against only the accepted v3 closure and Wave 1.
  The reconciled map is recorded in
  `project/handoffs/m8-023-crypto-wave2-contract-seam-map-2026-07-30.md`.
  Internal core implementation may resume without a new owner protocol
  decision. Exact coverage remains 14 authenticated families, 29 instances,
  37 ordered proof slots, and 28 HPKE instances.
- The map found one mandatory first repair: Wave 1 owns the historical 179-row
  prefix, while accepted v3 owns 181 rows after the two approved independent
  request registries. The first worker closes that delta and proves one exact
  leaf codec/object-digest pattern without touching FFI.
- Any randomized, stateful, or secret-bearing C export remains stopped pending
  a focused aggregate-state and multi-buffer ABI contract covering zeroization,
  atomic publication, output-length semantics, and provider/internal error
  classification. This does not block the core-only first worker. Generic
  validators, synthesized ABI framing, handles, receiver-readiness carrier
  expansion, and ordinary/release enablement remain rejected.
- The first core-only implementation worker closes the exact append-only
  181-row registry, implements the exact 72-byte `BootstrapPreludeSeedCore`,
  and reproduces its exact 100-byte typed ObjectDigestFrame and accepted P0
  SHA-384 digest. Manager gates pass with 29 core and 8 unchanged FFI tests,
  locked check/release build, formatting, Clippy with warnings denied, symbol
  inspection, and diff hygiene.
- Initial adversarial review returned `REVISE` for parsing the digest-frame
  body's independent `DigestPurpose` through `ObjectType`. A focused repair
  restores the namespace boundary and adds detached prefix/purpose negatives.
  Independent re-review returned final `SHIP`; the finding is handled and no
  first-worker finding remains pending or rejected. The FFI source remains
  byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
- The second core-only implementation worker adds exact 420-byte
  `RequestAttemptBindingCore` parsing/canonical re-encoding and its exact
  448-byte typed ObjectDigestFrame/SHA-384. It reproduces accepted digest
  `8b3fc202d5b4827de32ea97cd272a8677e0110359c4f1a3431858579fb5ebeed1efbbd525191d6b3c0d56eed0afb49cd`.
- The two equal-valued request registries remain independent Rust types, all
  child IDs/nonces/digests remain type-separated, and ObjectType versus
  DigestPurpose are independently parsed and validated. Manager gates pass
  with 40 core and 8 unchanged FFI tests, locked check/release build,
  formatting, Clippy with warnings denied, and diff hygiene.
- Independent adversarial review returned final `SHIP` with no actionable
  findings. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no qualification dependency, export, provider/state work, ordinary path, or
  receiver-readiness expansion was introduced.
- The third core-only implementation worker adds exact 224-byte
  `ReplyAttemptBindingCore` parsing/canonical re-encoding and its exact
  252-byte typed ObjectDigestFrame/SHA-384. It reproduces accepted digest
  `08fab94502ac75b0a57cb0961b1015a3e18014a82373ee9a8e5b15c61d2380b9f1263a8f8fc4525994ac076a138e455d`.
- The request-attempt digest reuses the reviewed
  `RequestAttemptBindingDigest`; reply intent, payload, responder prelude, and
  responder contribution remain independent typed domains. ObjectType and
  DigestPurpose remain independently parsed and validated. Manager gates pass
  with 50 core and 8 unchanged FFI tests, locked check/release build,
  formatting, warning-free Clippy, and diff hygiene.
- Independent adversarial review returned final `SHIP` with no actionable
  findings. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no prohibited path or pending slice finding remains.
- The fourth core-only implementation worker adds exact 1328-byte
  `BootstrapReplyPublicKeyCommitmentCore` parsing/canonical re-encoding and its
  exact 1356-byte typed ObjectDigestFrame/SHA-384. It reproduces accepted
  digest
  `56bcac631bc04bf8d51f3b458f0da153557e1853b4cadc71fb8d381ca6234444a2bc8509f9b84b7818d0e00abde2ddbe`.
- Invitation-attempt replay ID, bootstrap-reply key ID, fixed generation,
  public-key bytes, and key nonce remain typed domains. Generation is exactly
  `1`; both `0` and `2` reject. The exact-width 1216-byte
  `XWingPublicKeyBytes` carrier deliberately proves only codec width and byte
  preservation; mathematical X25519/ML-KEM validation remains a later provider
  gate and is not claimed here.
- Manager and independent gates pass with 60 core and 8 unchanged FFI tests,
  locked check/release build, formatting, warning-free Clippy, exact retained
  core-byte comparison, and diff hygiene. Independent adversarial review
  returned final `SHIP` with no findings. FFI remains byte-for-byte unchanged
  at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, secret state, qualification dependency, ordinary/release path,
  or receiver-readiness expansion was introduced.
- The fifth core-only implementation worker adds variable-length
  `ChatTextPayloadCommitmentCore` parsing/canonical re-encoding and its dynamic
  typed ObjectDigestFrame/SHA-384. The accepted vector is exactly 51 core
  bytes, 79 frame bytes, and digest
  `3003c85098bbabd6586504dbe832c94e2243f788416ebfeed7660a5c0853b233d609d2ea26ee7c8df31854e20aa7028c`.
- The core binds exactly `ContentSchema::ChatTextV1`, a typed nonzero
  `LogicalPayloadId`, an exact big-endian `u32` byte length, and `1..=16384`
  unpadded valid UTF-8 octets. Constructor and parser reject empty/oversized
  payloads, invalid UTF-8, length mismatch, padding/trailing bytes, wrong
  tuple/schema, and zero IDs before copying untrusted payload bytes.
- Initial independent review returned `REVISE` because typed registry parsing
  alone could accept a future assigned content-schema arm. The focused repair
  now independently requires exactly `ChatTextV1` and returns a deliberate
  expected/actual schema error for any future assigned arm. Final independent
  re-review returned `SHIP`; the finding is handled and none remain pending or
  rejected.
- Manager gates pass with 73 core and 8 unchanged FFI tests, locked
  check/release build, formatting, warning-free Clippy, exact retained
  core/frame/digest comparison, and diff hygiene. FFI remains byte-for-byte
  unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no encryption, padding, provider/state, qualification dependency,
  ordinary/release path, or receiver-readiness expansion was introduced.
- The sixth core-only implementation worker adds exact branch-bound
  `PublicKeyMaterialCommitmentCore` parsing/canonical re-encoding and its exact
  typed ObjectDigestFrame/SHA-384 for both assigned material kinds. X-Wing
  material is exactly 1,216 octets with a typed logical key ID; hybrid-signing
  material is exactly 1,988 octets with a distinct typed logical keyset ID.
  Both branches bind fixed generation `1` and their exact `u32` length.
- The accepted X-Wing branch is exactly 1,270 core bytes and 1,298 frame bytes
  with digest
  `6c044059c78acda113837caa6ed754a2d13516a00c2ea8e409b43d82504b5c90dc66e0765ff263def206bbc1cb471781`.
  The accepted hybrid-signing branch is exactly 2,042 core bytes and 2,070
  frame bytes with digest
  `6c0c6b59fe0bf67f4ed7271bb57b88c96f3a6b47d438fd348162cc71c1ecbb686b086c6a99cf0f967e5790622de68161`.
- Exact-width material carriers deliberately prove only codec width and byte
  preservation; component tags and mathematical provider validity remain a
  later gate. Independent adversarial review returned final `SHIP` with no
  actionable, pending, or rejected findings. Manager gates pass with 84 core
  and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, exact retained core/frame/digest comparison, and diff
  hygiene. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature, state, qualification
  dependency, ordinary/release path, or receiver-readiness expansion was
  introduced.
- The seventh core-only implementation worker adds exact 1,320-byte
  `RequestSealTargetCore` parsing/canonical re-encoding and its exact
  1,348-byte typed ObjectDigestFrame/SHA-384. The core intentionally has no
  embedded construction tuple; its frame binds the exact approved profile
  tuple, object/schema, digest purpose, body length, and core length.
- Distinct typed request-target ID, request-seal-key ID, fixed key generation
  `1`, exact-width 1,216-byte X-Wing public key, and nonzero target nonce
  domains reproduce accepted digest
  `68ba4105816b6e58221da104b24046a87c101ed097c16432ef032f9cc6ba07631200363d5bade10d286140ea1abea092`.
  The public-key carrier remains width-only and makes no provider-validity
  claim.
- Manager and independent gates pass with 93 core and 8 unchanged FFI tests,
  locked check/release build, formatting, warning-free Clippy, exact retained
  core/frame/digest comparison, and diff hygiene. Independent adversarial
  review returned final `SHIP` with no actionable, pending, or rejected
  findings. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature, state, qualification
  dependency, ordinary/release path, or receiver-readiness expansion was
  introduced.
- The eighth core-only implementation worker adds exact 2,190-byte
  `AuthenticatedInvitationCapabilityCore` parsing/canonical re-encoding and
  its exact 2,218-byte typed ObjectDigestFrame/SHA-384. The core intentionally
  has no embedded construction tuple.
- Distinct typed environment ID, capability ID, `RequestSealTargetCore`
  digest, invitation-auth keyset ID, fixed generation `1`, exact-width
  1,988-byte hybrid-signing public-key bytes, issued/expiry timestamps, exact
  `SINGLE_ACTIVE_ATTEMPT` policy, and capability nonce reproduce accepted
  digest
  `54fc7a3967d1aa006ed0876daa2d781e5d62dc818562dc434e5bec4f3d9c088efa242b9a09da6e0ba57e1dbdf30a639e`.
  The timestamp interval is strictly `issued_at < expires_at`; the public-key
  carrier remains width-only and makes no provider-validity claim.
- Manager and independent gates pass with 105 core and 8 unchanged FFI tests,
  locked check/release build, formatting, warning-free Clippy, exact retained
  core/frame/digest comparison, and diff hygiene. Independent adversarial
  review returned final `SHIP` with no actionable, pending, or rejected
  findings. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, state,
  qualification dependency, ordinary/release path, or receiver-readiness
  expansion was introduced.
- The ninth core-only implementation worker adds exact 2,898-byte
  `V2BootstrapInvitationCore` parsing/canonical re-encoding and its exact
  2,926-byte typed ObjectDigestFrame/SHA-384. The core intentionally has no
  embedded construction tuple.
- Typed invitation nonce, invitation-attempt replay ID, capability digest,
  exact embedded prelude-seed and bootstrap-reply-key-commitment cores plus
  their recomputed typed digests, and the exact initiator bootstrap-control
  receive-key commitment reproduce accepted digest
  `7fd851fec3e6fb8e97984ed3d1f34763214e25f125b7af2ca142198b758e9fdbdb89a0d375b63a44141eaa3bebb3def9`.
  The control key binds exactly initiator role, typed key ID, generation `1`,
  1,216 width-preserved X-Wing public-key octets, and a nonzero key nonce.
  Provider/component/mathematical key validity remains deferred.
- Manager and independent gates pass with 105 existing core unit tests, 8
  focused invitation integration tests, and 8 unchanged FFI tests, plus
  locked check/release build, formatting, warning-free Clippy, exact retained
  core/frame/digest comparison, and diff hygiene. Independent adversarial
  review returned final `SHIP` with no actionable, pending, or rejected
  findings. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, state,
  qualification dependency, ordinary/release path, or receiver-readiness
  expansion was introduced.
- The tenth core-only implementation worker adds exact 190-byte
  `SealedInvitationHeaderCore` parsing/canonical re-encoding and its exact
  218-byte typed ObjectDigestFrame/SHA-384.
- The approved construction tuple, typed invitation-attempt and request-target
  IDs, typed capability and request-seal-target digests, distinct client-
  created and capability-expiry timestamps with strict ordering, exact
  plaintext length `2,898`, and exact smallest-fitting
  `PayloadBucket::Bytes4096` reproduce accepted digest
  `276c65eea76c574ac50115f4cbb311c9e1ff85ec56ad53291ae54b08be28803cb6bfe29a3157473985b17e8f2d18105a`.
- Manager and independent gates pass with 105 existing core unit tests, 9
  focused sealed-header integration tests, 8 retained invitation integration
  tests, and 8 unchanged FFI tests, plus locked check/release build,
  formatting, warning-free Clippy, exact retained core/frame/digest
  comparison, and diff hygiene. Independent adversarial review returned final
  `SHIP` with no actionable, pending, or rejected findings. FFI remains byte-
  for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, state,
  qualification dependency, ordinary/release path, or receiver-readiness
  expansion was introduced. The separate secret-bearing ABI/state gate remains
  pending outside this slice.
- The eleventh core-only implementation worker adds exact 222-byte
  `BootstrapReplyHeaderCore` parsing/canonical re-encoding and its exact
  250-byte typed ObjectDigestFrame/SHA-384.
- The approved construction tuple, typed invitation-attempt ID, typed request-
  and reply-attempt-binding digests, typed reply-intent and bootstrap-reply-key
  IDs, fixed key generation `1`, unrestricted typed reply-deadline `u64`, exact
  plaintext length `9,622`, and exact smallest-fitting
  `PayloadBucket::Bytes16384` reproduce accepted digest
  `2b55be6b80dfb379cbd27d0dc9a35d14fa87b7afec7a1700140473c3442de0f781a1368a15b491c7667a52e92da5eaa2`.
- Manager and independent gates pass with 105 existing core unit tests, 9
  focused reply-header integration tests, 17 retained core integration tests,
  and 8 unchanged FFI tests, plus locked check/release build, formatting,
  warning-free Clippy, exact retained core/frame/digest comparison, and diff
  hygiene. Independent adversarial review returned final `SHIP` with no
  actionable, pending, or rejected findings. FFI remains byte-for-byte
  unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  `BootstrapReplyPayloadCore`, providers, private keys, RNG, HPKE/signature
  operations, state, qualification dependencies, ordinary/release paths, and
  receiver-readiness expansion remain untouched. The separate secret-bearing
  ABI/state gate remains pending outside this slice.
- The twelfth core-only implementation worker adds exact 5,482-byte
  `ResponderContributionCommitmentSeedCore` parsing/canonical re-encoding and
  its exact 5,510-byte typed ObjectDigestFrame/SHA-384.
- The approved construction tuple; distinct typed responder role nonce,
  contribution ID/nonce, outgoing sender-control keyset, incoming
  relationship-direction context, incoming receive-control keyset, and
  responder bootstrap-control receive-key commitment; fixed generation `1`;
  and exact responder phase role reproduce accepted digest
  `5cfeb4d2dbc51f06d0c507456ef4c40068181bdab66b2a773c6e23c4f68c2cba3bfd24543173048c2ee479f4ba44ad4b`.
  The two 1,988-byte hybrid-signing carriers and one 1,216-byte X-Wing carrier
  remain width-only and make no component or mathematical provider-validity
  claim.
- Manager and independent gates pass with 105 core unit tests, 6 focused
  responder-contribution integration tests, 26 retained core integration
  tests, and 8 unchanged FFI tests, plus locked check/release build,
  formatting, warning-free Clippy, exact retained core/frame/digest
  comparison, and diff hygiene. Independent adversarial review returned final
  `SHIP` with no actionable, pending, or rejected findings. FFI remains byte-
  for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, state, payload,
  qualification dependency, ordinary/release path, or receiver-readiness
  expansion was introduced. The separate secret-bearing ABI/state gate remains
  pending outside this slice.
- The thirteenth core-only implementation worker adds exact 168-byte
  `BootstrapPreludeCore` parsing/canonical re-encoding and its exact 196-byte
  typed ObjectDigestFrame/SHA-384 for both accepted P0 and P1 instances.
- The exact reviewed 72-byte `BootstrapPreludeSeedCore` parser remains the
  first child; distinct typed request- and reply-attempt-binding digests remain
  fixed at their assigned offsets and cannot collapse their Rust namespaces.
  Accepted P0/P1 digests reproduce
  `d7172d34b1aeb68286cf78a3f6e01f238e96fbdd347d5bfb22a7c86c8fc8f8836021abf03881d4cfc686cc98114bee42`
  and
  `bd7b31c4b1aaaab31d65e4b80de600f9bef418a8cf7f83ae728c6c67c27d20204f626957a10202129b85e8c5eee6c659`.
- Manager and independent gates pass with 105 core unit tests, 9 focused
  bootstrap-prelude integration tests, 32 retained core integration tests, and
  8 unchanged FFI tests, plus locked check/release build, formatting,
  warning-free Clippy, independent exact P0/P1 retained-vector comparison, and
  diff hygiene. Independent adversarial review returned final `SHIP` with no
  actionable, pending, or rejected findings. FFI remains byte-for-byte
  unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, state, payload,
  qualification dependency, ordinary/release path, or receiver-readiness
  expansion was introduced. The separate secret-bearing ABI/state gate remains
  pending outside this slice.
- The fourteenth core-only implementation worker adds exact 300-byte
  `BootstrapInstanceCore` parsing/canonical re-encoding and its exact 328-byte
  typed ObjectDigestFrame/SHA-384.
- The approved construction tuple, typed bootstrap-instance ID, exact
  exhaustive `{INITIATOR, RESPONDER}` phase-role pair, role nonces, typed P0/P1
  `BootstrapPreludeCore` digests, and distinct request/reply attempt-binding
  digests reproduce accepted SHA-384
  `fd3d033023bbb3490d9dda5a7be28f132c3db5f5f1070de4b654a887dc0515912ad27df9f855288b6e1e60c101f9467c`.
  P0 owns the strict lower unsigned
  `role_nonce[32] || bootstrap_prelude_core_content_digest[48]` tuple; equal
  tuples, nonces, or prelude digests reject.
- Initial independent review returned `REVISE` for enforcing exhaustive phase
  roles only through current registry cardinality. A focused repair now uses a
  wildcard-free exact-pair match, making future `PhaseRole` widening a
  compiler-visible review point. Final re-review returned `SHIP`; the finding
  is handled and no actionable, pending, or rejected finding remains.
- Manager and independent gates pass with 105 core unit tests, 11 focused
  bootstrap-instance integration tests, 41 retained core integration tests,
  and 8 unchanged FFI tests, plus locked check/release build, formatting,
  warning-free Clippy, independent exact 300/328/48-byte retained-vector
  replay, and diff hygiene. FFI remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, authenticated
  wrapper, state, payload, qualification dependency, ordinary/release path, or
  receiver-readiness expansion was introduced. The separate secret-bearing
  ABI/state gate remains pending outside this slice.

- Slice 19 is an independently reviewed candidate. It adds only a
  crate-private strict Ed25519 acceptance primitive pinned to
  `ed25519-dalek 3.0.0`, plus a self-contained 47-case Rust/CIRCL `v1.6.1`
  parity oracle at SHA-384
  `86e4019723ffd58b6c12e52895ce05b523eb6b9660cdc00ffe3297892fbe832885f35b27c870c1ab090f97f3815bf45d`.
  Exact archive/source/license/feature provenance verifies at SHA-384
  `0a1eca9e54c3c563e5b7448b71f4944ab6b3b12c1b1a3c0d4b6bddb8a72e3a41b2800d8b7e7ef871d149b6609a4412cd`.
  All 107 core unit, 87 core integration, and 8 unchanged FFI tests pass;
  locked/offline check/release, formatting, Clippy, Go test/vet,
  macOS/arm64, Android/arm64, exact v4-positive replay, empty export census,
  and prohibited-path hygiene pass. Independent review found no code or oracle
  defect; its single provenance finding is handled.
- The Windows gate is now routed through a separately scoped
  `mcp-app-inspector` project added at inspector checkpoint `8b87c09`, rather
  than through a human-relayed terminal transcript. Its only configured
  surfaces are the fixed oracle SHA-384 check, locked Windows dependency fetch,
  and exact locked/offline release build for
  `sigrelay-v2dev-application-suite-core`; it exposes no app, artifact,
  evidence-recording, caller-supplied command/path/argument/environment, or
  shell surface. Active run `M8-023-S19-WIN-001` is staged against sigRelay base
  `8719dc0` plus the reviewed Slice 19 candidate. The hypothesis is
  only that the exact candidate compiles for `x86_64-pc-windows-msvc`; expected
  duration is at most 30 minutes, current rung is the static cross-platform
  build gate, and record/verify/evidence/ordinary-runtime mutations remain
  locked. The project-scoped inspector run passed on the synced Windows host:
  oracle run `2026-08-01T19-30-24-119Z-11c26e3d-5b50-48ad-9763-3dfd8a6a9b2f`
  reproduced accepted SHA-384
  `86e4019723ffd58b6c12e52895ce05b523eb6b9660cdc00ffe3297892fbe832885f35b27c870c1ab090f97f3815bf45d`;
  locked dependency-fetch run
  `2026-08-01T19-30-41-943Z-7bf0884c-49ee-44c0-b536-e8d2fc44e9b3`
  succeeded; and exact locked/offline release-build run
  `2026-08-01T19-30-53-179Z-cece5e9d-bcec-4356-8503-63bec190df2d`
  compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 6.94 seconds. Run
  `M8-023-S19-WIN-001` is therefore closed with no terminal failure and no
  production, harness, or environment classification. No evidence, record,
  verify, ordinary-runtime, or release-path mutation occurred.
- The fifteenth core-only implementation worker adds exact 4,390-byte
  `ContributionCore` parsing/canonical re-encoding and exact 4,418-byte typed
  ObjectDigestFrame/SHA-384 support for both accepted P0 and P1 instances.
- Each instance preserves the approved construction tuple, typed
  bootstrap-instance ID, ordered P0/P1 prelude digests, exact transcript role,
  typed contribution ID/nonce, distinct request/reply bindings, and the
  role-derived outgoing/incoming direction and keyset commitments. A
  wildcard-free exhaustive match accepts only
  `P0/P0ToP1Relationship/P1ToP0Relationship` and
  `P1/P1ToP0Relationship/P0ToP1Relationship`, so registry widening is a
  compiler-visible review point. Both generations remain fixed to `1`; the
  two 1,988-byte public-key carriers remain width-only.
- The accepted P0/P1 frames reproduce SHA-384
  `08977ef4cc64b706a026679dc2355da39b672dd6823989b62c4560626007fa0478e9f6cc6352d51bd528d6441cd63c8a`
  and
  `a81ed286182faea990f2ee839d69a0b36626468cb64530949de66f9e6d927c5aa43f05f25e710bea9ef4d5ae2569ca1c`.
- Manager and independent gates pass with 105 core unit tests, 11 focused
  contribution integration tests, 52 retained core integration tests, and 8
  unchanged FFI tests, plus locked check/release build, formatting,
  warning-free Clippy, independent exact P0/P1 retained-vector replay, and
  diff hygiene. Independent adversarial review returned final `SHIP` with no
  actionable, pending, or rejected findings. FFI remains byte-for-byte
  unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  no provider, private key, RNG, HPKE/signature operation, authenticated
  wrapper, state, payload, qualification dependency, ordinary/release path, or
  receiver-readiness expansion was introduced. The separate secret-bearing
  ABI/state gate remains pending outside this slice.

## 2026-08-01 Slice 20 owner decision

- The project owner accepted the reviewed smallest atomic hybrid-public-material slice
  and explicitly authorized its required independent review agent.
- Slice 20 adds one crate-private atomic 1,988-byte hybrid public-key type with
  fixed Ed25519 component tag `0x0001`, fixed ML-DSA-65 component tag `0x0002`,
  the existing Slice 19 strict Ed25519 parser, and exact `ml-dsa = 0.1.1` with
  only `alloc` and `zeroize` features.
- Parsing must reject zero ML-DSA-65 material, while documentation and tests
  must not claim that an exact-width ML-DSA decode proves mathematical public-
  key validity. The accepted invitation positive-control SHA-384 is
  `6da0610d…d6adcfd2`; the implementation must validate any correctly encoded
  atomic keyset rather than hard-code that positive key.
- Component getters, hybrid verification, signing, private keys, RNG, provider
  contexts, authenticated wrappers, state, ABI/FFI expansion, qualification
  mutation, ordinary/release exposure, and receiver-readiness expansion remain
  locked behind later reviewed slices.
- Rejected for this slice: combining provider verification with parsing,
  exposing either component publicly, or validating the two components as
  separately consumable values. The keyset remains indivisible and crate-
  private.

## 2026-08-01 Slice 20 candidate and Windows run ledger

- The bounded implementation candidate is based on synchronized sigRelay
  commit `88e5141` and is exactly bound by private-provider-seams provenance
  SHA-384
  `bb66e44813a25bff9f753f0acfd533712ed91e46bb17eac78692cd5fef5f5e660dbe5014c056ba3636f3c490c7ae4c3b`.
  It remains uncommitted pending the final Windows/x64 gate.
- The candidate adds only the crate-private atomic 1,988-byte
  `HybridSigningPublicKey`, exact `ml-dsa = 0.1.1` dependency closure, focused
  tests, and the mechanically extended provenance closure. Independent
  adversarial review returned final `SHIP` with zero pending, handled, or
  rejected findings and one non-blocking observation: exact-width ML-DSA decode
  remains structural rather than mathematical public-key validation, as the
  implementation and tests explicitly state.
- Manager gates pass with 113 core unit tests, 87 core integration tests, 8
  unchanged FFI tests, locked/offline check and release build, formatting,
  warning-free Clippy, provenance verification, offline CIRCL test/vet,
  macOS/arm64 release build, and Android/arm64 release build. The first Android
  attempt used the Homebrew Rust toolchain and failed before product compilation
  because its target standard library was unavailable; rerunning through the
  installed rustup stable toolchain reached the candidate and passed. This is
  classified as an environment prerequisite, not product or harness evidence.
- Active run `M8-023-S20-WIN-001` uses inspector checkpoint `4c02d48` and
  separately scoped project `sigrelay-m8-023-slice20-windows-x64`. Windows sync
  is pending operator confirmation. The fixed test target
  `m8-023-slice20-provenance-sha384` can prove the exact candidate reached the
  host; the fixed build targets perform only locked dependency fetch and the
  exact locked/offline release build of
  `sigrelay-v2dev-application-suite-core` for `x86_64-pc-windows-msvc`.
- Expected duration is at most 30 minutes. The only hypothesis is whether the
  exact reviewed ML-DSA dependency candidate compiles for Windows/x64. This is
  the static cross-platform build rung and can add Windows-specific compile
  evidence not produced by the local macOS/Android gates. App launch, artifact,
  evidence record/verify, qualification mutation, caller-supplied command/path/
  argument/environment, shell, provider operations, ABI, state, ordinary
  runtime, and release integration remain locked.
- Windows reproduced the exact provenance root in inspector test run
  `2026-08-01T20-15-44-771Z-11ed8aa7-4d27-49cc-a842-356f03ec6045`;
  locked dependency-fetch run
  `2026-08-01T20-16-19-000Z-0a481c81-9cc5-44f8-a972-95f82a6db3f3`
  succeeded; and exact locked/offline release-build run
  `2026-08-01T20-16-54-461Z-086ba1a0-c515-4657-9378-21f34000009b`
  compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 5.43 seconds.
- Run `M8-023-S20-WIN-001` is closed with no terminal failure and no
  production, harness, or environment classification. No app, artifact,
  evidence, qualification, record/verify, provider, ABI/state, ordinary-
  runtime, or release-integration mutation occurred. Slice 20 is therefore
  final `SHIP` with zero pending or rejected findings.

## 2026-08-01 accepted Slice 21 atomic strict-hybrid verification boundary

- Three independent read-only provider, protocol-composition, and conformance
  reviews were reconciled at clean synchronized commit `839d624`. The accepted
  owner contract is recorded in
  `project/handoffs/m8-023-atomic-strict-hybrid-verification-contract-2026-08-01.md`.
- The accepted boundary adds one crate-private atomic verifier over one
  `HybridSigningPublicKey`, one exact caller-selected 152-byte SRBE signature
  TBS, and one complete `HybridSignatureSet`. Pure strict Ed25519 and pure
  empty-context FIPS 204 ML-DSA-65 must verify the identical bytes in strict
  `AND`, with one aggregate `Rejected` result and no component API.
- A newly identified ML-DSA assurance gap is handled by requiring a dedicated
  SHA-384-pinned Rust/CIRCL parity oracle inside the same atomic slice. The
  oracle must exercise malformed ML-DSA encodings and pure/empty-context versus
  internal/non-empty-context separation through the exact helper used by the
  hybrid verifier; it does not create a separately callable ML-only runtime
  seam.
- The project owner explicitly accepted this exact Slice 21 contract and authorized its
  required independent adversarial review on 2026-08-01. Implementation may
  now begin inside the recorded boundary. No Slice 21 implementation,
  dependency, qualification, ABI/state, ordinary-runtime, or release-path
  change existed at acceptance time.

## 2026-08-01 Slice 21 portable implementation candidate checkpoint

- The bounded, uncommitted candidate is based on synchronized sigRelay commit
  `5e1eed7da93182f9768216cb5e2c885e6d504da6`. It adds only the accepted
  crate-private atomic strict-hybrid verifier, one module-private pure
  empty-context ML-DSA-65 helper, focused tests, the shared Rust/CIRCL oracle,
  two retained atomic controls, and the mechanically extended existing
  private-provider provenance closure.
- `HybridSigningPublicKey::verify_signature_tbs` consumes one indivisible
  1,988-byte atomic keyset, one complete 3,377-byte `HybridSignatureSet`, and
  one exact 152-byte TBS. It computes strict Ed25519 and pure FIPS 204
  ML-DSA-65 results over the identical TBS bytes, fixes ML-DSA context to
  empty, requires exact ML-DSA signature decode/re-encode equality, aggregates
  with strict `AND`, and exposes only crate-private
  `HybridAuthenticationFailure::Rejected`. No component getter, component
  result, caller-selected provider mode/context, or separately callable ML
  runtime seam was added.
- The self-contained ordered 28-case ML-DSA-65 oracle is pinned at SHA-384
  `c523f9e0d1d1e2e523248912628e4ef5fe23b390f70fbf25d8346fce60eb77512e8ce03997e4e464169377f3c1f0a826`.
  Rust and pinned CIRCL `v1.6.1` agree on all cases, including retained v4
  positives, randomized pure signatures, exact non-empty-context acceptance
  paired with empty-context rejection of the same tuple, an
  official NIST ACVP `Verify_internal`-valid/pure-path-rejected case, exact
  width failures, key/message mutations, `c_tilde`, `z`, hint index/cut/
  padding mutations, the `z` norm boundary, and zero material. The retained
  NIST case is bound to ACVP-Server revision
  `2972def23bf9f3680c2c531561ed9bdd0f1086ad`, ML-DSA-65 internal tgId `10` /
  tcId `136`, plus exact SHA-256 pins for all four upstream prompt/expected
  source files; no qualification package is read at runtime.
- Exact 5,517-byte invitation and contribution hybrid controls are pinned at
  SHA-384
  `2f3447aa6179746c0a4ddde6a21eddc5af66684d79119eedc5e20461591727460070552727b8c44ad3418bac032aa3d5`
  and
  `3a74dfcf1ba15c40a968ce2c569bfe7e2641e5c9a912c779dea80a9016a758f4a20b110a2b0cacef2cdd8f01e39a8740`.
  The invitation control independently reproduces accepted public-key, TBS,
  and signature-set SHA-384 values `6da0610d…d6adcfd2`,
  `055f488f…a3e5e35`, and `1f547df5…bc319ffb`.
- Portable manager-side gates pass with 121 core unit tests, 87 retained core
  integration tests, and 8 unchanged FFI tests; locked/offline all-target
  check, warning-free Clippy, locked/offline workspace release build,
  formatting, offline Go test/vet, provenance verification, macOS/arm64
  release build, Android/arm64 release build, exact accepted controls, and
  prohibited-path diff hygiene all pass. The final provenance root is
  SHA-384
  `e51a5e0d9407b5d376b948003af05423877fdf4379467268667c63c0973fc320ef8d6c104eb2089bf8be3d3554727daf`.
- One intermediate Clippy run rejected a test-only complex tuple return; a
  local test-only type alias handled that finding and the warning-free rerun
  passed. The first Android attempt used the Homebrew `rustc` despite a rustup
  `cargo` path and failed before candidate compilation because the target
  standard library was unavailable to that compiler; the explicit rustup
  `RUSTC` rerun reached the candidate and passed. These are handled tooling/
  environment findings, not product failures.
- The FFI source remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release dylib export census remains empty. No qualification,
  historical evidence, ABI/state, signing/private-key/RNG, HPKE, authenticated
  wrapper, ordinary-runtime, release-integration, or receiver-readiness path
  changed.
- Initial independent adversarial review returned `REVISE` with three focused
  blockers, all handled in the candidate: (1) both the Rust and CIRCL test-only
  adapters now prove that the exact shared `nonempty-context` tuple accepts
  with context hex
  `73696772656c61792d736c69636532312d6e6f6e656d7074792d636f6e74657874`
  while the exact runtime empty-context helper rejects it; (2) accepted hint
  cuts `[9, 14, 20, 23, 31, 35]` now derive the actual last used hint-index
  mutation at signature offset `3282`, while the separate unused-padding
  negative mutates offset `3283`; and (3) aggregate tests now independently
  substitute only the second keyset's Ed25519 signature component and only its
  ML-DSA-65 signature component, with both complete proofs rejecting. The
  provenance closure validates and records the exact context and hint-layout
  semantics rather than relying on labels alone. Focused and full gates,
  including macOS/arm64 and Android/arm64 release builds, were rerun after the
  repair and pass. One combined validation command initially invoked Go from
  the workspace root and failed module discovery; the exact offline Go gates
  passed from the pinned comparator module. The first repaired provenance run
  used `zip(strict=True)`, unsupported by the installed Python; explicit width
  validation plus portable `zip` replaced it and record/verify passed. Neither
  invocation reached or failed candidate behavior. No finding was rejected or
  deferred.
- Final independent adversarial re-review returned `SHIP` with zero pending or
  rejected findings. It independently verified the three repairs, exact NIST
  ACVP source pins, 28-case Rust/CIRCL semantics, provenance root, strict-AND
  runtime boundary, locked surfaces, and unchanged public/FFI/release exposure.
- Active Windows run `M8-023-S21-WIN-001` is staged against synchronized
  sigRelay baseline `5e1eed7da93182f9768216cb5e2c885e6d504da6` plus this final reviewed,
  uncommitted Slice 21 candidate. The separately scoped inspector project
  `sigrelay-m8-023-slice21-windows-x64` is retained at clean local inspector
  commit `0d40b93` and is awaiting Syncthing delivery to Windows.
- The fixed `app.test` target can prove exact provenance bytes reached the
  host. The two fixed `app.build` targets perform only locked Windows/x64
  dependency fetch and the exact locked/offline release build of
  `sigrelay-v2dev-application-suite-core`. Expected duration is at most 30
  minutes. The sole hypothesis is whether the exact reviewed candidate compiles
  for `x86_64-pc-windows-msvc`; this is the final static cross-platform build
  rung and can add Windows-specific compile evidence unavailable locally.
- App launch, artifact access/export, evidence record/verify, qualification
  mutation, caller-selected command/path/argument/environment, shell, ABI,
  state, signing/private-key/RNG, HPKE, authenticated wrapper, ordinary-runtime,
  release-integration, and receiver-readiness surfaces remain locked. Windows/
  x64 is the sole remaining landing gate; the candidate makes no final `SHIP`
  claim until that gate passes.

## 2026-08-02 Slice 21 Windows run ledger and landing closure

- Run `M8-023-S21-WIN-001` used the separately scoped inspector project
  `sigrelay-m8-023-slice21-windows-x64` at clean inspector commit `0d40b93`.
  The bridge exposed only the fixed provenance test and locked fetch/offline
  build targets; app, artifact, evidence record/verify, qualification,
  caller-selected command/path/argument/environment, and shell surfaces stayed
  locked.
- Windows reproduced exact provenance SHA-384
  `e51a5e0d9407b5d376b948003af05423877fdf4379467268667c63c0973fc320ef8d6c104eb2089bf8be3d3554727daf`
  in inspector run
  `2026-08-01T23-15-27-967Z-50a937e9-05bf-44eb-a2bc-5b47af2070dc`.
  This proves the synchronized candidate bytes matched the final reviewed
  closure before compilation.
- Locked Windows/x64 dependency-fetch run
  `2026-08-01T23-16-16-263Z-246bfcc9-87de-47f0-9cf0-8b7afc6a9ae0`
  succeeded. Exact locked/offline release-build run
  `2026-08-01T23-16-26-645Z-1506677e-86be-4bef-88a2-c3fbff251afd`
  then compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 1.69 seconds.
- Run `M8-023-S21-WIN-001` closed without a terminal failure and therefore
  needs no production, harness, or environment classification. No prohibited
  record/verify, qualification, ABI/state, signing/private-key/RNG, HPKE,
  wrapper/authority, ordinary-runtime, release-integration, or receiver-
  readiness mutation occurred.
- Slice 21 is final `SHIP`: all three initial adversarial findings are handled,
  zero findings remain pending or rejected, and local, macOS/arm64,
  Android/arm64, and Windows/x64 gates all pass. The next action after landing
  is a fresh read-only seam review for the smallest next core-only slice; all
  later locked surfaces remain subject to their own reviewed boundaries.

## 2026-08-02 accepted Slice 22 invitation-proof verification boundary

- A three-lane read-only seam review at synchronized Slice 21 commit `b105e49`
  converged on one crate-private, wrapper-local verifier for the exact 3,841-
  byte `InvitationPossessionProof` authenticated object. The accepted contract
  is recorded in
  `project/handoffs/m8-023-invitation-possession-proof-verification-contract-2026-08-02.md`.
- The caller supplies the expected authenticated invitation capability, exact
  signed core, and invitation attempt ID. The verifier recomputes capability
  and expiry binding, the exact invitation-possession TBS, strict Ed25519 **and**
  pure empty-context ML-DSA-65 validity, terminal SHA-384, and canonical
  encoding. Success returns only the typed terminal digest; every failure is
  the aggregate crate-private `Rejected` result.
- The project owner explicitly accepted this Slice 22 contract and authorized its
  independent adversarial review on 2026-08-02. Implementation may begin only
  inside this recorded boundary.
- Authority lookup, issuance/currentness, wall-clock evaluation, replay, parent
  graph, state, signing/private keys/RNG, HPKE, ABI/FFI, wrappers outside this
  core-local proof, qualification mutation, ordinary/release exposure, and
  receiver-readiness expansion remain locked.

## 2026-08-02 Slice 22 portable implementation candidate checkpoint

- The bounded, uncommitted candidate is based on clean synchronized sigRelay
  commit `b105e49`. It adds only the accepted crate-private exact 3,841-byte
  invitation-possession proof verifier, focused tests, and a mechanically
  extended private-provider provenance closure. Success returns only
  `Digest<InvitationPossessionProofTerminalDigest>`; every failure is the
  aggregate crate-private `Rejected` result.
- Verification binds the caller-selected capability, exact 400-byte signed
  core, and attempt ID; recomputes the capability digest and expiry, exact
  152-byte TBS, strict Ed25519 **and** pure empty-context ML-DSA-65 validity,
  terminal SHA-384 over bytes `0..3793`, and canonical byte-identical
  reconstruction. Authority/currentness/clock/replay/graph/state, signing,
  RNG, HPKE, public API, ABI/FFI, application, package, qualification,
  ordinary-runtime, and release exposure remain absent.
- The exact accepted proof is pinned at SHA-384
  `0aa81b74cf2c072e629f826b7f0d0b33cac4f6a1ada15a673f66054bf75c00f58d844decc247515eff1737c88e279edd`.
  The tests cover every truncated length `0..3840`, capability/core/attempt and
  expiry mismatches, TBS mutations, each signature component, cross-proof
  substitutions, prefix/layout, terminal digest, and extension rejection.
- Portable gates pass with 127 core unit tests, 87 retained integration tests,
  and 8 unchanged FFI tests. Locked/offline workspace tests and all-targets
  checks, warning-free Clippy, formatting, locked/offline release build,
  offline Go/CIRCL test and vet, macOS/arm64 release build, Android/arm64
  release build, prohibited-path hygiene, and the empty release-dylib export
  census all pass. The FFI source remains byte-for-byte unchanged at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
- Initial independent adversarial review returned `REVISE` with two findings,
  both handled in the candidate: the typed success marker now explicitly names
  the terminal-digest domain, and provenance now hashes every direct semantic
  dependency while mechanically asserting the exact wrapper prefix, segment
  boundaries, terminal hash, signed-core, signature-set, TBS, capability core,
  atomic public key, and retained-control relations. Final independent
  re-review returned `SHIP` with 2 findings handled, 0 pending, and 0 rejected.
  The final provenance SHA-384 is
  `91afd5c45104d68a553e7ddb8f2676529c5db3b7911c970bb84c54124257692b6c58a28be0d72a0ab68124fabaa8a1fd`.
- One initial Android command selected Homebrew `rustc`, whose installed target
  set lacked the Android standard library; the project rustup toolchain with
  the NDK linker passed without a product change. A manager-side combined gate
  also invoked Go from the Rust workspace root before the exact comparator-
  module rerun passed. Both are handled invocation/environment findings, not
  candidate failures.
- Active Windows run `M8-023-S22-WIN-001` is staged against base `b105e49` plus
  this final reviewed, uncommitted candidate. The separately scoped inspector
  project `sigrelay-m8-023-slice22-windows-x64` is retained at clean local
  inspector commit `b7ad8cb` for Syncthing delivery.
- The inspector exposes only one fixed provenance SHA-384 check, one locked
  Windows/x64 dependency fetch, and the exact locked/offline release build of
  `sigrelay-v2dev-application-suite-core`. It exposes zero apps or artifacts
  and no caller-selected command, path, argument, environment, shell,
  evidence-record/verify, or qualification surface. Windows/x64 is the sole
  remaining landing gate; Slice 22 remains uncommitted until it passes.

## 2026-08-02 Slice 22 Windows run ledger and landing closure

- Run `M8-023-S22-WIN-001` used the separately scoped inspector project
  `sigrelay-m8-023-slice22-windows-x64` at local inspector commit `b7ad8cb`.
  The live bridge exposed only the fixed provenance test and locked fetch/
  offline-build targets; app, artifact, evidence record/verify, qualification,
  caller-selected command/path/argument/environment, and shell surfaces stayed
  locked.
- Windows reproduced exact provenance SHA-384
  `91afd5c45104d68a553e7ddb8f2676529c5db3b7911c970bb84c54124257692b6c58a28be0d72a0ab68124fabaa8a1fd`
  in inspector run
  `2026-08-02T14-14-39-290Z-ae0f99b5-4bed-494a-97da-50c472be3366`.
  This proves that the synchronized Windows candidate matched the final
  reviewed closure before compilation.
- Locked Windows/x64 dependency-fetch run
  `2026-08-02T14-14-48-294Z-486a4a55-efae-45f3-b059-7e25d1c7e6a8`
  succeeded. Exact locked/offline release-build run
  `2026-08-02T14-14-55-450Z-24674c4d-0b5e-469a-9329-1af839fae8c2`
  then compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 2.15 seconds.
- All three runs passed without a product, harness, or environment failure.
  No evidence recording/verification, qualification, ABI/state, signing/
  private-key/RNG, HPKE, authority/currentness/clock/replay/graph, ordinary-
  runtime, release-integration, or receiver-readiness mutation occurred.
- Slice 22 is final `SHIP`: both initial adversarial findings are handled, zero
  findings remain pending or rejected, and portable, macOS/arm64,
  Android/arm64, and Windows/x64 gates all pass. The next action after landing
  is a fresh read-only seam review for the smallest next core-only slice; every
  later locked surface remains subject to its own reviewed boundary.

## 2026-08-02 accepted Slice 23 contribution-proof verification boundary

- Three independent read-only lanes reviewed clean synchronized Slice 22
  commit `699e9e6`. Protocol/dependency and adversarial-security lanes
  recommend one crate-private atomic verifier for the exact 11,208-byte,
  two-proof `ContributionProofBundle`. The implementation/testability lane
  preferred a smaller exact ordered TBS-pair-only prerequisite.
- The manager recommendation is the atomic wrapper. It accepts only a caller-
  preselected exact `ContributionCore`, derives both ordered TBS/key contexts
  internally, verifies strict Ed25519 **and** pure empty-context ML-DSA-65 in
  both indivisible slots, requires the terminal SHA-384 and byte-identical
  canonical reconstruction, and returns only a typed terminal digest. Every
  failure is the same aggregate crate-private `Rejected` result.
- This boundary is already fixed by the accepted v4 assignment and requires no
  new protocol allocation. It is preferred over a standalone TBS-pair slice
  because it yields one useful aggregate result without exposing a per-slot or
  TBS verification oracle. The narrower alternative remains viable if the
  owner prefers a more incremental but non-authenticating prerequisite.
- Authority lookup/selection, issuance/currentness, wall-clock evaluation,
  replay, parent/bootstrap graph validation, state, signing/private keys/RNG,
  HPKE, public API, ABI/FFI, qualification mutation, application/package,
  ordinary/release exposure, and receiver-readiness expansion remain locked.
- The project owner explicitly accepted the atomic-wrapper recommendation and
  authorized implementation plus independent adversarial review on 2026-08-02.
  The exact contract is recorded in
  `project/handoffs/m8-023-contribution-proof-bundle-verification-contract-2026-08-02.md`.
  Implementation may begin only inside that boundary.

## 2026-08-02 Slice 23 portable implementation candidate checkpoint

- The bounded, uncommitted candidate is based on clean synchronized sigRelay
  commit `7767150`. It adds only the accepted crate-private exact 11,208-byte
  `ContributionProofBundle` verifier, seven focused tests, two exact retained
  P0/P1 conformance controls, and a mechanically extended private-provider
  provenance closure. Success returns only
  `Digest<ContributionProofBundleTerminalDigest>`; every failure is the
  aggregate crate-private `Rejected` result.
- Verification first requires exact equality to the independently caller-
  selected `ContributionCore`, then recomputes its typed digest and derives the
  two exact ordered 152-byte TBS/key contexts. Both complete strict Ed25519
  **and** pure empty-context ML-DSA-65 slot outcomes are evaluated before the
  aggregate authentication decision. Terminal SHA-384 over bytes `0..11160`
  and byte-identical canonical reconstruction are mandatory. No constant-time
  claim is made.
- Exact accepted P0/P1 wrapper SHA-384 values are
  `8d3f5ed730fc45804ad5dd6d84177ab3ce36a3ff3c3fda109ec6178374014985df5c012e33b77bbb2bac2815cc6f62b0`
  and
  `c15802e78fe3696356a8b50f0808e32400151d95d8d5ef2283018c5b60fb7a735728fdefcd9f5423ed004ba972af6341`.
  The four ordered TBS controls and both terminal digests replay exactly.
- Portable gates pass with 134 core unit tests, 87 retained integration tests,
  and 8 unchanged FFI tests. Locked/offline all-target check, warning-free
  Clippy, formatting, locked/offline release build, offline Go/CIRCL test and
  vet, exact local/retained control comparison, prohibited-path diff hygiene,
  unchanged FFI SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the empty release-dylib export census all pass. Final provenance SHA-384
  is
  `316276b695fe079126e4832cc53a7430a3029a803124bc658c2566acf6c3fde1028fc0403c6fff8626ba94166e325b03`.
- Independent adversarial review returned final `SHIP` with zero blocking,
  pending, or rejected findings. It independently reran focused and full Rust
  gates, macOS/arm64, provenance, Go/CIRCL, FFI/export, and retained-control
  checks. One optional future test-hardening suggestion does not alter this
  slice's accepted correctness boundary.
- Manager-side Android/arm64 release build passed using the explicit rustup
  compiler and Android NDK API-28 linker. Authority/currentness/clock/replay/
  graph/state, signing/private-key/RNG, HPKE, public API, ABI/FFI,
  application/package, qualification, ordinary/release exposure, and receiver-
  readiness surfaces remain unchanged and locked.
- Active Windows run `M8-023-S23-WIN-001` is staged against base `7767150`
  plus this final reviewed, uncommitted candidate. The separately scoped
  inspector project `sigrelay-m8-023-slice23-windows-x64` is retained at local
  inspector commit `e6581d7` and delivered through the established Syncthing
  share.
- The inspector exposes only one fixed provenance SHA-384 check, one locked
  Windows/x64 dependency fetch, and the exact locked/offline release build of
  `sigrelay-v2dev-application-suite-core`. It exposes zero apps or artifacts
  and no caller-selected command, path, argument, environment, shell,
  evidence-record/verify, or qualification surface. Windows/x64 is the sole
  remaining landing gate; Slice 23 remains uncommitted until it passes.

## 2026-08-02 Slice 23 Windows run ledger and landing closure

- Run `M8-023-S23-WIN-001` used the separately scoped inspector project
  `sigrelay-m8-023-slice23-windows-x64` at local inspector commit `e6581d7`.
  The live bridge exposed only the fixed provenance test and locked fetch/
  offline-build targets; app, artifact, evidence record/verify, qualification,
  caller-selected command/path/argument/environment, and shell surfaces stayed
  locked.
- Windows reproduced exact provenance SHA-384
  `316276b695fe079126e4832cc53a7430a3029a803124bc658c2566acf6c3fde1028fc0403c6fff8626ba94166e325b03`
  in inspector run
  `2026-08-02T18-18-04-465Z-7f66eaf5-1259-482b-b46d-f4b5123c11ff`.
  This proves that the synchronized Windows candidate matched the final
  reviewed closure before compilation.
- Locked Windows/x64 dependency-fetch run
  `2026-08-02T18-18-06-405Z-796c65e1-6e7d-4a9e-815c-c17bb0db1e5d`
  succeeded. Exact locked/offline release-build run
  `2026-08-02T18-18-06-886Z-d7615e75-ac1f-4c84-a1ea-3c999eafa783`
  then compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 1.95 seconds.
- All three runs passed without a product, harness, or environment failure.
  No evidence recording/verification, qualification, ABI/state, signing/
  private-key/RNG, HPKE, authority/currentness/clock/replay/graph, ordinary-
  runtime, release-integration, or receiver-readiness mutation occurred.
- Slice 23 is final `SHIP`: independent adversarial review has zero blocking,
  pending, or rejected findings, and portable, macOS/arm64, Android/arm64, and
  Windows/x64 gates all pass. The next action after landing is a fresh
  read-only seam review for the smallest next core-only slice; every later
  locked surface remains subject to its own reviewed boundary.

## 2026-08-02 accepted Slice 24 bootstrap-reply-payload validation boundary

- Three independent read-only lanes reviewed exact clean synchronized Slice 23
  commit `0f66e5a`. The initial recommendation split was resolved against the
  accepted v4 dependency order: invitation-possession proof is followed by the
  nested reply payload, reply header, and bootstrap-reply HPKE before public-
  material commitments and `BootstrapTranscriptCore`. After focused
  reconsideration, all three lanes recommend the reply payload first.
- The proposed boundary is one crate-private atomic validator for the exact
  9,622-byte retained `BootstrapReplyPayloadCore`. The caller preselects the
  exact responder prelude seed, responder contribution seed, reserved logical-
  message ID, exact 51-byte chat commitment, authenticated capability,
  `InvitationPossessionProofInputCore`, and invitation-attempt ID; input bytes
  never select expected context.
- The validator must require the exact fixed layout: prelude seed `0..72`, its
  recomputed typed digest `72..120`, contribution seed `120..5602`, its
  recomputed typed digest `5602..5650`, reserved logical-message ID
  `5650..5682`, chat commitment `5682..5733`, its recomputed typed digest
  `5733..5781`, and the complete nested 3,841-byte invitation proof
  `5781..9622`.
- It must invoke the existing aggregate invitation-possession verifier over the
  complete nested wrapper, require byte-identical canonical reconstruction,
  construct the exact 9,650-byte typed ObjectDigestFrame for object/purpose
  `0x8009`, and return only
  `Digest<BootstrapReplyPayloadCoreDigest>`. Every length, component, expected-
  context, nested-proof, digest, or canonicality failure collapses to the same
  crate-private `Rejected` result; no parsed payload, child getter, nested-
  proof result, or mismatch oracle may escape.
- Retained controls are exact core SHA-384
  `98a545e3df4d952f36f83ec5fb83dc65edf2a6f2205f224085a05919668d2efd21cb2b01e646cdc5ccda92a1af5d91a1`,
  typed content-digest bytes and digest-frame SHA-384
  `e2b064c6d4bca7581e8e35029e6bb04965c6ef2d00cdc265c01b819e7c0365febb9a43e7fb161238d8c1ba2b9633ccbf`,
  and content-digest-file SHA-384
  `69e561a68e1427a3ede290dd9b111f640b1618b2e4c3769804fd39b6f87badca2520a7945fda4c6500f0fbc995cce2c3`.
- A structural payload codec that leaves the nested proof opaque was reviewed
  and parked because it would create a partial-authentication seam. A caller-
  expected transcript validator remains viable only after this accepted stage-
  6 node and a fresh review of the still-locked bootstrap-reply HPKE boundary.
- Success would prove only exact canonical composition, recomputed child
  digests, validity of the nested invitation proof under caller-selected
  context, and the typed payload digest. It would not prove header/HPKE
  coupling, authority/currentness, seed-to-completed-object projection, graph
  validity, replay status, or state eligibility.
- The project owner explicitly accepted this exact Slice 24 boundary and authorized
  implementation plus independent adversarial review on 2026-08-02. The
  complete accepted contract is recorded in
  `project/handoffs/m8-023-bootstrap-reply-payload-validation-contract-2026-08-02.md`.
- Authority/clock/replay/graph/state, signing/private-key/RNG, HPKE, public Rust
  API, ABI/FFI, application/package, qualification mutation/record/verify,
  ordinary/release exposure, and receiver-readiness expansion remain locked.
  Implementation may proceed only inside this accepted boundary.

## 2026-08-02 Slice 24 portable implementation candidate checkpoint

- The bounded, uncommitted candidate is based on clean synchronized sigRelay
  commit `b7e7f85`. It adds only the accepted crate-private exact 9,622-byte
  `BootstrapReplyPayloadCore` validator, seven focused tests, one exact local
  retained control, and a mechanically extended private-provider provenance
  closure. Success returns only
  `Digest<BootstrapReplyPayloadCoreDigest>`; every failure is the aggregate
  crate-private `Rejected` result.
- The validator binds caller-selected responder prelude and contribution seeds,
  one schema-correct `Id<LogicalMessageId>`, the exact 51-byte chat commitment,
  capability, invitation-proof signed core, and attempt ID. It recomputes all
  three child digests, invokes the complete nested invitation-proof verifier,
  requires byte-identical canonical reconstruction, and constructs the exact
  9,650-byte object-digest frame for object/purpose `0x8009`.
- The accepted retained core is byte-identical locally at SHA-384
  `98a545e3df4d952f36f83ec5fb83dc65edf2a6f2205f224085a05919668d2efd21cb2b01e646cdc5ccda92a1af5d91a1`.
  Exact typed content digest remains
  `e2b064c6d4bca7581e8e35029e6bb04965c6ef2d00cdc265c01b819e7c0365febb9a43e7fb161238d8c1ba2b9633ccbf`.
  Final provenance SHA-384 is
  `d5f7ec23821a3863a8d2c7f5fa441962637883e71ae8a5d0bd8581797bc4dfc31f69e360b3462b9ddf8fac8d2846f3f6`.
- Portable gates pass with 141 core unit tests, 87 retained integration tests,
  and 8 unchanged FFI tests. Formatting, locked/offline all-target check,
  warnings-denied Clippy, locked/offline release build, exact retained controls
  and provenance, offline Go/CIRCL test and vet, macOS/arm64, Android/arm64,
  unchanged FFI SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  empty release export census, and diff hygiene all pass.
- Initial independent adversarial review returned `REVISE` with one blocking
  typed-domain finding: the first candidate invented a reserved-ID subtype
  where the canonical schema assigns `id<LogicalMessageId>`. The implementation
  worker repaired that exact issue; final independent re-review returned
  `SHIP` with 1 handled, 0 pending, and 0 rejected findings.
- Authority/currentness/clock/replay/graph/state, seed-to-completed-object
  projection, signing/private-key/RNG, HPKE, public Rust API, ABI/FFI,
  application/package, qualification mutation/record/verify, ordinary/release
  exposure, and receiver-readiness remain unchanged and locked.

## 2026-08-02 Slice 24 Windows pre-arm record

- Run `M8-023-S24-WIN-001` is staged against synchronized base `b7e7f85` plus
  the final reviewed, uncommitted Slice 24 candidate. The separately scoped
  inspector project `sigrelay-m8-023-slice24-windows-x64` is retained at clean
  local mcp-app-inspector commit `097a531` for Syncthing delivery.
- The fixed targets perform only the exact provenance SHA-384 check, locked
  Windows/x64 dependency fetch, and exact locked/offline release build of
  `sigrelay-v2dev-application-suite-core`. Expected duration is at most 30
  minutes. The sole hypothesis is whether the exact reviewed candidate compiles
  for `x86_64-pc-windows-msvc`; this is the final static cross-platform build
  rung and can add Windows-specific compile evidence unavailable locally.
- App launch, artifact access/export, evidence record/verify, qualification
  mutation, caller-selected command/path/argument/environment, shell, ABI/FFI,
  state, signing/private-key/RNG, HPKE, authority/currentness/clock/replay/graph,
  ordinary-runtime, release-integration, and receiver-readiness surfaces remain
  locked. Windows/x64 is the sole remaining landing gate; the candidate makes
  no final `SHIP` landing claim until it passes.

## 2026-08-02 Slice 24 Windows run ledger and landing closure

- Run `M8-023-S24-WIN-001` used the separately scoped inspector project
  `sigrelay-m8-023-slice24-windows-x64` at clean local inspector commit
  `097a531`. The live bridge exposed only the fixed provenance test and locked
  fetch/offline-build targets; app, artifact, evidence record/verify,
  qualification, caller-selected command/path/argument/environment, and shell
  surfaces stayed locked.
- Windows reproduced exact provenance SHA-384
  `d5f7ec23821a3863a8d2c7f5fa441962637883e71ae8a5d0bd8581797bc4dfc31f69e360b3462b9ddf8fac8d2846f3f6`
  in inspector run
  `2026-08-02T19-40-59-461Z-d9796349-8294-4ec4-99a8-b23457f0c7f7`.
  This proves that the synchronized Windows candidate matched the final
  reviewed closure before compilation.
- Locked Windows/x64 dependency-fetch run
  `2026-08-02T19-41-00-958Z-1f173e41-9d3d-49aa-bf27-789612a374ad`
  succeeded. Exact locked/offline release-build run
  `2026-08-02T19-41-01-884Z-39c1611a-92fe-4f17-9b1f-44e6d32984f8`
  then compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 1.81 seconds.
- All three runs passed without a product, harness, or environment failure.
  No evidence recording/verification, qualification, ABI/state, signing/
  private-key/RNG, HPKE, authority/currentness/clock/replay/graph, ordinary-
  runtime, release-integration, or receiver-readiness mutation occurred.
- Slice 24 is final `SHIP`: independent adversarial review has one handled
  typed-domain finding and zero blocking, pending, or rejected findings;
  portable, macOS/arm64, Android/arm64, and Windows/x64 gates all pass. The
  next action after landing is a fresh read-only seam review for the smallest
  next core-only slice; every later locked surface remains subject to its own
  reviewed boundary.

## 2026-08-02 Slice 24 provenance corrective checkpoint

- The fresh Slice 25 feasibility review found that Slice 24 provenance
  validation used the correct 9,650-byte bootstrap-reply-payload digest frame,
  then reused generic `digest_frame` and `content_digest` names inside the
  contribution-proof loop. Generation therefore emitted the final
  contribution frame and digest under `bootstrap_reply_payload_core`, while
  verification reproduced the same wrong record and remained self-consistent.
- The bounded corrective change is limited to
  `conformance/ed25519_parity/provenance.py` and regenerated
  `conformance/ed25519_parity/PROVENANCE.json`. Payload and contribution
  evidence now use disjoint names, the payload record is built only from
  payload-specific values, and an explicit structural assertion prevents the
  four payload metadata fields from drifting before serialization.
- The repaired record contains digest-frame length `9650`, digest-frame and
  content digest
  `e2b064c6d4bca7581e8e35029e6bb04965c6ef2d00cdc265c01b819e7c0365febb9a43e7fb161238d8c1ba2b9633ccbf`,
  and content-digest-file SHA-384
  `69e561a68e1427a3ede290dd9b111f640b1618b2e4c3769804fd39b6f87badca2520a7945fda4c6500f0fbc995cce2c3`.
  The repaired provenance root is
  `5b92ad7b354303704c6895196762ddbef6f33279e84270fe0cdfc8fdd8afeff4fba9f35f5901a41786f9ea1b52b23c80`.
- Record, verify, Python compilation, and diff hygiene pass. Independent
  adversarial review returned `SHIP`: a copied record restored to the stale
  4,418-byte value is rejected as stale/noncanonical, and both contribution
  proof records remain identical to the landed Slice 24 record. Review status
  is 1 handled, 0 pending, and 0 rejected findings.
- This corrective checkpoint changes evidence metadata only. Runtime Rust,
  qualification artifacts, ABI/FFI, authority/currentness/clock/replay/graph/
  state, signing/private-key/RNG, HPKE, ordinary/release integration, and
  receiver-readiness remain unchanged and locked.

## 2026-08-02 proposed Slice 25 responder semantic-projection boundary

- Three independent read-only lanes reviewed the next dependency seam after
  Slice 24. They agreed transcript-first work and a broad HPKE/provider slice
  are premature, but initially split between provider-free HPKE info/AAD
  construction, receive-only HPKE open/validate, and responder semantic
  projection.
- The manager recommendation is the crate-private, provider-free responder
  seed-to-completed-object projection validator documented in
  `project/handoffs/m8-023-responder-semantic-projection-validation-contract-2026-08-02.md`.
  The accepted v4 contract explicitly requires this projection and states that
  typed child-digest equality alone is insufficient; Slice 24 explicitly left
  it unproved.
- The proposed validator binds caller-selected responder prelude seed and
  completed prelude, responder contribution seed and completed contribution,
  exact bootstrap-instance role map, and exact invitation-proof input. It
  returns only the existing typed proof-input digest and collapses every
  failure to crate-private `Rejected`.
- HPKE context construction and receive-only open remain parked behind this
  prerequisite and their own provider/secret/provenance review. All public,
  ABI/FFI, authority/state/replay, qualification, ordinary/release, and
  receiver-readiness surfaces remain locked.
- The project owner explicitly accepted this exact Slice 25 boundary on 2026-08-02.
  The acceptance authorizes one bounded implementation worker followed by
  manager reconciliation and a separate independent adversarial review. No
  wider HPKE/provider/secrets, authority/state/replay, ABI/FFI, qualification,
  ordinary/release, or receiver-readiness surface is authorized.

## 2026-08-02 Slice 25 candidate review and Windows run ledger

- Acceptance is recorded and pushed at clean synchronized checkpoint
  `fce4656`. One bounded implementation worker added only the crate-private
  provider-free responder semantic-projection validator, private module
  registration, ten exact retained v4 controls, focused tests, and the
  mechanical provenance-v7 extension. The candidate remains uncommitted on
  top of `fce4656` until Windows/x64 passes.
- Initial independent adversarial review returned `REVISE` for one Medium
  test-coverage finding: several mandatory comparisons were masked by combined
  mutations or stale carriers. The implementation worker added independently
  targeted canonical negatives for the direct prelude seed edge, transcript
  role, each direction, request/reply bindings across all four carrier cores,
  and the caller-supplied bootstrap-instance ID. Final re-review is `SHIP` with
  1 handled, 0 pending, 0 rejected, and no advisory findings. Validator logic
  and scope did not change during repair.
- Manager gates pass: 13 focused Slice 25 tests; 154 core unit, 87 retained
  integration, and 8 unchanged FFI tests; formatting; locked/offline all-target
  check; warnings-denied Clippy; locked/offline workspace release; exact
  provenance record/verify; offline Go/CIRCL test and vet; macOS/arm64 and
  Android/arm64 core release builds; unchanged FFI SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  empty release ABI export census; and diff hygiene. Exact candidate provenance
  SHA-384 is
  `30bdae40d2eadfe6dec5d436be6a52f67d5798c64474a52db1d8465a00bb28e78f7652781d429e50b0ea68b10e6425cf`.
- Two manager invocation errors produced no product evidence: the first compact
  gate command started Cargo from the nested Go-module directory, and the first
  Android attempt used Homebrew Rust with rustup's target sysroot. Corrected
  module-local Go commands and the rustup Cargo/Rust toolchain both passed.
- Run `M8-023-S25-WIN-001` is staged against synchronized base `fce4656` plus
  the exact uncommitted candidate above. The separately scoped inspector
  project `sigrelay-m8-023-slice25-windows-x64` is retained at clean local
  inspector commit `226d53c`; its full `npm test`, typecheck, generated-config
  exactness, and diff-hygiene gates pass. Both Syncthing folders report the
  Windows device at 100 percent with zero pending bytes/items.
- Exact live target: one fixed `certutil` SHA-384 check for
  `conformance/ed25519_parity/PROVENANCE.json`, one fixed locked Windows/x64
  dependency fetch, and one fixed locked/offline release build for only
  `sigrelay-v2dev-application-suite-core`. Expected operator lease is about 30
  minutes; expected run time is seconds to a few minutes.
- Hypothesis/new information: the Windows host has the exact reviewed candidate
  and its fixed Rust dependency graph compiles for `x86_64-pc-windows-msvc`.
  This is the final platform acceptance rung after static/portable, macOS, and
  Android gates. App, artifact, evidence record/verify, qualification,
  caller-selected command/path/argument/environment, shell, ABI/state,
  signing/private-key/RNG, HPKE, authority/currentness/clock/replay/graph,
  ordinary/release, and receiver-readiness surfaces remain locked.

## 2026-08-02 Slice 25 Windows run ledger and landing closure

- Run `M8-023-S25-WIN-001` used the separately scoped inspector project
  `sigrelay-m8-023-slice25-windows-x64` at clean local inspector commit
  `226d53c`. The live bridge exposed only the fixed provenance test and locked
  fetch/offline-build targets; app, artifact, evidence record/verify,
  qualification, caller-selected command/path/argument/environment, and shell
  surfaces stayed locked.
- Windows reproduced exact provenance SHA-384
  `30bdae40d2eadfe6dec5d436be6a52f67d5798c64474a52db1d8465a00bb28e78f7652781d429e50b0ea68b10e6425cf`
  in inspector run
  `2026-08-02T21-29-46-241Z-f33cc257-9c0b-4ac1-9f85-b33d2e69f0c1`.
  This proves that the synchronized Windows candidate matched the final
  reviewed closure before compilation.
- Locked Windows/x64 dependency-fetch run
  `2026-08-02T21-30-04-605Z-bcd1b26b-c817-423c-b188-a6445113f92e`
  succeeded. Exact locked/offline release-build run
  `2026-08-02T21-30-39-468Z-eb17e661-d545-4b75-8053-0699eddfed93`
  then compiled `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 1.96 seconds.
- All three runs passed without a product, harness, or environment failure.
  The temporary MCP bearer configuration was removed immediately afterward.
  No evidence recording/verification, qualification, ABI/state, signing/
  private-key/RNG, HPKE, authority/currentness/clock/replay/graph, ordinary-
  runtime, release-integration, or receiver-readiness mutation occurred.
- Slice 25 is final `SHIP`: independent adversarial review has one handled
  test-coverage finding and zero blocking, pending, or rejected findings;
  portable, macOS/arm64, Android/arm64, and Windows/x64 gates all pass. The
  next action after landing is a fresh read-only seam review for the smallest
  next core-only slice; every later locked surface remains subject to its own
  reviewed boundary.

## 2026-08-02 proposed Slice 26 bootstrap-reply HPKE context boundary

- Three independent read-only lanes at clean synchronized Slice 25 checkpoint
  `472d97e` converged on one crate-private, provider-free, family-specific
  bootstrap-reply HPKE context preparer. It validates the listed pre-open
  parent/key relations and returns only one opaque internal pair containing the
  canonical 182-byte info and 72-byte AAD frames.
- Reconciliation handled two boundary defects in the lane drafts: a
  header-plus-invitation input set was too narrow to close the request-binding
  parent links, while `InvitationPossessionProofInputCore` is encrypted inside
  the reply payload and therefore cannot be a pre-open input. The proposed
  exact inputs are the caller-selected reply header, sealed-invitation header,
  original invitation, and request-attempt binding.
- No provider, dependency, private key, RNG, zeroization/state, encapsulation,
  ciphertext, envelope, seal/open, authority/currentness/replay, transcript,
  public API, ABI/FFI, qualification, ordinary/release, or receiver-readiness
  surface is opened. A secret-bearing receive operation remains parked behind
  its own custody, provider, provenance/parity, zeroization, and atomic
  payload-validation review.
- The exact proposal is recorded in
  `project/handoffs/m8-023-bootstrap-reply-hpke-context-contract-2026-08-02.md`.
  All review refinements are handled; no seam-review finding remains pending or
  rejected.
- The project owner explicitly accepted this exact Slice 26 boundary on 2026-08-03.
  The acceptance authorizes one bounded implementation worker followed by
  manager reconciliation and a separate independent adversarial review. No
  provider/dependency/private-key/RNG/zeroization/state, seal/open, authority/
  currentness/replay, transcript, public API, ABI/FFI, qualification,
  ordinary/release, or receiver-readiness surface is authorized.

## 2026-08-03 Slice 26 candidate review and Windows pre-arm record

- Acceptance is recorded and pushed at clean synchronized checkpoint
  `f344db1`. One bounded implementation worker added only the crate-private,
  provider-free bootstrap-reply HPKE context preparer, private module
  registration, six exact runtime-local retained controls, ten focused tests,
  and the mechanical provenance-v8 extension. The candidate remains
  uncommitted on top of `f344db1` until Windows/x64 passes.
- The preparer accepts only the caller-selected exact 222-byte reply header,
  190-byte sealed-invitation header, 2,898-byte invitation, and 420-byte
  request-attempt binding. It byte-identically reconstructs all four, validates
  the accepted pre-open parent/key relations, and returns one indivisible
  crate-private value containing the exact 182-byte info and 72-byte AAD.
  Every failure collapses to private `Rejected`.
- Exact retained controls reproduce info SHA-384
  `d8ad7c1a81593be6f02c3254eb0058a43442c94b3cd39c86ac8ad01c5da0d578e5a520c550c0c4415efba90ed90bea18`
  and AAD SHA-384
  `8d10ec907947c39d79a89df64b3b1f43a1cf8b3a55b3541ae0655ed047bf12136dee58d0171c8301be7167da5e76472a`.
  Final candidate provenance SHA-384 is
  `272ab6212f2fe625f52843e3055eeb7b403169c6c8900f2265a5ffff140e686e8c99ffc6683fe98a5733590ebd39e6a0`.
- Manager and worker gates pass: 10 focused Slice 26 tests; 164 core unit, 87
  retained integration, and 8 unchanged FFI tests; formatting; locked/offline
  all-target check; warnings-denied Clippy; locked/offline workspace release;
  exact provenance record/verify; offline Go/CIRCL test and vet; macOS/arm64
  and Android/arm64 core release builds; unchanged FFI SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  empty release ABI export census; exact retained-control comparisons; and
  diff hygiene.
- Independent read-only adversarial review is final `SHIP` with 0 handled, 0
  pending, and 0 rejected findings. The reviewer independently reconstructed
  the typed request/invitation/reply digest relations and exact info/AAD bytes,
  verified all 47 provenance source hashes, and found no detachable partial
  context, authority overclaim, provider/dependency, public API, ABI/FFI,
  qualification, ordinary/release, or receiver-readiness expansion.
- Two corrected command-path mistakes produced no product or harness evidence:
  worker compact gates initially invoked Go from the Rust workspace root, and
  reviewer formatting/hash checks initially used the repository root or
  repository-prefixed paths from inside the native workspace. Every exact
  command passed when rerun from its documented module directory.
- Run `M8-023-S26-WIN-001` is staged against synchronized base `f344db1` plus
  the exact reviewed, uncommitted candidate above. The separately scoped
  inspector project `sigrelay-m8-023-slice26-windows-x64` is retained at clean
  local mcp-app-inspector commit `55586ad`; full inspector `npm test`,
  typecheck, generated-config exactness, and diff hygiene pass.
- Exact live targets are one fixed Windows `certutil` SHA-384 check for
  `conformance/ed25519_parity/PROVENANCE.json`, one fixed locked Windows/x64
  dependency fetch, and one fixed locked/offline release build for only
  `sigrelay-v2dev-application-suite-core`. Expected operator lease is about 30
  minutes; expected execution time is seconds to a few minutes.
- Hypothesis/new information: the Windows host has the exact reviewed candidate
  and its unchanged locked dependency graph compiles for
  `x86_64-pc-windows-msvc`. This is the final static cross-platform build rung.
  App, artifact, evidence record/verify, qualification, caller-selected command/
  path/argument/environment, shell, provider/private-key/RNG/zeroization/state,
  ciphertext/envelope/seal/open, authority/currentness/replay/transcript,
  public API, ABI/FFI, ordinary/release, and receiver-readiness surfaces remain
  locked.

## 2026-08-04 Slice 26 Windows run ledger and landing closure

- Run `M8-023-S26-WIN-001` used the separately scoped inspector project
  `sigrelay-m8-023-slice26-windows-x64` at clean local inspector commit
  `55586ad`. The live bridge exposed exactly the pre-armed provenance test and
  locked fetch/offline-build targets; app, artifact, evidence record/verify,
  qualification, caller-selected command/path/argument/environment, and shell
  surfaces stayed locked.
- Windows reproduced exact provenance SHA-384
  `272ab6212f2fe625f52843e3055eeb7b403169c6c8900f2265a5ffff140e686e8c99ffc6683fe98a5733590ebd39e6a0`
  in inspector run
  `2026-08-04T11-21-29-306Z-d04294a9-aa08-4e6f-b86c-e48103369139`.
  This proves that the synchronized Windows candidate matched the final
  reviewed closure before compilation.
- Locked Windows/x64 dependency-fetch run
  `2026-08-04T11-21-46-671Z-d0a615b8-3b8a-4dd3-af31-ab4ca0b57582`
  succeeded in 0.64 seconds. Exact locked/offline release-build run
  `2026-08-04T11-22-14-019Z-3bbf6cc5-c2db-4b9b-9457-21fe66db7416`
  then compiled only `sigrelay-v2dev-application-suite-core` for
  `x86_64-pc-windows-msvc` successfully in 4.03 seconds.
- All three runs passed without a product, harness, or environment failure.
  The temporary MCP bearer configuration was removed immediately after each
  bounded call. No evidence recording/verification, qualification, provider/
  private-key/RNG/zeroization/state, ciphertext/envelope/seal/open, authority/
  currentness/replay/transcript, public API, ABI/FFI, ordinary-runtime,
  release-integration, or receiver-readiness mutation occurred.
- The optional blind independent review also returned high-confidence
  `SHIP`: one unique-valid cosmetic line-wrapping nit was intentionally not
  applied because it has no semantic benefit and would churn the exact
  provenance record; four other low-severity nits were rejected as
  false-positive or non-actionable. No independent reviewer finding is pending.
- Slice 26 is final `SHIP`: the canonical independent adversarial review has
  zero findings, the optional independent-model review has no product blocker,
  and portable, macOS/arm64, Android/arm64, and Windows/x64 gates all pass. The
  next action after landing is a fresh read-only seam review for the smallest
  next core-only slice; every later locked surface remains subject to its own
  reviewed boundary.

## 2026-08-04 Bundle 2 seam review and internal charter

- Two blind read-only native independent reviews independently inspected the clean,
  synchronized Bundle 1 checkpoint `e340f6e`: one mapped the implementation
  graph and one attacked completeness and boundary risks. Neither changed the
  repository. Both found that a transcript-codec-only change would be
  incomplete because the current helpers intentionally accept caller-selected
  expectations and do not yet return one aggregate two-party terminal graph.
- Existing implementation covers the accepted leaf codecs and typed digests,
  strict hybrid verification, invitation-possession proof, contribution-proof
  bundle, responder-only semantic projection, retained bootstrap-reply payload,
  and pre-open bootstrap-reply HPKE context. Missing Bundle 2 closure includes
  a general accepted reply payload, full invitation/reply parent graph,
  symmetric P0/P1 derivation, exact public-material projection, the exact
  1,212-byte `BootstrapTranscriptCore`, both transcript confirmations, and the
  ordered `PinAck` predecessor chain.
- Bundle 2 therefore uses exactly three internal review checkpoints, not new
  top-level bundles or numbered slices:
  1. **Aggregate pre-transcript closure:** generalize the accepted reply-payload
     codec/digest and add one crate-private atomic validator that derives every
     invitation, request/reply binding, completed prelude/contribution,
     contribution-proof, invitation-proof, header, payload, and key-nonreuse
     edge. Caller-selected expected children may not detach the graph.
  2. **Transcript/material closure:** derive both canonical role maps only from
     the completed-prelude tuples, bind both contributions and proof terminals,
     reconstruct the six typed public-material commitments and exact
     `BootstrapTranscriptCore`, and return one private two-party projection.
     Naked public-key hashes, caller-selected directions, and circular
     reply/confirmation/carrier preimages reject.
  3. **Authenticated terminal closure:** verify exact P0/P1 transcript
     confirmations followed by ordered P0/P1 `PinAck` objects and return one
     opaque crate-private Bundle 2 terminal result. Plaintext, parsed children,
     proof-component results, and mismatch details never escape.
- Manager scope resolution: Bundle 2 includes invitation possession and only
  the three bootstrap-stage authenticated contents `CONTRIBUTION`,
  `TRANSCRIPT_CONFIRMATION`, and `PIN_ACK`. Receive-key possession,
  `INITIAL_HEADS`, readiness, activation, and finalization depend on
  relationship/epoch objects and remain Bundle 3. The generic eleven-tag
  `BootstrapControlCarrierHeaderCore`, route selection, info/AAD, and envelopes
  remain Bundle 4; the unresolved exact `INITIAL_HEADS` content/object dispatch
  is recorded for that Bundle 3/4 seam and does not block Bundle 2.
- `Provider-free` means no new provider/dependency, HPKE, signing, RNG, private
  key, or secret-state work. Bundle 2 may consume the existing crate-private
  strict-hybrid verification result when closing exact authenticated wrappers;
  it may not create a component API or claim authentication from structural
  bytes alone.
- The current broad Rust `pub use` codec/digest/structural-parser surface is a
  transitional construction/test seam, not the approved final public native
  API. Bundle 2 adds no new public component exports. Bundle 6 must contract
  those helpers to crate-private/test-only access when complete private typed
  operations replace them, and that contraction is a hard prerequisite for
  Bundle 7 ABI work. The C export census remains empty until Bundle 7.
- Each checkpoint requires focused repaired semantic negatives, full locked
  portable tests/check/Clippy/release, exact external retained controls and
  provenance, unchanged FFI source hash and empty export census, diff hygiene,
  and independent read-only re-review with zero pending or rejected findings.
  The next synchronized macOS/Android/Windows integration gate remains after
  joint Bundles 2-4 closure, as approved.
- Exact next action: implement only Bundle 2 Checkpoint A against `e340f6e`,
  then stop for adversarial review and manager reconciliation before Checkpoint
  B. Every Bundle 3-8 and ordinary/release surface remains locked.

## 2026-08-04 Bundle 2 Checkpoint A landing closure

- Checkpoint A implements exactly the provider-free aggregate pre-transcript
  closure approved above. One crate-private atomic validator now parses and
  canonically re-encodes all 17 children, reconstructs every invitation and
  request/reply parent relation, derives the two exhaustive phase-role maps,
  verifies both contribution-proof bundles and the nested invitation-possession
  proof, enforces reply/control key nonreuse and time/bucket relations, and
  returns only one opaque crate-private terminal result or one coarse
  `Rejected` failure.
- The standalone `BootstrapReplyPayloadCore` accepts the exact assigned
  `9,618..=26,001` byte range. A bootstrap-reply header accepts only the
  transportable `9,618..=16,368` subset and selects the smallest assigned
  bucket from `plaintext_length + 16`; no new 32 KiB bucket or public component
  constructor was introduced.
- Both canonical phase-role orientations now have independently valid positive
  controls. The retained primary graph closes as P0 initiator/P1 responder. A
  fully coherent P1 initiator/P0 responder graph is rebuilt and authenticated
  inside the single `#[cfg(test)]` module using explicitly non-production,
  deterministic v4 fixture seeds; no seed or signing helper exists in the
  runtime surface. Its u32-length-framed 17-child aggregate is pinned to exact
  SHA-384
  `8abc6a7e3d732e30aabcbe65870cbb6a8d477b2dbfb43416cc3371c8440e7530eecd3bf4824cdec1b351a053c88b676a`.
- The initial independent adversarial review returned `REVISE` with two Medium
  test-oracle findings: the alternate role map was not yet a successful fully
  authenticated graph, and a broad repair helper allowed several named
  semantic negatives to fail through stale authentication or a different
  repaired edge. The revision removed that helper, runs focused role,
  projection, proof, and authentication negatives under both valid maps, and
  explicitly covers reply/initiator-control, reply/responder-control, and
  initiator-control/responder-control ID, public-key, and nonce nonreuse.
  Independent re-review returned `SHIP`: 2 findings handled, 0 pending, 0
  rejected, and no source-logic, advisory, or scope finding.
- Manager reproduction passes 174 core unit tests, 87 retained integration
  tests, and 8 unchanged FFI tests; formatting; locked/offline workspace test
  and check; warnings-denied all-target Clippy; locked/offline release build;
  offline CIRCL test and vet; exact provenance verification; unchanged FFI
  source hash; empty release export census; and diff hygiene. Exact provenance
  SHA-384 is
  `23f6f32ed217e6b4f22026bf8792d0dca354646fc1395ea4be16968b57e5f439ec43a6577e9ea1814688c3efb3abe1f6`;
  unchanged FFI source SHA-384 is
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
- No dependency, provider, HPKE, RNG, private-key/secret-state, public API,
  ABI/Dart, qualification-source import, ordinary-runtime, packaging,
  receiver-readiness, Bundle 3/4 carrier, or later-bundle surface changed. Per
  the approved cadence, no platform checkpoint is due yet; the next explicit
  synchronized macOS/Android/Windows gate remains after joint Bundles 2-4
  closure.
- Checkpoint A is final `SHIP`. The next action is a fresh read-only seam review
  for Checkpoint B's exact six-material projection and 1,212-byte transcript
  closure against the clean Checkpoint A landing commit, followed by a bounded
  implementation and independent adversarial review.

## 2026-08-04 Bundle 2 Checkpoint B seam review and implementation charter

- Two blind read-only native independent reviews independently inspected clean,
  synchronized Checkpoint A commit `4ea7105`: one reconstructed the exact
  material/transcript graph and retained controls, while one attacked detached
  contexts, role/direction mapping, cycle/stage contamination, and later-bundle
  scope. Neither changed the repository. No owner decision or authority
  ambiguity blocks a bounded Checkpoint B implementation.
- The initial adversarial report correctly marked the old one-line charter
  `REVISE` until the production input boundary was explicit. During manager
  reconciliation it withdrew its provisional seven-candidate-input proposal:
  the six commitments and transcript are reconstructed aggregates, not
  transmitted objects, so accepting caller material or transcript bytes would
  create the detachable seam this checkpoint must close.
- Production shape is therefore exactly one crate-private transformation that
  consumes `BootstrapPreTranscriptTerminal` by value. Checkpoint A must enrich
  that terminal at its authenticated construction point with one minimal,
  private typed source projection: bootstrap-instance identity and role map;
  phase-owned bootstrap-control tuples and typed bindings; both contribution
  identities, directions, contexts, keysets, generations, public material, and
  proof terminals. Checkpoint B accepts no independent caller role, direction,
  ID, generation, material, digest, commitment, or transcript input.
- Checkpoint B internally constructs exactly six
  `PublicKeyMaterialCommitmentCore` values and their typed object digests:
  1. P0 bootstrap-control X-Wing, selected from the invitation when P0 is
     initiator or the responder seed when P0 is responder;
  2. P1 bootstrap-control X-Wing under the symmetric phase rule;
  3. P0-to-P1 sender control from P0's outgoing contribution tuple;
  4. P0-to-P1 receiver control from P1's incoming contribution tuple;
  5. P1-to-P0 sender control from P1's outgoing contribution tuple;
  6. P1-to-P0 receiver control from P0's incoming contribution tuple.
  The P0-to-P1 context derives from P1 incoming and the P1-to-P0 context from
  P0 incoming. Typed commitment digests are mandatory; naked public-key
  SHA-384 values cannot be selected.
- Phase-owned bindings remain typed and acyclic: initiator maps only to the
  typed `V2BootstrapInvitationCore` digest and responder only to the typed
  `ResponderContributionCommitmentSeedCore` digest. Reply-envelope, transcript,
  confirmation, `PinAck`, carrier, info/AAD, and later graph digests cannot
  enter either preimage.
- The private `BootstrapTranscriptCore` is exactly 1,212 bytes:
  - `0..232`: construction tuple, bootstrap-instance ID, capability digest,
    invitation-proof terminal, request-binding digest, and reply-binding digest;
  - `232..514`: P0 phase/prelude/contribution/proof/bootstrap-control/binding
    block;
  - `514..796`: symmetric P1 block;
  - `796..860`: ordered P0-to-P1 then P1-to-P0 direction-context IDs;
  - `860..1212`: four ordered 88-byte relationship-control entries: P0-to-P1
    sender, P0-to-P1 receiver, P1-to-P0 sender, P1-to-P0 receiver.
  Its typed digest frame is exactly 1,240 bytes. The result is one opaque
  crate-private two-party projection containing only what Checkpoint C needs;
  no parser, child result, mismatch detail, or accessor becomes public.
- Primary controls must byte-match the retained six commitment cores and exact
  transcript. The retained raw transcript SHA-384 is
  `230cea0d1cde20f5aa518e01fa24f5cfda078db0f126781c375874761e1cdb3dc2c9f9bcf52ab40be438c9632b812e29`;
  its typed digest is
  `3db275905c7eb4b9107fc0cd1c5ff5ec43411ab306867ae925e9ea17e9befb272bc82381c061f4913a2bf656133765c4`.
  The fully authenticated alternate Checkpoint A graph remains strictly
  `#[cfg(test)]`; it must independently pin all six constructed outputs and the
  alternate transcript bytes/digest without moving fixture seeds or signing
  capability into runtime code.
- Tests must prove exact field boundaries and typed domains under both role
  maps, including participant-phase swaps versus direction-stable relationship
  roles, proof-terminal versus contribution/input digests, phase-owned binding
  selection, direction contexts, ordered 88-byte entries, and typed material
  digests versus naked-key hashes. Repaired authenticated source mutations stay
  at Checkpoint A; construction-only metamorphic/independent expected-byte
  controls prove that no wrong-domain value can be selected. Do not invent a
  production candidate parser merely to test rejection of inputs the runtime
  never accepts.
- Implementation may add one private transcript module, one narrow private
  terminal-consumption seam, seven runtime-local primary conformance controls,
  and mechanical provenance coverage. It adds no public Rust export,
  dependency/provider/signing/RNG/private state, FFI/ABI/Dart, qualification
  runtime import, confirmation/`PinAck`, Bundle 3 relationship/epoch/readiness,
  Bundle 4 carrier/info/AAD/envelope/HPKE, authority/currentness/replay,
  packaging, ordinary-runtime, or release surface.
- Exit requires exact primary and independently pinned alternate controls,
  focused both-map tests, full locked/offline test/check/Clippy/release, offline
  CIRCL test/vet, exact provenance, unchanged FFI SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  empty release exports, prohibited-path/diff hygiene, and independent
  read-only re-review with zero pending or rejected findings. No platform gate
  is due until joint Bundles 2-4 closure.
- Exact next action: implement only this Checkpoint B charter against
  `4ea7105`, then stop before Checkpoint C for independent review and manager
  reconciliation.

## 2026-08-04 Bundle 2 Checkpoint B landing closure

- Checkpoint B implements exactly one crate-private by-value transformation
  from the authenticated Checkpoint A terminal. Checkpoint A now captures a
  minimal typed source projection at the same 17-child authentication point;
  Checkpoint B accepts no independent caller roles, directions, identities,
  generations, keys, material commitments, digests, or transcript bytes.
- The transformation internally constructs the two phase-owned X-Wing and four
  participant/direction-owned hybrid-signing material commitments, their typed
  object digests, the exact 1,212-byte `BootstrapTranscriptCore`, and its exact
  1,240-byte typed digest frame. It returns one opaque private continuation
  projection only; no transcript parser, constructor, component result,
  mismatch oracle, accessor, or public export was added.
- The primary P0-initiator/P1-responder graph byte-matches all six retained v4
  commitment cores and the retained transcript. Exact raw transcript SHA-384
  is
  `230cea0d1cde20f5aa518e01fa24f5cfda078db0f126781c375874761e1cdb3dc2c9f9bcf52ab40be438c9632b812e29`;
  exact typed transcript digest is
  `3db275905c7eb4b9107fc0cd1c5ff5ec43411ab306867ae925e9ea17e9befb272bc82381c061f4913a2bf656133765c4`.
  Seven runtime-local controls are mechanically provenance-bound to the
  retained v4 paths without any runtime qualification import.
- The fully authenticated alternate P1-initiator/P0-responder test graph swaps
  only the two phase-owned X-Wing commitments; all four participant/direction-
  owned controls remain stable. Its independently pinned raw transcript
  SHA-384 is
  `b2cec25f40baa89770b59463713e36a766b7432738534d4a49b947f1869360973c184c6bbf97ec62d5dbc05959ef9130`;
  its typed transcript digest is
  `e8af8a23e950b4eb76381dd705e5f1f4f82127d3514e18068bcf6015781e030baded3530f00e14228e43d9324f4d3182`.
  Fixture seeds and signing helpers remain strictly `#[cfg(test)]`.
- Initial adversarial implementation review returned `REVISE` with one Medium
  continuation-boundary finding: the transformation consumed Checkpoint A by
  value but discarded the four relationship-control commitments required to
  verify Checkpoint C confirmations and `PinAck`, which would have forced
  detached caller key context later. The revision now retains privately exactly
  P0-to-P1 sender/receiver and P1-to-P0 sender/receiver commitments, proves they
  equal transcript offsets `860`, `948`, `1036`, and `1124` under both role
  maps, and pins the participant proof-slot mapping. The two X-Wing commitments
  are intentionally not retained. Independent re-review returned `SHIP`: 1
  finding handled, 0 pending, 0 rejected, and no new finding.
- Manager reproduction passes 10 focused Checkpoint B tests, 184 core unit
  tests, 87 retained integration tests, and 8 unchanged FFI tests; formatting;
  locked/offline workspace test and all-target check; warnings-denied Clippy;
  locked/offline release build; offline CIRCL test and vet; provenance v10;
  unchanged FFI source hash; empty release export census; and diff/prohibited-
  path hygiene. Exact provenance SHA-384 is
  `302deb8966bf8ebd6d2647a5427d0bbf281f87a0027a4256333d4433dc2f1e4f12b34a277b971b635189c402ca52b372`;
  unchanged FFI source SHA-384 is
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
- No dependency/provider/signing/RNG/private state, FFI/ABI/Dart,
  confirmation/`PinAck`, Bundle 3 relationship/epoch/readiness, Bundle 4
  carrier/info/AAD/envelope/HPKE, authority/currentness/replay, qualification
  mutation, packaging, ordinary-runtime, or release surface changed. No
  platform gate is due until joint Bundles 2-4 closure; macOS, Android, and
  Windows remain explicit at that checkpoint.
- Checkpoint B is final `SHIP`. The next action is a fresh blind read-only seam
  review for Checkpoint C against the clean Checkpoint B landing commit before
  any confirmation or `PinAck` implementation begins.

## 2026-08-04 Bundle 2 Checkpoint C seam review and implementation charter

- Two blind read-only native independent reviews independently inspected clean,
  synchronized Checkpoint B commit `f1172bf`: one reconstructed exact wrapper,
  signed-core, digest-frame, TBS, proof-slot, and predecessor layouts; one
  attacked participant ordering, detached verification context, stage gating,
  and the final Bundle 2 continuation boundary. Neither changed the repository.
  No owner decision or authority ambiguity blocks implementation.
- Checkpoint C consumes `BootstrapTranscriptProjection` by value plus exactly
  four transmitted wrapper candidates in one private named input structure:
  P0 confirmation, P1 confirmation, P0 `PinAck`, and P1 `PinAck`. Names are not
  authority: each candidate must contain the exact corresponding family and
  transcript role and must verify against fixed internally selected proof
  slots. Swapped, missing, duplicated, or cross-family candidates reject.
  Caller-selected participant, direction, signer role, keyset, generation,
  purpose, scope, expected digest/TBS, nonce, or arrival order is forbidden.
- Wrappers are inputs because producer nonces and signatures are transmitted;
  Checkpoint C has no signing provider, RNG, or private keys. Production may
  parse only the candidate nonce/signature bytes, then internally reconstruct
  every expected signed-core field, typed digest frame, 152-byte TBS, wrapper
  byte sequence, and terminal digest from Checkpoint B authority.
- Exact P0/P1 confirmation signed cores are 186 bytes:
  approved tuple, bootstrap-instance ID, typed transcript digest, ordered P0/P1
  contribution IDs, transcript role, and nonzero 32-byte confirmation nonce.
  Their digest frames are 214 bytes and authenticated wrappers are exactly
  7,004 bytes: 16-byte prefix, 186-byte core, two ordered 3,377-byte hybrid
  signature sets, and a 48-byte terminal digest.
- Exact P0/P1 `PinAck` signed cores are 218 bytes: approved tuple,
  bootstrap-instance ID, typed transcript digest, ordered P0/P1 confirmation
  authenticated-wrapper terminal digests, transcript role, and nonzero 32-byte
  pin-commit nonce. Their digest frames are 246 bytes and wrappers exactly
  7,036 bytes: 16-byte prefix, 218-byte core, two 3,377-byte proof slots, and a
  48-byte terminal digest.
- Both families use bootstrap-instance scope and strict hybrid verification.
  Confirmation uses exact object/wrapper type `0x801A` and purpose `0x8402`;
  `PinAck` uses `0x801B` and purpose `0x8403`. Participant proof slots are
  fixed and phase-independent:
  - P0 slot 0 = P0-to-P1 sender-control (`0x8300/0x8501`), slot 1 =
    P1-to-P0 receiver-control (`0x8301/0x8504`);
  - P1 slot 0 = P1-to-P0 sender-control (`0x8301/0x8503`), slot 1 =
    P0-to-P1 receiver-control (`0x8300/0x8502`).
  Keyset identity, generation `1`, and exact hybrid public material come only
  from Checkpoint B's four retained commitments.
- Validation order is mandatory: authenticate named P0 then P1 confirmations,
  retain their wrapper terminal digests in canonical P0/P1 order, then
  authenticate named P0 then P1 `PinAck`s against those exact predecessors.
  A syntactically derived terminal from an invalid confirmation grants no
  authority; neither `PinAck` can produce an accepted terminal unless both
  confirmations have already authenticated.
- The primary positive byte-matches four runtime-local retained wrappers:
  P0/P1 confirmations of 7,004 bytes and P0/P1 `PinAck`s of 7,036 bytes, with
  exact full-object and terminal SHA-384 pins. The alternate phase-role graph
  has a different typed transcript digest, so tests must regenerate and sign a
  complete alternate four-object chain strictly under `#[cfg(test)]`, pin all
  four objects/terminals independently, and prove primary wrappers reject
  against the alternate projection.
- Repaired negatives must cover both maps and make the named edge causal:
  wrong instance/transcript/contribution ordering/role/nonce with both proofs
  and terminal repaired; wrong object/purpose/scope/scope ID/direction/signer
  role/keyset/generation TBS signed consistently; slot swap/duplication,
  independent component corruption, wrong terminal, truncation/extension;
  swapped/duplicated confirmation predecessors in one or both fully re-signed
  `PinAck`s; invalid confirmation plus otherwise authentic `PinAck`s over its
  syntactic terminal; cross-map substitution; and swapped named inputs. Every
  failure remains one private `Rejected` with no parsed child, nonce, proof
  component, mismatch reason, or partial terminal.
- The seam review found one mandatory continuation correction before C can
  consume B by value. B's private projection must also retain and C's final
  opaque terminal must pass through, without implementing later behavior:
  ordered P0-to-P1/P1-to-P0 direction-context IDs; P0/P1 phase roles; P0/P1
  bootstrap-control X-Wing commitments with typed phase-owned invitation/seed
  binding digests; and the four relationship-control commitments already
  retained. The final Bundle 2 terminal also holds instance/transcript,
  ordered P0/P1 confirmation terminals, and ordered P0/P1 `PinAck` terminals.
  This prevents Bundles 3/4 from reparsing A/B or accepting detached caller
  context; it is provenance pass-through only, not relationship/carrier/HPKE
  implementation.
- Implementation may add one private terminal module, four runtime-local
  primary conformance wrappers, a narrow private B projection enrichment, and
  mechanical provenance coverage. It must not add a generic authenticated-
  object validator/dispatcher, public Rust export, dependency/provider,
  production signing/RNG/private state, Bundle 3 relationship/epoch/readiness,
  Bundle 4 carrier/info/AAD/envelope/HPKE, authority/currentness/replay,
  FFI/ABI/Dart, qualification runtime import, packaging, ordinary-runtime, or
  release behavior.
- Exit requires exact primary controls, independently pinned alternate chain,
  focused both-map repaired negatives, full locked/offline test/check/Clippy/
  release, offline CIRCL test/vet, exact provenance, unchanged FFI SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  empty release exports, prohibited-path/diff hygiene, and independent
  read-only re-review with zero pending or rejected findings. No platform gate
  is due until joint Bundles 2-4 closure.
- Exact next action: implement only this Checkpoint C charter against
  `f1172bf`, then stop for independent review and manager reconciliation.

## 2026-08-04 Bundle 2 Checkpoint C and bundle landing closure

- Checkpoint C adds one private provider-free terminal module. It consumes the
  complete Checkpoint B projection by value plus exactly four named transmitted
  wrappers—P0/P1 confirmations and P0/P1 `PinAck`s—and returns only one opaque
  Bundle 2 terminal or one coarse `Rejected`. Names grant no authority: every
  core field, typed digest frame, 152-byte TBS, family/purpose/scope, participant
  role, direction, signer role, keyset/generation, canonical wrapper byte, and
  terminal digest is reconstructed from prior authenticated authority.
- Exact confirmations use 186-byte cores, 214-byte typed frames, and 7,004-byte
  two-slot wrappers. Exact `PinAck`s use 218-byte cores, 246-byte typed frames,
  and 7,036-byte wrappers. Validation is fixed P0 then P1 confirmation, followed
  only after both succeed by P0 then P1 `PinAck` against confirmation wrapper
  terminals in canonical P0/P1 order.
- Primary validation byte-matches four runtime-local retained v4 wrappers:
  confirmation P0 SHA-384
  `f6b8e4c2b187b17c415f759cd69edb64145cd293db88e5e950ce671bdf4d50dc70520db119f868abdf03cfd304cad1c1`,
  confirmation P1
  `83580235268e52d4d23d4553c0d980fd9e747a2ab712dedfea43f79c435723375424a4c29611b56c33d355269a63ab7a`,
  `PinAck` P0
  `ca5576c6772755999072e8b4589e5d774c5f9bed6c5ab7639b15986780e2dfbdae2ec755d090f96b86d18c69ec93888b`,
  and `PinAck` P1
  `4bd8e5179a4df30171094875ea30ab691245aec4faf92aab4d7805f65658604c637da03690163d9a69101aa77a27a990`.
  The fully authenticated alternate phase map regenerates and independently
  pins a distinct complete four-wrapper chain strictly under `#[cfg(test)]`;
  primary/alternate cross-use rejects.
- The seam review found and the implementation closes one Medium continuation
  requirement before consuming B by value: the private projection/final
  terminal now preserve ordered relationship-direction contexts, P0/P1 phase
  roles, P0/P1 X-Wing commitments with typed invitation-versus-responder-seed
  bindings, four relationship-control commitments, instance/transcript, and
  ordered confirmation/`PinAck` terminals. This is private provenance
  pass-through only; no Bundle 3 relationship or Bundle 4 carrier/HPKE behavior
  is implemented.
- Initial independent implementation review returned `REVISE` with one Medium
  test-oracle finding, not a production defect: repaired negatives covered only
  slot 0 TBS/component mutations, confirmation core fields but not equivalent
  `PinAck` fields, and one `PinAck` predecessor mutation at a time. The revision
  now explicitly covers both maps, all four wrappers, both proof slots, both
  hybrid components, all eight TBS authority fields, fully re-signed P0/P1
  `PinAck` instance/transcript/role/zero-nonce mutations, and simultaneous
  both-`PinAck` swapped/duplicate-P0/duplicate-P1 predecessor chains. Production
  source remained byte-stable. Re-review returned `SHIP`: 1 finding handled, 0
  pending, 0 rejected, and no new finding.
- Manager reproduction passes 13 focused Checkpoint C tests, 197 core unit
  tests, 87 retained integration tests, and 8 unchanged FFI tests; formatting;
  locked/offline test and all-target check; warnings-denied Clippy;
  locked/offline release; offline CIRCL test/vet; exact provenance v11;
  unchanged FFI hash; empty release exports; and diff/prohibited-path hygiene.
  Exact provenance SHA-384 is
  `face1b8dc283ad6acec072b26e9f7b3ab7d55229739b80a40fda814234386daf4172767c7d12e179c811f8728d4ec7e3`;
  unchanged FFI source SHA-384 is
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
- No dependency/provider/production signing/RNG/private state, Bundle 3
  relationship/epoch/readiness, Bundle 4 carrier/info/AAD/envelope/HPKE,
  authority/currentness/replay, public API, FFI/ABI/Dart, qualification import,
  packaging, ordinary-runtime, or release surface changed. Test fixture seeds
  and signing remain strictly `#[cfg(test)]`.
- Bundle 2 is final `SHIP`: Checkpoints A, B, and C close the provider-free
  bootstrap/transcript graph into one opaque authenticated terminal, with all
  review findings handled and none pending or rejected. No platform gate is due
  until joint Bundles 2-4 closure; macOS, Android, and Windows remain explicit
  at that checkpoint. The next action is a fresh blind read-only Bundle 3 seam
  review against the clean Bundle 2 landing commit.

## 2026-08-05 Bundle 3 seam review and owner/ReDev decision

- Blind independent reviews from two model families against clean synchronized
  commit `5528edd` converged on three continuation blockers outside landed
  Bundle 2: accepted v4 does not transport either `ReceiveEpochManifest`, does
  not transport the two receiver-readiness positives, and cannot let Bundle 3
  prove the randomized possession-challenge envelope whose digest is already
  signed by the response before Bundle 4 authenticates that envelope.
- The project owner approved the append-only repair. A distinct successor adds only
  source-stage candidates `RECEIVE_MANIFEST/0x800B` and
  `RECEIVER_READINESS/0x800C`, expanding `181 -> 183` assignment rows,
  `11 -> 13` content values, `22 -> 26` carriers, and `28 -> 32` HPKE
  instances. The `14/29/37` authenticated census, 64-entry object census,
  42 object assignments, 24 core layouts, construction tuple, and ordinary
  runtime `REJECT` disposition remain unchanged. Candidate rows are not
  accepted assignments until fresh full evidence and separate exact-digest
  owner acceptance.
- The four added carriers transport each sender's incoming-direction receive
  manifest and receiver-readiness object. Every v4 vector remains an immutable
  byte-identical subset; the projected successor adds 72 vector files and no
  replacement path. Fresh Rust/CIRCL/provenance, macOS, Android, Windows,
  combiner, full-successor review, and owner acceptance remain mandatory.
- Bundle 3 is decomposed into continuation enrichment, initial heads/manifests,
  conditional possession, readiness/activation, and finalization checkpoints.
  The first runtime checkpoint is only the nine-entry private prior-key
  collision set propagated by value through Bundle 2. No Bundle 3 parser begins
  before that checkpoint is independently reviewed.
- Bundle 3 may return only one private conditional terminal with exactly two
  nominally direction-typed unresolved challenge-envelope obligations. Bundle
  3 reconstructs both canonical challenge core pairs, recomputes their typed
  digests, and requires each authenticated response plaintext-digest claim to
  match. The envelope candidates and semantic pairs already exist before their
  response signatures; Bundle 4 must not generate fresh randomized bytes after
  response authentication.
- Provider-free Bundle 4 consumes the whole terminal plus both exact envelopes
  and atomically validates their framing/digest/info/AAD/key/binding topology.
  It cannot authenticate/decrypt HPKE; it returns a private structural terminal
  with exactly two `PendingHpkeAuthentication` obligations. Bundle 5 supplies
  the reviewed provider capability, and Bundle 6 is the first boundary allowed
  to authenticate/open both envelopes with exact private state and atomically
  discharge both obligations into one unconditional result.
- Caller-selected relationship, direction, key, proof, predecessor,
  plaintext, or envelope-digest authority remains forbidden. The exact owner
  contract and stop conditions are recorded in the linked handoff.

## 2026-08-05 v5 Stage 1 closure and Stage 2A boundary

- The exact eight-file source-only v5 scaffold landed at
  `b7b68e0b2dc1c97b3d9fc8fcb1751de8d2575fa6`. Its real staged-index and clean
  post-commit gates pass. Three adversarial rounds found nine comparator
  weaknesses; every finding is handled, with none pending or rejected. No
  successor byte, artifact, evidence, runtime, provider, platform, ABI/Dart,
  packaging, loader, or release change exists.
- Paired read-only next-stage reviews agreed that no owner or architecture
  decision is missing, but rejected copying the powerful v4 generator into the
  next checkpoint. V4's `self_test()` invokes package generation and filesystem
  writes, its binary exposes `generate/verify`, and its graph/provider tests
  construct deterministic cryptographic fixture material in memory. Those
  capabilities remain locked.
- Stage 2A is instead one capability-minimized `no_std` library containing only
  fixed enums, records, constants, pure resolution functions, and unit tests for
  the four added carriers. Its Cargo package has no dependencies, build script,
  binaries, examples, benches, integration tests, doctests, filesystem,
  process, environment, network, thread, FFI, include, crypto, package,
  manifest, generator, verifier, or owner-output surface.
- The only authorized rows are
  `p0_to_p1_receive_manifest -> ReceiveEpochManifest/p1_to_p0`,
  `p1_to_p0_receive_manifest -> ReceiveEpochManifest/p0_to_p1`,
  `p0_to_p1_receiver_readiness -> RelationshipReadiness/p1_to_p0_receiver`,
  and
  `p1_to_p0_receiver_readiness -> RelationshipReadiness/p0_to_p1_receiver`,
  using only `RECEIVE_MANIFEST/0x800B` and
  `RECEIVER_READINESS/0x800C`.
- For both phase-role maps, Stage 2A must prove sender/opposite-recipient,
  content tag, plaintext/header/envelope types, HPKE purpose/AAD purpose,
  bootstrap scope, non-relationship direction, recipient bootstrap-control key
  role, recipient-owned key selection, and recipient phase-owned binding. It
  must fix the four deterministic operation IDs under the unchanged historical
  `v3/control/...` fixture namespace and reject same-direction mapping,
  tag/family/type substitution, duplicate operation IDs, sender-owned key
  selection, and sender/fixed-role binding selection.
- A new Stage-2 checker must pin the landed Stage-1 commit/tree and unchanged
  Stage-1/v4 blobs, close repository/index/worktree/untracked and filesystem
  inventories, reject hidden index flags and ignored `target/` output, strictly
  validate the capability-minimized Cargo crate, cross-bind the exact Rust and
  Stage-2 checker bytes, independently compare the Rust topology constants with
  existing `schema/bootstrap_control_topology.json`, and label
  `183/14/29/37/13/26/32` and `969/974/976` as projections only.
  Safe Cargo commands use a fresh external disposable Cargo home and target.
  The Stage-1 checker remains byte-identical historical evidence and is not
  rewritten to authorize Stage 2A.
- Stop before any copied v4 generator/provider, public generation function,
  `src/main.rs`, build script, dependency, real package/vector construction,
  or change to the accepted tags, opposite-direction mappings, purpose/key/
  binding/construction rules, authenticated/object/proof assignments, or
  ordinary-runtime `REJECT` disposition.

## 2026-08-05 v5 Stage 2A closure

- The capability-minimized topology checkpoint landed and was pushed at
  `c1d337cc73720580f5bc5105c0a705250fb5d5e3`. It changes exactly six v5
  source paths and contains no generator, dependency, provider, package,
  vector, artifact, evidence, runtime, ABI/Dart, platform, loader, or release
  output.
- The dependency-free library is `no_std`, exposes only the fixed four-row
  topology resolver, and passes formatting, locked/offline library check,
  Clippy with warnings denied, and all eight unit tests. The real fully staged
  and clean post-commit source gates both pass.
- Fresh adversarial review found four checker defects: mixed staging could
  mask an incomplete commit; authoritative contract/README semantics were
  selectively checked; private production capability could escape the item
  census; and repository-root symlink aliases were accepted. Two correction
  rounds closed all four findings. Final verdict is `SHIP`; every finding is
  handled, with none pending or rejected.
- Counts remain projections only at `183/14/29/37/13/26/32` and
  `969/974/976`. No successor byte has been generated and owner acceptance
  remains pending fresh complete evidence plus a separate exact-digest
  decision.
- Mandatory stop: the next checkpoint must be separately bounded and reviewed
  before adding or executing any real generator or producing any successor
  byte. Stage 2A is topology authority only and does not authorize package
  construction.

## 2026-08-05 v5 Stage 2B boundary

- Two fresh read-only planning lanes agreed on the exact v4-derived semantic
  delta but differed on capability. The broader proposal copied v4's binary,
  public writer/verifier, and construction-running tests. The adversarial lane
  correctly classified those as executable generation capability rather than
  a source-only checkpoint.
- The accepted Stage 2B boundary is therefore a private library-only,
  compile-only in-memory generator implementation. It has no binary, CLI,
  writer, verifier, self-test, public construction API, output-root parameter,
  build script, example, benchmark, doctest, integration test, or test/static
  initializer that invokes construction.
- The package builder is private and zero-argument. Fixed assignments, phase
  maps, carriers, tags, families/instances, purposes, tuple, keys, bindings,
  operation IDs, predecessor authority, and output topology are internal
  constants or fixed traversal; none is caller-, feature-, environment-, or
  configuration-selected.
- The only semantic delta is the exact accepted-v4 181-row prefix plus two
  authorized assignments, four Stage 2A-authorized opposite-direction
  carriers, and projected `183/14/29/37/13/26/32` and `969/974/976` censuses.
  Source review cannot claim the 897 predecessor paths are byte-identical; that
  remains locked to the separately authorized first execution/comparator gate.
- Exact scope, gates, file allowlist, and mandatory stop are recorded in
  `project/handoffs/m8-023-v5-stage2b-private-generator-source-contract-2026-08-05.md`.

## 2026-08-05 v5 Stage 2B closure

- The exact eleven-path private generator-source checkpoint landed and was
  pushed at `8b5bca7f306c53ef7dde4e830aa57e04592a304e`. It preserves the public Stage
  2A resolver and adds only private codec/provider/generator source, two exact
  v4 fixture copies, locked dependencies, contract/README wiring, and the
  current Stage 2B checker.
- The private `build_package()` is zero-argument and has exactly one source
  reference: its definition. There is no binary, CLI, writer, verifier,
  self-test, output root, build script, example, benchmark, doctest, integration
  test, public construction API, or filesystem/process/network/time/thread
  path. Generator executions and generated successor bytes remain zero.
- Fresh adversarial review found four initial defects and one related manager
  defect: stale `28`-HPKE branches, stale `179+2`/`28` metadata, incomplete
  independent reconstruction for the two new content slugs, incomplete
  production-item/capability probing, and missing exact Git-mode closure. A
  focused checker attack then demonstrated two additional bypasses:
  lowercase assume-unchanged index flags and hidden lib/visibility adapters.
  The related synthetic mixed-layout probe was also replaced with the real
  classifier. Every finding is handled; final semantic and checker verdicts
  are both `SHIP`, with none pending or rejected.
- The checker now pins authority/baselines, exact path/blob/mode/materialized
  closure, hidden index flags, symlink/hardlink/special aliases, accepted-v4
  codec/provider/fixture/dependency inputs, exact per-file Rust function
  visibility/constness and module/static/macro censuses, a single unreferenced
  private builder, exact `181+2` assignment semantics, all 13 control-content
  reconstruction branches, 32 HPKE instances, and real negative probes for
  staging and hidden invocation adapters.
- The real fully staged and clean post-commit checker pass. Formatting,
  locked/offline library check, and warnings-denied locked/offline Clippy pass
  with disposable external Cargo state. No test, builder, graph, package,
  artifact, manifest, digest, provider receipt, platform evidence, combiner,
  owner output, runtime/ABI/Dart, packaging, ordinary-loader, or release path
  ran or changed.
- Mandatory stop: first execution requires its own bounded review and must
  immediately prove `897` accepted-v4 paths byte-identical plus exactly `72`
  additions for `969` vector paths before any retained output or later
  qualification/evidence phase.

## 2026-08-05 v5 first-execution boundary

- Three read-only planning lanes converged on an atomic construction-plus-
  comparison checkpoint. The accepted form is more capability-minimized than
  a disposable writer: one exact private Rust library test calls the private
  zero-argument `build_package()` exactly once, keeps the candidate map only in
  memory, compares it, and writes no successor byte.
- The independent predecessor authority is accepted-v4 output commit
  `ebc935260cc066b54d7d557cef2c72a6086212fa`, artifact tree
  `d1702ae4cf813f56b977907febcf1555f3f03fee`, and manifest blob
  `d5c59616608b7d373986e520721b4249fe9e0a2a`. The source gate must pin the
  materialized v4 manifest and every referenced predecessor file to that Git
  authority before the test may read them.
- The comparator must not derive authority from the v5 candidate. It requires
  exactly 897 accepted-v4 `vectors/` paths at identical names and bytes, then
  requires candidate-minus-v4 to equal an independently encoded 72-path
  allowlist for the four approved carriers, with exactly 969 vector paths and
  974 manifest artifact records. Candidate manifest/package values may be
  checked for internal closure only and are not acceptance evidence.
- The sole authorized execution is the exact fully qualified test filter with
  literal identity
  `generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions`
  and `--exact --test-threads=1`, after formatting, locked/offline compile/
  Clippy, the new structural checker, mutation probes, repository/index
  snapshots, and fresh adversarial `SHIP`. Running the ordinary test suite, any
  second builder route, or any generator/writer/verifier/self-test remains
  forbidden.
- Mandatory stop: after the one in-memory execution, exact comparator result,
  unconditional cleanup/post-state gates, and workflow bookkeeping, stop. A
  failure still forbids a second execution and requires separately reviewed
  recovery. No successor package, vectors, manifest, digest, receipt,
  provenance, platform evidence, combiner, owner output, runtime/ABI/Dart,
  loader, packaging, or release output may be retained or claimed.

## 2026-08-05 v5 first-execution result

- The reviewed comparator source landed and was pushed at
  `937a374829232e13b0f92c646ae320a4a8201f75`. Two fresh adversarial lanes ended
  `SHIP`; all six source/checker findings were handled, with none pending or
  rejected. Structural, formatting, locked/offline library, warnings-denied
  Clippy, and test-compilation-only gates passed before execution.
- Exactly one filtered test ran with `--exact --test-threads=1`. It invoked the
  builder once and failed after 1.53 seconds with
  `BootstrapControlCarrierHeaderCore unknown/illegal registry value 0x800B`.
  No second execution occurred.
- This is a source implementation defect, not comparator evidence about the
  projected 897/72/969 closure. The v5 codec remained byte-identical to v4 for
  Stage 2B and its `CONTENT` registry allowlist still contains only
  `0x8000..0x800A`; the owner-approved v5 generator now constructs tags
  `0x800B` and `0x800C`. Construction stopped at the first new tag before a
  candidate map returned.
- Disposable Cargo home/target state was moved to Trash after the failure.
  Repository HEAD remained `937a374`, index tree remained
  `ef3cf933105fb970c2d4d108c52e742ace47350b`, branch synchronization remained
  `+0/-0`, and no untracked or ignored candidate output existed in the governed
  v4/v5 scopes.
- Generator executions: one. Successful candidate constructions: zero.
  Generated successor bytes, vectors, artifacts, manifests, package digests,
  evidence, receipts, platform outputs, combiner roots, and owner outputs: zero.
- Mandatory stop honored: recovery requires a separately bounded and reviewed
  source checkpoint. The smallest known delta is append-only acceptance of
  `0x800B` and `0x800C` in the codec's bootstrap-control content registry plus
  exact checker/anchor changes. This note does not authorize that repair or a
  second execution.

## 2026-08-05 v5 Stage 3 codec-recovery boundary

- Two independent read-only recovery reviews mapped and attacked the minimum
  post-failure checkpoint. Both agreed on the exact two-value codec append. The
  stricter review found that mutating the executed comparator/generator mutual
  anchor would unnecessarily reopen forbidden capability and that the README
  and machine-readable schema still falsely reported zero executions.
- The reconciled boundary therefore freezes `src/generator.rs` and the old
  `check_stage3_first_execution.py` byte-for-byte. Exactly four suite paths may
  change: `src/codec.rs`, a new `check_stage3_codec_recovery.py`, README, and
  `schema/successor_contract.json`.
- The new checker must synthesize the recovered codec from failed-baseline blob
  `c882d3bd7b40b2e3c714351ce68292dc492b4bf0` using only the ordered
  `0x800B, 0x800C` append. Expected recovered SHA-384 is
  `d062a5278aa5c01d6d83f76f73df95deea3390c158b4d41cde07e9ee0e214795d793da3b27b1e33d2a045cf21c2e75bf`;
  expected Git blob is `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`.
- Stage 2B's zero-execution machine state remains immutable history. The
  current Stage 3 and new codec-recovery objects must exactly record one failed
  execution, zero successful constructions/bytes, the terminal failure, and
  `second_execution_authorized: false` as specified by the handoff.
- This compile-only boundary authorizes no Rust test, builder call, candidate,
  retained bytes, evidence, or second execution. Fresh adversarial `SHIP` and
  a mandatory post-landing stop remain required.

## 2026-08-05 v5 Stage 3 codec-recovery closure

- The documentation-only recovery boundary landed at `e5fec7d`; the exact
  four-path implementation landed as its immediate child at `b9e3a24`. Both
  commits are pushed and synchronized.
- The codec is exact blob `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`,
  SHA-384
  `d062a5278aa5c01d6d83f76f73df95deea3390c158b4d41cde07e9ee0e214795d793da3b27b1e33d2a045cf21c2e75bf`.
  Generator blob `5995ae8ed9112ebf1a4e671faf7aa8da37ddca39` and old
  comparator-checker blob `2a78bdcdb2c4657a87c0c518dd625d839095f95c`
  remain frozen.
- Fresh implementation review found three gate gaps: Python import isolation,
  exact immediate-parent closure, and frozen-file filesystem modes. All three
  were corrected. Final semantic and adversarial verdicts are `SHIP`; every
  finding is handled, none pending or rejected.
- The isolated checker, formatting, locked/offline library check, warnings-
  denied Clippy, and locked/offline test compilation pass. Repository/index
  snapshots are unchanged. No Rust test or builder ran.
- One pre-existing ignored v4 Cargo target cache was moved to Trash after it
  correctly blocked the first checker run; no tracked material changed.
- Generator executions remain one historical failed run; successful candidate
  constructions and generated/retained successor bytes remain zero. A second
  execution is still unauthorized. Mandatory stop honored.

## 2026-08-05 v5 Stage 3 second-execution decision

- Two fresh read-only lanes independently concluded that docs-only
  authorization is insufficient and that a reusable `authorized: true` commit
  would remain replayable after execution until later bookkeeping landed.
- The accepted design is therefore a one-way state machine: a documentation
  decision, an immediate-child four-path `ELIGIBLE_TO_ARM` checkpoint with
  authorization false and a reviewed supervisor, an immediate-child three-path
  `ATTEMPT_SLOT_CONSUMED_RESULT_PENDING` reservation that consumes the attempt before
  Cargo starts, and an immediate-child six-path terminal result checkpoint.
  Every state remains `second_execution_authorized: false`.
- The new hypothesis differs from the failed run only by codec blob
  `c882d3bd... -> e2b3c0d4...`, admitting the approved `0x800B/0x800C` content
  values. Generator, comparator, accepted-v4 authority, command, and exact
  897/72/969 obligation remain identical.
- The consumed reservation may complete exactly once in the same active manager
  turn under the non-retrying 120-second supervisor, armed before C3 through an
  anonymous pipe. After exact C3 lands, that same process creates the durable
  fsynced one-use marker. The slot is consumed by C3 before launch; the process-start counter changes only when Cargo actually
  starts. Parent loss closes the pipe and aborts before launch. Terminal
  observability is tri-state and the no-run result uses one exact fail-closed
  variant, including supervisor, cleanup, and post-state failures.
- Exact paths, anchors, machine binding, mode parity, self-hash construction,
  cleanup/recovery, literal lock list, and terminal result closure are recorded
  in the Stage 3 second-execution contract handoff. All source, output,
  evidence, runtime, loader, packaging, release, and acceptance paths stay
  frozen.

## 2026-08-05 v5 Stage 3 second-execution terminal result

- The consumed reservation landed at
  `8885da31b2284ea47311d2b1ecfd622633531313`. The reviewed one-use supervisor
  started Cargo exactly once for this slot as PID `32799`; both cumulative
  attempt slots and both Cargo starts are now consumed.
- The exact test body and builder were entered. The consumed supervisor's broad
  substring heuristic recorded numeric `candidate_returned: true` and
  successful-candidate-construction count `1`; both remain immutable
  historical heuristic observations, not structural proof that a candidate
  returned. Cumulative generator executions are `2`. The raw child diagnostic
  was not retained, so the exact first structural failure is unknowable. The
  child ended `TEST_FAILURE`, and the projected `897/72/969/974/976` comparator
  closure is not proved.
- The terminal marker is immutable SHA-384
  `0722b4c298179aa31e89e5a58c40836370a4e8cb14bd4a0254805a941e2be7b31ef44cee36abfdaac936bc6c4eb29a78`
  with terminal control `CHILD_TEST_FAILURE`. Process-group reaping, atomic
  cleanup, and repository/index post-state equality all completed.
- No successor bytes, candidate package, raw child log, evidence, digest,
  receipt, platform output, combiner root, or owner output was retained.
  Retry, resume, eligibility, authorization, qualification, acceptance, and
  ordinary/release runtime enablement remain false.
- Mandatory stop: C4 records this terminal result and authorizes no later
  phase. Any diagnosis or revised implementation requires separately bounded
  owner/manager reconciliation; all source and downstream paths stay frozen.

## 2026-08-06 v5 Stage 3 comparator-reconciliation owner decision

- A blind canonical independent reviewer postmortem returned
  `REVISE_RECONCILIATION`. It proved a comparator/harness defect: all four
  `ADDED.recipient_label` values use underscore path slugs, while generator and
  accepted-v4 HPKE fixture authority use hyphenated labels. The development manager independently
  reproduced the four derivations against retained accepted-v4 readiness
  carrier recipient IDs and IKM values.
- The project owner approved the recommended comparator-only reconciliation. Exact
  scope is the four label repairs, a two-direction accepted-v4
  `verify_added()` self-test with no builder reachability, an isolated static
  reconciliation checker, and a future-only one-allowlisted-failure-ID
  diagnostic requirement. The exact contract is
  `project/handoffs/m8-023-v5-stage3-comparator-reconciliation-contract-2026-08-06.md`.
- Historical `candidate_returned: true` remains a heuristic observation, not a
  structural proof. The exact first failing assertion remains unknowable
  because raw child output was intentionally discarded. Historical terminal
  state and counters remain immutable and truthful.
- This decision authorizes no third generator execution, attempt slot, Cargo
  start under the Stage 3 supervisor, retry/resume, eligibility, qualification,
  acceptance, or runtime/release enablement. Stop again after the separately
  reviewed comparator-only checkpoint is clean and synchronized.

## 2026-08-06 v5 Stage 3 comparator-reconciliation closure

- The exact four-suite-path implementation landed, was pushed, and
  synchronized at `ec222a3168a97dabfd2d904b80607170aee6a7fb`.
- Final independent reviewer semantic and checker reviews returned `SHIP`. All independent reviewer findings are
  handled. The blind independent reviewer audit returned `REVISE` with two numbered findings:
  the ambiguous `NO_EXECUTION`/validation-bookkeeping concern and insufficient
  retained-byte authority. Both were reconciled. Its additional `#[ignore]`
  recommendation was explicitly rejected because it is outside the frozen
  exact generator delta, while the owner contract already forbids unfiltered
  tests and authorizes only the exact fully qualified retained-v4 self-test.
- The checker now proves both accepted-v4 readiness headers' exact sender,
  recipient, content tag, operation ID, recipient ID, binding digest, and IKM
  bytes from manifest-verified retained material, with independent mutation
  probes. Schema and README use `NO_GENERATOR_EXECUTION` and durably record the
  exact validation command, result, environment, cleanup, preserved governed
  state, and zero counter deltas.
- Two early checker-only fail-closed results were corrected before any Git
  authority or executable phase: the Python 3.9 `dict[str, Path]` annotation
  AST shape and a self-shadowed mutation-probe anchor. The isolated checker
  subsequently passed unstaged, fully staged, and clean post-commit.
- Formatting, locked/offline library check, warnings-denied Clippy, and
  locked/offline test compilation passed. Exactly one filtered retained-v4
  verifier test ran with `--exact --test-threads=1` and returned `PASS`; it did
  not call the builder. Disposable external Cargo home/target state was moved
  to the named Trash destinations recorded in the contract and schema.
- After the final independent reviewer source correction, the static checker passed first
  unstaged, then fully staged, and finally clean after `ec222a3`. Cargo/Rust
  gates and the filtered Rust test were not rerun. Final independent reviewer semantic/checker
  review returned `SHIP`.
- Historical attempt slots/generator executions remain `2/2`, supervisor-owned
  Cargo starts remain `2`, the successful-construction value `1` remains a
  historical substring-heuristic observation, and retained successor bytes
  remain `0`. No third attempt, retry/resume, qualification, acceptance, or
  runtime/release enablement is authorized.
- Comparator reconciliation is complete. Mandatory stop: any future
  diagnostic-supervisor or execution checkpoint requires a separate
  owner/manager decision and separately bounded review.

## 2026-08-06 future-diagnostic preconditions proposal

- A blind independent reviewer preflight plus two fresh blind independent reviews against clean
  synchronized commit `0b439da` converged on `HOLD_FOR_PRECONDITION` and a
  docs-only proposal. All three reviews were read-only; no Cargo, generator,
  comparator, supervisor, probe, or test ran.
- The repaired comparator creates unique information value for an eventual
  exact in-memory `897 + 72 = 969` run, but current observability covers neither
  every fallible `build_package()` phase nor structural builder/candidate/
  comparator transitions. A comparator-only failure-ID policy would be
  insufficient.
- The recommended owner choice authorizes only preparation and independent
  review of an exact docs-only diagnostic-instrumentation contract, including
  path allowlists, immutable anchors, diagnostic/event grammar, capability
  census, mutation probes, compile-only gates, and a mandatory stop before any
  source change. Instrumentation implementation, supervisor/state-machine work,
  and a later third slot each remain behind separate owner decisions.
- The alternative is to pause v5 recovery and revisit the broader Bundle 3
  transport/profile strategy later. Immediate third-execution authorization is
  not viable under the current record.
- The exact pending proposal is
  `project/handoffs/m8-023-v5-stage3-future-diagnostic-preconditions-2026-08-06.md`.
  Historical counters and nonclaims remain unchanged; v5 qualification evidence
  remains zero.
- The project owner explicitly approved the recommended precondition path on
  2026-08-06. The approval authorizes only preparation and independent review
  of the exact docs-only checkpoint-1 diagnostic-instrumentation contract,
  followed by another mandatory stop before any source change. It authorizes no
  instrumentation implementation, supervisor/state-machine source, live
  eligibility, marker, reservation, Cargo/subprocess capability, slot, or
  execution.

## 2026-08-06 checkpoint-1 diagnostic-instrumentation closure

- The exact four-path source checkpoint landed and was pushed at
  `3b1005b056fc864d92823b1c86634a10facdeeba`, the immediate child of
  `09af9f35ec73980f031913ef463294cb286b9755`. The clean post-push checker
  returned `PASS (CLEAN_IMMEDIATE_CHILD)` and branch/upstream divergence is
  `0/0`.
- The generator now has literal, test-only diagnostics for all 104 construction
  phases, 44 comparator phases, and six structural events. Non-test macro arms
  preserve the baseline expression, return, evaluation, borrow, and
  reachability shape; retained-v4 verification remains diagnostic-silent.
- The isolated checker binds the formatted generator to the baseline with an
  exact inverse patch, 148 ordered phase selectors, 60 non-overlapping callsite
  groups, 173 baseline fallible rows, 177 uniquely owned source anchors, five
  propagation-only boundaries, closed capability and Git authority, exact
  documentation hashes, and targeted in-memory mutation rejection.
- Independent Rust/source and checker-authority reviews both returned `SHIP` on
  the final formatted candidate. Findings pending: none. Findings rejected:
  none. Every earlier finding was handled.
- The isolated checker passed unstaged, fully staged, and clean post-commit.
  `cargo fmt --all -- --check`, locked/offline library check, warnings-denied
  locked/offline Clippy, and locked/offline `cargo test --lib --no-run` passed
  with repository/index snapshot equality before and after every gate. No Rust
  test body, generator, comparator, or supervisor ran.
- Disposable external Cargo home and target state were moved to Trash. The
  historical attempt-slot, Cargo-start, and generator-execution counters remain
  `2/2/2`; the historical successful-construction value remains the single
  broad-substring heuristic observation; retained successor bytes and v5
  qualification evidence remain zero.
- The earlier request for a separate owner approval before ordinary source
  implementation was workflow ceremony, not a material choice. The project owner's
  standing direction is to continue through bounded reversible internal
  checkpoints. M8-023 therefore remains `in-progress`; the next internal
  precondition is a separately bounded, independently reviewed, non-executing
  diagnostic-supervisor checkpoint. Creating another live attempt slot or
  starting a third execution remains a genuine owner gate.

## 2026-08-06 diagnostic trace-policy boundary

- Three independent read-only planning lanes proposed separating the next safe
  precondition from live supervisor authority. The current draft is a strictly
  declarative trace-policy artifact with zero code, CLI, I/O, subprocess,
  marker, reservation, persistence, or execution capability, plus an isolated
  static/mutation checker whose own fixed reference DFA executes no candidate
  material.
- The contract requires the future policy and checker-owned reference DFA to
  accept only the exact six-event, 104-construction-phase,
  44-comparator-phase success trace or one of 148 exact same-ID first-failure
  prefixes and to define only `TRACE_COMPLETE`, `TRACE_FAILURE` with one fixed
  ID, or `DIAGNOSTIC_POLICY_FAILURE`. Process outcome coupling remains outside
  this checkpoint.
- A material technical precondition was found for any future execution: a later
  adapter contract must select and prove one exact capture-disabling/direct-
  delivery mechanism. Literal `--nocapture` is the current candidate but is not
  selected or authorized here. Stdout/stderr must remain independent, stdout
  cannot supply protocol evidence, and raw output may never be accumulated or
  retained.
- No new owner-level choice exists before this inert checkpoint. Separately
  reviewed but unexecuted parser/adapter source may remain internal work; the
  next real owner gate is allocating or consuming a fresh slot and authorizing
  one live Cargo/generator launch, or pausing recovery.
- The exact final `SHIP` contract is
  `project/handoffs/m8-023-v5-stage3-diagnostic-trace-policy-contract-2026-08-06.md`.
  Three final read-only reviews returned `SHIP`; every finding is handled, with
  none pending or rejected. No Cargo, Rust, test, generator, comparator,
  checker, supervisor, marker, reservation, or execution ran during planning or
  review.

## 2026-08-06 diagnostic trace-policy closure

- The final three-document contract landed at `3bf36a0`. The exact four-path
  data-policy implementation landed and was pushed as its immediate child at
  `45e6a421dbc77eabf894e3684f6a5b8b91c36d98`; the clean post-push checker
  returned `PASS (CLEAN_IMMEDIATE_CHILD)` and branch/upstream divergence is
  `0/0`.
- The checkpoint adds only strict declarative JSON policy data and an isolated
  checker-owned reference DFA. Candidate policy material is never imported,
  compiled, evaluated, or executed. There is still no live/deployable parser,
  pipe reader, supervisor, slot, marker, reservation, process/Cargo launch, or
  execution authority.
- The final checker binds the exact six events, 104 construction phases, 44
  comparator phases, all 148 ordered generator-anchored phase sites, streaming
  framing/caps, exact result tuples, recursive JSON key/type/value order,
  complete repository lifecycle/index/mode/config closure, and targeted pure
  mutation vectors through the same production validators.
- Initial implementation review found four vector-completeness gaps and four
  repository/authority gaps. Every finding was corrected. Final independent
  FSM and checker-authority reviews returned `SHIP`; findings pending: none;
  findings rejected: none.
- The checker passed unstaged, fully staged, restored unstaged, and clean
  immediate-child lifecycles. No Cargo, Rust, test, generator, comparator,
  supervisor, marker, reservation, or live-equivalent probe ran. Historical
  `2/2/2` counters, heuristic construction value `1`, zero retained successor
  bytes, and zero v5 qualification evidence remain unchanged.
- The next internal precondition is a separately bounded pure in-memory parser
  implementation that consumes only the already-frozen declarative policy and
  still has no pipe, filesystem, environment, subprocess, or execution
  capability. The owner gate remains allocation/consumption of a fresh slot and
  authorization of one live Cargo/generator launch.

## 2026-08-06 diagnostic trace-parser source boundary

- Three independent read-only lanes converged on an unexecuted, import-free
  Python 3.9 parser-source checkpoint. The parser embeds exact immutable
  literals from the frozen policy, accepts no policy/configuration/path/callback
  argument, exposes only five bounded in-memory methods, and contains no live
  I/O/process/persistence authority.
- The source checkpoint is deliberately static-only: its checker may parse the
  candidate only into checker-owned AST, but never bytecode-compiles, imports,
  evaluates, invokes, or executes it. The checker proves exact AST/template,
  policy-registry, capability, repository, schema, README, and hash closure;
  its synthetic vectors run only against a checker-owned reference DFA.
- A separate later hash-gated runtime-qualification checkpoint must execute the
  exact landed parser against the same frozen oracle before any pipe adapter may
  depend on it. That later internal checkpoint still adds no live process,
  Cargo, slot, marker, reservation, or generator authority.
- No owner-level choice exists before either bounded internal checkpoint. The
  exact final `SHIP` contract is
  `project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-source-contract-2026-08-06.md`.
  Three final read-only reviews returned `SHIP`; every finding is handled, with
  none pending or rejected. No project checker, Cargo, Rust, test, generator,
  comparator, parser, supervisor, marker, reservation, or execution ran during
  planning or review.

## 2026-08-06 diagnostic trace-parser source closure

- The final parser-source contract landed and was pushed at `b6fabfd`. Its
  exact four-path implementation landed and was pushed as the immediate child
  `87bc82fbeab54cba672fc558a659c78f7c557700`; the isolated checker passed
  `UNSTAGED_CANDIDATE`, `FULLY_STAGED_CANDIDATE`, restored unstaged, and
  `CLEAN_IMMEDIATE_CHILD` lifecycles.
- The final parser is import-free, pure in-memory Python 3.9 source bound to
  blob `cb85a1373d0606e93330bf4c71cfc4b797c66df5`, raw SHA-384
  `fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59`,
  and canonical SHA-384
  `a835381fd7eb0f97c0fce4b0ad0e31d79d56f0322652a42e54fe1f30216add15c98fae22efcb63eba1703b21f2b1db7f`.
  The checker canonical SHA-384 is
  `e0d60ed7d0bd99014a67a45feabcb544631b3174293aa44ecb608451ddcb26028fdd7192723b13d0405170274a55fdbd`.
- Independent parser/FSM and checker/capability reviews returned final
  `SHIP`. The implementation/review cycle found and handled the transient mode
  error, joined tuple close, double protocol separator, pre-authority AST
  parsing, incomplete reference schedules, and incomplete named mutation
  inventory. Findings pending: none. Findings rejected: none.
- The checker now proves exact raw/hash/blob authority before candidate AST
  parsing, the full 302-entry/148-failure renderer, API/FSM/capability and
  bounded-state source shapes, both EOF orders and required chunk/interleaving
  schedules on its checker-owned reference DFA, exact named mutation failures,
  repository/config/index/mode closure, and schema/README nonclaims.
- Candidate parser source was never bytecode-compiled, imported, evaluated,
  invoked, or executed. No project checker, Cargo, Rust, test, generator,
  comparator, live parser, adapter, supervisor, process, slot, marker,
  reservation, or live-equivalent probe ran. Historical `2/2/2` counters,
  heuristic construction value `1`, zero retained successor bytes, and zero v5
  qualification evidence remain unchanged.
- The next internal checkpoint is separately reviewed, hash-gated parser
  runtime qualification against the frozen checker-owned oracle. It still
  authorizes no pipe, subprocess, Cargo, generator, slot, marker, reservation,
  or live attempt. The genuine owner gate remains allocating/consuming a fresh
  slot and authorizing one live Cargo/generator launch.

## 2026-08-06 diagnostic trace-parser runtime-qualification boundary

- Three independent read-only design lanes converged on a direct same-process
  qualifier under pinned CPython 3.9.6 with `-I -S -B`. It must open and approve
  the exact parser bytes once, compile/execute that same buffer in a fresh
  restricted namespace, instantiate the exact class internally, and compare it
  against an independent frozen runtime oracle.
- The reconciled checkpoint uses no child process, import/name search, bytecode
  cache, `sys.modules` registration, pipe, Cargo, generator, slot, marker,
  reservation, callback, signal, thread, timeout supervisor, persistence, or
  output-retention authority. Finite source and exact case/input budgets replace
  a timeout mechanism that would broaden authority.
- The exact `130,916`-case inventory covers success and all 148 failures across
  chunk/EOF schedules, every internal protocol-line split in real DFA context,
  true stdout/stderr operation interleavings, full DFA/framing/binary negatives,
  cap branches, lifecycle/type/result identity, and state erasure. Expected
  results come only from runner-owned frozen literals and a reference DFA, never
  candidate state.
- Before the four-path candidate, a second docs-only exact-source contract must
  freeze complete runner/checker renderers, the canonical case stream and
  digest, exact aggregate budgets, schema/README bytes, and failure transition.
  The eventual PASS candidate is reviewed and fully staged but not committed
  before execution. After final source `SHIP`, one exact runtime PASS plus
  unchanged post-state permits landing; failure permits neither commit nor rerun
  under that checkpoint. No mechanically enforced invocation-count claim is
  made because marker/reservation authority remains forbidden.
- The exact contract is
  `project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-contract-2026-08-06.md`.
  Three final independent reviews returned `SHIP`; all 29 findings are handled,
  with none pending or rejected. No candidate/parser, runner, checker, project
  checker, Cargo, Rust, test, generator, comparator, supervisor, marker,
  reservation, or qualification case ran during design. Only fixed interpreter
  identity/stat/hash queries and one generic non-candidate syntax-only mechanism
  probe occurred.

## 2026-08-06 runtime-qualification exact-source mutation-anchor correction final `SHIP`

- The mandatory docs-only exact-source promotion has final `SHIP`
  mutation-anchor correction at
  `project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-source-contract-2026-08-06.md`.
- It now embeds the complete literal runner and static-checker source templates,
  not prose-only function sketches. After the symbolic source-contract commit
  substitution, the runner is exactly 63424 bytes and the checker exactly
  93531 bytes. The checker owns 82 unique mutations: 56 runner-source rows, 5
  checker-source rows, and 21 repository/schema/README/status/snapshot/directory
  rows.
- Integration reconciled stale checker signatures/validators against the runner
  byte authority, strengthened non-unique no-follow/dir-FD mutation anchors,
  corrected the `K/B/A` and `L/N/ALL` masks, and aligned source-size/hash-slot
  construction. Final-review repair then handled all 11 finding groups: unique
  self-canonical markers, exact staged ancestry/status/index/worktree/control
  snapshots, pure checker nested helpers, shared typed-object identity, exact
  schema order/stage, fixed config overrides, expanded mutations, module/FD
  closure, and literal three-document failure bytes. The targeted follow-up then
  closed all four raw-marker, mutation-harness, directory-inventory, and
  failure-command findings. The final workflow follow-up additionally pins the
  unchanged primary staged entries, config/control snapshot, and explicit remote
  URL before quiet side-worktree actions, with an absence lease preventing a
  racing remote overwrite. The last config/output repair pins exact raw config
  mode/size/hash and the private development remote URL, rejects every
  rewrite/helper/command transport escape, and assigns every command output a
  closed cap/parser/comparison. Pending: 0. Rejected: 0.
- Pure construction from the frozen policy yields 130916 cases. The oracle
  review-corrected oracle SHA-384 is
  `95747ae190ce5a477d5ff6aa52690e432beb1256c1250e06ec120d62b2554e6e7638ac28e06cabea31d25ea947404c68`.
  Frozen totals are 2041529773 encoded oracle bytes
  per pass, 2016482251 feed bytes per target, 4450466 encoded operations, and
  9162758 exact reference/candidate API calls.
- Independent physical-mode/directory loader/repository and critic re-reviews
  returned final `SHIP`; all findings are handled with 0 pending and 0 rejected.
  The accepted correction preserves exact physical `0644` only for the four
  candidate paths, preserves exact parent Git mode/blob plus physical
  executable-bit parity for every frozen path while allowing creator-specific
  host permission bits, and freezes the exact ten-entry allowed parent directory
  inventory beyond tracked-implied directories. Source-only validation parses both
  fenced templates as Python AST, requires one runner compile and one runner
  exec site, one checker subprocess site, zero checker candidate-execution calls,
  and exact post-substitution mutation old/new censuses. The prior four-path
  render remains unlanded and must be rerendered exactly from the correction
  commit next; no parser or runner was compiled, imported, invoked, or executed.
  The accepted ancestry correction binds its source-contract commit to exact
  parent `9198a154c7bb66d11e040f06764ac8dd2e98cf7e`. Independent
  loader/repository review returned final `SHIP`; all findings are handled with
  0 pending and 0 rejected. Rerender the exact four paths from the landed
  ancestry-correction commit. The static-status-parser correction binds its
  eventual source-contract commit to exact parent
  `a78f5a545d8ebdeedc109bf0d2dd05bf0ee7811f`, parses ordinary porcelain-v2
  records with the exact space-separated grammar and adds staged and clean
  positive fixtures plus two status mutations. Independent loader/repository
  and critic reviews returned final `SHIP`; all findings are handled with 0
  pending and 0 rejected. Rerender the exact four paths from the landed
  correction. The immutable-Git-argv self-scan correction binds its eventual
  source-contract commit to exact parent
  `579b0099c974f02aebc4d56fe1e1b0474eff3edb`, removes both pristine contiguous
  forbidden-token spellings while reconstructing them exactly at mutation-check
  runtime. Independent loader/repository and critic reviews returned final
  `SHIP`; all findings are handled with 0 pending and 0 rejected. This later
  mutation-anchor correction binds its eventual source-contract commit to exact
  parent `8971c85cba5469688f0fec6177f89ecb94d0a370`, replaces the schema row's bare
  counter anchor with the complete unique six-field context ending at
  `historical_generator_executions: 2`, and makes the README replacement absent
  before mutation. Independent loader/repository and critic reviews returned
  final `SHIP`; all findings are handled with 0 pending and 0 rejected. Rerender
  the exact four paths from the landed correction next. Live slot/Cargo/generator
  authority remains the later owner gate.

## 2026-08-12 r2b-d post-repair independent reviewer static review

- Before review, the five exact Route A candidate tokens, presentation-copy
  byte equality, non-authority checkpoint token, ordinary-index SHA-384, R3
  binding, fresh-target absence, zero candidate processes, and preserved
  30-entry consumed diagnostic graph were revalidated without invoking Git or
  any candidate component.
- One bounded blind independent reviewer high-effort review over the exact frozen
  candidate returned `REPAIR_REQUIRED`: Critical 0, High 1, Medium 0, Low 1,
  `PENDING_COUNT: 2`. Fast mode was off; the review had only Read/Glob/Grep,
  used no web tools, had no permission denials, and made no repository change.
- The High finding is valid. Command 1 uses `git config --local` while
  `config_gate()` requires the output to contain all eight `-c` command-scope
  records. The installed Git documentation states that `--local` reads only
  repository-local scope and that command scope is separate, so
  `seen_command == expected_command` is unreachable. The exact four-command
  success lane therefore always fails closed at config.
- The Low finding is valid. `write_observation()` rebinds the retained result
  only when `accepted or launcher_failure_authenticated`; a `REJECTED_CLOSED`
  path with a retained but unauthenticated result can publish the capture-time
  `STABLE_RETAINED` fact without the architecture-required live exact rebind
  before observation formalization and terminal output.
- No independent reviewer finding was rejected as a false positive. Both remain pending and
  supersede the earlier zero-pending static checkpoint for advancement
  purposes; that checkpoint remains preserved as a historical non-authority
  record. No repair, further review gate, dry run, launcher/Git invocation,
  promotion, dispatch, qualification, commit, push, cleanup, network action,
  or live authority was performed. Overall status remains `NOT_QUALIFIED`.

## 2026-08-12 r2b-d static repair acceptance

- Resumed automatically after the independent reviewer report under the existing no-execution
  architecture. Four bounded static repair rounds handled every valid finding
  from independent reviewer and subsequent fresh adversarial reviews. None was rejected as a
  false positive. The repaired areas include closed effective configuration,
  exact command/lifecycle/tracking evidence, pre-identity and abnormal reap-last
  cleanup, exact captured bytes, success common-boundary proof, resident-only
  failure snapshots, object-graph authentication, symlink byte accounting,
  unconditional completion downgrade, and final retained-result/observation
  rebind immediately before terminal publication.
- Final exact candidate tokens are launcher contract
  `0600:501:0:12121:207:aa615ddc12653029bb4f52850783c42d1dfd56c8433f33ea74da3244c2023b5a272493f493c30f8df25b4239b651c52b:65d29f99cf43ae88a91905b123aa6d548b133712`,
  launcher
  `0600:501:0:161781:3572:ab3e085e895980fda029940101e0f6d981991b96f4dfbc616fff607f939bf36d4e2197d434706ccab057ec6ff192a548:4ec43e3c75de25cce504e844c884088273fe2496`,
  invocation contract
  `0600:501:0:12219:196:3bae7061f593fc01a88ff8863626b6f3f327975c9861f42fa87f54f1c1d920943c4a5e64ed7a1db6b00a1b2bcb65768d:19928315b354cf6f09262f0907ce6cad8a35fd67`,
  unchanged inline
  `0600:501:0:6510:156:666998777d084db2c80a323ecd9d7f4cebd72d19aca68f524bc82eea28790e39239b53441b2f51aa3bc3c47aabcc5997:8f96dad90fa22da10390373be1245bb9a496e0ec`,
  and outer observer
  `0600:501:0:162546:3399:ada9937a5cd816e05f67520bbba88b699fb3ab224d20e7e4e855bbb0afba3954870d7190c9081f189193116464fe48b9:93fa9028b1958f990d093eb4c9783063cf7dcc31`.
- A fresh independent whole-candidate review returned
  `ACCEPT_STATIC_REPAIR`, Critical/High/Medium/Low all zero and
  `PENDING_COUNT: 0`. Raw config SHA-384 remained
  `88a414392a0cc4c611b378f49dd2cb80f2e5d0f652c6f487b9efb8e74b6689ab9cb3f79c57152137242b0dc315921706`;
  ordinary-index SHA-384 remained
  `204a4087914d88051868f4f00d9e6c7fbe48997f1b62626de31e95a95561ceea5e3d85a8ca966f7e9fe72f33195a1ad8`.
  AST 3/3, exact inventories/permissions, embedded token bindings, and fresh
  target/branch/process absence all passed without invoking Git or a candidate.
- New non-authority checkpoint:
  `/private/tmp/sigrelay-m8-023-v2-continuation-r2b-d-static-repair-accepted.20260812.b/`,
  token
  `0600:501:0:3153:27:1be359bc7c1bd8cd4f6c96959a5aae18a6e8494be7f0a3260f5a32c65d48b051314625e941293d64254fdc7eda78fbe2:6304df8780165e8d3575ecf89fcbb790e68722eb`.
- Static repair/review is complete with zero pending findings. The next gate is
  the architecture-required non-dispatch stub-tool dry run behind separately
  reviewed owner authority. No launcher/Git/candidate/diagnostic execution,
  target creation, promotion, dispatch, qualification, commit, push, cleanup,
  network action, or authority creation occurred. Overall remains
  `NOT_QUALIFIED`.

## 2026-08-12 r2b-d non-dispatch dry-run authority

- The project owner authorized construction/review and exactly one non-dispatch
  stub-tool construction evaluation. The first exact evaluation consumed that
  authority and failed inside the Node harness before payload return: a
  prototype-sensitive host/VM `deepStrictEqual` rejected an otherwise matching
  first request object. Candidate evaluations were `1`; stub exec calls `1`;
  real nested-tool, payload, Python-candidate, Git, and diagnostic executions
  were all `0`. The immutable candidate and failure receipt remain under the
  exact `.20260812.e` bundles. Production result, observation, worktree, and
  admin targets remained absent.
- Static follow-up review found and repaired four additional authority defects:
  descriptor comparison had to reject accessors/hidden/symbol keys; historical
  architecture transport values had to be narrowly superseded by a governing
  5782-byte/96-LF/current-terminal reconciliation contract; invocation needed
  one exact authenticated caller boundary; and an initialized-only real-call
  counter was not evidence. A subsequent adversarial pass also required a
  retained-object handoff for both Node and harness and narrower VM evidence.
- The final unexecuted attempt-two authority is
  `/private/tmp/sigrelay-m8-023-v2-continuation-r2b-d-nondispatch-dry-run-authority-candidate.20260812.h/`.
  Its contract token is
  `0600:501:0:18175:304:a5e2f68a77188e8104a8eb34d123a9d92cd92eba4d4adb0e9025bab361d43c7e5b46d40bd0e4c8d344f4138ff1503e1c:bcf45bdbf0b8c6f52d8ebf1ad1861d08d21faf9e`.
  The exact raw command invokes root-owned `/usr/bin/python3` with the frozen
  preflight source directly, authenticates and retains the exact Node and
  harness objects, supplies the harness over retained stdin, and enters Node
  with `os.fexecve`. The candidate VM uses realm-local fixtures and reports
  only exact-source provenance plus observed stub scheduling; it makes no
  generic VM-security claim.
- Two fresh independent pre-authority reviews returned
  `ACCEPT_ATTEMPT_TWO_AUTHORITY`, Critical/High/Medium/Low all zero and pending
  zero. Attempt two remains unexecuted and requires a fresh explicit owner
  grant because the prior authorization permitted exactly one evaluation.
  After a successful construction receipt, two fresh independent zero-pending
  post-run static reviews remain mandatory before any promotion decision.
  No preflight, Node, JavaScript, harness, payload, Ruby, inline, outer,
  launcher, diagnostic, Git, real nested tool, target creation, promotion,
  dispatch, qualification, cleanup, network action, commit, or push occurred
  during repair/review. Overall remains `NOT_QUALIFIED`.

## 2026-08-13 r2b-d attempt-two consumption and circuit-breaker redesign

- The project owner explicitly approved the already double-reviewed `.20260812.h`
  attempt-two stub-only evaluation and continuation. The exact attempt was
  consumed once, but its raw Python caller failed closed at grouped
  `INVOCATION_ENVELOPE_PRECHECK` before Node opened. Node, harness, candidate
  JavaScript, and stub calls were all `0`; real nested tools, payload, Git,
  diagnostic, and production-target executions were also `0`. The immutable
  failure receipt is
  `/private/tmp/sigrelay-m8-023-v2-continuation-r2b-d-nondispatch-dry-run.20260813.h/m8-023-v5-stage3-parser-runtime-qualifier-v2-continuation-r2b-d-nondispatch-dry-run-receipt-2026-08-13.md`,
  token
  `0600:501:0:8080:186:1c000ce545dde1b61aae3589cf7093c135ce5d9ddf2269f31eebb3fb9aaf2a5dfda466fc4fe0407435f3f316b4ad757f:bf906c17c13da20b36baeb94f9ff07b896ca0d0b`.
- This was the second harness/evidence-only failure in the same non-dispatch
  scenario family, so the live-test circuit breaker engaged. Static diagnosis
  established that this macOS Python exposes neither `os.fexecve` nor
  fd-backed `os.execve`, `/usr/bin/python3` is a dispatch shim rather than the
  physical interpreter, and its launch environment is not the claimed exact
  two-key boundary. The `.h` retained-Python mechanism is therefore retired.
- Two bounded, non-candidate premise checks then separated the mechanism from
  the production invariant. Direct use of the root-owned physical Command Line
  Tools Python at
  `/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9`
  proved the exact argv, root cwd, two-key environment, and isolated/no-site/no-
  bytecode flags without evaluating any candidate. The physical runtime token
  is
  `0755:0:0:102352:99:e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b:31025f1916d32a47297fe42eae83abed99cfcd1c`.
- A fresh `.20260813.i` attempt-three authority bundle used that direct runtime
  and remained wholly unexecuted. Independent review rejected it because the
  authenticated Node pathname could still be replaced by the same uid before
  `execve`, broadening the promised stub-only boundary. The companion authority
  review also required binding the exact raw Python action/source rather than
  trusting argv placeholders and replacing an initialized-only real-call
  counter with mechanically closed evidence. Those findings are valid and
  pending against `.i`; it is not executable authority.
- Before any third stub-only attempt, the circuit-breaker recovery is now
  freezing and reviewing the smallest generic macOS premise probe: retain an
  authenticated Mach-O object, replace its pathname, and attempt bounded
  `/dev/fd/N` execution. Only a result proving that the retained object, rather
  than the replacement pathname, executed may select that mechanism. This
  probe is explicitly `NOT_AUTHORITY` / `NOT_QUALIFIED` and does not touch the
  candidate, payload, Git, diagnostic, or production targets. The project owner's
  standing approval covers same-boundary harness/evidence repairs and retries;
  manager-authored one-attempt wording no longer manufactures repeated owner
  gates. Overall remains `NOT_QUALIFIED`.

## 2026-08-13 retained-Mach-O premise verdict

- The generic macOS retained-descriptor premise probe ultimately executed from
  frozen, double-reviewed `.20260813.ai` authority after a pre-attempt
  compatibility repair replaced unavailable `os.waitid` with an EOF-first
  `waitpid` lifecycle. Both final reviews accepted with zero findings.
- The bounded test returned trusted terminal classification `EXEC_REJECTED`:
  the isolated `os.execve` call on the retained unlinked Mach-O descriptor
  failed with `EACCES` / `PermissionError` (exit `125`). macOS ran neither the
  retained object nor the replacement pathname object.
- The mechanism is therefore falsified for this host. Retained `/dev/fd/N`
  execution cannot bind the non-dispatch evaluator to previously authenticated
  Node bytes, and the `.i` same-UID Node pathname race remains unresolved.
- The `.ai` attempt receipt is preserved; the official result path is absent;
  no candidate JavaScript, stub, real nested tool, payload, Git, diagnostic, or
  product execution occurred. Overall remains `NOT_QUALIFIED`.
- Do not construct or run a third stub-only attempt on the same pathname model.
  The next gate is an owner decision on a genuinely protected execution
  boundary, such as an administrator-installed native launcher/runtime, or an
  explicit decision to pause this qualification route.

## 2026-08-13 protected qualification-runtime owner direction

- The project owner approved continuing with the remaining high-assurance route after
  the retained-descriptor premise was falsified: design and independently
  review an administrator-protected development qualification launcher/runtime.
- This is development infrastructure only. It is not sigRelay product code,
  does not ship to users, and does not change protocol, message, account,
  privacy, or production-runtime behavior.
- The current approval covers architecture, threat-model, exact installation,
  validation, maintenance, and rollback planning. It does not yet authorize an
  administrator installation, `sudo`, a privileged helper, setuid behavior, or
  any candidate/stub/real-tool/payload/Git/diagnostic/product execution.
- The preferred boundary must run the qualification process as the ordinary
  user after installation. Administrator authority may protect exact runtime
  and launcher bytes at install/remove time only; it must not grant the test
  ongoing elevated privileges.
- Exact next action: produce two independent static designs/reviews, reconcile
  them into one minimal install-and-rollback plan, and present that plan before
  requesting any installation authority.

## 2026-08-13 protected qualification-runtime plan candidate

- Two independent static lanes accepted the root-owned, version-addressed
  development qualification-runtime direction. Both reject protecting only the
  current Homebrew Node executable because its same-UID-writable dynamic
  dependency graph remains executable authority.
- Manager reconciliation selects no custom native launcher: the already-
  approved locally supplied bootstrap and Apple's protected physical Python
  own fixed invocation, lifecycle, and evidence, while a root-owned immutable
  bundle protects the self-contained Node runtime plus exact harness and
  complete candidate bytes.
- The full construction, scriptless package, exact installation sequence,
  rollback/removal, validation ladder, and residual nonclaims are frozen for
  final static review in
  `project/handoffs/m8-023-protected-qualification-runtime-plan-2026-08-13.md`.
- No artifact construction, download, installation, `sudo`, removal, runtime,
  candidate, stub, real-tool, payload, Git, diagnostic, or product execution
  occurred. Overall remains `NOT_QUALIFIED`.
- Exact next action: one fresh independent adversarial review of the reconciled
  plan. `ACCEPT` presents the plan and next meaningful owner gate;
  `REPAIR_REQUIRED` launches a bounded static repair and re-review.

## 2026-08-13 protected qualification-runtime final-review repair

- The first final adversarial review returned six accepted static defects; no
  construction, acquisition, installation, `sudo`, removal, runtime, Node,
  candidate, stub, real-tool, payload, Git, diagnostic, or product action was
  authorized or performed.
- The plan now requires a new byte-exact bootstrap-source authority and a final
  invocation authority rather than inheriting the old probe bootstrap. It binds
  the physical Apple shell/Python identities, exact envelope, fd/session/
  timeout/output lifecycle, terminal grammar, and exclusive publication.
- It now defines the full static and separately probed runtime closure, an
  acyclic payload/manifest/directory digest recipe, and a pre-fetch frozen
  acquisition authority with offline signer/keyring and safe-extraction policy.
- It now requires no-follow mount/ACL/xattr/flag and root-only staging/inode
  continuity gates, exact PackageInfo/payload/BOM agreement, and race-honest
  quarantine/removal semantics with retained receipts and no global no-open
  claim.
- Overall remains `NOT_QUALIFIED`. Exact next action: one fresh independent
  adversarial re-review of the repaired plan. `ACCEPT` returns to the development manager for the
  next meaningful owner gate; any remaining finding receives another bounded
  static repair only.

## 2026-08-13 physical-Python path correction

- Manager verification caught that the CLT convenience path
  `/Library/Developer/CommandLineTools/usr/bin/python3` is a root-owned symlink,
  not the physical regular executable claimed by the repaired plan.
- The plan now binds the previously established physical regular file
  `/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9`
  (`root:wheel`, expected size 102,352) in both the executable path and exact
  `argv[0]`, and explicitly rejects the convenience symlink/shim.
- No acquisition, construction, installation, `sudo`, removal, runtime, Node,
  candidate, stub, real-tool, payload, Git, diagnostic, or product execution
  occurred. Overall remains `NOT_QUALIFIED`; exact next action remains fresh
  independent adversarial re-review of the repaired plan.

## 2026-08-13 protected qualification-runtime second-review repair

- The next independent plan review returned five accepted static defects. This
  bounded documentation repair performed no acquisition, download, build,
  compile, installation, `sudo`, removal, runtime, Node, candidate, stub,
  real-tool, payload, Git, diagnostic, cleanup, or product action.
- Physical Apple-Python authority now covers the exact `sys.path`/importer
  state, all builtin/frozen/filesystem/encoding/extension-module imports and
  resources, types/hashes/protected ancestry, and complete signing/dylib graph,
  with zero user-writable search candidates. A byte-exact prelude must establish
  the non-circular protected-inventory trust transition before filesystem-backed
  helpers; inability reopens a custom-launcher design and creates no authority.
- The protected startup microprobe and candidate evaluation now have distinct
  installed entrypoints, inventories, argv, result leaves, grammars and claims.
  Candidate acceptance additionally requires mandatory-blind-spot-free dynamic
  observation of its exact spawn-through-reap/forced-closure interval for
  images, opens, process/exec and network/DNS/IPC; probe evidence cannot cover
  candidate-only behavior.
- The lifecycle now preserves the unreaped leader through the final possible
  group signal, forbids signaling after reap, ends at a finite post-KILL
  deadline, and classifies missing reap/EOF as `CLOSURE_UNPROVEN` after closing
  bootstrap read fds with explicit survivor/non-revocation nonclaims. A
  potentially reused PGID is never signaled.
- Node release keys now require a separate prior owner-accepted enrollment
  authority binding exact key bytes/fingerprints, independent provenance,
  protected custody and an offline revocation snapshot. Acquisition cannot
  authorize its own keys; absent local enrollment requires an out-of-band
  owner-authorized phase before any fetch.
- Publication now re-resolves the literal parent no-follow against the retained
  device/inode, validates and rereads/hashes the leaf through retained and fresh
  parent descriptors before acknowledgement, and requires the consumer to
  reopen and hash the exact acknowledged receipt. A moved/missing/replaced leaf
  fails closed; acknowledgement alone is never promotable and no durable-
  evidence claim is made.
- Overall remains `NOT_QUALIFIED`. Exact next action is a fresh independent
  adversarial re-review of the repaired plan. `ACCEPT` returns the result to
  The development manager for the next authorized planning gate; `REPAIR_REQUIRED` receives only
  a bounded static successor repair; `OWNER_GATE` is reserved for a genuine new
  owner choice, and infrastructure or source drift fails closed.

## 2026-08-13 protected qualification-runtime third-review owner gate

- The latest fresh review returned five accepted plan defects. This bounded
  static repair changed documentation only. It performed no acquisition,
  download, network, build, compile, execution, Node, candidate, stub, tool,
  payload, installation, `sudo`, cleanup, removal, diagnostic, Git or product
  action.
- A concrete unprivileged macOS observation architecture cannot be frozen from
  the available static evidence. No identified ordinary-user mechanism proves
  pre-exec-through-reap coverage of all descendant images, opens/searches,
  process/exec, network, DNS and IPC with complete attribution and measurable
  zero loss/overflow. The plan now fails closed as
  `UNPRIVILEGED_OBSERVER_NOT_ESTABLISHED`; neither microprobe nor candidate
  invocation authority can exist. Failure coverage is explicit from every
  partially created child through exec failure, rejection, exception, output
  limit, timeout, TERM/KILL, reap/EOF and terminal observer drain.
- The smallest viable next step is an owner decision whether to authorize only
  a separate static privileged-observation feasibility/design phase. It would
  select and review exact physical observer dependencies, privileges,
  configuration, launch/readiness order, target/descendant attribution,
  loss/overflow proof, complete inventory and transcript grammar. It would not
  install, configure, acquire or run anything. Construction of the protected
  Node bundle remains premature until this gate is resolved.
- Enrollment/acquisition now requires a distinct prior owner-accepted,
  root-protected version-addressed downloader/verifier/archive-inspector/
  extractor toolchain. Its complete executable/dylib/import/config/plugin/
  resource/search closure, literal argv/environment/cwd/fd maps, descriptor-
  bound inputs/outputs and exclusive fsynced role receipts must be frozen; no
  checked-but-writable Homebrew/workspace/user tool or ambient trust/key/config
  store is eligible.
- Microprobe and candidate now have disjoint authority/command/inventory hashes,
  nonces, local agent tooling instance/turn dispatch identities and attempt/result leaves.
  Trusted local agent tooling one-shot state is claimed before dispatch and consumed on
  the first launch request. Before spawn, the bootstrap must create, fsync,
  reopen and authenticate the exact `O_EXCL|O_NOFOLLOW` attempt receipt; result
  and acknowledgement bind its inode/hash plus the authority, command, nonce
  and dispatch identity. Preexistence, deletion, replacement, incompleteness,
  repeat or cross-entrypoint linkage is non-promotable. Lost/restarted one-shot
  state and incomplete attempts fail closed; evidence remains honestly non-
  durable.
- Root construction handoff, installation, validation, quarantine and removal
  now share one complete administrative toolchain contract: only enumerated
  physical protected Apple executables and inline physical CLT Python may run;
  privilege transition, signatures/hashes, dylib/import/PAM/config/resource/
  search closure, exact argv/environment/cwd/fds, root-only staged inodes,
  bounded exclusive outputs and a root-protected linked receipt chain are
  mandatory. No user-controlled root tool, pathname substitution or receipt
  deletion is allowed.
- The stale `Current Exact Next Step` that directed four-path Stage-3
  construction is replaced and explicitly forbidden. Overall remains
  `NOT_QUALIFIED` and task status is `OWNER_GATE`; no fresh re-review can
  authorize advancement without the project owner's observation-design decision.

## 2026-08-13 privileged-observation static design authorized

- The project owner explicitly authorized the recommended static feasibility/design
  phase for an administrator-level macOS qualification monitor.
- This authorization is development-infrastructure planning only. It permits
  local and official-document read-only research, two independent design lanes,
  manager reconciliation, documentation of one concrete least-privilege design,
  and fresh static adversarial review.
- It does not authorize acquisition/download, network mutation, entitlement or
  developer-program requests, build/compile, installation, `sudo`, audit-policy
  or system-configuration changes, extension/provider loading, monitor/probe/
  runtime/Node/candidate/stub/real-tool/payload/Git/diagnostic/product
  execution, evidence mutation, quarantine, removal, or cleanup.
- Exact next action: compare concrete privileged macOS mechanisms against the
  mandatory pre-exec-through-reap, all-descendant image/open/process/network/
  DNS/IPC, attribution, and measurable loss/overflow contract; select one
  feasible design or return an honest static blocker; then run independent
  adversarial review before any later administrator-action owner gate.

## 2026-08-13 privileged-observation design reconciliation candidate

- Both independent static design lanes returned `INFEASIBLE`. Protected built-
  in Apple tracing cannot prove exhaustive dyld/DNS/Mach semantics; a purpose-
  built Endpoint Security plus Network Extension plus DNS Proxy composition
  still lacks documented network/DNS delivery-gap, overflow, and terminal-drain
  evidence and remains incomplete for image, lookup-result, and IPC semantics.
- The development manager reconciled both reports into
  `project/handoffs/m8-023-privileged-observation-feasibility-verdict-2026-08-13.md`.
  The candidate rejects installation, entitlement requests, Full Disk Access,
  OpenBSM enablement, and premise probes for mechanisms that cannot satisfy the
  contract statically.
- No acquisition, download, build, compile, signing, entitlement request,
  installation, `sudo`, configuration/TCC change, extension/provider loading,
  monitor/probe/runtime/Node/candidate/stub/real-tool/payload/Git/diagnostic/
  product execution, evidence mutation, removal, or cleanup occurred.
- Exact next action: one fresh independent adversarial review of the complete
  reconciled verdict. If accepted, return to the project owner with the plain-language
  choice between revising this development-test evidence invariant
  (recommended) or preserving absolute all-events attestation and replacing/
  blocking the Node qualification route.

## 2026-08-13 privileged-observation verdict accepted

- One fresh independent adversarial review accepted the exact reconciled
  verdict candidate with zero critical, high, medium, rejected, or pending
  findings. Its frozen SHA-384 is
  `310a37b852e5fe30dad8770125ca226322323bf2d0a22cf30ca905ffb5a75755465e007badf185c7e28b04c06f75ce07`.
- No overlooked current Apple mechanism closes exhaustive, attributable,
  zero-loss, terminally drained observation of all required image, file,
  process, network, DNS, and IPC activity. Building or installing the proposed
  privileged monitor would therefore add invasive development infrastructure
  without satisfying its binding promise.
- M8-023 remains `NOT_QUALIFIED` at a genuine owner gate. The recommended
  choice is to revise only the development-test evidence invariant: preserve
  exact root-protected runtime/harness/candidate bytes and reviewed static
  closure, make dynamic claims only for enumerated event classes with
  measurable delivery, and state all residual nonclaims explicitly. Static
  analysis and exact stubs do not prove arbitrary unobserved Node/V8 behavior.
- The alternative is to preserve absolute all-events attestation, which blocks
  the Node qualification route until a materially different evaluator or
  isolation architecture is selected.
- No entitlement, Full Disk Access, acquisition, build, signing, installation,
  `sudo`, configuration, observer, probe, runtime, Node, candidate, stub,
  real-tool, payload, Git, diagnostic, product, removal, or cleanup action was
  performed or authorized.

## 2026-08-13 hermetic Linux VM feasibility investigation

- The project owner authorized read-only investigation of a real Linux VM as the
  materially different isolation architecture left open by the macOS observer
  verdict. No VM acquisition, construction, boot, or execution was authorized.
- Two independent static lanes returned `FEASIBLE` / `ACCEPT`. Both selected a
  purpose-built Apple Virtualization direct-kernel VM with an exact ARM64 Linux
  kernel and RAM-only initramfs; no disk, NIC, share, vsock, USB, graphics,
  input, guest agent, snapshot, or reuse; and one PID-1-owned bounded output-
  only serial channel.
- The security boundary is the hardware VM and absent capabilities, not
  `node:vm` and not exhaustive internal event observation. Candidate escape
  from its JavaScript realm remains inside an unprivileged, device-starved
  guest. Mutable live initramfs state, hypervisor/guest-kernel/Node compromise,
  side channels, RAM erasure, and supply-chain trust remain explicit nonclaims.
- The exact candidate bytes are portable here because macOS paths and commands
  are inert request data supplied to realm-local stubs. A fresh Linux harness
  must preserve exact Node/V8, request/order/count/poll/terminal semantics while
  replacing only Darwin custody mechanics. No macOS-specific or Linux product-
  support claim follows.
- The development manager reconciled the complete architecture in
  `project/handoffs/m8-023-linux-vm-containment-architecture-2026-08-13.md`
  at frozen SHA-384
  `1609c08f5b8582230b8f9a912b1db67c47f4c1064e911ad1ff85b9810f5ebc255d207ecabc44ecfd77f58a9bbd3b1af0`.

## 2026-08-13 hermetic Linux VM architecture accepted

- One fresh independent adversarial review reproduced the frozen SHA-384 and
  returned `ACCEPT_STATIC_ARCHITECTURE` with zero critical, high, medium,
  rejected, or pending blocking findings. Its acceptance is recorded in
  `project/handoffs/m8-023-linux-vm-containment-architecture-review-2026-08-13.md`.
- One non-blocking construction note remains: the future exact contract must
  enumerate every Apple VM device-array API property by name rather than rely
  on blanket wording. The accepted architecture already requires all optional
  arrays empty and the complete configuration frozen.
- M8-023 remains `NOT_QUALIFIED` at one owner gate: accept or reject Linux Node
  v22.23.1 as semantic authority for this platform-neutral stub-only JavaScript
  behavior. The development manager recommends acceptance. This is development evidence only,
  not Linux support or Darwin qualification.
- No acquisition, download, key enrollment, construction, compilation,
  signing, installation, administrator action, entitlement/configuration
  change, VM creation or boot, Node/candidate execution, evidence mutation,
  cleanup, commit, or push occurred or is authorized by this review.

## 2026-08-13 Linux Node semantic authority accepted

- The project owner accepted exact Linux Node v22.23.1 semantics as the development-
  evidence authority for the one byte-exact, platform-neutral, stub-only
  JavaScript construction test. This does not establish Linux product support
  or any Darwin-specific behavior claim.
- The project owner's proposal to use a hermetic Linux VM materially changed the
  qualification architecture: it replaces an infeasible promise to observe
  every internal action with a hardware-isolated environment that removes the
  host, network, persistence, and real-tool capabilities the test must not
  exercise.
- This acceptance authorizes only the exact static construction-design phase:
  two independent host/guest design lanes, the development manager reconciliation, and a fresh
  adversarial review. It does not authorize acquisition, download, key
  enrollment, build, compilation, signing, installation, administrator action,
  entitlement/configuration changes, VM creation or boot, Node/candidate
  execution, evidence mutation, cleanup, commit, or push.
- Overall remains `NOT_QUALIFIED`. Exact next action is to freeze the complete
  host-runner and guest-image construction contract and submit that frozen
  contract to a fresh independent adversarial review.

## 2026-08-13 Linux VM static construction-plan reconciliation

- Two independent read-only lanes derived the macOS-host and Linux-guest
  construction requirements. The host lane found no critical/high static
  architecture flaw. Its `OWNER_GATE` disposition is stale and rejected
  because the project owner had already accepted Linux Node v22.23.1 semantic authority.
- The guest lane correctly returned `REPAIR_REQUIRED`: exact source identities,
  a complete kernel config, Node's Linux loader/resource closure, PID 1,
  deterministic initramfs writer, Linux harness, policies, manifests, and
  failure grammar do not yet exist and cannot be called build-authorizable.
- The development manager reconciled both lanes in
  `project/handoffs/m8-023-linux-vm-static-construction-plan-2026-08-13.md`.
  The plan selects official Linux 6.18.44 LTS and Linux ARM64 Node v22.23.1
  release candidates, enumerates all 13 Virtualization.framework device-array
  properties, and freezes the host/guest work and later authority gates.
- No acquisition, archive download, trust-root enrollment, build, compilation,
  signing, installation, administrator action, entitlement/configuration
  change, VM creation/boot, Node/candidate execution, evidence mutation,
  cleanup, commit, or push occurred or is authorized.
- Exact next action: freeze the plan hash and run one fresh independent
  adversarial review. Overall remains `NOT_QUALIFIED`.

## 2026-08-13 Linux VM static construction-plan first review

- The fresh reviewer reproduced frozen SHA-384
  `128d13e8ef8a733a5b415e9082279f208d12961434a7e3c2ac5125577cea1e420f734d0df6d738d861f593075754b22e`.
- It returned zero critical/high findings and one medium wording defect: the
  plan called serial the sole guest-to-host channel even though VM lifecycle
  state is also deliberately observable by the host.
- The plan now narrows that claim to the sole byte/content channel and states
  that lifecycle observation is a bounded, non-result control signal that can
  never produce acceptance alone. No security mechanism or authority scope
  changed.
- Exact next action: hash the repaired plan and run one fresh independent
  re-review. No acquisition, construction, installation, VM boot, execution,
  evidence mutation, cleanup, commit, or push is authorized.

## 2026-08-13 Linux VM static construction plan accepted

- A fresh independent re-review reproduced repaired plan SHA-384
  `06278380f2510de61f449a9f52dbc83f9dddfec15f75168056c04aa18e4f8e4ef90f5cbfe8a0a6c094e0bf72724b4543`
  and returned `ACCEPT_STATIC_PLAN` with zero critical, high, medium, rejected,
  or pending findings.
- The acceptance is recorded in
  `project/handoffs/m8-023-linux-vm-static-construction-plan-review-2026-08-13.md`.
- M8-023 remains `NOT_QUALIFIED` at a genuine owner gate. The recommended next
  phase enrolls official Linux/Node trust roots, acquires the exact signed
  archives, writes/builds the development-only VM components, and performs two
  independent static reviews.
- That phase would use network downloads and create local source/build
  artifacts, but would not authorize `sudo`, protected installation,
  entitlement/configuration changes, VM creation/boot, Node/candidate
  execution, premise probes, evidence mutation, cleanup, commit, or push.

## 2026-08-14 Linux VM source construction authorized

- The project owner explicitly authorized the recommended development-only source
  construction phase: independently enroll the exact official Linux and Node
  release trust roots, download and verify the frozen Linux 6.18.44 and Linux
  ARM64 Node v22.23.1 release artifacts, and create the reviewed local source
  and build artifacts for later independent static review.
- This authority permits the expected network downloads and local construction
  files. It does not authorize `sudo`, protected installation, entitlement or
  system-configuration changes, VM creation or boot, Node/candidate execution,
  premise probes, evidence mutation, cleanup, commit, or push.
- Exact next action: a bounded implementation worker constructs the acquisition,
  verification, host-runner, kernel-config, PID-1, deterministic-initramfs,
  harness, manifest, policy, schema, and reproducible-build closure from the
  accepted static plan. The development manager then verifies the artifact inventory and starts
  the two required independent static reviews.

## 2026-08-14 Linux VM source-construction checkpoint and verifier gate

- Acquisition preserved 26 exact upstream files (185,618,146 bytes), including
  Linux 6.18.44 and Linux ARM64 Node v22.23.1. Both archives match the frozen
  SHA-256 values and their acquired checksum-envelope lines, and both pass XZ
  integrity checks. No archive was extracted or executed.
- Supply-chain acceptance correctly stopped because this Mac has no trusted
  OpenPGP verifier. The Linux detached signature, Linux checksum-envelope
  signature, Node checksum-envelope signature, signer/subkey fingerprints,
  expiry, and revocation state therefore remain unverified. Hash agreement
  alone is not accepted as authenticity.
- The archive-independent construction lane preserved 29 source/contract files
  under `tools/m8_023_linux_vm_qualification/`. Manager independently repeated
  the exact inventory, Python AST, plist, shell, Swift parse-only, portable C
  syntax, and diff-whitespace gates; all passed. Archive-derived builds remain
  absent.
- Exact owner gate: authorize installing Homebrew `gnupg` as development-only
  signature-verification tooling. Current Homebrew dry-run selects GnuPG 2.5.21,
  twelve dependencies, and a `ca-certificates` upgrade; it requires no `sudo`.
  Automatic Homebrew cleanup will be disabled. After installation, verification
  uses only a fresh isolated temporary keyring against preserved bytes.
- This gate does not authorize VM boot, Node/candidate execution, protected VM
  installation, product changes, cleanup, commit, or push.

## 2026-08-14 standing tooling authority and verifier continuation

- The project owner authorized all ordinary development/verification tooling needed
  for this already-approved workflow and explicitly asked not to approve each
  dependency individually. This standing authority covers Homebrew GnuPG and
  its ordinary dependencies/upgrades on the dedicated macOS development host.
- The development manager must continue automatically through installation, isolated offline
  signature/key verification, and the already-approved local construction and
  static-review phases. Automatic Homebrew cleanup remains disabled.
- This standing tooling authority does not expand M8-023 into VM boot,
  Node/candidate execution, protected VM installation, destructive cleanup,
  commit, push, persistent daemon/system-extension installation, shipped
  product dependencies, or a materially new product/security boundary.

## 2026-08-14 upstream trust accepted; construction resumed

- Homebrew GnuPG 2.5.21 and its dependencies are installed and validated.
  Homebrew was updated from 6.0.12 to 6.0.17 to repair the new
  `ca-certificates` post-install DSL mismatch; the certificate hook then passed.
  Automatic cleanup remained disabled and no broad package upgrade occurred.
- Linux 6.18.44's streamed uncompressed tar verifies under Greg
  Kroah-Hartman's exact primary fingerprint
  `647F28654894E3BD457199BE38DBBDC86092693E`.
- Kernel.org's checksum envelope verifies under the independently enrolled
  checksum-autosigner fingerprint
  `B8868C80BA62A1FFFAF5FDA9632D3A06589DA6B1`; official kernel.org WKD and an
  independent Ubuntu exact-fingerprint snapshot have identical canonical key
  bytes. Its authenticated Linux archive hash matches the preserved archive.
- Node's checksum envelope has `VALIDSIG` under Rafael Gonzaga's exact primary
  fingerprint `890C08DB8579162FEE0DF9DB8BEAB4DFCF555EF4`; it was signed before
  that key's later expiry. Its authenticated ARM64 archive hash matches.
- The development manager independently repeated all three signature and archive-binding checks
  from a fresh explicit keyring. Ambient `~/.gnupg` remains absent.
- Trusted extraction and archive-derived local construction may now resume.
  VM boot, Node/candidate execution, protected installation, cleanup, commit,
  and push remain outside authority.

## 2026-08-14 frozen Linux VM final-image construction candidate

- Fresh family `final-d` closes the six bounded construction repairs. Earlier
  `integrated-a`, `final-b`, and `final-c` families remain preserved but are
  explicitly excluded from authority.
- Two clean normalized Linux 6.18.44 kernel builds are byte-identical at
  5,163,016 bytes, SHA-384
  `b7cbc05d7ddf29a40660966a29c4296607a340819f28272e4350231aadd544e144205cb9a4a5bd6e549a556b0112e278`.
- Two strict static ARM64 PID 1 builds are byte-identical at 53,584 bytes,
  SHA-384
  `bfe40933574f03fa66478ede32453622167fd7dfec39354c85a8617a5913684969b78d54c1ab2b003f7038f01fae5e1a`.
- Two deterministic initramfs archives are byte-identical at 127,134,460
  bytes, SHA-384
  `0e8a553328e3448ef00740a83a3f8dfbb070a02814f05d3a3cbfb3b38d17eb0a4f4a1593edb9ce26e6d3c80ed074939a`.
- Construction readers now require caller-frozen document SHA-384 values,
  retain descriptor custody, reject pathname replacement/reopen races, and
  verify output bytes through retained descriptors. The authority chain is
  acyclic, and the complete `newc` archive received an independent static
  member/header audit.
- Canonical construction handoff:
  `project/handoffs/m8-023-linux-vm-source-construction-2026-08-14.md`,
  SHA-384
  `20ad7c1824db1a911300ceffbb2973d5108285c07066391ad9f0a2fc9ef0120b9209c0b3c96eff8c5e70fdfae4429256`.
- The candidate is now under two independent read-only static reviews:
  kernel/toolchain/source provenance and image/runtime/manifest/custody.
  No VM, Node, PID 1, harness, candidate, payload, or premise probe has run.

## 2026-08-14 final-d independent-review disposition

- Both independent reviews returned `REPAIR_REQUIRED`; `final-d` is rejected
  and remains unexecuted. There are eight unique pending findings, with no
  rejected or disputed finding.
- High: the kernel's nominally empty built-in initramfs actually substituted
  upstream `usr/default_cpio_list`, adding undeclared `/dev/console` and
  `/root`; PID 1 would therefore fail closed before Node.
- High: the accepted toolchain contract remained pending and did not bind the
  full compiler/linker/host-tool/resource/SDK closure or a build-time complete
  extracted-and-patched source-tree receipt.
- High: deterministic archive publication lacked one final pathname-to-retained
  descriptor identity check after hashing the completed 127 MB output.
- High: the frozen terminal-result schema disagreed with both PID 1's emitter
  and the Swift parser, and the planned grammar artifact was absent from the
  image.
- Medium: avoidable local networking options remained enabled; the correct
  claim is no external NIC/protocol path, not no protocol family, because
  dependency-only `CONFIG_NET` still provides internal netlink/genetlink.
- Medium: character-device inventory rows omitted `st_rdev` major/minor, so
  PID 1 could not prove `/dev/hvc0` is 229:0 and `/dev/null` is 1:3.
- Medium: accepted ELF inspection receipts still named excluded `final-b`
  paths even though the bytes independently matched.
- Medium: safe extraction lacked retained ancestor-directory custody, and the
  accepted builds were not temporally bound to a complete extracted-tree
  receipt under the same-UID race model.
- One consolidated fresh-family repair is active. It must close all eight
  findings, rebuild two fresh kernels, PID 1 binaries, and initramfs archives,
  then pass two new independent reviews before any VM boot gate.

## 2026-08-14 final-k rereview disposition

- Fresh `final-k` closed the eight `final-d` findings at current-byte level and
  reproduced two kernels, PID 1 binaries, and initramfs archives. Two new
  independent reviews nevertheless returned `REPAIR_REQUIRED`; `final-k` is
  rejected and remains unexecuted.
- Critical: source/tree receipts end before compilation and the source remains
  writable by the adversarial UID. A same-UID process could transiently alter
  compiler inputs during both builds and restore them before later receipts.
  Fresh construction therefore needs continuously protected source/config/tool
  authority over receipt -> build A -> receipt -> build B -> final receipt.
- High: the actual Kbuild command graph invokes unbound `/usr/bin/xargs`, and
  Clang opens a distinct same-UID-writable implicit configuration path under
  `/opt/homebrew/etc/clang/` that was not protected as consumed.
- High: terminal grammar/schema/PID 1/Swift still disagree on failure frames
  and the 1024-byte child-output bound.
- High: several constructors still self-declare input hashes instead of
  requiring caller-frozen size/digest authority for every input.
- High: ELF inspection and several other publishers close their output
  descriptor before incomplete pathname revalidation, leaving same-UID
  replacement windows.
- Medium: the static receipt traversal lacks retained ancestor custody, skips
  symlinks rather than rejecting them, and did not scan every rejected family.
- Medium: the construction authority binds 43 of 46 source files, omitting the
  three patch sources.
- Medium: policy evidence still says “no protocol family” despite unavoidable
  internal AF_NETLINK/genetlink and related dependency-only kernel state. The
  accurate claim is no NIC, routable protocol stack, namespace, VSOCK, or host
  transport.
- Low: the final newc audit omits several trailer header-field checks.
- A bounded source-level repair and protected-build-custody design is active.
  No administrator mutation will occur until the exact minimal reversible plan
  is frozen and its authority is clear.

## 2026-08-14 protected-build custody owner gate

- All source-repairable `final-k` findings are closed in a frozen 47-file
  qualification source set. Static source, Python, JSON/plist, shell, Swift,
  portable C, and diff-whitespace gates pass.
- The remaining critical condition is continuous temporal custody during the
  compiler-read interval. The normal account cannot prove this against another
  process with the same UID; pre/post hashes are insufficient.
- The selected least-invasive development-only route creates one temporary
  hidden non-login `_sigrelaybuild` identity, one root-owned read-only HFSX
  input/staging image, and one separate protected output image. Two foreground
  compile-only builds run without network access; root then freezes each output
  and produces protected receipts. No daemon, extension, privacy permission,
  security disablement, VM boot, target execution, signing, product install,
  commit, push, or cleanup is included.
- The exact plan is
  `project/handoffs/m8-023-linux-vm-protected-build-custody-plan-2026-08-14.md`,
  SHA-384
  `72b86ac34dddd17394acef88d76d028cdccb98b9f9889700a4cb24b0d2c5538a61ba10e0cdd2cf58d0bd40a62059d518`.
- A separately frozen installer must still be constructed and independently
  reviewed before any recorded `sudo` invocation. Exact rollback kills only
  the verified temporary UID, detaches only identity-matched images, deletes
  the temporary account, and moves the dedicated staging/installer artifacts
  recoverably to the project owner's Trash.
- Owner gate: authorize designing/reviewing and then executing this one exact
  administrator transaction for the two compile-only builds. Later VM boot,
  Node/candidate execution, signing/install, and cleanup remain separate.

## 2026-08-14 protected-build custody authorization

- The project owner explicitly authorized the exact development-only protected-build
  custody transaction recorded above and in the frozen plan. This authorizes
  constructing and independently reviewing the exact installer, then using it
  for the temporary `_sigrelaybuild` identity, protected HFSX input/output
  staging, and two network-denied compile-only builds.
- The installer must remain unexecuted until its complete bytes and SHA-384 have
  passed independent static review. Any review finding requires a fresh bounded
  repair and independent re-review before administrator execution.
- Authority remains excluded for VM boot, Node/PID 1/harness/candidate/payload
  or premise execution, signing, product installation, commit, push, or later
  cleanup/removal. M8-023 remains `NOT_QUALIFIED` while construction begins.

## 2026-08-14 protected-build installer construction checkpoint

- Fresh unexecuted installer candidate
  `.m8-023-linux-vm-protected-build-installer.final-m` is 18,936 bytes at
  SHA-384
  `0fa03d20ae726bd31aab8e60469c4e28dcbede3da7c26f4064d37a5761c43af004c02f0343dc9d73b92d84576899d53e`.
- Its exact protected build driver is 13,617 bytes at SHA-384
  `0cdeb19ad32da06b7a28433cc8e176c4a98359f0f20358f215dd87302813342a0e9c36c9321b9d71f61932d67678f029`.
  The frozen per-entry protected-input authority contains 210,825 rows and
  70,206,774 bytes at SHA-384
  `4f78c4bc2e79b16bae554e2786aca596b59b4aa6288ce136dbd2b2d53a5d2b2be882adbd14af4f99e5da5d5d0d909c36`.
- Static-only gates passed: installer and driver `sh -n`; seven embedded Python
  heredocs parsed by `ast`; the authority/static verifier reproduced the exact
  row count and digest; direct Python source AST checks and `git diff --check`
  passed. The installer and driver were not executed.
- The candidate implements the fixed hidden UID-502 identity, collision and
  readback preflights, distinct HFSX input/output images, descriptor/no-follow
  source capture, root-owned read-only protected input, exact copied LLVM/LLD/
  make/coreutils/GNU sed/Zig/zstd and Apple CLT resources, two UID-isolated
  network-denied output-only builds, Clang `--no-default-config`, `.cmd` and
  nested-script/xargs closure, post-build UID sweeps, A/B byte comparison,
  protected receipts, false execution flags, and recoverable exact-scope Trash
  rollback.
- Disposition remains `UNEXECUTED` / `NOT_QUALIFIED`. Two fresh independent
  static reviews of this exact installer/driver/authority family are required
  before the previously authorized first `sudo` installation command.

## 2026-08-14 protected-build final-m rejection and final-n repair checkpoint

- Two independent static reviews rejected the preserved `.final-m` family.
  Every finding is accepted; none is disputed. `.final-m` remains unmodified
  and unexecuted at its recorded hashes. The fresh repair family is `.final-n`.
- `.final-n` binds the exact accepted `linux.e/linux-6.18.44` source and
  semantically reproduces all 97,249 entries in each identical accepted
  before/after frozen-tree receipt. The extraction/patch and kernel-pair
  authorities also bind that exact source root and the exact accepted config
  and empty built-in-cpio list.
- The new authority contains 229,687 rows and 78,567,390 bytes at SHA-384
  `b362f66d1f53a32da86e8d65a2384e3645040abacfb3538da6608acb6b8a86eccc5371e6d30bbffdd0586e08b3696df9`.
  Its mechanical 4 KiB allocation is 9,195,270,144 bytes, reviewed headroom is
  2,298,817,536 bytes, and the selected input-image capacity is 17,179,869,184
  bytes (16 GiB). The escaping CLT `usr/bin/crashlog` symlink is excluded only
  at its exact reviewed target; every retained protected symlink is contained.
- Exact fresh source artifacts are: installer 44,159 bytes at SHA-384
  `6fba8558e6d8c19b8096b52061a33120ad5048a0ce01636121dca434cd9188dc0ed89d81930e1bd8f1d5908799177bde`;
  driver 10,871 bytes at
  `f56932d17ec51c6afc1946c173e239f5d6ccc95bfed80a72ff9c44638d670e6c0459ef31fa24d7c31e13bc42125ea3e8`;
  receipt helper 15,812 bytes at
  `f673e395af63937ff72d7e68c05cdce5691202cd40889dcad865e0cf65cbd64356a8108155178f3daad741374dc46e38`;
  authority generator 15,845 bytes at
  `a04230e51b6160588efba76bbe3a860d4ff31585c848572fee40a60b8c4fb39eb9faf46f275c1893f0f0dee477747b62`;
  and plist fixtures 3,656 bytes at
  `08f1e47226b946113681962d801217d768622fb1360e80fc98380cff60dc81ef907c1d77cdfebcaca876346212e4f89c`.
- Critical/high repair mapping: the installed root-protected polyglot normalizes
  cwd/environment before isolated `python3 -I -S -B`, closes/verifies inherited
  descriptors before implementation imports, and uses only `plistlib.loads`;
  a self-hashed root journal checkpoints mutations/signals/partial account
  creation; UID/name uniqueness and zero-UID-502 gates precede account creation
  and launch; HFSX/mount/backing/device/owner/write contracts are journal-bound;
  rollback uses the journal and retained Trash dirfds with no-replace
  `renameatx_np(RENAME_EXCL)` plus no-follow descriptor chown; protected CLT
  bison/flex/Python and Homebrew GNU sed/coreutils sha1sum closures replace live
  aliases; and the sandbox grants no network or Mach lookup, exact protected
  executable paths, and only a bounded generated-host-tool subtree.
- Receipt repair mapping: the quote-aware recursive `.cmd` parser replays the
  accepted 1,175-file graph with 1,174 assignments and zero failures; receipts
  are created only after driver exit, exact-account/zero-process checks,
  descriptor-relative root ownership/write freeze, and a complete retained
  rescan. Every output entry records type/mode/UID/GID/link count/size/hash or
  link target, generated host tools and the full command graph; A/B equality
  compares every corresponding entry and canonicalizes only the exact A/B
  build-root text in otherwise complete bytes.
- Static-only gates passed: installer Python AST and shell-bootstrap parse;
  driver `sh -n`; authority semantic/capacity verification; XML/binary/
  non-seekable plist and recovery fixtures with strict boolean typing; exact
  `.cmd` replay; physical-tool/crashlog-negative checks; and diff whitespace.
  The temporary source name
  `.m8-023-linux-vm-protected-build-installer-payload.final-n.py` was not
  deleted: after its shell/Python bootstrap was added, it was renamed in place
  to `.m8-023-linux-vm-protected-build-installer.final-n`, whose bytes are the
  final installed-script candidate. Three superseded authority generations are
  preserved as `.superseded-a`, `.superseded-b`, and `.superseded-c`.
- No installer, build tool, VM, Node, PID 1, harness, candidate, payload,
  premise probe, or produced target was executed. No administrator/account/
  image/mount/network/package/install/rollback/cleanup/deletion/commit action
  occurred. Disposition remains `UNEXECUTED` / `NOT_QUALIFIED`; two fresh
  independent reviews of this exact `.final-n` family are required before the
  frozen installed destination may be invoked.

## 2026-08-14 protected-build final-o construction and exact blocker

- A fresh `.final-o` static family was constructed without modifying any
  `.final-m` or `.final-n` byte. It closes the source-level final-n findings
  except for one exact execution-authority condition described below. It is
  therefore **not review-eligible and must not be installed or executed**.
- Exact fresh artifacts are: installer 64,721 bytes at SHA-384
  `adb0830165ff05e7ffe293eb23847635ea4c4b4e1f62d65240027180a573dd28f6ea667fb3756e6c90e292d5b0743380`;
  driver 11,763 bytes at
  `fafbefd4e0d8e072a9961b33a765b9c39f5a8f92a517c7fbeca337a0bf7a87d82d47352eefd349a469d30d7e27dda44d`;
  receipt helper 20,612 bytes at
  `4c0beefc130ebbd95d391537bea9956d4400992dfe2e4b725c300b63865034f7c3abd0127c18bf17762502140a79a900`;
  authority generator 17,341 bytes at
  `5b179c55b5b561b523ea91542a0c8fdc93055eab5459438192855f8ccf4973b71ecdf3abe8bd3827fbcf90223f5ec73f`;
  plist fixtures 3,656 bytes at
  `6ebe0dc6b4b0782089f7d19a0f2125ab0eb491e59379fd1107884358b45cbce9be731019c109ba7856a88310bba8d7bf`;
  focused fixtures 12,195 bytes at
  `00ba2b56ec462f0bfabdce570f046848e186485bcf0b9db0830d1a368999b342f3478b93d4673a8be365e805d4de48da`;
  execution authority 2,311 bytes at
  `1b2d5360f99189be6be847595dcc1749e254cff34d50a0c74a6b1f5319cae14d44500d240d0d2715164482c18b90d91e`;
  and final transformed config 46,874 bytes at
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The composed protected-input authority contains 229,689 rows and 78,567,836
  bytes at SHA-384
  `335f0e482892608c78ddfff2ddf2aece45f1a47a3555211d2cb41d7c2f1910f0d18a6f794f128c42ed92e6eecc707cb5`.
  Its exact 4-KiB allocation is 9,195,294,720 bytes, reviewed headroom is
  2,298,823,680 bytes, and selected capacity remains 17,179,869,184 bytes
  (16 GiB).
- Closed source mappings: one child-side POSIX transition performs
  `setgroups([]) -> setgid(20) -> setuid(502) -> execve(sandbox-exec)`, with
  driver UID/GID/group readback; input/output sizes use exact 33,554,432 and
  50,331,648 512-byte sectors plus imageinfo/whole-media/HFSX capacity checks;
  build lifecycle is try/finally with exact-account revalidation, UID-502-only
  termination, foreground reap and zero-process proof; and install success
  retains the exact account and protected artifacts for separate rollback.
- Crash recovery mappings: self-hashed intent/completion journal records cover
  partial account attributes, image create, mountpoint, attach/detach and both
  Trash moves; reconciliation filters one exact image from multi-image plist
  state, accepts already-completed detach/rename only after exact verification,
  separates stable sparse backing identity from mutable allocation, publishes
  journal temp state replay-safely, ignores mutable stage link count, explicitly
  chmod/verifies the 0701 bootstrap marker, and mirrors the journal into a
  root-protected xattr on the exact authorized installer through both Trash and
  ownership boundaries. Trash uses retained dirfds, nofollow identity,
  `RENAME_EXCL` and descriptor ownership transfer.
- Other closed mappings: DirectoryService Search policy must be exactly the
  sole `/Local/Default` node before all-account uniqueness is trusted; live
  `/opt/homebrew` and CLT roots are rejected without rejecting protected mount
  components; A/B root/cwd/TMPDIR/argv fields are canonicalized before
  `construction.sha384`; final transformed config bytes are built before and
  included directly in authority; a root protected-input receipt binds every
  destination and is descriptor-revalidated before A, before B and after B;
  output traversal is retained-dirfd/no-follow with pre/post-fstat hashing;
  generated host tools include scripts, arch and usr paths; complete normalized
  command/nested-script authority and frozen output trees are compared.
- Passing static gates: focused structural fixtures across all requested
  categories; authority semantics/capacity; 1,175 `.cmd` files and 1,174
  assignments with zero parse failures; XML/binary/nonseekable plist and strict
  boolean fixtures; five Python ASTs; installer shell bootstrap; driver
  `sh -n`; and diff whitespace.
- Exact blocker: the accepted immutable `linux.e` graph records an executable
  edge to absolute `/bin/false` in the arm64 VDSO relocation-failure branch,
  but this host has no `/bin/false` (`/usr/bin/false` exists). The strict
  manager gate therefore returns
  `STRICT_EXECUTION_AUTHORITY_FAIL uncovered=['/bin/false'] absent=['/bin/false']`.
  Adding an absent executable to Sandbox would violate the required
  existence/type/no-symlink gate; silently mapping an absolute path to
  `/usr/bin/false` would not execute the frozen graph; creating `/bin/false` is
  outside authority/system integrity; and patching the accepted Linux source
  would require new owner authority and new accepted source receipts. The
  structural fixture records it only as a required-absent failure sentinel and
  does not constitute strict graph-coverage closure. Construction stops here
  rather than weakening finding 5.
- No installer, driver, build, rollback, VM, Node, PID 1, harness, candidate,
  payload, premise probe or produced target executed. No sudo, account, image,
  mount, network, package, installation, cleanup, deletion, commit, push or
  secret access occurred. Disposition is `STATIC_BLOCKED` / `UNEXECUTED` /
  `NOT_QUALIFIED`.

## 2026-08-14 protected-build final-p selected-graph sentinel closure

- `.final-p` is a fresh static successor family. Every `.final-m`, `.final-n`
  and `.final-o` byte remains unchanged. The final-o blocker is closed without
  globally subtracting an absent executable: the authority now binds exactly
  the accepted `kernel-build-o` graph (1,175 `.cmd` files and 1,174
  assignments), its exact 27 positive executable templates, and one separately
  enumerated negative failure edge.
- The negative edge is exactly `/bin/false` in
  `arch/arm64/kernel/vdso/.vdso.so.dbg.cmd`, assignment
  `savedcmd_arch/arm64/kernel/vdso/vdso.so.dbg`. Its complete command-file and
  assignment-context hashes, exact conditional segment, source origin
  `linux.e/linux-6.18.44/lib/vdso/Makefile.include` lines 9-18 at SHA-384
  `7ed11c7c3a420c81ecf0bd2d950d39272ff1a160e10c1e5a15e806664573a1bc7551fbae4051ec572aa8a93a4823fb4e`,
  and Kbuild `set -e` wrapper `scripts/Kbuild.include` lines 152-153 at SHA-384
  `2e744f7c27461c2c41cfad1b18bc1f404b84d6d3e240e50436db2c24e5dad9bd03a94a078b0989c8e7c68eed40dcf9c5`
  are all pinned. If the branch is reached, the absolute lookup failure remains
  terminal/nonzero and fail-closed.
- `/bin/false` and `/usr/bin/false` are excluded from both execution templates
  and Sandbox process-exec clauses; the accepted absolute edge is never mapped
  or aliased. The temporary account's independently frozen non-login shell
  attribute remains `/usr/bin/false`, but it is not an execution-template
  mapping for the graph edge. The installer requires exact
  `lstat("/bin/false") == ENOENT` before account mutation, before build A,
  before build B, after B, and after receipt/graph validation; receipt graph
  parsing repeats the absence proof while validating each graph.
- Strict closure is positive equality, not a global sentinel exception. All
  positive selected-graph edges must equal the exact selected authority and
  the negative list must contain exactly the one pinned occurrence. Extra,
  missing, relocated, reassigned, reworded or context-changed occurrences fail.
  Source-digest drift, unexpected path existence, Sandbox enrollment, loss of
  the Kbuild `set -e` wrapper, or loss of terminal-failure behavior also fail.
  Broader historical `/bin/false` occurrences outside the exact selected graph
  are not enrolled.
- Exact canonical artifacts are: installer 65,956 bytes at SHA-384
  `e0579182d41f5425a07080dc1d49093eef4981bc665d8ac2a5ed3d2f269eba2b0b6643d9050f8f25c95c1a3e2f4bbaf7`;
  driver 11,763 bytes at
  `a453dfd055e660367f46e72c3e10583a9bad2194c8a115ad5fe5447128df12d5bf853cac1c558695b32186118efd1291`;
  receipt helper 30,749 bytes at
  `e463e4b10413f18e4b488622ea71b4fe1cdefb9839bd443116d8dcd6c03fb75999a44d78dab773e76ca4cbbed3bbaf04`;
  authority generator 17,341 bytes at
  `5018c7940bb3a6f0facf7dbdeb07ce6d3e3d22c3ddaa1ac8c8e5877718d941d3979cdd660bb805c5afa2fd94fc251f5c`;
  plist fixtures 3,656 bytes at
  `aff6aa5816a91cc99e5d4cd1492dff11cc984187a8ee0da468f299402c7828c1876bd306780d2242e7d8ab8e4464bfbb`;
  focused fixtures 18,896 bytes at
  `e716a9bbd7a665da124b079aa5e263334f6b5c932807a048a69374930a49590e71681c9dcf161af355a7dd0d5d684e2a`;
  execution authority 6,230 bytes at
  `e7052ca68cf42e0886589efa116d1ff5fe1ee27d8a6a44b7f18efd2e26b9a909cbafa02e8c2495cacc14c32c9548381f`;
  transformed config 46,874 bytes at
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`;
  and protected-input authority 229,689 rows / 78,567,836 bytes at
  `5cb928adc97e7c284f71403d7c66722639b89a560d7b65c45d2e648bc01c0b984ab6bd9649d6bd0a3150a4f561e04a0f`.
  Its exact allocation is 9,195,315,200 bytes, headroom 2,298,828,800 bytes,
  and selected capacity 17,179,869,184 bytes (16 GiB).
- Passing static gates: `FINAL_P_STATIC_FIXTURES_PASS` with all final-o fixture
  categories plus the negative mutation family;
  `STATIC_AUTHORITY_PASS rows=229689 capacity=17179869184`;
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`;
  XML/binary/nonseekable/recovery/strict-boolean plist fixtures; five Python
  ASTs; the exact 14-line shell bootstrap; driver `sh -n`; execution-authority
  JSON shape/exclusion; and `git diff --check`. Whole-file `sh -n` is not an
  applicable gate for the shell/Python polyglot because it intentionally
  reaches Python syntax after the bootstrap; the isolated bootstrap gate passed.
- Two intermediate authorities are preserved rather than deleted:
  `.final-p.superseded-a.tsv` at SHA-384
  `788e16dd15772efb1cd71464e9a14a557e22657b9c2d281522e4e8fd48a32d7bae9923ec986a35c21a3faa084e5e7fc5`
  and `.final-p.superseded-b.tsv` at
  `2fe044a480c357c295b385628f1b35219d0c3cc532e65b1bd2023cd1687b4ce65065441011ddfec7b38b4f328cdfdb57`.
  A first add-file batch also resolved against the local agent workspace rather
  than the repo and left eight noncanonical, unenrolled static copies there;
  they were not deleted under this phase's no-cleanup constraint.
- No installer, driver, build, rollback, VM, Node, PID 1, harness, candidate,
  payload, premise probe or produced target executed. No sudo, account, image,
  mount, network, package, installation, cleanup, deletion, commit, push or
  secret access occurred. Disposition is `STATIC_CONSTRUCTED` / `UNEXECUTED` /
  `NOT_QUALIFIED`; freeze this exact family for two fresh independent static
  reviews before any authorized administrator transaction.

## 2026-08-14 protected-build final-q complete runtime and recovery repair

- `.final-q` is a fresh static successor; every `.final-m`, `.final-n`,
  `.final-o`, and `.final-p` byte remains preserved. It incorporates all
  accepted final-p review findings without executing the installer, driver,
  build, rollback, premise, or any produced target. The installed recovery
  entry is now the exact root-protected `.final-q` path only; code is never
  executed from user-writable Trash.
- Runtime execution closure is no longer inferred from `.cmd` files alone.
  The execution authority binds a separate 67-path runtime manifest: the exact
  27 positive selected-graph paths, all direct driver/system tools, 12 exact
  source scripts, eight generated host tools including `scripts/kconfig/conf`
  and `scripts/sorttable`, and seven interpreter-consumed digest-only nested
  scripts. The complete 1,175-file / 1,174-assignment command manifest binds
  every normalized assignment name and command hash; one changed assignment
  fails the fixture. Bare `rustc`, the protected CLT `git` probe, the exact
  `/bin/false` VDSO failure edge, fortify `gtee`, and external Zig
  clang/ld/self-recursion paths remain separately enumerated, unenrolled
  negative edges. Exact config-disabled/nonreached groups are recorded.
- The Homebrew loader graph is protected as well as its executable graph.
  After rejecting hostile inherited state and every live `/opt/homebrew` or CLT
  component, the driver exports one exact protected `DYLD_LIBRARY_PATH` for
  all Homebrew executions. It contains LLVM, LLD, zstd, and GMP in fixed order.
  Ten unique physical non-system dylib leaves and their SHA-384 identities are
  bound; this includes the independently found Coreutils `gexpr` dependency on
  GMP. Zig's `clang` and `ld.lld` subcommands are statically bound as integrated
  linked functions, so Zig remains the sole OS exec image for that driver edge.
- UID-502 launch now reads exact pre-enrolled, root-owned Sandbox A/B profiles
  from the protected input. The profiles are exact byte derivations of all 67
  runtime paths, deny network and Mach lookup, write only beneath the exact A
  or B build root plus `/dev/null`, and require no sibling build log. The four
  driver SHA-384 calls use protected Coreutils `gsha384sum`, not the live Perl
  `shasum` wrapper. The shell bootstrap is a full POSIX-parseable heredoc
  launcher and passes the exact installed path as an isolated-stdin Python
  argument; inherited cwd/environment/descriptors remain normalized.
- Spawn and recovery boundaries are explicit: signals are masked across
  tracked constructors, timeouts kill only their tracked child, and all broad
  UID-502 signalling occurs inside a credential-dropped same-UID child. Journal
  recovery authenticates an exact sequence+1 successor temp or fails closed.
  Partial image creation, name-only DirectoryService records, the 0701
  bootstrap marker, and terminal rollback checkpoints have distinct replay
  branches. Trash targets are preflighted before mutation; retained dirfds and
  exact identities cross no-replace renames; stage ownership transfer occurs
  only after all other privileged cleanup; retained installer rename/chown is
  the last privileged mutation and is terminal-safe on either side of a crash.
- Receipt custody includes retained root metadata, protected-input receipt and
  pre-receipt journal bindings, every receipt-level flag/generated inventory,
  complete normalized command/nested-script authority, and exact A/B
  receipt-level equality. Relative nested scripts must bind singularly to the
  accepted source/build roots. No xattr-based trust boundary remains.
- Exact final-q artifacts are: installer 81,155 bytes at SHA-384
  `e19fb29108457776ef2a35cb6e1d8e2ec01b0fdbff08e992763d20915edb708b17c22d4e6c34ee966709130ef8013b45`;
  driver 12,351 bytes at
  `80b81952c141278b86069f758ba6093d44869a8e2dd6e886e7d2533a87b2c448c287f08ddc07a87c914aa0bd0e35aad7`;
  receipt helper 37,665 bytes at
  `79bd33a3221c58637368a830ab6cb6efe34d4fc870fb5a6aed7568dc0ac3ffc18cdbf36b408b67a391caabfed16974e2`;
  authority generator 18,414 bytes at
  `0283e202aea5b427440d2381cbc540585141d0ac4d93d34b4877445f23eebc1a7b168655603ef921d9f6498a48b10fef`;
  plist fixtures 3,656 bytes at
  `cee56cc25fcad7a95bcb50b408593aef0bba7841512ea6a0dcea66f11f8b50d6a645699e39d085d0ef01d1f9ec6935a6`;
  focused fixtures 27,312 bytes at
  `89b340e86d69325c8bb1a735ee5ab06f290f6ecdea6505b01326596e3cb88ea94221615954deb1b95845ee4dabafddd5`;
  execution authority 9,094 bytes at
  `0634edfbe6bd98e13731ac87f2b7c2d595f4aa78a4f7aad855a3a00ac032a7079476014f18dc9b61b37c476310fe93de`;
  runtime manifest 15,677 bytes at
  `34801c2f9eb94916ffbf4976af546d7de69f4928aca685bee8c1a378847198dabbee2e19e752963362bb13a3fc478015`;
  command manifest 260,210 bytes at
  `b18785e49134ccee6193e353d68ba8ca510959a6c3cfbd1afd7d508a6345cd8f3ad8e0fa430abe54d50b6b271ce6a147`;
  Sandbox A/B profiles 6,718 bytes each at
  `c6fd282bc91e2e151aee8aa74140443854e94e87ceb344a651c7618ef7ca09df2d04c5976f476413680a7b56ee9b3dc7`
  and
  `d155c9d582d4324005aeb59f063da7d8aeb1bffebe96a789b20d2bcda898a6f3603e477c67842dad7000302a826054a5`;
  transformed config 46,874 bytes at
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`;
  and protected-input authority 229,722 rows / 78,574,512 bytes at
  `184b46d15d0cc3a3b1f7a89d34bba157a132023e8f8769bd7202d3d5c633e945ef36a2b6d7b3d50e158f7b6c306a5391`.
  Its exact 4-KiB allocation is 9,199,112,192 bytes, headroom is 2,299,778,048
  bytes, and selected capacity remains 17,179,869,184 bytes (16 GiB).
- Passing static gates: full installer and driver `sh -n`; isolated Python-body
  plus four helper ASTs; three JSON authorities; XML/binary/nonseekable/recovery
  plist fixtures; `FINAL_Q_STATIC_FIXTURES_PASS`; exact selected-graph replay;
  and a strengthened authority verifier which reconstructs all 229,722 current
  source rows and requires exact identity/mode/ownership/link/size/SHA-384 row
  equality. Disposition remains `STATIC_CONSTRUCTED` / `UNEXECUTED` /
  `NOT_QUALIFIED`. Freeze this exact final-q family for fresh independent static
  review before any authorized administrator transaction.

## 2026-08-14 protected-build final-r rejection and final-s repair

- `final-r` is `REPAIR_REQUIRED` and rejected: its authority declared 229,723
  rows but manager reproduction observed 229,739 copied objects because 16
  parent directories were created implicitly. It remains preserved and was not
  executed.
- Fresh `final-s` explicitly enrolls all parents and reconstructs exactly
  229,751 rows. It closes the compiler/default-config, SIP/DYLD, complete SDK,
  host-linker, accepted-flag, Zig-cache, process-group cleanup, leaked-UID
  rollback, and terminal installer crash-safety findings with separately bound
  target/host compiler wrappers and zero serialized graph deltas.
- Static gates pass: `FINAL_S_STATIC_FIXTURES_PASS`,
  `STRICT_EXECUTION_AUTHORITY_PASS`, plist fixtures, and
  `STATIC_AUTHORITY_PASS rows=229751 capacity=17179869184`. Canonical installer
  full/normalized SHA-384 is
  `d0743daedf39664056b0085687254b0bca03ff6b02e672b95b0ad69d4ad1169ce637f4a42766f28aae6c5e4a3b0e4f29` /
  `6f4579e3fe74e06ee39962c70a3ac3057bdf069f116d99fd3be34127fd4a944f5f88c3f4c540c4980c8e3243f601505a`;
  authority SHA-384 is
  `f15bd6440ee01c31b5cb6256ba09dbbd587d55eb41d3b6900e18acc61b4255738f19edf848ceaaeb73e04817b85d829d`.
- The external installed-byte digest command is
  `/usr/bin/sudo /usr/bin/shasum -a 384` because the installed launcher is
  root-readable only. No install/build/rollback or other privileged action was
  performed. Disposition is `STATIC_CONSTRUCTED` / `UNEXECUTED` /
  `NOT_QUALIFIED`; two fresh independent static reviews remain pending and
  were deliberately not launched in this construction phase.

## 2026-08-14 protected-build final-s loader repair / final-t freeze

- Final-s is `REPAIR_REQUIRED`: enrolled libLLVM has an absolute zstd install
  name, but final-s supplied protected zstd only to Zig. Every Clang/LLD/LLVM
  branch reaching libLLVM therefore lacked complete protected loader closure.
- Fresh final-t derives per-dispatch DYLD directories from an enrolled
  transitive Mach-O dependency contract. Ten libLLVM-reaching omission
  mutations are each rejected; `expr` remains exact GMP-only and Zig remains
  exact LLVM+LLD+zstd. The accepted 1,175/1,174 graph and all final-s custody,
  compiler, cache, recovery, disposal, installed-path, and action semantics are
  preserved.
- Passing gates: `FINAL_T_STATIC_FIXTURES_PASS
  loader_zstd_omission_rejections=10`, `STRICT_EXECUTION_AUTHORITY_PASS`,
  plist fixtures, and `STATIC_AUTHORITY_PASS rows=229751
  capacity=17179869184`. The authority is 78,580,706 bytes at SHA-384
  `4495081c47e37e39b7a738c77ee2b441380bd086a6aa2bfeebb5aac1c8c9334d1c189ee9e1fe2b36cfb5de24c3821b50`.
  Installer full/normalized SHA-384 is
  `e2a8e99aa52cef498ec75697fcece121cdf817202241f65a6e1eabdc81c205a92aa970726a2cb94eccdb825e925fdfba` /
  `72c3460a733e721f3e9fce41c3a125a8506195febec7b8ef6d1569836acf45f8809fdc611dd7d89535d9dbb7485172d2`.
- No ambiguity or owner decision remains. No prohibited action or review ran.
  Disposition: `STATIC_CONSTRUCTED` / `UNEXECUTED` / `NOT_QUALIFIED`;
  manager reproduction and two fresh independent static reviews remain pending.

## 2026-08-20 protected-build final-t custody rejection / final-u freeze

- The first formal final-t custody review returned `REPAIR_REQUIRED`. Final-t
  remains frozen, unmodified, uninstalled, and unexecuted. Its copy path
  compared permission bits, owner, group, link count, and size after a
  descriptor-relative `lstat`, but did not require the source leaf type before
  opening. A same-metadata FIFO substituted for any of the 180 zero-byte
  UID-501 regular rows could therefore pass the tuple and block indefinitely
  in an untracked `O_RDONLY` open.
- Fresh final-u requires exact `S_ISDIR`, `S_ISLNK`, or `S_ISREG` agreement
  immediately after the retained-parent `lstat`. Regular sources open with
  `O_NONBLOCK | O_NOFOLLOW | O_CLOEXEC`, and the retained descriptor must pass
  `S_ISREG(fstat(...).st_mode)` before the first read. The complete
  before/opened/after identity equality and exact size/SHA-384 authority remain
  unchanged.
- Safe synthetic fixtures exercise all 180 zero-byte UID-501 regular rows
  against same-permission/UID/GID/nlink/size FIFO, socket, character-device,
  block-device, directory, and symlink substitutions: 1,080 rejection cases,
  with no device node, privileged action, or filesystem special object created.
- Passing static gates: `FINAL_U_STATIC_FIXTURES_PASS
  source_type_substitutions=1080 zero_regular_rows=180`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  `PLIST_FIXTURES_PASS`, three shell parses, five Python ASTs, four JSON object
  parses, and `STATIC_AUTHORITY_PASS rows=229751 capacity=17179869184`.
- Frozen primary identities are installer 101,731 bytes at SHA-384
  `3e300166d991d62e3a93a86d659d342be050c54792a6a920ece6b561c368ef8d8f4284077d3b1f849bfc45bd0f272284`
  with normalized-self SHA-384
  `f05cc0aab03704e82fa5b6b2bd6c5e4d27aa4733109edf4b9dc306b0d687be7198f2a194006a05f970b45ef75d2eb19d`,
  and protected-input authority 78,580,706 bytes / 229,751 rows at
  `a66dd4f915a78c3745243fe5c4d9c6af214f470d67c20d86ebfae1b97e3e16513809f8cccf25022892171167cebe688a`.
- Final-t is `REPAIR_REQUIRED` / `FROZEN` / `UNEXECUTED`. Final-u is
  `STATIC_CONSTRUCTED` / `UNINSTALLED` / `UNEXECUTED` / `NOT_QUALIFIED`.
  No sudo, installer/driver/build/rollback, account/image/mount, network,
  package, VM, Node, PID 1, harness, candidate, payload, premise, produced
  target, cleanup, deletion, commit, push, or secret access occurred. Manager
  reproduction and two fresh independent static reviews remain pending; the
  task is not complete.

## 2026-08-20 protected-build final-u review rejection / final-v freeze

- Final-u remains frozen, unmodified, uninstalled, and unexecuted. One custody
  review accepted it; the end-to-end review returned `REPAIR_REQUIRED` for two
  valid blockers. The driver cleared inherited `DYLD_*` but invoked PID-1
  stripping through physical Homebrew `bin/llvm-strip`, bypassing the enrolled
  `llvm-strip` wrapper's LLVM+zstd loader closure. The handoff also retained
  historical final-m/final-r repo-source command examples without one
  unequivocal current source/digest/action sequence.
- Fresh final-v routes `STRIP` through
  `{INPUT_ROOT}/installer/tool-wrappers/llvm-strip`. A non-circular static gate
  independently parses command-position driver variables and derives exactly
  eight direct Homebrew execution callsites: four protected physical
  `gsha384sum`, two protected physical `gmake`, one protected `zig` wrapper,
  and one protected `llvm-strip` wrapper. Physical tools are exact authority
  leaves with system-only `/usr/lib/libSystem.B.dylib` closure; wrapper calls
  reproduce exact transitive nodes and DYLD directories and are present in
  execution/runtime authority plus both Sandbox profiles. An exact mutation
  back to physical `bin/llvm-strip` is rejected.
- Final-v reproduces final-u's source-type custody repair and rejects all 1,080
  FIFO/socket/character-device/block-device/directory/symlink substitutions
  across the exact 180 zero-byte UID-501 regular authority rows.
- Passing static gates: `FINAL_V_STATIC_FIXTURES_PASS
  direct_driver_homebrew_callsites=8 physical_strip_regression_rejections=1
  source_type_substitutions=1080 zero_regular_rows=180`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  `PLIST_FIXTURES_PASS`, three shell parses, five Python ASTs, four JSON object
  parses, and `STATIC_AUTHORITY_PASS rows=229751 capacity=17179869184`.
- Frozen primary identities are installer 101,731 bytes at SHA-384
  `407854371bce85e7bcdf3ca1be8f28f1ab1f1444f839197488707eca3b0eba1e9826ca69c8417f8c5fd67ca53238511b`
  with normalized-self SHA-384
  `9ae98d72bb570c012b3fe7d0b14d1227cc0354f07f735f6aef60ff07ae5ba46d359fe9892973981c841df16c20148a3f`,
  and protected-input authority 78,580,706 bytes / 229,751 rows at
  `8acf1d34257a2fbba6efb01dec2ab86fc52d7cf1af56100b0491b8e8b758591c3756da310cfa964972035d4d9a5b01bf`.
- The custody handoff freezes the sole current privileged sequence: install
  repo `.final-v` to the retained installed `.final-m` destination, verify that
  installed byte stream with `/usr/bin/sudo /usr/bin/shasum -a 384`, and only
  after exact digest equality invoke the already-authorized
  `install-and-build` action. Every earlier repo `.final-m` or `.final-r`
  source example is superseded and non-actionable. None of these commands ran.
- Final-u is `REPAIR_REQUIRED` / `FROZEN` / `UNEXECUTED`. Final-v is
  `STATIC_CONSTRUCTED` / `UNINSTALLED` / `UNEXECUTED` / `NOT_QUALIFIED`.
  Manager reproduction and a fresh independent end-to-end static re-review
  remain pending; the task is not complete.

## 2026-08-20 final-v static acceptance / live preflight path repair

- Manager reproduction and a fresh independent end-to-end review both
  accepted all 15 frozen final-v artifacts at their recorded identities with
  no critical, high, medium, low, or pending finding. The independent review
  derived all eight production Homebrew callsites, reproduced the loader and
  Sandbox closure, exercised the physical-strip mutation, retained all 1,080
  source-kind substitution rejections, and matched the 229,751-row authority.
- The first documented read-only host preflight stopped before any mutation:
  the handoff invoked nonexistent macOS path `/usr/bin/test`. The external
  utility is `/bin/test`. The handoff now uses `/bin/test` for all three path
  absence checks and also requires the installed `.final-m` launcher
  destination to be absent before installation.
- Focused review then found that the first path-only repair still lacked
  explicit terminal exits for each collision predicate and conflated a failed
  directory-service query with an empty successful result. The exact block now
  captures both `dscl -search` results only on success, requires each to be
  empty, and assigns distinct terminal exit codes to every account and path
  collision.
- This repair changes only the task and custody handoff; every frozen final-v
  artifact remains byte-identical. One focused independent review of the exact
  repaired preflight is pending. No sudo, installer, driver, build, account,
  image, mount, network, VM, Node, PID 1, target, cleanup, deletion, or other
  administrator mutation occurred.

## 2026-08-20 final-v live endpoint rejection / final-w recovery successor

- The accepted final-v privileged invocation failed immediately when root was
  denied opening `$HOME/.Trash`. It failed before journal, account,
  protected parent/stage, image, mount, driver, build, VM, Node, PID 1,
  harness, candidate, payload, premise probe, or produced-target mutation.
  The sole live residue is the installed final-v launcher at
  `/private/var/tmp/sigrelay-m8-023-protected-build-installer.final-m`; final-v
  must not be retried.
- Fresh final-w preserves every final-v build, source-kind, direct Homebrew
  callsite, loader, Sandbox, execution/runtime authority, receipt, and action
  semantic. Its terminal endpoint instead retains a no-follow descriptor for
  `$HOME`, requires its exact 501:20/0750 identity and same device as
  the protected-stage parent, requires the exact hidden target
  `$HOME/.sigrelay-m8-023-protected-build-final-w-recovery` absent,
  authenticates a full installer copy inside the frozen stage, transfers the
  complete stage by no-replace rename, fsyncs and revalidates the retained
  target, removes the empty protected parent, and unlinks the installed
  launcher last. Post-rename recovery validates the retained user-owned
  installer copy and never reads a journal from the user-owned target.
- Focused fixtures derive the endpoint, parent/target identity, same-device
  condition, no-replace transfer, retained installer copy, and unlink-last
  order from the installer AST/source. Two regressions restoring the legacy
  disposal parent/target are rejected. The legacy endpoint is absent from the
  final-w runtime source.
- Frozen final-w identities are: command graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,864 /
  `92cccdc399c6ac79c9536d6ff3d4eb7e89fe2565074e2bb0653c444dbfe7189cc4ac37a6d331477f8f64b6653f973787`;
  execution authority 9,949 /
  `50bd7d886a43d6a5f15f7529fd6ca68cc763b1ecab5749c37999c7dd880edb2188dd7a56f5494e87a200f42da6853306`;
  plist fixtures 3,658 /
  `34728253e8312d29de3283685b2c13a4dde3eb3e1a5deb65053c73e14fc2aec966a16134592c72be35633dea39a87419`;
  driver 13,214 /
  `164e80ae0e4e0e1ade741ff575c068296ef4bcdeb1c99f0a259f3da53772cc5c1da8366da0ff7cce6a7e7d55dc4aa529`;
  installer 104,979 /
  `89d2d4ab9cc6997647c64a774c0c4272a6fbe4def4b4c13280260c314700482c8982c790bfcbdd89a7bcb81fcb887b1b`
  with normalized-self SHA-384
  `8b8eb6a917b7c10111067ed2f61dc0dbc7f2a23cb186c2dd3e1199df3c47feb8c081cb8986e92556833abefb374d9139`;
  generator 55,982 /
  `192f64d8ea830fa809c97fcf1d5c32e7b40c9293ec14d2e4f42234afdbd82bdb97d1b918b31395a8c3f3d97e889531f8`;
  authority 78,580,706 bytes / 229,751 rows /
  `c873896e0abc582c544cb0ebce86c16d094f75e1a1ba4a2faed43fa38fcab58b3e3dac2920d7a66cda72734ce0cdf91c`;
  receipt helper 49,594 /
  `53998922f5e50862c7ef4439cdca1404cf3f043eef2de20af07f131858084833ed947f8bad8b6ff32a0503779392bde6`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime authority 26,693 /
  `acaf1543a0854245768cdda578da4f961b8f8ea2dc5fcc47272e4f823bf28fb81d16ae8e468abb91202535ff056aac82`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 53,471 /
  `1df18ef40b9a1e74d892f546833a431b3ce45f7d3352c3bb0c560eaf577173c443a41e86dbee127cb90e446e596f404c`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- The custody handoff freezes a separately reviewed exact cleanup of the
  installed final-v residue, a repeated fail-closed final-w host preflight with
  exits 69--74, then the exact final-w install/hash/action sequence. Every
  final-v retry and every earlier source/action sequence is superseded.
  Final-v remains `STATIC_ACCEPTED` but is `LIVE_REJECTED_PRE_MUTATION` with
  exact installed-launcher residue. Final-w is `STATIC_CONSTRUCTED` /
  `UNINSTALLED` / `UNEXECUTED` / `NOT_QUALIFIED`; manager reproduction and a
  fresh independent review remain pending. No final-w privileged command or
  cleanup command was executed during construction.

## 2026-08-20 final-w review rejection / final-x root-owned terminal successor

- Independent final-w review returned `REPAIR_REQUIRED`: recursive root-to-501
  ownership transfer could crash into an unrecoverable mixed-owner tree; the
  user-writable home recovery leaf could be forged or substituted after a
  crash; the final-v residue cleanup did not retain and prove the unlinked
  inode/parent binding; and the handoff top still misstated final-v as current
  and unmutated. No new owner decision was identified.
- Fresh final-x keeps the terminal evidence inside the exact root:wheel 0700
  parent `/Library/Application Support/sigRelay`, as sibling
  `.m8-023-protected-build-final-x-recovery`. The entire stage remains
  root:wheel. No recursive ownership transition exists.
- Before the same-parent `RENAME_EXCL`, final-x durably publishes a root:wheel
  0400 atomic anchor. It binds the retained parent and stage complete stable
  identities (device, inode, mode, UID, GID), exact source/target leaves,
  terminal journal identity and SHA-384, installed-launcher size/full and
  normalized digests, and the launcher-retained policy. Recovery validates
  the root-owned anchor, terminal inode, journal, installer copy, parent path
  binding, stale-active/temp absence, and exact external residue state.
- The installed final-x launcher is never automatically unlinked. Successful
  action terminalizes the evidence and reports its exact path plus
  `LAUNCHER_RETAINED_FOR_REVIEWED_CLEANUP`. Recoverable failure reports the
  same launcher-retained policy; `rollback` remains callable from that exact
  launcher. Any later launcher-only cleanup is a separate future reviewed
  action. Evidence has no automatic deletion or disposition.
- Production-derived fixtures cover seven terminal crash checkpoints: before
  and during installer copy, copy complete, during anchor-temp write, durable
  anchor before rename, rename complete before return/checkpoint, and
  post-rename resumption. Five mutations reject legacy Trash, user-home
  endpoint, stage-inode substitution, endpoint-collision bypass, and recursive
  ownership transfer. All prior 1,080 source-kind, loader, eight-callsite,
  physical-strip, graph, Sandbox, execution/runtime, and receipt gates remain.
- Frozen final-x identities are: command graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,864 /
  `a353494761b0e1cc9755cf46c1bcc9c57c434f33001ccd996d12bbb569d533bfdfab3e9a09581103e87aacf98325df81`;
  execution authority 9,949 /
  `44ac91b0c7d11b8c3e18da31bb7d9194aa5333752499f596d2d188921c7ab202848d6fe32bbfe6e13f4f69a82f045457`;
  plist fixtures 3,658 /
  `97d79c9d99f86b8921ba897e99402f504b505722d029c122f6cf3f1ee7b23e582fdb1bf0f550b9e7732614f2d8758c72`;
  driver 13,214 /
  `8f553288a285e869339809e8c2cf53699b82a494d17d6b1b573e27de3e56b4b8f75edd288331c318693ea6bf337ae6e6`;
  installer 105,412 /
  `f86202a118a2ed68ff072eaf26c9373b96ef63a2be86af36edc2e5e3896fdd0bd00e5a7d040afe2802e4b9d1e7c5a97d`
  with normalized-self
  `7ca5a4241293002a9b5e0f0701dcbdb9ccbdb033794a2525343679f834be61989e1d4d548f8cffdbecc01099ddff5bda`;
  generator 55,982 /
  `eeb51a799229db3070a3eaa2b10c56e145c8c9d916afd3a88b53333aa13078bce1bfc21290be5b29605d1fe03198e077`;
  authority 78,580,706 bytes / 229,751 rows /
  `63e7d7b008c60bde5f0caea3acd4ae6a4d6d22625a19b1910427dffd2d9a2c42cde5aab04dadf2201e5ae61629abb627`;
  receipt helper 49,594 /
  `4015b20bd0f9147a6deab2fe1a7b46a91370f70435d6827ce6c44dfbc32112354bc6bd6dc897acd6f74ffbc85b6bdf02`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime authority 26,693 /
  `22b4e04768e6697793249f70379f067ba3c8236cf443a1f547705af3c91bf6ee5e9b10a70ea4e14e5e93b3f2db2fdc47`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 57,268 /
  `3b0743c13b21ee4faff9578fe3f52bcc45f7e6688ac45ea7b9ba214915c6987eaf1b4bb0b5e677305bc048b5808e305a`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- All 60 final-t/u/v/w artifact hashes remain at their recorded identities;
  the preservation audit additionally records final-t plist fixtures SHA-384
  `8b9581a9526cbb2e62ab58701c77192d04848731687a8c337647a08cca23d8e30d83ce4b95fe76d6f4f84ab9e382c225`.
  Final-x is `STATIC_CONSTRUCTED` / `UNINSTALLED` / `UNEXECUTED` /
  `NOT_QUALIFIED`, pending manager reproduction and fresh independent review.
  No sudo, final-v residue cleanup, final-x install/action/rollback, or other
  privileged mutation was performed during final-x construction.

## 2026-08-20 final-x reachability rejection / final-y inspected-complete successor

- Final-x is `REPAIR_REQUIRED`: its nominal build-success path retained the
  exact `_sigrelaybuild` account and then invoked the broad external-residue
  absence gate, which rejects that same account. Therefore its success marker
  and terminal evidence transfer were unreachable.
- Final-y makes successful protected construction an explicit two-step state.
  `install-and-build` freezes both build trees, publishes and validates the A,
  B, and equality receipts inside the root-only active stage, detaches both
  images, proves exact account attributes and zero UID-502 processes, hashes
  both sparse images, durably checkpoints
  `complete-build-account-retained`, prints
  `PROTECTED_BUILD_COMPLETE_ACCOUNT_RETAINED_ROLLBACK_REQUIRED`, and exits 0.
  It neither invokes the broad absence gate nor terminalizes evidence.
- New exact CLI action `inspect-complete` is privileged but read-only. It opens
  the installed launcher, retained parent, stage, and journal no-follow;
  rejects pending journal/terminal namespace; checks the exact active-stage
  entry set, one complete checkpoint, launcher/stage/parent bindings, exact
  account attributes, zero UID-502 processes, absent mounts and image
  associations, A/B/equality/protected-input receipt bindings, both backing
  identities and SHA-384 values, and all execution flags false. Its dedicated
  subprocess path never reconciles into the journal. It is repeatable before
  rollback, prints
  `PROTECTED_BUILD_INSPECT_COMPLETE_PASS_ACCOUNT_RETAINED_ROLLBACK_REQUIRED`,
  and fails closed after rollback.
- `rollback` validates the complete checkpoint before account deletion, then
  durably checkpoints account-delete intent/completion, proves exact external
  absence, and uses the inherited final-x root-only atomic-anchor/no-replace
  same-parent terminal transfer. A crash after account-delete intent remains
  bounded by the existing journal resumption path. No recursive `chown`,
  user-home/Trash endpoint, automatic launcher unlink, or evidence deletion
  exists.
- Production-derived reachability fixtures reject four mutations: restoring
  the final-x unreachable success terminalization, inserting a journal
  checkpoint into the inspection call graph, removing `inspect-complete`
  from the exact three-action CLI, and removing account-delete crash resumption.
  The inspection fixture follows the complete
  reachable helper graph and rejects persistent mutation primitives. All seven
  terminal crash checkpoints, five recovery endpoint/ownership mutations,
  1,080 source-kind mutations, eight direct Homebrew callsites, loader,
  physical-strip, Sandbox, graph, A/B, receipt, execution, and authority gates
  remain passing.
- Frozen final-y identities are: command graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,864 /
  `35f1fc69de748a2642b5630dbb4d875489a707e60311467dbfc5716cd24a1a761c7815aa34a375c3efb6aca923349a4b`;
  execution authority 9,949 /
  `927ac06f76ce9bb7350ca409c83a05a843f612913fa172c928cc5743b7b4dcd491c55b7ee7c67db431d3a9ee98e3dc29`;
  plist fixtures 3,658 /
  `945e722c4007ce6dac3d55c0bafdb02698cd7ad5bf2d1981077ca917e4c351d514cbe18085cb548554655c3ab583635e`;
  driver 13,214 /
  `d49e9add1cfabf411a0240218661093694464b13eb5c46cb6c1af2b852408bea80ccb89d2b138fbaa9a8a5fae40559c9`;
  installer 124,449 /
  `e6db9235c9a2adce4bbda73b8cbecd147ef3837d75f40ed2c2f6e85eb88e6d61fec170f49ff8c02732bef525c0a4e847`
  with normalized-self
  `4c374f1870a64cc71b160255cd6b1e6ddf00544a36ea3248ae6378daa9dac7acec7d760942cbae2afc44cd96e4eded41`;
  generator 55,982 /
  `077a66b5f0834acc3764136b18d0a8ad5cec43c7248ce13a8f67f0ac150349b48370ce286e0af026cdcc73477340dbbc`;
  authority 78,580,706 bytes / 229,751 rows /
  `c773cd54425ffdb7b27051a62dfa5aa49ace283d8134087b493abdf0a533f1815cd0906b4bb50eb378ee92c3d33ae518`;
  receipt helper 49,594 /
  `2ee5ddfd9c016287b1dd34c322267fa03a71d82442cfd83812224571a69c946f5f7188ea88f0d9f3f3f9aabfb6eb8269`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime authority 26,693 /
  `e4f23e94fd023fd7a97565440abc71f37ee2b325f5ff81830c126c9cafa994d13a99cee1442e8026bb361c5b7452b633`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 63,484 /
  `c28b88eba9e36c3834053ec146209786fa63ee8173f943d16fef329d3eb2abd4edae26749163373daa1ca955c2f9fdb1`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- Three shell, five AST, four JSON, plist, normalized-self, static fixture,
  runtime/execution derivation, and authority verification gates pass.
  `FINAL_Y_STATIC_FIXTURES_PASS` includes
  `two_step_reachability_mutations=4 inspect_readonly=1`, and
  `STATIC_AUTHORITY_PASS` reports rows 229,751, capacity 17,179,869,184,
  authority SHA-384
  `c773cd54425ffdb7b27051a62dfa5aa49ace283d8134087b493abdf0a533f1815cd0906b4bb50eb378ee92c3d33ae518`.
  All 75 final-t/u/v/w/x predecessor artifacts remain byte-for-byte at their
  recorded identities. Final-y is frozen, uninstalled, unexecuted, and not
  qualified; manager reproduction and fresh independent review remain pending.
  No sudo, residue cleanup, install, action, inspection, rollback, account,
  image, mount, terminal transfer, evidence deletion, or launcher deletion was
  performed during final-y construction.

## 2026-08-20 final-y rollback-resume rejection / final-z journal-state successor

- Final-y is `REPAIR_REQUIRED`. Its rollback validator queried mutation names
  `rollback-account-delete-intent` / `rollback-account-delete-complete`, while
  production checkpoints wrote `account-delete-intent` /
  `account-delete-complete`. It also required journal phase
  `complete-build-account-retained` unconditionally even after durable delete
  or authorized process-reconciliation checkpoints changed that phase. Retry
  after intent, after `dscl` deletion but before completion, and after durable
  completion but before terminal transfer was therefore unreachable.
- Final-z defines and uses one exact mutation vocabulary everywhere:
  `complete-build-account-retained`, `account-delete-intent`,
  `account-delete-complete`, `process-recovery-intent`,
  `process-recovery-complete`, `process-reconciliation`, and
  `terminal-dispositions`. Checkpoint phases remain distinct exact journal
  states and are never used as mutation query aliases.
- Pristine inspection and rollback resumption are separate. The read-only
  `inspect-complete` path accepts only exact phase
  `complete-build-account-retained`, no post-complete mutation, exact account,
  and zero UID-502 processes. Rollback uses the common immutable evidence
  validator plus a production journal classifier and account-inventory model.
  It never applies the pristine phase gate to a resumed deletion.
- The rollback classifier locates exactly one complete mutation, rejects any
  terminal mutation on the active-state path, and requires every subsequent
  mutation to be sequence+1, exact-shape, and one of the authorized lifecycle
  rows. Journal phase must equal the last durable mutation's exact production
  phase. Process-recovery intent/completion pairs may occur before or after
  delete intent; exact process-reconciliation rows may interleave while
  recovery is pending and may follow deletion completion only for authorized
  root read commands. A pending recovery is completed before deletion;
  deletion intent and completion are idempotently checkpointed; exact absence
  is then proven before final-x's accepted root-only anchor/no-replace transfer.
- Exact stable state table:

  | Journal state | Account | Delete rows | Accepted phase/result |
  | --- | --- | --- | --- |
  | Pristine complete | exact `_sigrelaybuild` | none | `complete-build-account-retained`; inspection and rollback |
  | Pre-intent recovery complete | exact account, zero UID 502 | recovery pair only | `rollback-process-recovery-complete`; rollback only |
  | Durable delete intent | exact account or exact absence | one intent, no completion | `rollback-account-delete-intent` or exact later process phase; rollback only |
  | Delete happened before completion | exact absence, zero UID 502 | one intent, no completion | checkpoint completion on retry |
  | Durable deletion completion | exact absence, zero UID 502 | one intent plus one completion | `rollback-account-delete-complete`; terminalize on retry |
  | Post-completion root reconciliation | exact absence, zero UID 502 | intent plus completion plus exact root-command reconciliation | `process-reconciled-root-command`; terminalize on retry |

  Pending `.journal-next` is promoted only by the existing exact sequence+1
  successor rule and is then classified by this same table. Inspection rejects
  every pending successor. Duplicate/out-of-order rows, stale aliases, wrong
  phases/sequences/details, completion without intent, recovery after deletion,
  post-deletion UID-killer reconciliation, third-party name/UID collisions,
  account presence after completion, and UID-502 processes without the exact
  account are rejected.
- Production-extracted executable fixtures use the exact final-z classifier,
  inventory classifier, successor-promotion rule, and mutation constants. They
  pass nine authorized states, reject seventeen malformed states, and reject
  four source mutations of the canonical key, intent phase, intent branch, and
  completion-order branch. Structural fixtures also bind every lifecycle
  checkpoint phase to its canonical mutation constant and every query to that
  same vocabulary. All inherited build-reachability, inspection purity,
  terminal crash, endpoint, loader, source-kind, callsite, graph, Sandbox,
  receipt, and execution-authority gates remain passing.
- Frozen final-z identities are: command graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,864 /
  `dc61e64bc4335d0bc8c445542526595ae078a176ae7ede5d9d5f473dc21516ac7cb737cbb3c257532f9612b4e1c1a1f1`;
  execution authority 9,949 /
  `8cd2d5b0dc5000b866abfee1729412bb05a3e6dd94461c4ae0159c816045d4f6f4ffbc205839b360e219fbea260a3223`;
  plist fixtures 3,658 /
  `a85715ae8d53099b2a3e8da595d0829afbbad757699ffb27d12973b5b9ce62e6e2524138ae505cf1a17c4bc93273409a`;
  driver 13,214 /
  `2310b832b5aba213960fb4cfeec2c44c396487895ce7ddd1098a54d0c0f8dd32c8751823c7ef04ac465a19c289c271f5`;
  installer 134,644 /
  `4fcb887818409cedc6b0900f276e805ce5445dfbdb4022d9bb26b5dcd2d8d6ec3932353ed99dc60176163a7e9ec51422`
  with normalized-self
  `cb52635a2d7201c3ee66a1de816a9bead6145bcd303c2810169bf96d514d63907099b4bba487fa94896add976a52ee6f`;
  generator 55,982 /
  `2f02a19ad583bfe44deb6f8656029526af74a03e1c6bdfa8604ee85173d8b682a4af2a04275260755ab8e122ddc8009d`;
  authority 78,580,706 bytes / 229,751 rows /
  `dcc46911ee20e4513d6d475f6ea5cf19ea0689fbd7979bae098939029fb459aaabdbb4d92b4de4c3ccb529b41957ad80`;
  receipt helper 49,594 /
  `62638c8629b52841c44e805f98de813cdf758537dfa98de891b5b00a6f4132ab2980f0acddbe3d589f01348ccba4c03e`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime authority 26,693 /
  `0713d5974a82b38635ec398c0392b87ed62d0f62aed0a510aad8578be7912f2a3b642e824aa4cb10b903dd641040bebd`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 78,380 /
  `ce573ee82e0575dd63be683b01cf72d218103bd701cc0f6bbde56bfd082a3e4aca5997b35c3b4e6693225cdf1a57eb76`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- Three shell, five AST, four JSON, plist, normalized-self, static fixture,
  runtime/execution derivation, and authority verification gates pass.
  `FINAL_Z_STATIC_FIXTURES_PASS` reports `account_deletion_states=9`,
  `account_deletion_invalid=17`, and
  `account_deletion_source_mutations=4`; `STATIC_AUTHORITY_PASS` reports rows
  229,751, capacity 17,179,869,184, and authority SHA-384
  `dcc46911ee20e4513d6d475f6ea5cf19ea0689fbd7979bae098939029fb459aaabdbb4d92b4de4c3ccb529b41957ad80`.
  All 90 final-t/u/v/w/x/y predecessor artifacts remain byte-for-byte at their
  recorded identities. Final-z is frozen, uninstalled, unexecuted, and not
  qualified. Manager reproduction and fresh independent technical review
  accepted the frozen final-z bytes. The original owner authorization excluded
  later cleanup/removal, so one explicit owner gate remains: authorize the
  exact authenticated unlink of the failed final-v launcher residue before the
  final-z lifecycle may begin. No sudo, residue cleanup, install, build,
  inspection, rollback, account/image/mount mutation, terminal transfer,
  launcher/evidence deletion, Git status/index operation, commit, or push was
  performed during final-z construction.

## 2026-08-20 final-z signed-UID rejection / final-aa successor

- Final-z was statically accepted, installed, and live-rejected in its first
  account-absence query before stage, journal, account, image, mount, or build
  mutation: `.isdigit()` rejected macOS's canonical built-in `nobody -2` row.
  Its exact root:wheel 0500 launcher is the sole residue: 134,644 bytes /
  `4fcb887818409cedc6b0900f276e805ce5445dfbdb4022d9bb26b5dcd2d8d6ec3932353ed99dc60176163a7e9ec51422`.
  Final-z retry is forbidden.
- Final-aa uses one shared system-wide DirectoryService UID parser for normal,
  read-only, rollback, inspection, deletion-state, and account exact/absence
  paths. It accepts exact `-2`, or canonical decimal 0--2147483647; rejects
  plus signs, whitespace/junk, bare minus, `-0`, other negatives, leading
  zeroes except `0`, non-ASCII digits, and overflow; and preserves exact UID
  502 collision semantics. Production-derived fixtures run the real parser
  over a 133-row host-shaped census containing `nobody -2`, reject 14 malformed
  forms and unsigned-only regression, and preserve all final-z state/security
  gates.
- Frozen final-aa identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 / `7d89183448ae617b51560155b609bb5ce8e1e3216f129cd044697090bf1ef387dba51e4c0b474e949ae88971a3b6c592`;
  execution 9,952 / `9891fb21344b28c264bdb866048aa3e0df08234a50ef103997d2027a6859e26475e116a4b15bf3b6bd13487882861bc5`;
  plist 3,659 / `7a6f542476f39368b8c15f79cc8b89b557489e740d0b1a732f6bf092b7408974a78e041ad8d65c5e2d72a9220d5a7102`;
  driver 13,216 / `3890c2aa303d9d20aa405d7892c47c694fe1238d43ce6bb628a9ab30dc4414a0c6111d8235fd44d0ad092538602653cd`;
  installer 135,079 / `bbd49c107cedd82652b8e1f65340b2837f0596a056d8c9514678d1d344885d4905a45a28f83c720b9c862e2f26bf5b51`,
  normalized `ce14b97d13bbe4248c44b5be4aecb32712a6c0c125fa70b2385c50d59224aa6e27b02da6b316da6f5523184c4c166872`;
  generator 56,006 / `8411055e06ae894200ea16517cd07b1af78c2a5722c98dc7d06c49cf6d7bf2d742413f7190c4e24cf9e5c228552e5fa7`;
  authority 78,580,728 / `c780c8020220dab233cae32542cb498b47e3afc0a327680a77a6c5dcbad6034db30b3b4c17f0b55b32fab18066778a7d`;
  helper 49,600 / `ef5d88784d3fe60f296100b948e6d03d20f52372837548b35a5cf83b593bba9e4c9383ca5128037f7ffa8785f577b206`;
  wrapper 2,401 / `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 / `290afbcdef331daa53882f9e191255631473fd6114ee0fa9873980f8972d3f7315fd49bbb1f44ff8670ef686ceed958e`;
  Sandbox A/B 7,810 each / `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 81,899 / `25672e3afc5d70da691a62f87cf1f14aae13be9dc936865b74c3aa4d7014a48453e8e95f17bc2000df997841d8415c4a`;
  config 46,874 / `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- All 105 final-t/u/v/w/x/y/z artifacts remain frozen. Final-aa is
  uninstalled, unexecuted, and not qualified pending manager reproduction and
  fresh review. The project owner established exact authenticated replacement cleanup
  of our own generated launcher as routine workflow authority, scoped away
  from user data and unrelated cleanup; no owner gate remains.

## 2026-08-20 final-aa bootstrap-group rejection / final-ab successor

- Manager reproduction and a fresh independent review accepted final-aa. Its
  exact 135,079-byte installer was installed at SHA-384
  `bbd49c107cedd82652b8e1f65340b2837f0596a056d8c9514678d1d344885d4905a45a28f83c720b9c862e2f26bf5b51`.
  The first `install-and-build` action then failed at `bootstrap marker identity
  rejected`: `/Library/Application Support` is root:admin (GID 80) 0755, so
  macOS created its `sigRelay` child root:admin 0701. Final-aa assumed the
  child would already be root:wheel. It did not retry.
- Read-only census after failure finds only the installed final-aa launcher and
  the empty root:admin 0701 bootstrap child. No stage, journal, account/UID
  502, UID-502 process, image, mount, output, or build mutation occurred.
- Final-ab authenticates `/Library/Application Support` as root:admin 0755
  through a retained no-follow directory descriptor. It creates and opens the
  `sigRelay` child descriptor-relative, accepts only the exact empty root-owned
  0701 state with inherited GID 80 (or the already-reconciled root:wheel
  state), changes the retained child descriptor to root:wheel, fsyncs both
  retained directories, and revalidates both path bindings before creating the
  stage. Every later stage-parent open remains descriptor-relative through the
  same authenticated parent.
- Rollback has a mutation-capable bootstrap-only opener distinct from the
  read-only inspection call graph. A crash after parent mkdir but before group
  reconciliation accepts only the exact empty inherited-GID state and finishes
  the same durable transition. A nonempty inherited-GID parent, third-party
  group/owner/device, wrong mode, or substituted namespace fails closed.
- Production-derived fixtures execute the actual classifier across five crash
  checkpoints (absent, inherited-GID empty, reconciled empty, stage-created,
  and journal-ready), reject five invalid states and four production-source
  regressions, and prove parent mkdir -> fsync -> retained open -> fchown ->
  fsync -> revalidation -> stage mkdir -> journal ordering. Inspection remains
  statically mutation-free. All final-aa signed-UID, source-kind, loader,
  eight-callsite, account-deletion, terminal-transfer, Sandbox, receipt, and
  execution-authority gates remain passing.
- Frozen final-ab identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `4b66ca5315e66e8532e408cba553976a63d09dd2b97c5e8adfd4ebfcf1bfe564c05da08a36b5e1c34e7e19db0f193e89`;
  execution 9,952 /
  `7217d04640d2b5e31e05fcee2172fdd1a2286e62bd759ec9d15df11d960d4763123738264456bb61d613cb029b064939`;
  plist 3,659 /
  `b6e1d4a3616240148b3ffeb504668449e3f75ea0ccf5221511908c6043114ca7952b30c60f60aeddc22c0fb8d2c39945`;
  driver 13,216 /
  `c7c4639a5ba5441871a7247a4f36e1b8d2b39f80102ba244db21b251e0a6f85137cc853fb14f243468de45867f142b10`;
  installer 141,979 /
  `a55342418cc34da7f74f1085c6a4896c5f225930a927a84e479bc3031049839c7375a0445ca323308b03c1dd50348cce`,
  normalized-self
  `c9f87a1f9dd6d500edb7e4eca42185d0e0110de9cb044710c932afa22d31639d40e80390e1c53997839b50ac7b0508bf`;
  generator 56,006 /
  `638905be3f47560deb06042e3d875b743a46d593ca2cf02de2e1cf0cdb4793c49423d3575887ac8d227231f4e55d8da3`;
  authority 78,580,728 /
  `2095dffc3d466cbdaef3b055786547f007a052f9b88b536b411835bca936231154a1aa9f933201b2b849ee8f08d15d6c`;
  helper 49,600 /
  `9d77d4dd3699f0be15457e3433daf2ea8975441bc4cd29aa42b40c8ac03053c47d8fbac71dd669f8e4cf7002c1057b39`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `6d3551b81dc8b08d1f2b59b905bb202f4a709b7c8406b4b69d972faa1a68f4cfdd0de439ec4af980e12e803d928171d7`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 86,884 /
  `58e98b0ed24671b05e54762c78561fab7b5ff581cf40012b13846bd3737bec1a9fc2a42dac75cf20853b5f241c0d4a0f`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AB_STATIC_FIXTURES_PASS` reports
  `bootstrap_crash_checkpoints=5 bootstrap_group_invalid=5
  bootstrap_source_mutations=4`; strict execution replay remains 1,175 files /
  1,174 assignments / zero failures; `STATIC_AUTHORITY_PASS` remains 229,751
  rows at 17,179,869,184-byte capacity. All 120 final-t through final-aa
  predecessors remain frozen. Final-ab is `STATIC_CONSTRUCTED` /
  `UNINSTALLED` / `UNEXECUTED` / `NOT_QUALIFIED`, pending manager reproduction
  and a fresh independent static review. No sudo, cleanup, final-ab install or
  action, account/image/mount mutation, target execution, source-construction
  mutation, deletion, Git index/status operation, commit, or push occurred.

## 2026-08-20 final-ab initial-journal rejection / final-ac successor

- Independent final-ab review accepted the inherited-GID bootstrap repair but
  returned `REPAIR_REQUIRED` for initial journal creation. Final-ab opened the
  final `journal.json` leaf with `O_EXCL` and wrote into it directly. A crash
  after creation or during the write leaves a partial final file that rollback
  tries to parse and cannot reconcile. Final-ab remains frozen, uninstalled,
  unexecuted, and non-actionable.
- Final-ac derives the exact initial journal state independently from the
  authenticated installed launcher, retained parent/stage identities, and the
  exact protected-input authority capacity. It writes only to root:wheel 0400
  `.journal-initial`, authenticates its retained descriptor/namespace/device,
  truncates any exact partial temp without trusting its bytes, writes the
  reconstructed document, fsyncs the file, publishes by same-directory
  `renameatx_np(..., RENAME_EXCL)`, fsyncs the stage directory, and reopens and
  verifies the final leaf against the reconstructed bytes.
- Rollback classifies the actual stage namespace before loading a journal. An
  exact temp-only zero/partial/full state is accepted only while parent and
  stage remain root:wheel 0701; rollback rewrites it from independent
  authority and performs the same no-replace publication. A published
  sequence-zero file must equal the independently reconstructed state; a
  pre-lockdown successor must satisfy the existing exact sequence+1 rule.
  Temp+final, foreign-only, temp+foreign, wrong owner/group/mode/device/link,
  oversized temp, or substituted namespace/content fail closed. Read-only
  inspection rejects both initial and successor temps.
- Production-derived fixtures extract the real state constructor, journal
  encoder, namespace classifier, initial writer, temp rewriter, and rollback
  call path. They cover after temp create, mid-write, post-file-fsync,
  post-rename, and post-directory-fsync; reject three invalid namespaces and
  four source mutations removing truncation, no-replace publication,
  directory fsync, or rollback reconciliation. All final-ab bootstrap-group
  and inherited source-kind/loader/account/terminal/Sandbox/receipt/replay
  gates remain passing.
- Frozen final-ac identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `451c09f7752edaafdabf9c07feb29a863d15e836163598432393cc9628b29bc06749771680bddccfafcb29cf6071479b`;
  execution 9,952 /
  `131ba241b93e9ecfb7164c7bed01829ab8fac3cb7a5b209237f6bbad7a1725c9de7484e7bdf0f55a4825f4fb87f8689b`;
  plist 3,659 /
  `888a37c7ccdc5e5efeb1652cda5df4a9eab74bc9b63dc562d905adc58cb712e59f5c01e832309a5f5012c72ce6b8c057`;
  driver 13,216 /
  `a7428cb09fcd23fc146a60fb618c502ad460557ae27918ede0da56492b8f2e11e651bdf66b8cf535bf4b7305cbc32f60`;
  installer 149,038 /
  `b00ecb3cf561a2b7a683a3428ac593465342e3f8667c6f44f043806b3e3858cdd524c13df4661decaaa41d81ef82184c`,
  normalized-self
  `0fc1087b78e6ab09cb56e4b0ab2579c916e8a68db157cb6c7537ec20aff75fa070c3fa114eccd93a2a491ad437e17dbd`;
  generator 56,006 /
  `8f7bba95060bdf14d42787ca122f4ec8a675a5bb50e2c86736dd8364a42eb3b294c46b5dc5adb35403dd6a18129ea3ca`;
  authority 78,580,728 /
  `b5cb3f42576fd649a9a59480b5ce091457a8e2dea449a5d04e153e1db15806dc2acd9521a01f44831b7eb5110249f9b8`;
  helper 49,600 /
  `6b4c71a555f2cbdf77f6f4604c300deace32f5bdafa7d491fe5cefa859b011838c84fcd06fa8ca74693e08dadba86fcb`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `82d7f486e905c8dc80df6e1b7df313cea56695a5b175594b983c47fdf85a3100189fefa5a058f3e84b01418dfe247c4c`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 92,510 /
  `ef83e4c5510eb37859e69bee5a66edee5685eca3e891e02cbcb47e9bb4331ca29cf01e85b2c8d6103c9f191e1d2335d2`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AC_STATIC_FIXTURES_PASS` reports
  `initial_journal_crash_checkpoints=5 initial_journal_invalid=3
  initial_journal_source_mutations=4`; strict replay remains 1,175 files /
  1,174 assignments / zero failures; authority remains 229,751 rows at
  17,179,869,184-byte capacity. All 135 final-t through final-ab predecessors
  remain frozen. Final-ac is `STATIC_CONSTRUCTED` / `UNINSTALLED` /
  `UNEXECUTED` / `NOT_QUALIFIED`, pending manager reproduction and fresh
  independent review. The exact final-aa launcher and empty root:admin 0701
  bootstrap child remain unchanged. No sudo, cleanup, final-ac install/action,
  account/image/mount/network/package/VM/Node/PID-1/target execution,
  source-construction mutation, deletion, Git status/index operation, commit,
  push, secret access, temporary artifact, cache, or log occurred.

## 2026-08-20 final-ac initial-entry durability rejection / final-ad successor

- Independent final-ac review accepted its reconstructed no-replace initial
  journal design but returned `REPAIR_REQUIRED` for two reachable bootstrap
  crash states. The new `.journal-initial` name was not descriptor/name
  authenticated and directory-fsynced before payload writes, so a crash before
  its first directory fsync could legally recover as either an empty stage or a
  temp-only stage. Rollback returned inertly for the exact empty root:wheel
  0701 stage instead of reconstructing the initial journal. Final-ac remains
  frozen, uninstalled, unexecuted, and non-actionable.
- Final-ad authenticates the newly created root:wheel 0400 temp descriptor
  against its descriptor-relative name, device, link count, and zero length;
  it then fsyncs the retained stage directory before truncating or writing any
  payload. Recovery accepts only the two exact bootstrap namespaces, empty or
  temp-only, while parent and stage are both root:wheel 0701. Empty recovery
  creates, authenticates, and entry-fsyncs the temp; temp-only recovery
  authenticates and entry-fsyncs the retained temp. Both then reconstruct the
  exact independently derived bytes and continue through the inherited file
  fsync, same-directory `RENAME_EXCL`, final directory fsync, and reopened byte
  verification.
- Production-derived fixtures now model six crash boundaries and eight legal
  namespace outcomes: empty or temp-only before the temp-entry fsync;
  temp-only from entry fsync through file fsync; temp-only or final journal
  around rename until the final directory fsync; and final journal afterward.
  Seven source mutations are rejected, including removing the newly created
  temp authentication, removing the pre-write directory fsync, restoring the
  empty-stage early return, removing truncation or final directory fsync,
  replacing no-replace publication, or bypassing rollback reconciliation. All
  final-ac bootstrap-group and inherited source-kind/loader/account/terminal/
  Sandbox/receipt/replay gates remain passing.
- Frozen final-ad identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `ec59a15e10fcb3d8f59a8cb633c2e3f06c650df72205fa447b0c552ec4752f3e0b4acc50e9484aca78d589cb4a36fc8d`;
  execution 9,952 /
  `991176e7a0aa6c58eb97c957f0eb25e2cc6d6ca12b4a813a41e79dc65eff46f2b5425a051c88f7d4a03012f6508cc204`;
  plist 3,659 /
  `b8bdc43a6157bc951c6c6fd8ae4a726eded81a3e3bfdde1d4108357ee7476e936a03e50fef6bb57281bb43b43800deb2`;
  driver 13,216 /
  `954d92fda48c1e9a4cb5361ab457b846b295874c56c5a6e40a36175f225724c05295864500813f39e99cba190c8c3807`;
  installer 149,967 /
  `00d4364df0316ad46ccb197faed58f8234a4200a2112b658cd6512fd0f090ecb8c1baf04d81301505fb16a14f96712d5`,
  normalized-self
  `a727dbb3c12b642d4a8a3b7c528788416f48f0664fefb8b7ed470fea1e9b7ba188dd44bd226f7afd9f9589bdd58c828e`;
  generator 56,006 /
  `a00027e28034a8dfad55160b1b8683c9fea45202af6ac4221cd8dfa5da6d2af6850b4d1fa00bb5166fa0ea503ff53892`;
  authority 78,580,728 /
  `178c0b1d635686c9e468f81475c26cd9fd809519e34331dd2489efed4662869f72c65005fd09f047a26883362802ba55`;
  helper 49,600 /
  `4931b1b2eaa9e8bb77ceadd8ed19ff8fad9d53c5d9c6c48a8e8020de07e6b9b258b99e9b1e4de8cca2d31e7b9d598852`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `e2247771c1cf14d55b579420770583d9e0b4e815d1842614a65a161d784982296015c3a6585f08c4333b7afcbb5a3ddb`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 94,638 /
  `49e3981d79a91873646c273a1efb7d60757bcb91162eb5a00d61388684feadf0da4b756f911f348b5d0b7f567064c200`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AD_STATIC_FIXTURES_PASS` reports
  `initial_journal_crash_checkpoints=6 initial_journal_namespace_outcomes=8
  initial_journal_invalid=3 initial_journal_source_mutations=7`; strict replay
  remains 1,175 files / 1,174 assignments / zero failures; authority remains
  229,751 rows at 17,179,869,184-byte capacity. All 150 final-t through
  final-ac predecessors remain frozen. Final-ad is `STATIC_CONSTRUCTED` /
  `UNINSTALLED` / `UNEXECUTED` / `NOT_QUALIFIED`, pending manager reproduction
  and fresh independent review. The exact final-aa launcher and empty
  root:admin 0701 bootstrap child remain unchanged. No sudo, cleanup, final-ad
  install/action, account/image/mount/network/package/VM/Node/PID-1/target
  execution, source-construction mutation, deletion, Git status/index
  operation, commit, push, secret access, temporary artifact, cache, or log
  occurred.

## 2026-08-20 final-ad later-journal rejection / final-ae successor

- Independent final-ad review accepted its initial-journal/bootstrap repair
  but returned `REPAIR_REQUIRED` because every later checkpoint still created
  `.journal-next` and wrote payload bytes directly into that candidate name.
  A crash after create or during write could leave a partial candidate that
  recovery attempted to parse as authoritative and could not reconcile.
  Additionally, an exact sequence-zero current journal plus exact sequence-one
  successor was rejected by initial reconciliation before the general
  sequence+1 promotion path. Final-ad remains frozen, uninstalled, unexecuted,
  and non-actionable.
- Final-ae uses three distinct roles for every noninitial checkpoint:
  `journal.json` is the current authority, `.journal-work` is the only payload
  target, and `.journal-next` is a complete candidate only. It authenticates
  the newly created root:wheel 0400 work descriptor/name at zero length,
  fsyncs the retained stage namespace before writing, fsyncs and authenticates
  the complete work bytes, publishes work to candidate with same-directory
  `RENAME_EXCL`, fsyncs the candidate namespace, validates exact canonical
  sequence+1 content, atomically promotes candidate over current, fsyncs the
  final namespace, and revalidates the retained descriptor at `journal.json`.
- Recovery classifies current-only, current+work, and current+candidate while
  permitting ordinary later stage entries and rejecting unknown `.journal*`,
  work+candidate, duplicate, candidate-only, wrong identity, oversized,
  substituted, partial-candidate, and stale/skipped candidate states. Exact
  partial work is authenticated, unlinked through the retained descriptor,
  checked for zero links, and directory-fsynced so recovery resumes from the
  current checkpoint. Exact full sequence+1 work is file-fsynced and continues
  through candidate publication/promotion. A valid sequence-zero current with
  work or candidate now reaches this general reconciliation path.
- Production-derived fixtures exercise the first stage-lockdown intent, a
  representative later image-seal intent, and its completion across work
  create, mid-write, file fsync, candidate rename, candidate directory fsync,
  current+candidate promotion, and final directory fsync. They model ten legal
  namespace outcomes per transition, reject eight stale/partial/substituted/
  multiple-candidate cases, and reject seven source regressions. Final-ad's
  initial journal/bootstrap fixtures and every inherited source-kind/loader/
  account/terminal/Sandbox/receipt/replay gate remain passing.
- Frozen final-ae identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `96e38f899eaaaa35e864ea206d723edf680a116f4f38f9042a3b37b268377196ea19255aadd01ae5601141ac548c0a76`;
  execution 9,952 /
  `d8c2233d15b53ab7091e0bbdaa4066a059a03598e1cd49314a6e40980fcaed0a3f646abbd10504e67507bd95f8a8d004`;
  plist 3,659 /
  `8685c91fff4e53d359ded5e9f19ade10917eaedcdeb4b4a97ef6e6531189933c586216867bfca8669955f70b31ed50f9`;
  driver 13,216 /
  `4d8887c0166fe3e6e2873ad021315fa37756ac7c7f42321cb656c5957ae9c47cc72455e6d122d2036f65d2ac5f637871`;
  installer 157,729 /
  `ca3374815308bf29488449401ea1f08a38252e34d6b93ef136759a02c338ff5ee606ce3c8f19e97fb465e369092b6a3b`,
  normalized-self
  `e5ac070c4b796907031ce8837334926bddc18de3b55f3db191784726e0dc1cc4e2c6850ecab365355880c32882e7f610`;
  generator 56,006 /
  `4ee8d1a50fc4d6138f7b6ce01bbd2142e212f75e50525dddf56a66136e1e19887b86822fd1291b544c08de920c3ae97a`;
  authority 78,580,729 /
  `f9b95fa242dfb7b2318306a4429e9898f336e8f6d86e81dbcd9e55928f1b0772ceeead4380d03945b1516e01479efc2e`;
  helper 49,600 /
  `135b6e53fe55a73a13b526042cb5577579a15984fefbd4deed6f3dd3d2c90d13752a5f5ef945603c966abb07a870a55e`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `d7e7a476f53e1a37bc7f64e56f61a34bcd1ecd3c149cbed6d39d2b5450a53fd52edad4b3c7c567bdafa621d6d4dbc969`;
  Sandbox A/B 7,810 each /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`
  and
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 107,006 /
  `b58bb57eec7bde64e3c79d4c8d9c27e661f8add757b18592cca43ab9f1b94916a8bde825e30f0fc60b14b56a3f257b9d`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AE_STATIC_FIXTURES_PASS` reports
  `general_journal_transitions=3 general_journal_crash_checkpoints=7
  general_journal_namespace_outcomes=10 general_journal_invalid=8
  general_journal_source_mutations=7`; strict replay remains 1,175 files /
  1,174 assignments / zero failures; authority remains 229,751 rows at
  17,179,869,184-byte capacity. All 165 final-t through final-ad predecessors
  remain frozen. Final-ae is `STATIC_CONSTRUCTED` / `UNINSTALLED` /
  `UNEXECUTED` / `NOT_QUALIFIED`, pending manager reproduction and fresh
  independent review. The exact final-aa launcher and empty root:admin 0701
  bootstrap child remain unchanged. No sudo, cleanup, final-ae install/action,
  account/image/mount/network/package/VM/Node/PID-1/target execution,
  source-construction mutation, deletion, Git status/index operation, commit,
  push, secret access, temporary artifact, cache, or log occurred.

## 2026-08-20 final-ae cleanup live rejection / launcher-only command repair

- Final-ae's accepted 15-artifact family remains byte-for-byte frozen. The
  first privileged cleanup step partially ran: it authenticated and removed
  the exact empty root:admin 0701 `/Library/Application Support/sigRelay`
  child, then stopped at `FINAL_AA_RESIDUE_CHILD_UNLINK_REJECTED`. macOS did
  not report `st_nlink == 0` through the retained open directory descriptor.
  The block stopped before unlinking the installed launcher and must not be
  retried because its first target is now absent.
- Read-only census after the stop found `/Library/Application Support/sigRelay`
  absent and only the unchanged exact final-aa launcher remaining at
  `/private/var/tmp/sigrelay-m8-023-protected-build-installer.final-m`:
  root:wheel 0500, one link, 135,079 bytes, prior privileged SHA-384
  `bbd49c107cedd82652b8e1f65340b2837f0596a056d8c9514678d1d344885d4905a45a28f83c720b9c862e2f26bf5b51`.
  Account/UID 502, UID-502 processes, stage, journal, image, mount, output, and
  build residue remain absent.
- The handoff now marks the previous 4,950-byte two-residue cleanup
  live-rejected and nonactionable. Its sole current step 1 is a new exact
  launcher-only retained-descriptor block. It authenticates `/private/var/tmp`
  as root:wheel 01777 through retained `/private/var` and `tmp` descriptors;
  authenticates the exact final-aa regular leaf by descriptor/name/device,
  owner/group, 0500 mode, one link, 135,079-byte size, and SHA-384; retains the
  leaf through descriptor-relative unlink; requires the retained regular leaf
  to reach zero links with every other identity field unchanged; fsyncs the
  parent; verifies exact namespace absence; and revalidates retained,
  descriptor-relative, and absolute parent bindings. The already-absent
  bootstrap child is checked before and after unlink.
- The exact launcher-only `sh` block beneath `### Sole final-ae lifecycle` is
  4,963 UTF-8 bytes including its trailing newline and excluding Markdown
  fences, with SHA-384
  `091382fd3f139c7f4e50e27cc678b00d05cde1503e2f25ffe75c6c2f54b2ae3b78fa72fb0dd6e949a6c9f067fee44229`.
  POSIX-shell heredoc syntax and isolated Python syntax pass. The same section
  retains the exact final-ae absence preflight, source install, installed hash,
  `install-and-build`, `inspect-complete`, and `rollback` commands unchanged.
- No final-ae artifact byte changed. No sudo, live cleanup retry, install,
  build, inspect, rollback, account/image/mount mutation, target execution,
  deletion, Git status/index operation, commit, push, temporary artifact,
  cache, or log occurred during this documentation/command-custody repair.

## 2026-08-20 final-ae live HFSX-schema rejection / recovery-first split

- The final-ae launcher cleanup, absence preflight, source install, and installed
  hash check succeeded. `install-and-build` failed at `exact HFSX contract
  rejected`; one rollback attempt reached the same rejected predicate and must
  not be repeated. The exact final-ae launcher remains installed. The protected
  stage is root:wheel 0700 and contains only the exact sequence-13 journal plus
  the two generated sparse images. No account, UID-502 process, or build output
  exists. The input image alone remains associated at `/dev/disk5s2` and
  `/Volumes/SigRelayM8023Input`.
- The failure is classified as a harness/schema defect. Current macOS reports
  HFSX as `FilesystemType=hfs` and `FilesystemName=Case-sensitive HFS+`, uses
  `GlobalPermissionsEnabled` plus `VolumeSize`/`Size`, and omits
  `FileSystemPersonality`, `Owners`, and `VolumeTotalSpace`. It also reports the
  attachment writable through both diskutil and hdiutil. The preserved
  sequence-12 attach intent resolves that observation: this is the intended first
  population attachment with `readonly=false`, not the later sealed-input
  `-readonly` attachment. A successor must validate the live schema and later
  prove effective read-only state independently; it may not infer either from
  the attach argument.
- The failed rollback durably appended one exact checkpoint before the input
  contract rejection. The current journal is 4,362 bytes, SHA-384
  `81aaba001810f5d9df3dc3d5cdd15a03b17cd767aa145a3f5d3084285198bebc74ae435ee0d831173e9fb48357339edf`,
  sequence 13, phase `rollback-detach-reconciled`; its last mutation records
  the output image already detached. The corrected sequence-12 recovery v2
  attempt then failed at its journal hash gate before detach or mutation. Every
  sequence-12 recovery block is obsolete and non-actionable.
- Because correcting disk metadata, read-only enforcement, rollback recovery,
  fixtures, and a fresh 15-artifact family is too broad to mix with emergency
  live recovery, the handoff now freezes an exact detach-only command first.
  It authenticates the installed launcher, byte-exact journal and checkpoint,
  parent/stage/image identities, account/process absence, association, current
  diskutil/hdiutil schema, and underlying journaled mountpoint. It detaches only
  the exact input device and preserves every generated transaction file and the
  launcher for final-af's separately reviewed journal-aware recovery.
- Final-af's frozen design requirements are: derive the exact current macOS
  HFSX schema without requiring absent legacy aliases; bind the reviewed slice
  and whole-media capacities; prove the later sealed-input attachment read-only
  from both diskutil and hdiutil; let rollback authenticate/detach an exact
  journaled association without first demanding the failed forward contract;
  and add fixtures for the sequence-12 writable population attach followed by
  sequence-13 output-detach reconciliation, the later read-only attach, schema
  substitutions, and contract-mismatch detach
  recovery.
- The exact recovery block is 13,328 UTF-8 bytes including its trailing newline
  and excluding Markdown fences, with SHA-384
  `16f91b1f2764d1989118f1ac63b64592ac044c74acb7ebb1d8b1cbfc59fcb7cf5b67ff0f7d23428bb5019b9b2c0cc267`.
- Fresh review found that the first version retained `/dev/disk5s2` across later
  schema checks, leaving a device-node reuse race, and bound only two of the
  four observed slice-capacity aliases. The corrected block re-reads hdiutil
  immediately after every diskutil schema/capacity check, requires the singular
  image/mountpoint association still resolves to the reviewed slice, and then
  detaches by the authenticated journaled mountpoint rather than the reusable
  device name. `VolumeSize`, `Size`, `TotalSize`, and `IOKitSize` must all equal
  16,835,895,296 bytes.
- No final-af artifact was created. No sudo, detach, cleanup, deletion, final-ae
  action/rollback retry, account/image/mount mutation, build, target execution,
  Git status/index operation, commit, push, temporary artifact, cache, or log
  occurred while constructing this recovery authority.

## 2026-08-20 final-af preserved-predecessor successor

- The post-detach final-ae transaction is preserved rather than recursively
  deleted. Final-ag supersedes the unexecuted final-af draft with an exact
  14,016-byte predecessor block (SHA-384
  `2c806215b3e02b3a8cb196eacb9c229ab574c06e00389f61cbf5b7e3a15f70504bac863e8ca77ded6bafb7f6ebeabd57`)
  publishes a root-only launcher copy and authenticated anchor inside the
  retained stage, atomically renames `sigRelay` with same-parent no-replace to
  `.sigrelay-m8-023-final-ae-detached-recovery`, fsyncs and revalidates it, and
  unlinks the installed final-ae launcher last. Temp/copy/anchor/rename/unlink
  checkpoints are retryable; source+target coexistence is rejected.
- Final-af binds that preserved predecessor in its own preflight. It replaces
  legacy HFSX plist aliases with current macOS `FilesystemName`,
  `GlobalPermissionsEnabled`, four equal slice-size keys, and three equal
  whole-media keys. Both writable population and sealed read-only attaches are
  proved through hdiutil plus diskutil before reads. Rollback rebinds and
  detaches an exact journaled association without demanding the failed forward
  metadata contract, and accepts only journal-authorized hdiutil mountpoint
  auto-removal.
- Final-af remains uninstalled and unexecuted pending fresh independent review.
  No sudo, live recovery, cleanup, install, build, rollback, account/image/mount
  mutation, deletion, Git status/index operation, commit, push, temporary
  artifact, cache, or log occurred.
- Frozen final-af identities (bytes / SHA-384): graph 260,276 /
  `9010e91b...e80eb746`; overlay 385,865 / `31047fe5...eafa965ce`;
  execution 9,952 / `a7c41871...9471fd8e`; plist 3,659 /
  `ef3b25c6...16c75452`; driver 13,216 / `4a4d276e...c495b963`;
  installer 162,997 / `7d1ef1aa...a1a73038`, normalized-self
  `52633d1f...d5f817a2`; generator 56,006 / `ac2cf52a...0ea3b536`;
  authority 78,580,729 / `fc94366e...458e4e1f`; helper 49,600 /
  `8652a3f3...3791e7e5`; wrapper 2,401 / `fb393d50...f02a26d`;
  runtime 26,693 / `f71d09fd...1db01ee2`; Sandbox A/B 7,810 /
  `17b1e01a...9706aa3`, `d3fd1362...deb9834`; fixtures 110,499 /
  `a7df9bed...1718d100`; config 46,874 / `f9080968...9800b46`.
- Gates pass: `FINAL_AF_STATIC_FIXTURES_PASS` including
  `current_macos_disk_schema=1 predecessor_recovery_anchor=1
  disk_contract_source_mutations=7`; strict execution authority remains 1,175
  files / 1,174 assignments / zero failures; static authority remains 229,751
  rows at 17,179,869,184-byte capacity; all 180 final-t through final-ae
  predecessors have census SHA-384
  `9f73ef26cd527a35622e2b9483e0c411f6725e29def07b1707e4dda37c1d61c9ad2796ceea04271f44eefa0ac07d1689`;
  `git diff --check` passes.

## 2026-08-20 final-af forward-detach rejection / final-ag successor

- Fresh review accepted final-af's current-macOS schema, read-only proof,
  rollback detach, preserved predecessor, and anchor design, but rejected the
  production forward `detach()` path because it still detached by a reusable
  device node and required the mountpoint to remain after hdiutil returned.
  It also found that the predecessor block opened `/private/var/tmp` without
  retaining and revalidating its exact parent custody through launcher unlink.
  Final-af remains frozen and unexecuted.
- Final-ag checkpoints detach intent, immediately re-reads hdiutil and requires
  the exact image/device/mountpoint association, detaches by the authenticated
  mountpoint, verifies association absence, and accepts only the exact retained
  empty journaled mountpoint or hdiutil auto-removal authorized by that intent.
  Fixtures derive this production order and reject three forward-detach source
  mutations across six crash boundaries.
- The corrected 14,016-byte predecessor block (SHA-384
  `2c806215b3e02b3a8cb196eacb9c229ab574c06e00389f61cbf5b7e3a15f70504bac863e8ca77ded6bafb7f6ebeabd57`)
  authenticates retained `/private/var` root:wheel 0755 and descriptor-relative
  `tmp` root:wheel 01777, same-device and absolute/path bindings, preserves
  those identities before unlink, and rebinds retained/relative/absolute
  identities after unlink and parent fsync.
- Frozen final-ag identities (bytes / SHA-384): graph 260,276 /
  `9010e91b...e80eb746`; overlay 385,865 / `6802e2c3...6ab315c5`;
  execution 9,952 / `222a9322...9115ecef`; plist 3,659 /
  `fab97cfa...94441e61`; driver 13,216 / `541382d8...7cb04528`;
  installer 163,487 / `df3bf2f0...1909ab84`, normalized-self
  `f2abb61a...af4c99ab`; generator 56,006 / `e02cd491...1a5fc572`;
  authority 78,580,729 / `263b3b1f...576ace35`; helper 49,600 /
  `331ef1b9...da95efac`; wrapper 2,401 / `fb393d50...f02a26d`;
  runtime 26,693 / `b75d64e5...564eb50d`; Sandbox A/B 7,810 /
  `17b1e01a...9706aa3`, `d3fd1362...deb9834`; fixtures 111,703 /
  `955f58da...4e593115`; config 46,874 / `f9080968...9800b46`.
- `FINAL_AG_STATIC_FIXTURES_PASS` includes
  `forward_detach_crash_checkpoints=6 forward_detach_source_mutations=3
  disk_contract_source_mutations=10`; authority remains 229,751 rows at
  17,179,869,184-byte capacity; all 195 final-t through final-af predecessors
  have census SHA-384
  `d1f7bf802f573fbc465c1cc5e84b89a6c136f4f4820f33d4f110ee98ce73b32ea931bd5267b787d8b7d8551cfbb4bef6`.
  Final-ag is uninstalled, unexecuted, and not qualified pending fresh review.

## 2026-08-20 final-ag disposition/fixture rejection / final-ah successor

- Fresh review accepted final-ag's production mountpoint detach repair and
  retained-parent custody design, but found that the exact disposition heredoc
  called `named(...)` three times without defining it. Its reported six
  forward-detach crash checkpoints were also only a printed count rather than
  six executed, production-derived states. Final-ag and its disposition remain
  frozen and unexecuted.
- Final-ah defines the descriptor-relative stable-identity `named(dirfd, leaf)`
  helper before every callsite. The fixture parses the exact documented
  heredoc, rejects any unresolved bare-name call, and runs its descriptor-only
  `/private/var` -> `tmp` preflight live as the unprivileged review account.
  That branch contains no mutation primitive and exits before the root-only
  disposition path. The exact block is 14,897 UTF-8 bytes including its
  trailing newline and excluding Markdown fences, SHA-384
  `70f89d488f4a02b9653e053e1b11090ac46dc41d44907c35c86ec8826bffe109460c6b8ebbcad83d218a6cda6b463d94`.
- Production now exposes and uses one `classify_forward_detach_state` at the
  intent-before-rebind, post-rebind/pre-detach, and post-detach boundaries.
  The static fixture executes six outcomes: intent-before-rebind;
  disappeared/changed association rejection; exact post-rebind state;
  retained-empty mountpoint; hdiutil auto-removal; and post-detach association
  remains rejection. It also rejects eight classifier/control-source
  mutations. All accepted final-ag rollback, schema, read-only, mountpoint,
  predecessor-anchor, and terminal semantics remain intact.
- Frozen final-ah identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `ac22e3ddcded3cb25ff08600c1c232dc6298757023b22ba6111e4c50b11cb5e3f60684bc0b1aa4c0a89e3c91abd474a7`;
  execution 9,952 /
  `d1e324e1a0d04a9b6c57cdb1ecab2e69df71c6d48e19fed3a0b174610eff3d5b173607b7b8cfb901f963c7959c432ee5`;
  plist 3,659 /
  `c722ddcdae058d2f0a861653821033688160dfe957448399b0c8798c275bff83f3d89e948bde1a7356e809fd4ed2595e`;
  driver 13,216 /
  `1c5c7b1f18156166f7e6fdcc397cee46c77c6b0612aaa32d85b541ddde2c6f6fef6a0b49e886412b2e2558d5596e99c5`;
  installer 165,099 /
  `1e1448d69d2ae7be98814b43bf48c7b79168e781f94cae53212ff5834fac2f2f55c2031bdb1b1e414cf471c9661e0bf4`,
  normalized-self
  `148395f508ff0c3c206bca1ca3815f10197895b9dd9b3d0b6bc8e26872d74ef18d746bf4a970828b07a7b3cd43def02e`;
  generator 56,006 /
  `7ce097d00c3a6ba0fabc9aa3bbcd048a43cfb5329e6d68150b62603fa2abd14d2995ff62f4a6210819214748641a985c`;
  authority 78,580,729 /
  `c56f1b85ec0c379f70d003b3dbd7fc9c8c44dc092a1640bdae8b56a467d16e222b4b10d194e038231a9f0c91e236fbcb`;
  receipt helper 49,600 /
  `714ac90da870db118bf04874f15252c878fad04912ae8f7b9d310fc6628894f9840c625d87be22f3ee2a978171b2c524`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `c54e834194203dc8d70d8289e2d84aaffcc495bc88299ee5c9acaed62800696001bf0313280befca164ae72d6e3328e5`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 118,937 /
  `e31d71cfeb489cad99264b6ea7b5c31834c30b9d80f48dd2adad4c388d8352714e7ef3bf20c8dd2db637e0de6c0249ba`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AH_STATIC_FIXTURES_PASS` includes
  `disposition_name_resolution=1 disposition_live_nonmutating_preflight=1
  forward_detach_state_outcomes=6
  forward_detach_association_change_alternatives=2
  forward_detach_source_mutations=8 disk_contract_source_mutations=15`.
  Authority remains 229,751 rows at 17,179,869,184-byte capacity. The 210
  final-t through final-ag predecessors each remain at their frozen identity;
  their UTF-8 filename/size/SHA-384 TSV census (byte-sorted, trailing newline)
  has SHA-384
  `c672ea5830ea98f1925dc311db918aa010e8abdad7e623ad9d1cdf7b471dd63d6bd074eadf1199cce39ab45b87ed7522`.
  Final-ah is uninstalled, unexecuted, and not qualified pending fresh review.

## 2026-08-21 final-ah live capacity rejection / final-ai successor

- Final-ah passed its reviewed installation boundary, but its single
  `install-and-build` action stopped at the first input capacity predicate.
  The exact final-ah launcher, protected container and stage, sequence-12
  journal, both sparse images, and writable input association remain. The
  output is unmounted and the protected account, UID 502, and UID-502
  processes are absent. Final-ah action, inspection, and rollback must not be
  retried. The earlier final-ae detached-recovery sibling remains separately
  preserved and must not be altered.
- Read-only evidence from both already-created images establishes one exact
  HFSX layout overhead: 671,824 sectors at 512 bytes, or 343,973,888 bytes.
  The 16 GiB input therefore has a 16,835,895,296-byte HFSX slice; the 24 GiB
  output has a 25,425,829,888-byte HFSX slice. Final-ai accepts only these two
  reviewed whole-media sizes, exact repeated-value agreement, and this exact
  fixed overhead. It rejects any one-sector deviation, oversized value,
  malformed report, or unsupported media size.
- The exact final-ai predecessor recovery preserves and revalidates the prior
  final-ae sibling, durably publishes an authenticated final-ah launcher copy
  and root-only anchor, freshly rebinds the exact input image/device/
  mountpoint association, detaches by authenticated mountpoint, reconciles
  only the exact retained-empty or auto-removed mountpoint state, performs a
  same-parent no-replace terminal rename, and unlinks the installed launcher
  last through retained `/private/var` and `tmp` descriptors. The exact UTF-8
  bytes after the fixed 47-byte sudo/Python launcher line through the closing
  `PY` delimiter are 24,061 bytes; the launcher line and Markdown fences are
  excluded. Their SHA-384 is
  `bcfc3fb7efd2396cc41300f6c6b09d5d59dca5d9dc8c2fc595dd76f8cb3931f292deb156a19878ae5d9cd094823acebe`.
- Frozen final-ai identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `efabee4573080da31d8f9dd3b4f4dd68c40dcdf5e72eac8710817d3718f1a1986c545749b7b76658431e3d504aabc892`;
  execution 9,952 /
  `02948ff0ce0cb7a2c120d511d0a7a81ba1ec07761eec23200bf491a362c7a8b3900007421c3a7fecaba4146eb2820049`;
  plist 3,659 /
  `008871534229bebe72f11cf634ae5a6429aa85922ac7c30cc4948073a49f9f305f536c797902e846c500181404a09e53`;
  driver 13,216 /
  `13444b66bee4c31eb28477034fac9d94ca4e5816f78d0800108cc599f3f4d67bbd2142e437a732725eba61686ece8f55`;
  installer 173,028 /
  `bf5a3a2f0484fbd65241ecdbef7785fa4750bc64bb9b6a506ab07ddaf571929f69e5f9e9fda829ccf0eabdc6f328e162`,
  normalized-self
  `8de1e2e580002a700c2a06dd5fcaed74203b2331fd76d4134016450c21d6eff7945ba1ca050de3c3718fed4519f97e29`;
  generator 56,006 /
  `900aa507554d7467eccec37fb4687eb65ab2b221aedf942407b9da689943e454dfcf9675abe93b55874a72429e152573`;
  authority 78,580,729 /
  `87b085027480129ca6d32766bda0889dd6d3a2ed99410d372c3b67bf2d9c3f9209020ee1720827382343bffdaccd0501`;
  receipt helper 49,600 /
  `c960e608dd4c34f40688df7cfd691529b84d484edf2227ee06429ad60eac17bc1d29f1eb88d16ab732a8b24085de1ad3`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `ddc64a3b6d7f233632e9718b4d712b100304a6dc273221f67f9a1e2591850a148f871c33c39e57df2fa402ad33ab768e`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 128,353 /
  `2b46b6bb6a096b2786e853109fd4386b4cbbdf642e00b3efd1d2f5307c17c4b1028380f4ae1838e1e076ef354491a83e`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AI_STATIC_FIXTURES_PASS` includes
  `recovery_name_resolution=1 recovery_live_nonmutating_preflight=1
  predecessor_recovery_states=6 predecessor_recovery_source_mutations=7
  hfsx_reviewed_media_sizes=2 hfsx_capacity_boundary_rejections=6
  hfsx_capacity_malformed_rejections=6 hfsx_capacity_source_mutations=4
  source_type_substitutions=1080 zero_regular_rows=180
  direct_driver_homebrew_callsites=8 physical_strip_regression_rejections=1`.
  Strict execution authority remains 1,175 files and 1,174 assignments with
  zero failures. Protected authority remains 229,751 rows at
  17,179,869,184-byte capacity, 9,199,673,344 bytes allocated and
  2,299,918,336 bytes headroom. All 225 final-t through final-ah predecessor
  artifacts remain at their frozen identities; their UTF-8
  filename/size/SHA-384 TSV census (byte-sorted, trailing newline) has SHA-384
  `b3ba84373aa52ac3bed69e44b1b989af80b486732511b97916ec88750dc88bb6c41d7e837a4294fe24eb88966b1f0863`.
  Final-ai is statically constructed, uninstalled, unexecuted, and not
  qualified pending manager reproduction and fresh independent full review.

## 2026-08-21 final-ai recovery review / final-aj successor

- Fresh review rejected final-ai before any administrator action. An exact
  pre-existing publication file or temp was byte-validated but not itself
  fsynced, the retained stage was not fsynced on every resumed publication,
  and a resumed target-present namespace did not unconditionally fsync and
  rebind the support directory before launcher unlink. A second interruption
  could therefore lose the recovery copy/anchor or renamed namespace after
  detach. Final-ai recovery and every final-ai lifecycle command are frozen,
  superseded, and non-actionable.
- The same review found predecessor custody too shallow. Final-ai retained
  only the outer final-ae directory while closing its stage, journal, images,
  launcher, and anchor; production rollback also omitted predecessor
  validation entirely. Final-aj parses and authenticates both exact journals
  and anchors, binds both sparse-image identities from their journals, retains
  every directory and leaf descriptor through recovery, and revalidates both
  evidence siblings immediately before and after detach, rename, and launcher
  disposition. Production `install-and-build` and `rollback` each validate the
  older final-ae sibling and then the immediate final-ah sibling before their
  first persistent mutation. `inspect-complete` remains read-only.
- Final-aj publication has three executable production-derived states:
  fresh, exact-temp resume, and exact-final resume. Every accepted existing
  file is fsynced after identity/byte validation and the retained stage is
  fsynced before progress. The source-retained and target-durable namespace
  classifier rejects an unfsynced target, surviving source, changed target,
  simultaneous final/temp, and all incomplete authority combinations.
  Target-present retries unconditionally fsync and rebind the support
  directory before any launcher disposition; the installed final-ah launcher
  remains unlink-last.
- Final-ai's accepted HFSX classifier is preserved semantically unchanged:
  only 16/24 GiB whole media, exactly three equal whole values and four equal
  slice values, and exact 671,824 * 512-byte overhead. All malformed,
  one-sector, oversized, and source-mutation cases remain rejected.
- The exact final-aj recovery bytes after the fixed 47-byte sudo/Python
  launcher line through the closing `PY` delimiter are 33,834 bytes, SHA-384
  `387092010e766d8c7b08b13ad591c2f019430aaefc2a0b12a99c17fec88afc63334f07528c1266795b3689b3aed75f74`.
  Its sole success marker is `FINAL_AJ_PREDECESSOR_RECOVERY_PASS`.
- Frozen final-aj identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `ea85086077c1e55a410828cc2c72252031867299387a82bb83aff1734697df5a4d586296f4b0fa0c9091e7451f40551d`;
  execution 9,952 /
  `558310af557a2a827fb510e4cb7441622fdef92dea87cdff0ec2f80e3f8c891071007a63b6b4df57df0f6dea54ba6ad3`;
  plist 3,659 /
  `36a62d2777bc8b4a412f7d3672628dc854e369e82bc83d1c54d01176fb8fb979c112f35af96df0c0368f6d602bb4b187`;
  driver 13,216 /
  `6bf640912d7a337a6c0c3290902bc0ca2b483a0349ac4a863a0eb9de3d885be4138f8ab58f06747d9af1be1ea048d69b`;
  installer 181,100 /
  `63fb28beeb64ed7379a7d7e15784cc36efa5a79d4db59f9a3c58c1b0f243cbcf059b27c25540dfeb510d6a0bb5e18342`,
  normalized-self
  `fdcf3a78dfd7d798ad29c84ae09d6212a6b0d9e74b45f62bbabf66be32a097474ac49b033b77b62b05c30e99b90f7eb0`;
  generator 56,006 /
  `aafffbf6caa3a7ee96b4edd5fc3a1a0a53b68e2a1805c6ee677adcf5ed1e3435934e148ab87f8c3bc0de4ea8c3aa7345`;
  authority 78,580,729 /
  `6165fa7bbe480df21234d505589011d4f986c8b6fb7034666e1ee4b22f1b005cadfbb3db870009d43d101698c5a5a814`;
  receipt helper 49,600 /
  `c8ec8c3b1d72b7a3049fbe48ac4337bd929ea7531f65caf97436e73271011b99be751baf32b19a3a0cfe1ef03b4c7586`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `c5722c9fa1a83ff349f8b94d47174e190977d69fe566b2e3a9b8bd2e1308611a9153f98604c756e59e774d4ab2c2e263`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 137,388 /
  `9bf473ce4851b2dc2048717d69c1fd4036819d2dbfb41092aeb19b806f9cde7a69e6a6538b9d5c9c5e67eed27c161bfe`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AJ_STATIC_FIXTURES_PASS` includes
  `predecessor_recovery_states=6 predecessor_publication_states=4
  predecessor_namespace_durability_states=4
  predecessor_deep_recheck_checkpoints=6
  predecessor_recovery_source_mutations=18
  predecessor_lifecycle_source_mutations=12
  disk_contract_source_mutations=30`, while preserving all inherited loader,
  eight direct Homebrew callsites, physical-strip rejection, 1,080 source-kind
  substitutions, journal, account-deletion, terminal, receipt, Sandbox, and
  strict execution-authority gates. Protected authority remains 229,751 rows
  at 17,179,869,184-byte capacity, with 9,199,681,536 bytes allocated and
  2,299,920,384 bytes headroom. All 240 final-t through final-ai predecessor
  artifacts remain at their frozen identities; their UTF-8
  filename/size/SHA-384 TSV census (byte-sorted, trailing newline) has SHA-384
  `70918cd3604fc3b00e28705c970430e16970ade3d63bf662b8f3cf6ba4071d9e226f9aaf5339b3886b53e18e8210cbb0`.
  Final-aj is statically constructed, uninstalled, unexecuted, and not
  qualified pending manager reproduction and fresh independent full review.

## 2026-08-21 final-aj real-history rejection / final-ak successor

- Final-aj's one predecessor-recovery attempt failed closed at
  `FINAL_AJ_PRIOR_RECOVERY_JOURNAL_MUTATIONS_REJECTED` before detach,
  publication, rename, launcher disposition, or any persistent mutation. It
  must not be retried. The authenticated final-ae journal has sequence 13 but
  exactly 11 mutation rows; the authenticated final-ah journal has sequence 12
  and exactly the 10-row prefix. Final-aj incorrectly treated sequence values
  as row counts.
- Final-ak replaces the guessed counts with one semantic classifier in the
  installer and the same executable classifier in the predecessor-recovery
  heredoc. They require the exact row names, sequences `1,2,3,5,6,8,9,10,11,12`
  and optional `13`, detail dictionaries, root-only 0701-to-0700 lockdown
  identity transitions, exact 16/24 GiB image rows and capacities, mountpoint
  identity, writable input attach, and output already-detached reconciliation.
  Production validates both histories before the first detach or other
  persistent mutation.
- Independent synthetic histories execute both classifiers. The four exact
  history/classifier combinations pass; 218 row sequence/name/detail,
  omission, duplication, and reordering variants reject; four restorations of
  the invented 12/13-row premise reject. Source gates reject bypasses and a
  current/prior classifier swap.
- The exact final-ak recovery payload after its fixed 47-byte sudo/Python line
  through the closing `PY` delimiter is 38,077 bytes, SHA-384
  `18fff774ac7ce0564aa12ce2db6215de24c59d4e9ce7583106237b74ee1317b7e8b4e758da95b53481afaa07b0944098`.
  Historical final-ah, final-ai, and final-aj payloads re-hash exactly at their
  frozen identities.
- Frozen final-ak identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `48f85a4e9c5e99661be614670afd20a49adc6a427f6de27fe6960299f48561ae42f7df5ccce37fb7f8665037b6ab7429`;
  execution 9,952 /
  `9a6f40016f72ec6f8226376664510355504e34f11f8c603789800f656b79ad92d81ae94d4aaa46fa20451547caaf1fd9`;
  plist 3,659 /
  `26bcf58286004bcd06b8aee958ef90ee49e55ed29d98bc399d6bbdc0e4e50171f797bc7d61d27616f93f7562752f2530`;
  driver 13,216 /
  `760bf3cba3d6df777efad540ad8ca193cc039c0bec7bad74212ba4ce0d6662e6f29fd9b8ac09d90d43b50901339fd75b`;
  installer 185,733 /
  `63170223d186a778515c24aa6ba96b31bfe07884ee38efe64991c8d355ed96a8108d94d16ca780dbd8f270f7a3d85e77`,
  normalized-self
  `4dc70ef89135ec248a35191bbe59d967577afa555153b5da6e961fa273cdecb0561057664df6373db4342ca5a99f5a5b`;
  generator 56,006 /
  `6b60438ebdedecbe718e6cb480d633f724cdcabaed54b967432adcd123a7c946b1c6616ba47688a21b6fbd6a21770d9c`;
  authority 78,580,729 /
  `a97bd26f9b25c6ca2174fecf38ecaf774d04c929ff4c5e714f7d161bc2b2aa19ae42deb3b733d0836c64aa86a6e2047e`;
  receipt helper 49,600 /
  `21b2d0a61cee313656f8064c2dbefa009088b2a34d8bf9d91bb50cd1d2c893d28d89af3fc2b15f36be15e12f3e604cd0`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `09b292e17035104d244e151ee92a75b4ea5adf33cf6d59ce435d60e4fc2df2d753bb3e6021ef1396926a02705fa381f4`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 149,090 /
  `139e97e6c03fa857ce008d54e28977c2eec76fdf42352fcc92eca9351f01218f84d7e96976739d87685db70d7c6b88e8`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
- `FINAL_AK_STATIC_SYNTAX_PASS`, `PLIST_FIXTURES_PASS`,
  `FINAL_AK_STATIC_FIXTURES_PASS`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  and `STATIC_AUTHORITY_PASS rows=229751 capacity=17179869184` pass. The
  authority records 9,199,693,824 allocated bytes and 2,299,923,456 bytes
  headroom. All 255 final-t through final-aj predecessor artifacts remain at
  frozen identities; their filename/size/SHA-384 census is
  `bb35bf70b5ccf73be291d431708501963a9493c3427ffc045101db5aa8e33a6a951cb67a97250a77e4446ce1ed04671c`.
  Final-ak remains statically constructed, uninstalled, unexecuted, and not
  qualified pending manager reproduction and fresh independent full review.

## 2026-08-21 final-al documentation-authority repair

- The task metadata and highest-precedence `Current Exact Next Step` still
  named final-aj as pending and an obsolete 2026-08-13 `OWNER_GATE`; the task
  board still described pre-final-v construction. Those directives are now
  superseded without rewriting their historical evidence sections.
- Task, board, and handoff top now agree: final-aj recovery failed closed before
  mutation and is non-actionable; final-ak construction, manager reproduction,
  and fresh full technical review are accepted; no owner gate remains; the
  exact unexecuted final-ak predecessor recovery is the sole current
  administrator action. Only its pass marker permits the documented final-ak
  preflight/install/hash/`install-and-build`/`inspect-complete`/`rollback`
  sequence in order.
- The final-ak 15-artifact inventory remains byte-exact with census SHA-384
  `78b0027ef315fe2c3fca02f983b03c5efdeca033823fe2d2e126f374cd630bc45adcc9c3058dafdeec10cfad239cadc7`.
  All 255 final-t through final-aj predecessors remain unchanged at census
  `bb35bf70b5ccf73be291d431708501963a9493c3427ffc045101db5aa8e33a6a951cb67a97250a77e4446ce1ed04671c`.
  Final-ak normalized-self and all four frozen final-ah through final-ak
  recovery payload identities remain exact.
- `FINAL_AL_DOC_AUTHORITY_CONSISTENCY_PASS`, before/after identity gates, and
  `git diff --check` pass. No sudo, recovery, lifecycle, cleanup, live-state,
  account, image, mount, build, target-execution, or Git index/history action
  occurred. This documentation candidate awaits manager reproduction and a
  fresh focused authority review.

## 2026-08-21 final-ak Python 3.9 rejection / final-al successor

- Final-ak predecessor recovery completed at its exact accepted marker and
  preserved both final-ae and final-ah under separate root-only recovery
  siblings. Its one following `install-and-build` attempt failed before any new
  transaction because macOS `/usr/bin/python3` 3.9.6 evaluated the nested
  annotation `mode: int | None`. Final-ak action, inspection, and rollback are
  non-actionable and must not be retried. The sole new residue is its exact
  root:wheel 0500, 185,733-byte launcher at SHA-384
  `63170223d186a778515c24aa6ba96b31bfe07884ee38efe64991c8d355ed96a8108d94d16ca780dbd8f270f7a3d85e77`.
- Final-al changes that annotation to `Optional[int]` and independently scans
  every production argument, return, and annotated assignment, including
  nested definitions, for `ast.BinOp(ast.BitOr)`. The exact isolated
  `/usr/bin/python3 -I -S -B` subprocess executes the AST-extracted production
  predecessor-history classifier against the exact 10-row final-ah and 11-row
  final-ae histories. Three mutations restoring `int | None`, `dict | None`,
  and a parenthesized equivalent reject under Python 3.9; the production
  annotation-BitOr census is zero.
- The exact final-al cleanup retains and authenticates `/private/var` and
  `tmp`, the final-ak launcher identity/size/hash, and every descriptor,
  namespace entry, journal, launcher copy, image identity, and recovery anchor
  in both historical siblings. It revalidates both before and after unlink,
  proves the retained launcher inode reaches `st_nlink == 0`, fsyncs and
  rebinds the parent, and accepts an already-absent launcher only after both
  recovery siblings pass the same complete validation. It performs no detach,
  mountpoint action, stage rename, account action, or recovery-evidence
  mutation. The Python body is 17,557 bytes / SHA-384
  `ef0fbd0354a6797cbc66ada90c64da76e0de841ec863c9ede01221b2375e73e2603c50a6f28343dc9f8657a1e623b40c`;
  the historical payload convention including the closing `PY` delimiter is
  17,560 bytes / SHA-384
  `2e8cc019c68ef25d96b671bf0aecf03af0004afdf4830df003ea519dcb2ebc04d88c803aef1577d73cda3a1bd4afd91d`.
- Frozen final-al identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `91699354587ba41828e4dd020e1a179775fd117113cb8507824cccb587bc8fa03c42f098fd00b07e900c9019e9375e60`;
  execution 9,952 /
  `82cbb6b84959d8406f2060bec8feff97e6c67b9296ef9bf2fd4a970735235108f35205bb4b20a2eaad7f340eb5ee2ec5`;
  plist 3,659 /
  `5e63b08b4b431cd7c9f402b361401f6daaae8c1b96570c0553b7c495674aa7c9fbafeef287f4df7d71bb13eb1b4c2bb4`;
  driver 13,216 /
  `b6cc6f499ef2e9f0e86eef5eecd8cc0e6c915714f31141ff02f97fbe818393536732f6351a22eea4bf5eff3050b3d240`;
  installer 185,736 /
  `64244d4d44e2ba965dda1c762c6b4970b40af20b007ee6542acd4d47131d61005f34b781b7d73f5d9ba1b44a8ab943a8`,
  normalized-self
  `834a0a57eddb2d3e005270bee5990f2e054b1f61d9b78ec78364273ec10bcf16e8a705ccaab91a7f422f14455cd8d9c4`;
  generator 56,583 /
  `434734c2e036800a60f7ed2598eaa43da3fea5e0ffe5cc06b3b2f5397c80b8d1d0c03767d729a8e29828b1bb85847def`;
  authority 78,580,729 /
  `0eb3483d8e17544c22c4fd02ab33b0bdae5cbac643e69d1aa6df244bf2cfb281810d1d2e1389db09edbeb4fc6271fd2f`;
  receipt helper 49,600 /
  `bf10d26c8b266aeabe91a27ab62a09fb74a0480a9221e9b7deb68590ce15ad97e589e2594b9b0350291dee6f82ef0a4b`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `e4a2775652288f799e5d18ab53e5e05251877d955d72f9824a9e8f0132b31cb3f2d2e45e0655a2db5de2cc1d341bc1db`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 160,890 /
  `c18997453d4198247f2ea56e9361bfbb2e0aecd5c815a773b7fe404dd290d85de35ba2bc455824f74e09322d19d2fe5e`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `6cc96bd5bf113479f3ade9d249a0a5d5ed7b863717742b76516e54e353cd3c38b50469390b51a7d1ca2cb568b0679d42`.
- `FINAL_AL_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4`,
  `PLIST_FIXTURES_PASS`, `FINAL_AL_STATIC_FIXTURES_PASS`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  and `STATIC_AUTHORITY_PASS rows=229751 capacity=17179869184` pass. The
  authority records 9,199,706,112 allocated bytes and 2,299,926,528 bytes
  headroom. All 270 final-t through final-ak artifacts remain unchanged at
  their frozen filename/size/SHA-384 census
  `11a10f0a9c50209c15a5010dccb2433167a4a80df6678822284c9dda087bdac527b148e568411542de17050d5ff01719`.
  Historical final-ah through final-ak recovery payloads remain exact at their
  frozen identities. Full review subsequently rejected final-al before
  execution because its cleanup bound a wrongly transcribed final-ak launcher
  digest. Final-al remains uninstalled, unexecuted, nonactionable, and not
  qualified.

## 2026-08-21 final-al digest-binding rejection / final-am successor

- Full review derived the actual frozen final-ak artifact identity as 185,733
  bytes / SHA-384
  `63170223d186a778515c24aa6ba96b31bfe07884ee38efe64991c8d355ed96a8108d94d16ca780dbd8f270f7a3d85e77`.
  Final-al cleanup instead declared
  `6317022315934737d26ce817510935829496c1686875d761662641add31f9e85803d2987a83aeef6fe1f6d0ce3d85e77`.
  The mismatch was found before any final-al administrator command; the live
  final-ak launcher and both historical recovery siblings remain unchanged.
- Final-am reads the actual frozen final-ak artifact bytes in its independent
  fixture, AST-parses the cleanup heredoc's `INSTALLER_SIZE` and
  `INSTALLER_SHA`, and requires exact derived equality. It rejects one changed
  digest nibble, substitution of the final-al installer digest, a wrong size,
  final-al/final-am predecessor paths, a wrong authority-row source, and an
  omitted authority row. The generator adds the exact
  `installer/predecessor-final-ak-installer` protected-input row with the same
  independently derived 185,733-byte identity and real digest.
- All accepted final-al Python 3.9, zero-annotation-BitOr, three PEP 604
  mutation, exact 10/11 predecessor-history, launcher-only cleanup, two
  recovery-sibling custody, loader, Sandbox, source-kind, and crash-recovery
  controls remain unchanged. The corrected cleanup Python body is 17,557 bytes
  / SHA-384
  `95f51a4ecc911b731d398d950b0da667bb60de6e907b7bce7af70360a2896b5f8fe8a41cb50bf9702b945eda63788d81`;
  the conventional payload through the closing `PY` delimiter is 17,560 bytes
  / SHA-384
  `ce6025c96d84ed351d2382fd85c6abd6c39323d4a40b561c607737aa1c9b8fe32c6417c32ad6b44f9efe37a6e361c572`.
- Frozen final-am identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `166c9deffb427336a10511114ffa9ed448346eb1bda3a04325d5dfba30c2eed58442228a54c5eb683b7940474a6158a9`;
  execution 9,952 /
  `ed56a891db12f17b0b0f3fc2c059a0294e8e3551b403901df4d478d30b5ec705e231f8abbef96d67191d0ef07be366cc`;
  plist 3,659 /
  `96c1ca7450a2433e24eadd3c44faf7b134c7ccb29d3d4bd5e40760284cd20804e4566588fbf247f1b095909b41b695bf`;
  driver 13,216 /
  `e750f3a7b62139a0733509b03623a095dacf1e7eea57fee9d6590ad588da34ee04c1222bb1611eb04668392dfb4f9de8`;
  installer 185,736 /
  `8d5edaf6e91eadb76546d8ac08fb82bf4425c22b8f381e56c8d31a54e1b9503c4c1b078fcad83d4a06cae59a7a3bf0f0`,
  normalized-self
  `76eee006cfc888a2c6ea092fe13b963c8d779650dfe59120cebe4303045655853807bc8bd7b6f202caa5265e217f6fde`;
  generator 56,741 /
  `d246d8149628b15af90fd17987bcc697329071ced62f5b7fa03c51d06ce30e4434264eda7de9ebfa76ae86d282f0eedf`;
  authority 78,580,995 /
  `effcf651c1c31d1cac834c8d1d593a957d0c95f49eb0ea46897dc23270e9fdea2efb47ff4e10382f948bbb306552ba1b`;
  receipt helper 49,600 /
  `dc6ca25e633c69bdf6b7352af27c04676d3e65eff0aee7fe03a8434607b057a6914ca57d045176a38d060601ef57e1b1`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `a85ddacde8f2a01d2bdaf673e33f93a9bd78a585f75d70d2342e910a2226e97530233ec0c95d7e9bb8416c9687f75b22`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 165,287 /
  `e6c9a4fa005fbc728898d505362d4c19d6f9851d711164d00613319754cd1f667253fdfa8cf434e557c2db43214dc526`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `bd3223ac676a6f59a691291e9f00372b54925a8bc40dfe9c819932fce809edf74c741ecc0ecb9e5dd168932e4061fafe`.
- `FINAL_AM_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4`,
  `PLIST_FIXTURES_PASS`, `FINAL_AM_STATIC_FIXTURES_PASS`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  and `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184` pass. The
  authority records 9,199,898,624 allocated bytes and 2,299,974,656 bytes
  headroom. New counters are `predecessor_artifact_bindings=1`,
  `cleanup_binding_mutation_rejections=3`, and
  `generator_predecessor_binding_mutation_rejections=4`; all inherited
  counters remain intact. All 285 final-t through final-al artifacts remain
  unchanged at their frozen filename/size/SHA-384 census
  `788342841c67c034a7d54f65a41601d8e566f8681e3291da2b986417de2ddecbce93884bca44da47e2948bf5b5696ca3`.
  Final-am remains statically constructed, uninstalled, unexecuted, and not
  qualified pending manager reproduction and fresh independent full review;
  no administrator command is current before acceptance.

## 2026-08-21 final-am live cleanup rejection / final-an successor

- Final-am passed manager reproduction and fresh full review, but its exact
  launcher-only cleanup failed closed once at
  `FINAL_AM_CLEANUP_REGULAR_REJECTED` before reaching launcher unlink. The
  cleanup's `regular()` calls incorrectly required the historical sparse-image
  files' `st_size` values to equal their 16 GiB and 24 GiB virtual-media
  capacities. Read-only privileged inspection established the actual physical
  file lengths as 40,898,560 input bytes and 118,493,184 output bytes for both
  preserved recovery siblings. It also proved no persistent mutation: the
  exact root:wheel 0500 final-ak launcher remains one link, 185,733 bytes, inode
  18,504,673; both recovery siblings, stages, and leaves are unchanged.
  Final-am cleanup and every later final-am command are nonactionable and must
  not be retried.
- Final-an changes only the cleanup evidence predicate plus exact fresh-family
  and self/authority bindings. Cleanup now authenticates each retained input
  and output sparse file against the exact physical lengths 40,898,560 and
  118,493,184 while preserving uid/gid, mode, link count, descriptor/path
  identity, journal/anchor authority, repeated before/unlink/after revalidation,
  and the no-recovery-evidence-mutation contract. The production build path
  separately retains the reviewed 16 GiB and 24 GiB whole-media capacities and
  exact 343,973,888-byte HFSX layout overhead; physical backing-file length is
  not treated as virtual-media capacity in either direction.
- The source-derived cleanup fixture AST-extracts the real cleanup constants and
  `open_recovery()` callsites, compares them with independent frozen physical
  length evidence, forbids the 16/24 GiB expressions in that cleanup function,
  and rejects six swapped, nominal-capacity, or one-byte-altered values. The
  exact final-ak launcher identity remains independently derived from the real
  frozen predecessor artifact and protected by exactly one authority row.
- Exact final-an cleanup Python body: 17,630 bytes / SHA-384
  `11d8f84bdb8f094206a55e26623114e525884ad028ae08101ca066a2ed26261f203232426de7da57cc75f2c486c53363`.
  Exact conventional payload through the closing `PY` delimiter: 17,633 bytes /
  SHA-384
  `b8eaf72a71db3ff05eb62e8b89dd33541d8f4ac9e93615376c7e5c3abededc51d518f2a0e94b3aaa29ef17973711ae05`.
- Frozen final-an identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `91f0cd758d786647d42b32bdd65ac70173871450afa7b155d3c277eedf339403ab1e2e79cc7b8e25b771229228177207`;
  execution 9,952 /
  `67a8f23728057f2dd389d1d52c9e723e6bd928248b76c7aa2f17361a3db78fdc3a6e5103c483a1e317eb69ae87c5b4bc`;
  plist 3,659 /
  `5a872c8f3866860d64c200b8324373199c0aceb24f644cf3c9668a901fe7ac3f7efad4086b8c096537d8b05dc7a2c233`;
  driver 13,216 /
  `83278d57a5e19a8c60af25ed0a5679c690844bdf87816185fff4c3abf9ebe0e666799d8c22ee373325fa3445290b1335`;
  installer 185,736 /
  `b3f4b6515bea8299f09b9096fb6cb73064db64e168d5472d4044f78d73dc8ded186936ed5d5b72b8fc4096e64dab6c77`,
  normalized-self
  `89fe776e0d10151af79af495d4908df7206d064dbb70539a54218e570fe24ec69232136e83d52178fe08ffa2cc34d36d`;
  generator 56,741 /
  `08fb701799745fa0caa4a711194d0dde7bca027e48da6739fac97edc9f580b5f4c978df6f686e6c0de70d086a3ee28de`;
  authority 78,580,995 /
  `b43957ad37183750afd9b2b853394cba526b5de6e699c6dd4d2e1eac098ad81bd6b33ac665d7c57483542a622447a246`;
  receipt helper 49,600 /
  `ffff3f29a0eb48444dac83dc17c24a4232ea16033e85ee894a2655c83846751ebe667be337f4cd54e040e2f7bd1062e7`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `e72553cceb9cff89858de635f0af0dc929f1051819f0a3e10e07fbc580100f6b8610dda43c12b2ff3f3820e44368dbdf`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 167,490 /
  `cbf8ab2ffd9de919756eeee2a59a663a614399ffa08d831d12eb3f8cc63980bd885ad7bdf29a65f879cd68fef2a29fe6`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `1687886942c0f449b9643c00d62e0b0d38bb186c16790d8ed8ac3ab499d227145735e9cd2da9575b31c1f62bebd4ad02`.
- `FINAL_AN_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4
  production_annotation_bitor=0`, `PLIST_FIXTURES_PASS`,
  `FINAL_AN_STATIC_FIXTURES_PASS`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  and `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184` pass. The
  authority records 9,199,898,624 allocated bytes and 2,299,974,656 bytes
  headroom. The new counters are
  `cleanup_sparse_file_size_mutation_rejections=6`,
  `cleanup_binding_mutation_rejections=4`, and
  `generator_predecessor_binding_mutation_rejections=5`; all inherited controls
  remain intact. All 300 final-t through final-am artifacts remain unchanged at
  their frozen filename/size/SHA-384 census
  `c3155034750a4b4a305f155447c2b3619377268ad55a2f5fe8db15008711921d2a54a4e33f1ffb3a254ec2273d6b961f`.
  Final-an remains statically constructed, uninstalled, unexecuted, and not
  qualified pending manager reproduction and a fresh independent full review;
  no administrator command is current before acceptance.

## 2026-08-21 final-an live protected-mode rejection / final-ao successor

- Final-an passed manager reproduction and fresh review, recovered the final-ak
  residue, and began its single authorized build transaction. It stopped
  fail-closed at the protected-input metadata check after the HFSX copy. The
  generated authority required protected symlink mode 0777, while macOS HFSX
  produced all 14,888 root:wheel symlinks as mode 0700. Final-an action,
  inspection, rollback, and every predecessor command are nonactionable and
  must not be retried.
- Read-only inspection bound the live state to final-an sequence 13,
  `input-mounted-write`: exact 5,431-byte journal SHA-384
  `a7106845385f75e356f39bb47174d98a42d3bd9ed9dbb4bb947d4e4e6f1bfa53a37343fd9ecad7c7cccb22b511b178f9`,
  writable input association `/dev/disk5s2` at
  `/Volumes/SigRelayM8023Input`, unmounted output, input/output sparse lengths
  9,371,160,576 and 118,493,184 bytes, exact final-an launcher, preserved
  final-ae/final-ah recovery siblings, and no account, UID-502 process, or
  output association.
- The same live tree exposed an adjacent generator defect before it could
  become another live failure: all 11 direct `installer/tool-wrappers/*`
  destinations were protected 0444 because their repository source file is
  deliberately non-executable, although the driver directly executes the
  generated destinations. Final-ao therefore makes two bounded protected-mode
  corrections: symlink destinations freeze to the observed HFSX mode 0700,
  independently of their source mode, and exactly the 11 wrapper destinations
  freeze to root:wheel 0555. Other regular-file mode derivation is unchanged.
- The sole final-ao predecessor recovery authenticates the exact final-an
  journal, launcher, expanded sparse identities, writable disk association,
  both earlier root-only recovery siblings, and a descriptor-relative
  14,888-row symlink census. It closes every descriptor inside the mounted
  filesystem before detach, durably publishes a root-only installer copy and
  anchor, detaches by authenticated mountpoint, reconciles only the exact
  mountpoint outcomes, renames same-parent with no replacement, and unlinks the
  installed final-an launcher last. It does not mutate either earlier recovery
  sibling. Exact recovery Python body: 48,652 bytes / SHA-384
  `270b2de6ae67fa7186d2097d77b6ce5a4b274f315ca0b2991299b2c583cac473dabf842a8420423ee90eebdb28c2f8db`;
  conventional payload through closing `PY`: 48,655 bytes / SHA-384
  `7f950c99192a3c2bc31a971990d94e1b64074deaddcd0758cbb9ab6220adc2c0f04ce77291eacdd9bb53ad68a33c3998`.
- Frozen final-ao identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `99f04cdd8c5f1f1108386bc70df40c30d717497cc3911fcfde597ac8308d1407786a8017a1e74e2be046e0255f32ec6e`;
  execution 9,952 /
  `a1b52294ff1ec4b9c6787eeaccda5b6eb9fe37d01b14bd9b3237e4744e54628f793876f0b21d8ef90886a838238577c2`;
  plist 3,659 /
  `b97242df6aa1a5784fa5668c6288076434e15e7fa543a6032f18b9da4d33d52eaeea25d1de0404b1085c1140bb29f249`;
  driver 13,216 /
  `4b13fa21556db74451344c5dd64f1cb68e64054fa200497cde0b6cb4d5e90a22be12ecfbab477a6dac1f6bcfc583555c`;
  installer 202,015 /
  `b5ea2a6ec1e1e961b30e589facd6270c1ef1ecb17b01e8800516520f009d43252d1970f2569b2a84313a56bf86792753`,
  normalized-self
  `4b86df066c7ddbedf191b0b7521fb612f25a413f334d048a8be40a0e643cce0072067a9ff6cd27391d1cb5522335f29d`;
  generator 57,076 /
  `bd629b3be4cb8a8ab767e5de7fc1e4581fa3f3e732d3633262ee007ad08edaeec02acf94eded7a13a4942d38c8839fa7`;
  authority 78,580,995 /
  `d6b918f17a60284a285604852f058aa457d9012fc254a61216624da97c7efcbf4dc32d974ee892b215b2ac4d964935cf`;
  receipt helper 49,600 /
  `e81b397b0f2b56ac304181d3ce1f0fea4e1579543cc77e625f62590d3f1e64766964fbfadcae0d26e6424365d2b8bf83`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `65a0b0956d02e4b2a5fc0530c40c9b4ebaa4543cd43a7344dc8383ce4bf13cc51ef8d68dff9633a7261ee6a3ac959ad3`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 176,507 /
  `3c0c6337c0c4e288f22ede5334660fedae7a1baf9a32a625dbf258bdd1144608f0d2a3f3f46345cebef529c44c0ac555`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `35d8f9de1665e48b558b09b9c6229a3e3fc69d2a72399a874f2714455b0b469abb0c33abe1d813dd16bf7def1799cb7b`.
- `FINAL_AO_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4
  production_annotation_bitor=0`, `PLIST_FIXTURES_PASS`,
  `FINAL_AO_STATIC_FIXTURES_PASS`,
  `STRICT_EXECUTION_AUTHORITY_PASS files=1175 assignments=1174 failures=0`,
  and `STATIC_AUTHORITY_PASS rows=229752 capacity=17179869184` pass. Authority
  allocation is 9,199,910,912 bytes with 2,299,977,728 bytes headroom. Its
  exact census is 27,519 directories, 187,345 regular files, and 14,888
  symlinks; all protected symlink modes are 0700, all 11 direct wrappers are
  0555, and all 1,080 same-metadata special-file substitutions still reject.
  The 315 final-t through final-an predecessor artifacts remain unchanged at
  combined census
  `75f5b9bb681bff307412c3fbb01a2f39699f7209a0a85a5e27fc73a0bd9023282f3a84ef66e36f83ce870b243cf972d5`;
  the prior 300-artifact and final-an 15-artifact sub-censuses independently
  match their frozen checkpoints.
- Final-ao is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Manager reproduction and fresh independent review are next.
  No administrator command is current before acceptance, and no new owner gate
  was introduced.

## 2026-08-21 final-ao recovery rejection / final-ap successor

- Fresh review rejected final-ao's recovery before any administrator action.
  The exact recovery body had three high defects: a nested annotation named
  `Optional` without importing it under the actual macOS Python 3.9 runtime;
  the live mounted HFSX root (root:wheel 0555, device 16777239, inode 2) was
  incorrectly required to equal the covered pre-mount 0700 mountpoint vnode;
  and detached post-crash resume rescanned `INPUT_MOUNT` even though detach may
  remove or empty that namespace. Final-ao remains frozen, uninstalled,
  unexecuted, and nonactionable.
- Final-ap removes every free annotation name from the recovery body and runs
  both its non-root and root read-only preflight under actual
  `/usr/bin/python3 -I -S -B`. It separately authenticates the covered
  mountpoint identity and the mounted HFSX root identity. Before detach it
  durably publishes the exact mounted-root and 14,888-row symlink census in the
  root-only anchor. Every detached state then resumes only from the
  authenticated copy and anchor; it never rescans the absent mounted tree.
- Production-derived fixtures execute eight recovery crash states and 28
  source mutations. They reject association changes, missing publication or
  mounted evidence, source/target collisions, root-vnode conflation,
  unconditional detached rescans, free-annotation regressions, missing
  descriptor closure, detach-device substitution, and weakened publication,
  durability, rename, or unlink-last custody. The exact read-only live
  preflights produced `FINAL_AP_PREDECESSOR_NONMUTATING_PREFLIGHT_PASS` and
  `FINAL_AP_PREDECESSOR_ROOT_READ_ONLY_PREFLIGHT_PASS`; no recovery mutation
  was executed.
- Exact final-ap recovery Python body: 52,197 bytes / SHA-384
  `e51ee04966bc788caebf0c852f118e06b0d1e3d6cd7178d9d41687d04e11fa9a63850b2eae3153c5af70d7c27560e805`;
  conventional payload through closing `PY`: 52,200 bytes / SHA-384
  `46038473ce2ded5ee47f3173269d0984bb6efc30efb1f24aa54bc7865e5110b31c6cdd68d5f9aa5f4ba20a16d1853bf1`.
- Frozen final-ap identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `f28e7ee02fe82a48bc2b852274d1e91d7654150f0db360f2d14639402d9695bd6c2e3c4a466e3ebf64525df5afadd187`;
  execution 9,952 /
  `b2ef01d6164f08feb7abdcf17048218d2d9005ec467a6c0db613df1e921a69d6ca63e969eafe14edf6cab004f13030a0`;
  plist 3,658 /
  `1a5fec16a8f92d56f005f1020f3f3db521a0f4f04f7680e6416db15499d604ea72af2ff4474c5b8582a46656d42d63c7`;
  driver 13,216 /
  `d4f24723b40756cf7548b41fb000fb42855e986df849f8d0b6dd52b27ebb38c9a1a3b5814a9957e775cf7c4f1afafa44`;
  installer 202,015 /
  `8f2079a0ba11f3f298838974545ec869bd4fb84b58ccddb359ca149678f3fb33566c680b8d68a0faffaa09b9303d4dea`,
  normalized-self
  `e4fb185442f02a75f922dd0e0e9d01d00c4bfbe7c9f0135f16284944af4d0c82ed5bd16ef696e3c08f4fdf656b764756`;
  generator 57,076 /
  `b93db9ac6a0bcda391b2af95324e6113f8af2b1a1edd56b74094746916fdb2e66e1faa0fbd9d2b354e2799714da0b047`;
  authority 78,580,995 /
  `c457cc87e8f1e649da12a32b214316cc559eb7d517c92b6d170648d2d1b6d6dfeb97fac6e4a5977c1b12c6b06d8453e4`;
  receipt helper 49,600 /
  `ddf606111c0052329701a4e10d079f3701332eae89ca051307745da99c9f7687b4a53ed831165901ae20d5a3ec5de985`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `698fb2cd80c2b2c86be3e284c42e3175e984c4f6113721f8016a3f8e24a1dc788af563b642a8ad8ec8dc2938754f65f0`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 180,606 /
  `2b0587c6e404a181c829c68a7030dd44098091d8bfd275a04604b02b4e22b8dc5a8d4b19ef9f743ed2e3e2a15fd36309`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `3702cdc42c2f4f87ea1c4fe9dd48920b6ade577d4dabc1c640c9299378932b6bfbab3a5211050fa774c94f495a551fe8`.
- `FINAL_AP_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4
  production_annotation_bitor=0`, `PLIST_FIXTURES_PASS`, the complete
  final-ap static fixture process, `STRICT_EXECUTION_AUTHORITY_PASS
  files=1175 assignments=1174 failures=0`, and `STATIC_AUTHORITY_PASS
  rows=229752 capacity=17179869184` pass. Authority allocation is
  9,199,915,008 bytes with 2,299,978,752 bytes headroom. The authority retains
  27,519 directories, 187,345 regular files, 14,888 symlinks, exactly 180
  zero-byte UID-501 regular rows, protected symlink mode 0700, and all 11
  direct wrappers at 0555. All 1,080 same-metadata special-file substitutions
  still reject.
- All 330 final-t through final-ao predecessor artifacts remain unchanged at
  combined census
  `b2f723b5f2011998d9c941157ddd1945d2046be39e7f2d290eaa60f9d6e1c9f9de80cca97a5ced744447a6577b3587e7`.
  Final-ap is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Manager reproduction and fresh independent full review are
  next. No administrator command is current before acceptance, and no owner
  gate was introduced.

## 2026-08-21 final-ap payload-binding rejection / final-aq successor

- Manager reproduction rejected final-ap before fresh review or administrator
  action. Its 52,197-byte Python body was frozen correctly, but the documented
  conventional payload used `body + b"PY\\n"`. The established handoff
  convention is the actual bytes after the exact launcher line through the
  closing delimiter: `body + b"\\nPY"`. The true 52,200-byte final-ap slice is
  SHA-384
  `5385204350411f1519bc5eb5158f11db84590c56d58a3812c6aa3816f7a80e9c03a1004b6e42919dab3db7b0febb5b69`;
  the rejected declaration was
  `46038473ce2ded5ee47f3173269d0984bb6efc30efb1f24aa54bc7865e5110b31c6cdd68d5f9aa5f4ba20a16d1853bf1`.
  Final-ap remains frozen, uninstalled, unexecuted, and nonactionable.
- Final-aq preserves final-ap's recovery semantics and inherited custody
  controls, changing only fresh-family/self/authority bindings and the exact
  conventional-payload freeze. Its non-circular fixture reads the actual
  handoff sections, binds final-ap's real 52,200-byte slice, rejects the stale
  final-ap digest, binds final-aq's real slice, and rejects body-plus-`PY`-
  newline, three other off-by-one newline variants, wrong section, wrong
  lifecycle source path, and wrong launcher.
- Exact final-aq recovery Python body: 52,197 bytes / SHA-384
  `63f8cc46fa0f008d3965995e12fab7459899f745d2419b7c41f1186f3d821796f549897ed2f24bd76b9a9bc5c9297373`;
  exact conventional bytes after the launcher line through closing `PY`:
  52,200 bytes / SHA-384
  `53494ba5109cc5e5336e6babcbd52d7a2353eb1b8b2858ad781b38e9e5ac05c4aef572e9a56d4a578d6ad47ec25f0dc1`.
- Frozen final-aq identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `791df58ce85aca05b637aeffbbfd47545ad641725531a9706e2f92f3a1981ac1be8395ed2d9576c79bcd4ffcd860b476`;
  execution 9,952 /
  `974e397d99b23507db917bb90d796608344a69c4138b960f25b9ce65eefa583d0d72fe8f545a9ae181b726313d327dc1`;
  plist 3,658 /
  `ae328c699db3e08e344ecabb9d4fa5e0715aba09287af6ea7b5350ca4990bbf7be6c94e7ac43d5948be6f9728bd65e9e`;
  driver 13,216 /
  `56b7721867c0f0973d0d7d2797fabe18756905080489e21c2415a2996fd68bf416cc151c2ea55fa146cb291865b5143f`;
  installer 202,015 /
  `44d2b5945d2f63748a38f6749a0c42fe586dfe0576496fbaaf5415ad2810c6afc173f13b41553ad1bfc6fcfb1703e612`,
  normalized-self
  `3e7dc35dfaede606f6dbc2cea541babc46c8fcdee8988ef290ed49fe176583084747837567b749aaf8b6d4af474d7452`;
  generator 57,076 /
  `e53b9664132f19b8ce3cb7e2b08a171d23f207e40e55fdd3a674577c6ba516e470fc36c81fcbb40766c61be7ba4e81b9`;
  authority 78,580,995 /
  `d72e7baea319a45d4b6813cb2dd7987d761948cf269e04c643a6e593c617de1b8198e5d058e4834f0d7d946c607d29e0`;
  receipt helper 49,600 /
  `57509c9beea7c5a568f61da708c72af5f377410e2bd559c78399838f83d16a2599b15d31066d6b65b5bc0f4c4b929aee`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `080366738361f7e5b627f2900809a118941b02f4ef45c358582a1e2a668ef55dd6650d90d2c13eb2a0127dd0482792dd`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 184,166 /
  `1db0328dba5d9d6a2b921ff9fb5518824d533a3b8cf9aca0eee31291c855757e8ebb79a3d62b64e178083a92a66c19bd`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their byte-sorted filename/size/SHA-384 TSV census with trailing newline is
  `7284d210ad815b31a817bfb7cb32db4926c904e55232c17c659a4457a1bb0e88d625e5031981360bc7257421148410a7`.
- `FINAL_AQ_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4
  production_annotation_bitor=0`, `PLIST_FIXTURES_PASS`, the complete final-aq
  static fixture process, `STRICT_EXECUTION_AUTHORITY_PASS files=1175
  assignments=1174 failures=0`, and `STATIC_AUTHORITY_PASS rows=229752
  capacity=17179869184` pass. The exact non-root macOS Python 3.9 preflight
  produced `FINAL_AQ_PREDECESSOR_NONMUTATING_PREFLIGHT_PASS`. No root preflight
  or sudo was used for this construction. Authority allocation is
  9,199,915,008 bytes with 2,299,978,752 bytes headroom; its destination census
  and all inherited 1,080 substitution, loader, callsite, journal, account,
  terminal, and recovery gates remain unchanged.
- All 345 final-t through final-ap predecessor artifacts remain unchanged at
  combined census
  `16f0ef6a8e3ce841d5cf0901b827f68497c73dbdc9e2dcc821cfd333e4777b60afbdf8553dcfd70feb83d07b663f5009`.
  Final-aq is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Manager reproduction and fresh independent full review are
  next. No administrator command is current before acceptance, and no owner
  gate was introduced.

## 2026-08-21 final-aq live rejection / final-ar post-detach transition successor

- Final-aq passed manager reproduction and fresh independent review, then its
  recovery ran exactly once. It authenticated final-an sequence 13, published
  the exact root-only launcher copy and v2 anchor, detached the input image,
  and stopped fail-closed at
  `FINAL_AQ_PREDECESSOR_IMAGE_CHANGED_AFTER_DETACH`. Detach legitimately
  compacted the sparse backing file from 9,371,160,576 to 9,369,063,424 bytes
  and changed mtime_ns to `1_787_289_803_815_514_755` while device 16777232, inode
  18519874, root:wheel 0600, and link count one remained stable. Final-aq is
  live-rejected, frozen, nonactionable, and must never be retried.
- The exact live source container remains root:wheel 0700; the final target,
  input mountpoint, associations, account/UID 502, and UID-502 processes are
  absent. The stage retains the 185,736-byte root:wheel 0400 final-an launcher
  copy, the 2,733-byte root:wheel 0400 v2 anchor at SHA-384
  `db7650d7d4d03ab92161681720a06e53d0cccf9715b219a3cda3ade5239c6cd796fba01daac13aff1b41a2a626068712`,
  the exact journal, post-detach input image, and unchanged 118,493,184-byte
  output image. The installed final-an launcher remains root:wheel 0500 with
  one link. Construction performed no live inspection or mutation.
- Final-ar authenticates the v2 anchor's exact canonical body and pre-detach
  identities, accepts only the frozen post-detach input transition with all
  six stable identity fields unchanged, requires both image associations and
  the mountpoint to be absent, and validates the detached image through
  read-only `hdiutil imageinfo -plist`. It requires exact sparse-image class,
  SPRS format, sole segment path, 16-GiB virtual size, sector count, 512-byte
  partition block size, unencrypted/uncompressed flags, and backing class/name.
  It never mounts or rescans the detached filesystem.
- Before rename, final-ar publishes a canonical root-only v3 transition anchor
  binding the v2 digest, exact pre/post input identities, unchanged output,
  virtual-image contract, absent associations/mountpoint, and the
  no-rescan/no-replace/unlink-last policy. It accepts only fresh, exact-temp,
  or exact-final publication states and resumes those crash boundaries
  idempotently; arbitrary sizes, identity drift, stale/missing anchors,
  associations, mountpoint presence, and simultaneous temp/final leaves reject.
- Exact final-ar recovery Python body: 57,213 bytes / SHA-384
  `91d471f1de7d8df3b6cf73d621c9609069296b272eb1c96568fdd98f66a519c340a59c83fe38f6629dc9ed64a7a936ba`;
  exact conventional bytes after the launcher through closing `PY`: 57,216
  bytes / SHA-384
  `56ffbf381186a11c1da29998e518de619a038f9f49023039e26bad002daf403d521757118b206717bded84466862e291`.
  The fixture also preserves the actual final-ap and final-aq payload bindings
  and rejects their stale/wrong-section/path/newline variants.
- Frozen final-ar identities (bytes / SHA-384): graph 260,276 /
  `9010e91b8297cf3acc340070d6c26791ef853b5958066394e5a9cf43010e55def76aafe98c194e3678fbf922e80eb746`;
  overlay 385,865 /
  `696948d938297c64c231c90b523cc3b1439a08e628bf1dbb3017df148ab65162a9e86821001dbdcd6c18bdbcc723b935`;
  execution 9,952 /
  `33840a6b4c7dfa32c1454c4ffef267f668b8fc4cdbfc69f141e086192f9160cfe7a3718239378dc1571c97a24b3b6d0c`;
  plist 3,658 /
  `801f7bc014ce3af7560c60f49ac55b2357897ff22dc490bee3a9ebb29ba11a6d8cb57cea62c288721ff20e1e4503cb31`;
  driver 13,216 /
  `9fa43284bd26f059bf2c3588578cb6fa7a446d1af9da9a17c33b6a87cafaae4e9906006bf911d28434960ce5c3cc25b9`;
  installer 202,015 /
  `ee255a4a545bbb8235967e1ce49e2a5f6e3293c04ca34fc2cc5cd2af9e78c0b357d378360d2d98fb347a12ef4b610a2f`,
  normalized-self
  `2b275e8b9e583a7700ba7f0e9f183ad2dfad5c6791c2d9d3fc022eb63a8fc948a23f2b781d8f8bc41b81542ee11d5b1e`;
  generator 57,076 /
  `ca5ddc0a04ee1e1a5a9f59ab704153b7cf59c1a369ab77ed2616f461941467839eef2bc1ab48ab8c168393bffcc6deb9`;
  authority 78,580,995 /
  `b69763606d64b1c3be86345c1c988d775954a0b20a46481ce07b6f6e3b08062f661fcd17241f2eab8a92c456a451e217`;
  receipt helper 49,600 /
  `8268486075cebb640c9dd639ec0b5deeb3bb51e1918de3fa504836b0a78afa7eb81e40f2c7ad01d238fae1335c4d9c1b`;
  wrapper 2,401 /
  `fb393d50296e6802fd6f3c8e8658b61da481069d762b04085ad20575e15b31044901a247560fbe9f7f4524165f02a26d`;
  runtime 26,693 /
  `7fb6fe8eca2d8a97d588809ee1e7271f9de8c3eb16a6204a64073531cc1f2445f12d0f24c8e52ffb1d048d267d146f34`;
  Sandbox A/B 7,810 /
  `17b1e01afda430517ee296dc0aa4c731abec7cc099f2cafddab2a87c714a84dac0fd1c241314d96150a7715439706aa3`,
  `d3fd1362547344f0d211bacbb731f367f720a89fecd8f8343ed4f45d778833671ecf5a0e951afa4830fadc163deb9834`;
  fixtures 193,737 /
  `1224009bb18ac94516e178a162d179d0a025806022bcdc3b0454df43b717687020ff6fba59d3fbe48c48e11722fd2052`;
  config 46,874 /
  `f9080968462bb006ac6a53d92fc07e1f0c532cf809377caab826fc74ea89f7dfbb884bfde93dc2ebc22959aca8980b46`.
  Their exact census is
  `bcb7c4bc7bc20a60e3c782897897bfaddccfb4efd7845a800ce6b46b802c9d702ad16935c9726f5eb7412661ae2fef65`.
- `FINAL_AR_STATIC_SYNTAX_PASS shells=3 python_asts=5 json_objects=4
  production_annotation_bitor=0`, `PLIST_FIXTURES_PASS`, the complete final-ar
  static fixture process, `STRICT_EXECUTION_AUTHORITY_PASS files=1175
  assignments=1174 failures=0`, and `STATIC_AUTHORITY_PASS rows=229752
  capacity=17179869184` pass. The exact non-root macOS Python 3.9 preflight
  produced `FINAL_AR_PREDECESSOR_NONMUTATING_PREFLIGHT_PASS`; no root preflight
  or sudo was used. Authority allocation is 9,199,927,296 bytes with
  2,299,981,824 bytes headroom. All inherited source-kind, 1,080 substitution,
  Python 3.9, history, loader, eight-callsite, journal, account, terminal, and
  recovery controls remain intact.
- All 360 final-t through final-aq predecessor artifacts remain unchanged at
  combined census
  `51a8fc4a0cc5796438935c1b4a0bc47f48968b9dc9756571eb6b085ba025c899935720aec5cd2734e4867c836d2ca5ec`.
  Final-ar is statically constructed, uninstalled, unexecuted, and
  `NOT_QUALIFIED`. Manager reproduction and a fresh independent full review
  are next. No administrator command is current before acceptance, and no
  owner gate was introduced.

## 2026-08-21 final-ar live rejection / final-as six-entry successor

- Final-ar recovery completed once, producing the exact six-entry final-an
  recovery sibling with canonical v2 and v3 anchors. Final-ar then installed
  once and its build failed immediately at the stale production five-entry,
  pre-detach-size validator. No new stage/build mutation occurred. Final-ar is
  live-rejected, nonactionable, and must not be retried.
- Final-as production requires all six exact entries, authenticates the
  2,733-byte v2 anchor and 2,377-byte v3 anchor at SHA-384
  `d932e76fddefaf04d81c9569d0c8a4e0ae4b321a86908d26c1da21d6a58b5fc5c163be5a81252a50e6d60630781a1ce1`,
  binds the pre/post input identities, unchanged output, detached virtual-image
  contract, absent namespace state, and repeatedly revalidates retained
  descriptors and paths. Production-derived fixtures accept the exact
  synthetic six-entry contract and reject missing/extra v3, pre/post-size,
  hash/domain/body mutations.
- The sole final-as cleanup deeply authenticates all three recovery siblings
  before and after disposition, unlinks only the exact final-ar launcher,
  requires retained `st_nlink == 0`, fsyncs/rebinds the parent, and performs no
  recovery evidence, image, mount, account, or stage mutation. Body: 24,767 /
  `12dac4466ace8e5f6eda5d183a351afeed4a467b64e180bf341b7f7be5c77c1f250b69cc65f784f291d7095b39b357dc`;
  actual payload: 24,770 /
  `16ef985ad48578db7a121bae18b36988059eabd3d3769440ff792c00572bc951b77ca389fa249b0449ec69e4a52cf85c`.
- Frozen final-as artifact census:
  `7241cf75744282f405b4250f74db471cfc0ea6108d7695c98b95daa9e26df12f3e3b2d2ec16e081a88fa2b6c1b81e0a8`.
  Installer: 209,174 /
  `4afd5f490c02c88d18c1f1b08c45a7f1e0bde31fc2902d16eb1c77ad2d4f34407b7366e05f5f24a59d5af799d9966ba9`;
  normalized-self
  `dcb22fefa52d63044541c862be40e9b07ba78fc8e1d24e2bfa9b8e5db02fa4fde406c7e1299671be9dc95dc45d2e0d5d`;
  authority 78,580,995 /
  `39afd3ced5e6d5cb52b77edc821226bd103ed2fc6f3d30d4cd2a506ec41dda91a6ea9cc644f731327ccd9b74d618f42f`;
  fixtures 208,237 /
  `3819ec79b182a717377bcde3f1ae368a37998481fac7a71bfa4680a60f6269a5235aeb409784991ef89ce2ba87f2d5fb`.
- All 375 final-t through final-ar predecessor artifacts remain unchanged at
  `67d41c4c3f568ddaf91b353fabb595d02e6f85a9b9a417ac91ce05bc89c59ebbdc49864365a4612340e35d38123c11b9`.
  Final-as remains uninstalled, unexecuted, and `NOT_QUALIFIED`; manager
  reproduction and fresh independent review are next. No administrator command
  is current and no owner gate was introduced.

## 2026-08-27 Bundle 4 bootstrap-control carrier structural checkpoint

- The private release-excluded runtime now consumes the complete Bundle 3
  terminal plus the four prior Bundle 4 pending results and atomically validates
  the exact 26 bootstrap-control carriers: 13 fixed content families in both
  transcript lanes. All 26 operation IDs are nonzero and pairwise distinct;
  deadlines remain structural values and make no currentness claim.
- Exact authenticated wrapper sources are retained once by value through the
  predecessor chain and mapped to closed carrier slots for later provider
  equality. This checkpoint validates carrier framing, fixed context, bucket
  admission, ciphertext typed digests, and final self-digests only. It does not
  claim authenticated predecessor/source plaintext equality before HPKE open.
- The retained corpus contains exactly 78 non-secret v5 files: one envelope,
  info, and AAD fixture for each carrier. Provenance v20 verifies them at
  SHA-384
  `c0e5e17279fc3c1159103b4b2c586ff4b5752b67874d6046e2ac5c242e47d1dd8384a7a54376d372a7acb8cb1894ef32`.
- Manager reproduction and fresh independent rereview passed 359/359 workspace
  tests, focused 7/7, formatting, locked/offline all-target check,
  warnings-denied Clippy, release build, provenance, diff hygiene, unchanged FFI
  SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and zero release dylib exports. The frozen composed candidate fingerprint is
  `6cb37e574f8fea3f5bc9a20a190581828cf2568d0c2d9569d7b5a7a86c537692cab0354d146480f1de5061e089fac44a`.
- The first independent review found one Low claim/provenance wording defect;
  it was repaired and a fresh rereview returned `ACCEPT` with no High, Medium,
  or Low findings. No owner decision was introduced. Provider/private state,
  authenticated HPKE open, persistent state/currentness, public API, FFI/ABI,
  Dart/app, ordinary runtime, packaging, release, and shipping remain excluded.
- The next bounded internal slice is the exact two-direction established-epoch
  envelope topology, completing the provider-free 32-instance Bundle 4 map.

## 2026-08-27 established-envelope bucket correction / local v6 source checkpoint

- Mapping the final two established-epoch envelopes found that retained v5
  incorrectly derives the visible payload bucket from ciphertext length. The
  approved contract requires the smallest bucket covering exact plaintext
  payload length. The v5 rule also rejects an otherwise valid 16,384-byte
  payload because fixed encrypted-core and AEAD overhead exceed the largest
  payload bucket.
- V5 remains immutable historical evidence and its affected established
  fixtures are excluded from native runtime authority. A full append-only,
  distinctly identified and explicitly unqualified v6 sibling now exists at
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v6/`. It contains no copied
  provider, provenance, platform, or owner evidence.
- V6 enforces `outer bucket == strictly opened inner bucket == smallest bucket
  covering exact payload length` for 1..=16,384 bytes. Ciphertext length is
  independent. Standalone parsing admits only assigned buckets and structural
  length/cap rules; semantic equality is enforced only after strict provider
  open from authenticated authority, never caller input.
- Both-direction boundary tests cover 1, 5, 256, 257, 1,024, 1,025, 4,096,
  4,097, 8,192, 8,193, and 16,384 bytes, including real provider-backed
  seal/open and hybrid sign/verify at 5 and 16,384. The complete adversarial
  matrix covers structural, semantic, padding, cap, stale-authentication,
  re-encryption, fully re-signed wrong-semantic, and maximum-payload failures.
- The candidate preserves 183 assignments and census 14/29/37/32, materializes
  exactly 976 package files, and proves an exact v5-to-v6 vector delta of 28
  changed plus 941 unchanged files. Protected info, encapsulation, key
  material, randomness, plaintexts, seeds, and verifying keys remain equal.
- Manager reproduction and fresh independent review returned `ACCEPT` with no
  High, Medium, or Low findings. Passed gates include Rust 5/5, package
  self-test and exact artifact verification, formatting, all-target check,
  warnings-denied Clippy, release build, Go test/vet, provenance 30/30, Python
  and JSON syntax, diff hygiene, and fail-closed receipt absence. Frozen
  candidate fingerprint:
  `a012814fa3f5dd8a6ce05ab64e776158cc0459323b0ddd01f79dce4b04cd785c64b21b4b350d1dab069f206a2ea08dc7`;
  package SHA-384:
  `f9ab7f3de07a37f08228863ddb921e9ede060f92ee3b08d7a8e565053244312b90b1b2072e63a9c01c2dbe261e4d21d2`.
- This is a local source checkpoint only, not qualification evidence. Fresh
  CIRCL and Rust-provenance receipts, macOS/Android/Windows promotion ladders,
  six-root combination, and retained-evidence review remain mandatory before
  the native established-envelope slice resumes. No owner decision is added;
  ordinary runtime and release remain `REJECT`.

## 2026-08-27 requalification-v6 Windows/x64 live closure

- The separately scoped inspector completed the exact Windows ladder on the
  synchronized immutable v6 source: locked dependency fetch, NTFS writer-race
  premise, two consecutive fast passes, and the sole full acceptance run all
  passed without retaining evidence.
- Fresh independent pre-record review returned `ACCEPT` with no High, Medium,
  or Low findings. The sole fixed record invocation then published exactly the
  six canonical Windows files. Fresh generated-byte review accepted their
  receipt chain, PE, source/base bindings, modes, and external seal.
- Evidence-only commit `32d8118` contains exactly those six files. The fixed
  read-only verify run passed in 86,721 ms after that commit, and retained
  sizes, Windows timestamps, synchronized modes, and every SHA-384 digest were
  unchanged.
- Fresh retained-evidence review independently reconstructed v6 Windows root
  `a64677ae791c58c7376a314f8bad223d8f10cd9f1d9d8d8d5218af48221fb8e199adc777f4e65bbc897f5255096f92f2`
  and returned `ACCEPT` with no findings. The Windows lane is closed.
- This is development-only qualification, not ordinary runtime or release
  authority. V6 Android/arm64 live qualification and the six-root combination
  remain mandatory before the corrected established-envelope work resumes.

## 2026-08-27 requalification-v6 Android/arm64 live closure

- The connected API-36 `arm64-v8a` phone passed the exact device premise,
  bounded install/uninstall/reinstall lifecycle, two consecutive fast runs,
  and the sole full acceptance run. The full run passed the live checkpoint,
  10 seal/tamper cases, 13 resealed-semantic cases, and 12 live/race cases.
- Fresh independent pre-record review returned `ACCEPT` with no High, Medium,
  or Low findings. The sole fixed record invocation published exactly six
  canonical files; generated-byte review independently accepted their APK,
  receipt chain, source/base/tool bindings, modes, and external seal.
- Evidence-only commit `2f656d8` contains exactly those six `100644` files.
  The first verify attempt stopped as an environment prerequisite because the
  phone had auto-locked; retained evidence was unchanged and package/process
  cleanup was proven. After the phone was unlocked, the same fixed read-only
  verifier passed in about 56 seconds with every retained byte and metadata
  field unchanged.
- Fresh retained-evidence review independently reconstructed v6 Android root
  `38a837ba1aa44958c0f6f42724a670946758b76ce4819248efb555f12476e1402c762f28d46cfa6e8700256a9dfffe74`
  and returned `ACCEPT` with no findings. The Android lane is closed.
- All six v6 provider/platform roots now exist. The next bounded phase is the
  reviewed final platform-root repin and deterministic six-root combination;
  ordinary runtime, release, and shipping remain `REJECT`.

## 2026-08-27 requalification-v6 six-root closure

- The final combiner repin binds the pushed Android-closure baseline `1cdeef3`
  and the exact ordered Rust package, CIRCL subset, Rust provenance,
  macOS/arm64, Android/arm64, and Windows/x64 roots. Syntax compilation,
  2 source-self-test cases, and all 59 combiner self-test cases passed.
- The first independent repin review found one Low operational README defect:
  it incorrectly described the opaque digest as a separate the project owner approval
  request. The sentence was repaired so the development manager evaluates the digest as an
  internal manager gate against the already-approved contract and escalates
  only a materially changed human-consequence choice. Fresh full rereview then
  returned `ACCEPT` with no High, Medium, or Low findings.
- Activation commit `afe9800` contains exactly the reviewed combiner and README
  changes. One clean preflight passed with the baseline ancestral, all bound
  inputs unchanged, replacement refs absent, and both fixed output slots
  absent. Exactly one fixed `record` invocation then published the canonical
  69,891-byte manifest and 140-byte receipt.
- Fresh generated-byte review independently reconstructed the complete
  974-record/976-file package, 507-file CIRCL subset, 22 authoritative source
  bindings, 21 Rust-provenance bindings, six roots, 183 assignments, typed
  census `14/29/37/32`, and negative census `378/64/112/18/6 = 578`. It
  returned `ACCEPT` with no findings.
- Output-only commit `a6cfa91` adds exactly the two `100644` owner-input files.
  Fixed read-only verification passed afterward without changing either file's
  bytes, timestamps, or modes. Fresh retained-byte review independently
  reconstructed and accepted exact domain-separated digest
  `99b8128c5e8dc5eff3d2b327a5117dc446f21acd130cb163ea88a166c956e5c4ef37a31a8bddb40cf2edc99f82794a76`
  with no findings.
- The corrected v6 requalification workflow is complete. The byte-frozen
  `PENDING_OWNER_ACCEPTANCE` text and owner-acceptance nonclaim remain unchanged;
  no new the project owner decision is introduced. Ordinary runtime, release, and
  shipping remain `REJECT`. M8-023 may resume the final two-direction
  established-epoch envelope topology on this accepted v6 authority.

## 2026-08-28 Bundle 4 Windows/x64 release-build gate ledger

- Source checkpoint: pushed commit
  `c9218a1360632060b5c401e5e33903bcd113b218`, with the Mac checkout clean and
  synchronized to its upstream branch before the live gate.
- Fixed inspector project: `sigrelay-m8-023-bundle4-windows-x64`, whose
  generated description pins the same full commit. The project exposes only
  one 60-second provenance SHA-384 test, one locked dependency fetch bounded to
  600 seconds, and one locked/offline Windows/x64 release build bounded to
  1,800 seconds; it exposes no apps or artifacts.
- Hypothesis and new information: first require the Windows checkout's retained
  `PROVENANCE.json` to hash to the Mac checkpoint value
  `ba54d81fcf9e4be86f7eedf09744015caeb0315d45081004f5ab013672f9842f0edd2a70561055538340e4a787d2d2e5`;
  only then determine whether the reviewed provider-free Bundle 4 core compiles
  as a locked/offline `x86_64-pc-windows-msvc` release artifact.
- Promotion rung: final platform release-build gate after portable, macOS/arm64,
  and Android/arm64 gates passed. This is not a qualification record/verify
  workflow. Evidence mutation, artifact export, runtime/release enablement,
  provider state, public API/ABI, Dart/app integration, and shipping remain
  locked.
- Run ledger:
  - provenance: `PASS`, run
    `2026-08-28T14-51-34-956Z-d2f8df66-88c2-4a46-a8e0-c2a8bfe88f78`,
    81 ms, exact SHA-384 matched;
  - locked dependency fetch: `PASS`, run
    `2026-08-28T14-51-45-537Z-1c6ad54e-5c66-4976-bcf9-4f5417c53e75`,
    197 ms;
  - locked/offline Windows/x64 release build: `PASS`, run
    `2026-08-28T14-51-53-947Z-31b819a8-0424-49f4-9b03-a2c9dba93072`,
    3,536 ms; Cargo compiled only
    `sigrelay-v2dev-application-suite-core` and finished the optimized release
    target successfully;
  - terminal failure ID/classification: none;
  - result: Windows/x64 closes the final Bundle 4 platform build gate.
- Bundle 4 is now closed at source commit `c9218a1`: fresh independent review
  had already returned `ACCEPT` with no findings, and portable, macOS/arm64,
  Android/arm64, and Windows/x64 gates all pass. The next bounded M8-023 phase
  is a fresh provider/CSPRNG seam review for Bundle 5. No ordinary-runtime,
  release, public API/ABI, provider-state, Dart/app, packaging, or shipping
  authority is enabled by this closure.

## 2026-08-28 Bundle 5 checkpoint 1 implementation charter

- Frozen predecessor: clean, synchronized commit
  `f9e79fb9e3fd971cf078f8fc5162c0a83e7239ae`, which records the independently
  accepted Bundle 4 closure. Three fresh independent read-only reviews covered
  the provider seam, adversarial security boundary, and promotion/test cadence.
  Their reconciled result is that the approved Bundle 5 direction remains
  viable and introduces no new owner decision, but the first checkpoint must
  repair two unsafe library-default traps before cryptographic execution.
- This first checkpoint is deliberately capability-only. It may add exact,
  private compile-time aliases for X-Wing Base mode with HKDF-SHA-256 and
  ChaCha20-Poly1305; crate-private strict X-Wing public-key and encapsulation
  validators; a crate-private fallible OS-randomness fill that yields only
  fixed-width zeroizing internal buffers; `#[cfg(test)]`-only deterministic
  adapters and retained-vector tests; and exact dependency, feature, license,
  checksum, source, official-vector, and provider-source provenance.
- The dependency graph must pin `hpke 0.14.0` without default features and only
  the exact X-Wing/HKDF-SHA-256/ChaCha20-Poly1305 feature closure. It must
  explicitly feature-unify exact `x-wing 0.1.0` with `zeroize`; exact HPKE
  enables only `x-wing/hazmat`, so copying the qualification dependency graph
  would otherwise leave a decapsulation-key seed unwiped on `Drop`. The exact
  fallible OS-random dependency and every newly active transitive dependency
  require review in the lockfile/provenance diff before acceptance.
- HPKE's `getrandom` convenience feature and its `setup_sender`,
  `single_shot_seal`, and `Kem::gen_keypair` OS-random paths are forbidden:
  exact `hpke 0.14.0` wraps the OS source in `UnwrapErr` and can panic on entropy
  failure. Future HPKE execution may consume only exact 32-byte key-generation
  seeds or exact 64-byte X-Wing encapsulation randomness filled fallibly into
  zeroizing buffers, with no retry-to-deterministic, zero, clock, process, or
  thread-RNG fallback. Checkpoint 1 proves the capability and failure behavior
  only; it does not yet execute HPKE or publish a generated key.
- Strict provider validation is separate from the existing width-preserving
  canonical byte types. It must enforce exact 1,216-byte public-key and
  1,120-byte encapsulation widths, provider ML-KEM decoding/re-encoding, and
  X25519 suffix checks without masking or reduction: high bit clear,
  `u < 2^255-19`, and fixed-scalar all-zero-DH rejection. Provider parsing alone
  is insufficient. All malformed provider inputs collapse to one private
  rejection; OS entropy unavailability remains a distinct private internal
  failure. Neither is added to the public structural `Error` enum.
- Accepted v6 executable vectors and official sources are authoritative over
  stale draft comments: HPKE-PQ draft-05 at commit
  `6433c8fce0b8b749dfc86c1095081a88698ccfab` with vector SHA-256
  `35c59f...f613c`, and concrete-hybrid-KEM draft-04 at commit
  `e76e1939fb5bec71d3d6c206de20ca2c008f1f80` with vector SHA-256
  `08b47d...2bad`. Provenance must bind the complete exact values rather than
  these abbreviated task-note renderings.
- Checkpoint 1 must remain independent of Bundle 4 terminal consumption. It may
  not reference pending HPKE results, add getters/projections, authenticate or
  open any envelope, recover or compare plaintext, generate or import private
  keys, sign, discharge any obligation, construct aggregate state, apply
  currentness/replay rules, or expose provider objects or caller-injected RNGs.
  Bundle 6 remains the first boundary allowed to consume exact private state,
  authenticate/open, compare retained plaintext authority, and atomically
  discharge obligations.
- Secret-bearing wrappers and buffers must not implement `Clone`, `Copy`,
  `Debug`, formatting, or snapshot output. Deterministic randomness must be
  absent from non-test production symbols and features. Qualification provider
  source and fixtures remain evidence only and must not become runtime
  dependencies.
- Stop conditions include absent `x-wing/zeroize` in the resolved feature
  graph, an unpinned direct dependency, OS entropy panic/fallback, provider-only
  X25519 acceptance, any Bundle 4 terminal/pending reference in provider code,
  a production-callable RNG injection point, detailed provider error oracle,
  public Rust re-export, changed FFI bytes or dylib exports, or any Dart/app,
  loader, build-staging, packaging, ordinary-runtime, or release-path change.
- The checkpoint gate is: focused strict-validation/entropy-failure tests in
  ordinary and single-threaded harnesses; locked dependency metadata and
  resolved-feature census; exact provenance verification; formatting; locked
  offline all-target check, warnings-denied Clippy, workspace tests, and core
  release build; unchanged FFI SHA-384; empty release export census; and diff
  hygiene/prohibited-path checks. One macOS host entropy-availability smoke may
  prove wiring but makes no entropy-quality claim. macOS/Android/Windows
  provider promotion builds and the bounded real-Android CSPRNG premise probe
  remain due only after joint Bundles 5-6 closure.
- After this first checkpoint passes manager reproduction, stop for a fresh
  independent adversarial rereview of the exact dependency/features,
  provenance, validators, and entropy seam before adding key generation,
  randomized hybrid signing, or any HPKE execution.

## 2026-08-28 Bundle 5 checkpoint 1 closure

- The reviewed capability-only checkpoint is implemented at the exact repaired
  candidate manifest SHA-384
  `d600cafde2eaa0594e190959d48fd39d9dc7e78eff150cf253e6bae7cdf26d5e9c74fc949c39efd79c17a7ff2fefcd20`.
  It adds only the private exact provider tuple, strict X-Wing public-input
  validators, fixed-width fallible OS-randomness capability, and provenance
  v22. It does not consume Bundle 4, execute HPKE, generate/import a key, sign,
  expose plaintext, discharge an obligation, or enable a public/runtime path.
- Exact direct provider pins are `hpke 0.14.0`, `getrandom 0.4.3`, `x-wing
  0.1.0`, `x25519-dalek 3.0.0`, and `zeroize 1.9.0`. Resolved HPKE features are
  only `alloc,chacha,hkdfsha2,mlkem,shake,x25519`; HPKE's panicking
  `getrandom` convenience path is absent. X-Wing resolves with
  `hazmat,zeroize`, and the OS-random source has no fallback feature.
- The first independent rereview found three accepted defects: bare
  `Zeroizing` arrays inherited `Clone`/`Debug`; broad HPKE mode aliases did not
  make Auth/PSK substitution unrepresentable; and official-vector provenance
  checked independent string presence instead of associated source tuples.
  Repairs introduced sealed fixed-width secret wrappers, a private Base-only
  future-construction marker, exact retained-authority file hash pins, and AST
  comparison of ordered name/URL/revision/digest associations. No owner choice
  was introduced.
- After repair, two entirely fresh independent final reviewers reconstructed
  the exact candidate and returned `ACCEPT` with no High, Medium, or Low
  findings. They separately accepted the security/API boundary and the exact
  dependency/provenance graph. The Base marker truthfully freezes only the
  non-executing checkpoint-1 intent; Bundle 6 must separately prove actual HPKE
  call sites construct only sender/receiver Base mode.
- Manager and reviewer gates pass 8 focused tests in ordinary and
  single-threaded harnesses; all 281 core unit, 87 retained integration, and 8
  unchanged FFI tests; formatting; locked/offline all-target check;
  warnings-denied Clippy; core and FFI release builds; resolved-feature proof;
  provenance verification; and diff/prohibited-path hygiene. Provenance v22 is
  exact at SHA-384
  `bba85ad7d27af00fcd5781969e78d63d458b74d0a53501b52c618b4e56fd956346c033e5c65f838cb7b801a0555cb4f9`
  and binds all 58 post-baseline packages, including the 21 new provider-graph
  packages, plus the accepted official sources, retained inputs, and both new
  runtime sources.
- FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the rebuilt release dylib exports no sigRelay symbols. No Dart/app,
  loader, staging, package, ordinary-runtime, release, or shipping surface
  changed.
- Checkpoint 1 is closed. The next bounded Bundle 5 phase is a fresh read-only
  seam review for private key derivation/generation and randomized
  empty-context hybrid signing. HPKE execution, Bundle 4 obligation
  authentication/discharge, and aggregate state remain reserved to Bundle 6;
  macOS/Android/Windows provider promotion and the real-Android CSPRNG premise
  probe remain due only after joint Bundles 5-6 closure.

## 2026-08-28 Bundle 5 checkpoint 2 ML-DSA provider owner gate

- Frozen source checkpoint `a269c07d90734c3c10bf37ad7cd78331211c33ba`
  is clean, pushed, and synchronized. Three independent read-only reviews
  mapped the proposed private key-generation and randomized empty-context
  hybrid-signing capability before any implementation mutation.
- Primitive X-Wing and hybrid key generation plus provider-local hybrid signing
  can otherwise remain crate-private Bundle 5 capability. Bundle 6 continues
  to own role/generation/custody binding, aggregate secret state, key
  selection/replacement, HPKE seal/open, Bundle 4 consumption and atomic
  obligation discharge, plaintext handling, and complete typed operations.
- Exact-source adversarial review found a newly evidenced conflict in the
  already-approved provider requirements. `ml-dsa 0.1.1` with `zeroize` wipes
  retained signing-key fields and selected sampling buffers, but randomized
  signing copies the 32-byte `rnd` into an ordinary local, derives a secret
  64-byte `rhopp` local, and creates further secret signing temporaries without
  wiping all of them on every return/rejection path. Its bounded rejection loop
  also ends in `unreachable!("Rejection sampling failed to find a valid
  signature")` rather than a contained provider error.
- Caller-side sealed/zeroizing randomness cannot repair copies made inside the
  provider. Crates.io still lists `0.1.1` as the latest release, and current
  upstream source retains the same locals and panic path. A safe drop-in
  upstream upgrade is therefore unavailable.
- Resolving the conflict changes the approved cryptographic supply-chain or
  security claim and requires the project owner's choice:
  1. recommended: create a development-only, exact-source hardening fork;
     comprehensively audit and wipe temporary signing secrets, replace the
     exhaustion panic with a contained error, provenance-bind the fork, and
     rerun Rust/CIRCL plus platform qualification before runtime use;
  2. retain upstream `0.1.1` and explicitly weaken the zeroization/contained-
     failure guarantee for transient provider internals;
  3. defer randomized signing and close no further Bundle 5/6 private-operation
     work until upstream supplies an acceptable release.
- No checkpoint-2 code, dependency, provenance, public API, FFI/ABI, Dart/app,
  loader, packaging, ordinary-runtime, release, or shipping mutation has begun.
  M8-023 is blocked on the owner choice above; checkpoint 1 remains accepted
  and unaffected.

## 2026-08-28 Bundle 5 downstream-hardening direction approved

- The project owner confirmed that no sigRelay product has shipped and approved the
  security-preserving development path: create the temporary downstream
  provider patch and its complete documentation now, without weakening the
  zeroization/contained-failure standard.
- This approval is development authority only. The patch is not delivery,
  ordinary-runtime, release, or shipping authority. Before anything containing
  it is delivered, the provider baseline, complete downstream delta, secret-
  lifetime argument, failure containment, provenance, qualification results,
  maintenance/exit plan, and upstream disposition must receive a fresh owner-
  visible rereview.
- The downstream work must remain narrow and reversible: start from an exact
  authenticated `ml-dsa 0.1.1` source baseline; change only the reviewed
  secret-lifetime and contained-failure seams; preserve algorithms, wire bytes,
  vectors, and public semantics; bind every source/license/diff/checksum; and
  make upstream replacement—not indefinite private divergence—the default exit.
- A public issue, pull request, security-advisory submission, or other upstream
  contact is not authorized by this approval. Prepare private documentation or
  a draft if useful, but do not transmit it externally without a separate
  explicit instruction.
- The immediate phase is a fresh independent exact-source audit and downstream
  integration/qualification design. Implementation begins only after the development manager
  reconciles those reviews into the smallest safe patch charter. Checkpoint 1
  remains accepted and unchanged.

## 2026-08-28 Bundle 5 downstream-hardening design closure

- Three independent read-only lanes completed exact-source, supply-chain, and
  qualification/documentation review. Their reconciled result is `ACCEPT` for
  the bounded development patch defined by
  `project/handoffs/m8-023-bundle5-ml-dsa-downstream-hardening-contract-2026-08-28.md`.
- The implementation is an immutable checked-in local path dependency, not a
  Git fork or moving upstream branch. It starts from the authenticated crates.io
  `0.1.1` archive, applies only exact upstream constant-time PR 1386, then a
  separately reviewable sigRelay secret-lifetime/contained-failure patch.
- A signing-only `rnd`/`rhopp` edit is rejected as insufficient. The approved
  delta covers key derivation, SHAKE feature binding, secret-bearing NTT and
  sampling scratch, every rejected signing candidate, and the exhaustion path.
  No transitive fork is authorized.
- The exact honest standard is source-level: every identified Rust-owned secret
  buffer in the audited paths is wiped on return, rejection, error, and unwind.
  Absolute erasure of compiler/register/hardware copies is impossible and is a
  required nonclaim, not a weakened implementation shortcut.
- The development repository was verified private before this phase. The
  implementation remains non-deliverable and no upstream contact is authorized.
  A full ready-to-send advisory must remain outside Git/shared/synced paths.
- Additional independent model diversity is optional for this development
  implementation but mandatory at the explicit pre-delivery gate. Fresh
  security and supply-chain rereview of the exact resulting patch remains
  mandatory before landing even as a development checkpoint.

## 2026-08-28 Bundle 5 downstream-hardening implementation checkpoint

- The immutable local package is present at
  `native/v2_dev_application_suite/third_party/ml-dsa-0.1.1-sigrelay.1/`.
  It reconstructs from the retained crates.io `0.1.1` archive, the exact
  RustCrypto PR 1386 backport, and a separately ordered downstream patch
  series. The pristine archive checksum is never presented as authenticating
  the modified source.
- The downstream source directly binds `shake/zeroize`, zeroizing RAII owners
  across the audited key-derivation and randomized-signing Rust buffers,
  zeroizing sampling/NTT scratch and rejected hints, and a fallible randomized
  signing core that returns opaque `signature::Error` on exhaustion. Existing
  deterministic compatibility behavior remains outside the approved future
  sigRelay runtime call graph.
- The first adversarial review rejected the patch because partially filled
  key-generation entropy could fail before a zeroizing owner existed and the
  downstream `Cargo.lock` was stale while the verifier still passed. Both were
  repaired: the seed is now zeroizing-owned before the fallible fill, and exact
  locked/offline resolution plus a stale-lock negative check are authenticated
  by the evidence verifier.
- Current focused evidence passes deterministic reconstruction, formatting,
  locked/offline checks with and without zeroize, library Clippy with warnings
  denied, and 42 archive-complete library tests covering fixed randomized
  output, exact 32-byte entropy use, partial signing/key-generation entropy
  failure, forced exhaustion, all L=4/5/7 terminal nonce schedules, both
  rejection branches, and success cleanup.
- The published upstream crate archive omits the external Wycheproof fixture
  files required by six full-package tests; those fixtures are not fabricated
  and no full-package pass is claimed. All-target Clippy also retains five
  inherited test-only `unwrap()` findings; the accepted source gate is the
  production library with warnings denied, not a false all-target claim.
- Supply-chain rereview found that the first evidence model bound exact POSIX
  `0644` modes, which Git and restrictive checkout umasks cannot reproduce
  portably even when Git correctly records a regular non-executable `100644`
  file. The repaired verifier/manifests bind Git-semantic regular/non-
  executable status and pass restrictive-umask plus executable/symlink/unknown-
  file tamper probes.
- Security rereview found that ML-DSA-87's theoretical final rejection block
  could overflow/wrap the 16-bit `kappa + r` nonce before reaching opaque
  exhaustion. Ordered patch `0009` now admits only complete, unique nonce
  blocks for L=4/5/7 and returns opaque `signature::Error` after the last valid
  block; the next invalid block is excluded and tested without attempting
  billions of signatures.
- Final exact-tree security and supply-chain rereview is active after those
  repairs. No core dependency, root native lock, FFI, ABI, loader, package,
  ordinary-runtime, or release path has changed.
- Status remains `DEVELOPMENT_ONLY_NOT_DELIVERABLE`. Nothing using this source
  has shipped, no upstream maintainer has been contacted, and the mandatory
  pre-delivery rereview plus explicit the project owner decision remain unresolved.

## 2026-08-28 Bundle 5 downstream-hardening development closure

- The exact final downstream source tree is accepted at SHA-384
  `9e6a5157bcd6bc0064e84b7afbfa36f951c4af6a5e9a533372928ace4f00e5b75af9e5ea9ca94f031b748f9efe7d8cbd`.
  Patch `0009` is pinned at SHA-256
  `4f3e0bbcf63dcce3bf5b390ce8e92de1ed1622847a49c3bae8c8838b17e0c541`
  and SHA-384
  `130e636d8b1e85aa5f252e537c8c122be69a3aed919cbb0a0bbd81fb28678c6931392d891380a8ad393f3cef18da7026`.
  The complete evidence inventory self-payload is SHA-384
  `4f6f168081c7486a15d14b317f2b583e6101c45da185c6372a9770e67ecb805ea9f25d055789d06c8fcffbf10de762da`.
- Final security/source and supply-chain/evidence reviewers independently
  re-froze all 49 downstream files after the last repair and returned `ACCEPT`
  with no pending findings. They independently reconstructed byte-identical
  source from the pristine archive plus ordered patches `0002` through `0009`,
  accepted the narrow Rust-owned-secret lifetime claim and required nonclaims,
  and proved the Git-semantic evidence model under both umask `077` and `022`.
- Every downstream adversarial finding is handled: missing transient cleanup,
  key-generation partial-RNG lifetime, stale locked resolution and verifier
  fail-open, umask-dependent evidence modes, and ML-DSA-87 terminal nonce
  overflow/wrap/reuse. Executable, symlink, undeclared-file, CRLF, source-hash,
  patch-order, and lock tampering all reject.
- Manager gates pass the deterministic downstream verifier; formatting; exact
  locked/offline builds with and without zeroize; production-library Clippy
  with warnings denied; all 42 archive-complete downstream library tests; and
  the unchanged native workspace's 281 core tests, 87 retained integration
  tests, and 8 FFI tests. Native locked/offline all-target check, warnings-
  denied Clippy, core/FFI release builds, and provider provenance verification
  also pass. Provider provenance remains SHA-384
  `bba85ad7d27af00fcd5781969e78d63d458b74d0a53501b52c618b4e56fd956346c033e5c65f838cb7b801a0555cb4f9`.
- FFI source remains byte-identical at SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the rebuilt release dylib exports zero symbols. Core and FFI manifests,
  the native root lockfile, public API/ABI, app, Dart, loader, staging, package,
  ordinary-runtime, and release paths remain unchanged.
- The upstream archive's omitted Wycheproof fixture suites and inherited
  all-target test-only Clippy unwraps remain explicit nonclaims; no fixtures or
  clean all-target downstream result are fabricated. The accepted gate is the
  complete published-archive library surface with production-library warnings
  denied.
- This closes only the private development source-and-documentation checkpoint.
  The native workspace still resolves registry `ml-dsa 0.1.1`; no Cargo
  consumer uses the downstream source. Any checkpoint-2 dependency switch,
  provider signing call graph, hybrid atomicity work, or private-state use
  starts from a fresh bounded integration review. Delivery remains separately
  prohibited by `M8-023-PREDELIVERY-MLDSA-001`; nothing shipped and upstream
  disposition remains `NOT CONTACTED`.

## 2026-08-28 Bundle 5 checkpoint-2 integration-review reconciliation

- Three independent read-only lanes reviewed dependency resolution, the private
  signing call graph, and adversarial boundary/test completeness against clean,
  pushed commit `bd69c539dc2eb33fc3199da8f4b6804c37a90fea`. The dependency
  and call-graph lanes returned `ACCEPT`; the adversarial lane returned
  `REPAIR_REQUIRED` for one evidence-lifecycle contradiction. No owner gate,
  architecture change, ordinary-runtime authority, or external action appeared.
- The accepted `.1` source package intentionally freezes its source-development
  checkpoint: its notices say that no sigRelay core consumes it, and its
  verifier rejects a consumer path dependency. The hardening contract also
  requires any changed downstream byte to receive a new suffix, evidence root,
  review, and qualification. Integrating `.1` while leaving those assertions
  current would be false; editing `.1` would invalidate its accepted root.
- The reconciled repair is a narrow `0.1.1-sigrelay.2` lifecycle successor.
  Every algorithm-bearing Rust source byte from accepted `.1` must remain
  identical. Only exact package identity, integration-state notices, the
  consumer-aware verifier, and directly required reconstruction/evidence records
  may change. The `.1` tree remains immutable historical source-closure evidence.
  `.2` remains `DEVELOPMENT_ONLY_NOT_DELIVERABLE` and inherits the same mandatory
  pre-delivery rereview and explicit owner decision.
- After `.2` independently reconstructs and passes fresh source/supply-chain
  review, the core may use one exact direct path dependency with only
  `alloc,rand_core,zeroize`. The resolved graph must contain exactly one local
  `ml-dsa`, no registry/Git duplicate, no default/getrandom feature, and no
  unrelated lock drift. Outer provider provenance must bind the complete local
  tree/evidence root and reject wrong path, version, source, features, or a
  duplicate package.
- Entropy domains are separate and exact: 32 fresh OS bytes for X-Wing key
  generation; one atomic 64-byte acquisition split into independent Ed25519 and
  ML-DSA seeds for hybrid key generation; and 32 fresh OS bytes for every
  randomized ML-DSA signature. Partial acquisition failure wipes the owned
  buffer and publishes no key or signature.
- The only permitted production ML-DSA signing call path is the downstream
  fallible randomized method over the exact TBS with empty context. Deterministic,
  prehash, nonempty-context, raw, infallible, and generic trait-signing callsites
  remain forbidden. Both signature components cover identical bytes and publish
  only as one complete tagged `HybridSignatureSet` after both succeed.
- X-Wing and hybrid private wrappers remain crate-private and implement no
  `Clone`, `Copy`, `Debug`, formatting, equality, serialization, or raw-secret
  getters. Bundle 6 still owns role/generation/custody binding, aggregate state,
  key selection/replacement, HPKE execution, Bundle 4 consumption and obligation
  discharge, plaintext handling, and complete typed operations. FFI/ABI,
  Dart/app, loaders, staging, packaging, release, delivery, and upstream contact
  remain locked.
- Exact next action: construct the `.2` lifecycle successor without switching a
  consumer, run its reconstruction and focused library gates, and submit the
  exact result to fresh independent security and supply-chain review. Only an
  accepted successor may advance to the separately bounded core integration.

## 2026-08-28 Bundle 5 `.2` lifecycle-successor closure

- The exact `ml-dsa 0.1.1-sigrelay.2` candidate is accepted as the truthful
  integration-lifecycle successor to `.1`. Its 15 algorithm-bearing Rust files
  are byte-identical to accepted `.1` at recursive Rust census SHA-384
  `4690e0f2325e4dd33d2d02f91fe717cdaeac2a4317be00ab3bbac81be6c218f1ec7ec1e649eaad0689037e61eeaac675`.
  Accepted `.1` remains pinned at full source-tree SHA-384
  `9e6a5157bcd6bc0064e84b7afbfa36f951c4af6a5e9a533372928ace4f00e5b75af9e5ea9ca94f031b748f9efe7d8cbd`;
  `.2` source-tree SHA-384 is
  `09cc81befd03afba9711026a2a6b995098474ffbf23be4c3651411eb99140a113b2fd0d65d60344bc0d350079e2a4bea`.
- Final verifier SHA-384 is
  `f1345df1db1a12d201f04d17674deeca12833f3bd02b9fbecf923606037e996f547649e4e0a20d77d80a00558f053676`;
  final evidence self-payload SHA-384 is
  `e31cb6ceaa72a345ae5b8994b72553a727e2d1b024fae3b3fc6fccfe3fcca038b532aedc2f0f33eef94b55b773194d04`.
  The `source-only` state passes; a false `integrated-core` assertion rejects.
- The first fresh reviews found four fail-closed verifier gaps: mutable
  predecessor trust, incomplete consumer-kind/target census, unexcluded Cargo
  patch/source replacement, and sampled rather than exhaustive effective Git
  attributes. All were repaired. Final exact-byte security and supply-chain
  rereviews independently returned `ACCEPT` with no pending findings.
- Final gates pass deterministic archive-plus-ten-patch reconstruction, frozen
  predecessor pins, all-file inventory/mode/line-ending/effective-attribute
  checks, controlled locked/offline Cargo resolution, checks with and without
  zeroize, 42 archive-complete library tests, production-library Clippy with
  warnings denied, formatting, and the exact Rust byte-identity proof.
- `.2` remains `DEVELOPMENT_ONLY_NOT_DELIVERABLE`. Core still has not switched,
  no provider call graph consumes it, no upstream contact occurred, and no
  FFI/ABI, Dart/app, loader, staging, package, ordinary-runtime, release, or
  delivery surface changed. The next bounded phase is the separately reviewed
  native-core dependency integration and private key-generation/randomized
  empty-context hybrid-signing implementation.

## 2026-08-28 Bundle 5 checkpoint-2 and Bundle closure

- The native core now resolves exactly one direct local
  `ml-dsa 0.1.1-sigrelay.2` dependency with only
  `alloc,rand_core,zeroize`. No registry or Git duplicate, default/getrandom
  feature, renamed/target/dev/build/optional consumer, patch/replace/source
  override, or unrelated delivery consumer is present. The accepted `.2`
  component remains byte-identical to its committed 52-file identity at
  inventory root SHA-384
  `e1246eb9bfb9c06d2adb0418a92efd8bff15ff56858e33524f6eb45337b6a582893fdbca11b3ef44af01d6165dad2ab4`;
  no verifier or evidence file was added inside it.
- The private provider capability uses separate exact entropy domains: 32 OS
  bytes for X-Wing key derivation, one atomic 64-byte acquisition split into
  Ed25519 and ML-DSA-65 seeds, and 32 fresh OS bytes for each randomized
  ML-DSA signature. Partial entropy/provider failure publishes no key or
  signature. X-Wing generation uses only `ExactKem::derive_keypair` and matches
  the retained exact vector.
- Hybrid signing is crate-private and accepts only the exact 152-byte TBS. It
  invokes the downstream fallible randomized ML-DSA-65 path first with empty
  context and a one-shot randomizer, then fallible Ed25519 over identical
  bytes, and constructs one complete tagged `HybridSignatureSet` only after
  both components succeed. Existing strict-AND verification accepts the valid
  output and rejects wrong-TBS or mutated-component cases. Deterministic,
  prehash, nonempty-context, raw, infallible, and generic production signing
  alternatives remain excluded.
- X-Wing and hybrid secret wrappers remain private and expose no clone/copy,
  formatting/debug, equality, serialization, deref/borrow/as-ref, raw-secret,
  public re-export, or public free-function path. Recursive provenance binds
  the workspace manifest and all 32 core Rust sources, separates test-only
  syntax with a lexical scanner, and confines private capabilities to the exact
  provider/randomness modules plus two private module declarations.
- Integration-specific verification lives outside immutable `.2` as mode-0644
  `ml_dsa_integrated_consumer_verify.py`. It executes the exact frozen base
  verifier in memory with original `__file__` semantics and exactly two
  single-occurrence corrections for Cargo's feature-forwarding model. Frozen
  base SHA-384 remains
  `f1345df1db1a12d201f04d17674deeca12833f3bd02b9fbecf923606037e996f547649e4e0a20d77d80a00558f053676`;
  transformed verifier SHA-384 is
  `c9f255304a7247a573200f78febc11064fc0db59a79836aef77af9c5d712e11aea167a82bfdacc877945ef0e093c3a52`.
  The external verifier and evidence file are pinned at SHA-384
  `c505bec6ddc0f76e01bd18e651784ea9e61a8ed6548346bb704cabb909d5dbb7979e22c9ec89eba9ca6a3985a60ed0d0`
  and
  `4674acbda6c964ee883809a1e03c6cb64ab8b02258f2399891aabd69b1dcc7fb453bb7a825872bb49bba4491b1b44193`,
  both non-executable.
- Review deliberately found and repaired three evidence classes: the initial
  false direct-`rand_core` lock-edge premise; an attempted verifier overlay
  that would have changed immutable `.2`; and provenance false-greens around
  incomplete source/API/body scanning. Final independent security and
  supply-chain rereviews both return `ACCEPT` with no pending findings. Their
  exact final matrices reject 28 security mutations and 28 supply-chain/
  integration mutations.
- Final gates pass 7 focused checkpoint-2 tests; all 286 core unit, 87 retained
  integration, and 8 unchanged FFI tests; formatting; locked/offline all-target
  check; warnings-denied Clippy; core and FFI release builds; transformed-base
  and integration verification; Python compilation; unchanged FFI source
  SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  empty release export census; and diff/prohibited-path hygiene. Final
  provenance v26 SHA-384 is
  `86c8c248e1c3fb43310e6bbdf4a7e4a262fe53f820c46a7d759dc0a5f3e28881c645beaeef292651348ad6ce9ee6ad73`.
- Bundle 5 is closed as private development capability only. It does not add
  role/generation/custody semantics, aggregate secret state, key replacement,
  HPKE seal/open execution, Bundle 4 obligation discharge, plaintext output,
  complete typed operations, public API, FFI/ABI, Dart/app, loader, staging,
  package, ordinary-runtime, release, or delivery exposure. No upstream contact
  occurred. The next bounded phase is a fresh read-only Bundle 6 aggregate-state
  and complete-operation seam review before any new implementation mutation.

## 2026-08-28 Bundle 6A secret-state codec contract closure

- Fresh independent state/lifetime, provider/call-graph, and adversarial lanes
  reviewed the approved Bundle 6 boundary against clean pushed Bundle 5 commit
  `41b0b51df8e6c08da7ec480f1d583c550129df04`. They agreed that state must precede
  HPKE execution, but the roadmap's conceptual blob was not yet an implementable
  byte contract. No runtime mutation occurred during that review.
- The accepted contract is
  `project/handoffs/m8-023-bundle6a-secret-state-codec-contract-2026-08-28.md`
  at SHA-384
  `c3664b93f1572d2b72787533330af64da6c399473238d6952b8547501637b176b52715dbb72769ad141bf40fa424d0d2`.
  Exact-byte state/lifetime, provider/supply-chain, and adversarial rereviews all
  return `ACCEPT` with no pending High, Medium, or Low findings and no owner gate
  for the codec-only implementation.
- `SRV2SECR` version 1 is an internal 16..1,076-byte format: exact 16-byte
  header, zero through eleven ascending unique role entries, role-fixed 32-byte
  X-Wing derivation seeds or 64-byte Ed25519-plus-ML-DSA seeds, nonzero unique
  IDs, and generation exactly 1. All 2,048 role subsets are structurally valid;
  structural validity makes no endpoint, lifecycle, completeness, or operation
  claim.
- The contract freezes pairwise raw-ID and same-kind derived-public collision
  closure, exact-size `Zeroizing<Box<[u8]>>` ownership before first secret copy,
  fixed role slots, consume-to-encode behavior, honest zeroization limits, and
  mutation/provenance gates. The sole authorized provider action is narrow
  seed-to-public derivation for codec collision validation.
- The first implementation is deliberately parse/validate/own/consume-to-encode
  only. It may not construct, look up, insert, replace, remove, rotate, or
  transition production state; generate a key; sign; execute HPKE; consume
  Bundle 4; handle plaintext; expose a typed operation; or touch public API,
  FFI/ABI, Dart/app, loaders, staging, packaging, ordinary runtime, release, or
  delivery.
- Later operation work remains blocked on complete seal/open input/result
  types, provisioning and retirement semantics, ID/nonce/challenge randomness,
  invitation-possession ownership, and `EncryptedContentCore`. It must also
  reconcile Bundle 4's global two-direction pending terminal with endpoint-local
  state without ever co-custodying both peers' receive secrets in one blob.

## 2026-08-28 Bundle 6A private secret-state codec implementation closure

- The accepted `SRV2SECR` version-1 contract is now implemented as one private
  native-core module. It accepts exact-size `Zeroizing<Box<[u8]>>` input,
  validates and owns entries in eleven fixed role slots, and consumes the state
  to one exact-size zeroizing canonical output. It has no production constructor,
  lookup, insertion, replacement, removal, transition, or public entrypoint.
- Exact structural gates pass all 2,048 canonical role subsets, the 16-byte
  empty state, the 1,076-byte complete global-union state, every 55 raw-ID pair,
  all 6 X-Wing and 21 hybrid same-kind public-material pairs, zero-seed validity,
  role/length/generation/order/length-boundary rejection, canonical relabeling,
  partial decode, unwind, and a deterministic test-only failure after output
  allocation and the first write with no output publication.
- Collision validation reconstructs only complete public material through two
  narrow private seed-to-public helpers. X-Wing consumes the exact 32-byte
  derivation IKM; hybrid state consumes exact Ed25519 `0..32` followed by
  ML-DSA-65 `32..64`. Expanded provider private keys are dropped before the
  helpers return, and no provider-private serialization enters the state.
- Independent review found and repaired three generations of proof gaps:
  argument-sensitive provider call counts and missing encode-failure injection;
  modified-function, raw-access, trait-alias, and end-to-end seed-order bypasses;
  and receiver-alias/UFCS bypasses that regex cannot resolve semantically. Final
  provenance retains 50 unique negative mutations and binds the exact 34-row
  workspace-Cargo-plus-recursive-core-source inventory at SHA-384
  `30c6910cc68cd95239550e241fa1abee63b63b0f21cbcf1afc86cc4ff8c8ca529d40e0d995f75f73cf8590a8537af4f6`.
  Any legitimate core-source change requires a new root and fresh review.
- Final provenance v27 SHA-384 is
  `7f075cecb48f1418ca5708d8c40a0e3384b7d9107b3aeb2f4af003abf683ea153ca6b4038280873f89c3fc9205701563`.
  Exact-byte security/lifetime and adversarial provenance rereviews both return
  `ACCEPT` with no pending High, Medium, or Low findings. The unchanged FFI
  source remains SHA-384
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`,
  and the release export census remains zero.
- Final gates pass 11 focused Bundle 6A tests; all 297 core unit, 87 retained
  integration, and 8 unchanged FFI tests; Python compilation; provenance record
  and independent reconstruction; formatting; locked/offline all-target check;
  warnings-denied Clippy; locked/offline release build; and diff/prohibited-path
  hygiene.
- Bundle 6A is closed only as a private development codec. No state transition,
  key generation, signing, HPKE seal/open, Bundle 4 consumption, plaintext,
  typed operation, public Rust API, FFI/ABI, Dart/app, loader, staging,
  packaging, ordinary runtime, release, delivery, or upstream contact is
  enabled. The next bounded phase is fresh Bundle 6 operation-contract ReDev;
  it must resolve the two-endpoint terminal/state mismatch without co-custody
  before any operation implementation.

## 2026-08-29 Bundle 6B owner direction

The project owner explicitly approved all four reconciled operation-contract
corrections before implementation:

1. Production operations consume exactly one endpoint's local secret state.
   The Bundle 4 two-endpoint aggregate remains qualification-only and cannot
   authorize combined private-key custody or a production two-state call.
2. The private native boundary gains narrowly typed lifecycle operations to
   initialize capability state, abandon one attempt while retaining only
   explicitly reusable capability keys, and retire capability state.
3. An open operation may publish only a complete authenticated and validated
   typed result. Raw, partial, unauthenticated, or incompletely validated
   plaintext never escapes.
4. The private operation result taxonomy includes one coarse authenticated-
   state-conflict disposition so M8-025 can freeze or quarantine inconsistent
   protected state without exposing cryptographic diagnostics.

This direction changes no wire bytes and enables no FFI/ABI, Dart/app,
ordinary-runtime, loader, staging, packaging, release, delivery, or upstream
path. Bundle 6B implementation remains locked until the complete endpoint-local
operation/lifecycle contract and `EncryptedContentCore` authority are written
and independently accepted.

## 2026-08-29 Bundle 6B endpoint-local operation contract closure

- The accepted exact contract is
  `project/handoffs/m8-023-bundle6b-endpoint-local-operations-contract-2026-08-29.md`
  at SHA-384
  `33024e8ec071a8f541f36d0f20c9b2361c37bf6f4111622a3e8b735972f4d83b3efe72fc9d480eb5847e7a77b3ab8822`.
  Its internal candidate-disposition text remains byte-frozen; this separate
  closure records acceptance without changing the reviewed bytes.
- Four independent exact-byte lanes accepted endpoint state/lifetimes,
  provider/call-graph and plaintext custody, Bundle 4/v6 chronological
  conformance, and authentication/result classification with no pending High,
  Medium, or Low findings.
- Review repairs closed v6 smallest-bucket authority; a feasible Q01-Q32
  two-endpoint qualification replay; exact state, key, ID, and lifecycle
  ownership; proof-covered conflict classification; single-owner atomic
  results; confidential typed plaintext; borrowed/incremental chat-content
  validation without live `Vec`/clone helpers; exact in-place HPKE; seed-
  preserving provider flows; closed entropy and failure dispositions; retry,
  freeze, and diagnostic boundaries; and recursive negative/provenance gates.
- The first unlocked implementation slice is private `EncryptedContentCore`
  and validated-chat encode/open support with exact-size zeroizing ownership,
  borrowed parsing, incremental typed digesting, and focused no-plaintext-
  before-validation tests. It adds no HPKE/provider execution, secret-state
  mutation, lifecycle transition, Bundle 4 consumer, ABI/app, ordinary runtime,
  release, or delivery path.

## 2026-08-29 accepted-v6 established-chat commitment authority pause / v7 source checkpoint

- The strict private `EncryptedContentCore` slice stopped fail-closed after
  proving that both accepted-v6 established positives carry the same
  bootstrap-reply chat digest even though their adjacent logical payload IDs
  differ. Recomputing the canonical commitment with each adjacent ID and exact
  `hello` payload yields P0-to-P1 `23cd2bcd…2c380b8` and P1-to-P0
  `2d8becb6…9ffc01`; neither equals the reused v6 digest.
- The uncommitted two-file native slice is deliberately preserved and paused.
  Its strict codec behavior is not relaxed, and no provenance, HPKE/provider,
  state, ABI/app, ordinary-runtime, release, or delivery path is changed.
- The append-only v7 source-only correction contract is frozen at
  `project/handoffs/m8-022-requalification-v7-established-chat-commitment-correction-contract-2026-08-29.md`,
  SHA-384
  `19cae8539b27c194f85c142f5416f22ad3cf5c9d7330f6d98df80a546d8d5126b272a21993f4379e36270e3b8929c695`.
  V6 remains immutable and is not current positive authority for the two
  affected core/envelope families.
- The source-only scaffold at
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v7/` produces separate
  direction-local commitments in memory and proves exact topology: 28 changed
  existing vectors (14 per direction), 6 added commitment artifacts, 941
  unchanged existing vectors, and projected 975/980/982 census. It also proves
  that all 183 accepted-v6 assignments are inherited byte-for-value with zero
  added rows or values and no new owner gate. All 7 Rust tests, locked/offline
  all-target check, warnings-denied Clippy, formatting, JSON syntax, and
  source-only absence gates pass. No package or evidence was published.
- Native implementation remains paused until a later reviewed workflow
  materializes and independently accepts the exact v7 package, all six fresh
  roots, the combiner, and the full successor closure. This is a technical
  manager gate within existing owner direction, not a new owner decision.

## 2026-08-29 v7 retained-unqualified materializer activation checkpoint

- The v7 source activation is advanced for independent review from
  `V7_SOURCE_ONLY_SCAFFOLD_NO_MATERIALIZATION` to exact state
  `RETAINED_UNQUALIFIED_V7_MATERIALIZATION_AUTHORIZED`.
- This development-only state authorizes deterministic candidate construction
  and retention as unqualified output only. It establishes no qualification,
  owner acceptance, successor evidence, ordinary-runtime acceptance, release,
  delivery, or shipping claim.
- This checkpoint materializes no vectors, manifest, package digest, provider
  receipt, platform evidence, root, or acceptance evidence. The exact projected
  28 changed / 6 added / 941 unchanged vector topology remains locked, and
  native implementation remains paused pending later package and six-root
  acceptance.
- Activation review found and repaired one destination-containment gap: generate
  and verify accept only the descriptor-verified exact absolute v7 `artifacts/`
  path, while self-test is now in-memory-only. Relative, traversal, alias,
  symlink, v5/v6, and all other destinations are rejected before creation. All
  five zero current-output counters now have explicit mutation coverage.

## 2026-08-29 v7 retained-unqualified candidate checkpoint

- The activated materializer wrote exactly one deterministic candidate to
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v7/artifacts/`; the local
  eleven-test gate, in-memory `self-test`, exact-path `generate`, and read-only
  `verify` all passed.
- The retained candidate has exactly 975 vector files, 980 manifest artifact
  records, and 982 complete files. Its executable v6-to-v7 differential is
  exactly 28 changed existing vectors, 6 added vectors, 941 unchanged existing
  vectors, and zero removed vectors.
- The two retained direction-local `ChatTextPayloadCommitmentCore` digests are
  P0-to-P1 `23cd2bcd…2c380b8` and P1-to-P0 `2d8becb6…9ffc01`; the structurally
  valid wrong-logical-payload-ID semantic negative passes.
- Candidate identity is exact `PACKAGE.sha384` content
  `3f3e68fdf657b5ae8e2cf2ccd2ebdc4cde083d55e00c0c07fc4d20605df017fa48e648aa9d7e34fe84406b52b01bad0f`.
  The manifest SHA-384 is
  `262f6acef453b53f13a7ad9506ebb4c55317a1a15643081b12c7de80b26bd7e600132c26bd4e567a508d5d1f3f1d320d`,
  the `PACKAGE.sha384` file SHA-384 is
  `866c77aa1381d7042a61942af17bce92f63f5efd731180ef034a709b76113ec5ae00c4a2cb598cad403d387715fb0770`,
  and the retained physical package file-map SHA-384 is
  `3d5201e0a2548ec09b4252bf6ccdbcc51140e2b500bd21cc022d4c2423a58699c30c767fdc8021125196a347503558de`.
- All 183 accepted-v6 assignments remain inherited byte-for-value, with zero
  added rows or values and ordinary-runtime disposition `REJECT`. Pre/post byte
  pins for v5, v6, the accepted correction contract, and the paused two-file
  native slice remained identical; candidate generation changed no unexpected
  repository path.
- This is retained, unqualified development evidence only. It establishes no
  Rust/CIRCL provenance root, platform qualification, six-root combination,
  owner or successor acceptance, Bundle 4 repin, native fixture authority,
  ABI/app exposure, ordinary-runtime enablement, release, delivery, or shipping
  claim. Native implementation therefore remains paused.

## 2026-08-29 v7 retained-candidate authority repair checkpoint

- The first candidate above passed independent byte closure but returned
  `REPAIR_REQUIRED` at source-authority review. Its package identity
  `3f3e68fdf657b5ae8e2cf2ccd2ebdc4cde083d55e00c0c07fc4d20605df017fa48e648aa9d7e34fe84406b52b01bad0f`,
  manifest SHA-384 `262f6ace…d320d`, `PACKAGE.sha384` file SHA-384
  `866c77aa…fb0770`, and observed physical file-map SHA-384
  `3d5201e0…3558de` are retained as rejected diagnostic evidence only. They do
  not advance qualification and must not be cited as v7 successor authority.
- The rejected manifest's inherited `git_baseline=ebc9352…` identified an older
  wire-profile baseline, not the source that generated v7. Repaired source
  removes that ambiguous field and labels the commit only as the historical
  accepted-v4 wire-profile baseline, with `is_v7_generating_source=false`.
- Repaired embedded metadata now separates an immutable, explicitly historical
  activation-time zero-output checkpoint from the current retained-package
  contract of exactly 975 vectors, 980 artifact records, and 982 complete files.
  A retained package carrying stale zero-output claims is rejected.
- A tracked non-embedded authority record is now mandatory before any fresh
  qualification root. It pairs the exact frozen pre-generation source commit
  and canonical SHA-384 inventory with package identity, manifest hash,
  `PACKAGE.sha384` file hash, and canonical physical file-map hash. The
  inventory covers `Cargo.toml`, `Cargo.lock`, and every source/schema/fixture
  input; only the authority record itself is excluded because it is filled
  after package verification. No additional exclusion is permitted.
- The next two-phase procedure is locked: first independently review and commit
  only the repaired source/contract/docs, then derive and verify its inventory
  against that exact commit. Only afterward may a separately reviewed step
  clear the rejected active candidate, generate once, verify the replacement,
  fill the excluded authority record, run `verify-authority`, and commit the
  candidate plus record. Qualification remains blocked until the tracked record
  exists and verifies.
- The current `artifacts/` bytes remain untouched during this repair. No package
  regeneration, Rust/CIRCL provenance, platform/provider/root execution,
  Bundle 4 repin, native fixture/code change, ABI/app/runtime enablement,
  release, delivery, or shipping claim is authorized or performed.

## 2026-08-29 v7 source-authority closure hardening

- The source inventory is now fixed at exactly 20 explicit repository-relative
  inputs. In addition to both Cargo files and every v7 `src/`, `schema/`, and
  `fixtures/` regular file except the mutable authority record, it includes the
  compile-included accepted-v6
  `artifacts/metadata/ASSIGNMENT_PACKAGE.json` and the independent exact pending
  authority-record template. The v6 input is therefore no longer an implicit
  compile-time dependency outside the claimed source boundary.
- `source-inventory <commit>` now requires a real 40-character Git commit
  object that is an ancestor of current `HEAD`, reconstructs each input from
  the exact frozen Git-tree blob and mode, requires current descriptor-read
  generation inputs to equal those blobs, requires the tracked record at that
  commit to be the exact pending template, and rejects any commit containing a
  v7 artifact path. Missing, added, widened, aliased, duplicate-normalized,
  backslash/control-bearing, symlink, special-file, or non-regular input
  boundaries fail closed.
- Input enumeration and content reads use repository-rooted directory
  descriptors with no-follow and type checks through every ancestor and final
  file, including `Cargo.toml`, `Cargo.lock`, and the accepted-v6 assignment
  package. The verifier does not authenticate one path and later consume an
  ambient-path reread.
- The tracked record and its independent pending template are accepted by
  `self-test` only in one exact byte-for-byte pending state. A completed record
  enters the full verified path and must exactly match the current frozen
  commit inventory and package closure; it cannot weaken into a pending pass.
- Manifest, successor-contract, source-inventory, and every nested authority
  record object now have closed keysets. Unknown keys, legacy or contradictory
  `git_baseline` claims, stale counters, and widened exclusions are rejected.
- This hardening changes source/schema/docs/tests only. The existing rejected
  982-file diagnostic candidate remains byte-identical and non-advancing.
  An authoritative inventory root cannot exist until this source-only repair is
  reviewed and committed as its own artifact-free checkpoint; qualification
  remains blocked.

## 2026-08-29 v7 replacement-object and real-provenance negative closure

- Every production Git invocation used by source authority now sets
  `GIT_NO_REPLACE_OBJECTS=1`, including commit-object inspection, ancestry,
  tree/blob reads, artifact scans, and replacement-ref enumeration. Before any
  frozen commit or tree is accepted, an explicit no-replace
  `for-each-ref --format=%(refname) refs/replace/` scan must return empty; any
  replacement ref blocks authority.
- The source test suite creates real temporary Git repositories and traverses
  the production `frozen_commit_inventory` path for replacement refs, artifact
  presence, omitted v7 input, added v7 input, omitted external accepted-v6
  assignment input, nonexact pending template, executable `100755` source mode,
  and current-worktree byte drift. The prior synthetic snapshot helper was
  removed. A separate real-repository test retains genuine nonancestor and
  non-commit-object rejection.
- This remains a source/tests/docs-only repair. No v7 package verification,
  generation, deletion, overwrite, qualification root, native change, or
  runtime/release transition was performed or authorized.

## 2026-08-29 v7 replacement retained-candidate source binding

- The rejected diagnostic candidate was authenticated at package identity
  `3f3e68fdf657b5ae8e2cf2ccd2ebdc4cde083d55e00c0c07fc4d20605df017fa48e648aa9d7e34fe84406b52b01bad0f`,
  manifest SHA-384 `262f6ace…d320d`, `PACKAGE.sha384` file SHA-384
  `866c77aa…fb0770`, and its original independent full-path physical-map
  SHA-384 `3d5201e0…3558de`, then moved recoverably to the exact Trash target
  `$HOME/.Trash/sigRelay-m8-022-v7-rejected-diagnostic-3f3e68fd-20260829T1138`.
  Main-session `stat` confirmed that exact target remains a directory. The
  active v7 artifact destination was proven absent before replacement
  generation.
- Frozen pre-generation source commit
  `cbbcf06badaef38bd6b65a60c7912e1be109015a` independently closes at exactly
  20 Git-blob/mode inputs and source-inventory root
  `d99337b8e6dd150f031283fb5ca40927ef577a20e6a4bf3dba47286bd612e432749430724db2c30a2f6aac61e5a6f53c`.
  The tracked post-verification authority record is the sole exclusion.
- Exactly one replacement generation produced retained-unqualified candidate
  identity
  `41b12e2806849bebb7ad187455b8ec8d42a5410971ff8d062bcd73121f0fdf745dfb1313ce191feb37bc5705d228977a`,
  manifest SHA-384
  `539833b835e2c5ba26b8cdc7ca0a4efdeef454051dbdd2ef7897d7f0664e07b7087c2fdf3fb2c89b70544c5f833cfcb1`,
  `PACKAGE.sha384` file SHA-384
  `3ccdb1b6773245f445dc3aeecc8b7748fbee9656bd991422cd0efff8c6da30cd41657b3e78bedf236fff11b10c35aabc`,
  and canonical physical file-map SHA-384
  `fd7f4114631c6a8a5de2f201ce99272424bdc3c5e7407d7ac8c210109a0e9e432638e17ca3946ceb0709d4459cd0e783`.
- Independent byte census and differential close at 975 vector files, 980
  manifest artifact records, 982 complete package files, exactly 28 changed
  predecessor vectors, 6 added direction-local commitment vectors, 941
  byte-identical predecessor vectors, and zero removed vectors. Both exact
  direction-local commitment digests pass adjacency, payload, frame, and
  `EncryptedContentCore` binding checks. All 183 assignments are inherited
  with zero additions, no `PENDING_OWNER`, and ordinary-runtime `REJECT`.
- Read-only package `verify`, source/package `verify-authority`, and state-aware
  `self-test` pass. Recomputing the source inventory after filling the sole
  excluded record retains the exact 20-entry count and root above.
- This checkpoint is retained-unqualified development evidence awaiting
  independent review. It runs no Rust/CIRCL provenance or platform/provider
  qualification, creates no six-root or combiner evidence, establishes no
  owner or successor acceptance, does not repin Bundle 4 or native fixtures,
  and changes no native code, ABI/app path, ordinary runtime, release,
  delivery, or shipping state.

## 2026-08-31 v7 full-successor closure and private codec continuation

- The pause condition above is satisfied by exact frozen activation
  `5d97a6f28e049cffae2315ab9075de0393634ed5`, exact evidence-only child
  `a51c2b348ddc675b8d79c898c1326a3b34457c49`, and canonical six-root digest
  `a4059be13874791aa43a39e7222ac6a6a4bb51fae33938070e207ab2dae1f6390fe7cf73a881da8d1795e8efb5881496`.
  Independent full-successor review reconstructed the ordered package, CIRCL,
  Rust-provenance, macOS, Android, and Windows roots; all 18 source bindings;
  all 26 provenance blobs; v6 zero-delta assignment row/value closure, with
  accepted `PENDING_OWNER` rows taking only their already-proposed immutable
  states; the exact 28-changed / 6-added / 941-unchanged / 0-removed
  differential; and both direction-local commitments. It returned `ACCEPT`
  with no High, Medium, or Low findings and required no new owner decision.
- V6 remains immutable predecessor evidence, and every earlier rejected or
  unqualified v7 checkpoint remains preserved as history. The accepted v7
  bundle is now the sole positive authority for the corrected established-chat
  vectors.
- Resume only the preserved private two-file `EncryptedContentCore` and
  validated-chat encode/open codec slice against this exact v7 authority. This
  continuation does not execute HPKE or a provider, mutate state, advance a
  lifecycle, expose ABI/app behavior, enable an ordinary runtime, or authorize
  release, production, delivery, or shipping. All of those dispositions remain
  `REJECT`.

## 2026-08-31 private EncryptedContentCore codec closure

- Exact checkpoint `38141ad707dae9b970333df49790a08ea09fdd8d` is the
  direct child of closeout-doc checkpoint `f49b91d`. Its source delta is exactly
  the crate-private `encrypted_content.rs` module plus its private `lib.rs`
  declaration; no FFI, app, fixture, provider, state, or runtime path changed.
- The codec enforces exact-size zeroizing ownership, borrowed checked parsing,
  incremental typed SHA-384 commitment construction, smallest-bucket selection
  and equality, all-48-byte digest comparison, and a consuming validated-chat
  handoff reserved for M8-025. Both exact v7 direction-local established-chat
  positives pass, while both superseded immutable v6 plaintexts explicitly
  reject.
- Independent exact-codec/vector and Rust safety/lifetime reviews each returned
  `ACCEPT` with no High, Medium, or Low finding and no pending concern. Focused
  encrypted-content tests pass `10/10`; the retained core suite passes 307 unit
  plus 87 integration tests (`394` total). `cargo fmt --all --check`, locked/
  offline workspace check, warnings-denied all-target Clippy, locked/offline
  workspace tests, and `git diff --check` pass. The unchanged FFI source
  SHA-384 remains
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
- This checkpoint performs no HPKE or provider call, state access or mutation,
  lifecycle transition, public Rust/FFI/ABI/app consumption, ordinary-runtime
  enablement, release, production, delivery, or shipping behavior. The next
  bounded slice is only the accepted private endpoint-state inventory and the
  three Bundle 6B lifecycle operations.

## 2026-08-31 private Bundle 6B endpoint lifecycle closure

- Exact accepted checkpoint `e813ba6c3e6534ba654410599443e2e8f8ce893d`
  is the direct child of private codec closeout checkpoint
  `b83aa04aa1d35ea1844c1a55d1c4644067a3330f`. Its code scope is exactly five
  paths: new crate-private `bundle6b_lifecycle.rs` plus bounded changes to
  `secret_state.rs`, `bundle5_provider.rs`, `private_os_random.rs`, and
  `lib.rs`.
- The checkpoint implements exactly `initialize_capability`,
  `abandon_attempt_preserving_reusable_capability`, and `retire_capability`.
  Initialization consumes exact empty state and uses the fixed seven-acquisition
  entropy sequence `[32,32,32,32,32,32,64]`; typed authority, complete inventory
  selection, state/provider failure provenance, seed-preserving key owners, and
  single-owner atomic completion remain private to the core. No generic state
  editor, caller-selected policy, raw seed/key getter, or public operation was
  added.
- All 19 focused lifecycle tests and all 421 workspace tests pass: 326 core
  tests, 87 retained integration tests, and 8 unchanged FFI tests. The exact
  passing gates are `cargo fmt --all --check`,
  `cargo check --workspace --locked --offline`,
  `cargo test --workspace --locked --offline`,
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`,
  and `git diff --check`.
- Three independent final reviews of state/inventory preservation,
  provider/entropy custody, and adversarial authority/panic containment each
  returned `ACCEPT`, with no High, Medium, or Low finding and no pending
  concern.
- Protected source remained byte-identical. Exact SHA-384 values are:
  `encrypted_content.rs`
  `7d6ca7a6f96f11b2c4a9c213748e113a71aaa1954344d80479a64197065d1ce022800cda7f647156ff7f84dec3dcabe6`;
  FFI source
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  `Cargo.toml`
  `d59152e475274dc4fa4d2165392a108323a5cb67cd3f9961a24a577cae72cf83a1a450d372823f4856ce90cac2d46f79`;
  and `Cargo.lock`
  `be35b78f61bcdcdf5e424a0a5c5b166f707054298afb6cba55a05ad5f1e7598b8ede6eb610a20b6eee51fa89443aa672`.
- This remains private development-only code. It adds no HPKE seal/open or
  signing operation, Bundle 4 production consumer, public Rust/FFI/ABI/app
  surface, ordinary-runtime enablement, release, production, delivery, or
  shipping behavior; all such dispositions remain `REJECT`. The next exact
  slice is the combined private sealed-invitation/bootstrap-reply checkpoint:
  `∅ -> {OR,BC}` for invitation seal, `{RS,IA}` retained for invitation open,
  `{RS,IA} -> {RS,IA,BC}+LC(Pi)` for reply seal, and
  `{OR,BC} -> {BC}+LC(Pi)` for reply open, with `OR` retired only atomically on
  complete authenticated success.

## 2026-08-31 private Bundle 6B invitation/reply closure

- Exact accepted checkpoint `5615f5575ef2bc2c17000b151105a8807bdd53b1`
  is the direct child of private endpoint-lifecycle checkpoint
  `092244c33cd402b6ff05d91760057a445fe3ced2`. Its code scope is exactly seven
  paths: new crate-private
  `bundle6b_invitation_reply.rs` plus bounded changes to
  `bundle5_provider.rs`, `bundle6b_lifecycle.rs`, `leaf_codec.rs`, `lib.rs`,
  `private_os_random.rs`, and `secret_state.rs`.
- The checkpoint implements exactly four private operations:
  `seal_sealed_invitation`, `open_sealed_invitation`,
  `seal_bootstrap_reply`, and `open_bootstrap_reply`. Their atomic state
  transitions are exactly `∅ -> {OR,BC}` for invitation seal, unchanged
  `{RS,IA}` for invitation open, `{RS,IA} -> {RS,IA,BC}+LC(Pi)` for reply
  seal, and `{OR,BC} -> {BC}+LC(Pi)` for reply open. The one-shot `OR` key is
  retired only with complete authenticated reply-open success.
- Candidate classification preserves the accepted C1/C2 boundary. C1 Base-mode
  invitation open authenticates ciphertext integrity and header AAD but creates
  no candidate-derived peer-conflict oracle. C2 reply open waits for the strict
  invitation-possession proof and complete request/reply graph before only
  proof-covered contradictions may become `AuthenticatedStateConflict`;
  framing, outer-digest, HPKE, and pre-proof failures remain unauthenticated.
- All operations consume and validate exact endpoint state and workflow
  authority before provider work, acquire entropy only when the selected path
  needs it, retain one-shot provider/key ownership, and copy sensitive material
  directly from zeroizing owners into the final bounded state or plaintext
  owner. Failure publishes no partial state, plaintext, key, or typed result.
  Provider unwind diagnostics are contained by the accepted panic sink, and
  focused sink/source guards reject provider-before-state, eager-entropy,
  duplicate provider, raw secret, or bypass call paths.
- All 20 focused invitation/reply tests and all 441 workspace tests pass: 346
  core tests, 87 retained integration tests, and 8 unchanged FFI tests. The
  exact passing gates are `cargo fmt --all --check`,
  `cargo check --workspace --locked --offline`,
  `cargo test --workspace --locked --offline`,
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`,
  and `git diff --check`.
- Three independent final reviews of state and transition preservation,
  provider/entropy/key custody, and adversarial authority/classification each
  returned `ACCEPT` after bounded repairs, with no High, Medium, or Low finding
  and no pending concern. Protected `encrypted_content.rs`, FFI source, Cargo
  manifests, and lockfile bytes remained unchanged.
- This remains private development-only code. It adds no public Rust/FFI/ABI/
  app consumer, ordinary-runtime enablement, release, production, delivery, or
  shipping behavior; all such dispositions remain `REJECT`. No release build,
  export census, new provenance bundle, or platform qualification is claimed.
  The next exact checkpoint is the indivisible private thirteen-member
  bootstrap-control family: contribution, transcript confirmation, PIN
  acknowledgement, initial heads, receive manifest, receive-possession
  response, receiver readiness, readiness, activation proposal, armed, commit,
  commit acknowledgement, and open finalization, with all 26 seal/open
  entrypoints implemented and reviewed together.

## 2026-08-31 private Bundle 6B bootstrap-control family closure

- Exact accepted checkpoint `5d64ffff0b44a7d1577175e4fa230255d1c4915e`
  is the direct child of invitation/reply closeout checkpoint
  `0afe83c256fa3557afbdac9ad1dd2f4e42005a90`. Its code scope is exactly
  eight core paths: new crate-private `bundle6b_bootstrap_control.rs` plus
  bounded changes to `bootstrap_transcript.rs`, `bundle5_provider.rs`,
  `bundle6b_lifecycle.rs`, `lib.rs`, `prior_key_collision.rs`,
  `private_os_random.rs`, and `secret_state.rs`.
- The checkpoint implements all 13 distinct bootstrap-control families and all
  26 private seal/open entrypoints. Non-clonable terminal-rooted progress,
  exact role-specific endpoint key pairs, exact direction and operation gating,
  atomic generated-role insertion, typed construction/open results, and
  authenticated-only state-conflict classification remain inside the core.
  The production pre-provider classifier is shared mechanically with the full
  425,984-case role/family/direction/state-mask matrix.
- Provider faults are injected and traced at the actual typed key-generation,
  stored-key derivation, verification, randomized-sign, HPKE setup, and
  in-place seams. Every state/inventory/authority rejection precedes entropy
  and provider work; provider panics are contained; failure publishes no
  plaintext, partial state, key, or result.
- Open finalization uses independent per-endpoint seals and opaque persisted
  peer-envelope authority without private receipt co-custody. Carrier-only
  operation-ID contradictions remain unauthenticated, and only verified peer
  open publishes terminal progress and state without local `BC`. The dormant
  crate-private persisted-envelope owner is only an M8-025 handoff seam; this
  checkpoint does not implement durable persistence. A genuine chronological
  two-endpoint test covers the 26 bootstrap-control rows `Q03..Q12` and
  `Q15..Q30`, threading production state/progress and independent persisted
  peer-envelope fixtures without synthetic retained-step injection.
- All 17 focused bootstrap-control tests and all 458 workspace tests pass: 363
  core tests, 87 retained integration tests, and 8 unchanged FFI tests. The
  exact passing gates are `cargo fmt --all --check`,
  `cargo check --workspace --locked --offline`,
  `cargo test --workspace --locked --offline`,
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`,
  and `git diff --check`.
- Independent final state/atomicity, provider/fault, and graph/no-exposure
  reviews each returned `ACCEPT` on identical final bytes with no High, Medium,
  or Low finding and no pending concern. Earlier review findings covering exact
  graph pairing, carrier-only collision classification, pre-provider ordering,
  production-shared inventory coverage, provider seam evidence, and the
  two-endpoint typed finalization barrier are all handled.
- The new module SHA-384 is
  `dd993356c22558121ed7f116c4d837d57b07a156ffca7e33bd269addf89a8a0a59c3d2964a8f97415da2bbc31d5159b2`.
  Protected `encrypted_content.rs`, FFI source, Cargo manifests, and lockfile
  bytes remain unchanged.
- This remains private development-only code. It adds no public Rust/FFI/ABI/
  app consumer, ordinary-runtime enablement, Bundle 4 discharge, durable
  M8-025 persistence, platform qualification, release, production, delivery,
  or shipping behavior; all such dispositions remain `REJECT`. The next exact
  checkpoint combines the private receive-key-possession challenge and
  established-message operations in both directions before the later
  qualification-only chronological Q01..Q32 replay.

## 2026-08-31 private Bundle 6B receive-possession and established closure

- Exact accepted checkpoint `b2808f7c7768a15113fea547f2f8f8592b348778`
  is the direct child of bootstrap-control closeout checkpoint
  `f0f89877fa824d155a8beac26ffb45a6959385d5`. Its code scope is exactly
  seven private core paths: new `bundle6b_receive_established.rs` plus bounded
  changes to `bundle5_provider.rs`, `bundle6b_bootstrap_control.rs`,
  `bundle6b_lifecycle.rs`, `lib.rs`, `private_os_random.rs`, and
  `secret_state.rs`.
- Family 16 implements both receive-key-possession challenge directions and
  their private seal/open paths with exact retained-v5 equality. Fresh
  non-clonable challenge authorities causally construct and verify the later
  exact 554-byte signed possession responses in both lanes; production has no
  retained-response fallback. Every candidate-derived Base-mode fault remains
  `RejectedUnauthenticated`, including valid-HPKE same-kind collisions; locally
  generated collisions are `InternalFailure` after one draw with no redraw.
- Challenge secret and plaintext nonce use dedicated non-copyable,
  non-formatting zeroizing owners filled directly into the final zeroizing
  plaintext. Non-clonable two-lane progress retains only public challenge IDs
  and distinct domain-separated SHA-384 secret/nonce commitments. It persists
  no raw secret material and creates no cross-device aggregate or co-custody
  authority.
- Family 17 implements both established-message directions against the current
  accepted-v7 authority with exact retained equality. Exact payload intent is
  bound before provider work; typed fresh/prior replay authority is evaluated
  only after strict sender verification, HPKE open, and complete smallest-
  bucket/content validation. Open returns only `ValidatedChatTextV1`; same IDs
  with different fully authenticated content conflict, while proof-external
  faults remain unauthenticated.
- Complete structural and provider-derived state/public-authority validation
  precedes endpoint entropy and HPKE work in every seal/open path. Typed
  endpoint-family traces and actual-boundary failure/panic injection cover all
  applicable challenge, response, and established entropy draws; stored X-Wing
  and hybrid derivations; HPKE setup/in-place operations; randomized signing;
  and strict verification in both directions. Tests prove exact widths/order,
  one call/no retry, correct fault provenance, and no partial publication.
- The final focused Family16/17 suite passes `21/21`. All `479/479` workspace
  tests pass: 384 core tests, 87 retained integration tests, and 8 unchanged FFI
  tests. `cargo fmt --all --check`, locked/offline workspace check and tests,
  warnings-denied all-target Clippy, `git diff --check`, exact scope/protected-
  hash checks, and the mutation-sensitive recursive private-consumer census all
  pass.
- Four bounded repair rounds handled every independent finding: dynamic
  challenge-response coupling, sensitive-owner custody, exact established
  payload replay, actual provider/entropy fault evidence, proof-path reachability,
  same-kind two-lane collision authority, Base-mode collision classification,
  repeated-lane gating, and complete state/public validation before entropy.
  Final Family 16, Family 17, and shared closure reviews each returned `ACCEPT`
  on the same bytes with no High, Medium, or Low finding and no pending concern.
- New module SHA-384 is
  `06b3f413119ccb442c29fe91e932b17a6a3679ac58f4ff941f8cf84d3fbc944c0fd1fafae4024a974bc846f02640e949`.
  Protected `encrypted_content.rs`, FFI source, Cargo manifests, and lockfile
  bytes remain unchanged.
- This remains private development-only code. It adds no production two-state
  call, Bundle 4 discharge, cross-device atomicity/co-custody claim, durable
  M8-025 persistence, public Rust/FFI/ABI/app consumer, ordinary runtime,
  platform qualification, release, production, delivery, or shipping behavior;
  all such dispositions remain `REJECT`. The next exact checkpoint is only the
  qualification-only chronological Q01..Q32 two-state replay and full recursive
  provenance/mutation gates.

## 2026-08-31 Bundle 6B Q01..Q32 qualification replay closure

- Exact accepted checkpoint `cd646d070843ca288c7facf7ddce8cdad45b845f` is
  the direct child of receive/established closeout checkpoint
  `7a72bf7308974bd60326be00703da0e1f4f76d81`. Its code scope is exactly three
  existing private core files: `bundle6b_invitation_reply.rs`,
  `bundle6b_bootstrap_control.rs`, and `bundle6b_receive_established.rs`. All
  qualification drivers, deterministic adapters, manifest/ledger owners,
  projections, discharge, and recursive mutation gates remain under
  `#[cfg(test)]`.
- One fixed typed manifest pins all 32 ordered retained sources by ordinal,
  family, direction, authoritative path, exact length, named seal/open wrapper,
  and domain-separated SHA-384 commitment. The strict ledger advances only
  after exact sealed-byte comparison and complete retained-derived typed open
  comparison, records exactly one named wrapper call per side, rejects
  omissions/duplicates/out-of-order rows, and can be consumed for the private
  `Bundle4ConformanceDischarge` only at actual `32/32` compare/open completion.
- The replay threads two disjoint production state/progress streams from Q01
  through Q32 without synthetic retained-step injection. Q13/Q14 authorities
  causally drive Q15/Q16; Q29 and Q30 both seal and compare before either peer
  open retires only local `BC`; Q31/Q32 consume the two terminal streams.
  Swapped or merged streams reject before entropy/provider work. The discharge
  proves only retained-fixture conformance of two independent endpoint
  executions; it creates no production two-state owner, persistence model,
  cross-device atomicity, or co-custody claim.
- Every opened result is independently projected from retained carrier,
  header, plaintext, ciphertext/digest, and authenticated public-graph
  authority rather than a sibling seal result. The shared mutation gate proves
  each retained-source change withholds ledger advancement and discharge.
  Its complete-file Rust classifier removes exact test items/modules without
  truncating later production and freezes reviewed wrapper, entropy, 27-symbol
  provider, state, result, persistence, reexport, and consumer inventories.
  Realistic mutations inside each family file cover routers, two-state
  coordinators, direct entropy/provider bypasses including qualified and
  imported aliases, coarse result remapping, persistence, ABI/public reexports,
  and qualification-helper escape.
- Focused qualification/provenance tests pass `2/2`; the complete Bundle 6B
  suite passes `80/80`; and all `482/482` workspace tests pass: 387 core, 87
  retained integration, and 8 unchanged FFI tests. `cargo fmt --all --check`,
  locked/offline workspace check and tests, warnings-denied all-target Clippy,
  and `git diff --check` pass.
- Four bounded repair rounds handled every independent review finding covering
  complete wrapper reachability, mechanical ledger/discharge accounting,
  retained-source typed projections, fixed provenance commitments, complete
  `cfg(test)` scope handling, allowlisted-file mutation sensitivity, and direct
  provider bypass coverage. Final chronology/state, authority/projection, and
  provenance/no-exposure reviews each returned `ACCEPT` on the same bytes with
  no residual High, Medium, or Low finding and no owner gate.
- Final SHA-384 values are: `bundle6b_bootstrap_control.rs`
  `4ccd68d244a3d5e14d894eeec65a1e993055bc1cc634667995a256ec917148d2984bbed78f7825c4b94c6a99a0d0780d`;
  `bundle6b_invitation_reply.rs`
  `a3930947a53e8714a08b8ca47673b18f99bf65fd3775babbf7ba68cb592e765527eb02976429ab76095a75bb9ede3b5d`;
  and `bundle6b_receive_established.rs`
  `ae9cf73a27c78f0d2a40e7fbc2b41d4c20fe3ccf759a3d75d568257603fe3d3b41f4bcbae8065ec74111383c87deeef2`.
  Protected `encrypted_content.rs`, FFI source, Cargo manifests, and lockfile
  bytes remain unchanged.
- This remains private development-only qualification. It adds no public
  Rust/FFI/ABI/app consumer, ordinary runtime, durable M8-025 persistence,
  Bundle 4 production discharge, cross-device authority, release, production,
  delivery, or shipping behavior; all such dispositions remain `REJECT`. The
  next exact checkpoint is contract slice 7 only: locked/offline formatting,
  check, all-target tests, warnings-denied Clippy, portable release builds, and
  unchanged-FFI/export/prohibited-path gates, followed by the separately
  scheduled macOS/Android/Windows Bundle 6 cadence.

## 2026-08-31 Bundle 6B Slice 7 portable qualification closure

- Portable qualification ran against clean synchronized source checkpoint
  `fc9e1a572d9dc44df2037bd5c899daa45eb0f59a`, whose accepted native code is
  unchanged from Q01..Q32 implementation checkpoint
  `cd646d070843ca288c7facf7ddce8cdad45b845f`. The only post-run source-tree
  correction is this task record's invitation/reply SHA-384 transcription:
  exact accepted bytes are
  `a3930947a53e8714a08b8ca47673b18f99bf65fd3775babbf7ba68cb592e765527eb02976429ab76095a75bb9ede3b5d`;
  Git history proves no native-byte drift.
- The exact portable ladder passes `cargo fmt --all --check`,
  `cargo check --workspace --all-targets --locked --offline`,
  `cargo test --workspace --all-targets --locked --offline`,
  `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`,
  `cargo build --workspace --release --locked --offline`, and
  `git diff --check`. All `482/482` tests pass: 387 core, 87 retained
  integration, and 8 unchanged FFI tests, including the chronological Q01..Q32
  discharge and recursive provenance/mutation/no-consumer/protected-path gates.
- The arm64 Mach-O release dylib
  `target/release/libsigrelay_v2dev_application_suite.dylib` is SHA-384
  `405c7ad1756d466ce940253afdb1a8595703b0ec509f0013ec9f45d4e7a33c79939b1b99148e8f9f3c01d29dfd256e2b`
  and has zero defined external symbols under `nm -gUj`. The release FFI rlib is
  SHA-384
  `c26cf120e59db01b644bf3e785f8bae295d1bad6a4bd5ad950bd283c81c9f6065931dfe4a312e98339b4e9216eb8e41f`;
  the release core rlib is SHA-384
  `5960a6e50cabac2ea707e3877910bb821d956aedbafaaac0ac339d89df9160424e3daef396980188af9cbdb88515af0c`.
  Artifact string/export inspection finds no qualification ledger/discharge or
  private family operation escape.
- Protected source remains exact: `encrypted_content.rs`
  `7d6ca7a6f96f11b2c4a9c213748e113a71aaa1954344d80479a64197065d1ce022800cda7f647156ff7f84dec3dcabe6`;
  FFI source
  `f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`;
  workspace manifest
  `d59152e475274dc4fa4d2165392a108323a5cb67cd3f9961a24a577cae72cf83a1a450d372823f4856ce90cac2d46f79`;
  and lockfile
  `be35b78f61bcdcdf5e424a0a5c5b166f707054298afb6cba55a05ad5f1e7598b8ede6eb610a20b6eee51fa89443aa672`.
- Independent execution, source/export, and contract/scope reviews each returned
  `ACCEPT` with no residual finding or owner gate. One lane independently reran
  the complete warm portable Cargo ladder; the other lanes reconstructed the
  release identities, empty exports, prohibited-path closure, exact scope, and
  required nonclaims.
- This closes only contract Slice 7's portable source/build half. The host
  release build is not a macOS platform acceptance result, and no Android or
  Windows rung ran. No ABI/app, ordinary runtime, release selection,
  production, persistence, cross-device authority, delivery, or shipping
  claim is made. The next exact checkpoint is the separately scheduled
  macOS/arm64 Bundle 6 release-build gate, followed only after review by
  Android/arm64 and Windows/x64.

## 2026-08-31 Bundle 6B macOS/arm64 release-build closure

- The separately scheduled macOS rung ran against clean synchronized checkpoint
  `c95e428e04e189ce08173044d5e2660a0c2fca2f`. Accepted code checkpoint
  `cd646d070843ca288c7facf7ddce8cdad45b845f` and portable source checkpoint
  `fc9e1a572d9dc44df2037bd5c899daa45eb0f59a` are exact ancestors; the native
  diff from accepted code remains empty. All Bundle 6B and protected source
  pins remain exact.
- `cargo build --workspace --release --target aarch64-apple-darwin --locked
  --offline` passed from one fresh target in 7.24 seconds. The resulting
  `target/aarch64-apple-darwin/release/libsigrelay_v2dev_application_suite.dylib`
  is an arm64-only 64-bit Mach-O `MH_DYLIB`, platform macOS, minimum 11.0, SDK
  26.4, at SHA-384
  `56243ddef99d76aeb635a39b59c1cce3f92a202fa828d83cb9be633b20ba12d275eae933a9c14f955f476a36f621347c`.
  Both `nm -gUj` and `dyld_info -exports` report zero defined exports, and
  artifact inspection finds no qualification/discharge or private Bundle 6B
  operation string escape.
- The target-specific release FFI rlib is SHA-384
  `83a3743cd90b9fca381561c5ea0b8a86be1d70611a738476c5fb4af4ca81b36b5f196571a0c2a09228e82f7a03c59f39`;
  the release core rlib is SHA-384
  `fd7f734a779db7c19335279ed34e843ddd30f19cc5453a6f7e5d832f605dbe2b2969535d91c3e2b7eec05faf83cf3b16`.
- The already-reviewed bounded host entropy-availability wiring smoke ran under
  the same arm64 release target and passed `1/1`, with 386 tests filtered. It
  proves only that the fixed-width domain-separated OS-randomness wiring is
  available on this host. It makes no entropy-quality or provider-premise
  claim; the real provider/CSPRNG premise microprobe remains reserved for the
  Android rung.
- Fresh independent execution, artifact/export, and contract/scope reviews each
  returned `ACCEPT`. One lane independently reran the explicit arm64 build and
  exact smoke; the others reconstructed target metadata, hashes, empty exports,
  source/protected pins, prohibited strings, exact scope, and nonclaims. No
  residual finding or owner gate remains.
- This closes only the macOS/arm64 release-build rung. No Android or Windows
  action ran, and no ABI/app, ordinary runtime, release selection, production,
  persistence, cross-device authority, delivery, or shipping claim is made.
  The next exact checkpoint is Android/arm64's locked release build plus the
  bounded real provider/CSPRNG premise microprobe before larger device
  qualification, followed only after fresh review by Windows/x64.

## 2026-08-31 Bundle 6B Android/arm64 release and premise closure

- The separately scheduled Android rung ran against clean synchronized source
  checkpoint `83a3032922ff6392681b2ff841d0b1517ee263ea`. Accepted native checkpoint
  `cd646d070843ca288c7facf7ddce8cdad45b845f`, portable checkpoint `fc9e1a5`,
  and macOS-reviewed checkpoint `c95e428` are exact ancestors; native source is
  unchanged and all Bundle 6B/protected pins remain exact.
- `cargo build --workspace --release --target aarch64-linux-android --locked
  --offline` passed in 9.07 seconds with Cargo 1.95.0, Rustc 1.95.0, NDK
  28.2.13676358, Clang 19.0.1 targeting
  `aarch64-unknown-linux-android28`, and ADB 37.0.0. The resulting
  ELF64 AArch64 shared object is SHA-384
  `191e0586d91e8949e5f058f89b0d80edd83034db3aeb2664ea7462c2d6943db0cbd2e50514048f8f7787e5bf5816dde8`,
  has zero defined dynamic exports, and contains no reviewed prohibited Bundle
  6B qualification/private-operation strings. Target FFI and core rlibs are
  SHA-384
  `061eafd7659a41743d6dfbdad6d4e68158b14ad5eab00a57b7583edfaaece183876ed3c56cf384fbd42d6834e51848e0`
  and
  `a5a2f2a3578d85619a6d89297a8967242c31a0191c4e834f444e633527e9e614b6dabe3f98cbce498fa89df71db21835`.
- The exact bounded provider/CSPRNG premise executable is an AArch64 PIE using
  `/system/bin/linker64`, SHA-384
  `95248c766c3a4222c224bdb22d1bb0cb2f0d981b1f55adc5ff531d0e031a6304b17b9c1e7115b8447b61fb49d04f7d5c`.
  It selects only
  `private_os_random::tests::m8_023_b5_c2_rng_host_fixed_width_domain_separation`,
  which exercises real Android OS randomness plus the reviewed X-Wing and
  hybrid Ed25519/ML-DSA provider derivation paths.
- The first device preflight found zero ADB/mDNS devices and stopped before
  execution as classified environment failure
  `M8-023-B6-ANDROID-PROVIDER-CSPRNG-PRESTART-001`; it consumed no product or
  harness attempt. After the project owner connected the existing authorized phone,
  exactly one device authenticated: serial `<device-serial>`, Samsung SM-S918B,
  API 36, primary ABI `arm64-v8a`, awake and unlocked.
- The exact probe was pushed only to
  `/data/local/tmp/m8-023-b6-provider-csprng-95248c766c3a4222`, its remote hash
  matched, and it executed exactly once. The captured result was `1 passed; 0
  failed; 386 filtered`, 0.01 seconds, exit code 0, with stable marker
  `M8_023_B6_ANDROID_PROVIDER_CSPRNG_RC=0`. No retry occurred. The sole remote
  artifact was removed, its exact path is absent, and no probe process remains.
- Fresh independent artifact/source, device/premise, and contract/scope reviews
  each returned `ACCEPT`. Reviewers reconstructed the exact source and artifact
  hashes, device/API/ABI state, selected test semantics, OS-random backend,
  empty exports/prohibited strings, remote cleanup, and narrow claim. No
  residual finding or owner gate remains.
- This closes only the Android/arm64 release build and real provider/CSPRNG
  availability premise. It does not establish entropy quality, larger Android
  behavior, ABI/app loading, ordinary runtime, persistence, cross-device
  behavior, production readiness, release selection, delivery, or shipping.
  The next exact checkpoint is only the synchronized locked/offline Windows/x64
  release build with private artifact identity, unchanged export/prohibited-
  path and protected-pin checks, plus fresh review. No Android rerun or larger
  device qualification is due first.

## 2026-09-04 Bundle 6B Windows/x64 release-build closure

- The final separately scheduled Bundle 6 platform rung ran against clean,
  synchronized frozen source checkpoint
  `061837d3fb8c642e009a01115541876eaf1a5347`. Accepted implementation
  checkpoint `cd646d0`, portable checkpoint `fc9e1a5`, macOS checkpoint
  `c95e428`, and Android checkpoint `83a3032` are exact ancestors; the native
  source diff from Android to the Windows checkpoint is empty.
- After the reviewed verifier recovered two preserved failed target generations,
  exactly one final locked/offline Cargo reconfirmation passed as inspector run
  `2026-09-04T10-26-52-066Z-b306c67b-7d60-451a-9a80-464ac9ed052f`.
  The immediately unlocked private-artifact audit passed as run
  `2026-09-04T10-27-35-063Z-a8c52565-d397-4d62-bd3c-bae3faa6b54b`.
  Both bind receipt chain `85d801cf-8681-4384-a133-0df85b534a0f`, 524 target
  files, and target SHA-384
  `dc8a2cacfd7bafd5c7b992658376daf150dfde04f2addd915e0bc7a8552d142e7e48ef77896c773574fbb07cc72ce2a9`.
- The AMD64 PE32+ DLL is 106,496 bytes at SHA-384
  `f814641df821686a2116aac127ef5759a1cd359bf43229f14b107703f726ca385713dd98d5f4e851c15829e0892bb694`,
  has five bounded non-overlapping sections, is marked as a DLL, and has zero
  function and named exports. Target-specific FFI and core rlibs are SHA-384
  `3803915b552983c834ace4c4721458bcb522aab4c2ac774e2bf14fc9aa2a5f143b33f6dd95d10fb62e240b549ec3facb`
  and
  `fafc644eaf87202b5f104da1d4bb18476fdcb7189683e684bad7ce67e012369fb123dc7c6e08479644ac0f41d3cb6233`.
  Qualification-only residue remains rejected; required crate-private Rust
  operation names may remain inside rlib metadata/object members and create no
  public/export path.
- Fresh independent source/verifier/receipt/artifact/scope review returned
  `ACCEPT` with no High or Medium finding and no owner gate. It independently
  reconstructed the 318-file frozen source root
  `525c957847f4bbb6e219efc7e37caa11fe6b2010c5227c02be7690203e152829005f86eb4b51a314396d18d048e71de1`,
  matched every protected pin, verified consume-before-launch and replay
  rejection, and reconciled the exact recorded artifact identities. One stale
  inspector guide sentence overstates raw rlib symbol absence; it is deferred
  documentation cleanup and does not alter the accepted verifier or evidence.
- Bundle 6B's portable, macOS/arm64, Android/arm64, and Windows/x64 cadence is
  now complete. This remains private development-only code. It does not
  establish ABI/app loading, ordinary runtime, persistence, cross-device
  behavior, production readiness, release selection, delivery, or shipping.
  The next exact checkpoint is a fresh read-only Bundle 7 ABI/Dart contract
  review before any public native symbol or binding mutation.

## 2026-09-04 Bundle 7 ABI/Dart contract acceptance

- Fresh read-only ABI/core and Dart/integration seam reviews reconciled the
  frozen source checkpoint `a71bf77368ab0654a0c57250db5eb34126eb3cd4`
  with all seventeen accepted Bundle 6B operation families and the three
  lifecycle operations. No runtime, platform, package, loader, or release
  action ran during contract construction or review.
- The exact candidate contract
  `project/handoffs/m8-023-bundle7-abi-dart-contract-2026-09-04.md` is accepted
  at SHA-384
  `32e9bfa29c609df4ea793715ad06072b0b9054861e7576177c5a9cbfb6e0b99d8a47968ce93d77aadc85f735f1f17b15`.
  Independent exact-byte review returned `ACCEPT` with no High, Medium, or Low
  finding.
- The accepted surface is exactly 37 typed symbols: three lifecycle symbols
  plus one seal and one open symbol for each of the seventeen frozen families.
  Generic dispatch, handles, callbacks, raw cryptography, per-key access, ABI
  request/response envelopes, and protocol parsing in Dart remain rejected.
- Status values `0..4` retain their earlier meanings. Values
  `5 = AUTHENTICATED_STATE_CONFLICT` and `6 = PROVIDER_UNAVAILABLE` carry the
  later owner-approved Bundle 6B consequences through the ABI: trusted-state
  conflict can be frozen/quarantined, while provider absence permits only the
  bounded outer retry. This is preservation of accepted behavior, not a new
  diagnostic or owner gate.
- Caller-owned buffers must be fully validated and pairwise non-overlapping;
  under-capacity calls execute nothing; sensitive owners are zeroizing; and
  replacement state plus every typed result component publish together or not
  at all. The safe core bridge remains operation-specific and reconstructs
  nominal workflow authority natively rather than trusting caller flags or
  state-shape inference.
- Dart remains a standalone, release-excluded opaque-byte binding which accepts
  an already-opened library. Ordinary app imports, default library discovery,
  Android `jniLibs`, Windows `third_party`, CMake packaging, build staging,
  release selection, and ordinary-runtime paths remain unchanged and rejected.
- Acceptance unlocks only Bundle 7 Slice 1: the exact 37-row
  slot/cap/secrecy manifest, generated C header, seven-code status table, and
  absence gates. No core operation, exported native symbol, or Dart binding is
  authorized by this checkpoint.

## 2026-09-04 Bundle 7 Slice 1 pre-edit authority gap

- The Slice 1 worker verified clean exact base
  `c3e24ccb5601a29505ba173537c057b482279b8c` and the accepted contract hash,
  then stopped before any file edit, core operation, export, Dart/app change,
  or platform action because an exact manifest could not truthfully assign all
  authority/progress slots and caps.
- The missing boundary representations include complete lifecycle and
  invitation/reply collision authorities, exact endpoint workflow selection,
  the authenticated Bundle 3 public graph, chronological bootstrap-control
  progress, challenge follow-up/response collision commitments, finalization
  lane authority, established intent, and fresh/prior replay selection.
- Paired read-only architecture and adversarial reviews confirmed the blocker
  and classified it `REPAIR_REQUIRED`, manager-resolvable. Secret state remains
  the byte-identical `SRV2SECR` private-key inventory and must not absorb public
  graph, workflow, progress, replay, finalization, clock, or persistence data.
- The safe repair is deterministic native rehydration from exact committed
  canonical predecessors plus minimal operation-specific opaque projections
  only where facts are irreducible. Raw bootstrap-reply human content and raw
  challenge secret/nonce must never cross or persist. Nominal Rust witnesses
  remain non-crossing and may be minted only after complete validation.
- A general serialized progress object, generic authority envelope, raw phase
  flag, hidden native handle/cache, second native-owned evolving state,
  per-key Dart surface, or weakened collision/replay/finalization check remains
  rejected. Any proposal requiring one would reopen the owner boundary.
- The next gate is exact-byte independent review of the bounded authority-
  carrier/rehydration addendum. Only acceptance of that repair may return to
  the original static manifest/header Slice 1.

## 2026-09-04 Bundle 7 authority-carrier addendum acceptance

- The exact repaired addendum
  `project/handoffs/m8-023-bundle7-authority-carrier-rehydration-closure-2026-09-04.md`
  is independently accepted at SHA-384
  `b21843744676ea035e85fb8fd53379a86f28a68b2ac8e759130174a1df13d84997246574d2eba101ee3a97405bb64ec0`
  against base `c3e24cc`. Review returned no High or Low finding and no owner
  gate or drift.
- The repair defines a distinct staged `Bundle7RedactedPublicAuthority<S>`;
  Bundle 7 production paths may not reconstruct, retain, or fall back to the
  legacy `Bundle3ConditionalTerminal`, which recursively owns human reply and
  raw challenge plaintext. Every affected consumer must move behind a narrow
  projection with legacy dual-path equivalence and mutation evidence before
  any ABI manifest is frozen.
- Authority provenance begins separately at successful invitation seal/open,
  converges only through authenticated reply seal/open, and advances one exact
  local stage per committed chronological result. It cannot contain or claim
  future facts, raw challenge material, human content, replay decisions,
  workflow flags, or secret state.
- Reply seal/open now require the same nonzero 32-byte
  `ClientSubmissionId` through a typed `ReplyIntentReservationAuthority` and
  return the same local association without changing M8-022 wire bytes.
- Bootstrap chronology is rehydrated losslessly from fixed committed result
  members, including all 26 operation IDs/nonces, generated public bindings,
  both challenge collision-commitment records, local finalization, and
  terminalization. No general progress token, native handle/cache, second
  evolving state, or raw phase/next-step input is permitted.
- `abandon_attempt_preserving_reusable_capability` and `retire_capability`
  remain exact reserved final symbol names but are
  `DEFERRED_M8_025_AUTHORITY`: no guessed codec, prototype, stub, export, or
  Dart method may exist before a separate reviewed M8-025 authority contract
  defines their positive durable evidence.
- One Medium closure condition is accepted and remains open: an interim
  35-symbol/header checkpoint may be qualified only as incomplete and
  release-excluded. It cannot satisfy the final exact-37 export gate or close
  M8-023. The M8-025 authority contract must therefore be pulled forward before
  milestone closure.
- Only the core-only revised Slice 1 is now authorized. Manifest/header/export/
  Dart work remains locked pending its independent review.

- During the first implementation attempt, invitation open exposed one exact
  contract omission: the responder-stage constructor required a complete
  invitation/reply collision census that its listed input did not own. The
  compiling partial core diff was preserved, and no staged constructor was
  invented.
- A minimal addendum repair now requires
  `OpenSealedInvitationAuthority` to own and consume the complete
  `InvitationReplyCollisionAuthority`. Local completeness and request-target/
  capability binding are checked before provider or candidate work as
  authenticated-state conflict. That accepted repair incorrectly suggested a
  candidate collision could become conflict after Base-mode open; the
  superseding stage-owned-fact candidate below restores C1's mandatory rule
  that every candidate-derived defect remains unauthenticated.
- Fresh exact-byte review accepted that repair at the superseding addendum hash
  above with no collateral drift. Revised Slice 1 may resume from its compiling
  three-file partial diff; ABI manifest/header/export/Dart work remains locked.

## 2026-09-04 Bundle 7 stage-owned-fact contract repair

- The first resumed Slice 1 attempt correctly rejected a root-only design: a
  nominal stage and shared digest still allowed separately supplied transcript,
  source, relationship, scope, and collision facts to be substituted. The
  unreviewed source attempt is not authoritative and is not part of this clean
  recovery branch.
- The repaired docs-only superseding addendum candidate is SHA-384
  `5c3b9e739ca757fbfe83239d70694da2b11c70226f967b0dc1c0b93e16b78e5c8f4556e66ce54c9c9a7b2563ddf6db1f`
  on input checkpoint `6e500c7`. It freezes an owned handshake graph, exact
  stage-prefix facts, distinct local collision/stage provenance, and separate
  peer-shared versus local-stage digest meanings.
- It enumerates reply completion, all 24 chronological control steps, both
  challenge stages, both local-finalization branches, peer finalization open,
  and relationship-open facts. Each transition consumes its exact nominal
  `Completed` result inside the operation-specific facade and publishes the next
  authority atomically with state/result.
- Generic stage transitions/tokens, root-only constructors, separately supplied
  source/transcript/relationship/finalization facts used as projection
  authority, same-terminal-only equivalence oracles, and digest-preserving fact
  recombination are explicit rejection and mutation gates. Operation ingress
  is split: seal accepts only a named, unsigned, mechanically justified
  semantic residue after predecessor-derived construction, while open accepts
  only the exact candidate governed by its C1--C17 chain.
- Fresh review of the first stage-owned-fact draft required two bounded
  corrections retained in the hash above: every scheduled open authenticates
  its exact operation-specific candidate, seal construction has exact
  operation-specific input validation before one execution, and candidate
  failure classification is restored row-by-row to the accepted C1--C17
  matrix. In particular, C1 and C16 permit no candidate-derived
  authenticated-state conflict.
- The next independent pass found two High contract faults and both are
  repaired in this candidate. Seal no longer accepts the pre-signed or
  proof-complete wrapper that it must create: every row derives its canonical
  semantic core from the owned predecessor, accepts only a mechanically proven
  operation-specific unsigned residual template, and generates/signs/wraps
  exactly once; open accepts only its authenticated candidate. In addition,
  `local_stage_provenance` and the internal completed owner now commit and
  retain each exact produced/authenticated wrapper or reviewed lossless
  projection, canonical core, proof-terminal digest, complete typed result,
  predecessor, role and collision facts. Mutation gates reject randomized
  wrapper/core/proof-terminal recombination even when ordinary result digests
  are unchanged.
- The following review found one remaining High role/origin cluster. The prior
  candidate incorrectly mapped responder to P1 and initiator to P0, claimed
  both contributions were reply-complete peer-shared facts, and did not freeze
  how the initiator's missing contribution identifiers were created. The hash
  above supersedes it with four exact reply-complete nominal types spanning
  local P0/P1 and reply-seal/reply-open origin. Peer-shared ownership now stops
  at genuinely common authenticated facts plus the responder's exact C2
  construction. Bundle 6B's reply-open-generated initiator control keypairs
  are retained without redraw; only the missing initiator contribution ID,
  nonce and direction-context ID are generated once inside its applicable
  step-0/step-1 local contribution seal and atomically absorbed. The four-row
  matrix separately freezes responder-origin reuse and initiator-origin
  generation/open behavior under both role orderings.
- The candidate changes no product/wire/custody/retry/freeze semantics and
  creates no owner gate. Fresh independent exact-byte ABI/security review is
  required before any Rust implementation resumes. Manifest/header/export/Dart
  work remains locked; abandon and retirement remain
  `DEFERRED_M8_025_AUTHORITY`.
- Fresh independent exact-byte review accepted the final role/origin repair at
  SHA-384
  `5c3b9e739ca757fbfe83239d70694da2b11c70226f967b0dc1c0b93e16b78e5c8f4556e66ce54c9c9a7b2563ddf6db1f`
  with no High, Medium, or Low finding. The revised core-only Slice 1 is now
  unlocked. ABI manifest/header/prototype/export/Dart work, state-format
  changes, app/runtime integration, packaging/release work, and abandon/retire
  remain locked.

## 2026-09-04 Bundle 7 unsigned semantic-template census candidate

- The docs-only mechanical census is recorded in
  `project/handoffs/m8-023-bundle7-unsigned-semantic-template-ledger-2026-09-04.md`
  at candidate SHA-384
  `389fba6f5b204cc0cd164692b0e0029077e6a7eba1cb606935e142723de2179469c7c4ea2010b7e30f59971036170847`
  against frozen checkpoint `26c83d0` and accepted authority addendum
  `5c3b9e73…ddf6db1f`.
- Every canonical field in all 24 chronological bootstrap-control seal rows,
  both local-finalization branches, invitation/reply context, both challenge
  directions, established seal and lifecycle disposition is assigned exactly
  one source: predecessor stage, one-operation native generation, or an
  existing M8-025-owned residual.
- The candidate permits exactly fourteen operation-specific unsigned template
  types: two heads, two manifests, eight activation rows and two finalization
  branches. Their exact caps are
  `80, 48, 48, 48, 40, 32, 32, 32, 40, 32, 32, 32, 48, 48` bytes. They contain
  only the existing relationship/head/epoch/workflow/finalization residuals;
  no generated ID/nonce/key, proof, signature, wrapper, digest, role/family
  tag, state, phase or predecessor field is allowed.
- The census resolves two accepted-addendum shorthand gaps without changing
  semantics. The first head must carry the M8-025-owned relationship ID because
  no predecessor owns it and Bundle 6B never generates it. Each activation row
  must carry its own existing M8-025 workflow ID because the canonical source
  parses distinct row IDs while native generates only the final content nonce.
- Contributions, confirmations, pin ACKs, possession responses, readiness,
  challenges, established seal and every open have no unsigned semantic
  template. Existing invitation/reply/established intent and challenge-expiry
  slots remain individually named accepted inputs rather than a new template.
- No owner gate is present. Fresh independent exact-byte ABI/security review
  is required. Until `ACCEPT`, the appendix is not implementation authority;
  Rust, ABI manifest/header/prototype/export, Dart, app/runtime, platform,
  packaging/release, and deferred abandon/retire work remain unchanged.
- Fresh independent exact-byte source and contract review accepted the appendix
  at SHA-384
  `389fba6f5b204cc0cd164692b0e0029077e6a7eba1cb606935e142723de2179469c7c4ea2010b7e30f59971036170847`
  with no High, Medium, or Low finding. The revised core-only Slice 1 may resume
  using exactly these fourteen private templates. ABI manifest/header/
  prototype/export, Dart, app/runtime, platform, packaging/release, and
  deferred abandon/retire work remain locked.

## 2026-09-04 Bundle 7 unsigned-template provenance repair candidate

- The first core implementation review stopped fail-closed on an impossible
  reading of the accepted template ledger: untagged template bytes cannot prove
  whether an identical value was externally intended for another row,
  direction, or future uncommitted operation.
- The bounded docs-only repair supersedes only that provenance assertion at
  candidate SHA-384
  `e59f0c73f61dc6fc62d79ba7af142479e7043b13727c2836a81a507ba61b1175a0bee663101750ef8285b3290a3c6bb5`
  against exact input checkpoint `4f4b675`. The exact invoked symbol and its
  operation-specific nominal Rust parser assign row/direction meaning. Native
  rejects only contradictions provable under the target row: wrong length,
  zero nominal ID, malformed interval, wrong stage/direction, mismatch with
  stage-owned facts, or reuse/collision with current or prior IDs retained by
  the accepted Bundle 6B rules.
- Byte-identical bytes that completely satisfy the target row are that row's
  input for the invocation; native claims no knowledge of their external
  origin. If M8-025 supplies a future-intended value before that future row is
  committed, the current successful row owns it and M8-025 must not reuse it
  later. The later operation rejects reuse whenever the accepted stage or
  collision facts retain the earlier ID.
- No template byte, length, cap, presence rule, product/wire behavior, custody,
  retry/freeze disposition, or release boundary changes. No domain/row/
  direction tag, reserved byte, generic parser/slot/enum/registry/dispatcher,
  ABI, Dart, app, platform, lifecycle implementation, or ordinary-runtime
  surface is introduced.
- Fresh independent exact-byte ABI/security review is required. Until
  `ACCEPT`, the revised core-only Slice 1 remains paused and all manifest/
  header/prototype/export/Dart work remains locked. Abandon and retirement
  remain `DEFERRED_M8_025_AUTHORITY`.
- Fresh independent exact-byte review accepted this provenance repair at
  SHA-384
  `e59f0c73f61dc6fc62d79ba7af142479e7043b13727c2836a81a507ba61b1175a0bee663101750ef8285b3290a3c6bb5`
  with no High, Medium, or Low finding. Revised core-only Slice 1 may resume;
  ABI manifest/header/prototype/export, Dart, app/runtime, platform,
  packaging/release, and deferred abandon/retire work remain locked.


## 2026-09-06 restored-worktree core-only resumption

- The owner authorized continuation within the approved scope. The manager
  coordinated complex ownership and security work with independent implementation
  and review. The same acceptance requirements applied to bounded mechanical work.
- The recovery checkout, at `639342ceb5ade0b386575a5de11938454133a69c`,
  retained the three modified core source files and the unrelated local state.
- The saved operation-level receive-manifest interval regression candidate
  matches its retained source hashes. Parent fmt, locked/offline all-target
  check/test compilation and exact named regression pass (1 test, ~6.5 seconds).
  Independent bounded source acceptance is being finalized; remaining ownership,
  challenge naming/domain, classification and meaningful matrix coverage work
  is not accepted by these focused gates.
- The separate model benchmark is complete. Its candidates are isolated
  experiments, not product patches; neither incomplete Task C candidate is
  promoted into this worktree. Benchmark findings inform decomposition only.
- Scope remains revised core-only Slice 1 under the accepted September 4
  contracts. In-memory owner/consumer refactoring and legacy equivalence are
  permitted; serialized authority layout/parser work belongs to later revised
  steps and is not invented here. ABI manifest/header/prototypes/exports/Dart,
  state format, app/runtime/platform/release and deferred abandon/retire remain
  locked. No phone or Windows action is part of this current repair phase.

- Parent subsequently reconciled independent reviewer `ACCEPT` with exact-source
  gates for the interval repair. Its prior operation-regression finding is
  handled; no in-scope findings remain. The test-only ledger skips the ordinary
  32-entry qualification-manifest pre-read; the worker's attribution to a
  1,174-row/78-MB scan is superseded by this documentation correction.
  Core-wide ownership/naming/classification/mutation findings remain pending.


## 2026-09-07 core ownership continuation

- The mechanical four challenge-adapter names, local transition domains and
  callsites now match the accepted `record_*` contract exactly. Parent isolated
  the delta from preserved pre-change bytes: no raw challenge commitment domain
  or behavioral code changed. Parent exact source inventory passes; worker
  formatting, all-target check/no-run, retained nominal challenge and receipt
  regressions pass. The naming finding is handled; no in-scope finding remains.
- Coherent invitation/reply plus chronological ownership/projection closure is
  now assigned to an implementation worker. It must close underlying local ownership,
  all sealed construction/completion boundaries and dependent consumer projections
  together; an intermediate field move retaining separately supplied owner facts
  cannot be accepted. No benchmark correction/time cap applies to live repair.
- A separate independent reviewer read-only inventory maps C1-C17 and fourteen unsigned
  template families against an exact frozen pre-refactor source copy. It does
  not edit or accept the changing implementation. Independent source review and
  exact-source gates follow the ownership worker before further acceptance.
- All prior ABI/state/app/platform/release/deferred-lifecycle locks remain.

## 2026-09-07 morning ownership acceptance phase

- Overnight ownership candidate is complete but not independently accepted.
  Parent verified all three exact source SHA-384 values against its durable
  report and froze them for fresh independent reviewer security/source review.
- Parent reran 12 focused tests successfully: six Bundle7 ownership/source/
  collision tests, four-operation roundtrip, named manifest interval regression,
  and four retained staged challenge/finalization tests. Fmt, locked/offline
  workspace all-target check and test compilation, and diff checks pass.
  These are focused in-memory gates, not whole-Slice1 or platform closure.
- Coverage inventory and separate C17 design are consumed. The preexisting
  established-message conflict-before-HPKE defect persists and is queued for
  bounded repair by an implementation worker after ownership acceptance. Wider authentication,
  nominal-parser and in-memory stage/retry matrices remain pending.
- No owner decision is needed for this continuation. All existing ABI,
  serialized state, app/runtime, platform, release and lifecycle locks remain.

## 2026-09-07 ownership accepted; C17 repair active

- Parent consumes independent reviewer ACCEPT for the exact three-file ownership
  candidate with 12 passing focused tests and static gates. Original bounded
  ownership findings are handled; none pending/rejected. Complete broader
  mutation/four-origin/parser/in-memory retry coverage remains pending.
- Current source hashes still match the accepted frozen manifest. A fresh
  implementation worker now owns the receive-established C17 repair: require
  successful signature and HPKE authentication before candidate conflicts,
  paired named-facade regressions and independent review before acceptance.
- No whole-Slice1 acceptance or expansion of ABI/state/app/platform/release
  or deferred lifecycle authority. No owner input is required.

## 2026-09-07 C17 accepted; independent rehydration finding pending

- C17 bounded reorder independently ACCEPT; parent50case actual signature/HPKE
  facade matrix and four existing tests pass, with fmt/check/diff and unchanged
  final source hashes. Premature conflict and missing paired evidence handled.
- Independent Medium P1 remains: four real public-key provider validations in
  relationship/progress/finalization rehydration violate provider-free/local
  structural ordering requirements. Narrow preservation-of-validation repair
  and named-facade regressions needed; no corrupt-public-source bypass shown.
- Broader matrices remain pending. Owner asked diagnose stalled completion;
  candidate source is preserved during that infrastructure investigation.
  No fullSlice1/ABI/state/app/platform/release/lifecycle expansion or acceptance.

## 2026-09-07 attached continuation while runtime activation is deferred

- Completion-wake defect diagnosed and exact runtime revision2 independently reviewed; owner approved activation but is away. No runtime files/lifecycle changes performed. This infrastructure action is deferred, not an outstanding approval request.
- Core work continues with native agents and an active parent turn, avoiding dependence on yielded completion. Exact accepted C17 source hashes reverified.
- An independent reviewer in a separate checkout is preparing the narrow P1 provider-free rehydration implementation brief. Parent reconciliation, bounded implementation, independent review and exact-source gates follow; broader matrices remain pending.
- No new product/protocol/storage/ABI/platform authority is implied.

## 2026-09-07 P1 accepted; nominal-parser N1 ready

- P1 provider-free rehydration independently ACCEPT, no in-scope findings. Parent4new tests, fmt/diff and unchanged hashes pass; worker15focused tests include50C17cases and9retained controls plus workspace check/no-run. Required key admission/operation validation retained.
- All earlier bounded repairs remain accepted. Next N1 tests-only slice: all14direct nominal parsers and4early head/manifest facade matrices. Ten later facade matrices and wider authentication/provenance/retry evidence remain pending.
- Exact snapshot/evidence are linked in private manager evidence. No wholeSlice1/ABI/storage/app/platform/release/lifecycle acceptance. Runtime completion repair remains approved but externally deferred while owner away.

## 2026-09-07 N1 accepted; N2a ready

- N1 all14directparser matrices +4early seal-facade matrices(31probes) independently ACCEPT; parent18tests/static/exacthash gates pass. Worker retainedinterval/rows0..15/workspacecheck pass. Production unchanged; two test-oracle mistakes handled.
- Next N2a eightactivation named-seal matrices, then N2b twofinalization matrices. Broader C1-C16/provenance/stage/retry evidence remains pending; C1/C2 read-onlybrief records realownerhandoff gaps and ordering/instrumentation caveats without declaring a production defect.
- Existing core-only and ABI/storage/platform/runtime/release/deferredlifecycle locks remain.

### 2026-09-07 — N2a accepted; N2b launched

The bounded tests-only activation matrix is accepted at B SHA-384 `ec860ad42ed58be1977a735e397860b3b545af4586439a5bfc0b2aab2182aa0f8d08ac9250a22abbafbc992b4c2e3177`. Independent source review found no pending issues; all eight worker matrices (72 fresh fixtures/73 target seal calls), prescribed regressions and static gates passed. Parent independently reran both proposal matrices with source hashes unchanged; no claim that parent repeated every fixture. See private manager evidence. N2b finalization tests actually launched with an attached implementation worker in a separate private checkout; no production expansion. All existing ABI/storage/platform/release locks remain.

### 2026-09-07 — N2b accepted; C1/C2-A launched

N2b is accepted against the exact manifest retained in private manager evidence. 24 worker calls, retained/P1/static gates, independent source ACCEPT and parent six-positive-call rerun pass with hashes unchanged. No findings pending; no shared-ID peer-open claim. C1/C2-A now actually launched with an attached implementation worker, tests-only invitation/reply real emitted-owner handoff and local-fault gate coverage. No production/ABI/storage/platform scope expansion.

### 2026-09-07 — C1/C2-A accepted; candidate chain phase launched

C1/C2-A revision2 accepted with independent source re-review and parent exact3-test rerun. Both-role real four-operation handoffs and42negative calls pass; missing independent capability-binding probe was added in a bounded tests-only correction, now handled. Full24Itests and static gates pass. See private manager evidence. C1/C2-B actually launched with an attached implementation worker for candidate authentication-stage/complete-chain tests and exact cfg(test) observations; no product behavior/API or deferred scope expansion.

### 2026-09-09 — explicit resume and bounded C1/C2-B completion

Owner resumed sigRelay after native completion-binding repair. Reconciled accepted A source and preserved unfinished B snapshot in private manager evidence. Independent checkpoint audit recommends bounded test-harness completion, not a product change; parent build failed E0282 before tests. No earlier accepted findings are reopened.

An interruption delayed the audit handoff. Work resumed with the invitation/reply B harness, approved test-only observations and their gates. C3 still depended on B acceptance and the scope remained core-only, with ABI, storage, platform, lifecycle and release work deferred.

### 2026-09-09 — C1/C2-B accepted

Recovered B candidate-chain extension is independently ACCEPT with no pending findings. Ninety named opens establish80unauthenticated rejections,6complete-chain conflicts and4completions across both responder roles; A3/fullI28/static gates pass. Parent separately reran28Itests, exact3hashes unchanged. Recovery only added the explicit Vec option type; no product change. Workspace acceptance and final manifest record exact source. C3 contribution admissions are now ready under existing core-only authorization. WholeSlice1 and all later ABI/storage/app/platform/release restrictions remain.

### 2026-09-09 — C3 contribution admissions accepted

C3 is independently ACCEPT with no pending findings on the exact final manifest in private manager evidence. All four genuine emitted-owner admissions pass five test groups with 98 target calls (76 unauthenticated, 16 authenticated conflicts, 6 completed), plus actual prerequisite transitions. Independent final-source A/B regressions and static gates pass. Parent full invitation/reply 28-test regression passes with all three hashes unchanged; see `auth-c3-parent-acceptance-20260909.md`. Production code remains unchanged by C3.

Next C4/C5 read-only charter is actually assigned to an independent worker in a separate checkout; implementation follows parent design reconciliation, not yet launched. Broader Slice1 matrices remain pending. No whole-Slice1, ABI/storage/app/platform/runtime/release or deferred lifecycle scope expansion. The separate pending-input ownership completion fault remains unresolved; no new watchdog enabled.

C4/C5 charter is parent-reconciled against the accepted C3 snapshot and current normative family rows. Actual B-cfg(test)-only implementation assigned to an independent worker in a separate checkout; independent frozen-source oracle review assigned to an independent worker in a separate checkout. No C4/C5 acceptance yet. Opens must preserve pre-HPKE carrier-ID rejection versus post-two-proof signed-content-nonce conflict, and positives must compare against the actual authenticated candidate. Parent collection remains attached.

### 2026-09-09 — C4/C5 accepted; C6/C7 oracle preparation

C4/C5 is independently ACCEPT on exact final manifest with 248 target calls across all four named methods and both responder arrangements (176 unauthenticated,56 authenticated conflicts,16 completed). Independent ten-test execution includes accepted C3 regression; worker19tests/static gates and parent full incremental source/hash/diff gates pass. No pending findings; all four design safeguards and first-matrix pre-format detail handled. See private manager evidence. B changes test-only; I/R/production/provider/random unchanged.

Next C6/C7 charter is prepared against accepted snapshot; independent oracle review actually assigned to an independent worker in a separate checkout. No C6/C7 implementation yet. Credit existing named C7 interval coverage without repeating its matrix. All wider Slice1/ABI/storage/app/platform/runtime/release/deferred-lifecycle boundaries remain.

C6/C7 charter and independent oracle READY reconciled against accepted C4/C5 snapshot and normative source; no owner choice or pending design findings. Actual B-cfg(test)-only implementation assigned to an independent worker in a separate checkout. Preserve actual generated key/state provenance and exact directional proof-control authority, row-dependent secret inventory, row6 learned relationship, later retained bindings and C7 interval credit. First positives before negatives; independent final-source review remains required. No new runtime/watchdog activation.

### 2026-09-09 — C6/C7 accepted; C16/C8 ready

C6/C7 tests-only receiver evidence independently ACCEPT at final B b35c6d…e4c52. Worker380targets/26executions(25distinct), independent selected188targets/two positives/interval/key controls and static gates pass. Parent reconciled exact source/report/pins/scope; no findings pending. See private manager evidence. No wholeSlice1 or deferred scope claim.

C16/C8 challenge→response charter and independent oracle review are reconciled; challenges are Q13/Q14, responses control rows10/11. Existing typed real row9 handoff and narrow count-only cfg(test) actual-HPKE-success observation are authorized in the next bounded worker assignment. No new owner gate, runtime change or watchdog activation. Parent remains attached.

### 2026-09-10 — C16/C8 accepted; readiness diagnostic next

Bounded challenge/response evidence independently ACCEPT at final B679711…ccbff0/I da27/R124da2. Worker344unique targets and required regressions/static pass; independent exact-v2 selected178targets, positive/lowercollision/retained/static pass. Parent reconciled complete reports, exact scope/pins/receipts; eight additive positive sender/deadline assertions handled. v1 preserved-negative credit and intentionally superseded uncredited run are explicit, not an all-final-byte claim. See private manager evidence. No pending C16/C8 findings.

C9/C10 independent frozen-source review identifies unsupported inner readiness variant reaching conflict despite permanent-U contract; opposite known readiness role is separately implicated. Pending executed diagnosis, not repaired. Next bounded B-test-only diagnostic uses actual accepted response owners; no product correction until parent reconciles exact failure evidence. Broader Slice1 and all ABI/storage/app/runtime/platform/release/lifecycle locks remain. Parent attached, no watchdog/heartbeat activation.

### 2026-09-10 — readiness defect reproduced; bounded repair in verification

C9/C10 diagnostic evidence independently ACCEPT_DIAGNOSTIC: actual named row12/14 opens collect14targets with four status and six verification-stage mismatches. Unsupported variant and separate opposite-role signed candidates incorrectly reached authenticated conflict; canonical-selector signed predecessor conflicts remained correct. Baseline source and failing receipts retained in private manager evidence; no oracle weakening.

Parent explicitly assigned the reviewed readiness-only eligibility guard after terminal/before proof. Intermediate B70ef45…680086 differs by exactly12production lines, all tests unchanged; independent source review clear. Both original failing diagnostics now pass37.04/43.39s plus all-four-method/both-arrangement positive13.30s. Full C9/C10 matrix is being expanded; no final repair/family acceptance yet. I/R/provider/random and all deferred boundaries unchanged. Conditional activation charter preparation is read-only; its separate placeholder-ID suspicion remains unconfirmed and unmodified. Parent remains attached; no watchdog activation or new unattended-delivery claim.

### 2026-09-10 — C9/C10 readiness accepted; activation diagnostic ready

Readiness eligibility defect reproduced through actual named receivers, then corrected by the independently reviewed12-line production-core guard after terminal/before proof. Original failing diagnostic assertions pass unchanged; genuine signed-predecessor conflicts remain C. Full selected receiver matrices pass648targets472U/160C/16Completed; independent earliest/latest matrices pass324targets236U/80C/8Completed plus positives/retained/static/postpins. Parent verified exact source/review/report/receipt evidence. Documentary wording correction is handled; no scoped findings pending. Workspace auth-c9-c10-parent-acceptance-20260910.md records exact B6665ac/I da27/R124da2 and all artifact pins.

Coverage does not include a direct mutation of payload direction218..220; role-selector and wrong-control cases are distinct. No wholeSlice1, ABI/storage/app/platform/runtime/release/lifecycle expansion. All test/build processes ended before next source assignment.

Next C11–C14 charter and independent review are reconciled, conditional prerequisite now satisfied. A legal earlier activation ID[1;32] may collide with the current internal open-authority placeholder; source-suspected only. Next bounded task is actual Valid row15 state/owner handoff and named row16→17 diagnostic plus normal control. Never pre-call/unwrap the suspect receiver builder in fixture setup; do not weaken Completed expectation or implement a speculative repair. Parent attached; no new watchdog/heartbeat activation.


### 2026-09-10 — Activation-ID diagnostic accepted; bounded repair assigned

Reviewed prior core work was checkpointed locally at5f75daea8de473a64cc2e1f3223127c82c8e6182, no push. The C11–C14 diagnostic adds only B cfg(test), frozen SHA384f2514293…70a75ae; I/R/provider/random unchanged. Actual canonical row15 states/owners are moved, with FreshNonce remaining terminal. Both worker and independent16-open activation positives pass.

Both independently rebuilt legal row16ID1 lineages complete row16 but reject a genuine fresh row17 armed candidate with C/0HPKE/0Verify, while non1 controls Complete1/1. All4targetlineages collected before final exit101; failure oracle is unchanged. Worker29.98s/independent29.84s harness; no diagnostic harness findings pending. See workspace auth-c11-c14-diagnostic-parent-acceptance-20260910.md and exact frozen receipts. This accepts the evidence, not the defective product or full admission matrix.

Parent launched the bounded B-only four-family private predecessor-prefix extraction repair under independently reviewed design. Keep real-ID seal validation, prerequisites, exact core bytes and postproof receiver census/collision/proof/lifecycle checks. Preserve frozen failures and rerun unchanged diagnostics; carry legitimate ID1 through both complete activation lanes and retain the eight N2a seal/byte controls. No alternative sentinel or new ID rule. C15 related source pattern remains separately unconfirmed/excluded. Independent repair review and first16–19/second20–23 authenticating receiver matrices follow; broader Slice1 and all ABI/storage/app/platform/runtime/release/deferred-lifecycle boundaries remain locked. Parent attached; no new watchdog or heartbeat.


### 2026-09-10 — Bounded activation prefix repair accepted

Parent and independent acceptance of frozen B742357db…83672f76: legal retained ID1 no longer blocks the next valid activation message. Four private predecessor-prefix helpers replace dummy-ID admission in activation open construction; actual seal-ID checks, prerequisite order, exact bytes, census, postproof candidate admission and lifecycle remain intact. Delta from diagnostic+66/-28production,+20/-2tests, I/R/provider/random unchanged. No findings pending in the bounded repair.

All14worker tests/3statics pass, including unchanged diagnostic8opens, canonical16opens, actualID1history16opens, eightN2asealmethods72fixtureiterations/exactretainedbytes, readinesscompatibility and retainedchronology. Independent6tests/3statics pass: originaldiagnostic/fullID1history and fourchanged-familyN2afilters35iterations. No timeouts or sourcecorrection. Original failingdiagnostic f2514293 and receipts remain immutable. Workspace parent acceptance: auth-c11-c14-repair-parent-acceptance-20260910.md; exact worker/independent manifests distinguish counts, timings and evidence limits.

First-lane rows16–19 receiver-matrix charter and independent review are reconciled and ready for a separate actual worker assignment. This bounded fix does not close C11–C14receivers, C15 or wholeSlice1. Related C15 sourcepattern remains excluded/pendingnameddiagnostic. All ABI/storage/app/platform/runtime/release/deferredlifecycle locks persist; no push or runtimeaction, parentattached.

Actual continuation: localrepaircheckpoint2e8086690a798de656246d1838b4b56d76687651 verified, then nativeworker followup launched firstlane rows16–19 Bcfg(test)-only matrices under reviewedcharter. Actualpositive/representativebranch gates and caseinventory precede fullsequentialmethod gates; independent acceptancepending. Production742357db remains frozen. Source-only conditionalC15diagnostic planning is separate, not a C15implementation or launch.


### First activation-lane worker gates complete; independent execution pending — 2026-09-10

Frozen B SHA-384 `7c848c40…06b4` adds exactly 1,433 cfg(test) lines and preserves every prior source byte. I/R/provider/random remain unchanged; HEAD remains local `2e8086690a798de656246d1838b4b56d76687651`. Parent and independent full source reviews are clear, with no findings.

Worker executed all 558 target admissions across rows16–19 and both responder arrangements: 364 RejectedUnauthenticated, 166 AuthenticatedStateConflict, 28 Completed; work totals 240 early, 102 HPKE-only, 216 HPKE then Verify. All expected statuses, work and publication assertions passed. Proposal/armed/commit/ACK harness times were 981.60/1030.92/1208.18/1243.98 seconds, each below its enforced 2400-second ceiling with exit0 and ended process groups. The 14 positive and 19 representative preflight targets are separate execution credit. Original ID1 diagnostic, canonical and full ID1 histories, retained chronology and formatting/all-target locked-offline check/diff gates pass.

Worker process handoff at03:42:44 UTC was independently checked by parent before actual reviewer launch. Independent row16/row19 matrices and all-family representative controls are running sequentially; final report reconciliation and acceptance remain pending. No source change during verification, no push, no broader Slice1 claim.

Second-lane rows20–23 charter and independent review are prepared with 604 planned cases, reversed trusted controls and real cross-lane history. Parent incorporated precise row19/current-versus-ancestor and row15 ancestry guidance. This is not implementation launch; first-lane acceptance and fresh helper freeze are prerequisites. C15 diagnostic planning remains conditional and unexecuted. All ABI/storage/app/runtime/release/deferred-lifecycle locks persist; parent remains attached.


### First activation-lane receiver matrices accepted — 2026-09-10

Independent final review and parent reconciliation accept rows16–19 at B`7c848c40…06b4`, with no scoped findings pending. All558worker matrix targets and selected278independent matrix targets plus19representative controls pass. Independent proposal/ACK harness times983.69/1238.30s; representative150.53s, all exit0/no timeout; three statics and exact source/artifact pins pass. Parent independently verified all1433additive test lines preserve prior source bytes and no verifier/compiler remains after04:24:50UTC handoff. No product or shared-helper change in this phase.

Full evidence and explicit coverage limits: workspace `auth-c11-c14-first-lane-parent-acceptance-20260910.md`. First-lane acceptance does not close second-lane/C15/four-origin/retry or wholeSlice1. The reviewed second-lane charter's prerequisite is now satisfied; separate actual assignment follows the local checkpoint. All API/ABI/storage/app/runtime/release/deferred-lifecycle locks persist; no push and parent remains attached.

Actual continuation: first-lane checkpoint `dd353a7408b78f99e68701201e69b5ba00fb608c` verified locally, no push. Then actual native worker followup launched second-lane rows20–23 B cfg(test)-only matrices under the reviewed charter and parent ancestry addendum. Source remains production-frozen; planned604 targets are not executed results. Independent gates follow construction/preflight/freeze/full worker gates. C15 remains separately conditional, not launched.


### 2026-09-10 — second activation-lane receiver acceptance

Parent and independent review ACCEPT rows20–23 at B`bd4dfc11`:604unique worker targets(384U/192C/28Completed), work256early/112HPKE-only/236HPKE+Verify. Seven final tests and3statics pass. Independent14positive+20P1representative subset observations and3statics pass; no638unique or fullindependent604claim. Complete source review clear, allfindingshandled. Exactly1614additive testlines preserve prior source, helpers and production. Initialzero-test compileerror corrected beforefreeze and separatelyretained; no post-freeze failure/timeout. Exact source/artifact pins and sequential all-process handoffs verified.

Evidence: workspace `auth-c11-c14-second-lane-parent-acceptance-20260910.md`, sealedworkerreport/manifest and independentreview/rawreceipts. BroaderSlice1/C15/four-origin/retry/rehydration remainpending; no ABI/storage/app/runtime/release/deferred-lifecycle change or push. Localcoherentcheckpoint then reviewedfour-lineage/eight-open C15diagnostic; source-supported dummyIDhypothesis remainsunexecuted, not permissionfor speculativefix.


### 2026-09-10 — bounded C15 finalization prefix repair accepted

Actual four-lineage/eight-open diagnostic reproduced four legal-ID1 conflicts at zero provider work while matched controls passed. Original exit101 evidence remains frozen. Independently reviewed private650-byte prefix removes discarded dummy-ID admission at exactly two peer-open boundaries; actual seal-ID/interval and exact730-byte layout guards, postproof semantics/replay, barrier and publication remain unchanged. Frozen B SHA384`e5e2ab06…f8dd5d9`; I/R/provider/random unchanged.

Nine worker filters and three final statics pass. Independent unchanged diagnostic has8Completed/H1/V2 and local-seal filters have24cases=8U/10C/6Completed. The sealed worker manifest's18conflicts label is corrected as18negatives in a separate immutable-evidence sidecar; finding handled, no source/oracle defect. Worker-only40pure-prefix calls are not lifecycle coverage. All process handoffs/pins verified, no timeouts or retries. Parent acceptance: workspace auth-c15-prefix-repair-parent-acceptance-20260910.md.

C15-negative partitions A84/B208/C272 remain proposed/unexecuted; independent inventory review requires a genuinely different completed relationship donor for C06 and exact template/sub-boundary observer interfaces. Begin bounded A after checkpoint. Full C15/four-origin/rehydration/Slice1 remains pending. All ABI/storage/app/runtime/release/deferred-lifecycle locks persist; parent attached, no push.


### 2026-09-10 — C15 local/selection A84 accepted

Frozen B285073cd…22e1 changes only tests (+560/−1 lines). The actual pre-open owning tuple preserves the original setup and complete success assertions. Production, I/R/provider/random remain unchanged. All 84 unique worker cases passed (80 authenticated conflicts and four unauthenticated rejections), with zero provider work and no returned successor. The 16 representative controls and eight original successes are separate observations. Independent verification passed 58 negative repetitions (54C/4U) and eight Completed/H1V2 successes. All source and receipt findings are handled.

Four worker test commands, compilation, three static checks and three independent test commands passed; no failed compilation, retry or timeout. Exact pins and ended process groups were verified. Evidence and coverage limits: workspace `auth-c15-negative-a-parent-acceptance-20260910.md`.

The existing S01 test-only constructor is permitted solely for a one-bit-corrupted copy of actual selection metadata; genuine owner roots, seals and unselected fields remain fixed. L02/L04/S13 use actual donor facts and verify the required inequality. No owner cloning, resealing, receipt factory or artificial publication model was introduced.

Next: the reviewed B208 carrier/HPKE/proof cases after the local checkpoint. Full208 execution is mandatory, with eight success +16 representative preservation checks and a precise128-observation independent subset. C06's later donor-planning issue is resolved using the actual retained row23 relationship, but C272 execution remains pending. No ABI/storage/app/runtime/release expansion or push; parent remains attached.


### 2026-09-10 — C15 cryptographic rejection B208 accepted

Frozen B`ebe60d5f…0366` adds804 test-only lines. Removing that single insertion reproduces accepted A exactly; production, original helpers/diagnostic and I/R/provider/random are unchanged. All208 unique worker targets passed:192 unauthenticated rejections and16 deliberately injected InternalFailure outcomes, with H/V108 zero/zero,64 one/zero,24 one/one and12 one/two. Independent128 selected repetitions passed112U/16IF with work28/64/24/12; repetitions do not add unique coverage.

Eight original success flows and16 A preservation cases pass separately. All18 worker commands (including successful initial compile, preflight and statics) and eight independent commands pass, without source correction, failure, timeout or retry. Full source review, all53 worker artifact pins, raw key/status/ordered-work receipts and final26 process-group handoffs were verified. All findings handled; none pending. Evidence: workspace `auth-c15-negative-b-parent-acceptance-20260910.md`.

Wrong-control signatures retain the expected-slot relationship TBS; candidate preparation validates actual public keys, emitted plaintext and both original proofs. First injected fault consumption is proven at its exact boundary before the second arm; unexpected earlier failure would leave the second target missing rather than re-arm unknown residue. Early rejection has zero provider work; cryptographic paths permit only the reviewed existing-key derivations and required operations. No fake publication-slot or memory-erasure claim.

Next is reviewed C272 signed-semantic rejection and genuine edge-case success evidence. Its concrete shared-helper design requires diagnostic8, prefix40, A16 and B128 preservation, plus full272 and independent160 selected checks. Actual retained relationship/terminal donors require runtime equality/inequality assertions. C has not yet executed. Broader four-origin construction/rehydration and full Slice1 remain pending; all ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Parent attached, local checkpoint only, no push.


### 2026-09-10 — C15 signed-semantic C272 evidence accepted

Final B`3ea24ec8…63b7`,+1503/−368 across six reviewed test-only regions; all other accepted bytes reconstruct exactly. Production, I/R/provider/random unchanged. Full272 unique worker targets passed164C/96U/12Completed with ordered work32H1V0/32H1V1/208H1V2. Independent160 selected repetitions passed52C/96U/12Completed with work32/32/96; all12 independent success controls executed fresh final source. Repetitions do not add unique coverage.

Required original8success/prefix40/A16/B128 preservation and final statics passed. Parent parsed full raw key/status/work/publication receipts, verified107 worker manifest artifacts and111 independent artifact pins, five live sources/HEAD and ended47 process groups. All findings handled. Initial enum compile101 and donor precondition101 remain preserved/uncredited; corrected donor-before-setup ordering does not clear traces or alter target oracles. Twelve worker positives/eight diagnostic receipts retain explicit reviewed unchanged-path credit, distinct from final-source execution.

Real donor owner/history validity and relationship/all12 terminal inequalities are asserted before mutation. Both peer results precede aggregation; typed successes retain envelopes/receipts/provenance/root/established state,26-entry census and BC-only retirement. No owner cloning/resealing, artificial publication or memory-erasure claim. Evidence: workspace `auth-c15-negative-c-parent-acceptance-20260910.md`, exact worker/independent manifests and parent raw verification.

Next is the reviewed R1 construction/failure152 test-only assignment after local checkpoint/fresh source verification. Its interface review is reconciled, not executed evidence. R2a remains a conditional obligation map, not an executable target count. Broader four-origin/rehydration/R3/Slice1 remain pending; all ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Parent attached; no push.


### 2026-09-10 — R1 four-origin construction/failure evidence accepted

Final B`640e6eeb…960c0`/I`bc938849…43b82d9` adds860/3816 test-only lines, preserving all old lines/assertions and R/provider/random. Both worker and independent full152 unique-case sets passed:12Completed/74ProviderUnavailable/54InternalFailure/12AuthenticatedStateConflict. Exact keys, work prefixes, callbacks, provider/entropy/authentication traces and no-Completed failure outputs reconcile; independent repetitions add no unique coverage.

Required fullI34, original C3four and C15eight default-callback regressions and statics pass. Independent repeatsI34/C3 and explicitly credits unchanged worker C15/statics. Initial compile101 with zero tests is preserved; independently reviewed four-expression correction uses existing namespace projection and lossless integer comparison, with no oracle weakening. All findings handled. Parent verified worker/independent manifests, raw receipts, five source pins and62 ended process groups. Evidence: workspace `four-origin-r1-parent-acceptance-20260910.md`.

Actual C2-completed nominal owners move through their own chronological rows; alternate source cores come from separately completed valid donor graphs, with all unselected facts/root/seals fixed during malformed-target rejection. No owner clone/reseal/factory, secret getter, fake publication-slot or memory-erasure claim.

Next: fresh R2a typed fixture/interface and donor-positive preflight, then reviewed in-memory consistency coverage. R2a obligation map/domain overlays are planning, not executed targets; R2/R3/wholeSlice1 remain pending. ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Local checkpoint only, no push; parent attached.


### 2026-09-10 — R2a first positive prerequisite tranche accepted

Frozen B`026479b5…5c8c8a`/I`632aebbc…fbb582` introduces cfg(test)-only real reply-to-row5 fixtures and terminal retention. Twelve positive selectors pass and are independently repeated:18actual early lineages,252endpoint observations,504no-work guarded borrows,18PT/T/Bundle2 validations,4actual late peer opens and8terminal reborrows. Exact sparse-history, matching initial RS/IA, C2/row2 signing-diversity and terminal-publication predicates pass. Typed owners move through real named calls; no owner clone/reseal/factory or secret getter. Actual protocol payload stays Zeroizing/in-memory only.

Full affected-path preservation passes: fullR1, fullI34, originalC3/C4C5, originalC15eight-open diagnostic and both typedC15positives, then fmt/workspace-all-target/scoped diff/pins. Worker preservation64invocations/58distinct names; independent final15commands39tests includes all12positives/fullR1/both typedC15. Independent explicitly credits unchanged worker fullI/C3/C4C5/diagnostic/statics. Repeated R1/I/donor observations do not add unique coverage. All findings handled; all39worker/reviewer process groups ended and11source pins verified. Evidence: workspace `inmemory-r2a-first-positive-parent-acceptance-20260910.md`, exact worker/independent manifests and raw verification.

Original terminal assertion body and both-outcome chronology are preserved by retaining/drop wrappers. Signing inputs remain one-shot with exact named callback consumption and unchanged unarmed/R1 behavior. Earlier default compile failures and noncanonical scriptedP0 oracle setup failure are preserved/uncredited; valid actualP0 input refinement, endpoint transition literals and type fixes are reviewed. No alternate-stage failure. Retained diff alignment is B+2132/−8 versus Git+2245/−121 (both net+2124); I+666/−1; production and all other source pins unchanged.

This is prerequisite positive evidence, not discharge of174832conditional negative obligations. Next bounded CF3/4/5 six-signing-positive interface is independently reviewed, not yet implemented; other donor cohorts and selected-field/restoration matrices follow. R2b–e/R3/fullSlice1 remain pending. ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Local checkpoint only, no push; parent attached.


### 2026-09-10 — R2a CF3–5 signing-positive prerequisites accepted

B`3a4f8b79…ac5567`, cfg(test)+286/−46; other ten source pins unchanged. Six new paired filters complete12 real lineages/168 endpoint observations/336 guarded borrows/12 each PT/T/Bundle2. Actual row3 confirmation and row4/5 pin signing inputs reach their named seal operations; equal selected core/TBS/Ed/tags and unequal ML/wrapper/terminal/envelope are asserted with BootstrapInstance scope. No fabricated donor authority or product mutation.

Default pair/CF2 pair, fullR1 (25tests/152unique preserved cases) and fmt/workspace-all-target/scoped-diff pass. Independent five selected repetitions pass9lineages126observations252guards, carrying forward full source review and explicitly crediting unchanged worker preservation. Parent verified raw receipts/hashes/exact R1 traces and23 ended process groups. Historical v1 compile typing failure is preserved/uncredited; exact lossless correction handled. No pending findings. Workspace evidence: `inmemory-r2a-followon-positive-parent-acceptance-20260910.md`.

The48 canonical links remain prerequisite links, not negative discharge. Next is four actual CF0/1 contribution-proof positives with reviewed family-boundary and conditional-preservation refinements; other core/sparse cohorts, selected-field negatives and R2b–e/R3/Slice1 remain pending. ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Local checkpoint only, no push; parent attached.


### 2026-09-10 — R2a contribution-proof positives accepted

Frozen B`e066d22a…e65923`, cfg(test)+221/−22, other ten sourcepins unchanged. Four actual nominal initiator/responder contribution seal/open pairs pass8real lineages112endpoint observations224guarded borrows8eachPT/T/Bundle2. Exact ContributionPossession/BootstrapInstance, real controls, equalcore/TBS/Ed/tags and unequalML/wrapper/terminal/envelope assertions remain separate from later changed-core recipes. Actual source owners are never cloned/resealed/fabricated.

Defaultpair/originalC3/CF2–5eight/focusedinitiator24+26/fullR1/statics allpass. Independent nine selectors repeatallfournew,3compatibility and2focusedmatrices in51.087s; unchanged worker fullR1/statics explicitlycredited after exact rawreconciliation. C3case evidence is unchanged per-case assertions plus whole harnesspass, not50rawlogrecords; six retained cases preserveC/U/U andH1V2/H1V1/H1V0. Parent verified24worker receipts,9independent receipts,26independent artifacts,11pins and33endedgroups.

Source review caught CP-S1 beforecompile: extracted helper removed a caller projection binding. Corrected source restores the original unconditional acquisition/order and borrows the same publicprojection; onlypublic commitments copied. Originalv1 preserved and unexecuted; literal tailbyteequality did not establish dependency closure. All findings handled. Workspace evidence: `inmemory-r2a-contribution-proof-positive-parent-acceptance-20260910.md`.

88canonical links remain prerequisites, notselected-field negative discharge. Next changed-core84 donor interface is under independentdesign review; sparsecohorts/restoration/remainingR2/R3/Slice1 remain pending. ABI/storage/app/runtime/release/deferredlifecycle locks persist. Localcheckpoint only,no push; parentattached.


### 2026-09-10 — R2a changed-core prerequisites accepted

Final B`f1aa252c…46eb01`/I`1485e783…8aef5e`, combined cfg(test) B+1166/-14 (frozen diff alignment; Git aligns +1247/-95, both net +1152),I+249/-0; other nine source pins unchanged. Twelve real source fixtures cover initiator IDs, confirmation/pin nonces and actual changed-C2 responder IDs:24lineages/336observations/672guarded borrows/24eachPT/T/Bundle2. Each changed core/binding/proof is checked against its own actual chronological graph; same reserved instance ID is not treated as equal root. No owner clone/reseal/factory/getter or persisted payload.

Single combined worker verification passes32test commands/89harness executions/83distinct names, with six fullR1/I overlaps explicitly reconciled, plus three statics. FullR1 preserves156records/152unique target keys and exact statuses/work/traces; fullI34,16compatibility filters and originalC3/C4C5 pass. Independent ten selected positives pass18lineages/252observations/504guards/18eachlegacy, explicitly crediting reconciled worker broad suites/statics. Parent verified77worker/30independent artifacts,36worker/10independent raw receipts,11livepins and47ended groups.

RC-S1 private sibling access is corrected by a B-local assertion helper retaining all comparisons; RC-T1 optional-ID assertion preserves None/Some/all32bytes without a marker-trait change. Historical one v2 compile101/E0369/zero tests is retained; corrected v3 passes. Preparation/bookkeeping-only format/path assumptions were corrected separately, with no test credit. All findings handled. Workspace evidence: `inmemory-r2a-changed-core-parent-acceptance-20260910.md`.

84canonical links remain prerequisites, not selected-field negative discharge. Next bounded eight reply-negative adapter design is independently reviewed; its actual snapshots/swaps/restoration and malformed guards remain unimplemented. Remaining R2/R3/Slice1 and ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Local checkpoint only, no push; parent attached.


### 2026-09-10 — First eight reply selected-source negatives accepted

Final B`e48988f2…aaa4ab`/I`2a9c5f9f…b21358e`, solely additive cfg(test)414/233 lines; every prior byte and other nine source pins unchanged. Four actual reply histories use independently valid Default/C2Signing sources. Exact canonical keys o00188/o00216, o00755/o00783, o01322/o01350 and o01901/o01929, all randomized_source_fixed_results, select only the stored proof terminal or whole proof container. Both actual target/donor selected members swap; no detached projection, owner clone/reseal/factory or secret getter.

One compile and both restore-only preflights pass:48valid guards/8swap-backs/zero malformed calls. Worker main2 and independent main2 each pass8AuthenticatedStateConflict/48valid guards/8complete restorations, with zero measured provider/OS/seam/entropy work. Full public trees, unselected members, raw root/seal, stable owner identity, both companions and original proof allocations are preserved/restored. Independent repeats add no unique keys; container tests grant no descendant credit. Setup crypto remains outside no-work assertions.

Focused C2Signing P0/P1 compatibility passes4lineages/56observations/112guards/4eachPT/T/Bundle2; final formatting/scoped diff passes. No redundant fullR1/I/matrix or workspacealltarget rerun for byte-identical old/production code, and no new execution claim for skipped suites. Parent verified39source+14preflight+22selected+10independent artifacts,11rawcommand receipts, live11pins and11endedgroups. Source/independent reviews clear; all findings handled. Evidence-script and metadata lookup errors preserved separately, with no Rust gate failure or source correction. Workspace evidence: `inmemory-r2a-reply-negative-parent-acceptance-20260910.md`.

Next16 stored-root/seal change/zero proposal is advisory and requires parent/design review before implementation. Remaining reply/R2/R3/Slice1 coverage remains pending; ABI/storage/app/runtime/release/deferred-lifecycle locks persist. Local checkpoint only, no push; parent attached.


### 2026-09-10 — Stored reply provenance16 accepted

Sole365-line additive B cfg(test) change at d782c758; all prior bytes and other10 source pins unchanged. Actual stored-root/local-seal change/zero across four nominal reply histories yields16 exact AuthenticatedStateConflict cases. Worker and independent main pairs each pass40 valid guards/16 exact restorations and zero measured provider/OS/seam/entropy work. Complete target/peer public state, owner identity and actual saved typed root/rawseal restore; no owner clone/reseal or synthetic authority.

Compile/restoration preflight40valid/16restores/0malformed, accepted-eight compatibility8conflicts/48valid, formatting and scoped pins pass. Nine worker commands plus two independent main filters;0.638s independent command wall. Parent raw/manifest review confirms all11 pins and ended groups. Original test-runner wrong-path/sequencing error is preserved and handled; valid P0 retained once, corrected remaining runner reviewed, no Rust failure or rerun. Independent source/final reviews clear; no findings pending.

Workspace evidence: inmemory-r2a-reply-stored-provenance-parent-acceptance-20260910.md. Exact negative ledger now24 keys (8 proof-source+16 provenance), with no donor/omission/descendant or positive-prerequisite overcredit. Next40 public-fact change/zero design reviewed, implementation pending. Remaining R2/R3/Slice1 and locked ABI/storage/app/runtime/release/deferred-lifecycle scope unchanged. Local checkpoint only, no push.


### 2026-09-10 — Reply public-fact40 accepted

B c38bc18e/I d284fc58 add310/136 cfg(test) lines only; every old byte and other9 pins unchanged. Five actual raw48 reply digest/terminal fields, change/zero over four nominal histories, yield40 exact root-integrity AuthenticatedStateConflict cases. Worker and independent pairs each pass88valid guards/40original-array restores with zero measured provider/OS/seam/entropy work; full target/peer state, storedroot/seal and owner/reply/proof identity preserved. No clone/reseal or proof-stage overclaim.

Compile/restoration preflight88valid/40restore/0malformed and prior24 compatibility88valid/24conflict pass, as do formatting/scoped pins. Eleven workercommands/two independentfilters;0.871s independentcommandwall. Parent verified23source+14preflight+36worker+10independent artifacts and13endedgroups. Source/final reviews clear; all findings handled. Evidence-only list/bytes and map-schema errors preserved and corrected before execution, no Rustfailure/testretry or sourcechange.

Workspace evidence: inmemory-r2a-reply-public-facts-parent-acceptance-20260910.md. Exact reply negative ledger64, no donor/omission/descendant overcredit. Next36 local retained bootstrap-control tuple design reviewed, implementation pending; these predict earlier binding failure, not root/proof coverage. Remaining R2/R3/Slice1 and locked ABI/storage/app/runtime/release/deferredlifecycle unchanged. Local checkpoint only, no push.


### 2026-09-10 — Reply retained bootstrap-control tuple36 accepted

- Test-only B313/I273 additive source, independent source/selected review clear; all findings handled. No failures or retries, production and existing helpers unchanged.
- Restoration preflight:80 valid checks/36 exact restores/zero malformed calls. Main36 exact conflicts/80 valid/36 restores; focused accepted public40 compatibility40/88/40 separately. Formatting/scoped source checks pass.
- Independent new pair repeats36/80/36; no added key credit. All11 worker/reviewer process groups ended; live11+canonical pins unchanged.
- Accepted exact reply-negative keys64→100. Early local binding guarded rejection, not proof/HPKE or whole-R2/Slice1 closure. Same-occurrence dispositions remain unchanged; next directional-control48 design is advisory.
- Parent evidence: the acceptance receipt and tuple-36 evidence are retained as private manager evidence. Local checkpoint only; no push.


### 2026-09-13 — Reply directional-control48 accepted

- Additive cfg(test) B357/I315 only; all preexisting source bytes, other nine source pins and canonical.rs preserved. Independent source/final reviews clear; no findings pending.
- Single compile and restore-only pair passed104valid/48exact restorations/0malformed. New main48 and independent pair each passed104valid/48AuthenticatedStateConflict/48restorations, with zero measured provider/OS/seam/entropy work and full target/peer/public allocation identity preservation.
- Focused tuple36 compatibility80valid/36conflict/36restore and formatting/scoped byte preservation passed; no redundant full-suite or prior compile/preflight repeats. All11 gate process groups ended. Parent raw records and manifests verified.
- Exact accepted reply-negative coverage100→148, not additional credit for independent repetitions. Earlier local seal rejection is source-predicted, not proof/HPKE or full R2/R3/Slice1 closure.
- Preserved infrastructure-only failures (scheduled manager lacked native tools; reused worker followup relay failed before Stage B) caused no test replay/source correction. Fresh attached workers completed the gates.
- Parent evidence: private manager evidence with stage-a/b/c reports/manifests. Next60 occupied identifiers/nonce/state-ID design independently accepted; implementation follows fresh integration. ABI/storage/app/runtime/release/deferred-lifecycle locks remain. Local checkpoint only, no push.

### 2026-09-13 — R2a original occupied identifiers60 accepted

- Test-only original typed identifier/nonce and raw assigned-ID payload mutations preserve Some presence, collision graph/object identity and all target/peer state. All preexisting source bytes preserved; no product semantics changed.
- Source review accepted after formatting-only F1 was handled. Single compile/restoration preflight128valid/60restores/0malformed; new main pair and independent pair each128valid/60conflicts/60restores, exact same60 keys.
- Directional48 compatibility104/48/48, formatting and scoped preservation checks pass. All11 gate groups ended normally; no test failure/retry. Parent verified manifests, raw records and live source pins.
- Accepted exact reply-negative coverage148→208. Independent repetition adds no keys; source-predicted binding/seal rejection is not measured proof/HPKE/uniqueness coverage. FullR2/R3/Slice1 and downstream gates remain open.
- Evidence: the stage results and parent acceptance are retained as private manager evidence. Next original-census presence60 design accepted conditionally, implementation not yet started. No push.

### 2026-09-13 — R2a original occupied presence60 accepted

-60actual typed Some→None removals across four real reply histories reject with exact AuthenticatedStateConflict and no measured cryptographic/randomness work; original values restore and remain usable. Full target/peer state and scoped identity preserved.
-Source-only review clear; single compile/restoration preflight128valid/60restore/0malformed; main and independent newpairs each128valid/60conflict/60restore. Accepted IDs60compat128/60/60, formatting/scoped byte reversal pass. All11groups ended; no test failure/retry/sourcecorrection.
-Canonical callID+both change/omit aliases independently reconciled at source, preflight and main:60actual calls satisfy120explicit structural keys, not120calls. Ledger208→328unique accepted keys, no descendant/donor/repetition or instrumentedbranch/proof/HPKE/uniqueness credit.
-Existing bytes/production semantics unchanged. FullR2/R3/Slice1 and downstream ABI/storage/relay/app/lifecycle/release gates remain open. Evidence the stage results and parent acceptance are retained as private manager evidence. No push.

### 2026-09-13 — R2a original public-material80 accepted

- 80 test-only component corruptions across four real reply histories reject with exact AuthenticatedStateConflict and zero measured cryptographic/randomness work. Actual typed originals restore; Some, unselected key bytes, all target/peer state and scoped identities remain intact.
- Source review has no pending findings. One compile/restoration pair168valid/80restore/0malformed; main and independent pairs each168valid/80conflict/80restore. Presence60 compatibility128/60/60, formatting and scoped byte reversal pass. All11 groups ended, no test failure/retry/source correction.
- Accepted exact obligations328→408 (80 unique calls/keys, no repeat credit); adapter1696→1616. Source48binding/32seal prediction is not branch/proof/HPKE/uniqueness evidence. FullR2/R3/Slice1 and downstream gates remain open.
- B532/I322 additive test lines; existing bytes and production unchanged. Evidence: the stage results and parent acceptance are retained as private manager evidence. No push.

### 2026-09-13 — R2a retained reply-proof encoding312 accepted

- 312 test-only change/zero/omit cases cover the raw proof container and all25 encoded leaves across four real reply histories. Each corruption rejects with exact AuthenticatedStateConflict and no measured cryptographic/randomness work; actual saved bytes/original Box allocation restore and valid state remains usable.
- Real retained payload-suffix provenance, canonical positive reencoding, complete byte-delta comparisons and full target/peer/Some/member/identity/mirror/root/seal preservation pass. No production or existing source bytes changed; B800/I396 additive lines.
- Independent design/source review clear. One compile/restoration pair632valid/312restore/0malformed; main and independent pairs each632valid/312conflict/312restore. Selected-source8compat48/8/8, formatting and scoped preservation pass. All11 groups ended, no failure/retry/source correction; all findings handled.
- Exact accepted obligations408→720; adapter1616→1304. Independent repetition adds no keys; original donor dispositions including12 body-length keys remain unresolved. Source-predicted root rejection is not measured branch/proof/signature/HPKE/uniqueness evidence. FullR2/R3/Slice1 and downstream gates remain open.
- Evidence: the stage results and parent acceptance are retained as private manager evidence. Local checkpoint only; no push.

### 2026-09-13 — R2a retained invitation/reply envelope636 accepted

- 636 test-only change/zero/omit cases cover the actual retained invitation/reply envelope containers and encoded fields across four reachable reply histories:312 invitation/324 reply, one exact canonical key per call. Positive retained seal/open provenance, complete canonical public reencoding/digests and exact selected-byte deltas are checked; actual saved bytes/original Box restore with full target/peer state and allocation preservation.
- One compile/restoration pair1280valid/636restore/0malformed passed. Main and independent new pairs each1280valid/636AuthenticatedStateConflict/636restore, no measured provider/OS/seam/entropy work. Proof312 compatibility632/312/312 passed. Parent raw records and semantic independent comparison match.
- Two runner-preparation errors stopped before test commands; separate narrow corrections retained both original failures. Formatter subsequently found two extra blank lines; exact two-LF correction matched trusted output, preserved every Rust token and committed byte. Corrected formatter/scoped-static and independent pair passed. All12 actual command groups ended (includes failed formatter and its corrected confirmation); no Rust test failure/retry or compile/preflight/compat replay. All review findings handled.
- B2803/I781 additive test lines, no production semantics changes. Exact accepted obligations720→1356; adapter1304→668. Independent repetitions add no credit. Source-predicted invitation/reply rejection is not measured branch/proof/signature/HPKE/uniqueness coverage. Original donor/T/supplemental/fullR2/R3/Slice1/downstream dispositions remain open/unchanged.
- Evidence: private manager evidence, actual stage-a-v2/stage-b-v2 execution manifests, formatting correction and independent stage-c report. Local checkpoint only; no push.

### 2026-09-13 — R2a shared-invitation208 accepted

- 208 test-only typed-carrier corruptions across seven required inline invitation members and four real reply histories:42 fields/168 occurrences,168change40zero. Existing legal candidate parse/reencode happens before installation and earns no guard credit; actual mem::replace originals restore with full target/peer byte, Some/member/Box/allocation preservation.
- Design/source/final independent reviews clear. Single compile/restoration pair424valid/208restore/0malformed; worker and independent pairs each424valid/208AuthenticatedStateConflict/208restore, exact semantic agreement and zero measured provider/OS/seam/entropy work. Public80 compatibility168/80/80, formatting and scoped preservation pass. All11 groups ended, no Rust test failure/retry/source correction.
- Complete full-file formatting verified before freeze; B960/I640 additive lines preserve every existing byte and production semantics. Parent verified source/A/B/C manifests, independent raw contracts and live byte reversal. Read-only discovery/filename/record-prefix lookup mistakes were corrected without test reruns. All findings handled.
- Exact accepted obligations1356→1564, adapter668→460; independent repetition adds no credit. Source predictions32invitation-source/92binding/84root are not measured branches or proof/HPKE/uniqueness evidence. Original donor/T/supplemental/fullR2/R3/Slice1/downstream gates unchanged.
- Evidence: private manager evidence and source/stage-a/b/c reports/manifests. Local checkpoint only; no push.

### 2026-09-13 — R2a shared-reply296 accepted

- 296 test-only inline reply-field corruptions across nine retained carriers and four actual complementary histories:54 fields/216 occurrences,216change80zero. Existing legal parse/reencode before installation; actual displaced typed-original custody and full target/peer byte, Some/member/Box/allocation preservation. Header9630→9631 retains valid16384 bucket; deadlines9000→9001/0 remain independently inconsistent without repairing mirrors.
- Design/source/final independent reviews clear. One compile/restoration pair600valid/296restore/0malformed; worker and independent new pairs each600valid/296AuthenticatedStateConflict/296restore, exact semantic agreement and zero measured provider/OS/seam/entropy work. Shared-invitation208 compatibility424/208/208, formatting and scoped preservation pass. All11 groups ended, no Rust failure/retry or compile/preflight repetition.
- B1189/I669 additive test lines preserve all previous bytes and production semantics. Formatter first-pass non-idempotence in one new expression was handled with exact trusted stable output before live installation; original first-check output loss is disclosed, not reconstructed. All review findings handled. Parent verified source/A27/B44/C25 manifests and every raw case/boundary against map and worker/independent semantics.
- Accepted obligations1564→1860; original reply-adapter residual460→164 (eight whole-reply presence alias keys/four prospective removals plus156local keys). Independent repetition adds no credit. Source136binding/160root predictions are unmeasured, not branch/proof/HPKE/uniqueness evidence. Donor/T/supplemental/fullR2/R3/Slice1/downstream locks unchanged.
- Evidence: private manager evidence and source/stage-a/b/c result/manifests. Local checkpoint only; no push.

### 2026-09-13 — R2a remaining-reply164 accepted

-148 physical test calls cover164 exact canonical obligations:132 local-value corruptions plus16 actual public Option removals with32 explicit change/omit aliases. New absence-aware resident-owner and separately custodied-original checks preserve every unrelated field and exact original Box/value restoration; no fake Some or reconstructed original.
- Independent design/source/final reviews clear. One compile/restoration pair304valid/148restore/0malformed; worker and independent newpairs each304valid/148AuthenticatedStateConflict/148restore with exact semantic agreement and zero measured provider/OS/seam/entropy work. Presence60 compatibility128/60/60 and sharedreply296 compatibility600/296/296 match accepted receipts. Formatting/static pass; all13groups naturally ended. No Rust failure/retry or oldgate replay.
- B1110/I867 additive test lines preserve all previous source bytes and production semantics. Source metadata and historical block-validation corrections are handled; original failures/evidence limitations remain retained. All findings handled. Parent independently verified source54/A36/B85/C24 artifacts and all raw new/compatibility/independent records.
- Accepted obligations1860→2024; original2016-key representable reply-adapter residual164→0. Sixteen removals remain16 calls, not32. This closes only that partition: unequal-valid donors, rolevariants, typed/source dispositions, supplemental/coherent/fulltree, widerR2/R3/Slice1 and downstream integration gates remain open. Rejection-location predictions are not measured branch or proof/HPKE/uniqueness evidence.
- Evidence: private manager evidence and source/stage-a/b/c reports/manifests. Local checkpoint only; no push.

### 2026-09-13 — R2a container donor36 accepted

- 36 directed public-Box swaps across three encoded containers, four actual reply histories and three lawful donor routes. Real producer-owned originals remain in cross-custody, then return exactly; all six owners retain full unrelated values and identities. Distinct routes do not imply distinct donor bytes or measured rejection branches.
- Independent design/source/final reviews clear. Restoration168valid/36restore/0malformed; worker and independent rejection pairs each168valid/36AuthenticatedStateConflict/36restore with exact raw-record agreement and zero measured provider/OS/seam/entropy work. Closest selected-source8 compatibility48/8/8 and scoped format/static gates pass. All11 actual groups ended naturally; no Rust failure or retry.
- B696/I612 additive test lines, prior bytes and production semantics unchanged. Fixture-decrypted graph-oracle provenance correction, nominal record-module correction and preparation Counter error are handled with original evidence preserved; successful compile/P0 were not replayed. Accepted exact obligations2024→2060; independent repetitions add no credit. Broader donor/coherent/typed/R2/R3/Slice1 and downstream integration gates remain open.
- Evidence: private manager evidence and sealed source/A/B/C reports. Local checkpoint only; no push.

### 2026-09-13 — R2a coordinated contribution role8 accepted

- Eight coordinated role/direction groups across four actual reply histories and shared/local contribution storage. Only three legal u16 fields change using actual opposite-role public donor facts; parser-valid recombination is not authenticated completed state. Actual displaced originals and all four owners retain exact values/storage identities through restoration.
- Independent design/source/final reviews clear. Restoration40valid/8restore/0malformed; worker and independent negatives each40valid/8AuthenticatedStateConflict/8restore with all11 raw records identical and zero measured provider/OS/seam/entropy work. Closest presence compatibility304/148/148 and formatting/integrity pass. All8 actual command groups ended naturally, no Rust failure/retry.
- B381/I336 additive test lines preserve earlier source and production semantics. All preparation/readability/priority observations handled. Eight coherent groups are recorded separately: target ledger remains2060;24 trace members and144 T_CLOSED target rows gain no isolated credit. Other coherent/typed/donor/fullR2/R3/Slice1 and downstream integration gates remain open; rejection locations are unmeasured predictions.
- Evidence: private manager evidence and sealed source/A/B/C reports. Local checkpoint only; no push.

### 2026-09-13 — R2a invitation seed4 coherent groups accepted

- Four coordinated seed/commitment replacements across real R0/R1/I0/I1 owners. A genuine second handshake varies only C1 bootstrap-nonce draw4; actual emitted commitment inequality and all unselected invitation bytes are verified. Legal parser-valid paired replacement is rejected as inconsistent retained state. Exact displaced typed originals and all four owners are preserved and reusable.
- Independent design/source/final reviews clear. Restoration32valid/4restore/0malformed; worker and independent negatives each32valid/4AuthenticatedStateConflict/4restore, all10 records identical, with zero measured provider/OS/control/endpoint/seam/entropy work. Role8 compatibility40/8/8 and scoped format/static checks pass. All10 actual groups ended naturally; no Rust failure, retry or passing-gate replay.
- B363/I544 additive test lines preserve all old source and production semantics. Historical-manifest report-path preparation error and parent intermediate-file assumption are handled with original evidence preserved. Four coherent groups advance the separate ledger8→12; target obligations remain2060. Twenty-eight trace members and independent repetitions gain no isolated credit. Graph-oracle and unmeasured rejection-location limitations remain explicit; broader R2/R3/Slice1 and integration gates stay open.
- Evidence: private manager evidence and sealed source/A/correctedB/C reports. Local checkpoint only; no push.


### R2a invitation key-pair coherent verification accepted (2026-09-13)

Test-only four-history donor key-core/commitment recombinations now reject with exact original-value restoration and four-owner preservation. Genuine donor construction/restoration preflight, worker negatives, closest seed4 compatibility, statics and fresh independent execution pass; all review findings handled. Target ledger remains 2060; separate coherent groups advance 12 to16, without leaf/alias/repeated-observation credit. Full R2a and integration remain open. Evidence: private manager evidence in manager workspace. No product changes or push.


### R2a first post-contribution source provenance accepted (2026-09-13)

Eight genuine-donor wrapper/terminal substitutions at the actual completed CF0 owner are independently verified to reject, preserve companion state and restore the original resumable state exactly. Full rehydration checks nonempty operation0 progression. Producer/restoration preflight, negatives, closest reply-source compatibility and statics passed; all findings handled. Test-only B additions, no product change. Target obligations advance2060→2068; separate coherent groups16 unchanged. Broader R2a and integration remain open. Evidence: private manager evidence.


### R2a two-operation retained ancestry accepted (2026-09-13)

Four canonical nonleaf predecessor-subtree substitutions at actual CF1 owners are independently verified to reject and restore actual original Boxes, while preserving both participants’ current state and both companion owners. Rehydration checks nonempty ordered two-operation progress. Corrected compile/restoration32/4/0, worker and independent negatives32/4/4, closest row0compat48/8/8 and statics passed. All source/runner preparation findings handled with original evidence preserved; no product changes. Target obligations2068→2072, separate coherent16 unchanged; no descendant/repeated credit. Broader R2/R3/Slice1 and integration remain open. Evidence: private manager evidence. Next is current ownership/return evidence reconciliation, not automatic matrix expansion.


### Current R3 ownership evidence reconciled (2026-09-13)

Finite same-call move/return/failure/no-redraw evidence mapping independently accepted against current source. Exact later receipts supersede historical second-lane/C15/R1 pending cells; no synthetic slot/discard harness or new core fault probe is justified. No new tests or execution-ledger credit (2072 targets /16 coherent unchanged). Internal source/type evidence is not crash, erasure, cancellation or durable-commit proof. Remaining R2a–e, whole R3/Slice1/M8-023 and M8-025 durability obligations stay open. Current authority: private manager evidence with exact worker/independent maps; historical evidence bytes remain preserved. All review findings handled. Next: select one existing R2 residual by concrete invariant, genuine donor feasibility and accepted overlap; no automatic matrix expansion.


### R2a two-operation chronology accepted (2026-09-13)

Eight canonical occupied-position ordering swaps at completed CF1 are independently verified to reject altered ID/nonce order, preserve all unselected and companion state, and restore the actual originals before successful full rehydration. Compile/restoration40/8/0, worker and independent negatives40/8/8, closest ancestry compatibility32/4/4 and statics passed. All findings handled; B-only473 added test lines, no product change. Target obligations2072→2080, separate coherent16 unchanged; no index1/leaf/alias/repeated credit. Early seal rejection is not measured downstream branch coverage. Broader R2a–e/R3/Slice1 and integration remain open. Evidence: private manager evidence. Next: finite existing-residual selection by concrete invariant and genuine producer feasibility, not automatic matrix expansion.


### R2a current confirmation-core source isolation accepted (2026-09-13)

Four canonical CF2 core-container substitutions at genuine completed row2 owners are independently verified to reject an unrelated valid source while preserving current ordinary results, complete four-owner state and immutable endpoint custody. Both actual original core Boxes restore before successful three-row rehydration reuse. Source/A/B/C reviews pass; A32/4/0, B/C32/4/4, closest row0compat48/8/8 and statics pass. All11 command groups ended. All findings handled; retained preparation/report errors caused no Rust retry or passing-gate replay. B-only924 additive test lines, production unchanged. Target obligations2080→2084, separate coherent16 unchanged; no descendant/alias/repeated or measured downstream branch credit. FullR2/Slice1/integration remain open. Evidence: private manager evidence. Next recommendation is finite existing legacy/staged equivalence-evidence reconciliation, not automatic matrix expansion.


### R2a finite equivalence evidence reconciled (2026-09-13)

Independent documentary review accepts the exact partial comparison map for28 existing reply–row5/history cells:32 complete-chain recipe/arrangement entries plus4 reply-only seed/key recipes, with raw receipts and source preservation linked. Independently built legacy/staged owners may share public inputs; direct and oracle-transitive equality are distinguished. No full equivalence cell is closed. Early legacy owner, original sparse/census, complete progress/result and later seed/key continuation evidence remain explicit limitations. Transient transcript prehash-byte comparison is informational, not a new required probe. F1/F2 documentary findings handled after separate correction and narrow re-review; no product changes/tests or new credit (2084targets/16coherent unchanged). Canonical evidence: private manager evidence and corrected v2 maps. Next is source-only feasibility of genuine Seed4 owner/state continuation through actual row1 in both arrangements, not automatic instrumentation or wholeR2 closure.


### R2a genuine Seed4 continuation through row1 accepted (2026-09-13)

Both genuine Seed4 reply-owner/state arrangements now independently continue through actual CF0/CF1 operations into row1 PT/T comparison. B-only230 additive test lines preserve all earlier bytes/helpers. One compile and worker pair, fresh independent pair,24 repeated guarded calls per pair, exact12records and scopedstatics passed; all5commandgroups ended, no Rust retry or oldsuite replay. Metadata/declaration preparation findings handled. This advances only Seed4 reply-to-row1 within L, not laterrows, Key4, complete progress/result or whole-cell equivalence. N1 remains unresolved: actual emitted content_nonce reconstruction does not certify canonical ContributionNonce semantics/independent entropy; PT/T cannot decide it. Negative obligations2084 and coherentgroups16 unchanged. No product change. Evidence: private manager evidence. Next is source-only feasibility of genuine Key4 owners through actual row1, with exact fixture/collision/role premises; no automatic matrix expansion.


### R2a genuine Key4 continuation through row1 accepted (2026-09-13)

Both genuine Key4 reply-owner/state arrangements independently continue through actual CF0/CF1 operations into partial row1 PT/T comparison. B-only239 additive test lines preserve earlier bytes/helpers; actual reply-key nonce variation is not keypair variation. Corrected compile and worker pair, fresh independent pair, exact12records and scopedstatics passed; all5successful command groups ended. Test-only private-field access defect corrected through existing public owner-derived oracle and compile-verified; original failed evidence retained, no consumed-runner retry. Reused-worker relay fault had no execution; fresh worker succeeded. No source/review findings pending. N1 remains unresolved: actual emitted content_nonce reconstruction is not proof of canonical ContributionNonce semantics or independent entropy. This advances only Key4 reply-to-row1 within L; no later-row/full progress/result/whole-cell equivalence or new credit (2084negative obligations/16coherentgroups unchanged). No product change or push. Evidence: private manager evidence. Next is bounded source-only design/review of genuine Seed4/Key4 continuation through rows2–5 and real Bundle2 validation, not automatic matrix expansion.


### R2a genuine Seed4/Key4 later continuation accepted (2026-09-13)

All four existing Seed4/Key4 role arrangements independently continue through actual CF0–CF5 and real PT/T/Bundle2 validation. Four new positive tests add394B-only lines, preserving all earlier bytes/helpers. One compile/newfour and independent samefour pass; parent verified44orderedrawrecords,56observations112guardedreads per run and all9groups ended. Complete returned wrapper/terminal equality is direct to actual both-endpoint oracle facts; stagedtranscript comparisons are separate limited overlap. No execution failures/retries; source preparation findings handled. This removes absent actual row0–5/legacy-terminal execution for these four lineages within L, not complete public/direction/progress/finalization/result equivalence. N1 remains unresolved: faithful emitted Contribution nonce reconstruction does not prove canonical nonce semantics/independent entropy. E/S/P/fullR2/R3/Slice1 remain open. Negative2084/coherent16/wholecells0 unchanged; no newmatrix/credit/product change or push. Evidence: private manager evidence. Next is bounded source/contract semantic disposition of N1 before stronger claims, not automatic fixture expansion.


## N1 Option 2 approved — 2026-09-13T20:11:45.089710+00:00
The project owner approved existing authenticated ContributionNonce projection under an owner instruction (internal record); bounded correction and verification under manager workspace overnight-20260912/n1-parent-proposal-v2.md authorized. No additional entropy/wire/API/shipping/storage migration. Decision recorded in n1-owner-decision-20260913.md. Semantic owner gate resolved; impact/design next, implementation unperformed.


### N1 typed ContributionNonce correction accepted (2026-09-13)

Owner Option2 is implemented and independently accepted: Contribution results, retained chronological nonce history and same-result transfer use the existing authenticated typed nonce, not public-key tail bytes. Dated clarification preserves historical authority. All fifteen selected worker gates are covered by preserved fourteen passes plus reviewed corrected-census execution; seven final-source independent filters pass with exact matching records. Forty local rejection/restoration intervals and deterministic unchanged-wire assertions pass, with original failures preserved. All review findings handled; no pending findings. Local integrity hashes intentionally change; no extra entropy, wire/API/identity architecture change, storage migration or shipping. Earlier N1-unresolved entries are historical and superseded by this acceptance. Full result/progress equivalence and broader R2/R3/Slice1/integration remain open; ledger2084/16/fullcells0 unchanged. Evidence: private manager evidence. Next: finite CF0/CF1 complete ordinary-result evidence map and independent documentary review; no automatic test expansion.


### CF0/CF1 result evidence map and digest bridge accepted (2026-09-14)

Independent documentary review accepts the ten-domain ordinary-result map without full equivalence credit. A sole79byte test assertion now compares retrospective PT contribution digests to actual staged seal/open result digests through the existing two-endpoint fact equality. Independent source verification, one compile and four existing Seed4/Key4 row1 P0/P1 filters passed; parent verified all46 direct artifacts/exact receipts. All findings handled. No product changes or new negative/coherent/full-cell credit (2084/16/0 unchanged). Complete independent early-owner/progress/result comparison remains open; N1 accepted. Evidence: private manager evidence. Next is bounded source-only feasibility of a complete CF0/CF1 comparison using independently constructed inputs, not automatic field-by-field test expansion.


### CF0/CF1 retained-primary complete ordinary overlap accepted (2026-09-14)

B500/I126 additive test lines implement separately constructed legacy/staged Q01/Q02 lanes, actual threaded CF0→CF1 state/progress and complete overlapping result comparison. Independent source/final review and parent receipts pass: one compile, one new comparator (8 actual CF records), one focused N1 regression; no Rustfailure or repeated tests. Runner preparation-only arity finding handled. Original bytes preserved; no product/API/fixture changes. This closes common ordinary-result/chronological-progress comparison only for retained_primary CF0/CF1; early authority/sparse history/allvector E/S/P remain open, ledger2084/16/fullcells0 unchanged. Evidence: private manager evidence. Next is bounded residual/closure-plan reconciliation rather than automatic recipe/operation matrix expansion.


### CF0 fixed-terminal acceptance diagnostic accepted (2026-09-14)

B414 additive test lines measure4fresh real receivers: unchanged controls Complete/Complete; authenticated fresh-ID candidate legacy AuthenticatedStateConflict/staged Complete. Corrected compile+exactdiagnostic pass and independent final evidence/contract review accepts; exact5records/95executionpins verified. Original harness wrappertrace failure preserved; exactledgercapture correction handled with no pending findings. This measured fixed-future-terminal difference is not itself a violation of local consumed-fact equivalence: accepted ingress rules forbid expected future initiator source and require priorC2 equality only for responder. No product/API/semantic change or waiver;2084/16/fullcells0 unchanged, fullE/S/P/allvectors remain open. Evidence: private manager evidence. Next: finite16workedcell member-to-actual-consumer/reference specification, not a larger adapter or new testmatrix.
