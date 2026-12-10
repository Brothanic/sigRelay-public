# M5 Request-Phase Encryption Design

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

M5 uses a separate request-inbox sealed-envelope layer for encrypted request-phase messages.

This is the M5-006 the project owner and the development manager design decision. It exists so Alice can send encrypted first-contact/request-phase messages without learning whether Bob exists, has libsignal bootstrap material, accepts requests, privately allowed Alice, deleted the request chat, or blocked Alice.

## Decision

Do **not** use normal libsignal prekey/bootstrap messages for request-phase bodies.

Instead:

- Bob publishes a request-inbox seal target: an opaque request target token plus a request-inbox public sealing key/key id.
- Alice independently seals each request-phase message to the returned request seal target.
- The backend privately stores accepted visible ciphertext in Bob's pending request thread, or stores/sinks equivalent ciphertext for nonexistent, unavailable, request-disabled, deleted-chat, blocked, or otherwise non-deliverable states.
- Alice receives only phase-invariant request-seal-target and submit outcomes.
- In historical/current dogfood `v1` behavior, Bob replying sends the first
  reciprocal established message and transitions the conversation onto the
  normal relationship route + CRDH/libsignal path.
- In the candidate `v2` flow, a directly shared contact payload/link/QR carries
  the canonical `AuthenticatedInvitationCapability` defined by
  `docs/account-conversation-epoch-contract.md`. Before send, Alice verifies the
  exact request seal target against its pinned digest. Her sealed invitation binds the
  capability digest, fresh nonce/replay id, initiator-prelude commitment, and
  one-time bootstrap reply encryption key/commitment.
- Bob's deliberate reply binds the exact invitation plus a durable human reply
  intent and reserved ordinary message/payload identities. It returns the
  responder prelude/contribution and invitation-key possession proof through
  that one-time encrypted channel. Alice verifies the proof before any control
  pin. The flow remains `establishing` until two-direction finalization; the
  human reply is emitted once as ordinary chat only after local opening.

Libsignal remains the historical `v1` established/reciprocal messaging layer.
Request-phase encryption remains a separate pre-relationship sealed-envelope
layer. Candidate `v2` bootstrap objects are separately typed, encrypted,
authenticated, and replay-namespaced. The invitation proof authenticates the
generator of the directly shared capability, not a human/legal identity.
Request custody or relationship-route creation only transports objects; it
does not authenticate a peer or open ordinary messaging.

## Why not libsignal prekey messages?

The advisory review and collaborative redev rejected libsignal-shaped request bodies for M5:

- Alice fetching real libsignal bootstrap/prekey material is itself an account/bootstrap availability oracle.
- Fake libsignal bundles are forbidden because real clients can reject invalid identity/prekey/Kyber material and recreate the oracle.
- Repeated pre-reply libsignal messages are possible but awkward: they stay in an unacknowledged prekey-session state until Bob replies/decrypts, and one-time prekey consumption/state loss/order issues make this a poor durable pending-request-thread substrate.
- Sealed Sender/unidentified delivery does not solve this problem. It reduces sender metadata after a recipient/session path already exists; it does not provide non-enumerating first-contact bootstrap.

## Request seal target

A request seal target is not libsignal bootstrap material.

Suggested M5 shape:

```ts
type RequestSealTarget = {
  targetToken: string;
  sealKeyId: string;
  sealPublicKey: string;
  sealKeyGeneration: number;
  expiresAtMs: number;
  algorithm: 'x25519-hkdf-chacha20poly1305-v1';
};
```

Rules:

- `targetToken` and `sealKeyId` are opaque and must not encode hidden class names such as `sink`, `missing`, `blocked`, or `disabled`.
- Real and sink targets must have the same response shape.
- Real and sink targets should use similar expiry/rotation windows.
- Returning a target must not expose raw endpoint IDs, protocol lineage IDs, libsignal prekey availability, or recipient request policy.

For candidate `v2` direct sharing, the first slice capability pins the canonical
digest of this one complete exact target: token, key id, public key, algorithm,
generation, and expiry. Any key, algorithm, generation, or expiry rotation
requires a new unrelated capability to be shared; certified generations are
deferred. A client rejects mismatch before encryption/submission. This is an integrity
failure/denial for a capability already received out of band, not a server
existence lookup.

The default capability is reusable for independent request attempts until its
authenticated expiry or explicit retirement/regeneration; every attempt still
uses a fresh invitation nonce and replay id. An enforcing backend sinks later
retired-capability submissions and a compliant recipient refuses a new proof,
but retirement cannot cryptographically revoke already shared capability bytes
or retained private keys against a malicious backend. It does not mutate an
already established relationship. Regeneration uses unrelated capability/key
generations and does not classify the old capability to a sender.

## Sink seal targets

Non-deliverable/private-denial states need valid-looking sink request seal targets so Alice can encrypt and submit without learning target state.

Hard requirements:

- No per-miss asymmetric key generation in the request path. That would create a timing/CPU/DB-write oracle.
- No globally reused sink seal target. That would let Alice correlate many attempted targets and classify repeated sink keys as fake.
- Sink targets must be scoped per attempted target identity, preferably per sender + normalized target ref + epoch.
- Sink targets must be stable enough within an epoch for the same sender+target attempt, but unlinkable across distinct target refs and preferably across different senders.
- For a submitted directly shared capability, active, retired, blocked,
  disabled, missing, and unavailable branches preserve the same resolve/submit
  shape, sender/global limit class, and custody-or-sink behavior. A matching
  sink target need not have a recipient decryptor; it permits phase-invariant
  sealing/submission. Under the enforcing-backend/compliant-recipient model no
  private sink branch produces a later proof; retained invitation keys plus a
  malicious backend remain the explicit retirement residual.

