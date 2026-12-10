# M8-019 - Define account/conversation epoch encryption contract

Contract task **done** (2026-07-22). The directional relationship-epoch hybrid
and development-only SRAE assignment are accepted; implementation and runtime
enablement are separate gates. Earlier live-v1 descriptions are historical;
C09 deleted v1. The governing contract and its accepted decisions are linked below.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-019-account-epoch-encryption-contract
- **Depends on:** M8-018
- **Unblocks:** account/conversation epoch implementation decision, retained ciphertext catch-up, readable history sync, contact/profile sync, recovery/account access, broader durable multi-device semantics
- **Multi-Agent:** required
- **Created:** 2026-07-05
- **Updated:** 2026-07-22

## Scope Correction - 2026-07-11

M8-019 owns relationship-epoch messaging only. It defines a typed-payload and
no-privilege-elevation seam, but it does not choose controller integrations,
command envelopes, executors, replay ledgers, confirmation policy, or external
side-effect behavior. `mcp-app-inspector` remains debug/validation tooling.
Future production controller integration is provider-neutral; local agent tooling is one
possible implementation and the local assistant instance is only a local deployment/persona, never a
sigRelay protocol role or principal type. Downstream redev is tracked by
M8-020 and is not an M8-019 completion gate.

## Why This Task Exists

M8-017A proved live established-message fanout using the conservative
per-device/protocol-lineage model. M8-018 then compared the cost and benefit of
staying with that model versus pivoting to account/conversation epoch
encryption.

The project owner and the development manager accepted a temporary direction:

- keep per-device fanout as the live established-delivery baseline;
- do not build durable retention, readable history, contact/profile sync,
  recovery, or broader multi-device semantics on top of that baseline yet;
- define the account/conversation epoch contract before deciding whether to
  pivot, reject the pivot, or build a sharp hybrid.

This task creates that contract. It is the protocol-design step before any epoch
implementation.

## Core Question

What exact relationship-epoch model would sigRelay need in order to hide
recipient device shape from established senders without quietly destroying the
security, recovery, and product semantics that M8 already depends on?

## Scope

- Define whether the cryptographic receive unit is:
  - account epoch;
  - conversation epoch;
  - account-contact pair epoch;
  - group/conversation epoch;
  - or an explicitly staged combination.
- Define epoch identity, versioning, key derivation, ciphertext headers, AAD,
  and sender validation rules.
- Define relationship-transition authority:
  - which backend-private account/device grant can propose, rotate, or revoke
    relationship epochs;
  - how expected-head compare-and-set serializes transitions;
  - whether device-management authority and message receive material remain
    separate;
  - how peers verify only unlinkable relationship-scoped predecessor chains.
- Define contact-visible authentication:
  - what contacts pin or verify;
  - how contacts detect rollback, forks, suspicious rotations, or backend
    ghost epochs;
  - what safety-state changes users might eventually see.
- Define per-device epoch-share distribution:
  - how current trusted devices receive epoch material;
  - how a newly trusted device receives current or future epoch material;
  - what the backend may store, and only in encrypted/authenticated form.
- Define rotation triggers and race windows:
  - add device;
  - disable/revoke/remove device;
  - suspected compromise;
  - recovery;
  - device loss;
  - in-flight message overlap between epochs.
- Define retention, listing, acknowledgement, and history boundaries:
  - logical message id;
  - account ack versus per-device ack;
  - offline trusted devices;
  - disabled-device behavior;
  - whether retained ciphertext can be read by new devices;
  - whether readable history requires a separate encrypted backup/sync system.
- Define the undeployed coordinated cutover and future deployment gate:
  - how old dogfood state is deterministically deleted or stranded;
  - how stale clients are fenced before mutation;
  - how epoch-mode messages are versioned; and
  - what reviewed migration/skew evidence is mandatory before production.
- Define debug/inspector/log redaction:
  - epoch ids;
  - membership proofs;
  - device shares;
  - rotation evidence;
  - count/churn oracles equivalent to target-count leakage.
- Define explicit non-goals and product wording constraints.

## Out of Scope

- Code implementation.
- Backend schema migration.
- App/shared-core protocol changes.
- Encrypted backup implementation.
- Readable history sync implementation.
- Recovery implementation.
- Contact/profile sync implementation.
- Production controller integration or command execution design.
- Treating epoch encryption as selected before the contract is reviewed.
- Treating per-device fanout as the durable receive model by inertia.

## Required Starting Context

