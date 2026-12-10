# M8-003 — Define protected local authority storage contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-003-define-protected-local-authority-storage-contract
- **Depends on:** M8-002
- **Unblocks:** M8-004
- **Multi-Agent:** required
- **Created:** 2026-06-02
- **Updated:** 2026-06-02

## Why This Task Exists
M8-001 approved protected local authority storage as the immediate companion to the account-authority foundation. The first M8 implementation must not broaden account authority while leaving local keys, counters, request-inbox material, contacts, readable history, pending signed mutations, and audit semantics vague.

This task defines the protected-storage and wipe contract before implementation.

## Scope
- Classify local state by privacy/authority risk.
- Define protection and unlock expectations for account-authority grant private keys, account-control material, counters, pending signed mutation envelopes, request-inbox keys, protocol/session state, readable history, contacts, local audit, temporary files, corrupt/quarantine files, and migration leftovers.
- Define reset/wipe semantics and what must be wiped by Reset local account.
- Define what remains unrecoverable after total device loss.
- Define allowed stepping-stone plaintext persistence, if any, with explicit migration and wipe gates.
- Define Android and Windows validation requirements.

## Out of Scope
- Implementing encrypted storage, PIN/biometric unlock, platform keystore/keychain integration, or migrations.
- Account recovery or recoverable backups.
- Server-readable history, plaintext backup, or backend recovery of request-inbox/session/private keys.
- Second-device sync/fanout.
- Production controller grants.

## Current Plan
1. Read M8-001/M8-002 and current local persistence docs/code. **Done.**
2. Use official docs only for platform secure-storage/library details if needed. **Done.**
3. Draft `docs/m8-protected-local-authority-storage-contract.md`. **Done.**
4. Define state classification, unlock/cache/lock/wipe/migration semantics, and reset behavior. **Done.**
5. Define validation gates for Android, Windows, debug summaries, and migration/wipe tests. **Done.**

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Local storage and wipe semantics affect privacy, durability, recovery expectations, and future migration risk.
- **Suggested agents:**
  - Storage contract agent: inspect current local persistence shape and draft the state classification and wipe model.
  - Platform/security reviewer: check official-doc-backed platform assumptions and storage/key-loss footguns.
- **Reconciliation:** the development manager reconciles the contract and rejects any accidental recovery/backup promise.

## Last Confirmed Checkpoint
- M8-002 completed the account-authority grant foundation contract.
- M8-001 and M8-002 require protected local authority storage and wipe semantics as the immediate companion contract before M8-004 implementation.

## Progress Log

### 2026-06-02 — Started

- The project owner approved moving into M8-003.
- Created branch `task/m8-003-define-protected-local-authority-storage-contract`.
- Marked M8-003 in progress on the board.
- Inventoried current runtime stores:
  - `current_account/current-account.json` stores account id, endpoint id, default alias, profile label, account-control private key, public verifier, key id, counter, and pending regenerate signed envelope.
  - `protocol_state/*.json` stores opaque protocol engine state.
  - `protocol_state/*.request-inbox.json` stores request-inbox private key, public key, target token, and seal key id.
  - `readable_history/*.json` stores conversations and plaintext message bodies.
  - `local_contacts/contacts.json` stores local contacts, nicknames, aliases, linked account/route/conversation refs, and local contact state.
- Checked current reset code and tests:
  - reset clears current account, contacts, readable history, and protocol state;
  - reset refuses unsafe root directories;
  - current-account corrupt quarantine/temp files are cleared;
  - account-bound stores are local-only and fail-fast.
- Checked official platform docs for Android Keystore, Android cryptography/security-crypto deprecation, Android Auto Backup/data-extraction rules, Windows DPAPI, and Flutter application-support storage.
- The first local review attempts could not start because the harness did not support the requested models. Native read-only explorer subagents `Locke` and `Noether` were launched for storage-contract and adversarial platform/security review.
- Drafted `docs/m8-protected-local-authority-storage-contract.md`.

### 2026-06-02 — Contract completed

- Reconciled read-only explorer `Locke`:
  - confirmed the state classification and current-store inventory;
  - highlighted current plaintext JSON stores as implementation handoff risk;
  - called out protocol-state corrupt/quarantine handling as an explicit gate.
- Reconciled adversarial explorer `Noether`:
  - made Android backup/device-transfer exclusion a hard contract gate;
  - tightened Windows non-roaming/non-synced storage requirements;
  - clarified corrupt/quarantine sensitivity;
  - preserved fail-fast reset with conservative partial-wipe state semantics;
  - confirmed total device loss remains unrecoverable for the first sequence.
- Completed `docs/m8-protected-local-authority-storage-contract.md`.
- The contract classifies Class A authority secrets, Class B authority metadata/replay state, Class C local private user data, and Class D non-account preferences.
- The contract defines Android Keystore / backup-rule expectations, Windows DPAPI / non-roaming expectations, migration from plaintext stepping-stone stores, reset/wipe behavior, debug redaction, revocation interaction, and validation gates.

## Exact Next Step
Proceed to M8-004 only with the M8-002 and M8-003 contracts in hand. M8-004 must not claim protected storage complete unless it satisfies this contract's implementation gates.

## Blockers / Questions
- No blockers.

## Relevant Files
- `docs/m8-account-access-trust-authority-redev.md`
- `docs/m8-account-authority-grant-foundation-contract.md`
- `docs/m8-protected-local-authority-storage-contract.md`
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- `apps/flutter_app/lib/src/local/milestone_local_services.dart`
- `apps/flutter_app/lib/src/local/local_current_account_store.dart`
- `apps/flutter_app/lib/src/local/local_account_reset.dart`
- `apps/flutter_app/lib/src/local/local_account_storage_safety.dart`
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `packages/shared_core`
- `apps/flutter_app`

## External Lookup Policy
- `official-docs-only` for Android, Windows, Flutter, Dart, platform secure storage, cryptographic libraries, and filesystem/keychain behavior.
- `none` for product/privacy decisions unless the project owner explicitly asks for external research.

## Completion Criteria
- `docs/m8-protected-local-authority-storage-contract.md` exists and classifies all local authority/privacy-sensitive stores named in scope.
- Contract distinguishes local wipe, backend revocation, alias regeneration, account deletion, and total device loss.
- Contract says revocation disables future authority only and cannot erase already cached readable history/secrets.
- Contract states total device loss remains unrecoverable for the first downstream sequence.
- Contract defines Android/Windows validation gates before implementation can claim protected storage.
- Board row is updated.
- `git diff --check` passes.

## Handoff / Recovery Notes
- If interrupted, preserve the current branch, changed files, state classification progress, and any official-doc questions here.
