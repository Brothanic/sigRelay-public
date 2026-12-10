# M7-017 — Refine validation suite from manual dogfooding findings

## Status
done

## Context
Manual Android ↔ Windows dogfooding during M7 has been useful in two different ways:

1. **Exploratory discovery:** the project owner’s manual testing surfaced product/architecture questions that were not obvious from existing contracts, such as the user-facing distinction between invite aliases/contact codes and established relationship-route identifiers.
2. **Regression discovery:** Manual testing also surfaced catchable implementation bugs, such as Android showing split/duplicate chats after a Windows reply arrived while Android was closed and later replayed retained envelopes.

The first category belongs in design/deferred-decision notes. The second category should feed the automated suite or an explicit live-validation checklist so the same class of bug is not rediscovered by hand.

## Triggering Examples
- **Already converted to automated coverage:** duplicate/split-chat restart catch-up regression. Added widget test `established reply after restart merges persisted sender contact-alias request shell` in `apps/flutter_app/test/widget_test.dart`.
- **Design/deferred note, not a test yet:** invite identifier vs established-route identifier semantics, including one-to-one vs many-to-one invite establishment and whether alias retirement can optionally revoke relationships created through that alias.
- **Likely checklist/tooling coverage candidates:** split route expectations for Windows Tailscale URI vs Android LAN URI; restart/replay/catch-up behavior; stale Android contact-link consumption; regenerate old/new/never alias matrix.

## Working Rule
Every new manual dogfood finding should be classified before it fades from context: design/deferred note, automated regression, live-validation checklist item, or environment/runbook fix. If it was a catchable bug and no automated/checklist coverage is added, record why.

## Scope
- Review manual M7 dogfood findings from M7-012 through M7-016.
- Classify each finding as:
  - design/deferred decision;
  - unit/widget regression;
  - shared-core/backend integration regression;
  - live validation checklist/tooling gap;
  - environment/runbook issue.
- Verify existing automated coverage for each catchable bug, including the duplicate/split-chat regression.
- Add missing low-cost automated regressions where practical.
- Update validation runbooks/checklists for cases that must remain live/manual/device-backed.

## Non-goals
- Do not redesign rich identifier management here.
- Do not require every live-device race to become normal CI coverage.
- Do not expand mcp-app-inspector powers unless a specific validation gap proves it is needed and the security model is reviewed separately.

## Acceptance Criteria
- A short triage table exists mapping recent manual findings to coverage/design/checklist outcomes.
- Duplicate/split-chat regression remains covered by an automated test and named in the triage.
- At least the obvious live-only gaps are added to the validation checklist/runbook.
- Any newly added tests pass, plus relevant existing gates.


## Triage Table

