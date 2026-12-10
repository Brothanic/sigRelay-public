# M8-023 requalification-v4 completed-core successor contract

Date: 2026-07-30

Status: `FINAL_SHIP`

## Authority and decision

The project owner approved Option A on 2026-07-30:

- `InvitationPossessionProofInputCore.responder_prelude_digest` binds the
  completed responder `BootstrapPreludeCore`;
- `InvitationPossessionProofInputCore.responder_contribution_digest` binds the
  completed responder `ContributionCore`;
- recovery uses a full immutable append-only successor with fresh
  qualification;
- the seed-commitment redesign is rejected for this recovery.

This decision authorizes source work only after this exact contract receives
independent final review. It does not accept candidate successor bytes, roots,
or a digest.

## Immutable predecessor boundary

The accepted v3 closure remains immutable predecessor evidence:

- path: `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/`;
- accepted tree:
  `ec63267cb2ed1ba6af3a5098fb00ade26e09e0a7`;
- accepted tree inventory: 980 files;
- canonical output commit:
  `990462374f051d9993f0fcf971936889b5881c89`;
- final six-root evidence baseline:
  `1918be436686e826662eb1b6b654b9da933777cd`;
- owner-acceptance closure:
  `96ffb7c39818a48de8cbb9967ed5716d32d4378d`;
- accepted owner digest:
  `511fd44e5e5df0dda2a9d1881967ab634bfaf7e1aed18e355ef95740c2c6ef06934a1f3eff232521d2d5b74dd158d3f3`.

The original and v2 qualification trees, all three predecessor owner inputs,
manifests, receipts, roots, evidence files, and accepted digests remain exact
historical facts. No predecessor file may be modified, removed, regenerated in
place, or reinterpreted as completed-core authority.

The successor preserves:

- the exact ordered 181 assignment rows;
- ordinary-runtime disposition `REJECT`;
- fourteen authenticated families, 29 ordered positive instances, 37 proof
  slots, and 28 HPKE instances;
- the exact 22 bootstrap-control carrier boundary;
- all existing nonclaims, including no production enablement, no ordinary
  loader/release integration, no complete state-machine claim, and no separate
  receiver-readiness carrier qualification.

The retained v3 invitation-proof digest
`8fcb94af532557d3fec052c3bfc4927b62709da42915131b32feb3a3976bf0a9e8723e72bdeb3b5841b7c89ce059f78e`
and diagnostic completed-field candidate
`f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`
are not successor authority and must not be pinned by the runtime.

## Successor identity

The new sibling root is:

Paths in quoted blocks of this record are source-time paths; resolve them at `ref/m8-023-step3-frozen`.

```text
tools/m8_022_application_suite_requalification_v4/
```

Required v4 identities include:

- Rust package: `m8-022-application-suite-requalification-v4`;
- Rust crate: `m8_022_application_suite_requalification_v4`;
- receipt, manifest, provenance, CIRCL, platform, and owner-bundle formats and
  domain-separation labels ending in or otherwise explicitly naming `v4`;