Conceptual derivation:

```text
sinkBucket = HMAC(serverSinkSecret, senderAccountId || normalizedTargetRef || epoch)
sinkKeyId  = opaqueId(sinkBucket)
sinkKey    = derived-or-precomputed sink sealing key for sinkBucket
```

The implementation may derive deterministic sink keys from server secret material or maintain a private precomputed/cache table keyed by the same bucket. The important properties are similar timing, no global sink-key reuse, and no public encoding of sink-vs-real.

## Encrypted request envelope

Suggested M5 shape:

```ts
type EncryptedRequestEnvelope = {
  version: 1;
  sealKeyId: string;
  senderConversationRef: string;
  clientMessageId: string;
  createdAtMs: number;
  plaintextSizeBytes: number;
  ephemeralPublicKey: string;
  nonce: string;
  ciphertext: string;
  aadCommitment: string;
};
```

Encryption:

- Use independent per-message sealing, not a long-lived request-phase ratchet.
- M5 uses a narrow native request-sealing API backed by Rust `hpke` 0.13.0 in HPKE base mode (`X25519HkdfSha256` + `HkdfSha256` + `ChaCha20Poly1305`) rather than abusing libsignal prekey bundles.
- AAD should bind at least version, target token/key id, sender account ref, sender conversation ref, client message id, created time, and plaintext size.
- Multiple pre-acceptance messages each get their own envelope and append to the same Bob-visible pending request thread when privately deliverable.

## Backend behavior

Backend responsibilities:

1. Resolve or select a `RequestSealTarget` with phase-invariant behavior.
2. Apply Alice-scoped burst/sustained limits before recipient-state-specific decisions where possible.
3. Accept submitted encrypted request envelopes into:
   - Bob's visible/hidden pending request thread when privately deliverable according to Bob policy; or
   - sink/dead-letter storage for nonexistent, unavailable, request-disabled, deleted-chat, blocked, or private denial states.
4. Return only sender-safe outcomes: `submitted` or Alice-scoped/global `try_later`.

The backend must not return sender-visible differences for:

- account existence;
- request policy;
- bootstrap/prekey availability;
- private allow;
- established state unknown to Alice;
- deleted chat;
- block state;
- sink vs real storage.

## Bob-side behavior

- Bob's device retrieves authorized pending request envelopes.
- Bob decrypts request envelopes locally and derives previews locally.
- Bob can reply/send first message, add/allow, delete chat, or block.
- For historical `v1`, Reply is the explicit reciprocal signal and establishes
  the normal relationship route + CRDH/libsignal path.
- For candidate `v2`, Reply records an exact durable reply intent and starts
  relationship establishment. Route creation is transport-only. The request
  thread remains `establishing`, the reply body remains queued, and neither side
  may render or acknowledge it as ordinary established chat until both
  directional lanes and relationship finalization are durably complete.
- Candidate `v2` persists the complete sealed invitation and encrypted reply
  envelopes before submit and retries exact bytes. One `reply_intent_id` maps
  one-to-one to reserved ordinary logical message and payload ids; the ordinary
  envelope is created/persisted once only after opening.
- Add/allow is private and does not notify Alice.
- Delete/block remain sender-ambiguous.

## M5 limitations and later hardening

M5 intentionally remains bounded:

- Single-device request-inbox publication is acceptable for M5; multi-device request fanout is later work.
- Historical `v1` request-inbox key authentication before Bob replies is weaker
  than established libsignal identity/session verification. Candidate `v2`
  closes backend substitution for the direct contact-payload/link/QR flow with
  the authenticated invitation capability. Bare directory/user-name discovery
  remains outside that claim and needs separate transparency, TOFU, or manual
  verification review.
- Timing hardening is best-effort in M5: avoid obvious miss-path keygen/write differences, keep shapes/expiry similar, and add measurement/jitter only if validation finds a practical distinguisher.
- Live public SQL/client-readable verification belongs in M5-008 validation.

## M5-007A native crypto requirement

M5-007 may use a deliberately named validation cipher only as an integration checkpoint. M5 must not close on validation-only request-envelope crypto. M5-007A replaces the validation seam with real local/native request-envelope seal/open support before M5-008 end-to-end validation.

Required properties:

- M5-007A uses Rust `hpke` 0.13.0 HPKE base mode with `X25519HkdfSha256`, `HkdfSha256`, and `ChaCha20Poly1305`; see the M5-007A task for crate selection, freshness/maintenance notes, alternatives rejected, and validation evidence.
- Bob's request-inbox private key is generated and persisted locally.
- Only Bob's public request-inbox seal target/key id is published.
- Alice seals request-phase envelopes locally to the returned request seal target.
- Bob opens/decrypts request envelopes locally.
- The backend never sees plaintext and never needs recipient private key material.
- The request-phase path still does not call libsignal bootstrap/prekey resolution.

## M5-007 implementation handoff

M5-007 should implement this design, not revisit the architecture by default.

Expected implementation slices:

1. Add request seal target models in backend/shared-core/app bridge.
2. Add Bob request-inbox key generation/storage/publication for the current single-device client.
3. Add phase-invariant request seal target resolution, including sender+target+epoch-scoped sink targets.
4. Add request-envelope sealing/opening APIs in the local crypto layer.
5. Wire Alice request sends to seal request bodies before `submitMessageRequest`.
6. Wire Bob request listing to decrypt request envelopes locally and display local previews.
7. Preserve M5-003/M5-004 privacy behavior and tests.
8. Add tests for real vs sink target shape, sink target unlinkability across target refs, repeated pre-acceptance sends, Bob decrypt/retrieve, and no fake libsignal bootstrap.
