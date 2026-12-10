# M8-023 v5 Stage 3 comparator-reconciliation contract

## Owner decision

The project owner approved the recommended comparator-only reconciliation on
2026-08-06 after the blind independent reviewer terminal postmortem and the development manager's
independent accepted-v4 byte comparison. This approval authorizes diagnosis
and repair of the proved verifier-label defect. It does not create or imply a
third generator attempt, a new attempt slot, acceptance, qualification, or
runtime enablement.

The clean synchronized decision parent is
`28831aff5b3d3a7152139b0313c043ff0b20aa59`, tree
`b58ad52b3106655b48fb4f22c77f6b2f0b5c397e`. The immutable historical ledger
remains: maximum attempt slots `2`; attempt slots consumed `2`;
supervisor-owned Cargo starts `2`; generator executions `2`;
`candidate_returned: true`; successful candidate constructions `1`; retained
successor bytes `0`; terminal control `CHILD_TEST_FAILURE`. The candidate-return
and construction values are immutable historical heuristic observations from
the consumed supervisor's substring classification, not newly upgraded
structural proof.

## Proved defect and classification

The four private comparator `ADDED.recipient_label` values use path-style
underscores:

- `p0_bootstrap_control`;
- `p1_bootstrap_control`.

The generator and accepted-v4 authority derive HPKE recipient ID and IKM from
the fixture labels `p0-bootstrap-control` and `p1-bootstrap-control`. The development manager
independently recomputed all four derivations and compared them with retained
accepted-v4 readiness carrier bytes. The hyphenated values match both
`header_core.bin[78..110]` and `recipient_ikm.bin`; the underscore values do
not. Therefore `verify_added()` is unsatisfiable for every new row if reached.

Classification is `harness/comparator`. This does not prove the ephemeral v5
candidate was otherwise correct. Because the raw child diagnostic was not
retained and `candidate_returned` was inferred from a broad substring set, the
exact first failing assertion remains unknowable.

## Exact implementation boundary

The implementation checkpoint may change exactly these four suite paths:

- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/src/generator.rs`;
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_comparator_reconciliation.py`;
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`;
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`.

Manager closure may additionally update only this handoff, the active M8-023
task, and the board. No other path is authorized.

Within `generator.rs`, production/private generator source through
`build_package()` remains byte-for-byte frozen. The only allowed changes are
inside the existing `first_execution_comparator` test module:

1. replace exactly four underscore `recipient_label` literals with the
   corresponding hyphenated fixture labels;
2. add one accepted-v4 verifier self-test plus the minimum private test helper
   needed to load and hash-check retained v4 artifacts;
3. add exactly two accepted readiness rows, one per direction, and call the
   existing `verify_added()` for both;
4. do not call, alias, expose, or otherwise reach `build_package()` from that
   self-test or helper.

The accepted rows are fixed:

- `p0_to_p1_readiness`, content `0x8005`, plaintext type `0x801F`, plaintext
  `vectors/auth/RelationshipReadiness/p0_to_p1_sender/authenticated_object.bin`, roles
  `0x8200 -> 0x8201`, recipient label `p1-bootstrap-control`, responder-seed
  binding path
  `vectors/cores/ResponderContributionCommitmentSeedCore/content_digest.bin`,
  operation
  `c75de8c17928ce919504c7c7cde629f55fe733653ec115d4e8ad9092b041dfce`;
- `p1_to_p0_readiness`, content `0x8005`, plaintext type `0x801F`, plaintext
  `vectors/auth/RelationshipReadiness/p1_to_p0_sender/authenticated_object.bin`, roles
  `0x8201 -> 0x8200`, recipient label `p0-bootstrap-control`, invitation
  binding path
  `vectors/cores/V2BootstrapInvitationCore/content_digest.bin`, operation
  `de7e443ac7f675049f07526068e1871835b74882346f19c8e75afab5692e0dc5`.

## Immutable anchors

