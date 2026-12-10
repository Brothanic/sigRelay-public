# M8-019 F1 non-wire qualification contract

Date: 2026-07-21  
Status: owner-approved qualification input; not a wire allocation  
Branch baseline: `cee3557`

## Decision boundary

The project owner approved F1 as the exact candidate to qualify. This document freezes
the bytes, structure, closed-purpose matrix, and test obligations needed to
build one deterministic manifest/vector/provider package. It does **not**
allocate any permanent family magic, encoding, frame, object, schema, purpose,
suite, provider, or transport value. Ordinary runtimes, persistence, fixtures,
and transports MUST continue to reject every candidate-only identifier.

The provisioning-auth response remains a distinct evidence family. It MUST NOT
reuse SRAE service-authority proof semantics or SRBE relationship-role proof
semantics. Candidate application, service-authority, and provisioning-auth
suites occupy separate namespaces; equal-looking values across those
namespaces imply no equivalence.

## Exact F1 candidate framing

`FreshAccountActivationChallengeHeaderCore` is exactly 240 octets:

| Offset | Width | Field |
|---:|---:|---|
| 0 | 32 | `AccountId` |
| 32 | 48 | `InitialAccountActivationPreliminaryAuthorizationCoreDigest` |
| 80 | 32 | `InitialAccountActivationId` |
| 112 | 32 | `FreshAccountActivationChallengeId` |
| 144 | 48 | `ProvisioningIdentityVerifierBundleDigest` |
| 192 | 32 | recipient HPKE key id |
| 224 | 8 | recipient HPKE key generation |
| 232 | 8 | unsigned big-endian POSIX-millisecond `expires_at` |

Genesis is not duplicated. The mandatory raw preliminary authorization binds
its exact digest. The raw SRPV bundle supplies environment, provisioning
identity, recipient public key/profile/binding revision, and auth-key tuple; its
direct key id/generation MUST equal the header slots.

The plaintext is exactly `challenge_secret[32] || plaintext_nonce[32]`.
Both values are independently challenger-CSPRNG generated and all-zero-invalid.

The candidate envelope is exactly 1,444 octets:

| Offset | Width | Field |
|---:|---:|---|
| 0 | 240 | raw F1 header core |
| 240 | 1,120 | canonical X-Wing encapsulation |
| 1,360 | 4 | unsigned big-endian ciphertext length, exactly 80 |
| 1,364 | 80 | 64-octet plaintext plus 16-octet ChaCha20-Poly1305 tag |

`FreshAccountActivationChallengeIssuanceCore` is exactly 200 octets:

| Offset | Width | Field |
|---:|---:|---|
| 0 | 32 | `AccountId` |
| 32 | 48 | preliminary-authorization core digest |
| 80 | 32 | activation id |
| 112 | 32 | fresh challenge id |
| 144 | 48 | candidate challenge-envelope digest |
| 192 | 8 | `expires_at` |

The candidate SRAE challenge carrier remains exactly 5,227 octets: 16-octet
candidate prefix, raw 1,444-octet envelope, raw 200-octet issuance core, and
one complete 3,567-octet `ProvisioningChallenger` proof. The candidate-local
result/object/schema/digest/evidence tuple is
`0x0006 / 0x0006 / 0x0001 / 0x0006 / 0x0006`. These values are qualification
fixtures only and MUST NOT enter ordinary registries or dispatch tables.

Candidate fixture prefixes are:

```text
digest:  535241450001000100060001000000ce0006000000c8
TBS:     5352414500010002000600010000009e
proof:   53524145000100030006000100000ddf
carrier: 5352414500010006000600010000145b
```

The candidate issuance `ServiceEvidenceTbs` uses
`service_authority_suite_id = 0x8001`, evidence purpose `0x0006`, signer role
`ProvisioningChallenger = 0x0003`, and the exact environment/identity/keyset/
generation resolved from the pinned current challenger certificate. Its final
48 octets are the recomputed issuance-core digest. Thus the candidate service
suite is signed in SRAE's existing suite field and is never inferred from the
application or SRPA suite.

## Candidate SRBE registries and exact preimages

The isolated harness assigns the following candidate-only values so every
intermediate byte string is reproducible. They remain illegal in ordinary
registries and dispatch paths:

