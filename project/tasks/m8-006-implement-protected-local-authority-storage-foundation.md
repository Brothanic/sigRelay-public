# M8-006 — Implement protected local authority storage foundation

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-006-implement-protected-local-authority-storage-foundation
- **Depends on:** M8-005
- **Unblocks:** later M8 device-pairing/controller/recovery design tasks
- **Multi-Agent:** required
- **Created:** 2026-06-03
- **Updated:** 2026-06-12

## Why This Task Exists
M8 needs a protected local authority/protocol storage foundation before broader account authority, second-device pairing, recovery, or controller powers can be added honestly.

M8-005 approved a narrow first implementation boundary: protect Class A+B authority/protocol state now, and defer Class C readable history/contact protection to a later local private data vault milestone with a coherent unlock policy such as PIN and/or biometrics.

## Scope
- Implement protected storage for Class A+B current-account state.
- Implement protected storage for Class A+B protocol identity/session state.
- Implement protected storage for Class A+B request-inbox key state.
- Add Android platform-backed protection and explicit backup/data-extraction exclusion gates.
- Add Windows local user/device-bound protection and non-roaming storage posture.
- Add reset gates for active, pending, temp, corrupt, quarantine, migration, and partially written protected authority/protocol state.

## Out of Scope
- Anything outside the approved M8-005 implementation packet.
- Product-grade Class C readable-history/contact encryption. This belongs in a future local private data vault/unlock milestone, likely including PIN and/or biometrics.
- Password login, reusable login, recovery, restore account, second-device pairing, controller authority, grant listing, or grant revocation.
- Server-readable plaintext history, backup/restore of authority secrets, or backend recovery of request-inbox/session/private keys.

## Last Confirmed Checkpoint
- Protected current-account, protocol identity/session, and request-inbox stores are implemented with protected JSON envelopes and platform-backed codecs.
- Current-account coexistence, protected failure handling, protocol reset-race protection, Windows non-roaming path checks, and protocol/request-inbox divergent legacy fail-closed behavior have focused regressions.
- Local Dart/Flutter analysis, focused and full touched suites, Android debug build, merged debug manifest backup/data-extraction checks, `git diff --check`, adversarial subagent reviews, and Windows runner compile/live DPAPI smoke are green as of 2026-06-12.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits below retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Blockers / Questions
- None for M8-006.

## Implementation Packet — Approved by M8-005

This packet was approved by the project owner during M8-005 on 2026-06-03.

### Approved claim if implemented

M8-006 may claim only:
- protected local authority/protocol storage foundation for Class A+B current-account, protocol identity/session, and request-inbox state;
- explicit Android backup/data-extraction posture for Class A/B/C paths;
- explicit Windows local/non-roaming user-bound protection posture;
- reset/wipe coverage for protected and legacy plaintext authority/protocol state.

M8-006 must not claim:
- readable history encryption complete;
- local contacts encryption complete;
- full product-grade local privacy complete;
- app unlock/PIN/biometric model complete;
- recovery, backup/restore, second-device restore, or controller authority.

### State boundary

Protect these stores first:
- `sigrelay/current_account/current-account.json`
  - account-control private key;
  - account/grant/key ids;
  - public verifier;
  - default alias and locator continuity fields;
  - next counter;
  - pending regenerate/result-read retry state and signed envelopes.
- `sigrelay/protocol_state/*.json`
  - protocol engine opaque state;
  - protocol account/endpoint/public identity metadata needed to bind the state.
- `sigrelay/protocol_state/*.request-inbox.json`
  - request-inbox private key;
  - target token, seal key id, public key, account/endpoint binding metadata.

Leave these stores for a tracked follow-up:
- `sigrelay/readable_history/*.json`;
- `sigrelay/local_contacts/contacts.json`.

The follow-up should be a dedicated local private data vault/unlock milestone, not an incidental widening of M8-006.

### Architecture direction

Use an app-level protected storage layer rather than ad hoc encryption in each store.

