# M6-008 — Expose M6 surfaces to mcp-app-inspector / local agent tooling safely

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager, with security review before implementation
- **Branch:** task/m6-008-expose-m6-surfaces-to-mcp-app-inspector
- **Depends on:** M6-002, M6-003, M6-004, M6-005, M6-006, M6-007
- **Unblocks:** agent-assisted validation, future safe local agent tooling app interaction
- **Created:** 2026-05-15
- **Updated:** 2026-05-20

## Why This Task Exists
- M6 adds useful app surfaces: local contacts, conversation list, add/start chat by identifier, profile/share contact code, and polished first-contact UX.
- mcp-app-inspector and eventually local agent tooling should be able to inspect and validate those surfaces through narrow, app-owned, debug-only verbs.
- This is security-sensitive. A careless integration could become an app backdoor, message exfiltration surface, or arbitrary automation/control channel. M6-008 is testing setup / safe agent-integration infrastructure; M6-009 owns the actual validation closeout.

## Scope
- Design and implement narrow debug/operator integration for M6 surfaces, likely including:
  - read bounded conversation-list summary;
  - read bounded contacts summary;
  - read current profile/share payload metadata;
  - set/edit local contact nickname for validation, if cockpit parity exists;
  - start/open chat by identifier for validation, if cockpit parity exists;
  - set/submit draft only through existing bounded debug integration patterns.
- Mirror approved cockpit controls; no hidden MCP-only powers.
- Use the existing mcp-app-inspector broker/operator lease model and app debug-integration model.
- Keep outputs bounded and privacy-conscious: summaries/previews only, no unbounded plaintext/contact dumps.
- Preserve production separation: debug-only compile/runtime gates and tests proving this cannot ship enabled in production.
- Add explicit docs and validation recipes for safe local agent tooling/mcp-app-inspector use.

## Out of Scope
- Generic shell, filesystem, network, UI automation, arbitrary selectors, arbitrary process/window control, or arbitrary message/database access.
- Production app remote-control APIs.
- Background agent sending real messages without explicit operator/user-approved action.
- Full contact export/import.
- Identity/account login integration.

## Current Plan
1. Write a short security design/threat model before implementation.
2. Define exact allowed verbs and their cockpit equivalents.
3. Add app-side debug integration methods behind debug/runtime gates.
4. Add mcp-app-inspector broker/MCP/cockpit plumbing with operator lease capabilities.
5. Add tests for locked state, missing lease, capability denial, bounded outputs, cockpit parity, and production-disabled behavior.
6. Dogfood only after the project owner approves the design and grants any needed operator token/lease.

## Last Confirmed Checkpoint
- The project owner explicitly flagged this as security-relevant and requiring extra care.
- Existing mcp-app-inspector security principles remain in force:
  - no generic `shell.run`;
  - no hidden MCP-only controls;
  - MCP mirrors cockpit-approved controls;
  - MCP cannot arm itself;
  - remote/non-loopback MCP requires bearer token and Host allowlist;
  - broker/operator lease remains local authority;
  - bounded diagnostics/previews only.

## Mechanically Known Successful Actions
- Previous M5 debug integration/cockpit/MCP bridge was dogfooded successfully for bounded conversation snapshot/draft controls and Windows direct-exe validation.
- M5 closeout gates passed.