- decision parent: `28831aff5b3d3a7152139b0313c043ff0b20aa59`;
- decision-parent suite tree: `4f63eca05ed12d3560875336615784be39982fae`;
- baseline generator blob: `5995ae8ed9112ebf1a4e671faf7aa8da37ddca39`;
- codec blob: `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`;
- provider blob: `5074f36c8e6b3c3858f5f8181927c9e9d58302b1`;
- library root blob: `e87e10b8b300be106e3ce3d4bd2f585ec8459eea`;
- Cargo manifest blob: `a226bf96d791b0883305611536ec5f86802cf484`;
- Cargo lock blob: `e2e88ce0bc89ae605499148801808275ecd5b9b6`;
- consumed supervisor blob: `72304ad1acdc0e1539ed49bb316888e9b4b6dbf9`;
- terminal-result checker blob: `58cba3e8935cac6468bc753b75e5cb9fa64a4bb6`;
- accepted-v4 commit: `ebc935260cc066b54d7d557cef2c72a6086212fa`;
- accepted-v4 artifact tree: `d1702ae4cf813f56b977907febcf1555f3f03fee`;
- accepted-v4 manifest blob: `d5c59616608b7d373986e520721b4249fe9e0a2a`.

The new checker must pin this documentation decision commit as its immediate
parent and prove exact four-suite-path closure. It must use replacement-object-
resistant Git reads, reject repository/index/object-directory overrides,
hidden index flags, symlinks, hardlinks, case aliases, special files, ignored
governed material, and any unrelated source or capability change.

## Accepted-v4 self-test and static checker

The exact Rust self-test identity is:

```text
generator::first_execution_comparator::accepted_v4_verifier_matches_retained_readiness_carriers
```

It may read only the retained v4 manifest and its listed artifacts, verify
every loaded artifact length and SHA-384, construct no v5 candidate, and invoke
`verify_added()` only for the two fixed accepted readiness rows above.

The new isolated Python checker independently reconstructs the four hyphenated
and underscore fixture derivations, proves the hyphenated recipient IDs and IKM
match retained v4 bytes, proves underscore forms do not, validates the exact
comparator delta, and pins all frozen blobs and terminal counters. Mutation
probes must reject any remaining underscore label, a changed accepted row,
builder reachability from the self-test, broader generator change, altered
historical counters, authorization, acceptance, or raw-output retention.

## Prospective diagnostic rule

Historical Stage 3 evidence remains byte-for-byte truthful and is not
reinterpreted. The schema and README add a future-only requirement:

- any separately owner-approved future attempt must emit stable individual,
  compile-time constant, non-candidate-derived comparator failure IDs;
- on comparator `TEST_FAILURE`, its supervisor must retain exactly one
  allowlisted first-failure ID and the existing coarse terminal status;
- pass, environment, supervisor, cleanup, and post-state outcomes must retain
  no comparator failure ID;
- a missing or unallowlisted ID on comparator `TEST_FAILURE` must fail closed
  as a diagnostic-policy failure without retaining raw child output;
- it must not infer builder return from broad substring matching;
- it must not retain raw child output, candidate bytes, or other successor
  material merely for diagnosis;
- implementation of that future supervisor is a separate reviewed checkpoint.

This checkpoint does not modify the consumed supervisor or create a future
supervisor, marker, reservation, attempt slot, eligibility state, or
authorization object.

## Authorized validation

Using disposable external Cargo home/target state:

1. isolated static reconciliation checker and mutation probes;
2. `cargo fmt --all -- --check`;
3. locked/offline `cargo check --lib`;
4. locked/offline warnings-denied Clippy;
5. locked/offline `cargo test --lib --no-run`;
6. exactly one filtered run of the accepted-v4 verifier self-test named above.

The filtered self-test is not a Stage 3 generator attempt. It may not call
`build_package()`, construct any v5 candidate, write output, or change Stage 3
attempt/Cargo-start counters. Repository and index snapshots must remain equal
before and after all gates except for the exact authorized draft or staged
checkpoint.

## Forbidden work and mandatory stop

