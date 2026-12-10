# M6-011 — Improve start-chat and contact picker UX

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** project owner and the development manager
- **Branch:** task/m6-011-improve-start-chat-contact-picker-ux
- **Depends on:** M6-004, M6-005, M6-009
- **Unblocks:** M6/M7 messenger usability polish
- **Multi-Agent:** required
- **Created:** 2026-05-18
- **Updated:** 2026-05-19

## Why This Task Exists
The project owner noticed that the current Start chat flow feels odd compared to normal messengers:

- The main Start chat path asks for a contact code.
- Existing contacts are not presented as the primary way to start/open a chat.
- The optional local nickname field appears while starting a chat, but users usually expect nicknames while creating/editing a contact, not while opening a conversation.

That means the UI currently conflates two separate jobs:

1. **Create/save a contact** — enter/import contact code, set local nickname, save/merge.
2. **Start/open a chat** — pick an existing contact, then open the linked conversation/request shell.

The current flow is functional, but it does not match user expectations. A messenger that makes you paste an identifier every time is technically correct in the same way a login form asking for a database row ID is technically correct. Charming, but not ideal.

## Scope
- Redesign Start chat entry so existing contacts are first-class:
  - show active local contacts in a picker/list;
  - selecting a contact opens the linked conversation or creates/opens the request shell;
  - preserve local nickname precedence in labels.
- Move “enter/paste contact code” into an Add contact / New contact / Use contact code secondary path.
- Move local nickname entry to contact creation/editing rather than primary start-chat, unless explicitly framed as “Save as local contact”.
- Keep privacy semantics:
  - selecting/adding a contact must not perform an availability/account-existence lookup;
  - first send still uses the M5 first-contact request path when no established route exists;
  - copy must avoid “found user” / discovery language.
- Ensure Contacts screen and Start chat share a consistent mental model:
  - contacts are local records;
  - chats are conversations/request shells linked to contacts where possible;
  - unknown inbound senders can be added to contacts from the inbound context.
- Update the safe local agent tooling / mcp-app-inspector integration surfaces as needed for the redesigned flow:
  - read-only summaries should reflect the new picker/add-contact model;
  - any new validation/navigation action must remain debug-only, bounded, lease-gated, and mirrored in cockpit where applicable;
  - do not introduce hidden MCP-only powers or message-send behavior as part of this UX task.

## UX Direction
Recommended shape:

- Home / conversation list button: **New chat**
- New chat screen:
  - Search/pick existing contact list.
  - Secondary action: **Add contact code** / **Use contact code**.
- Add contact code screen:
  - Contact code input.
  - Local nickname input, clearly labeled as saved only on this device.
  - Save & start chat / Save contact.

## Multi-Agent Plan
- **Disposition:** required.
- **Why:** This task crosses product UX, local contact/conversation state, privacy copy, validation tests, and mcp-app-inspector/debug-integration surfaces. A single implementation pass is too likely to miss either user-flow polish or safe inspector parity.
- **Suggested agents:**
  - UX/state implementation agent: update Flutter flow, local contact/chat state wiring, and widget tests; avoid changing inspector/security surfaces unless explicitly scoped.
  - MCP/debug-integration agent: review and patch sigRelay debug integration plus mcp-app-inspector surfaces affected by the new picker/add-contact model; preserve lease/cockpit parity and no hidden MCP-only powers.
  - Review agent: adversarially review privacy semantics, no-discovery copy, production-disabled debug gates, and cross-repo test coverage.
- **Reconciliation:** the development manager reconciles child outputs, resolves contract mismatches between UI and inspector verbs, runs gates in touched repos, and only then reports completion.

## Out of Scope
- Phone address-book integration.
- Server-side/global contact discovery.
- Real account names, login, or identity proof.
- Multi-device contact sync.

## Acceptance Criteria
- A user with at least one saved active contact can start/open a chat by selecting that contact, without re-entering a contact code.
- Contact code entry remains available as an add/import path.
- Local nickname input is framed as contact creation/editing, not random chat creation.
- Existing widget tests are updated and new tests cover:
  - existing-contact picker opens linked conversation/request shell;
  - hidden/blocked contacts are omitted from picker;
  - add-contact-code path saves nickname and opens chat;
  - no account-existence/discovery copy appears.
