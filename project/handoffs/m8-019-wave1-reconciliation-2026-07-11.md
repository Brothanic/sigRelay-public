# M8-019 Wave 1 Review Reconciliation - 2026-07-11

> **Current v2 design.** [Spec §20](../../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
> supersedes the earlier ordinary-message authorship, sender-auth key and
> per-message signature rules discussed below. Ordinary v2 chat uses
> authenticated encryption and carries no transferable sender signature.
> Relay records can still link a stored message to the sending account.

> **Scope correction / partial supersession - 2026-07-11:** M8-019 owns
> relationship-epoch messaging only. References below to command execution,
> command replay, or command authority are preserved as historical review
> evidence but are reclassified as conditional downstream controller/automation
> safety research. They are not M8-019 blockers. The development manager identifies the project
> decision owner where used in governance; it is not a protocol role.

## Provenance

- Reviewed artifact: `docs/account-conversation-epoch-contract.md`
- Reviewed commit: `40d87df`
- Review mode: three parallel read-only independent reviews
- External lookup: disabled
- Review roles:
  - protocol and cryptography;
  - authority, fork, and recovery;
  - backend and privacy adversary.
- Main-session disposition owner: development manager

## Canonical Verdict

**REVISE.**

The directional per-established-relationship receive-epoch architecture remains
viable. No Wave 1 reviewer recommended rejecting the receive unit or returning
to per-device fanout as the durable model.

Implementation remains correctly blocked. The current document is an accepted
architecture draft, not an implementation-ready protocol contract.

After the scope correction, only relationship-epoch-domain blockers in this
handoff remain active for M8-019. Command/controller findings are preserved
solely as conditional downstream research and are not active blockers.

## Disposition Summary

- **Handled before Wave 1:** none of the new findings; the reviewed artifact is
  unchanged at `40d87df`.
- **Rejected:** none. Every material finding was verified against the contract
  or current `v1` backend shape.
- **Pending contract correction:** all merged blockers below.
- **Pending the project owner and the development manager decision:** the owner-decision set below.
- **Deferred to implementation:** none of the security-defining gaps. Numeric
  parameters and exact schemas may be selected later, but must become normative
  before their implementation slice starts.

## Merged Blockers

### 1. Canonical account-control head

**Severity:** critical

Every relationship epoch manifest must reference a canonical account-control
head. `manager_generation` alone does not prove which manager, safety root,
authorization set, or predecessor control state is authoritative.

The control manifest must bind at least:

- safety-root id and version;
- manager public key / key id;
- manager generation;
- authorized manager/voter-set commitment;
- recovery-policy commitment;
- predecessor control-manifest digest;
- transition type;
- transition authorization proof;
- activation/commit boundary.

Contacts and trusted devices need explicit pin and recovery rules that do not
trust backend `latest`. Relationship manifests must atomically reference the
exact control-head digest used to authorize them.

### 2. Exact cryptographic transcript and epoch identity

**Severity:** critical

The contract lists fields but does not define byte-exact construction order. It
must separate:

- canonical typed encoding;
- signed manifest wrapper and digest boundary;
- HPKE mode, suite, public-key validation, and `info`;
- protected AAD;
- ciphertext and encapsulation;
- sender-auth signature transcript;
- fixed domain strings and key identifiers;
- unknown, duplicate, reordered, non-canonical, and overlong field behavior.

Epoch/control generation reset, rollover, activation ordering, root-replacement
genesis, and monotonic tuple rules also need normative definitions and vectors.

### 3. Manager transfer, takeover, and fork state machines

**Severity:** critical

Graceful transfer cannot be a single old-manager signature. It needs a crash-
safe state machine such as:

```text
proposed -> successor accepted/proved possession -> committed -> predecessor retired
```

The contract must define expiry, cancellation, exact retry, replay rejection,
which party may act in each phase, and recovery after a crash between phases.

Quorum/recovery takeover must commit the voter set and policy in predecessor
state. Votes must bind predecessor digest, candidate key, generation, purpose,
nonce, and expiry, with quorum intersection and non-equivocation rules. A
recovery factor preserves continuity only if the accepted old safety state
cryptographically authorizes that role.

Fork handling needs an operational recovery state machine: freeze, evidence,
branch-selection authority or discontinuous re-root, new-head construction,
contact impact, reverification, and losing-branch messages. The original
irreversible-command-effects concern is downstream-only after the scope
correction.

### 4. Active-manager removal and relationship cutoff

**Severity:** high

The current removal order can revoke the active manager before it authorizes its
replacement. The contract must either transfer/take over management first or
make manager succession, membership removal, and epoch-rotation authorization
one atomic control transition.

Each mutation must bind an exact predecessor control head. Add/remove conflicts,
sender-auth rotation for a removed signing device, and partial relationship
rotation must be explicit.

Removal needs distinct states:

- account authority revoked;
- backend list/ack/share retrieval revoked;
- replacement epoch published;
- sending contact pinned replacement;
- cutoff security-effective for that relationship direction;
- old ciphertext expired.

An authenticated adoption signal and stale-epoch message policy remain required.
The original stale-command concern is downstream-only. M8-019's accepted rule
is that post-cutoff old-epoch chat is rejected, while ordinary chat provably
predating the cutoff may be accepted and marked delayed.

### 5. Replay, exact retry, and migration cutover

**Severity:** high

The contract must define:

- the replay key and authenticated-bytes digest;
- `logical_message_id` versus `client_submission_id` semantics;
- exact retry versus changed-byte rejection;
- cross-epoch logical identity;
- `v1`/`v2` bridge namespace and duplicate handling;
- replay/tombstone lifetime and garbage collection.

Downgrade resistance must start before the first `v2` pin. Migration needs
authenticated capability continuity, fresh signed readiness, a signed per-
direction cutover record, a terminal `v1` boundary, old-client behavior, and a
capability-stripping policy.

### 6. Sender-auth lifecycle and bounded epoch invariants

**Severity:** high

Sender authentication needs a selected key topology and normative certificate,
scope, generation, overlap, revocation, removal, recovery, concurrency, content-
class, and anti-stripping rules. Any downstream privileged authority remains
cryptographically separate.

Bounded epochs need executable limits: maximum time, messages, bytes, stale-head
age, overlap, and key-retention window; atomic send-budget consumption; clock-
unreliable behavior; and static-to-ratchet anti-downgrade state.

### 7. Signed entitlement and activation

**Severity:** high

Future-only enrollment cannot depend on backend timestamps or assertions. A
signed per-device entitlement artifact must bind:

- epoch manifest digest;
- grant/share key;
- immutable custody/activation boundary;
- `not_before` and `not_after`;
- revocation generation.

The state machine must distinguish `share_published`,
`share_locally_activated`, `entitlement_active`, `contact_pinned`, and
`ready_for_send`.

### 8. Cursor, TTL, pagination, and deletion semantics

**Severity:** high

The current `v1` unbounded list-and-sort and per-row ack model cannot be copied.
`v2` needs immutable server order keys, bounded pages, authenticated/bound cursor
tokens, monotonic local cursor pinning, gap/deletion markers, expiry from backend
acceptance time, list/cleanup transaction ordering, and idempotency tombstones
retained longer than ciphertext.

Deletion must state what it proves and does not prove.

### 9. Selective custody omission and split views

**Severity:** high

The control-plane fork language does not cover selective share suppression,
ciphertext omission/reordering, cursor rollback, or divergent processed views.
The contract must either define authenticated custody checkpoints and gap
reconciliation or explicitly accept selective omission as an undetectable
availability attack, with safe UI/recovery behavior and no stale-epoch fallback.

### 10. Partial rotation, scale, and metadata oracles

**Severity:** high/medium

Relationship-scoped removal costs roughly `relationships × devices`. The
contract needs idempotent batch states, quotas, bounded batches/pages,
backpressure, retry rules, durable partial progress, sender pause/resume, and
completion objectives for explicit relationship/device tiers.

`rotation_class` should be removed from the contact-visible manifest unless a
minimal transition type is required for validation and its leakage is accepted.
Error responses, API output, metrics, traces, crash reports, database inspectors,
and remote validation require exact allowlisted schemas and negative-state
indistinguishability tests.

## Conditional Downstream Research Preserved

The historical account-wide command replay-scope and distinct command-authority
questions are preserved for M8-020 or later only if a selected provider-neutral
controller architecture requires them. They are not active M8-019 blockers.

## Active M8-019 Owner Decisions

Wave 1 verified these as real decisions rather than reviewer-owned details:

1. Whether isolated signed control forks require transparency/witnessed
   checkpoints or are explicitly accepted as confidentiality, integrity, and
   availability residuals. This remains pending and is not merely an
   availability decision.
2. Which proofs preserve identity during manager recovery; quorum threshold,
   voter-set policy, and recovery-factor custody.
3. **Approved intent, clarified boundary:** at the signed removal linearization
   point, an enforcing backend revokes all future retrieval, including old-
   epoch ciphertext still inside TTL. This is an API entitlement policy, not a
   defense against backend collusion; cryptographic confidentiality becomes
   effective per relationship only after replacement-epoch adoption.
4. **Approved intent, construction blocked:** ordinary old-epoch chat may be
   accepted and marked delayed/pre-security-change only with a non-backdateable
   authenticated immutable custody/order proof. Sender timestamps are never
   sufficient. Until the exact proof is implemented and verified, late old-
   epoch chat quarantines inertly or rejects; proven post-cutoff chat rejects.
5. Whether selective custody omission must be detectable or is accepted as an
   undetectable denial-of-service class.
6. Sender-auth key topology.
7. Canonical encoding and cryptographic suite/transcript.
8. Global replay lifetime, TTL, and idempotency-tombstone duration.
9. Numeric epoch limits and clock model.
10. **Approved:** validate the 20/200-device tiers with durable partial progress;
    do not claim a wall-clock completion SLA before representative measurement.
11. Whether any rotation reason is contact-visible.
12. **Approved for the first epoch slice:** no production remote epoch inspector.

Wave 2 pressure-tested these decisions. The current dispositions are recorded
above and in the scope-correction handoff. Protocol construction choices 6, 7,
and 9 may require a separately approved focused external-reference pass after
local review is exhausted.

## Required Tests And State Machines

The merged minimum set is:

- canonical account-control genesis/transfer/takeover/root-replacement vectors;
- byte-exact manifest, certificate, HPKE, AAD, and sender-signature vectors;
- malformed/non-canonical/unknown/duplicate/malleability negatives;
- quorum intersection, expiry, replay, equivocation, and revoked-voter tests;
- active-manager removal and concurrent add/remove simulations;
- fork discovery, losing-branch handling, and old-root reappearance;
- replay across epoch rotation and `v1`/`v2`, crash recovery, and GC;
- capability stripping, readiness replay, cutover race, pin loss, and old clients;
- sender-key removal/rotation/recovery and auth-stripping tests;
- limit exhaustion, clock skew/rollback, overlap, and ratchet downgrade;
- forged/pre-enrollment/sibling entitlement and activation rollback;
- cursor rollback/substitution, gaps, list/cleanup races, TTL, and tombstones;
- share/message omission, divergent custody heads, and reconnection;
- revoke racing list/page/ack/subscription and cached capability reuse;
- colluding-backend retrieval after removal and the per-relationship
  replacement-epoch confidentiality boundary;
- delayed old-epoch backdating, withholding, branch conflict, and equivocation;
- fork freeze across send, inbound acceptance, reconciliation, and processed
  acknowledgement, with inert quarantine and losing-branch handling;
- typed-payload outer-visibility negatives and inert unknown-schema quarantine
  across rendering, preview, indexing, controller exposure, privileged
  handling, processed acknowledgement, and cross-schema coercion;
- partial rotation and bounded `relationships × devices` stress tiers;
- error/log/trace/crash/inspector oracle and release-artifact sentinels.

## Strong Decisions To Preserve

- Directional per-relationship receive unit.
- Protocol-family separation.
- Transferable manager role rather than permanent admin device.
- Backend cannot appoint authority or choose current epoch.
- Future-only device addition.
- Prospective removal with no remote-wipe claim.
- Separate receive, sender-auth, and management/recovery authority; typed
  payload transport grants no downstream privilege.
- One logical ciphertext with sender-hidden per-device state.
- Ack-independent bounded TTL and narrow handled semantics.
- Explicit pin-loss blocking and no silent `v1` fallback.
- Honest static-HPKE and split-view non-claims.
- Discontinuous recovery creates a new safety identity and requires
  reverification.

## Current Exact Next Step

Wave 2 is complete. Finish the epoch-only contract corrections, settle the
pending custody-omission and isolated-control-fork owner questions, define the
exact old-root-reappearance state machine, and then run an epoch-focused fresh
adversarial integration review. Controller/command work is routed to M8-020 and
is not an M8-019 completion gate.