- [m8-018-account-epoch-architecture-gate](m8-018-account-epoch-architecture-gate.md)
- [account-epoch-encryption-design](../../docs/account-epoch-encryption-design.md)
- [request-phase-encryption-design](../../docs/request-phase-encryption-design.md)
- [identifier-privacy-model](../../docs/identifier-privacy-model.md)
- [deferred-decisions](../../docs/deferred-decisions.md)
- [m8-011-redev-account-access-product-model](m8-011-redev-account-access-product-model.md)
- [m8-012-define-trusted-device-enrollment-completion-contract](m8-012-define-trusted-device-enrollment-completion-contract.md)
- [m8-015-established-route-trusted-device-fanout](m8-015-established-route-trusted-device-fanout.md)
- [m8-016-private-custody-established-fanout-backend](m8-016-private-custody-established-fanout-backend.md)
- [m8-017-app-shared-core-established-fanout](m8-017-app-shared-core-established-fanout.md)
- [m8-017a-automate-live-established-fanout-dogfood](m8-017a-automate-live-established-fanout-dogfood.md)
- Relevant backend reachability/fanout code in `backend/spacetimedb/module/src`
- Relevant shared-core/app protocol and protected-storage code in
  `packages/shared_core/lib/src` and `apps/flutter_app/lib/src`

## Initial Design Constraints

- Request-phase non-enumeration remains separate from established-route
  delivery. Do not use established recipient enumeration for first-contact
  routing.
- Internal `accountId`, backend relationship/route records, device/grant state,
  and account-authority proofs remain backend-private. `v2` outer routing uses
  CRDH-only or an opaque successor with equivalent privacy properties.
- Backend must never hold plaintext epoch material.
- Device-management authority and message receive material must remain separate.
- Recovery must not imply server-readable private keys or old readable history.
- Disable/remove-device must not be described as remote wipe or retroactive
  deletion.
- Contacts must have a way to detect or reject stale/forked epoch state before
  epoch delivery can be trusted.
- Debug and inspector surfaces must be allowlisted and redacted by schema, not
  by convention.

## Decision Output Format

The final contract/review should answer:

- What is the receive unit?
- What does a ciphertext bind to?
- Who can rotate epochs?
- How are epoch changes authenticated to contacts?
- How are epoch shares distributed to trusted devices?
- How are removed devices excluded from future epochs?
- What can a copied old epoch key still decrypt?
- What exactly does recovery restore, and what remains permanently lost?
- What is account-level authorship versus device-level authorship?
- What does ack mean?
- What does retention mean?
- What does the coordinated development reset/re-pair require, and what future
  migration work is gated before production?
- What must debug/inspector/log surfaces never reveal?
- Which downstream features remain blocked after this contract?

## Relevant Decisions Already Accepted

- M8-018 accepted per-device fanout only as the live established-delivery
  baseline while this contract is designed.
- Retained catch-up, readable history sync, contact/profile sync, recovery, and
  broader durable multi-device semantics remain blocked until this contract is
  accepted, rejected, or replaced by an explicit alternative.
- The architecture decision remains the project owner and the development manager owned. Advisory agents
  provide evidence; they do not choose the protocol.

## External Lookup Policy

- `no-external-lookup` by default.
- Use local docs and code first.
- If external cryptographic protocol references become necessary, the project owner +
  The development manager should explicitly approve a focused research pass.

## Final Allocation and Closure - 2026-07-22

The project owner explicitly approved the exact atomic development-only SRAE
service-authority assignment proposed by the reviewed allocation input:

- suite-registry value `0x8001` is assigned immutably to
  `F1-HARNESS-SRAE-STRICT-ED25519-MLDSA65`;
- SRAE-1 uses full SHA-384 typed framing and the exact 174-octet
  `ServiceEvidenceTbs`;
- proof components are ordered
  `0x0001 || Ed25519[64] || 0x0002 || ML-DSA-65[3309]`;
- pure RFC 8032 Ed25519 and FIPS 204 ML-DSA-65 with empty context both verify
  the identical complete TBS under strict `AND` policy;
- the decision is bound to evidence baseline
  `1a252b8e959c0eacf5d701cdb978056403d21d43` and reviewed bundle SHA-384
  `3c1fa73d211c480dc4ec4cf2ae3d1dec34a55f92442793719d5375e0c48a6f65a6c3c95e30417cfc275f558efb131220`.

This is not runtime enablement. Ordinary and production runtimes continue to
reject `0x8001`. The approval authorizes no dispatch, persistence, transport,
provider-registry assignment, or stable promotion. It allocates neither
application-suite candidate `0x8000`, SRPA candidate `0x8002`, candidate object
`0x0006`, nor any F1 family/prefix/object/schema/purpose value.

M8-019 is complete as a contract task. Its normative contract defines the
required architecture surface, the selected directional relationship-epoch
hybrid, security/product boundaries, implementation blockers, qualification
evidence, and the approved development-only service-suite assignment. It does
not own implementation, runtime enablement, or indefinite completion of every
open construction named during the design process.