| Finding / source | Classification | Coverage / outcome | Follow-up |
|---|---|---|---|
| M7-012 Windows dogfood initially depended on manual env/profile state and could silently fall back to dev-local account-control, breaking signed regenerate. | environment/runbook issue + tooling gap | Fixed during M7-012 with first-class dogfood profile/runtime generation and focused bridge/profile tests recorded in M7-012. | Keep validation instructions on first-class profile tooling; preflight should confirm URI/database/runtime/plaintext defines and required M7 verbs/capabilities, not reintroduce manual PowerShell env setup as the normal path. |
| M7-012 Windows protocol-handler launch could create duplicate/no-pipe app state after `sigrelay://contact` dispatch. | live validation checklist/tooling gap | Not appropriate for normal unit coverage because it depends on Windows shell/process ownership. Added to live checklist as a state to detect and recover from before continuing inspector-owned validation. | Future inspector hardening task can make duplicate exact-executable leftovers clearer/safer to clean up; current checklist requires one visible inspector-owned app, reachable debug pipe, and current executable before scenario steps. |
| M7-012 follow-up: first-class `spacetimedb-http-m7` runtime naming is still deferred while current dogfood tooling reuses the supported SpacetimeDB runtime path. | environment/runbook issue / deferred cleanup | Non-blocking follow-up recorded in M7-012; validation preflight now focuses on effective runtime/profile correctness. | Rename/add first-class runtime when it reduces ambiguity, but do not treat naming alone as a product behavior change. |
| M7-012/M7-013 Windows and Android require split backend routes to the same Mac-hosted DB: Windows via Tailscale, Android via LAN. | environment/runbook issue | Documented in `docs/validation/agent-driven-device-testing.md`; carried into the M7 live checklist. | Re-check reachability before forcing one URI across both clients. |
| M7-012 contact-link import/save failed when request refresh was unavailable and 64-char aliases were used. | unit/widget regression | Covered by `contact share link opens review flow and saves locally` and `64-char contact alias links save locally when request refresh fails`. | No extra live-only follow-up beyond normal contact-link import checklist. |
| M7-012 regenerate old/new/never alias privacy matrix only became trustworthy after real account-control provisioning worked. | live validation checklist + existing automated privacy coverage | Scenario matrix already includes M7-ODP-09/12/13; added explicit dogfood checklist item requiring old regenerated alias, new active alias, never-created alias, and backend sink/thread/message count comparison when practical. | Keep live matrix when alias/regenerate/reset semantics change; do not rely on screenshots alone if structured sender-result export becomes cheap. |
| M7-013 Windows reply to Android-originated request failed with bootstrap mismatch because the reply path used stale configured peer context. | automated regression | Covered by protocol tests for dynamic requester bootstrap and mismatch rejection, plus widget/controller reply-establishment coverage; live smoke passed. | No open follow-up. |
| M7-014 Android reconnect/list refresh could recursively re-enter initialization and stack overflow. | unit/widget regression | Covered by `conversation list refresh listener reuses in-flight initialization`. | Broader offline/reconnect UX remains a future product task, not an M7-017 gap. |
| M7-015 Android showed separate request-shell and established DM rows after a Windows reply. | unit/widget regression + live smoke | Covered by `established reply merges sender contact-alias request shell into one chat row`; live smoke recorded in M7-015. | No open follow-up for the in-memory shell path. |
| M7-015 follow-up: Android restart/catch-up could still split the saved alias request shell and retained established reply because `_senderRequestShell` was transient. | unit/widget regression | Covered by new `established reply after restart merges persisted sender contact-alias request shell`; live dogfood notes recorded in M7-015 follow-up. | Include restart/catch-up variant in live checklist for future messaging establishment changes. |
| M7-016 Android replayed a stale contact link after reset/recreate account because the initial intent was not consumed. | unit/widget regression + Android build gate | Covered by `stale native initial contact link is ignored after first handling`; Android build/analyze gates recorded in M7-016. | Added contact-link consumption/reset variant to live checklist. |
| project owner’s manual testing surfaced invite/contact-code identifier vs established-route identifier product semantics. | design/deferred decision | Recorded in `docs/deferred-decisions.md` under rich contact alias/identifier management. | Requires collaborative redev in a later identifier-management milestone; not a hidden M7.5 refactor decision. |

## Validation Checklist Updates

Updated `docs/validation/m7-onboarding-deferred-privacy.md` with a manual-dogfooding carry-forward checklist covering:

- route split sanity for Windows/Tailscale and Android/LAN against the same database;
- Windows protocol-handler duplicate/no-pipe recovery before inspector-owned validation continues, including one visible current executable and reachable debug pipe preflight;
- inbound request reply establishment;
- Android restart/catch-up reconciliation for retained established replies;
- stale Android contact-link consumption across reset/recreate;
- regenerate/reset old/new/never alias comparison, including backend sink/thread/message counts where practical;
- evidence hygiene for `.m7-validation/` artifacts.

## Gates

- 2026-05-31: `cd apps/flutter_app && flutter test test/widget_test.dart --plain-name 'established reply after restart merges persisted sender contact-alias request shell'` — pass.
- 2026-05-31: `cd apps/flutter_app && flutter test test/widget_test.dart` — pass.
- 2026-05-31: `cd apps/flutter_app && flutter test test/protocol/sigrelay_protocol_messaging_test.dart` — pass.
- 2026-05-31: `cd apps/flutter_app && flutter test test/spacetimedb_http_bridge_test.dart` — pass.
- 2026-05-31: `cd apps/flutter_app && flutter analyze` — pass.
- 2026-05-31: `git diff --check` — pass.

## Outcome

M7-017 converted the recent manual dogfood findings into durable coverage buckets instead of leaving them as anecdotes. Catchable app bugs now have named regressions; live-only/device/process issues are in the validation checklist; product semantics went to deferred decisions; and `.m7-validation/` evidence was moved out of the repo before closeout.


## Non-blocking Follow-ups Named During Triage

- Harden Windows protocol-handler dogfood against duplicate/no-pipe configured-app process states in `mcp-app-inspector`.
- Add structured Android sender-result export/debug evidence if screenshot/XML parsing remains brittle for alias-matrix validation.
- Consider first-class `spacetimedb-http-m7` runtime naming to reduce validation-profile ambiguity.
