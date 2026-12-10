# M4-009 — Create reusable milestone validation protocol and test suite

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m4-009-create-reusable-validation-protocol-suite
- **Depends on:** M4-008
- **Unblocks:** repeatable M4 closeout confidence and future milestone validation
- **Created:** 2026-05-08
- **Updated:** 2026-05-08

## Why This Task Exists
- M4-008 proved the real Android ↔ Windows path works, but it also showed that ad-hoc validation is too easy to underspecify.
- The project needs a reusable validation protocol that grows with the product: every milestone should add checks to a living test suite instead of forcing the project owner and the development manager to rediscover what “done” means.
- The suite should separate fast automated gates from slower hardware/manual E2E scenarios, while recording evidence consistently.

## Goal
Create a durable validation suite/runbook structure for sigRelay that can be expanded milestone by milestone.

The first version should cover M4 private-addressing validation, including:
- fresh database/client setup;
- first-contact request-only behavior;
- pending → established reciprocal route behavior;
- bidirectional established sends;
- restart/durability checks;
- backend public/private visibility checks;
- negative privacy checks for nonexistent/unavailable targets;
- evidence capture and pass/fail recording.

## Scope
- Define the validation suite structure and naming conventions.
- Convert the lessons from M4-008 into explicit repeatable scenarios.
- Add scripts/helpers where they reduce repeated manual work without pretending hardware validation is fully automated.
- Add a results template for each validation run.
- Document how future milestones extend the suite.

## Out of Scope
- No production deployment.
- No full device-farm automation.
- No attempt to fully automate physical Windows/Android UI interaction unless a small helper is clearly worth it.
- No broad rewrite of app architecture solely for tests.

## Proposed Suite Shape
- `docs/validation/README.md` — validation philosophy, evidence rules, and how to extend the suite.
- `docs/validation/m4-private-addressing.md` — M4 scenario matrix.
- `docs/validation/results/<date>-m4-private-addressing.md` — concrete run log template/result file.
- Optional helper scripts under `scripts/validation/` for:
  - backend publish/start checks;
  - public SQL privacy inspection;
  - Android reachability checks;
  - summarizing expected manual device steps.

## Initial M4 Scenario Matrix
1. Fresh backend publish/start.
2. Fresh Android + Windows client launch.
3. Alice-first request-only first contact.
4. Bob reciprocal reply establishes pending route.
5. Subsequent Alice → Bob and Bob → Alice sends use established CRDH path.
6. Restart one or both clients and confirm readable history + new sends still work.
7. Public SQL inspection:
   - public `direct_conversation` expected shape;
   - public `ciphertext_envelope` contains no raw endpoint IDs;
   - private endpoint/route/lineage tables reject public SQL access.
8. Negative privacy probes:
   - nonexistent target request path does not reveal account existence;
   - unavailable/no-bootstrap target behavior does not create a bootstrap/prekey oracle;
   - malformed/random never-issued CRDH fails crisply without unbounded sink storage.
9. Evidence capture:
   - command outputs;
   - backend SQL snippets;
   - phone/Windows screenshots where useful;
   - commit IDs and database identity.

## Completion Criteria
- A reusable validation suite/runbook exists and is referenced from the project docs or board.
- M4 private-addressing validation scenarios are written as a repeatable checklist/matrix.
- At least one helper or template removes repeated manual work from future validation runs.
- Known M4-008 gaps are captured as explicit scenarios rather than tribal memory.
- Validation gates for the docs/scripts added in this task pass.

## Handoff / Recovery Notes
- Start from M4-008 final notes and `docs/m4-validation.md`.
- Prefer a practical hybrid suite: automated where cheap, manual/hardware steps where honest.
- Do not mark future milestone validation complete from a single happy-path smoke test unless the suite explicitly says that is the intended confidence level.


## Completed Work — 2026-05-08
- Added reusable validation suite overview at `docs/validation/README.md`.
- Added M4 private-addressing validation scenario matrix at `docs/validation/m4-private-addressing.md`.
- Added reusable M4 result template at `docs/validation/results/template-m4-private-addressing.md`.
- Added read-only evidence capture helper `scripts/validation/m4-capture-evidence.sh`.
- Linked the reusable suite from `docs/m4-validation.md`.
- Manager review repaired the SQL evidence helper to use unauthenticated HTTP SQL probes rather than privileged/local `spacetime sql`, so private-table denials reflect client-readable/public access.

## Validation Run — 2026-05-08
- `bash -n scripts/validation/m4-capture-evidence.sh` — pass.
- `./scripts/validation/m4-capture-evidence.sh >/tmp/m4-validation-evidence-smoke.md` — pass.
- `SIGRELAY_SPACETIMEDB_URI='http://127.0.0.1:3000' SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>' SIGRELAY_VALIDATION_RUN_SQL=1 ./scripts/validation/m4-capture-evidence.sh > /tmp/m4-validation-evidence-sql.md` — pass; public tables queried and private table probes denied as expected.
- Python newline/tab inspection for added docs/scripts — pass.
- `git diff --check` — pass.

## Final Notes
- This task creates the suite framework and M4 matrix. The next real hardware validation should copy `docs/validation/results/template-m4-private-addressing.md` to a dated result file and fill it with actual run evidence.
