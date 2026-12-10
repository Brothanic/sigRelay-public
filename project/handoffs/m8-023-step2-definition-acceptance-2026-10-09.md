# M8-023 — prospective step-2 definitions accepted

Owner approval (internal record) authorized the [definition-only phase](m8-023-step2-definition-authorization-2026-10-09.md), not an expansion of overall M8. Independent review now returns **ACCEPT_PROSPECTIVE_DEFINITIONS**, accepted by the manager.

## Delivered

The isolated [definition package](../../docs/frozen-references.md#retired-c02-machinery) contains 37 reserved operation rows, exactly two `DEFERRED_M8_025_AUTHORITY` rows, 35 generated C declarations, seven coarse statuses, source-derived canonical bounds and 151 concrete encoded layouts. It defines complete member coverage, fixed predecessor presence, privacy, rehydration, caller-memory publication and absence requirements. No parser/facade/export implementation is included.

The accepted encoded collision projections are 20,048 and 41,764 bytes; the largest staged-authority layout is 409,479 bytes. Secret-state `SRV2SECR` v1 remains unchanged with global maximum 1,076 bytes and tighter operation-specific input/output bounds. These are encoded local metadata limits, not Rust memory sizes or new wire-format limits.

## Verification and repaired findings

- Independent full review covered 15 criteria and found two draft defects: shared generator dictionaries overwrote state bounds; four peer-finalization branches mislabeled their newly completed operation. The original candidate remains rejected and preserved.
- One successor repair resolves both. All 70 operation-specific state bounds and 124 branch inventories agree with independent source-derived expectations; all 26 family/sender operation slots match source.
- Independent re-review passed 3,385 retained-source assertions plus 941 incremental assertions, with no new finding. Parent verified the candidate/review inputs, bounded semantic delta and exact original-defect rejection.
- 6,494 static definition checks pass, including 601 source-correspondence checks. Header generation matches exactly. C11/C++17 declaration-only syntax passed on 32/64-bit ELF and Windows targets and Darwin ARM64; successor declarations remain identical except corrected state-max constants, with host syntax rechecked. These are not linked ABI, platform, provider or runtime tests.

## Mandatory future implementation prerequisites

1. **S2-ROLE-DERIVATION:** Current early constructors require P0/P1 before the responder role nonce and both completed preludes exist. The interface accepts no caller role selector. A bounded native correction must apply the existing 80-byte tuple-ordering rule at reply completion, then derive directions/control roles and validate authenticated open results. No new role algorithm is being selected; current-source compatibility is not accepted.
2. **S2-CHALLENGE-TRANSPORT:** Current challenge receipt retains header/digests but not the full envelope. Later parser/facade work must preserve the exact 2,130-byte same-call seal output/authenticated candidate in the next encoded authority before publication; no digest reconstruction or later caller replacement.

These prerequisites do not become additional deferred rows. They remain implementation gates, not completed source repairs. Earlier finite core acceptances retain their exact premises and limits; this definition acceptance neither erases them nor claims universal core correctness.

## Boundary and next step

Definition-only revised step 2 is complete. Full Slice, M8-023 and M8 remain open. No core source, parser/facade, executable export, Dart/app/backend/storage/loader/packaging/runtime path was changed; nothing pushed or released. Abandon/retirement still require their separate M8-025 authority contract.

Recommended next bounded work is the native role-derivation prerequisite, using the already-decided protocol rule, focused source/role-order checks and independent review. It is **not selected or implemented** by the definition-only approval. Challenge-envelope transport remains an explicit later parser/facade obligation. No new test campaign, background executor or watchdog is active after closeout.

## Evidence

Shared work root: (internal process record).

- Corrected candidate `definition-r2/seal.json`: SHA384 `8b68fcdd…`; original candidate `d6d3d5c7…` preserved.
- Full review `review-r1/seal.json`: `9d45be11…`, two findings. Accepted re-review `review-r2/seal.json`: `61983346…`, no new findings.
- The private acceptance receipt, static verification results and installation receipt distinguish semantic acceptance, static and syntax evidence, and exact installed bytes.

One repair cycle; original 60–90 minute estimate and package start remain in the manager checkpoint. Prior core-stage clocks and repairs remain in their separate original history.
