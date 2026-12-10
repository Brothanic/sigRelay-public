# M8-023 step 3a acceptance (2026-11-07)

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

**Status:** step 3a, the staged parser/rehydration lanes and their test suite, is **accepted**. The owner's standing authority covers the agreed M8 scope (internal record) and owner decision D7 (2026-11-07). The overall M8-023 task stays in progress.

## What lands

There are additions in three files under `native/v2_dev_application_suite/crates/core/src/`:

| File | Content added |
|---|---|
| `bundle6b_bootstrap_control.rs` (B) | parser lanes and the test suite |
| `bundle6b_invitation_reply.rs` (I) | test helpers |
| `bundle6b_receive_established.rs` (E) | the reviewed E932-1017 receipt comparison, plus test helpers |

Production code covers 118 lanes: 46 lanes from 3a-1 and 72 from 3a-2a. The test suite has 155 new `#[cfg(test)]` tests from 3a-2b parts 1-5, plus the 43 D5 tests and the 3a-1 tests.

Beyond the parser itself, production behaviour is unchanged. No production caller loads or rehydrates stored stages; gate D6 blocks that.

## Evidence

The full record is retained as private manager evidence:

- **Reconciliations:** round 9 (3a-1) and rounds 11 and 12 (combined).
- **Combined source review:** two cross-model lanes, two independent reviewers. The independent reviewer lane rejected the first test suite; a test repair followed, and independent reviewer then accepted it on re-review.
- **Compile/test operator, run 2:** `operator-3a-r2/`. Results:
  - C1 and C2 exit 0;
  - 3a-1 tests 6/6, D5 tests 43/43, smoke tests 2/2, new tests 155/155, groups 21/21;
  - warnings equal the de2a192 baseline;
  - T13 v2.1 reports 63/1/4/1 with FAIL 0;
  - lines E932-1030 are byte-identical to the signed-off 3a-1 file;
  - the S1 T12a closure matches the expected result.
- **Result reviews:** two cross-model reviews, both ACCEPT_WITH_CHANGES. All changes are resolved.

## Conditions and limits carried

- **D5 residual and the D7 extension.** A coordinated rewrite of local storage is accepted as a residual and must be closed in M8-025. D7 adds one case: C7/IR0 peer progress before local rejection, which amounts to a desync or denial of service. Its tests are in the M8-025 task.
- **D6.** No production stage loader may be wired before the M8-025 integrity reference exists.
- **T13.** T13 is necessary but not sufficient. Every use needs a verbatim sign-off.
- **Known limits:**
  - two donor members cannot be built with the current fixtures;
  - the seeded finalization baselines are not live-sealed;
  - `static_3a2a.py` cannot run against an exported tree;
  - the absence of an orphan G-3A2B process after one interrupted group attempt is not proven, although every test also passed individually.

Step 3b is next.
