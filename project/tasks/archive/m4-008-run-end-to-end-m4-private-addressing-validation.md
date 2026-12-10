# M4-008 — Run end-to-end M4 private addressing validation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m4-008-run-end-to-end-m4-private-addressing-validation
- **Depends on:** M4-007
- **Unblocks:** M4 closeout
- **Created:** 2026-05-06
- **Updated:** 2026-05-08

## Why This Task Exists
- After the M4 implementation and edge-case tests, the project needs honest Android ↔ Windows validation that the private addressing/contact bootstrap foundation works in the real app path.

## Scope
- Run fresh Android ↔ Windows validation through first-contact pending flow.
- Verify first reply establishes the relationship.
- Verify subsequent sends use established CRDH route state.
- Inspect backend/public views for raw endpoint leakage.
- Document limits and follow-up product work.

## Out of Scope
- No production deployment.
- No full offline queued-send feature.
- No multi-device fanout validation beyond M4 seams.

## Current Plan
1. Prepare fresh validation accounts/state.
2. Run backend and app with M4 configuration.
3. Validate first contact, first reply establishment, subsequent bidirectional sends, restart where useful, and backend visibility.
4. Record screenshots/logs/findings and close or split blockers.

## Last Confirmed Checkpoint
- M4-001 redev confirmed the private addressing/contact bootstrap direction: CRDH, relationship routes, protocol lineage, one-checkmark send acknowledgement, pending first-contact, and CRDH-only send routing.

## Mechanically Known Successful Actions
- 2026-05-08: Started task branch from completed M4-007 (`a2bb330`) after the project owner approved creating repeatable M4 run/build scripts.
- 2026-05-08: Confirmed current runnable app path was still only the `spacetimedb-http-m2` runtime internally; M4-008 should add M4 aliases/scripts rather than hand-run old M2 scripts.
- 2026-05-08: Added M4 Android/Windows launch scripts and native protocol bridge build/staging helpers for repeatable milestone validation automation.
- 2026-05-08: Validated script syntax, bridge helper help output, host debug bridge build, Android debug bridge build/staging, Android release bridge build/staging, Flutter analyze, Flutter tests, and whitespace diff check.
- 2026-05-08: Fixed backend schema index names so the SpacetimeDB module publishes locally.
- 2026-05-08: Fixed Android validation networking after ADB confirmed the phone could not reach the macOS development host's Tailscale IP (`relay-tailnet.example.invalid`) but could reach the Mac LAN IP (`relay-lan.example.invalid:3000`). Android scripts now auto-detect the Mac LAN IP by default.
- 2026-05-08: Fixed SpacetimeDB JS runtime incompatibilities caught during real app launch/send:
  - opaque CRDH/lineage token generation now uses `ctx.random.fill(...)` instead of global `crypto`;
  - sink lookup paths use generated unique-column finders instead of removed explicit index accessors.
- 2026-05-08: the project owner confirmed real Android ↔ Windows sending works back and forth after the fixes.
- 2026-05-08: Public backend inspection showed `direct_conversation` and `ciphertext_envelope` are queryable, while private endpoint/route metadata tables reject public SQL access. `ciphertext_envelope` rows contain account IDs, conversation IDs, CRDH metadata, message kind, one-time-prekey reference, and sender protocol address, but no raw endpoint IDs.

## Confirmed Completed Work
- Task definition created from the M4-001 confirmed design.
- Repeatable M4 launch/build automation added for Android and Windows validation setup.
- Fresh local SpacetimeDB database published as `<m4-regression-db>`.
- Real Android phone (`acct-bob-m4`) and Windows app (`acct-alice-m4`) launched against the same backend.
- Real bidirectional sends succeeded through the Rust/libsignal + SpacetimeDB M4 runtime alias.
- Backend public/private visibility check passed for the M4 privacy seam: raw endpoint/route/lineage tables are private, and public ciphertext state does not expose raw endpoint IDs.