- SRBE protocol family/version: `0x0001 / 0x0002`;
- candidate application suite id: `0x8000`;
- object/schema/digest-purpose tuples: header
  `0x0001 / 0x0001 / 0x0001`, plaintext
  `0x0002 / 0x0001 / 0x0002`, and envelope
  `0x0003 / 0x0001 / 0x0003`;
- HPKE purpose: `0x0001 FreshAccountActivationChallenge`;
- AAD purpose: `0x0001 FreshAccountActivationChallengeHeader`;
- scope kind: `0x0001 InitialAccountActivation`;
- direction: `0x0003 NON_RELATIONSHIP_SCOPED`; and
- recipient key role: `0x0001 ProvisioningIdentityHpke`.

Each typed content digest is full SHA-384 over the accepted SRBE
`ObjectDigestFrame`: exact 16-octet prefix; big-endian candidate protocol
family, protocol version, and application-suite id; candidate digest purpose;
big-endian core length; then the exact core. The candidate frame prefixes and
fixed body fields are:

```text
header digest frame (268 bytes):
535242310001000100010001000000fc
0001000280000001000000f0 || header_core[240]

plaintext digest frame (92 bytes):
5352423100010001000200010000004c
000100028000000200000040 || plaintext[64]

envelope digest frame (1,472 bytes):
535242310001000100030001000005b0
0001000280000003000005a4 || envelope_core[1,444]
```

The exact 182-octet candidate `HpkeInfoFrame` is:

```text
535242310001000300020001000000a6
0001                                      # protocol_family
0002                                      # protocol_version
8000                                      # candidate application suite
0001                                      # fresh-activation HPKE purpose
0001                                      # InitialAccountActivation scope
InitialAccountActivationId[32]
0003                                      # NON_RELATIONSHIP_SCOPED
FreshAccountActivationChallengeId[32]
0001                                      # provisioning-identity HPKE role
recipient_hpke_key_id[32]
recipient_hpke_key_generation:u64
preliminary_authorization_core_digest[48]
```

The exact 72-octet candidate `HpkeAadFrame` is:

```text
53524231000100040001000100000038
0001                                      # protocol_family
0002                                      # protocol_version
8000                                      # candidate application suite
0001                                      # fresh-header AAD purpose
header_core_content_digest[48]
```

The sender and receiver construct those frames from trusted expected context.
The candidate suite/purpose fields never select their own algorithm, recipient
key, authority, or parser.

## Distinct provisioning-auth candidate family

The exact 368-octet response core is:

| Offset | Width | Field |
|---:|---:|---|
| 0 | 32 | `AccountId` |
| 32 | 48 | preliminary-authorization core digest |
| 80 | 32 | activation id |
| 112 | 32 | fresh challenge id |
| 144 | 48 | envelope digest |
| 192 | 48 | issuance-core digest |
| 240 | 48 | confidential plaintext-content digest |
| 288 | 48 | SRPV bundle digest |
| 336 | 8 | identity-binding revision |
| 344 | 8 | HPKE key generation |
| 352 | 8 | auth-keyset generation |
| 360 | 8 | `expires_at` |

The plaintext-content digest is the SHA-384 typed candidate digest of the exact
64-octet plaintext and appears nowhere before this signed response.

The exact 254-octet candidate TBS consists of a 16-octet prefix followed by:

```text
provisioning_auth_suite_id:u16
evidence_purpose:u16
signer_role:u16
protocol_family:u16
protocol_version:u16
verification_policy:u16
EnvironmentId[32]
AccountId[32]
InitialAccountActivationId[32]
ProvisioningIdentityId[32]
identity_binding_revision:u64
ProvisioningAuthKeysetId[32]
auth_keyset_generation:u64
verifier_profile_id:u16
response_core_digest[48]
```

The candidate proof is exactly 3,647 octets: 16-octet prefix, raw 254-octet
TBS, and the accepted 3,377-octet strict Ed25519-then-ML-DSA-65 component set.
The candidate response carrier is exactly 4,031 octets: 16-octet prefix, raw
368-octet response core, and complete proof.

Candidate fixture prefixes are:

```text
digest:  53525041000100010001000100000176000100000170
TBS:     535250410001000200010001000000ee
proof:   53525041000100030001000100000e2f
carrier: 53525041000100040001000100000faf
```