Do not run the failed v5 comparator, `build_package()`, any other Rust test, the
consumed supervisor, or any eligibility/reservation flow. Do not modify codec,
provider, library root, dependencies, fixtures, accepted v4, marker state,
historical result checker, platform/evidence, runtime, ABI/Dart, loader,
packaging, release, or owner-acceptance paths.

Fresh adversarial `SHIP` is required after implementation. All findings must be
handled or explicitly rejected with rationale before landing. Stop after this
comparator reconciliation is clean, pushed, synchronized, and recorded. A new
attempt remains a separate owner decision.

## Closure — 2026-08-06

The exact four-path comparator reconciliation is complete. Its implementation
landed, was pushed, and synchronized at
`ec222a3168a97dabfd2d904b80607170aee6a7fb`.

Final independent reviewer semantic and checker reviews returned `SHIP`. All independent reviewer findings were
handled. A subsequent blind independent reviewer audit returned `REVISE` with two
numbered findings:

1. It correctly identified ambiguous pre-validation `NO_EXECUTION`
   nomenclature and missing durable validation bookkeeping, while also
   recommending `#[ignore]` on the historical builder test. The nomenclature
   and bookkeeping subfinding was accepted and corrected to
   `NO_GENERATOR_EXECUTION`, with exact machine-readable filtered-validation
   history. The `#[ignore]` subrecommendation was explicitly rejected: the
   frozen owner contract authorizes exactly one fully qualified filtered test,
   forbids every other test, and permits no additional generator delta. An
   ignore attribute would neither authorize bare `cargo test` nor improve this
   contract.
2. It correctly required the accepted-v4 authority to prove both readiness
   rows from retained material rather than recipient derivation alone. The
   checker now pins sender `[40:42]`, recipient `[42:44]`, content tag
   `[44:46]`, operation ID `[46:78]`, recipient ID `[78:110]`, binding digest
   `[118:166]`, and recipient IKM for both manifest-verified retained headers,
   with role/tag/operation/binding/IKM mutation probes.

Both numbered findings are reconciled. No finding remains pending; the sole
rejected subrecommendation is the independent reviewer `#[ignore]` suggestion above, with the
contract rationale recorded explicitly.

Validation history is exact:

- Early isolated-checker attempts failed closed before Git authority because
  of two checker-only false failures: Python 3.9's `dict[str, Path]` annotation
  tuple shape was omitted from the honest-source census, and one mutation
  probe self-shadowed its own byte anchor. Both were corrected and covered by
  pure negative probes.
- The isolated checker then passed in unstaged, fully staged, and clean
  post-commit layouts.
- Formatting, locked/offline library check, warnings-denied locked/offline
  Clippy, and locked/offline `cargo test --lib --no-run` passed.
- Exactly one Rust test ran: the fully qualified filtered retained-v4 verifier
  `generator::first_execution_comparator::accepted_v4_verifier_matches_retained_readiness_carriers`
  with `--exact --test-threads=1`. It returned `PASS` and never reached
  `build_package()`.
- Disposable external Cargo home and target state were moved after success to
  `$HOME/.Trash/sigrelay-m8-023-cargo-home-20260806-0215` and
  `$HOME/.Trash/sigrelay-m8-023-target-20260806-0215`.
- The corrected static checker was rerun after the final independent reviewer bookkeeping and
  retained-authority correction and passed first unstaged, then fully staged,
  and finally clean after `ec222a3`. Cargo/Rust gates and the filtered Rust test
  were not rerun; the corrections also received final independent reviewer semantic/checker
  `SHIP` review.

The filtered retained-v4 validation was not a Stage 3 generator execution.
Historical attempt slots and generator executions remain `2/2`; supervisor-
owned Cargo starts remain `2`; the successful-construction value `1` remains
an immutable historical substring-heuristic observation, not structural
proof; retained successor bytes remain `0`. No third attempt, retry, resume,
eligibility, qualification, acceptance, or ordinary/release runtime enablement
is authorized.

Mandatory stop: any future diagnostic-supervisor implementation or execution
checkpoint requires a separate owner/manager decision and a newly bounded,
reviewed contract.
