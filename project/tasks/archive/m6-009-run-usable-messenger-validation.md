# M6-009 — Run usable messenger validation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m6-009-run-usable-messenger-validation
- **Depends on:** M6-002, M6-003, M6-004, M6-005, M6-006, M6-007, M6-008
- **Unblocks:** M6 closeout
- **Created:** 2026-05-15
- **Updated:** 2026-05-20

## Why This Task Exists
- M6 adds user-facing messenger basics: local contacts, conversation list, contacts UI, add/start chat by identifier, profile/share contact code, and polished “Not in contacts” UX.
- M6-008 should make those surfaces safely inspectable/controllable for validation through mcp-app-debug inspector.
- M6-009 is the actual end-to-end validation and closeout pass.

## Scope
- Validate M6 on real Android ↔ Windows clients plus fast automated gates.
- Verify local contact model behavior:
  - local-first contact labels;
  - generic identifier/contact-address handling;
  - pre-establishment nickname like “this code is Max”;
  - local nickname precedence.
- Verify conversation list:
  - established conversations appear;
  - active first-contact/request-shell conversations appear;
  - deleted conversations are gone from normal list;
  - blocked conversations are hidden by default;
  - rows sort by latest local activity;
  - “Not in contacts” context appears where appropriate.
- Verify contacts UI:
  - view contacts;
  - edit local nickname;
  - delete/hide local contact;
  - open linked conversation.
- Verify add/start chat by identifier:
  - enter/paste identifier/contact code;
  - optional nickname;
  - no “account found” oracle copy;
  - first send uses M5 privacy-preserving first-contact path;
  - nonexistent/disabled/blocked/unavailable/retired-like states remain ambiguous to sender.
- Verify profile/share contact code:
  - own contact code visible;
  - copy works;
  - link payload generated;
  - QR payload generated;
  - no real login/account-registration implications.
- Verify M6-008 debug/operator integration:
  - locked/no-lease/capability-denied paths;
  - cockpit parity for write/action verbs;
  - bounded summaries/previews;
  - no hidden MCP-only powers;
  - production-disabled behavior.

## Out of Scope
- Real account creation/login/recovery/session management.
- Production-scale abuse/moderation.
- Push notifications.
- Multi-device login/fanout.
- Full identifier lifecycle management beyond preserving seams and validating non-oracle behavior where simulated.

## Current Plan
1. Create M6 validation result template/file.
2. Run fast gates across backend/shared-core/Flutter and mcp-app-inspector if M6-008 touched it.
3. Run local/automated tests for contact/list/add/share UX.
4. Run Android ↔ Windows E2E flows using mcp-app-debug inspector where safe.
5. Capture screenshots/XML/snapshots/SQL as needed.
6. Verify privacy invariants inherited from M5.
7. Stop/cleanup apps and record closeout recommendation.

## Last Confirmed Checkpoint
- M5 closed with full private message-request validation.
- M6 task sequence is planned through M6-008.
- The project owner clarified M6-008 is the testing setup/agent-integration slice, and M6-009 should be the testing itself.

## Mechanically Known Successful Actions
- M5 closeout gates passed.
- Previous M5 validation proved Android ↔ Windows E2E, mcp-app-inspector remote bridge, direct Windows exe launch/stop, Android ADB captures, and privacy SQL evidence collection.

## Confirmed Completed Work
- Task shell created after the project owner identified M6-009 as the validation/testing closeout task.
- 2026-05-16: Read-only M6-008 summaries are available for early safety/inspection checks, but full M6 closeout validation likely needs a next M6-008 action/navigation slice.
- 2026-05-18: M6-008 action/navigation slice is now validation-ready after multi-agent review and fixes. Windows sigRelay was rebuilt/relaunched through remote mcp-app-inspector, debug integration responded, and M6 read summaries worked against the running Windows app. Handoff written at `project/handoffs/2026-05-18-m6-009-ready-to-test.md`.

- 2026-05-18 retry: Core live Android ↔ Windows M6 E2E passed. Android Bob was relaunched against LAN-reachable SpacetimeDB, Bob sent a first-contact request to Windows Alice, Windows Alice saw the inbound request via safe MCP debug surface, Alice replied, Android Bob received the reply, and backend SQL showed request thread/direct conversation/relationship route established. See the [validation result](../../../docs/validation/results/2026-05-18-m6-usable-messenger-agent-assisted.md). Raw captures are kept privately. Remaining caveats are M5-era label cleanup and optional broader live negative/destructive permutations.
- 2026-05-20: the project owner accepted the core M6-009 validation pass for M6 closeout. More thorough live negative/destructive permutations are intentionally deferred to M7 because real account creation/onboarding should make those tests easier, cleaner, and less dependent on configured/dev account scaffolding.

## Uncertain / Pending Work
- Broader live negative/destructive permutations are deferred to M7 after real account creation/onboarding improves setup and test ergonomics.
- M5-era build/profile labels remain a cosmetic/documentation cleanup, not an M6 closeout blocker.

## Exact Next Step
- Close M6 bookkeeping and start M7 planning/redev.

## Blockers / Questions
- No known M6-009 code-side blocker.
- Remote MCP token is intentionally not stored; future live validation sessions need a secure token source or the project owner to provide it again.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-003-add-conversation-list-home-screen.md`
- `project/tasks/m6-004-add-contacts-ui.md`
- `project/tasks/m6-005-add-start-chat-by-identifier.md`
- `project/tasks/m6-006-add-profile-share-contact-code.md`
- `project/tasks/m6-007-polish-not-in-contacts-first-contact-ux.md`
- `project/tasks/m6-008-expose-m6-surfaces-to-mcp-app-inspector.md`
- `docs/validation/`
- `apps/flutter_app/test/`
- The separate debug inspector project.

## Required Starting Context
- M6 implementation task results.
- M5 validation result file for inherited privacy patterns.
- M6-008 security design and dogfood notes.

## External Lookup Policy
- `none`

## Review Notes
- M6 validation should prove product usability and preserve M5 privacy boundaries.
- Do not count debug/operator integration as validation by itself; it is the setup that makes validation safer and less manual.
- Keep final closeout honest: separate blockers, limitations, and follow-up polish.

## Completion Criteria
- M6 result file records pass/fail/deferred for every scenario.
- Fast gates pass.
- Android ↔ Windows live validation covers core user flows.
- M6-008 safe debug inspector integration is verified.
- Privacy/non-enumeration invariants remain intact.
- Cleanup is completed and M6 closeout recommendation is recorded.

## Handoff / Recovery Notes
- This is the M6 equivalent of M5-008: run the matrix, gather evidence, and recommend closeout only if the evidence supports it.