Expected shape:
- authenticated encrypted file envelope for JSON payloads;
- platform-wrapped root/content key separate from encrypted payload files;
- deterministic envelope metadata with schema/version/purpose/store id;
- purpose binding so current-account ciphertext cannot be replayed as protocol/request-inbox state;
- no plaintext temp files for protected writes;
- atomic protected writes using encrypted temp files followed by rename;
- no silent downgrade to plaintext after protected storage exists.

Platform gates:
- Android must use Android Keystore or an equivalent official platform-backed key boundary for non-exportable key material or wrapping.
- Android must explicitly configure backup/data-extraction behavior. Source XML alone is not enough; validate the merged release manifest.
- Windows must use current-user DPAPI or an equivalent local user/device-bound primitive. Do not use machine-wide protection without separate review.
- Windows payload location must be local/non-roaming and must reject temp, project, Google Drive, Syncthing, inspector export, and roaming paths for protected runtime state.

### Migration posture

Rules:
- protected file wins if present;
- plaintext migration only accepts recognized existing schema versions;
- write the protected replacement successfully before deleting plaintext;
- after successful migration, delete legacy plaintext active files, `.tmp-*`, `.corrupt-*`, quarantine files, and migration backups for the migrated stores;
- if platform key unwrap, decrypt, authentication, schema validation, or migration fails, fail closed;
- protected storage failure must not be treated as first-run/no-account state;
- do not rewrite legacy signed pending envelopes except as encrypted bytes inside the protected store.

### Reset/wipe posture

Reset local account remains local-only and fail-fast.

Reset must wipe:
- protected current-account files;
- protected protocol identity/session files;
- protected request-inbox files;
- wrapped key metadata for those stores;
- legacy plaintext active files;
- plaintext temp files;
- corrupt/quarantine files;
- migration backups and interrupted protected-write files.

Tests must inject failure at store/key deletion steps and prove:
- no success/fresh-install claim is made on failure;
- no backend reset/delete/revoke mutation occurs;
- debug output remains redacted;
- a later reset retry can finish cleanup.

### Race and resurrection gates

Current-account writes already serialize `saveCurrentAccount`, `updateCurrentAccount`, and `clearCurrentAccount`. M8-006 must preserve that behavior.

Protocol/request-inbox writes need equivalent reset-race protection. Add tests proving in-flight initialize/encrypt/decrypt/save paths cannot recreate protected protocol/request-inbox state after Reset local account.

### Debug/log/inspector gates

After M8-006, debug tests must scan current-account, conversation, reset, and share export surfaces for accidental leakage of:
- raw account ids;
- endpoint ids;
- grant ids;
- key ids;
- counters;
- signed envelopes;
- private keys;
- aliases where not explicitly exported;
- route/conversation refs where not explicitly approved;
- protected storage paths;
- platform key errors or raw exception text.

`m7.sharePayload.export` may remain a named sensitive contact-share export, but it must not return authority ids, private keys, counters, signed envelopes, protected paths, or backend status.

### Minimum validation

Expected local gates:
- `flutter analyze` in `apps/flutter_app`;
- focused current-account/protected-storage/reset tests in `apps/flutter_app`;
- protocol storage tests in `apps/flutter_app/test/protocol/sigrelay_protocol_messaging_test.dart`;
- debug redaction tests in `apps/flutter_app/test/debug/debug_integration_test.dart`;
- Android merged manifest/resource validation proving explicit backup/data-extraction posture;
- Windows protected-key/non-roaming path validation or documented manual gate if not fully automatable on Mac;
- `git diff --check`.

## Relevant Files
- [m8-005-plan-protected-local-authority-storage-implementation](m8-005-plan-protected-local-authority-storage-implementation.md)
- [m8-protected-local-authority-storage-contract](../../docs/m8-protected-local-authority-storage-contract.md)
- `packages/shared_core/`
- `apps/flutter_app/`

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.
