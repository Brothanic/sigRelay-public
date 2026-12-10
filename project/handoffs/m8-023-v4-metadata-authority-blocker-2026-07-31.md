# M8-023 v4 metadata-authority blocker

Date: 2026-07-31

Status: `OPTION_A_APPROVED`

## Boundary

V4 Stage 3 generated and independently verified a deterministic 904-file
candidate at provisional, unaccepted package digest:

`dadf4741f06f534b20e73cefcb5640be15605599308394b7c1f6532e129ef26cfc568bd4d95e8bbb8b4c1a0174df6b32`

The candidate preserves the exact 897-vector inventory and has the required
355 changed / 542 unchanged vector split with exact 27 core / 147
authentication / 181 HPKE class counts.

The first comparator failure was a confirmed harness-only defect. For both
`established_epoch_message` rows, Option A correctly changes
`header_core.bin`, `info.bin`, and `aad.bin` plus ciphertext-derived files,
while frozen plaintext remains unchanged and no `envelope.bin` exists. The
focused checker repair now expresses that exact seven-file row set and rejects
phantom predecessor paths.

The repaired comparator then exposed an owner-level metadata-authority choice.
No later Stage 3, evidence, record, verify, live, owner-output, or runtime work
is authorized until it is resolved.

## Agreed facts

- `metadata/TYPED_CENSUS.json` must remain byte-identical because the approved
  14/29/37/28 census is unchanged.
- `metadata/ASSIGNMENT_PACKAGE.json`,
  `metadata/SUCCESSOR_CONTRACT.json`, `MANIFEST.json`, and `PACKAGE.sha384`
  correctly differ and carry v4 package/authority identity.
- `metadata/CORRECTION_MATRIX.json` and
  `metadata/SUPERSESSION_MATRIX.json` are freshly generated but byte-identical
  to v3.
- The v4 successor contract separately binds the exact Option A authority
  document and the future owner combiner separately embeds that authority.
- The future owner bundle also embeds the two matrices under
  `successor_correction_closure`.
- The current candidate is diagnostic and not accepted evidence or runtime
  authority.

## Reviewer disagreement

### Option A — expand the matrices for v4

Add exact completed-prelude/completed-contribution, direct/seed-only
projection, signed-core/nested-wrapper equality, and v3 invitation-proof
semantic supersession entries. Update the owner combiner expectations and
self-tests, discard the diagnostic candidate, and regenerate.

Advantages:

- the named correction closure is complete and self-describing;
- the future owner bundle does not require readers to infer the v4 correction
  by joining a separate authority object;
- the retained v3 invitation-proof semantics are explicitly marked as
  predecessor-only.

Cost:

- expands two metadata payloads and the combiner beyond the copied v3 schema
  values;
- requires another source review and fresh candidate generation.

### Option B — preserve layered authority

Keep both matrices byte-identical, because they describe unchanged predecessor
correction/supersession facts. Bind Option A only through the separately pinned
v4 successor contract/authority. Repair the comparator to expect four changed
and three unchanged non-vector package files.

Advantages:

- preserves the reviewed narrow metadata schemas and existing combiner
  expectations;
- avoids duplicating Option A across two authority layers;
- retains the current deterministic candidate bytes.

Cost:

- `successor_correction_closure` does not itself enumerate the v4 correction;
- future reviewers must join it with the separate Option A authority object.

## Recommendation

Choose **Option A**. The extra source/review cycle is cheaper than a future
owner bundle whose field named `successor_correction_closure` omits the
successor's defining semantic correction.

This recommendation does not approve any candidate digest, modify v3, enable
ordinary runtime acceptance, authorize evidence or live qualification, or
resume Crypto Wave 2 runtime slice 16.

## Owner decision

The project owner explicitly approved **Option A** on 2026-07-31.

Authorized next work:

- expand the v4 correction and supersession matrices with the exact
  completed-core Option A semantics;
- update the v4 owner-combiner expectations and mutation/self-tests;
- preserve `TYPED_CENSUS.json` as the exact unchanged 14/29/37/28 census;
- discard the diagnostic candidate package;
- regenerate the complete candidate from an absent target;
- independently re-review all Stage 3 source and candidate bytes.

This decision does not accept the diagnostic or future candidate digest,
modify v3, authorize evidence or live qualification, enable ordinary runtime
acceptance, or resume Crypto Wave 2 runtime slice 16.

## Preserved worktree state

- reviewed Stage 2 source commit: `3559a4c`;
- uncommitted checker-only established-row repair plus cross-file anchor refresh
  in the two authorized Stage 2 source files;
- untracked 904-file diagnostic candidate under
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v4/artifacts/`;
- no evidence directories, owner outputs, suite-local build target, or live
  qualification output.