- owner-combiner prefix:
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v4/`;
- macOS bundle ID:
  `dev.sigrelay.qualification.m8-022-application-suite.v4`;
- macOS app:
  `M8022ApplicationSuiteV4Qualification.app`;
- Android application ID:
  `dev.sigrelay.qualification.m8022applicationsuite.v4`;
- Android APK:
  `M8022ApplicationSuiteV4AndroidQualification.apk`;
- Windows executable:
  `M8022ApplicationSuiteV4WindowsQualification.exe`.

All v4 app titles, accessibility identifiers, receipt formats, environment
variables, scratch prefixes, executable names, APK/app names, and evidence
labels must be distinct from v3 so stale v3 processes, installations, files, or
scratch state cannot satisfy v4 checks.

The two canonical owner-output filenames remain:

- `owner_evidence_input/OWNER_REQUALIFICATION_EVIDENCE_INPUT.json`;
- `owner_evidence_input/OWNER_REQUALIFICATION_EVIDENCE_INPUT.sha384`.

Their contents, format, domain, source bindings, and receipt are new v4
authority and must not be copied from v3.

## Frozen public fixture derivation

The successor intentionally preserves the exact public deterministic fixture
inputs used by v3, including the `v3/...` vector derivation labels and provider
randomness labels.

Those labels are fixture inputs, not package-version claims. They are frozen so
the completed-core semantic repair has a mechanically bounded 355-vector-file
delta. Every retained literal must be documented and allowlisted as a frozen
predecessor fixture input. All other package, receipt, application, platform,
scratch, and evidence identities must use v4.

Changing the public fixture derivation namespace would alter substantially more
than the approved semantic blast radius. That is outside this contract and
requires a fresh owner redev decision.

## Exact generation order

For each role map, generation must proceed in this dependency order:

1. request target, capability, reply-key commitment, both prelude seeds,
   invitation, sealed invitation, request binding, chat commitment, responder
   contribution seed, and reply binding;
2. both completed `BootstrapPreludeCore` objects and typed digests;
3. canonical role mapping and `BootstrapInstanceCore`;
4. both completed `ContributionCore` objects, their typed digests, and their
   exact `ContributionProofBundle` authenticated objects;
5. `InvitationPossessionProofInputCore` and
   `InvitationPossessionProof`, using the completed responder objects;
6. nested `BootstrapReplyPayloadCore`, reply header, and bootstrap-reply HPKE;
7. public-material commitments, transcript, and every downstream authenticated
   and HPKE object.

The generator must not create the invitation-possession proof before the two
completed preludes and contributions exist.

## Completed-object and semantic-projection invariants

Typed-child digest equality alone is insufficient.

For the role-assigned responder under each role map:

1. `responder_prelude_digest` must equal the typed SHA-384 object digest of the
   exact emitted responder `BootstrapPreludeCore` with object type `0x800B`.
2. `responder_contribution_digest` must equal the typed SHA-384 object digest
   of the exact emitted responder `ContributionCore` with object type `0x800D`.
3. The completed responder prelude must be the exact 72-byte responder
   `BootstrapPreludeSeedCore`, followed only by the exact typed request- and
   reply-attempt-binding digests assigned by the schema.
4. `ContributionCore` is an exact role-assigned semantic projection of
   `ResponderContributionCommitmentSeedCore`, not a byte-prefix extension. The
   following fields must be directly equal:
   - construction tuple;
   - contribution ID and nonce;
   - responder outgoing sender-control keyset;
   - responder incoming direction context and receive-control keyset.
5. The responder role nonce is seed-only and absent from `ContributionCore`.
   It must equal the responder `BootstrapPreludeSeedCore` role nonce and the
   role-selected nonce bound beside the responder completed-prelude digest in
   `BootstrapInstanceCore`. The selected phase role must be exactly
   `RESPONDER`.
6. The responder bootstrap-control receive-key commitment is seed-only and
   absent from `ContributionCore`. The seed commitment must independently
   validate exact phase role `RESPONDER`, generation `1`, exact key ID and
   X-Wing public-key bytes, and its assigned nonzero nonce. The responder entry
   in `BootstrapTranscriptCore` must reuse that exact key ID/generation and the
   typed public-material digest derived from those key bytes. The transcript
   phase-owned binding digest and every responder-phase bootstrap-control
   carrier binding must equal the exact responder commitment-seed digest, and
   each carrier's HPKE recipient identity must match that seed key. The phase
   role and nonce are transitively bound through the seed digest; they are not
   falsely treated as duplicated transcript fields.
7. The completed contribution adds only the accepted bootstrap-instance ID,
   ordered P0/P1 completed-prelude digests, exact responder transcript role,
   request/reply bindings, and role-derived exact outgoing/incoming direction
   fields assigned by `ContributionCore`.
8. The responder `ContributionProofBundle` signed core must byte-equal the
   validated completed responder `ContributionCore`.
9. The standalone
   `vectors/cores/InvitationPossessionProofInputCore/core.bin` must byte-equal
   the standalone `InvitationPossessionProof` `signed_core.bin` and the parsed
   400-byte signed-core slice of the authenticated wrapper nested in
   `BootstrapReplyPayloadCore`.
10. The standalone `InvitationPossessionProof` `authenticated_object.bin` must
    byte-equal the complete 3,841-byte authenticated wrapper nested in
    `BootstrapReplyPayloadCore`.

An active fixed-table semantic validator must recompute and verify these edges.
Generic nonzero/exact-width digest-carrier parsing is not sufficient.

All checks execute independently under both canonical role maps:

- P0 initiator / P1 responder;
- P1 initiator / P0 responder.

## Mandatory focused negatives

Each role map must reject:

- responder prelude-seed digest substituted at offset `144..192`;
- responder contribution-seed digest substituted at offset `192..240`;
- initiator completed prelude substituted for responder completed prelude;
- initiator completed contribution substituted for responder completed
  contribution;
- the two same-width digest fields swapped;
- a completed child mutated without synchronizing the proof;
- a proof recomputed over a completed child that is not the exact authorized
  semantic projection of its committed seed;
- a responder seed role nonce detached from the exact responder prelude seed or
  role-selected `BootstrapInstanceCore` nonce, with outer bindings repaired;
- a responder seed bootstrap-control key ID, generation, or public key detached
  from the responder transcript/material/HPKE-recipient mapping, with outer
  bindings repaired;
- a responder seed bootstrap-control phase role changed from `RESPONDER`, or an
  invalid/zero commitment nonce;
- a responder `ContributionProofBundle` signed core detached from the validated
  responder `ContributionCore`;
- standalone core versus authenticated signed-core bytes detached one at a
  time;
- standalone authenticated wrapper versus complete nested wrapper detached one
  at a time.

Where necessary, the negative must repair outer framing, terminal digests, or
cryptographic structure so rejection is attributed to the intended semantic
edge rather than an incidental stale wrapper.

Existing malformed prefix, type, tuple, length, bucket, role, direction,
signature, and HPKE negatives remain mandatory.

## Exact vector differential contract

The successor must emit the same 897 vector paths as v3.

Exactly 355 vector files must differ:

### Core vectors — 27 files

Nine instances, each with `core.bin`, `digest_frame.bin`, and
`content_digest.bin`:

- `InvitationPossessionProofInputCore`;
- `BootstrapReplyPayloadCore`;
- `BootstrapTranscriptCore`;
- both `ReceiveKeyPossessionChallengePlaintextCore` instances;
- both `ReceiveKeyPossessionChallengeHeaderCore` instances;
- both `EstablishedEnvelopeOuterHeaderCore` instances.

### Authentication/proof vectors — 147 files

- 27 of 29 authenticated instances change;
- 13 of 14 authenticated families change;
- 33 of 37 proof slots change;
- the only unchanged authenticated family is
  `ContributionProofBundle` with its P0/P1 instances and four slots.

The changed count is:

- 27 × three instance files = 81;
- 33 × two per-slot files (`tbs.bin` and `signature_components.bin`) = 66;
- total = 147.

Per-slot deterministic seeds and verifying keys remain byte-identical.

### HPKE vectors — 181 files

25 of 28 HPKE rows change:

- bootstrap reply: one changed row;
- bootstrap control: twenty changed rows;
- receive-key possession: two changed rows;
- established-epoch message: two changed rows.

The unchanged HPKE rows are:

- `sealed_invitation/primary`;
- the P0-to-P1 contribution bootstrap-control carrier;
- the P1-to-P0 contribution bootstrap-control carrier.

Recipient IKM/private/public inputs, sender randomness, and encapsulation remain
byte-identical where the existing row contract assigns them unchanged.

### Mechanical comparator

The source-only successor must include a mechanical predecessor/successor
comparison that proves:

- exact v3 predecessor tree OID and inventory;
- exact 897-vector path equality;
- exactly 355 changed vector paths;
- exactly 542 byte-identical vector paths;
- exact 27/147/181 class split;
- exact changed and unchanged authenticated/HPKE allowlists;
- unchanged 14/29/37/28 census;
- exact 181-row assignment equality.

Manifest metadata, `MANIFEST.json`, `PACKAGE.sha384`, qualification roots,
combiner output, and owner acceptance are additional successor artifacts and
are not included in the 355-vector count.

The expected generated package inventory remains 897 vector files plus five
metadata files, `MANIFEST.json`, and `PACKAGE.sha384` = 904 package files. The
generator must prove this mechanically; no implementation may merely assume
the count.

## Source and evidence reuse boundary

The worker may copy into the new v4 tree, as new source subject to review:

- Cargo/source/provider structure;
- registry/schema scaffolding;
- codec/parser framework;
- Go CIRCL comparator source;
- provenance and official-source verification framework;
- macOS, Android, and Windows harness source;
- owner combiner and self-test framework.

The worker must not copy as v4 authority:

- `artifacts/**`;
- provider `evidence/**`;
- platform `evidence/**`;
- owner output JSON or receipt;
- package/root receipts;
- generated binaries, APKs, app bundles, or PE files.

Every v4 artifact is freshly generated. Even expected byte-identical vectors
must be regenerated and rebound under the v4 package root.

## Qualification chain

### Stage 0 — contract review

- independent final review of this exact contract;
- no generator or evidence mutation before `SHIP`.

### Stage 1 — source-only scaffold

- create only the v4 source/schema/fixture/harness/combiner scaffold;
- exclude generated artifacts, all evidence directories, and owner outputs;
- apply v4 identities while preserving only allowlisted public fixture inputs;
- pin predecessor authority and exact path/census comparators;
- prove original/v2/v3 immutability;
- independent scaffold review.

### Stage 2 — generator topology

- implement the exact generation order and two completed-core fields;
- implement completed-object, semantic-projection, signed-core, and nested
  equality;
- add focused positives and negatives under both role maps;
- keep candidate artifacts absent;
- run source/unit/self-test gates;
- independent topology review.

### Stage 3 — deterministic candidate package

- generate fresh candidate artifacts;
- run exact path/inventory/differential comparison;
- run Rust format, locked tests, warning-free Clippy, release self-test,
  deterministic generation and verification, both role maps, Go test/vet,
  provenance self-tests, platform source-self-tests, and combiner self-test;
- independently review parser, crypto, candidate bytes, and graph;
- candidate package remains unaccepted.

### Stage 4 — fresh package and provider roots

Create and independently review fresh:

1. `rust_package`;
2. `circl_checked_subset`, replaying all 37 proof slots and 28 HPKE instances;
3. `rust_provenance`, bound to the exact clean v4 source/package commit.

Each evidence publication occurs in its own reviewed evidence-only checkpoint
and is followed by read-only verification.

### Stage 5 — platform roots

Create fresh `macos_live`, `android_live`, and `windows_live` roots.

Each platform lane must use:

1. static/source gates;
2. a bounded premise microprobe for every new OS/device premise;
3. one canonical scenario registry with stable IDs consumed by both fast and
   full-suite preflight, or an exact mechanical set-equality proof;
4. targeted fast qualification;
5. two consecutive fast passes on the exact synchronized commit;
6. one full self-test acceptance run;
7. record;
8. evidence-only commit;
9. read-only verify;
10. independent retained-evidence review.

The v4 macOS and Android harnesses must add an explicit bounded fast target and
mechanical fast/full parity if their copied v3 source does not already satisfy
this requirement. Record and verify remain locked until the preceding rungs
pass.

No physical device is required for Stages 0 through 4.

### Stage 6 — fresh six-root combiner

The exact ordered roots are:

1. `rust_package`;
2. `circl_checked_subset`;
3. `rust_provenance`;
4. `macos_live`;
5. `android_live`;
6. `windows_live`.

The v4 combiner must bind:

- original, v2, and accepted v3 tree OIDs and inventories;
- all predecessor accepted digests;
- this exact Option A authority;
- unchanged ordered 181-row assignment;
- exact correction and supersession matrices;
- 14/29/37/28 census and 355-file vector differential;
- ordinary-runtime `REJECT`;
- unchanged nonclaims and carrier boundary.

Lifecycle:

1. independent combiner source review;
2. source-only activation commit with output slots absent;
3. read-only self-test and preflight;
4. record only the two canonical owner-output files;
5. output-only commit;
6. read-only verify;
7. independent generated-byte and full-successor review.

### Stage 7 — separate owner acceptance

Present the exact domain-separated v4 owner digest to the project owner.

The manifest remains `PENDING_OWNER_ACCEPTANCE`. Acceptance attaches through a
separate closure record and must not rewrite the accepted manifest bytes.

Runtime slice 16 remains locked until the exact v4 bundle is independently
`SHIP` and the project owner separately accepts that exact digest.

## Review reconciliation

Three independent read-only lanes reviewed Option A.

- Generator/graph lane: `SHIP` for staged source work after contract
  reconciliation.
- Protocol/security lane: `REVISE` before generator mutation.
- Qualification/immutability lane: `REVISE` before generator mutation; no
  device blocker for source work.

The first final review of this exact document returned `REVISE` with two high
findings:

- a 400-byte signed core had been incorrectly equated with the 3,841-byte
  nested authenticated wrapper;
- `ContributionCore` had been described as a literal seed extension even
  though two committed fields are seed-only and require graph-level semantic
  projection checks.

Both findings are handled above by separate signed-core/full-wrapper
equalities and exact direct/seed-only projection mappings plus focused
negatives. Focused final re-review returned `SHIP`.

All review findings are handled by this contract:

- exact authorized semantic-projection validation is mandatory;
- the full two-role negative matrix is explicit;
- public fixture inputs are frozen and distinguished from v4 identities;
- the 355-vector count is separated from package/evidence artifacts;
- v3 remains immutable predecessor evidence;
- macOS/Android fast/full parity is mandatory before record;
- v4 path, app IDs, scratch identities, ordered roots, and owner-acceptance
  boundary are pinned.

No finding is pending or rejected. Final review and focused re-review of this
exact document are `SHIP`.

## First bounded worker after final `SHIP`

The first implementation worker may create only the source-only v4 scaffold.

It may:

- copy allowlisted v3 source/framework files into the new v4 root;
- apply the exact v4 package, receipt, app, scratch, and evidence identities;
- preserve and explicitly allowlist the frozen public fixture derivation
  labels;
- add predecessor immutability, source inventory, 181-row equality, 897-vector
  path, and expected 355-delta contract tests.

It must not:

- change graph generation order or proof fields yet;
- generate candidate artifacts;
- create any evidence directory or owner output;
- run live qualification;
- touch runtime code, FFI, providers with secrets, state, ordinary loaders, or
  release paths;
- commit.

The worker must stop if copied source contains an unclassified v3 identity or
if the exact source-only boundary cannot be mechanically proven.
