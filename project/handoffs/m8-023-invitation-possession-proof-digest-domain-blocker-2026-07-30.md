# M8-023 Invitation Possession Proof Digest-Domain Blocker

## Status

- **Verdict:** `OPTION_A_APPROVED`; append-only successor in progress
- **Baseline:** `3becb44db941ded3052f4fb1e6680bd606835854`
- **Scope:** Crypto Wave 2 slice 16,
  `InvitationPossessionProofInputCore` (`0x800A`)
- **Repository state after discovery:** clean and upstream-synchronized
- **Runtime implementation:** not accepted; all provisional worker edits were
  removed

## Exact Contradiction

The accepted v3 package contains two incompatible authorities for the same
fields.

`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/schema/canonical_core_layouts.json`
assigns:

- offset `144..192`: `digest<BootstrapPreludeCore>`;
- offset `192..240`: `digest<ContributionCore>`.

The accepted generator at
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/src/lib.rs` instead appends:

- `seed_digests[responder]`;
- `responder_seed_digest`.

The retained 400-byte core confirms the generator behavior:

- offset `144..192` is
  `7c908027f42a2a6e4626ed241d4becd1dde66d651fd149b64ef463574d46cdfd6a964fc42d597910adfe2d1f1ac71836`,
  the responder/P1 `BootstrapPreludeSeedCore` digest, not the completed
  responder/P1 `BootstrapPreludeCore` digest
  `bd7b31c4b1aaaab31d65e4b80de600f9bef418a8cf7f83ae728c6c67c27d20204f626957a10202129b85e8c5eee6c659`;
- offset `192..240` is
  `5cfeb4d2dbc51f06d0c507456ef4c40068181bdab66b2a773c6e23c4f68c2cba3bfd24543173048c2ee479f4ba44ad4b`,
  the `ResponderContributionCommitmentSeedCore` digest, not the completed
  responder/P1 `ContributionCore` digest
  `a81ed286182faea990f2ee839d69a0b36626468cb64530949de66f9e6d927c5aa43f05f25e710bea9ef4d5ae2569ca1c`.

The retained 428-byte frame hashes to the accepted SHA-384
`8fcb94af532557d3fec052c3bfc4927b62709da42915131b32feb3a3976bf0a9e8723e72bdeb3b5841b7c89ce059f78e`.
Replacing only the two disputed values with the schema-assigned completed-core
digests preserves the 400/428-byte widths but produces candidate frame SHA-384
`f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`.
That candidate is diagnostic only and is not accepted authority.

## Why Existing Review Did Not Catch It

The v3 typed parser validates these positions only as nonzero, exact-width
48-byte digest carriers. The `InvitationPossessionProof` semantic branch does
not recompute either child edge. Both role-map executions therefore validated
graphs generated from the same incorrect seed values instead of checking the
schema-assigned completed objects.

The accepted correction matrix, successor contract, typed census, and legal
tuple metadata contain no field-level override that ranks the generator above
the schema or resolves the conflict. Runtime code cannot choose one meaning
without an owner-level protocol decision.

## Independent Review

The bounded implementation worker and two independent read-only reviews all
reproduced the contradiction.

The normative review returned `BLOCKED` and recommends completed
`BootstrapPreludeCore` plus `ContributionCore` digests because:

- the canonical schema assigns those exact domains;
- `docs/m8-022-minimal-v2-wire-profile.md` distinguishes the seed commitments
  already bound by `ReplyAttemptBindingCore` from the later proof fields;
- `docs/account-conversation-epoch-contract.md` requires completed preludes,
  role ordering, and the role-assigned responder contribution before the
  invitation-possession proof;
- using the seed commitments repeats values already transitively signed through
  the reply-attempt binding and removes the proof's direct binding to the
  completed role-assigned objects.

The recovery review returned `REVISE` / block slice 16 and independently
recommends the same completed-core interpretation.

No actionable review finding was rejected or treated as handled.

## Decision Options

### A. Completed-core digests — recommended

Keep the approved schema and higher-level proof semantics:

- `digest<BootstrapPreludeCore>`;
- `digest<ContributionCore>`.

Create an immutable append-only successor to v3. Reorder successor generation
so both completed objects exist before the proof, add explicit typed-child
equality and seed-substitution negatives under both role maps, regenerate and
review the complete affected graph, then separately accept the new exact
successor digest.

Expected blast radius:

- 355 vector files: 27 core, 147 authentication/proof, and 181 HPKE;
- 27 of 29 authenticated instances;
- 33 of 37 proof slots;
- 25 of 28 HPKE rows;
- fresh CIRCL and Rust-provenance roots;
- fresh macOS, Android, and Windows evidence closures;
- fresh six-root combiner output, independent full-successor review, and owner
  acceptance.

The historical v3 package, roots, digest, and acceptance remain immutable
predecessor evidence but are insufficient authority for slice 16.

### B. Seed commitments — viable only as an explicit semantic redesign

Redefine the two fields as:

- `digest<BootstrapPreludeSeedCore>`;
- `digest<ResponderContributionCommitmentSeedCore>`.

This can preserve every existing vector and platform byte, but it is not an
editorial schema fix. It weakens the direct proof contract and requires
mandatory exact reconstruction/extension checks plus a separately accepted
semantic erratum. Existing platform evidence could continue to prove the old
bytes and cryptographic execution only; it could not claim that the newly
defined typed-child relationship executed in-process unless the platform
harnesses were changed and rerun.

## Owner Decision

The project owner explicitly approved **Option A** on 2026-07-30:

- preserve completed `BootstrapPreludeCore` and `ContributionCore` digest
  semantics;
- create a full immutable append-only successor to v3;
- require fresh qualification and separate exact-digest acceptance before the
  successor can authorize runtime slice 16.

Option B is rejected for this recovery. This approval closes the semantic
decision gate but does not accept any candidate successor bytes or digest.

Until the completed-core successor is generated, independently reviewed,
qualified, and separately accepted:

- do not implement or export `InvitationPossessionProofInputCore`;
- do not pin the accepted `8fcb94af...59f78e` digest in runtime code;
- do not mutate or reinterpret retained v3 evidence;
- keep signing, providers, private keys, RNG, HPKE, state,
  `BootstrapReplyPayloadCore`, FFI, qualification record/verify, ordinary
  loaders, release paths, and receiver-readiness expansion locked.

Existing slices through `ContributionCore` remain independently `SHIP`.
