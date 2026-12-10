# M8-023 requalification-v4 Stage 3 order clarification

Date: 2026-07-31

Status: `STAGE3_REPAIR_CLOSED`

## Boundary

The exact July 30 completed-core successor contract remains immutable authority:

- `project/handoffs/m8-023-requalification-v4-completed-core-contract-2026-07-30.md`;
- baseline commit `56addb527d1b921f19d17e90c5e6a47553714b05`;
- Git blob `a6de5be0d28268b05cfc396937a55ac8c803df7d`;
- SHA-384
  `69610d01d11665745b98a21d686554e33c3bee1850de771c96766858630f19f904e904a36650d687a3e0a5734d80f45f`.

This append-only clarification does not rewrite that contract's completed-core
semantics, vector differential, evidence order, nonclaims, or owner-acceptance
boundary. It resolves only an impossible qualification-stage ordering phrase.

## Stage-order defect

The July 30 contract's Stage 3 list named platform `source-self-test` actions
and the combiner `self-test`. Those exact actions cannot honestly run at that
stage:

- the macOS source action is guarded by finalization and consumes retained
  provenance/CIRCL inputs;
- Android activation requires the package, CIRCL, and provenance roots before
  dispatch and its source action consumes them;
- the Windows source action itself requires final package/CIRCL/provenance
  constants and retained inputs;
- the full combiner self-test begins with final-baseline preflight over all six
  roots.

Those roots are deliberately absent until Stages 4 through 6. Setting them from
the provisional candidate, bypassing the inactive locks, or inventing roots
would violate the fail-closed qualification chain.

## Exact clarified sequence

Stage 3 requires:

1. the source checker to prove the exact reviewed platform and combiner source
   closure plus all inactive package/provider/final-baseline gates;
2. fresh deterministic candidate generation from an absent target;
3. exact package verification, byte-identical regeneration, and the complete
   path/inventory/differential comparator;
4. Rust format, locked tests, warning-free Clippy, release self-test, both role
   maps, artifact-backed offline Go test/vet, and provenance self-tests;
5. the combiner's pure `source-self-test`, which executes 50 source cases
   without a final baseline or retained roots;
6. independent parser, crypto, candidate-byte, graph, qualification, and
   immutability review.

The exact platform source-self-test actions run only after the three Stage 4
package/provider roots exist and are independently reviewed, and they must pass
before any Stage 5 live fast/full, record, or verify action.

The combiner's full `self-test` and `preflight` remain Stage 6 actions after the
exact six-root final baseline is committed and the source-only combiner
activation is reviewed. Owner-output record and verify remain later rungs in
that same Stage 6 lifecycle.

## Candidate and checker review

The reviewed Stage 3 candidate contains exactly 904 regular files and has
provisional, unaccepted package digest:

`f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`

Its manifest has the exact 902 artifact records, the exact comparator passes,
the required 355 changed / 542 unchanged vector split and 27/147/181 class
split hold, and no candidate-byte or graph finding remains. Candidate-byte
review is `SHIP`.

The same review found that the comparator CLI resolved its supplied artifact
root before the checker's explicit root-symlink rejection. The canonical
candidate root was independently confirmed to be a real directory with no
symlink or special entry, so this did not alter the reviewed bytes. The checker
now preserves the unresolved absolute CLI entry, rejects a root symlink, and
executes public-CLI regressions for both relative and absolute aliases.

The repair refreshed the checker/Rust cross-file trust anchor. Regeneration
from an absent target reproduced all 904 files and the same exact digest, a
second generation was byte-identical, every clarified Stage 3 gate above
passed, and independent final review returned `SHIP` with nothing pending or
rejected.

## Locks

No evidence directory, owner output, platform root, live qualification action,
record, verify, ordinary runtime, release path, or Crypto Wave 2 runtime work is
authorized by this clarification. The candidate digest is not owner-accepted.
