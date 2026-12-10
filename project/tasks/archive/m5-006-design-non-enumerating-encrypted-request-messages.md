# M5-006 — Design non-enumerating encrypted request-phase messages

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m5-006-design-non-enumerating-encrypted-request-messages
- **Depends on:** M5-002, M5-003, M5-003A, M5-004, M5-005
- **Unblocks:** M5-007
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Choose the safe M5 construction for encrypted request-phase messages, including repeated pre-acceptance sends, without reintroducing account-existence or bootstrap/prekey oracles.

## Scope
- Re-explore intended Signal/libsignal options before choosing a custom request-envelope layer:
  - X3DH/PQXDH initial-message behavior;
  - repeated pre-reply/prekey-message behavior;
  - sealed sender / unidentified delivery;
  - any official or near-official message-request pattern.
- Decide whether M5 can safely use libsignal-shaped initial messages, a separate request-inbox/sealed-envelope layer, or a hybrid.
- Define repeated pre-acceptance encrypted message semantics in the same pending request thread.
- Define sink/dead-letter equivalence for nonexistent/unavailable/request-disabled/deleted-chat/blocked paths.
- Define how Alice-scoped/global rate limits interact with encrypted request-message submission.
- Define retention and storage behavior for accepted request-phase ciphertext.
- Produce a concrete M5-007 implementation handoff.
- Update `docs/deferred-decisions.md` with the M5 decision for non-enumerating encrypted first-message requests.

## Hard Requirements
- No fake libsignal bootstrap material.
- No sender-visible bootstrap availability, recipient existence, block, delete-chat, request-policy, private-allow, or established-state oracle.
- Multiple pre-acceptance messages must be supported.
- Implementation remains inside M5; do not punt the feature wholesale to a later milestone.

## Out of Scope
- Implementing the chosen construction; that is M5-007.
- Production-grade abuse/moderation beyond M5 tunable limits.

## Validation
- Design doc/handoff names precise data shapes, crypto calls/layers, sink behavior, tests, and migration limitations.
- `git diff --check`

## Completion Criteria
- The project owner and the development manager approve the encrypted request-message construction.
- M5-007 has a concrete, bounded implementation brief.
- Deferred decision is updated honestly with M5 outcome and any follow-up hardening.


## Decision — 2026-05-09

The project owner and the development manager approved the M5 construction documented in `docs/request-phase-encryption-design.md`.

Decision summary:
- Do not use normal libsignal prekey/bootstrap messages for request-phase bodies.
- Do not return fake libsignal bootstrap material.
- Use a separate request-inbox sealed-envelope layer for encrypted request-phase messages.
- Real recipients use their published request-inbox seal target.
- Non-deliverable/private-denial paths use valid-looking sender+target+epoch-scoped sink seal targets, not globally reused sink keys.
- Sink targets must avoid obvious timing/correlation oracles: no per-miss key generation, no hidden-class encoding in target tokens/key ids, similar response shape and expiry to real targets.
- Bob reply remains the explicit reciprocal signal and transitions to normal relationship route + CRDH/libsignal messaging.

Validation:
- `git diff --check` passes for the design checkpoint.