`SRPA` and every family-local `0x0001` above are candidate fixture bytes only.
This decision accepts the distinct evidence-family boundary and exact
qualification framing, not permanent magic or registry assignments.

For qualification, the SRPA TBS uses candidate-only provisioning-auth suite id
`0x8002`, sourced exclusively from the SRPA namespace. It does not use the
application suite id. The candidate family-local protocol family/version,
evidence purpose, signer role, and strict verification policy are each
`0x0001`. The exact candidate TBS preimage is therefore:

```text
535250410001000200010001000000ee
800200010001000100010001
EnvironmentId[32]
AccountId[32]
InitialAccountActivationId[32]
ProvisioningIdentityId[32]
identity_binding_revision:u64
ProvisioningAuthKeysetId[32]
auth_keyset_generation:u64
0001                                      # verifier profile
response_core_digest[48]
```

The signed response core binds the typed envelope digest, which binds candidate
application suite `0x8000`. SRAE service-authority suite `0x8001` is instead
bound by the separately verified raw issuance proof and the global challenge
ledger; the response does not pretend that an issuance-core digest contains
the service suite. Final validation requires both exact raw objects and their
expected suite namespaces.

## Closed fresh-purpose matrix

The candidate package contains exactly one legal application row:

- plaintext object/schema: fresh challenge plaintext / candidate schema 1;
- scope: `InitialAccountActivation` / exact `InitialAccountActivationId`;
- direction: `NON_RELATIONSHIP_SCOPED`;
- operation id: exact `FreshAccountActivationChallengeId`;
- recipient role: exact provisioning-identity HPKE role;
- recipient id/generation: exact SRPV tuple;
- recipient binding: exact preliminary-authorization core digest; and
- binding closure: exact raw preliminary result plus exact raw SRPV bundle.

The accepted 182-octet HPKE Info and 72-octet AAD constructions are rebuilt
from this trusted expected context; neither is carried or selected by
attacker-controlled suite/purpose bytes. All other purpose/object/scope/
direction/role combinations reject before HPKE setup, including existing-
account challenges, relationship epochs, invitations, provisioning successors,
and package encryption.

## Raw-child and authority closure

Every challenger, client, issuer, readiness, and final-CAS validation path MUST
receive exactly one raw canonical instance of each dependency applicable to its
stage: preliminary result; issued reservation result; creation intent and all
three accepted children; derived account-bound SRAA verifier; all four SRDS
capability-state leaves; revision-0 Genesis; SRPV bundle; pinned challenger
certificate and proof; current adopted checkpoint and proof; and the applicable
issuer certificate and proof. Each path parses, validates, recomputes, and
byte-compares the relevant typed digest, id, generation, expiry, and lineage
slots. Digest-only inputs, unrestricted resolvers, latest/current aliases,
same-width substitutions, and backend-selected replacement state grant no
authority.

The global typed challenge ledger binds one challenge id to exactly one
manifest, suite triple, header, Info, AAD, envelope, issuance proof, response,
and terminal outcome. It is not keyed by a tuple that would permit the same id
under another suite, purpose, or family. Required order is reserve/burn;
persist exact envelope; sign and persist issuance; validate issuance and the
still-current pinned certificate before open; open; sign and persist the exact
response; then readiness and final CAS. Changed bytes conflict. Certificate,
suite, manifest, expiry, or live-fence drift terminalizes the sole candidate
and never opens a replacement challenge slot. A successor checkpoint retaining
the exact pinned certificate and satisfying accepted lineage/currentness rules
is not drift. Checkpoint change terminalizes only when it removes or substitutes
that certificate, violates lineage/currentness, or otherwise fails the exact
validation predicates.

## Candidate suite namespaces and immutable manifest

The qualification manifest MUST carry three distinct opaque labels:

- `candidate_application_suite_label`, mapped only to harness-local
  `0x8000`, for Base-mode X-Wing, pinned HKDF-SHA-256,
  ChaCha20-Poly1305, SHA-384 framing, and exact Info/AAD behavior;
- `candidate_service_authority_suite_label`, mapped only to harness-local
  SRAE service-suite `0x8001`, for challenger issuance; and