Remaining roadmap selection, registry work, integration, and implementation
are routed to M8-021. Production controller integration remains separately
routed to M8-020. The concise closure handoff is
[m8-019-closure-2026-07-22](../handoffs/m8-019-closure-2026-07-22.md).

## Exact Next Step

No further work belongs in M8-019. M8-021 completed the roadmap selection;
M8-023 and the board now own cleanup and step-7 rebuild sequencing.

## Completion Criteria

- [x] Normative account/conversation epoch architecture draft written.
- [x] Advisory reviews complete and reconciled.
- [x] Contract defines receive unit, epoch identity/versioning, relationship
      authority, contact authentication, epoch-share distribution, rotation,
      retention/ack semantics, recovery boundaries, coordinated cutover and
      pre-deployment migration gates, and debug
      redaction.
- [x] the project owner and the development manager selected the directional relationship-epoch hybrid as
      the architecture direction; implementation remains gated by the contract.
- [x] M8-019 is bounded to epoch messaging; controller/command redev is routed
      independently to M8-020.
- [x] Board and related docs reflect the accepted next architecture step.

## Governing contract and acceptance references

The [account/relationship epoch contract](../../docs/account-conversation-epoch-contract.md)
is the normative record. Its [accepted decisions](../../docs/account-conversation-epoch-contract.md#accepted-decisions)
retain the decisions developed in the removed diary; this task does not revoke
or replace them. Retrieve the full decision/review chain from Git below if a
specific rationale or acceptance version is needed.

- [Receive unit](../../docs/account-conversation-epoch-contract.md#established-direct-message-receive-unit),
  [one-device development carveout](../../docs/account-conversation-epoch-contract.md#approved-isolated-one-device-development-scaffold)
  and [device addition/removal](../../docs/account-conversation-epoch-contract.md#device-addition-and-removal).
- [Bootstrap and authority](../../docs/account-conversation-epoch-contract.md#relationship-scoped-control-and-backend-authorization),
  [cryptographic construction](../../docs/account-conversation-epoch-contract.md#cryptographic-construction-and-ratchet-boundary)
  and [SRBE-1](../../docs/account-conversation-epoch-contract.md#srbe-1-canonical-encoding-selection).
- [Retention/acknowledgement](../../docs/account-conversation-epoch-contract.md#retention-listing-and-acknowledgement),
  [history/recovery](../../docs/account-conversation-epoch-contract.md#recovery-and-history),
  [cutover/deployment gates](../../docs/account-conversation-epoch-contract.md#coordinated-development-cutover-and-pre-deployment-gate)
  and [product claims](../../docs/account-conversation-epoch-contract.md#product-claims).
- [Closure handoff](../handoffs/m8-019-closure-2026-07-22.md),
  [roadmap M8-021](m8-021-redev-epoch-implementation-roadmap.md) and
  [separate controller redev M8-020](m8-020-redev-generic-production-controller-integration.md).

No further action belongs in M8-019. The historical instruction to start M8-021
is satisfied; active transition/rebuild sequencing belongs to M8-023 and the board.

## Fresh-account readiness boundary

The accepted [binding/readiness dependency correction](../../docs/account-conversation-epoch-contract.md#provisioning-binding-and-logged-in-readiness-dependency-correction)
retains this rejection and attestation boundary (slash expanded for readability):

The client reopens/recomputes local-only leaves. Final authorization/CAS verifies
their signed typed digests/profile/proof without receiving their contents and
recomputes every server-visible raw child; it rejects wrong family, server-
visible digest-only substitution, mixed/retired/reused key tuples, stale or consumed challenge,
certificate/checkpoint drift, expired fence, untrusted clock, changed local
projection, reachability conflict, changed retry bytes, missing proof, partial
output, or pre-CAS publication. No default hardware/platform attestation is
added; that would be a separate cross-platform privacy/vendor-root/
linkability/availability/recovery contract.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.

## Related contracts and review records

- [advisory proposal](../handoffs/m8-019-advisory-proposal-2026-07-09.md)
- [adversarial review](../handoffs/m8-019-adversarial-review-2026-07-09.md)
- [wave1 reconciliation](../handoffs/m8-019-wave1-reconciliation-2026-07-11.md)
- [wave2 reconciliation](../handoffs/m8-019-wave2-reconciliation-2026-07-11.md)
- [m8 srbe first slice object inventory](../../docs/m8-srbe-first-slice-object-inventory.md)
- [f1 non wire qualification contract](../handoffs/m8-019-f1-non-wire-qualification-contract-2026-07-21.md)
- [pq provider vector spike](../handoffs/m8-019-pq-provider-vector-spike-2026-07-15.md)