## Uncertain / Pending Work
- Restart/durable recovery was not exhaustively revalidated in this task beyond the already-working local readable/protocol state paths. If desired, make that a focused follow-up rather than blocking M4 closeout.
- UI copy is still confusing: the Android header shows `M4 Phone Bob -> M4 Windows Alice` under a title of `M4 Windows Alice`. This is not a protocol blocker, but should be cleaned up before broader demos.

## Exact Next Step
- Close M4-008 and proceed to M4 closeout / next milestone planning.

## Blockers / Questions
- None for M4-008 closeout.

## Relevant Files
- `scripts/build-protocol-bridges.sh`
- `scripts/build-protocol-bridges.ps1`
- `scripts/run-m4-android.sh`
- `scripts/run-m4-android-debug.sh`
- `scripts/run-m4-windows.ps1`
- `docs/m4-validation.md`
- `scripts/run-m2-android.sh`
- `scripts/run-m2-windows.ps1`
- `backend/spacetimedb/module/src/index.ts`
- `apps/flutter_app/`
- `project/tasks/m4-008-run-end-to-end-m4-private-addressing-validation.md`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- All M4 implementation task files/results

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Fresh Android ↔ Windows M4 first-contact and established send path works.
- Backend inspection confirms public/client-readable state does not expose raw endpoint IDs.
- Known limitations are documented honestly.
- M4 closeout recommendation is recorded.

## Handoff / Recovery Notes
- Start by reading M4-001 confirmed decisions and this task file. Keep changes narrow enough for review and run the smallest meaningful validation before marking complete.

## Full Validation Suite Rerun — 2026-05-08
- **Result:** Pass; M4 closeout recommended.
- **Result file:** `docs/validation/results/2026-05-08-m4-private-addressing-full.md`.
- **Backend:** local SpacetimeDB database `<full-validation-db>`, identity `<database-identity>`.
- **Clients:** Windows/Alice (`<alice-account-id>`) and Android/Bob (`<bob-account-id>`).
- **Observed flow:** fresh Alice first contact reached Android; Bob reciprocal reply reached Windows; subsequent established Alice→Bob and Bob→Alice sends worked; Android restart preserved history; Windows restart preserved history and a post-restart Alice→Bob send reached Android.
- **Public/private state:** final unauthenticated HTTP SQL inspection found five CRDH-routed ciphertext rows, private endpoint/route metadata tables denied public SQL access, and no full-run raw endpoint IDs appeared in public evidence.
- **Negative probes:** valid sender to nonexistent recipient returned a pending-shaped first-contact receipt with no bootstrap material/CRDH; random never-issued CRDH failed without creating a public envelope. The first live negative probe found and fixed a `findFirstContactRequestSink` generated-index misuse; final fix commit: `be6a441 fix: make first-contact sink lookup live-safe`.

## Final Validation Result — 2026-05-08
- **Result:** Pass.
- **Backend:** local SpacetimeDB server at `0.0.0.0:3000`, database `<m4-regression-db>`, identity `<m4-regression-database-identity>`.
- **Clients:** Windows/Alice (`acct-alice-m4`) and Android/Bob (`acct-bob-m4`).
- **Observed flow:** Android/Bob and Windows/Alice sent messages back and forth successfully after backend/runtime fixes.
- **Public state check:**
  - `direct_conversation` returned only the canonical direct conversation row.
  - `ciphertext_envelope` returned server/client message IDs, conversation ID, sender/recipient account IDs, ciphertext metadata, and delivery state.
  - Private tables (`account_endpoint`, `contact_route_device_handle`, `ciphertext_envelope_route_metadata`) rejected public SQL access.
  - `ciphertext_envelope.encryption_metadata` used `sigrelay_protocol_recipient_contact_route_device_handle` and did not expose raw endpoint IDs.
- **Known limitations:** encrypted non-enumerating first-message UX remains a deferred P0 design; M4 uses request-only first contact for non-enumeration honesty.
