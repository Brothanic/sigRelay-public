# Security and privacy invariants

These owner-controlled rules are the initial set in
process r4 §1.1 (internal process record), drawn from the pre-transition
`AGENTS.md` and the agreed requirements in the [authority index](knowledge-base.md).
Changing an invariant requires an owner decision. Review notes cite the INV ids
a change touches. This is a requirements summary, not a claim that the current
implementation has established every property.

## INV-1 — Plaintext stays off the server

The development relay handles encrypted message contents and sees who talks to
whom, when and how much. It loads its own TLS connection key. The spec still
needs a custody rule for that key. INV-2 covers client keys and service signers.

No plaintext message handling on the server. The relay forwards opaque data;
backend coordination is not authority to decrypt messages.

## INV-2 — Private keys stay off the server

No user, device, relationship, message or session private keys on the server.
Isolated role-specific service signers are the only exception. Each online
service role MUST use its own isolated, role-specific signer under the accepted
service-authority custody contract. Key bytes may exist only in that signer's
protected memory or an exact-suite external signing device. Ordinary backend
code receives only a typed signing interface/result. Keys MUST NOT live in
SpacetimeDB, ordinary application storage, deployment configuration or
general-purpose backend process memory.

## INV-3 — No raw contact identifiers on the backend

No raw phone numbers or email addresses on the backend. An instruction to change
this privacy guarantee requires an explicit owner decision and review.

## INV-4 — Readable history stays on the device

Readable history stays device-local, rather than ordinary server-recoverable
state. Never silently reset local history or keys (process §5.2).

## INV-5 — Relationships belong to identities

Device-count hiding is a design goal. A visible emergency removal reveals at
least two devices. Contacts with an established chat can notice an absence when
supplied keys run out, and timing after that can hint at device count.
Reconnection after control-key loss shows a key change. A dishonest relay can
disclose device information directly. See [spec §2](../spec/v2.md#2-threat-model-and-trust-boundaries)
and V2-ID-024.

Relationships belong to identities/accounts, not device pairs.
Senders do not enumerate the recipient's devices, and device count is hidden.
The one-device v2 environment is development scaffolding; multi-device behaviour
is required for the first completed v2 milestone. See the accepted
[relationship and receive-unit requirements](account-conversation-epoch-contract.md#established-direct-message-receive-unit).

## INV-6 — Cryptographic authority stays on the client

The storage list binds an honest relay. A dishonest operator could record more.

Cryptographic authority stays on the client. The relay forwards opaque data.
Every piece of metadata it keeps is listed in the spec with a reason, including
logs, metrics and crash reports. The owner-signed `v2_dev_2` spec keeps that
inventory in [§15](../spec/v2.md#15-relay-data-model-and-metadata-inventory-inv-6).

## INV-7 — Secrets never leak through diagnostics or comparisons

Secrets are never printed, logged or compared in a way that leaks them. Use
secret-safe assertions; secret types have no revealing Debug or Display and no
PartialEq. Equality of secret values uses a constant-time compare. Code that
handles secrets runs in constant time where the spec requires it. Zeroizing
does not prevent panic-output disclosure.

See also the [public standing rules](decisions.md#standing-rules).
