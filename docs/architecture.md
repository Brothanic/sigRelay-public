# Architecture overview

This overview covers an unaudited research prototype and the requirements for its successor. The
[requirements index](knowledge-base.md) identifies the controlling sources. The [current
task](../project/tasks/m8-023-implement-native-v2-application-suite-runtime.md) records implemented
scope and open work.

## Product and relationship model

An account represents an identity. Devices act for that identity; an established
relationship is not a device pair. In the selected v2 design, each relationship
has two independent recipient-controlled receive-epoch chains. A sender encrypts
to the relationship's published receive key without enumerating recipient devices.
See [historical design for the established receive
unit](account-conversation-epoch-contract.md#established-direct-message-receive-unit).
This contract records earlier design decisions. Read [v2 spec
§20](../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments) for supersessions
before using it as an implementation guide.

Multi-device behavior is required for the first completed v2 milestone. The
[one-device
scaffold](account-conversation-epoch-contract.md#approved-isolated-one-device-development-scaffold)
is a deliberately narrower release-excluded development environment, not the
product limit. Sibling provisioning, protected storage and integration still
need their assigned implementation and evidence; core success alone does not
satisfy them.

## Responsibilities

- **Flutter:** thin Android development UI over the native bridge, with
  protected reference-account and session-bound PROTO network profiles.
- **Native v2 client and core:** client execution, protected local snapshots,
  canonical encodings, cryptographic operations and state transitions. The
  Flutter app uses the C ABI bridge.
- **Transport and relay:** the native TLS transport connects to the relay
  edge. The backend-independent relay port has a reference engine and a
  PostgreSQL prototype adapter for local development accounts.

## Security and delivery boundaries

The development relay processes encrypted payloads and routing metadata. The v2 design keeps
readable history on devices and forbids raw phone numbers and email addresses on the backend.
The relay can see the submitting session during admission. Under §15 the stored message row names
its queue and the replay record names its route. Relay records can link either one to an account.
A relay operator could record what the service sees. Service-authority key custody has its own
requirements and qualification gate.
Cryptographic checks, local publication, durable persistence, delivery and peer acknowledgement
require separate evidence. Older v1 on-disk state belongs to a different development namespace. See
the [identifier privacy model](identifier-privacy-model.md).

## Direction versus implementation

M8-023 is in progress under the [owner-signed specification and amendments](../spec/v2.md).
The cleanup transition retired the v1 stack. U8a/U8b and U10 delivered the
Android development app and the first bounded device sessions. The
[board](../project/board.md) tracks the clean device repeat, engineering gates
and qualification gaps. M8-024, M8-025 and M8-026 retain relay/custody,
client/protected-storage and integration responsibilities. Release, production
and shipping remain unapproved. [Linux/iOS
qualification](deferred-linux-ios-enablement-qualification.md)
remains separate from the bounded current platform gates.

A2 specifies the large-content reference as the bare A.18 field bytes. The message codec accepts
and validates that reference (A.6 content schema `0x8001`) only in the PROTO development profile, as the
spec allows until the store design gate is met; other profiles reject it. The separate content
store and its qualification remain pending. The [v2
overview](v2-overview.md) summarizes the design, including the two-backend comparison requirement.

Earlier M0–M7 Signal/endpoint descriptions remain useful historical context,
not the current v2 design. The [pre-v2 architecture
archive](../project/archive/documentation-2026-09-19/architecture-before.md)
is preserved without rewriting its historical statements.