- `candidate_provisioning_auth_suite_label`, mapped only to harness-local
  SRPA provisioning-auth suite `0x8002`, for the distinct strict-hybrid
  response proof.

No label or numeric value may stand for more than one namespace. The manifest
binds exact algorithm/draft identifiers, provider source/version/build hashes,
normalization and rejection behavior, all candidate family/registry values,
every fixed input/randomness value, and the digest of the complete vector set.
Suite or manifest drift after challenge reservation terminalizes the sole
candidate; it never reseals under the same operation id.

## Qualification gates

Positive vectors MUST cover every intermediate frame and digest, deterministic
sender randomness, encapsulation, ciphertext/tag, issuance core/TBS/proof/
carrier, plaintext digest, response core/TBS/proof/carrier, receiver output,
exact same-byte idempotent retry without rerunning randomized work, and a
successor checkpoint that retains the exact pinned challenger certificate.

Negative vectors and executable state-machine tests MUST cover wrong-but-known
Info/AAD/purpose/object/scope/direction/role/suite values; cross-family or
cross-namespace substitution; key/binding/generation drift; malformed,
trailing, low-order, noncanonical, tag-failing, or component-mixed inputs;
operation-id reuse with changed bytes or context; digest-only child
substitution; response-before-issuance; challenger-certificate substitution or
removal; cross-context replay after consumption; and any changed byte under an
exact-retry identity. A successor checkpoint retaining the exact pinned
certificate and an exact same-byte retry are not negative cases.

Provider assurance MUST pin and test X-Wing key/encapsulation parsing, X25519
canonical/low-order/all-zero handling, ML-KEM ciphertext failure, ChaCha tag
failure, Ed25519 strictness, ML-DSA encoding/context, deterministic sender and
receiver interoperability, normalized fail-closed errors, and live macOS,
Windows, and Android evidence.

Permanent allocation remains blocked until this complete package and the
separate numeric SRAE service-suite package pass review together. Until then,
the accepted candidate is development qualification evidence only: it creates
no protocol compatibility, production readiness, audited post-quantum,
hardware-possession, or challenger-non-collusion claim.

Focused post-edit byte-completeness, suite-namespace/authority, replay, and
cross-document review returned `SHIP`. Its findings about exact SRBE digest/
Info/AAD preimages, signed SRPA suite selection, and checkpoint/retry test
semantics are handled. No finding remains pending or rejected.

## Executable package checkpoint - 2026-07-21

`ref/m8-023-step3-frozen:tools/m8_019_f1_qualification` is the first provider-free executable skeleton
for this contract. It produces the exact structural F1 intermediates, ordered
artifact set, canonical compact JSON manifest, external package receipt, and
an `F1QV` convenience container. The vector-set preimage is:

```text
"sigrelay-m8-019-f1-vector-set-v1\0" ||
artifact_count:u32be ||
for each normalized relative POSIX UTF-8 path in bytewise sorted order:
  path_length:u32be || path || content_length:u64be || content
```

`MANIFEST.json` and `PACKAGE.sha384` are excluded from that set. The package
digest is SHA-384 over:

```text
"sigrelay-m8-019-f1-vector-package-v1\0" ||
manifest_length:u64be || exact_canonical_manifest || vector_set_preimage
```

The receipt remains outside its own preimage. Verification reconstructs the
deterministic expected artifacts and manifest and requires exact equality;
changing status, suite labels, evidence, algorithm claims, artifact order, or
any artifact byte and merely recomputing the receipt does not verify.

The present encapsulation, ciphertext/tag, and strict-component bytes are
public label-derived synthetic placeholders. They preserve exact slot sizes
and framing only; they are not supplied provider outputs, signatures, or
evidence that the TBS was signed. The manifest fixes the following gates to
`incomplete`: cryptographic provider integration, independent cross-provider
interoperability, native error normalization, live macOS/Windows/Android, the
complete closed-purpose negative matrix, raw authority closure, challenge
ledger/state-machine behavior, exact retry, and retained-certificate successor
behavior.