- mcp-app-inspector / debug-integration surfaces are reviewed and updated if the UX/data shape changes, with gates in both repos where touched.

## Current Plan
1. Run read-only specialist review for the UX/state shape and MCP/debug-integration implications.
2. Reconcile the proposed flow and exact contracts in the main session before edits.
3. Implement the Flutter UX/state changes in a coherent chunk.
4. Update sigRelay debug integration and mcp-app-inspector surfaces only where the redesigned flow changes summaries/actions.
5. Run targeted Flutter/shared-core gates plus mcp-app-inspector gates if touched.

## Last Confirmed Checkpoint
- 2026-05-19: Repo hygiene restored before resuming feature work. `sigRelay` now has checkpoint commit `8c04200` on `task/m6-011-improve-start-chat-contact-picker-ux`; `mcp-app-inspector` now has checkpoint commit `3996a46` on `task/m6-integration-checkpoint`.
- 2026-05-19: M6-011 implementation committed in `sigRelay` commit `a248e87`; related inspector/cockpit wording committed in `mcp-app-inspector` commit `39099b8`.

## Mechanically Known Successful Actions
- 2026-05-19: Read `project/board.md`, M6-009, M6-010, M6-011, and `docs/agent-workflow.md`.
- 2026-05-19: Confirmed M6-009 core live pass is recorded as `completed-core-pass`; optional exhaustive live permutations remain deferred.
- 2026-05-19: Read-only UX/state specialist completed planning; recommended Flutter UI/controller work only, likely no shared_core changes.
- 2026-05-19: Read-only MCP/debug specialist completed planning; recommended no new MCP verbs, only copy/metadata/summary updates if needed.

## Confirmed Completed Work
- M6-011 task scope includes existing-contact picker UX, Add contact/contact-code flow, privacy semantics, and mcp-app-inspector/debug-integration review.
- Multi-agent process metadata and plan are recorded for this task.
- Added `NewChatScreen` and routed the home entry to **New chat**.
- Existing active local contacts are now first-class picker rows; hidden/blocked contacts remain omitted.
- Selecting a chat-ready contact opens the established conversation if present, or creates/opens a local request shell without account lookup.
- Contact-code entry is now a secondary **Add contact code** / **Save & start chat** path with no discovery/account-found copy.
- Debug integration contacts summaries now expose picker eligibility metadata and privacy policy flags for the new picker model.
- mcp-app-inspector/cockpit wording now frames the existing debug navigation verb as Add contact code rather than primary start chat.
- Repo cleanup checkpoints were created before the final M6-011 work, avoiding further feature edits on the old dirty M5 branch.

## Validation
- 2026-05-19: `flutter analyze` — passed.
- 2026-05-19: `flutter test test/widget_test.dart` — passed, including picker/add-contact-code coverage.
- 2026-05-19: `flutter test test/debug/debug_integration_test.dart` — passed.
- 2026-05-19: `npm run typecheck` in `mcp-app-inspector` — passed.
- 2026-05-19: `npm run smoke:cockpit` in `mcp-app-inspector` — passed.
- 2026-05-19: `git diff --check` in touched repos — passed before commits.

## Uncertain / Pending Work
- Broader live Android/Windows validation remains deferred to the milestone/endgame validation pass.
- M6-010 should land deep links into this Add contact / Review contact model.

## Exact Next Step
- Continue with the next planned milestone item, likely M6-010 working contact share links.

## Blockers / Questions
- No product decision blocker.

## Notes
This likely pairs naturally with M6-010 working share links: scanned/opened links should land in the same Add contact / Review contact flow rather than a separate bespoke screen.

The project owner flagged on 2026-05-19 that this task likely needs accompanying mcp-app-inspector/debug-integration updates. Treat that as part of task planning, not as an afterthought — because apparently the inspector does not update itself out of professional courtesy.
