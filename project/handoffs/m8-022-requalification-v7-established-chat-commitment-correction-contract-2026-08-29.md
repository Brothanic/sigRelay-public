# M8-022 requalification v7 established-chat commitment correction contract

## Status and scope

- Disposition: `SOURCE_ONLY_CANDIDATE_PENDING_INDEPENDENT_REVIEW`
- Class: engineering-only append-only evidence repair inside the project owner's
  already-approved Bundle 6B semantics
- Predecessor: accepted requalification v6
- Runtime disposition: `REJECT`
- Delivery disposition: `DEVELOPMENT_ONLY_NOT_DELIVERABLE`

This contract corrects development qualification evidence only. It changes no
assigned wire value, protocol layout, product behavior, owner-approved security
boundary, native ABI, Dart/app path, ordinary runtime, release, delivery, or
shipping path.

## Zero-assignment-delta authority

V7 inherits all 183 registry assignments and numeric values from accepted v6
in the exact same order. It adds zero assignment rows and zero values, changes
no registry identity, and requires no new owner acceptance. V7's effective
authority metadata records all rows as their accepted assigned state; it must
contain no `PENDING_OWNER` state and no exact-digest owner-gate claim.

The accepted-v6 assignment-package bytes remain immutable historical input at
SHA-384
`91acf8b4642165382ec6cd6db7b2dae82cdc955f16e5070a5cb8141aaed30955367c03c554808a043faffa85a77d2d44`.
An executable differential must prove that every v7 assignment preserves the
accepted-v6 registry, label, hexadecimal and numeric value, assignment class,
assigned state, and ordinary-runtime `REJECT` disposition.

## Immutable predecessor boundary

`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v6/` is immutable historical
evidence. None of its source, vector, manifest, package, receipt, platform,
root, owner-evidence, or history bytes may change.

V6 is not current positive authority for:

- either direction's `EncryptedContentCore` positive; or
- either direction's `EstablishedEpochEnvelope` positive.

Every unaffected v6 vector remains predecessor authority until the append-only
v7 successor is independently accepted. The runtime must not be weakened to
accept the inconsistent v6 established positives.

## Exact correction

For each established direction, construct one separate
`ChatTextPayloadCommitmentCore` from:

1. the canonical construction tuple;
2. `CHAT_TEXT_V1 / 0x8000`;
3. that direction's adjacent `EncryptedContentCore.logical_payload_id`;
4. exact payload length `5`; and
5. exact unpadded UTF-8 payload bytes `hello`.

The resulting typed SHA-384 digests are exact:

- P0-to-P1:
  `23cd2bcd7b034455c82b5b1ad98c209fa03312465530518e24873fab0fa7fa888c00b99fb1ca29b831fdafb082c380b8`;
- P1-to-P0:
  `2d8becb6f93643ac839d6c4a51bf11e45b1a96461e9892b88ebbbcf306d5910a8c23d1605d4491ba6a82549a089ffc01`.

The corresponding `EncryptedContentCore.payload_digest` must equal the typed
digest of that exact direction-local commitment. An executable semantic
negative must first prove that the other direction's commitment is structurally
valid, then reject it because its logical payload ID does not equal the adjacent
encrypted-content ID. Bucket equality alone is not this proof.

## Frozen differential topology

Against accepted v6's 969 vectors, the generated v7 successor must have exactly:

- 28 changed existing vector files, 14 per direction;
- 6 added vector files, exactly one canonical core, digest frame, and content
  digest for each direction-local `ChatTextPayloadCommitmentCore`;
- 941 byte-identical existing vector files;
- 975 vector files total;
- 980 manifest artifact records; and
- 982 complete package files including manifest and package digest.

The 14 changed files per direction are exactly:

- 3 `EncryptedContentCore` files: core, digest frame, content digest;
- 6 established HPKE files: plaintext, receiver plaintext, ciphertext,
  ciphertext-digest core, ciphertext-digest frame, ciphertext digest; and
- 5 `EstablishedEpochEnvelope` files: signed core, digest frame, TBS,
  signature components, authenticated object.

All established HPKE info, AAD, header, encapsulation, recipient IKM/private
seed/public key, and sender randomness remain byte-identical. All established
signer seeds and verifying keys remain byte-identical.

Any different census or path set is `DRIFT_OR_AMBIGUITY`; it must not be
silently accepted or repaired by widening this contract.

## Source-only checkpoint and later qualification

The current checkpoint may contain only the v7 source scaffold and static/local
in-memory gates. It must contain no generated artifacts, manifests, package
digests, provider receipts, platform evidence, six-root output, or owner input.
The v7 materializer remains inactive.

Before v7 can replace v6 positive authority, a later reviewed workflow must
materialize the exact package and freshly qualify all six roots:

1. Rust package;
2. CIRCL checked subset;
3. Rust provenance;
4. macOS/arm64 live;
5. Android/arm64 live; and
6. Windows/x64 live.

The deterministic six-root combiner and a fresh independent full-successor
review must then accept the exact closure. M8-023's strict native
`EncryptedContentCore` slice remains paused until that acceptance. No owner
decision is introduced unless later evidence changes product, privacy,
security, cost, or release consequences.
