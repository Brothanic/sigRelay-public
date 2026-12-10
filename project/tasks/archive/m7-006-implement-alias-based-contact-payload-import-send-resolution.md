# M7-006 — Implement alias-based contact payload, import, and send resolution

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m7-006-implement-alias-based-contact-payload-import-send-resolution
- **Depends on:** M7-003, M7-005
- **Unblocks:** M7-008/M7-011
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-23

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Move contact-share payloads to contactAlias identifiers instead of raw accountId.
- Keep import/open-link local-only with no backend validity lookup.
- Route first send through alias resolver to real/sink request target.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Move contact-share payloads to contactAlias identifiers instead of raw accountId.
2. Keep import/open-link local-only with no backend validity lookup.
3. Route first send through alias resolver to real/sink request target.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Touches first-contact anti-enumeration and user-shared identifiers; implementation plus adversarial privacy review.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- Contact share/profile payloads now use `contactAlias` identifiers instead of raw account IDs for the normal M7 path.
- Import/open-link remains local-only and saves alias contacts without backend validity lookup.
- First-contact sends for alias contacts use the alias resolver plus resolved-target submit path instead of passing aliases/raw account refs through the legacy raw resolver.
- Backend `submitMessageRequestToResolvedTarget` requires alias context and revalidates that the cached target token still matches an active alias before delivering; removed/retired aliases sink with the same sender-visible submitted shape.
- Sender request shells persist `targetKind` so alias-origin conversations reconstruct as alias contacts rather than raw account IDs.
- Privacy review findings from the post-diff adversarial pass were handled:
  - fixed cached durable target-token bypass after alias removal;
  - fixed sender-shell identifier-kind loss.

## Validation
- `(cd packages/shared_core && dart test)` — passed, 31/31.
- `(cd apps/flutter_app && flutter analyze)` — passed, no issues.
- `(cd apps/flutter_app && flutter test --reporter compact)` — passed, 85/85.
- `npm --prefix backend/spacetimedb/module run typecheck` — passed.
- `npm --prefix backend/spacetimedb/module test` — passed, 39/39.
- `git diff --check` — passed.

## Uncertain / Pending Work
- No known M7-006 implementation blockers remain.
- Live Android/Windows onboarding validation is deferred to later M7 validation tasks after the remaining onboarding/reset/profile slices land.

## Exact Next Step
- Proceed to M7-007 local current-account/reset work and/or M7-011 validation-suite preparation.

## Blockers / Questions
- None known at closeout.

## Relevant Files
- `docs/contact-share-links.md, packages/shared_core, apps/flutter_app, backend/spacetimedb`

## Required Starting Context
- `project/board.md`
- `docs/deferred-decisions.md`
- `docs/identifier-privacy-model.md`
- `docs/contact-share-links.md`

## External Lookup Policy
- `official-docs-only` for framework/library APIs.
- `none` for product/privacy decisions unless the project owner explicitly asks for research.

## Review Notes
M7 redev agreed the milestone shape:
- generated single-device accounts only; no phone/email/username/password/recovery/multi-device login;
- one provisioning operation creates account, current device/endpoint, request-inbox material, default alias, and local current-account state shape;
- shared contact codes/links/QRs use opaque generated contact aliases, not raw account IDs;
- alias import is local-only; alias resolution happens at send time and returns a target rather than a status/verdict;
- inactive/unknown aliases fall through to the same generic sink behavior as nonexistent/unavailable/private-denial targets;
- Reset local account is local-only and leaves account-local state equivalent to a fresh install;
- Regenerate contact code creates a new default alias and old aliases stop resolving without notifying senders;
- profile/display labels are local-only unless explicitly included in a shared payload;
- client-server transport should require HTTPS/WSS outside explicit local/dev mode.

## Completion Criteria
- Task-specific contract or implementation is complete.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
- Board row is updated with completion status and next step.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
