# Original row1 P0 output-privacy repair contract

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Date: 2026-10-05. [Task](../tasks/m8-023-implement-native-v2-application-suite-runtime.md).
The selected exact test is `bundle6b_bootstrap_control::tests::r2a_row1_prior4_negative_p0`:
first R0, then I1, including original aggregate cleanup and thread join.

## Current installed-candidate status

The exact isolated candidate is independently accepted and now installed: 99 added
bytes across three fixed-message arguments, complete inverse/four complements and
byte-identical conditions. Independent `64aebc0f` (25,389 bytes), parent `1cb6a292`
(18,490 bytes); all 30 BB, 48 inherited AY/AZ requirements, 14 inherited and seven
BB clarifications dispositioned. No pending candidate findings. BB-PRIV-01 is
closed for the concrete installed source; the original contract's pending wording
below is retained as historical repair authority, not a current source defect.

Installed invitation/reply source: 1,223,440 bytes, SHA384
`8f0684e0eec1903bfba22ff56c804afcf8c11f6e1dbc9559aae18dc6e0b223533fbd8db95d0ca03c790410fe9cf99f29`.
Control source and original 31 repairs are unchanged. Genuine preimages are retained
under `BC/preimages/installation/` in the manager workspace. Compilation and typechecking
are independently accepted on 2026-10-06: standard native Cargo compile succeeded
in 18.456184916 s, zero tests; new ARM64 executable `582c5dec` (57,659,816 bytes).
Independent actual-build review `c54c4193` verifies graph/settings/diagnostics and
both repaired source dependencies. The old binary remains unused.

Original row1 P0 actual outcome is now independently accepted (2026-10-06):
review `a6da8cd4` (10,687 bytes), no findings; one passed / 719 filtered, four
records / 110 fields / 3,203 LF stderr bytes. Child 2.191662458 s, libtest 1.54 s,
outer pre-flush 2.593073041 s; complete EOF/reap/group absence/current postflight,
all seven files and trusted R2 outer completion verified. E0/E1, both new Cf1
inequalities and normal R0-then-I1 caller/TLS/join are discharged for this run
through accepted source plus complete outcome. This supersedes the historical
unobserved wording below only for this exact run. No broader matrix, erasure,
peak-stack or shipping credit. Attempt consumed; no replay.

Original row1 P1 counterpart is also independently accepted (2026-10-06):
review `698570b7` (10,906 bytes), no findings; one passed / 719 filtered, I0 then
R1, four records / 110 fields / 3,213 LF stderr bytes. Child 1.532407584 s,
libtest 1.52 s, outer pre-flush 2.023823334 s. Same complete lifecycle/postflight,
seven-file and trusted outer conditions verified; original P1 E0/E1 and new Cf1
inequalities discharged through accepted P1 source plus this actual outcome.
No additional product repair or rebuild. P1 attempt consumed; no replay.
Next: bounded reconciliation of the genuinely remaining approved equivalence
gaps, using established source correspondence and historical accepted evidence.
No automatic restoration/census reruns or new infrastructure are required.

## Accepted review disposition

Final verdict is **REPAIR_REQUIRED**, not acceptance of unchanged execution.
All 30 BB requirements and inherited AY/AZ requirements/clarifications are
reconciled. Additional I1 and ordered two-case semantics are conditionally
qualified. Actual E0/E1, both new Cf1 seal inequalities and test outcome remain
unobserved; baseline output precedes final selected-entry checks.

- **BB-PRIV-01 upheld:** three Boolean assertions in test-only
  `bundle6b_invitation_reply.rs` expose fixed reservation/time fixture literals
  through their default failure messages. Add only these fixed public labels:
  `BB_ROW1_RESERVATION_BASELINE`, `BB_ROW1_INVITATION_TIME_BASELINE`,
  `BB_ROW1_REPLY_TIME_BASELINE`. Original lines 19905–19908, 19968, 19969.
  Conditions must remain token-for-token identical, with single evaluation,
  short-circuit/borrow/temporary/lifetime/statement scope preserved. No runtime
  formatting arguments, protected-operand movement or error-owner changes.
- **BB-PRIV-02 resolved narrowly:** earlier exact validation/typed construction
  and immutable own transport exclude the two protected parser-error branches.
  This is not a generic exemption for scalar `Error::Debug`; no parser rewrite
  is included in the minimal repair union.
- **Grammar corrected:** four records, 110 field instances, 3,203 LF bytes:
  898 + 1,025 + 1,025 + 255. The defining invitation/reply module supplies the
  exact labels; the designer's 3,205-byte derivation is superseded, not edited.
- **Resource amendment:** reserve 4 MiB and four files for finalization.
  A future concrete runner must enforce the full reviewed absolute budgets,
  identity controls and complete seven-file authentication plus trusted outer
  completion; disk raw-pass alone is insufficient.

## Next and gates

BC-THREE-ASSERTION-PRIVACY-CANDIDATE-1 is an isolated candidate only. Prove the
three exact substitutions, full original-file inverse and four unchanged
segments; retain all existing 31 control repairs and every other source/fixture/
instrumentation byte. Independent concrete privacy/condition/lifetime review is
required before installation. The union is 34 test-only output repairs.

Repairing source invalidates old-binary use for this contract. Separate reviewed
compile-only release/new-binary outcome, target runner/parser concrete review,
parent exact test release and independent actual-outcome review remain mandatory.
Nothing is installed, compiled or executed by this acceptance. Prior attempts
remain consumed; no blind retry. No new product or shipping behavior is approved.

## Evidence and limitations

Root: (internal process record).

- `review-final/contract.json`: 27,629 bytes, SHA384 `81acb762614c10d44929c107289130a1a8b6c5f761626d9a08c2555c52e1ebf74f1f332f5e89c81f142e5aa3353d64ee`.
- Private manager receipt: 27,169 bytes, SHA384 `47055ce0ede5c1c5da5013b6c92807c8fb29ce72bd8da4ec7d72f29d7ccd13e30f1f4e500dc2ee294b851fe50d3764e4`.
- Parent verified 6,986 frozen inputs, both original seals, 583 source spans,
  96 evidence/guidance pins and 70 final-review files (7,257 file references).
- Exact repair sites: `review-final/repair-union.json`; parser exclusion,
  grammar/field map, lifecycle and resource contracts remain separately pinned.

All original disagreements/errors/disclosures remain preserved, including the
permanent AZ missing startup binary receipt and finite scanner limitations.
Parent corrected a mixed span-schema read error without source mutation/replay.
Fresh binary hashes are time-scoped, not continuous no-drift proof. Source and
binary remain unchanged; all 87 native Rust files match HEAD, staging was empty
and four unrelated changes were preserved before this documentation checkpoint.
No push. No measured peak-memory, global-zero work, physical/all-copy erasure,
full matrix, canonical2084/16/0, 18deferred, storage/ABI/M8-025/multi-device or
shipping credit is added.