The provider audit keeps this work outside `native/libsignal_bridge`. The next
provider slice must pin and record source/version/checksum/features/build data,
execute X-Wing/ChaCha and strict Ed25519-plus-ML-DSA-65 rather than placeholders,
add an explicit pre-HPKE X25519 canonical/low-order/all-zero validator, normalize
ML-KEM and AEAD failures without an oracle, and compare an independent provider
path. Native Windows and on-device Android execution remain mandatory; a local
macOS Rust run alone is not cross-platform or cross-provider evidence.

Current local gates pass: `cargo fmt --check`, eight unit tests,
`cargo clippy --all-targets -- -D warnings`, release generation, release
verification, and `git diff --check`. An adversarial review found one mutable-
manifest claim hole and inaccurate placeholder/evidence wording; all findings
were fixed with regression tests. A follow-up correctness recheck returned
`SHIP`, with no pending or rejected findings. Permanent allocation remains
blocked by every incomplete evidence row and the separate numeric SRAE
service-suite package.

## Local Rust provider checkpoint - 2026-07-21

The harness now executes the approved local provider path instead of emitting
synthetic algorithm-shaped bytes. It deterministically derives one X-Wing
recipient key, consumes exactly one public 64-byte sender-randomness fixture,
seals and opens the exact F1 plaintext under the exact Info/AAD, and produces
the exact 1,120-byte encapsulation and 80-byte ciphertext/tag. It also signs and
strictly verifies each exact SRAE/SRPA TBS with pure Ed25519 followed by
deterministic empty-context ML-DSA-65.

The manifest binds HPKE Base mode; X-Wing KEM id `0x647a`;
`draft-ietf-hpke-pq-05` commit
`6433c8fce0b8b749dfc86c1095081a88698ccfab`;
`draft-irtf-cfrg-concrete-hybrid-kems-03` section 4.2; HKDF-SHA-256 id
`0x0001`; ChaCha20-Poly1305 id `0x0003`; pure Ed25519/RFC 8032; ML-DSA-65/
FIPS 204; and the exact Rust crate versions/features. Candidate suite
`0x8000` remains distinct from provider KEM id `0x647a`.

Before either provider parses X-Wing bytes, the harness validates the final
32-byte X25519 component of both the 1,216-byte public key and 1,120-byte
encapsulation. It rejects bit 255, values at or above `2^255 - 19`, and an
all-zero DH result under the accepted fixed `09 || 00^31` validation scalar.
Symmetric boundary and low-order tests cover both structures. Structurally
accepted ML-KEM, X25519, Info, AAD, ciphertext, and tag mutations normalize
without a distinct ML-KEM-decapsulation oracle; this is result normalization,
not a timing-equivalence claim.

The local Rust evidence row is intentionally `partial`, pending immutable
provider-source/checksum/license/build/toolchain provenance. Independent
provider, native/live-platform, authority, state/retry/checkpoint, and separate
numeric SRAE service-suite evidence remain incomplete. The adversarial review's
scalar, negative-matrix, explicit ML-DSA-context, claim-status, and exact-spec-
identifier findings were all fixed. Final verdict: `SHIP`, with no pending or
rejected findings. Twelve tests and all local gates pass.

## CIRCL cross-provider checkpoint - 2026-07-21

The independent `providers/go_circl` module pins Cloudflare CIRCL v1.6.1 and
shares no Rust framing helpers. It executes the exact PQ HPKE labeled derivation
from the public F1 IKM, imports the derived 32-byte X-Wing private seed, verifies
the 1,216-byte recipient key, opens Rust's 1,120-byte encapsulation and 80-byte
ciphertext under the frozen Info/AAD, and verifies both strict-hybrid proof
families. The reverse direction originates byte-identical HPKE and proof bytes;
Rust then independently opens the CIRCL envelope and applies strict Ed25519 and
empty-context ML-DSA-65 verification.

CIRCL's X25519 and Ed25519 primitives require wrapper checks to match the F1
boundary. The comparator rejects noncanonical/range/low-order X25519 suffixes
before provider parsing and rejects all eight compressed Edwards torsion
encodings in public-key and signature-`R` positions before CIRCL's valid-path
verification. Fifteen normalized negative results cover those cases plus
ML-KEM implicit rejection, AEAD/Info/AAD changes, component/tag/length drift,
TBS changes, and both signature components.

