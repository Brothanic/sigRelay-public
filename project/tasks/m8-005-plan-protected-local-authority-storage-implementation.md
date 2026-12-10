# M8-005 — Plan protected local authority storage implementation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-005-plan-protected-local-authority-storage-implementation
- **Depends on:** M8-003, M8-004
- **Unblocks:** M8-006
- **Multi-Agent:** required
- **Created:** 2026-06-03
- **Updated:** 2026-06-03

## Why This Task Exists
M8-004 implemented the existing-device account-authority grant foundation, but deliberately did not claim protected local storage complete. The next implementation touches authority secrets, platform-backed key handling, reset/wipe semantics, migration behavior, and Android/Windows packaging rules.

This task exists to run the redev and adversarial planning pass before code, so M8-006 has a concrete implementation packet instead of a vague instruction to "encrypt the stuff." History has already expressed its opinion on that style.

## Scope
- Reconcile the M8-003 protected-storage contract with the current M8-004 code state.
- Inventory current local stores and identify which files/fields M8-006 should touch first.
- Decide the first implementation slice boundary:
  - Class A authority secrets only;
  - Class A plus Class B authority metadata/replay/pending state;
  - or a broader account-bound encrypted store if justified.
- Decide the storage architecture and migration posture for Android, Windows, and test/local development.
- Decide the platform-backed protection approach and failure behavior:
  - Android Keystore or equivalent platform-backed wrapping;
  - Windows DPAPI or equivalent local user/device-bound protection;
  - non-roaming/non-backup expectations.
- Define reset/wipe requirements for active, pending, temp, corrupt, quarantine, migration, and partially written protected state.
- Define debug/log/inspector redaction gates.
- Produce a precise M8-006 implementation context packet and validation matrix.

## Out of Scope
- Implementing protected storage code.
- Adding password login, recovery, reusable auth, second-device pairing, controller authority, grant listing, or grant revocation.
- Claiming readable history/contact storage is product-grade encrypted unless explicitly chosen and justified during redev.
- Changing backend authority semantics beyond any local-storage-driven protocol compatibility notes.
- Adding backup or restore of account authority.

## Current Plan
1. Inspect M8-003, M8-004, current local storage code, platform manifests/config, and reset tests.
2. Launch focused read-only review agents:
   - storage architecture reviewer;
   - adversarial platform/security/wipe reviewer.
3. Reconcile the review output into concrete options and tradeoffs.
4. Discuss the recommended slice with the project owner and get explicit approval before locking the M8-006 packet.
5. Write/update the implementation context packet for M8-006 and mark M8-006 ready only after the packet is complete.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** This task shapes local authority protection, platform security assumptions, data-loss behavior, migration risk, and privacy claims.
- **Suggested agents:**
  - Storage architecture reviewer: inspect existing shared-core/Flutter storage seams and propose the narrowest coherent first implementation slice.
  - Adversarial platform/security reviewer: check Android/Windows protection assumptions, backup/roaming risks, wipe failure cases, debug leakage, and migration footguns.
- **Reconciliation:** the development manager reconciles child results with the project owner, rejects any accidental recovery/backup promise, and writes the final M8-006 packet.

## Last Confirmed Checkpoint
- M8-003 completed the protected local authority storage contract.
- M8-004 completed the existing-device `user_device` grant foundation and explicitly did not claim protected storage complete.
- Current plaintext app-support JSON remains development stepping-stone storage until a protected-storage implementation slice lands and is validated.

## Progress Log

### 2026-06-03 — Started

- The project owner approved running the protected-storage planning/redev task before implementation.
- Created/used branch `task/m8-005-plan-protected-local-authority-storage-implementation`.
- Marked M8-005 in progress on the board.
- Launched read-only native reviewers:
  - storage architecture reviewer for current store boundaries and recommended M8-006 slice;
  - adversarial platform/security/wipe reviewer for Android/Windows, reset, debug, and overclaim risks.

### 2026-06-03 — ReDev recommendation drafted

- Main-session inventory and both read-only reviewers agreed that a Class A-only slice is too narrow.
- Recommended M8-006 slice:
  - protect Class A plus Class B for `current_account/current-account.json`;
  - protect Class A plus Class B for `protocol_state/*.json`;
  - protect Class A plus Class B for `protocol_state/*.request-inbox.json`;
  - add Android backup/data-extraction exclusion gates;
  - add Windows local/non-roaming platform protection gates;
  - keep readable history and local contacts as explicit plaintext Class C non-claims for this slice;
  - create a follow-up for Class C readable-history/contact encrypted storage after the authority/protocol foundation is proven.
- M8-006 was updated with a draft implementation packet.
- M8-005 is now blocked on the project owner approval or adjustment of the recommended slice boundary.

### 2026-06-03 — ReDev decision approved

- The project owner approved the recommended M8-006 boundary:
  - protect Class A+B current-account state;
  - protect Class A+B protocol identity/session state;
  - protect Class A+B request-inbox key state;
  - do not broaden this slice to readable history or local contacts.
- The project owner and the development manager agreed that completing local private user-data storage belongs in a later dedicated milestone because product-grade Class C protection should likely include an app unlock model such as PIN and/or biometrics.
- The future Class C milestone should cover readable history, contacts, local social graph, labels, conversation refs, and unlock policy as a coherent local private data vault rather than as incidental fallout from the authority-storage slice.
- M8-006 is ready for implementation with explicit non-claims for Class C encryption, recovery, backup/restore, and unlock UX.

