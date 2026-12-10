# M5-007 — Implement encrypted request-phase message bodies

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** coding agent via the development manager
- **Branch:** task/m5-007-implement-encrypted-request-phase-message-bodies
- **Depends on:** M5-003, M5-004, M5-006
- **Unblocks:** M5-007A
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Implement the bounded M5 encrypted request-phase message construction from `docs/request-phase-encryption-design.md`.

## Scope
- Implement encrypted message body submission for Alice's initial first-contact request.
- Support multiple encrypted pre-acceptance/request-phase messages in the same pending request thread before Bob replies/allows.
- Let Bob decrypt/display the request-phase message sequence when locally visible and policy-allowed.
- Transition to established relationship/session route when Bob replies to the pending request thread.
- Keep messages after establishment on normal CRDH established send path.
- Preserve phase-invariant sender-visible limit/rate behavior.
- Add tests for repeated sends, ordering/catch-up, sink/dead-letter equivalence, and negative/privacy paths.

## Privacy Requirements
- No fake bootstrap material.
- No sender-visible recipient existence, bootstrap availability, request-policy, private-allow, delete-chat, block, or established-state oracle.
- Nonexistent, unavailable, request-disabled, deleted-chat, allowed/private-accept, established, and blocked paths keep sender-visible behavior non-enumerating across repeated sends and limit responses.

## Out of Scope
- New polished request UI beyond what M5-004 supplied.
- Full multi-device fanout.
- Production moderation/abuse controls beyond M5 tunable limits.

## Validation
- Backend tests from affected module.
- `cd packages/shared_core && dart test`
- `cd apps/flutter_app && flutter analyze && flutter test`
- Crypto/native bridge tests/builds as required by M5-006.
- `git diff --check`

## Completion Criteria
- Alice can send encrypted request-phase message sequence.
- Bob can decrypt/display allowed pending request sequence.
- Reply establishes route and subsequent messages use CRDH path.
- Negative paths and repeated-sends tests prove non-enumeration.
- Task and board state reflect validation actually run.


## M5-006 Handoff — 2026-05-09

Use `docs/request-phase-encryption-design.md` as the source of truth.

Implementation path:
1. Add `RequestSealTarget` and `EncryptedRequestEnvelope` models across backend/shared-core/app bridge.
2. Add single-device Bob request-inbox key generation/storage/publication.
3. Add phase-invariant request seal target resolution for real and sink targets.
4. Implement sender+target+epoch-scoped sink seal targets; do not globally reuse sink keys and do not generate new asymmetric sink keys on each miss path.
5. Add local request-envelope seal/open APIs. Prefer a narrow request-sealing API over abusing libsignal prekey bundles.
6. Alice request sends must seal request bodies before `submitMessageRequest`; they must not call `resolveDirectMessageBootstrap` for request phase.
7. Bob request listing decrypts accepted visible request envelopes locally and derives previews locally.
8. Reply keeps using the normal established relationship route + CRDH/libsignal path.

Required tests:
- No fake libsignal bootstrap material in request phase.
- Same sender-visible target/submit outcome shape for real and sink paths.
- Sink targets are not globally reused across distinct attempted target refs.
- Sink and real target tokens/key ids do not encode hidden class.
- Multiple pre-acceptance encrypted messages append to one Bob request thread.
- Bob can decrypt/display accepted visible request envelopes.
- Alice-scoped burst/sustained limits remain phase-invariant.


## Partial checkpoint — 2026-05-09

A first implementation attempt produced a passing partial backend/shared/app plumbing checkpoint, but M5-007 is **not complete**.

Implemented so far:
- Backend request seal target publication/resolution skeleton.
- Backend sender+target+epoch-scoped sink target derivation tests.
- Backend envelope shape validation and Bob-visible retrieval of encrypted request envelope JSON.
- Shared-core request seal target/envelope DTOs.
- Flutter bridge/demo compile updates for `encryptedRequestEnvelope`.

Completion checkpoint — 2026-05-09:
- Added a deliberately named `ValidationRequestEnvelopeCipher` seam for local request-envelope seal/open as an integration checkpoint. M5-007A has since replaced normal app/shared-core wiring with real native request-inbox HPKE crypto; the validation helper is quarantined as test/demo-only.
- Wired Alice request-phase sends to resolve a request seal target, seal the body locally, and submit only an encrypted request envelope.
- Verified request-phase sends do not call `resolveDirectMessageBootstrap` or use libsignal prekey/bootstrap material.
- Wired Bob inbound request loading to decrypt visible request envelopes locally and derive local previews; added a decrypted request-message load path.
- Published Bob request-inbox seal targets from the app protocol initialization path and added HTTP bridge support for publish/resolve request seal targets.
- Validation passed:
  - `cd backend/spacetimedb/module && npm test && npm run typecheck && npm run build`
  - `cd packages/shared_core && dart test`
  - `cd apps/flutter_app && flutter analyze && flutter test`
  - `git diff --check`