## Confirmed Completed Work
- Task shell created after the project owner agreed this should be a careful security-sensitive M6 slice.
- 2026-05-16: Started the security/design gate by adding `docs/debug-inspector-security.md`, framing the two perspectives: sigRelay owns app/privacy rules; the debug inspector owns operator authority/audit. Initial recommendation is read-only M6 summaries first, with write/send verbs deferred until gates and cockpit parity are proven.
- 2026-05-16: the project owner noted that account access on multiple devices and third-party tool access feel related enough for M7. Recorded this in deferred decisions and integration-security docs: production-grade controller pairing belongs with M7 identity/security planning as a sibling track to multi-device/account access.
- 2026-05-16: the project owner approved the M6-008 first implementation slice as read-only only: bounded conversation-list summary, bounded contacts summary, profile/share metadata summary, and current first-contact UX/status summary. Write/send/start-chat/contact-edit verbs remain out of scope.
- 2026-05-16: Implemented the approved read-only slice in sigRelay debug integration and mcp-app-inspector broker/MCP/cockpit plumbing. Added app-side methods `m6.conversationList.summary.read`, `m6.contacts.summary.read`, `m6.profileShare.summary.read`, and `m6.firstContact.status.read`, mapped through lease-gated `app.integration.m6.*` inspector capabilities. The development manager review patched first-contact action copy to match M6 UI (`Hide chat`) and removed raw row-id exposure from the conversation-list summary.
- 2026-05-16: Gates passed for the read-only slice: `flutter test test/debug/debug_integration_test.dart`, `flutter test test/widget_test.dart`, full `flutter test`, `flutter analyze`, mcp-app-inspector `npm run typecheck`, `npm run smoke:app-integration`, `npm run smoke:broker`, `npm run smoke:cockpit`, `npm run smoke:mcp-http`, and `git diff --check` in both repos.
- 2026-05-16: the project owner correctly pushed back that M6-008 should not be considered fully done yet. The read-only slice is complete, but full M6 validation likely needs safe cockpit-parity controls for navigation/start-chat/add-contact-style flows. Reopened M6-008 as in-progress and marked M6-009 only partial-ready.
- 2026-05-17: Implemented the approved narrow action/navigation slice without message-send powers: `m6.startChatByIdentifier.open`, `m6.contact.nickname.set`, and `m6.contact.hide`. These are bounded debug-only app-owned verbs with matching mcp-app-inspector lease capabilities and cockpit controls; result payloads explicitly state local-only/no-send/no-peer-notify/no-account-availability-confirmation semantics.
- 2026-05-17: mcp-app-inspector plumbing now includes broker/MCP/cockpit parity for the three M6 controls, operator lease capabilities, config schema updates, and smoke coverage for locked/scoped integration plus the new M6 action verbs. Gates passed on mcp-app-inspector: `npm run smoke:app-integration`, `npm run typecheck`, `npm test`, and `git diff --check`. Earlier sigRelay app-side gate for this slice passed: `flutter analyze`.
- 2026-05-18: Multi-agent review caught two app-side blockers: stale debug tests and a too-broad local-only claim because action responses could call summary helpers that initialize/refresh backend state. Patched by adding a debug-only local start-chat helper, removing post-action summary calls from nickname/hide, and adding direct tests for allowed M6 action verbs, handler-required behavior, parameter bounds, and unapproved method denial. Gates passed: sigRelay `flutter test test/debug/debug_integration_test.dart`, `flutter analyze`, `flutter test test/widget_test.dart`, full `flutter test`; mcp-app-inspector `npm run typecheck`, `npm test`; `git diff --check` in both repos.
- 2026-05-18: Windows dogfood for the M6-008 exposure succeeded through remote mcp-app-inspector: Windows build succeeded, app launched as inspector-owned process, `app.integration.ping` and `app.integration.status.read` worked, and all four M6 read summaries responded from the running Windows app. Temporary mcporter config containing the token was deleted after use.
- 2026-05-20: Accepted M6-008 as complete for M6 closeout after M6-009 core validation passed. The implemented scope is safe read summaries plus cockpit-parity local-only navigation/contact controls; message send, draft-submit expansion, production controller pairing, and broader write authority remain out of M6 scope.

## Uncertain / Pending Work
- Message-send/draft-submit powers remain separate from this M6 action/navigation slice and should not be used without explicit future design/approval.
- local agent tooling-facing write flows need extra confirmation semantics beyond the current dogfood pairing token before production-grade use.

## Exact Next Step
- None for M6. Treat M6-008 as complete; revisit broader controller/write semantics during M7 identity/account/controller-pairing planning.

## Blockers / Questions
- No known M6-008 code-side blocker.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-003-add-conversation-list-home-screen.md`
- `project/tasks/m6-004-add-contacts-ui.md`
- `project/tasks/m6-005-add-start-chat-by-identifier.md`
- `project/tasks/m6-006-add-profile-share-contact-code.md`
- `project/tasks/m6-007-polish-not-in-contacts-first-contact-ux.md`
- The separate debug inspector source.
- `docs/debug-inspector-security.md`
- `$SIGRELAY_REPO_ROOT/apps/flutter_app/lib/src/debug/debug_integration.dart`
- `$SIGRELAY_REPO_ROOT/apps/flutter_app/test/debug/debug_integration_test.dart`

## Required Starting Context
- Existing mcp-app-inspector broker/operator lease docs and security model.
- M6 product surfaces and their tests.
- `docs/deferred-decisions.md` Windows validation/security notes.

## External Lookup Policy
- `none` unless a specific MCP/local agent tooling SDK behavior requires official docs.

## Review Notes
- Treat this like security-sensitive native/debug tooling, not ordinary UI plumbing.
- Prefer read-only first unless a write verb is clearly needed and has cockpit parity.
- Message send/start-chat actions are especially sensitive; require explicit operator-approved command path and bounded inputs.
- Do not expose secrets, bearer tokens, raw unbounded plaintext history, full contact exports, or account/device internals.

## Completion Criteria
- Security design/threat model is reviewed before implementation.
- Exact debug verbs and lease capabilities are documented.
- Cockpit parity exists for all MCP write/action verbs.
- App integration is debug-only/runtime-gated and production-disabled by tests.
- Outputs are bounded and privacy-conscious.
- Locked/no-lease/wrong-capability tests pass.
- Dogfood evidence confirms local agent tooling/mcp-app-inspector can validate M6 surfaces safely.

## Handoff / Recovery Notes
- This is the M6 bridge toward agent-assisted app use. Done well, local agent tooling can interact with sigRelay through narrow app-owned verbs. Done badly, it becomes a backdoor. Proceed accordingly; future-us deserves fewer cursed artifacts.