Cross-provider evidence is a separate acyclic package rather than a claim in
the base manifest. `CIRCL_RECEIPT.json` binds the exact base package digest and
receipt hash, ordered comparator source set, Go/CIRCL/module/license/runtime
provenance, ordered evidence-vector set, six directions, and fifteen negatives.
`RUST_VERIFICATION.json` binds that receipt and the exact byte/open/proof
outcomes. External `CROSS_PROVIDER.sha384` covers the complete preimage and
stays outside itself. Read-only verification rejects missing, extra, symlinked,
noncanonical, reordered, detached, rewritten, trailing, or cryptographically
invalid evidence. A fully re-receipted fake evidence package is rejected.

All offline Go and Rust gates pass, and fresh regeneration reproduces the base
and evidence packages byte-for-byte. Initial evidence review returned `REVISE`
because adjacent receipts were not bound; the separate v2 evidence package
fixed the blocker. Final recheck returned `SHIP`, with no pending or rejected
findings. This is partial darwin/arm64 interoperability evidence, not immutable
Rust build provenance, native FFI parity, live-platform evidence, or completion
of any authority/state/closed-purpose/service-suite gate.

## Local Rust build-content provenance checkpoint - 2026-07-21

The adjacent `providers/rust_local` evidence package content-addresses the exact
darwin/arm64 Rust qualification build. It binds the base package; fixed harness
and provenance sources; complete lock inventory; actual release dependency,
feature, target, profile, build-script, and proc-macro closure; lock-matching
registry archives and extracted sources; dependency licenses; selected tools,
SDK, OS, and allowlist-only environment; and the retained Mach-O binary. Two
clean locked offline builds must be byte-identical, after which the retained
binary verifies and regenerates the base package exactly. Strict verification
rebuilds and recomputes the chain without mutating evidence.

Initial review demonstrated that unbound `CARGO_ENCODED_RUSTFLAGS` could produce
a different binary while record and verify both accepted an under-described
environment. The hardened script now rejects ambient Cargo/Rust/profile/target/
compiler/linker overrides, seeds exact bound Cargo/Rust/linker paths, and
requires Cargo configuration to be absent at every searched source/Cargo-home
location. The original attack and config-injection regression now reject before
build. Final re-review returned `SHIP`; the blocker is handled and no finding is
pending or rejected.

This is unsigned local content provenance and same-host repeatability only. It
is not signed/timestamped build attestation, independent or cross-host
reproducibility, hermetic SDK/sysroot closure, native/live execution, or
production qualification. Those non-claims keep the overall provider/platform
evidence partial.

## Authority/state conformance checkpoint - 2026-07-21

The adjacent `authority_state` Rust companion is separately receipted and
requires the sibling base package to pass its full deterministic verifier before
generation or verification. It executes one exact F1 legal profile, rejects all
represented one-field/profile and initial manifest/suite mutations before any
provider call, uses exact verified base artifacts for the allocated envelope,
issuance, and response closure, and keeps prerequisites whose schemas are not
allocated here behind private non-serializable validated tokens.

The global ledger is keyed only by the fresh challenge id. Thirty-four executed
cases cover the required reserve/persist/witness/validate/open/respond order,
Reserved-phase later-operation rejection, exact retry without provider reruns,
context and terminal replay behavior, no replacement slot, manifest/suite/
fence/expiry drift, deterministic abstract checkpoint succession and high-water
rules, readiness-before-final-authorization ordering, and one atomic final
transaction over 17 modeled logical outputs plus the consumed/success ledger
record. Ambiguous completion recovers only when the caller, store, persisted
committed identity, winning head, authorization identity, and response agree
exactly and completely.

The first adversarial review returned `REVISE` with six findings. Fixes closed
the incomplete legal profile, label-only dependency model, weak checkpoint
model, split final-CAS outcome, syntactic-only base binding, and retry/order/
replay overclaims. A later recheck found and fixed incomplete ambiguous-success
agreement plus an overbroad transition-matrix label. Final verdict is `SHIP`;
all findings are handled and none remains pending or rejected.

This remains partial deterministic conformance. It does not allocate or qualify
readiness-proof or final-authorization-proof bytes, does not claim an exhaustive
phase-by-operation matrix, and supplies no native/live-platform or production
evidence. The base manifest therefore remains unchanged and incomplete.
