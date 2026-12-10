# M8-023 Crypto Wave 2 contract/seam map

> **Current v2 design.** [Spec §20](../../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
> supersedes the earlier ordinary-message authorship, sender-auth key and
> per-message signature rules discussed below. Ordinary v2 chat uses
> authenticated encryption and carries no transferable sender signature.
> Relay records can still link a stored message to the sending account.

## Authority and outcome

This read-only mapping used only:

- the exact owner-accepted v3 digest
  `511fd44e5e5df0dda2a9d1881967ab634bfaf7e1aed18e355ef95740c2c6ef06934a1f3eff232521d2d5b74dd158d3f3`;
- its closure in
  `project/handoffs/m8-023-requalification-v3-full-successor-closure-2026-07-30.md`;
- the accepted v3 schemas, metadata, and implementation under
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/`; and
- the existing Wave 1 foundation under
  `native/v2_dev_application_suite/`.

Three independent lanes mapped codec/authentication, HPKE/state, and
ABI/sequencing boundaries. Their reconciled outcome is:

- `SHIP` for a core-only first implementation worker;
- `REVISE` for any plan that exports randomized, secret-bearing, or stateful
  C operations before the separate state/ABI contract below is reviewed;
- no new owner protocol assignment or receiver-readiness carrier decision is
  needed for the first worker.

No runtime source, qualification artifact, device state, ordinary loader, or
release path changed during this mapping.

## Reconciled runtime topology

The runtime must own the exact append-only 181-row assignment. Wave 1 currently
owns the historical 179-row prefix and must add these independent registries:

- `request_protocol_family / M8_022_REQUEST_INBOX_HPKE / 0x8000`;
- `request_envelope_version / M8_022_REQUEST_ENVELOPE_V1 / 0x8000`.

Equal numeric values in these registries do not erase their namespaces.

The accepted authentication topology is exactly:

- 14 authenticated families;
- 29 positive typed instances;
- 37 ordered hybrid-proof slots.

Every authenticated accept path must bind:

- exact wrapper and signed-core identity;
- canonical typed core bytes and typed SHA-384 object digest;
- exact purpose, scope, scope ID, direction, signer role, keyset ID, and fixed
  generation `1`;
- strict Ed25519 **and** ML-DSA-65 verification in the assigned component
  order;
- exact proof count and order;
- recomputed child/predecessor graph links; and
- the terminal wrapper digest and byte-identical canonical re-encode.

Raw structural parsing, mathematical signature verification, or terminal
digest equality is never a complete verifier and must remain core-internal.
The established-envelope proof uses the direction's sender-auth keyset; the
head that introduces that keyset is authenticated by sender-control.

The accepted HPKE topology is exactly 28 instances:

- one sealed invitation;
- one bootstrap reply;
- 22 bootstrap-control carriers: two sender orientations times the exact
  eleven-content allowlist;
- two receive-key-possession challenges; and
- two established-epoch messages.

Every instance uses the assigned X-Wing Base-mode provider with HKDF-SHA-256
and ChaCha20-Poly1305, exact typed HPKE info/AAD frames, exact header and
recipient-key binding, exact direction/role map, exact bucket and cap, and
recomputed ciphertext/final-envelope digests. The established authenticated
envelope must contain the same HPKE instance; detached substitution rejects.

The four authenticated readiness objects remain covered. The accepted carrier
census transports only each sender's outgoing sender-readiness row. The
optional two receiver-readiness carriers remain unapproved and absent.

## Implementation sequence

1. Close the 181-row registry foundation and establish one leaf typed
   codec/object-digest pattern.
2. Extend the typed canonical codec and object-digest substrate in dependency
   order.
3. Add exact TBS topology and strict hybrid authentication internally.
4. Add complete authenticated wrappers and graph coupling.
5. Add pure HPKE frame/envelope codecs and the closed 28-instance resolver.
6. Add the reviewed provider layer with OS CSPRNG and private deterministic
   test injection.
7. Reconcile one aggregate opaque crypto-state format.
8. Add complete typed core operations.
9. Add one secret-safe per-operation C symbol at a time.
10. Run external conformance and adversarial review before release-excluded
    Dart/platform integration.

Runtime source and Cargo metadata must not read, include, or depend on the v3
qualification tree. Accepted bytes may be exercised only by an external
conformance gate.

## First bounded implementation worker

The smallest dependency-safe first worker is core-only:

- add the two accepted request registries and prove the exact append-only
  181-row census plus namespace separation;
- implement canonical `BootstrapPreludeSeedCore` as
  `construction_tuple || role_nonce || bootstrap_nonce`, exactly 72 bytes;
- implement its exact typed ObjectDigestFrame and SHA-384 digest;
- reject wrong tuple or type, zero nonce, reorder, truncation, extension,
  trailing bytes, and noncanonical re-encode;
- pin reviewed constant-byte and digest tests without importing qualification
  fixtures; and
- leave the FFI crate byte-for-byte unchanged and add no exported symbol,
  provider, RNG, secret state, Dart, loader, packaging, or release change.

Expected owned files are the core profile/registry/error/canonical modules, one
focused leaf-codec module, one focused typed object-digest module, core exports
and tests, and the core dependency/lock files only if SHA-384 is added.

This worker is deliberately smaller than the proposed whole-TBS or whole-HPKE
foundation alternatives. It closes the only authority drift first and proves
the reusable typed-codec/digest pattern before broadening the attack surface.

## State and secret-bearing ABI gate

Before any randomized, stateful, or secret-bearing export, separately review
and record:

1. one aggregate opaque state-blob domain/version, maximum size, exact key
   inventory, parse rules, forward-version and rollback rejection, atomic
   replacement, and zeroization;
2. per-symbol multi-input and multi-output pointer/length signatures without
   synthesizing an ABI request/response envelope;
3. pairwise overlap rejection, all-capacities-first preflight, atomic
   publication, and exact multiple-length-slot semantics;
4. zeroizing owned copies for state and secret input/output on success,
   failure, and panic;
5. error classification that maps attacker-visible canonical/authentication
   failures to `INVALID_CANONICAL_INPUT` and provider, OS-RNG, impossible
   invariant, or internal-state failures to `INTERNAL_FAILURE`;
6. exact state-bound accept semantics and which complete typed operations
   return their required digests; and
7. the invalid/unwritable/aliased output-length-pointer exception to the
   ordinary failure-zeroing rule.

The current single-input/single-output FFI helper and ordinary `Vec<u8>`
ownership remain valid only while no secret operation is exported. Handles
remain unauthorized. M8-025 still owns protected OS records, transition
sequencing, retry/outbox durability, replay/freeze policy, and crash recovery.

## Finding disposition

- **Handled by first worker:** Wave 1's expected 179-row authority drift.
- **Handled by slice ordering:** structural-TBS misuse, partial-verifier
  exposure, typed-digest namespace loss, signature component stripping,
  sender-control/sender-auth confusion, and qualification-fixture dependency.
- **Pending before secret-bearing ABI work:** aggregate state format,
  zeroization, multi-buffer atomicity, length semantics, and internal/provider
  error classification.
- **Rejected:** generic validator/digest/signature/HPKE C symbols, synthesized
  ABI framing, HPKE-only competing state blobs, receiver-readiness carrier
  expansion, and any ordinary/release enablement.

These pending ABI items do not block the core-only first worker.

## First worker outcome

The first core-only worker is complete and independently final `SHIP`:

- the runtime owns the exact historical 179-row prefix plus the two independent
  accepted v3 request registries;
- `BootstrapPreludeSeedCore` is an exact 72-byte typed codec;
- its typed ObjectDigestFrame is exactly 100 bytes and reproduces accepted P0
  SHA-384 digest `79762ab3bc4db0f3d2d67f48a9beb97a6745e431009876536cd3c9a7ae35010efe08a8f09b0cd4d1fce52c01588a6e65`;
- the FFI crate remains byte-for-byte unchanged and no export or ordinary path
  was added; and
- formatting, locked check/test, 29 core tests, 8 unchanged FFI tests, Clippy
  with warnings denied, locked release build, symbol inspection, and diff
  hygiene pass.

Initial adversarial review returned `REVISE` because the digest-frame body
parsed its independent `DigestPurpose` value through `ObjectType`. Equal numeric
values had concealed the namespace collapse. The focused repair now
encodes/parses the exact `DigestPurpose`, reports purpose mismatch precisely,
and tests detached prefix/purpose substitutions. Independent re-review returned
`SHIP`; no implementation finding remains pending or rejected.

Swapping the two arbitrary same-width nonzero nonce byte strings produces a
different syntactically valid typed core, not malformed syntax. Tests therefore
prove that the swapped core and digest cannot alias the reviewed value instead
of claiming the parser can infer which arbitrary nonce the caller intended.

## Second worker outcome

The next dependency-ordered core-only worker is complete and independently
final `SHIP`:

- `RequestAttemptBindingCore` is an exact 420-byte typed codec;
- its typed ObjectDigestFrame is exactly 448 bytes and reproduces accepted
  SHA-384 digest
  `8b3fc202d5b4827de32ea97cd272a8677e0110359c4f1a3431858579fb5ebeed1efbbd525191d6b3c0d56eed0afb49cd`;
- the independent request-family and request-version registries remain
  separate types despite both encoding as `0x8000`;
- all child IDs, the invitation nonce/replay ID, and four child digest domains
  remain type-separated;
- ObjectType and DigestPurpose are independently parsed and validated;
- 40 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, and diff hygiene pass; and
- independent adversarial review found no actionable issue or scope escape.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Secret-bearing ABI/state work remains stopped on the separate contract recorded
above.

The next bounded dependency-ordered slice is exact `ReplyAttemptBindingCore`
(`0x8007`) typed codec/object-digest support. It must bind the reviewed
`RequestAttemptBindingDigest` and preserve independent types for reply intent,
reply payload, responder prelude, and responder contribution commitments while
leaving FFI and all prohibited paths unchanged.

## Third worker outcome

The next dependency-ordered core-only worker is complete and independently
final `SHIP`:

- `ReplyAttemptBindingCore` is an exact 224-byte typed codec;
- its typed ObjectDigestFrame is exactly 252 bytes and reproduces accepted
  SHA-384 digest
  `08fab94502ac75b0a57cb0961b1015a3e18014a82373ee9a8e5b15c61d2380b9f1263a8f8fc4525994ac076a138e455d`;
- the first field reuses the reviewed `RequestAttemptBindingDigest`, while
  reply intent, reply payload, responder prelude, and responder contribution
  commitments remain pairwise type-separated;
- ObjectType and DigestPurpose are independently parsed and validated;
- 50 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, and diff hygiene pass; and
- independent adversarial review found no actionable issue or scope escape.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Secret-bearing ABI/state work remains stopped on the separate contract recorded
above.

The next bounded dependency-safe slice is exact fixed-size
`BootstrapReplyPublicKeyCommitmentCore` (`0x8027`) typed codec/object-digest
support. It should establish the assigned X-Wing public-key byte type plus
typed key ID/generation/nonce without adding a provider, private key, RNG,
HPKE operation, FFI symbol, or ordinary/release path.

## Fourth worker outcome

The fixed-size bootstrap-reply public-key commitment worker is complete and
independently final `SHIP`:

- `BootstrapReplyPublicKeyCommitmentCore` is an exact 1328-byte typed codec;
- its typed ObjectDigestFrame is exactly 1356 bytes and reproduces accepted
  SHA-384 digest
  `56bcac631bc04bf8d51f3b458f0da153557e1853b4cadc71fb8d381ca6234444a2bc8509f9b84b7818d0e00abde2ddbe`;
- invitation-attempt replay ID, bootstrap-reply key ID, fixed generation,
  public-key octets, and key nonce remain separate typed domains;
- generation is fixed to exactly `1`, with `0` and `2` rejected;
- the exact-width 1216-byte `XWingPublicKeyBytes` codec carrier explicitly
  makes no provider-level X25519/ML-KEM validity claim;
- the embedded accepted constant is byte-identical to the retained core
  artifact without introducing a runtime dependency on the qualification tree;
- 60 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, and diff hygiene pass; and
- independent adversarial review found no actionable issue or scope escape.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Provider-level X-Wing validation and secret-bearing ABI/state work remain
separate later gates.

The next bounded dependency-safe slice is exact variable-length
`ChatTextPayloadCommitmentCore` (`0x8028`) typed codec/object-digest support.
It must bind `ContentSchema::ChatTextV1`, a typed `LogicalPayloadId`, and an
exact `u32` payload length to `1..=16384` valid UTF-8 unpadded bytes. It must
reject length mismatch, invalid UTF-8, empty/oversized payloads, padding, and
trailing data while leaving encryption, buckets/padding, provider/state, FFI,
and ordinary/release paths unchanged.

## Fifth worker outcome

The variable-length chat-text payload commitment worker is complete and
independently final `SHIP`:

- `ChatTextPayloadCommitmentCore` binds the exact approved construction tuple,
  `ContentSchema::ChatTextV1`, a typed nonzero `LogicalPayloadId`, an exact
  big-endian `u32` payload length, and `1..=16384` unpadded valid UTF-8 octets;
- the accepted vector is exactly 51 core bytes and 79 typed ObjectDigestFrame
  bytes and reproduces SHA-384 digest
  `3003c85098bbabd6586504dbe832c94e2243f788416ebfeed7660a5c0853b233d609d2ea26ee7c8df31854e20aa7028c`;
- constructor and parser enforce the same byte-length and UTF-8 invariants,
  reject padding/trailing data and wrong lengths before copying payload bytes,
  and preserve original UTF-8 bytes without normalization or rewriting;
- an initial `REVISE` finding caught future registry widening: typed parsing
  alone did not permanently require the exact `ChatTextV1` arm. The repair
  independently checks that arm and returns a deliberate expected/actual
  schema error for any future assigned alternative;
- 73 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, retained-vector comparison, and diff hygiene pass; and
- final independent re-review found no remaining issue or scope escape.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Encryption, buckets/padding, provider/state, qualification fixtures,
ordinary/release paths, and receiver-readiness expansion remain untouched.

The next bounded dependency-safe slice is exact branch-bound
`PublicKeyMaterialCommitmentCore` (`0x8029`) typed codec/object-digest support:
X-Wing material is exactly 1,216 octets and hybrid-signing material is exactly
1,988 octets, each with its own typed logical identifier, fixed generation
`1`, and exact `u32` material-length binding. Provider-level mathematical key
validation, private keys, RNG, HPKE/signature operations, state, and FFI remain
separate later gates.

## Sixth worker outcome

The branch-bound public-key-material slice is complete and independently final
`SHIP`:

- `PublicKeyMaterialCommitmentCore` binds the exact material-kind discriminator
  to a typed logical X-Wing key ID or distinct typed hybrid-signing keyset ID,
  fixed generation `1`, exact `u32` material length, and complete public bytes;
- the X-Wing branch is exactly 1,270 core bytes and 1,298 typed
  ObjectDigestFrame bytes, reproducing accepted SHA-384
  `6c044059c78acda113837caa6ed754a2d13516a00c2ea8e409b43d82504b5c90dc66e0765ff263def206bbc1cb471781`;
- the hybrid-signing branch is exactly 2,042 core bytes and 2,070 typed
  ObjectDigestFrame bytes, reproducing accepted SHA-384
  `6c0c6b59fe0bf67f4ed7271bb57b88c96f3a6b47d438fd348162cc71c1ecbb686b086c6a99cf0f967e5790622de68161`;
- codec carriers deliberately validate only exact width and byte preservation;
  provider component/tag and mathematical validity remain unclaimed;
- 84 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, exact retained-vector comparison, and diff hygiene pass;
  and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, state, qualification
fixtures, ordinary/release paths, and receiver-readiness expansion remain
untouched.

The next bounded dependency-safe slice is exact fixed-size
`RequestSealTargetCore` (`0x8000`) typed codec/object-digest support: distinct
typed request-target and request-seal-key IDs, fixed generation `1`, exactly
1,216 width-validated X-Wing public-key octets, and a distinct nonzero target
nonce. Provider validity, private keys, RNG, HPKE operations, state, and FFI
remain separate later gates.

## Seventh worker outcome

The request-seal-target slice is complete and independently final `SHIP`:

- `RequestSealTargetCore` is exactly 1,320 bytes with no embedded construction
  tuple: typed request-target ID, typed request-seal-key ID, fixed generation
  `1`, exactly 1,216 width-validated X-Wing public-key octets, and a distinct
  nonzero target nonce;
- its typed ObjectDigestFrame is exactly 1,348 bytes and binds the approved
  profile tuple, object/schema, independent digest purpose, 1,332-byte body,
  and 1,320-byte core;
- it reproduces accepted SHA-384
  `68ba4105816b6e58221da104b24046a87c101ed097c16432ef032f9cc6ba07631200363d5bade10d286140ea1abea092`;
- the exact-width public-key carrier deliberately proves only width and byte
  preservation, not provider/component or mathematical validity;
- 93 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, exact retained-vector comparison, and diff hygiene
  pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, state, qualification
fixtures, ordinary/release paths, and receiver-readiness expansion remain
untouched.

The next bounded dependency-safe slice is exact fixed-size
`AuthenticatedInvitationCapabilityCore` (`0x8001`) typed codec/object-digest
support. Its exact 2,190-byte core binds typed environment/capability IDs,
`RequestSealTargetCore` digest, invitation-auth keyset ID and generation `1`,
1,988 width-validated hybrid-signing public-key octets, a strict nonempty
issued/expiry interval, exact single-active-attempt policy, and a capability
nonce. Provider validity, private keys, RNG, authentication operations, state,
and FFI remain separate later gates.

## Eighth worker outcome

The authenticated-invitation-capability slice is complete and independently
final `SHIP`:

- `AuthenticatedInvitationCapabilityCore` is exactly 2,190 bytes with no
  embedded construction tuple: typed environment ID, invitation-capability ID,
  typed `RequestSealTargetCore` digest, invitation-auth keyset ID, fixed
  generation `1`, exactly 1,988 width-validated hybrid-signing public-key
  octets, typed issued/expiry timestamps, exact
  `SINGLE_ACTIVE_ATTEMPT = 0x8600`, and a distinct nonzero capability nonce;
- the interval is strictly nonempty and ordered as `issued_at < expires_at`;
  the public-key carrier deliberately proves only width and byte preservation,
  not component or mathematical provider validity;
- its typed ObjectDigestFrame is exactly 2,218 bytes and reproduces accepted
  SHA-384
  `54fc7a3967d1aa006ed0876daa2d781e5d62dc818562dc434e5bec4f3d9c088efa242b9a09da6e0ba57e1dbdf30a639e`;
- 105 core and 8 unchanged FFI tests, locked check/release build, formatting,
  warning-free Clippy, exact retained-vector comparison, and diff hygiene
  pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, state, qualification
fixtures, ordinary/release paths, and receiver-readiness expansion remain
untouched.

The next bounded dependency-safe slice is exact fixed-size
`V2BootstrapInvitationCore` (`0x8004`) typed codec/object-digest support. Its
exact 2,898-byte core binds typed invitation/replay identity, the capability
digest, embedded prelude-seed and bootstrap-reply-key-commitment cores plus
their recomputed typed digests, and the exact initiator bootstrap-control
receive-key commitment. The control key binds initiator role, typed key ID,
generation `1`, exactly 1,216 X-Wing public-key octets, and a distinct key
nonce. Provider validity, private keys, RNG, HPKE operations, state, and FFI
remain separate later gates.

## Ninth worker outcome

The bootstrap-invitation slice is complete and independently final `SHIP`:

- `V2BootstrapInvitationCore` is exactly 2,898 bytes with no embedded
  construction tuple: typed invitation nonce, invitation-attempt replay ID,
  capability digest, exact embedded prelude-seed and bootstrap-reply-key-
  commitment cores plus their typed digests, and the exact initiator
  bootstrap-control receive-key commitment;
- both embedded child digests are recomputed through their exact typed
  ObjectDigestFrames and detached child/digest substitution rejects;
- the control key binds exactly initiator role, typed nonzero key ID, fixed
  generation `1`, exactly 1,216 width-validated X-Wing public-key octets, and a
  distinct nonzero key nonce; the carrier proves only width and byte
  preservation, not provider validity;
- its typed ObjectDigestFrame is exactly 2,926 bytes and reproduces accepted
  SHA-384
  `7fd851fec3e6fb8e97984ed3d1f34763214e25f125b7af2ca142198b758e9fdbdb89a0d375b63a44141eaa3bebb3def9`;
- 105 existing core unit tests, 8 focused invitation integration tests, 8
  unchanged FFI tests, locked check/release build, formatting, warning-free
  Clippy, exact retained-vector comparison, and diff hygiene pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, state, qualification
fixtures, ordinary/release paths, and receiver-readiness expansion remain
untouched.

The next bounded dependency-safe slice is exact fixed-size
`SealedInvitationHeaderCore` (`0x8005`) typed codec/object-digest support. Its
exact 190-byte core binds the approved construction tuple, typed invitation
attempt and request-target IDs, typed capability and request-seal-target
digests, a strict client-created/capability-expiry interval, exact plaintext
length `2,898`, and the exact smallest fitting 4,096-byte payload bucket.
Provider operations, HPKE, state, and FFI remain separate later gates.

## Tenth worker outcome

The sealed-invitation-header slice is complete and independently final `SHIP`:

- `SealedInvitationHeaderCore` is exactly 190 bytes and binds the approved
  construction tuple, distinct typed nonzero invitation-attempt and request-
  target IDs, typed capability and request-seal-target digests, and distinct
  typed client-created and capability-expiry timestamps with strict
  `client_created_at < capability_expires_at`;
- plaintext length is exactly the 2,898-byte
  `V2BootstrapInvitationCore::ENCODED_LEN`, and the only accepted payload
  bucket is the exact smallest fitting `PayloadBucket::Bytes4096` after the
  assigned AEAD-tag allowance; smaller, larger, and unknown buckets reject;
- its typed ObjectDigestFrame is exactly 218 bytes and reproduces accepted
  SHA-384
  `276c65eea76c574ac50115f4cbb311c9e1ff85ec56ad53291ae54b08be28803cb6bfe29a3157473985b17e8f2d18105a`;
- 105 existing core unit tests, 9 focused sealed-header integration tests, 8
  retained invitation integration tests, 8 unchanged FFI tests, locked
  check/release build, formatting, warning-free Clippy, exact retained-vector
  comparison, and diff hygiene pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, state, qualification
fixtures, ordinary/release paths, and receiver-readiness expansion remain
untouched. The separate secret-bearing ABI/state gate remains pending outside
this slice.

The next bounded dependency-safe slice is exact fixed-size
`BootstrapReplyHeaderCore` (`0x8008`) typed codec/object-digest support. Its
exact 222-byte core binds the approved construction tuple, typed invitation-
attempt ID, typed request- and reply-attempt-binding digests, typed reply-intent
and bootstrap-reply-key IDs, fixed key generation `1`, a distinct typed reply
deadline, exact plaintext length `9,622`, and the exact smallest fitting
16,384-byte payload bucket after the assigned AEAD-tag allowance.
`BootstrapReplyPayloadCore`, provider operations, HPKE, state, and FFI remain
separate later gates.

## Eleventh worker outcome

The bootstrap-reply-header slice is complete and independently final `SHIP`:

- `BootstrapReplyHeaderCore` is exactly 222 bytes and binds the approved
  construction tuple, distinct typed nonzero invitation-attempt ID, request-
  and reply-attempt-binding digests, reply-intent ID, and bootstrap-reply-key
  ID;
- bootstrap-reply-key generation is fixed to `1`, while the distinct typed
  reply deadline preserves the complete assigned `u64` without inventing
  additional timing semantics;
- plaintext length is exactly `9,622`, and the only accepted payload bucket is
  the exact smallest fitting `PayloadBucket::Bytes16384` after the assigned
  16-byte AEAD-tag allowance;
- its typed ObjectDigestFrame is exactly 250 bytes and reproduces accepted
  SHA-384
  `2b55be6b80dfb379cbd27d0dc9a35d14fa87b7afec7a1700140473c3442de0f781a1368a15b491c7667a52e92da5eaa2`;
- 105 existing core unit tests, 9 focused reply-header integration tests, 17
  retained core integration tests, 8 unchanged FFI tests, locked check/release
  build, formatting, warning-free Clippy, exact retained-vector comparison,
  and diff hygiene pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
`BootstrapReplyPayloadCore`, providers, private keys, RNG, HPKE/signature
operations, state, qualification fixtures, ordinary/release paths, and
receiver-readiness expansion remain untouched. The separate secret-bearing
ABI/state gate remains pending outside this slice.

The next bounded dependency-safe slice is exact fixed-size
`ResponderContributionCommitmentSeedCore` (`0x8003`) typed codec/object-digest
support. Its exact 5,482-byte core binds the approved construction tuple,
typed responder identity/nonces, two direction-distinct hybrid control-keyset
commitments, the incoming relationship-direction context, and the exact
responder bootstrap-control receive-key commitment. Public-key carriers remain
width-only; provider operations, signatures, HPKE, state,
`BootstrapReplyPayloadCore`, and FFI remain separate later gates.

## Twelfth worker outcome

The responder-contribution commitment-seed slice is complete and independently
final `SHIP`:

- `ResponderContributionCommitmentSeedCore` is exactly 5,482 bytes and binds
  the approved construction tuple; distinct typed responder role nonce,
  contribution ID/nonce, outgoing sender-control keyset, incoming
  relationship-direction context, incoming receive-control keyset, and
  responder bootstrap-control receive-key commitment;
- both hybrid keysets and the X-Wing key use fixed generation `1`, while the
  bootstrap-control commitment fixes exact phase role `RESPONDER`;
- its typed ObjectDigestFrame is exactly 5,510 bytes and reproduces accepted
  SHA-384
  `5cfeb4d2dbc51f06d0c507456ef4c40068181bdab66b2a773c6e23c4f68c2cba3bfd24543173048c2ee479f4ba44ad4b`;
- the two 1,988-byte hybrid-signing carriers and one 1,216-byte X-Wing carrier
  deliberately prove only exact width and byte preservation, not component or
  mathematical provider validity;
- 105 core unit tests, 6 focused responder-contribution integration tests, 26
  retained core integration tests, 8 unchanged FFI tests, locked check/release
  build, formatting, warning-free Clippy, exact retained-vector comparison,
  and diff hygiene pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
`BootstrapReplyPayloadCore`, providers, private keys, RNG, HPKE/signature
operations, state, qualification fixtures, ordinary/release paths, and
receiver-readiness expansion remain untouched. The separate secret-bearing
ABI/state gate remains pending outside this slice.

The next bounded dependency-safe slice is exact fixed-size
`BootstrapPreludeCore` (`0x800B`) typed codec/object-digest support. Its exact
168-byte core contains the reviewed 72-byte `BootstrapPreludeSeedCore` plus
distinct typed request- and reply-attempt-binding digests. Both accepted P0
and P1 instances have exact 196-byte frames and digests
`d7172d34b1aeb68286cf78a3f6e01f238e96fbdd347d5bfb22a7c86c8fc8f8836021abf03881d4cfc686cc98114bee42`
and
`bd7b31c4b1aaaab31d65e4b80de600f9bef418a8cf7f83ae728c6c67c27d20204f626957a10202129b85e8c5eee6c659`.
Provider operations, signatures, HPKE, state, `BootstrapReplyPayloadCore`, and
FFI remain separate later gates.

## Thirteenth worker outcome

The bootstrap-prelude slice is complete and independently final `SHIP`:

- `BootstrapPreludeCore` is exactly 168 bytes: the exact reviewed 72-byte
  `BootstrapPreludeSeedCore` followed by distinct typed request- and
  reply-attempt-binding digests;
- both accepted P0 and P1 cores parse and canonically re-encode without
  rewriting, while same-width request/reply substitution remains parseable but
  Rust-type, encoded-value, and digest-distinct;
- each typed ObjectDigestFrame is exactly 196 bytes and reproduces accepted
  SHA-384 digests
  `d7172d34b1aeb68286cf78a3f6e01f238e96fbdd347d5bfb22a7c86c8fc8f8836021abf03881d4cfc686cc98114bee42`
  and
  `bd7b31c4b1aaaab31d65e4b80de600f9bef418a8cf7f83ae728c6c67c27d20204f626957a10202129b85e8c5eee6c659`;
- 105 core unit tests, 9 focused bootstrap-prelude integration tests, 32
  retained core integration tests, 8 unchanged FFI tests, locked check/release
  build, formatting, warning-free Clippy, independent exact P0/P1
  retained-vector comparison, and diff hygiene pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, state,
`BootstrapReplyPayloadCore`, qualification fixtures, ordinary/release paths,
and receiver-readiness expansion remain untouched. The separate secret-bearing
ABI/state gate remains pending outside this slice.

The next bounded dependency-safe slice is exact fixed-size
`BootstrapInstanceCore` (`0x800C`) typed codec/object-digest support. Its exact
300-byte core binds the construction tuple, typed bootstrap-instance ID,
ordered P0/P1 phase roles, role nonces, typed bootstrap-prelude digests, and
typed request/reply bindings. It must enforce distinct exhaustive phase roles,
strict unsigned ordering of
`role_nonce[32] || bootstrap_prelude_core_content_digest[48]`, and rejection
of equal tuples, role nonces, or prelude digests. Its accepted frame is exactly
328 bytes with SHA-384
`fd3d033023bbb3490d9dda5a7be28f132c3db5f5f1070de4b654a887dc0515912ad27df9f855288b6e1e60c101f9467c`.
Provider operations, signatures, HPKE, state, `BootstrapReplyPayloadCore`, and
FFI remain separate later gates.

## Fourteenth worker outcome

The bootstrap-instance slice is complete and independently final `SHIP`:

- `BootstrapInstanceCore` is exactly 300 bytes and binds the approved
  construction tuple, typed bootstrap-instance ID, exact exhaustive phase-role
  pair, role nonces, typed ordered P0/P1 bootstrap-prelude digests, and
  distinct request/reply attempt-binding digests;
- P0 owns the strict lower unsigned
  `role_nonce[32] || bootstrap_prelude_core_content_digest[48]` tuple, while
  equal tuples, equal role nonces, or equal prelude digests reject;
- its typed ObjectDigestFrame is exactly 328 bytes and reproduces accepted
  SHA-384
  `fd3d033023bbb3490d9dda5a7be28f132c3db5f5f1070de4b654a887dc0515912ad27df9f855288b6e1e60c101f9467c`;
- initial adversarial review returned `REVISE` because simple role inequality
  would silently widen if a future phase-role assignment were appended. The
  focused repair uses a wildcard-free exact-pair match, so future enum widening
  becomes a compiler-visible review point. Final re-review returned `SHIP` and
  no actionable, pending, or rejected finding remains; and
- 105 core unit tests, 11 focused bootstrap-instance integration tests, 41
  retained core integration tests, 8 unchanged FFI tests, locked check/release
  build, formatting, warning-free Clippy, independent exact 300/328/48-byte
  retained-vector replay, and diff hygiene pass.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, authenticated wrappers,
state, `BootstrapReplyPayloadCore`, qualification fixtures, ordinary/release
paths, and receiver-readiness expansion remain untouched. The separate
secret-bearing ABI/state gate remains pending outside this slice.

The next bounded dependency-safe slice is exact fixed-size `ContributionCore`
(`0x800D`) typed codec/object-digest support for both accepted P0 and P1
instances. Each core is exactly 4,390 bytes and binds the construction tuple,
typed bootstrap-instance ID, ordered P0/P1 prelude digests, exact transcript
role, typed contribution ID/nonce, request/reply bindings, the role-derived
outgoing direction and sender-control hybrid keyset commitment, and the
opposite incoming direction/context and receive-control hybrid keyset
commitment. Each accepted frame is exactly 4,418 bytes with SHA-384
`08977ef4cc64b706a026679dc2355da39b672dd6823989b62c4560626007fa0478e9f6cc6352d51bd528d6441cd63c8a`
or
`a81ed286182faea990f2ee839d69a0b36626468cb64530949de66f9e6d927c5aa43f05f25e710bea9ef4d5ae2569ca1c`.
The 1,988-byte hybrid-signing public-key fields remain width-only. Providers,
signatures, authenticated wrappers, HPKE, state, `BootstrapReplyPayloadCore`,
and FFI remain separate later gates.

## Fifteenth worker outcome

The contribution slice is complete and independently final `SHIP`:

- `ContributionCore` is exactly 4,390 bytes and preserves the approved
  construction tuple, typed bootstrap-instance ID, ordered P0/P1 prelude
  digests, exact transcript role, typed contribution ID/nonce, distinct
  request/reply bindings, and the role-derived outgoing/incoming direction and
  keyset commitments;
- a wildcard-free exhaustive role/direction match accepts only
  `P0/P0ToP1Relationship/P1ToP0Relationship` and
  `P1/P1ToP0Relationship/P0ToP1Relationship`, while non-relationship, swapped,
  same-direction, and cross-registry values reject;
- both keyset generations remain fixed to `1`, while the two 1,988-byte
  hybrid-signing public-key carriers remain exact-width and byte-preserving
  without any provider-validity claim;
- the exact 4,418-byte P0/P1 ObjectDigestFrames reproduce SHA-384
  `08977ef4cc64b706a026679dc2355da39b672dd6823989b62c4560626007fa0478e9f6cc6352d51bd528d6441cd63c8a`
  and
  `a81ed286182faea990f2ee839d69a0b36626468cb64530949de66f9e6d927c5aa43f05f25e710bea9ef4d5ae2569ca1c`;
- 105 core unit tests, 11 focused contribution integration tests, 52 retained
  core integration tests, 8 unchanged FFI tests, locked check/release build,
  formatting, warning-free Clippy, independent exact P0/P1 retained-vector
  replay, and diff hygiene pass; and
- independent adversarial review returned `SHIP` with no actionable, pending,
  or rejected findings.

The FFI source remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.
Providers, private keys, RNG, HPKE/signature operations, authenticated wrappers,
state, `BootstrapReplyPayloadCore`, qualification fixtures, ordinary/release
paths, and receiver-readiness expansion remain untouched. The separate
secret-bearing ABI/state gate remains pending outside this slice.

The next bounded dependency-safe slice is exact fixed-size
`InvitationPossessionProofInputCore` (`0x800A`) typed codec/object-digest
support. Its exact 400-byte core binds the authenticated invitation capability,
request/reply attempt bindings, responder prelude and contribution
commitments, typed bootstrap-reply key ID and public-key commitment, typed
bootstrap-instance ID, the approved construction tuple, capability expiry, and
typed invitation-attempt replay ID in their assigned order. Its accepted frame
is exactly 428 bytes with SHA-384
`8fcb94af532557d3fec052c3bfc4927b62709da42915131b32feb3a3976bf0a9e8723e72bdeb3b5841b7c89ce059f78e`.
Signing, the authenticated proof wrapper, providers, HPKE, state,
`BootstrapReplyPayloadCore`, and FFI remain separate later gates.

### Slice 16 pre-implementation blocker

The slice-16 worker and two independent read-only reviews found that the
accepted v3 schema assigns completed `BootstrapPreludeCore` and
`ContributionCore` digests while the accepted generator/vector emits the two
responder seed-commitment digests instead. The retained digest above therefore
must not be implemented until the project owner chooses the semantic contract.

Exact evidence, options, blast radius, and the recommended completed-core
append-only successor are recorded in
`project/handoffs/m8-023-invitation-possession-proof-digest-domain-blocker-2026-07-30.md`.
Crypto Wave 2 is stopped at this gate; existing slices through
`ContributionCore` remain independently `SHIP`.

### Slice 16 blocker resolution — 2026-08-01

The project owner approved completed-core Option A on 2026-07-30, the full append-only
v4 successor is independently final `SHIP`, and the project owner separately accepted
its exact canonical owner digest
`f9addb4acf3fdd9bf8ddbf50a8753a4d991e13a15b42aa1724c2effe606549fdb1fc7544a1deff9d005dcb114b96e41d`
on 2026-08-01. The separate owner decision is recorded in
`project/handoffs/m8-023-requalification-v4-owner-acceptance-2026-08-01.md`.

The historical blocker above is therefore closed only through the accepted v4
successor. Slice 16 must implement the exact 400-byte v4
`InvitationPossessionProofInputCore`, its exact 428-byte typed
ObjectDigestFrame, and SHA-384
`f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`.
The fields at offsets `144..192` and `192..240` bind completed
`BootstrapPreludeCore` and `ContributionCore` digest domains. The v3
seed-domain digest `8fcb94af...59f78e` remains immutable predecessor evidence
and is forbidden as runtime authority.

This resolution unlocks only the bounded core codec/object-digest slice.
Signing, authenticated wrappers, providers, private keys, RNG, HPKE, state,
`BootstrapReplyPayloadCore`, FFI, qualification mutation, ordinary/release
paths, and receiver-readiness expansion remain separate locked gates.

## Sixteenth worker outcome

The v4 `InvitationPossessionProofInputCore` slice is complete and independently
final `SHIP`:

- the core is exactly 400 bytes and preserves the normative order of the five
  typed child digests, reply-key ID, reply-public-key-commitment digest,
  bootstrap-instance ID, approved construction tuple, capability expiry, and
  invitation-attempt replay ID;
- the disputed child fields use distinct completed `BootstrapPreludeCore` and
  `ContributionCore` digest domains rather than the forbidden v3 seed domains;
- the typed ObjectDigestFrame is exactly 428 bytes and reproduces accepted v4
  SHA-384
  `f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`;
- the focused regression suite reconstructs the exact forbidden v3 core and
  digest `8fcb94af...59f78e`, proves it remains structurally parseable but digest-
  distinct, and covers the complete frame profile/schema/type/purpose/length
  negative boundary;
- external conformance matches the accepted v4 core, frame, and digest bytes
  exactly without introducing a runtime or Cargo dependency on qualification
  fixtures; and
- formatting, locked check/test, 105 core unit tests, 71 core integration
  tests including eight focused slice tests, eight unchanged FFI tests,
  warning-free Clippy, locked release build, symbol/reference inspection, and
  diff hygiene pass.

The initial adversarial review returned `REVISE` for two test-only gaps: the
wrong historical prelude-seed constant and incomplete focused frame-prefix
negatives. Both are handled. Final re-review returned `SHIP`; no finding is
pending or rejected. FFI remains byte-for-byte unchanged at SHA-384
`f125947bf5c23a7ae4c112cb3721a15970209b0bb69473ce1f45441b0c0fb1af75147e27d2023b2fb1e8c2b4a79dac93`.

Signing, authenticated wrappers, providers, private keys, RNG, HPKE, state,
`BootstrapReplyPayloadCore`, FFI, qualification mutation, ordinary/release
paths, and receiver-readiness expansion remain untouched. Before broadening
into implementation-sequence item 3, run a fresh read-only dependency/seam
review that selects the smallest exact TBS/authentication slice against only
the accepted v4 closure and this reviewed core foundation.

## Seventeenth worker contract

The fresh read-only dependency/seam review is complete. Three independent
lanes converge on `SHIP` for one provider-free, core-only next slice: the exact
152-byte typed `InvitationPossessionProofSignatureTbsFrame` construction and
caller-expected context validation. The complete contract, negative matrix,
owned files, gates, and finding disposition are recorded in
`m8-023-invitation-possession-tbs-slice-contract-2026-08-01.md`.

The slice recomputes the accepted v4 signed-core digest internally and binds
caller-selected typed invitation-attempt and invitation-auth-keyset context. It
must not let parsed bytes choose authority and must not claim authentication.
Signature components, cryptographic verification, wrappers, providers,
private keys, RNG, state, FFI, qualification mutation, ordinary/release paths,
`BootstrapReplyPayloadCore`, and receiver-readiness expansion remain locked.

## Seventeenth worker outcome

The exact invitation-possession TBS slice is complete and independently final
`SHIP`:

- `InvitationPossessionProofSignatureTbsFrame` is exactly 152 bytes and uses
  signed-core object `0x800A`, the complete fixed invitation-possession tuple,
  and the exact accepted v4 content digest;
- construction recomputes the typed signed-core digest internally;
- validation reconstructs the complete caller-expected typed invitation-
  attempt, invitation-auth-keyset, generation, and signed-core context before
  byte equality, so parsed bytes never select authority;
- the API explicitly makes no authentication claim and adds no signature
  component, public-key, provider, wrapper, state, or ABI surface;
- exact external v4 replay passes at SHA-384
  `055f488f59ca9bc066e0a587f6a83ae59d4d8626f32989f6e0d1faf432e2e2dbae36ce1804153602c75049c11a3e5e35`;
  and
- formatting, locked check/test, 105 core unit tests, 81 core integration tests
  including ten focused slice tests, eight unchanged FFI tests, warning-free
  Clippy, locked release build, unchanged FFI SHA-384, empty exported-symbol
  census, and diff/reference hygiene pass.

Independent adversarial review returned `SHIP` with zero findings: none are
pending, rejected, or handled. The next move is a fresh read-only review of the
strict hybrid-auth component/provider boundary before any further item-3 code
change. Signing, cryptographic verification, authenticated wrappers, providers,
private keys, RNG, HPKE, state, FFI, qualification mutation, ordinary/release
paths, `BootstrapReplyPayloadCore`, and receiver-readiness expansion remain
locked.

## Eighteenth worker contract

The strict hybrid-auth component/provider-boundary review is complete. Three
independent lanes converge on `SHIP` for one provider-free core slice: the
exact opaque 3,377-byte `HybridSignatureSet` codec. The complete contract,
negative matrix, owned files, and non-goals are recorded in
`m8-023-hybrid-signature-set-slice-contract-2026-08-01.md`.

The same review found a future provider-assurance gap between the retained v4
Rust helper and CIRCL's explicit Ed25519 canonical/small-order point checks.
That separate gate is recorded in
`m8-023-strict-hybrid-provider-parity-gate-2026-08-01.md`. It blocks future
public-material validation and cryptographic verification, not the exact opaque
component codec, and changes no accepted positive byte or owner digest.

Slice 18 must preserve arbitrary component payload bytes, including tag-correct
all-zero/invalid signatures, while enforcing only exact width and fixed tags.
It must expose no public component constructor/getter, provider, verification,
wrapper, key lookup, state, ABI, qualification mutation, or ordinary/release
surface.

## Eighteenth worker outcome

The exact opaque `HybridSignatureSet` codec is complete and independently
final `SHIP`:

- exact 3,377-byte width, fixed tags `0x0001` and `0x0002` at offsets `0` and
  `66`, and opaque payload preservation are enforced without mathematical or
  authentication claims;
- the accepted v4 component block replays byte-identically at SHA-384
  `1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb`;
- formatting, locked check/test, 105 core unit tests, 87 core integration tests
  including six focused tests, eight unchanged FFI tests, warning-free Clippy,
  locked release build, unchanged FFI SHA-384, empty release symbol census,
  external replay, and diff/reference hygiene pass; and
- independent adversarial review returned `SHIP` with zero findings: none are
  pending, rejected, or handled.

The next move is a fresh read-only correction/seam review for the separately
recorded Rust/CIRCL Ed25519 canonicality-parity gate before any public-material
validator or strict hybrid provider code is authorized. Signing, wrappers,
state, ABI, qualification mutation, and ordinary/release paths remain locked.