## ReDev Findings

### Current state classification

Class A authority/decryption secrets currently include:
- `accountControl.privateKeyBytes` in `current_account/current-account.json`;
- opaque protocol engine state in `protocol_state/*.json`;
- request-inbox private key material in `protocol_state/*.request-inbox.json`;
- any future local protected-storage root key or content-encryption key.

Class B authority metadata/replay state currently includes:
- `accountId`, `endpointId`, `accountAuthorityGrantId`, `keyId`, public verifier bytes, default alias token, locator lookup value, and `nextCounter`;
- pending regenerate state, including signed envelope JSON, mutation id, counter, expected alias precondition, grant id, key id, and environment id;
- protocol/request-inbox metadata including account id, endpoint id, public identity key, target token, and seal key id.

Class C local private user data currently includes:
- readable history conversations/messages, plaintext bodies, sender refs, local delivery state, and conversation ids;
- local contacts, nicknames, imported aliases/share payload identifiers, linked account refs, route ids, conversation refs, and hidden/deleted/contact state.

### Options considered

**Option A — Class A only**

Rejected. The current storage layout mixes private key bytes with grant ids, counters, pending signed envelopes, protocol identifiers, request-inbox routing state, and replay-sensitive metadata. Encrypting only private bytes would leave enough authority metadata behind to undermine the M8-003 claim and would make the slice easy to overstate.

**Option B — Class A+B for authority/protocol stores**

Recommended. This protects the coherent authority-bearing local boundary without dragging all readable history/contact migration into the first platform-security slice.

This includes:
- current-account state;
- protocol identity/session state;
- request-inbox key state;
- pending regenerate/result-read retry state if present.

**Option C — Full account-bound encrypted store including Class C**

Deferred. This is the product-grade destination, but folding readable history and contacts into the first implementation slice broadens the migration, UX, debug, corruption, and validation surface substantially. The first protected-storage implementation should prove the platform key/encrypted-file/migration/wipe model on authority-bearing state before migrating the larger user-data stores.

## Recommended M8-006 Slice

Implement a protected local authority/protocol storage foundation with these claims:
- Class A+B current-account storage is protected at rest.
- Class A+B protocol identity/session storage is protected at rest.
- Class A+B request-inbox key storage is protected at rest.
- Legacy plaintext active, temp, corrupt, quarantine, and migration leftovers for those stores are removed or wiped during successful migration/reset.
- Android backup/data-extraction behavior is explicitly configured and validated for Class A/B/C paths.
- Windows protected payloads are stored in a non-roaming local path and protected with current-user DPAPI or an equivalent local user/device-bound primitive.

Explicit non-claims:
- readable history and local contacts remain plaintext Class C development stepping-stone storage in this slice;
- product-grade Class C protection is deferred to a future local private data vault/unlock milestone, likely including PIN and/or biometrics;
- no recovery, backup/restore, controller authority, second-device pairing, grant mint/list/revoke, backend reset/delete, or lost-device status is added;
- platform protection does not make total device loss recoverable;
- no forensic-erasure promise is made for OS backups, snapshots, journals, crash dumps, page files, or screenshots.

## Approved Decision

Approved by project owner on 2026-06-03:
- M8-006 implements Class A+B current-account/protocol/request-inbox protected storage first.
- Class C readable history/contact encryption is deferred to a later milestone with a coherent unlock model.
- Key-only hardening remains rejected as too narrow for the protected local authority storage claim.

## Exact Next Step
Proceed to M8-006 implementation.

## Blockers / Questions
- None for M8-005.
- M8-006 must still resolve concrete implementation details inside the approved boundary, especially platform key implementation, migration failure handling, reset-race prevention, and validation mechanics.

## Completion Criteria
- The project owner has explicitly approved the M8-006 implementation slice boundary.
- M8-006 contains a concrete implementation context packet with:
  - files/modules to inspect or modify;
  - exact storage and migration posture;
  - Android and Windows platform gates;
  - reset/wipe and partial-failure behavior;
  - debug/log/inspector redaction requirements;
  - minimum validation commands/tests.
- The board marks M8-005 done and M8-006 ready.

## Completion Summary — 2026-06-03

M8-005 completed the protected-storage redev/planning pass and approved the M8-006 implementation boundary.

Decision:
- implement Class A+B protected storage for current-account, protocol identity/session, and request-inbox state in M8-006;
- keep readable history and local contacts as explicit Class C plaintext non-claims in M8-006;
- defer full local private user-data protection to a later dedicated milestone with app unlock policy such as PIN and/or biometrics.

Validation of this planning task:
- read-only storage architecture review completed;
- read-only adversarial platform/security/wipe review completed;
- M8-006 implementation packet updated with slice, gates, non-goals, and validation expectations.

## Relevant Files
- `docs/m8-protected-local-authority-storage-contract.md`
- `docs/m8-account-authority-grant-foundation-contract.md`
- `project/tasks/m8-003-define-protected-local-authority-storage-contract.md`
- `project/tasks/m8-004-implement-existing-device-account-authority-grant-foundation.md`
- `packages/shared_core/`
- `apps/flutter_app/`
