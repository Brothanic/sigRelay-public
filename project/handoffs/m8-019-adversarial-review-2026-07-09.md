---
provenance: adversarial review by a GPT-family reviewer
date: 2026-07-09
mode: read-only advisory review
external_lookup: disabled by prompt
branch_at_launch: task/m8-019-account-epoch-encryption-contract
source_proposal: project/handoffs/m8-019-advisory-proposal-2026-07-09.md
status: advisory input, not an accepted protocol decision
---

> **Current v2 design.** [Spec §20](../../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
> supersedes the earlier ordinary-message authorship, sender-auth key and
> per-message signature rules discussed below. Ordinary v2 chat uses
> authenticated encryption and carries no transferable sender signature.
> Relay records can still link a stored message to the sending account.

## 1. Verdict: accept with blockers

Accept the directional per-established-relationship receive epoch as the leading architecture direction, but reject the advisory proposal as a normative contract in its current form.

It is a strong design brief, not a protocol contract. It correctly identifies most hazards, then leaves several of the hardest ones unresolved:

- no authoritative fork-resolution or serialization mechanism;
- no coherent rule for concurrent authorized managers;
- no achievable definition of removal completion;
- no account-wide replay/side-effect coordination for agent commands;
- no complete sender-auth key lifecycle;
- no safe recovery-root replacement ceremony;
- no bounded epoch lifetime or meaningful post-compromise recovery;
- no concrete entitlement and retention model behind the claimed one-row ciphertext design.

Those are not implementation details. They determine whether epoch mode is secure at all.

The proposal also quietly relies on transparency or an equivalent globally consistent authority mechanism while presenting transparency as optional. Local pins and gossip can detect some inconsistencies, but they cannot establish one account history under backend equivocation. The proposal itself admits this limitation while requiring forks to stop sending ([proposal, line 89](m8-019-advisory-proposal-2026-07-09.md)).

## 2. Top blockers

### 1. Fork handling detects failure but cannot establish truth or recover

Failure mode:

Two authorized managers create successors `B` and `C` from head `A`. The backend presents `B` to some recipient devices and contacts, and `C` to others. Both successors are correctly signed. Each isolated participant sees a locally valid chain. Head echo merely repeats the view the backend already gave that peer. Device gossip routed through the same backend can be partitioned or suppressed.

Why it matters:

- Neither “highest generation” nor first-seen ordering identifies the legitimate branch.
- A contact may encrypt to `B` while legitimate devices only receive shares for `C`.
- A malicious or compromised manager can create a branch containing attacker-controlled membership.
- “Stop on fork” is safe only after the fork becomes visible. Permanently isolated parties continue operating.
- Once a fork is detected, the proposal provides no canonical recovery or user reconciliation process.

The proposal’s own rules classify sibling successors as a fork but defer the conflict rule ([proposal, line 170](m8-019-advisory-proposal-2026-07-09.md), [proposal, line 181](m8-019-advisory-proposal-2026-07-09.md)).

Required change:

Choose one of these before implementation:

- a mandatory append-only transparency/checkpoint system with consistency proofs and a defined split-view escalation policy;
- a single cryptographic sequencer whose succession is itself governed by a normative recovery protocol;
- threshold/quorum authorization over the predecessor’s authorized manager set, with explicit offline and recovery behavior;
- a deliberately weaker single-manager model, honestly documented, where concurrent management is forbidden and other devices submit rotation proposals to the current manager.

If transparency remains optional, the security contract must explicitly accept undetectable isolated account forks and must not claim a unique authenticated current epoch.

The contract also needs a fork-recovery state machine: freeze, evidence preservation, branch selection authority, new root/head construction, contact impact, re-verification, and treatment of messages accepted on losing branches.

### 2. Concurrent manager authority is undefined and conflicts with the product model

Failure mode:

Every fully capable trusted device may eventually manage devices, but two offline managers can independently add, remove, or rotate. A monotonic generation and predecessor hash only prove the conflict; they do not prevent or settle it.

A backend compare-and-swap would improve normal operation but cannot be the security authority because an adversarial backend can acknowledge different writes in different views.

Why it matters:

- A removal and an addition can race.
- One manager may unknowingly reinclude a removed or compromised device.
- A manager authorized at signing time may already have been revoked on another branch.
- “Signed by an authorized management authority” is meaningless unless authorization is evaluated against a particular canonical predecessor state.
- The proposal’s `membership_commitment` does not explain how contacts verify that the signer was authorized without learning membership.

Required change:

Specify:

- which predecessor state determines signer authorization;
- the manager authorization proof carried with a successor;
- whether authorization is single-signer, threshold, or sequenced;
- deterministic treatment of concurrent proposals;
- whether removal overrides addition or neither can be merged automatically;
- whether stale managers can sign after being removed;
- whether membership changes and receive-key rotations are one atomic transition;
- how offline proposals expire;
- what happens when no required signer remains available.

“Settle before implementation” must be replaced by an actual accepted rule.

### 3. Removed-device cutoff has no realizable completion boundary

Failure mode:

Removal requires rotation for every inbound relationship direction owned by the account. Contacts may be offline, partitioned, malicious, or shown stale state by the backend. The proposal says cutoff is complete only after contacts advance, but there may be no knowable time when all contacts have done so.

A removed device retains:

- old receive epoch keys;
- previously downloaded ciphertext and plaintext;
- potentially old listing credentials or cached data;
- any captured ciphertext encrypted to the old epoch.

Why it matters:

- Pausing every relationship until each contact advances can make removing one device a broad availability outage.
- Allowing old-epoch sends preserves availability by knowingly continuing exposure.
- A “bounded dual-epoch grace period” is misleading: encrypting to both epochs guarantees the removed device remains able to decrypt during the overlap.
- The recipient cannot force an offline sender to stop using a pinned old epoch.
- With one receive epoch per relationship, removal cost grows with the number of established relationships.

Required change:

Define cutoff separately for:

1. authority revocation;
2. backend listing authorization;
3. local share access;
4. recipient publication of successors;
5. each sender’s adoption of the successor;
6. expiry of old ciphertext;
7. possible continued possession of downloaded key material.

Specify whether stale-epoch ciphertext is:

- rejected after a signed recipient cutoff;
- accepted but marked as exposed;
- quarantined for user approval;
- or accepted only for non-command content.

Define sender behavior when the successor cannot be fetched, including maximum stale-head age. Never describe “device removed” as one atomic security event.

### 4. Replay protection is local, but agent-command side effects are account-wide

Failure mode:

The same valid command is delivered to several authorized devices. Each device has its own durable deduplication store and can execute it once. The result is multiple executions even though no individual device replayed it.

Crashes introduce further ambiguity:

- record dedup before execution: a crash can permanently suppress the command;
- execute before recording: a crash can cause re-execution;
- record “accepted” before the external side effect commits: the message is acknowledged although the action never occurred;
- side effect succeeds but outcome storage fails: retry may repeat it.

Why it matters:

For agent commands, “exactly once” cannot be obtained merely from `(manifest_digest, logical_message_id)`. Payments, file deletion, deployment, automation, and physical-device actions need an execution contract, not just message deduplication.

The proposal says replay must not retrigger side effects and that action acceptance precedes ack ([proposal, line 237](m8-019-advisory-proposal-2026-07-09.md), [proposal, line 267](m8-019-advisory-proposal-2026-07-09.md)), but it does not define account-wide arbitration.

Required change:

Separate:

- message receipt;
- command authorization;
- command claim/lease;
- execution;
- outcome commitment;
- transport acknowledgement;
- user-visible delivery/read state.

Every command needs at least:

- globally unique command ID;
- command type and canonical payload digest;
- intended account/agent capability;
- issuance and expiry bounds;
- authorization policy/version;
- replay scope across epochs and migration modes;
- execution policy: one designated executor, account-wide claim, or explicitly multi-device;
- idempotency key passed through to the external side-effect system where supported;
- terminal outcome and retry rules.

Do not claim exactly-once execution where the external system cannot provide transactional idempotency. Use “at-most-once acceptance” or “retry-safe execution” precisely.

### 5. Sender authentication lacks a lifecycle and is unsafe for command attribution

Failure mode:

The proposed per-relationship sender-auth key could mean:

- one private signing key copied to every sender device;
- distinct device keys certified to one account relationship identity;
- a derivation from account authority;
- or a separate distributed signing protocol.

Those models have radically different compromise, removal, recovery, and attribution behavior.

Why it matters:

- If all devices share one signing key, compromise of any one device enables indefinite account impersonation until every contact adopts a new key.
- Removal must rotate both receive epochs and outbound sender-auth state across all relationships.
- If the signing key is derived from management authority, the proposal violates its own authority separation.
- Account-level authorship may be adequate for chat but inadequate for privileged agent commands.
- Recipient devices need rules for simultaneous valid sender-key generations and old-key message overlap.
- Recovery-root replacement could authorize a fresh sender key without cryptographic continuity.

Required change:

Define the sender-auth construction completely:

- key generation and protected-storage owner;
- whether private material is copied between devices;
- certification chain and canonical encoding;
- authorized signers;
- key generation/version and predecessor;
- rotation triggers;
- old-key acceptance window;
- revocation and compromise handling;
- binding to content class and command authority;
- recovery behavior;
- cross-device concurrency;
- whether a recipient can distinguish account authorship from authorized automation authorship.

For high-impact commands, require an explicit command-authority credential or local confirmation policy. “Authenticated as Alice’s account” must not automatically mean “authorized to execute every command Alice could issue.”

### 6. Recovery-root replacement is effectively a new identity but lacks a ceremony

Failure mode:

An attacker who captures recovery authority creates a new safety root and fresh epoch chain. Contacts cannot distinguish authorized recovery from account takeover using cryptography alone when continuity proof is unavailable.

Why it matters:

- Allowing messages after a warning turns verification into optional decoration.
- Automatic acceptance makes recovery authority a silent universal impersonation capability.
- Mandatory manual verification may strand users who have no out-of-band path.
- Rebinding aliases or reachability handles to the replacement root can make the takeover appear legitimate.
- Old contacts may split between old and replacement roots.

Required change:

Define at least three cases:

- continuity-preserving recovery signed by the old safety root;
- quorum-assisted recovery supported by surviving trusted devices;
- discontinuous recovery with no old-root proof.

For discontinuous recovery:

- assign a new safety-root identity/version;
- freeze command execution and high-risk sends by default;
- show a persistent safety change;
- define whether ordinary chat can proceed before verification;
- require explicit contact acceptance or out-of-band re-verification for privileged commands;
- never merge old and new verification state silently;
- specify what happens if the old root later reappears.

The existing product direction already distinguishes account continuity from endpoint/private-state continuity ([identifier model](../../docs/identifier-privacy-model.md)). The epoch contract must preserve that honesty.

### 7. Static HPKE epochs provide a potentially long-lived decryption jackpot

Failure mode:

Copying one receive private key permits decryption of all captured messages for that relationship direction and epoch. Rotation currently occurs mainly on membership or security events. An undetected compromise could therefore expose months or years of traffic.

Why it matters:

- Relationship scoping limits breadth, not duration.
- Backend retention TTL does not erase ciphertext captured elsewhere.
- Rotation after compromise provides no healing unless the attacker loses device access and does not obtain the successor share.
- A currently compromised authorized device receives every new epoch, so periodic rotation alone is not post-compromise security.

Required change:

The contract must impose bounded epoch lifetime, such as:

- maximum wall-clock duration;
- maximum message count or ciphertext volume;
- mandatory periodic rotation;
- explicit expiration handling for offline senders.

Then decide whether the long-term design requires:

- a concurrency-safe asynchronous ratchet;
- per-sender-device subchains under an account-authenticated identity;
- or acceptance of static-epoch exposure as a permanent non-property.

Do not defer this until after storage and migration are built. The chosen answer materially changes envelope state, recovery, multi-device concurrency, and retention.

### 8. One ciphertext row does not eliminate per-device entitlement state

Failure mode:

The backend still needs to know which devices:

- are entitled to list a message;
- possess the epoch share;
- activated before the message boundary;
- were later disabled;
- processed it;
- may resume from a cursor.

That creates a private membership and activity inventory even if ciphertext is stored once.

Why it matters:

- Per-device cursor rows may be nearly as revealing to the backend as per-device delivery rows.
- Listing timing and cursor progression reveal active-device patterns.
- A backend can selectively omit ciphertext or shares from individual devices.
- It can return a valid manifest but suppress enough shares to manufacture apparent device failures.
- A “ghost manifest” signed by stale or forked authority remains possible.
- TTL cleanup and deletion proofs remain undefined.
- Membership commitment alone does not define entitlement proofs or prevent a backend from issuing listing capability to the wrong device.

Required change:

Specify the actual custody data model abstractly but normatively:

- how entitlement is proven;
- whether the backend learns membership and activation intervals;
- how listing capabilities are issued and revoked;
- whether access is per epoch, per device, or per message;
- how cursor state is authenticated;
- how omission is detected or surfaced;
- what retention inventory clients can inspect;
- what deletion means and what it does not prove;
- rate and size limits;
- behavior at 20 and 200 enabled-device policy tiers already anticipated by M8.

State plainly that the backend can observe and manipulate availability, timing, churn, and per-device access even when it cannot decrypt content.

### 9. Coarse debug booleans can still be sensitive or misleading

Failure mode:

Repeated queries of booleans such as `rotationRequired`, `shareActivated`, `forkRejected`, or `legacyModeUsed` can reveal:

- device addition/removal timing;
- relationship migration status;
- compromise or recovery events;
- whether a specific target is active;
- whether a forged input matched real state.

They can also produce false validation: `handledBeforeAck=true` does not prove durable command execution, correct device identity, or absence of a sibling execution.

Required change:

Debug evidence must be:

- local-device-only unless explicitly required otherwise;
- unavailable in release builds;
- bound to a short-lived validation session;
- non-queryable by account/contact identifier;
- rate-limited and non-historical;
- aggregated so repeated polling cannot reconstruct churn;
- backed by precise event definitions rather than informal booleans;
- tested for negative-state indistinguishability.

Treat the proposed booleans as examples requiring review, not a preapproved safe schema.

### 10. Relationship scoping creates substantial rotation and migration amplification

Failure mode:

Adding or removing one device requires a new receive epoch and share set for every established inbound relationship. With `R` relationships and `D` devices, an account event can require roughly `R × D` wraps plus `R` contact-visible successor publications.

Why it matters:

- Large accounts may spend long periods in mixed generations.
- Offline contacts extend old-epoch exposure.
- Partial rotation failure produces inconsistent availability.
- Recovery has the same amplification precisely when the account is already degraded.
- Churn timing becomes visible relationship by relationship.
- Migration from per-device sessions to two directional relationship states per contact is operationally large.

Required change:

Require explicit scale budgets and state-machine behavior for partial completion. Consider a two-level construction:

- account membership epoch distributes a short-lived account-internal wrapping capability to authorized devices;
- independent relationship receive keys preserve per-relationship compromise scope;
- membership changes rotate only the internal wrapping layer where safe, while relationship receive epochs rotate according to defined cutoff requirements.

That alternative needs careful analysis because rewrapping an unchanged relationship secret to a new membership does not exclude a removed device that already knows it. It may help additions and routine distribution, but removal still requires new relationship secrets. The contract must not hide that lower bound.

## 3. Sharpening changes

The normative contract should replace the proposal’s sketches with these concrete sections.

### A. Security model and adversaries

List separately:

- honest-but-curious backend;
- malicious equivocating backend;
- compromised authorized device;
- compromised manager;
- stolen recovery credential;
- malicious contact;
- permanently offline device;
- colluding backend and removed device.

For every claimed property, state which adversaries it survives.

### B. Canonical state machines

Provide transition tables for:

- genesis;
- normal successor;
- periodic rotation;
- add device;
- disable/remove;
- suspected compromise;
- concurrent manager proposals;
- fork detection and recovery;
- root recovery with and without continuity;
- epoch expiry;
- offline sender using stale state;
- mixed `v1`/`v2`;
- sender-auth rotation.

Each transition must define signer authority, preconditions, atomic state, emitted artifacts, acceptance rules, failure state, and product-visible result.

### C. Manifest completeness

Add or define:

- account safety-root version;
- manager authorization-set commitment;
- signer authorization proof;
- transition type;
- transition sequence/checkpoint;
- previous membership-state digest;
- new membership-state digest;
- sender-auth key/certificate generation or binding;
- `not_before` and mandatory `not_after`;
- stale-send policy;
- fork-resolution/recovery marker;
- canonical byte serialization and unknown-field behavior.

Do not expose `rotation_class` to contacts unless it has a demonstrated protocol need; it creates a churn/security-event oracle.

### D. Separate control-plane and data-plane acceptance

A contact accepting a manifest head and a recipient device activating a share are different events. Define:

- published;
- globally/checkpoint committed, if applicable;
- contact-pinned;
- device-share-activated;
- ready for send;
- removal security-effective for a particular contact;
- expired.

“Recipient confirms readiness” in migration is currently undefined and could itself leak device state.

### E. Command envelope contract

Define command content as a distinct authenticated type with stronger requirements than chat:

- capability and target binding;
- expiry and freshness;
- account-wide command ID;
- execution policy;
- confirmation requirement;
- claim/outcome protocol;
- external idempotency;
- audit record;
- cancellation semantics;
- prohibition on execution from stale, forked, recovered-but-unverified, or legacy-downgraded states.

### F. Ack vocabulary

Use distinct terms:

- `stored`: backend accepted opaque bytes;
- `received`: one device obtained them;
- `validated`: crypto and protocol checks passed;
- `reconciled`: local durable message state committed;
- `command_accepted`: executor durably accepted responsibility;
- `command_completed`: outcome durably recorded;
- `read`: explicit user action, if ever supported.

Never collapse these into one `processed` boolean.

### G. Protocol-family isolation

Assign disjoint domain-separation strings, identifiers, key types, tables, and APIs for:

- request phase;
- direct established relationship receive epochs;
- future groups;
- history sync/backup;
- command authorization.

The direct-message manifest must not include generic fields that future group code is tempted to reuse without a new security review. Request-phase non-enumeration remains governed by its separate sealed-target model ([request-phase design](../../docs/request-phase-encryption-design.md)).

### H. Quantified lifecycle limits

The contract must choose:

- maximum epoch duration;
- maximum messages or bytes;
- ciphertext TTL;
- maximum stale-head age;
- maximum removal overlap, if any;
- maximum grace for old sender-auth keys;
- minimum retained fork evidence;
- behavior when clocks are unreliable.

### I. Honest migration

Define migration per relationship direction, not merely per relationship. Include:

- which side advertises support;
- anti-downgrade binding;
- how legacy and epoch logical IDs share replay scope;
- messages racing the cutover;
- old client behavior;
- reinstall/state-loss behavior;
- how a lost local pin is restored without trusting “latest” from the backend;
- permanent failure behavior when no authenticated pin can be recovered.

## 4. Product claim corrections

Forbid or reword the following.

- Forbid: “Your devices receive the same synchronized conversation.”

  Use: “Authorized devices may receive future messages while they hold the required epoch keys. Delivery and local history can differ between devices.”

- Forbid: “Removing a device stops it receiving new messages.”

  Use: “Removal blocks new account access and begins key rotation. A removed device may still read material it already holds and messages sent to an older epoch until each relationship advances.”

- Forbid: “Delivered to Bob.”

  Use only a specifically defined state, such as: “One currently authorized device reconciled the message.” For commands, report acceptance and completion separately.

- Forbid: “This command runs once.”

  Use: “The command carries an idempotency identity and execution policy.” Claim one-time execution only where the executor and external side effect provide it.

- Forbid: “Sent by Alice” for privileged attribution without qualification.

  Use: “Authenticated to Alice’s account relationship key.” If applicable: “The specific originating device is not proven.”

- Forbid: “Recovery restored your account securely.”

  Use: “Recovery restored future account access.” If the safety root changed: “Your security identity changed; contacts may need to verify you again.”

- Forbid: “Your device count is hidden.”

  Use: “Established senders do not receive a device target list. The service can still observe device membership and activity metadata.”

- Forbid: “Forward secrecy,” “self-healing,” or “post-compromise security” for static epoch HPKE.

- Forbid: “End-to-end encrypted history sync” merely because retained epoch ciphertext exists.

- Forbid: “Fork rejected” as a user reassurance.

  Use: “Conflicting security state detected; sending and command execution are paused.” Rejection does not establish which branch is legitimate.

- Reword the proposal’s allowed claim “Disabling a device excludes it from new encryption epochs after rotation completes.” “Rotation completes” is too global. Say: “Once a contact adopts the replacement epoch, that contact’s later messages no longer target the removed device’s old epoch.”

## 5. Required tests and review gates before implementation

### Protocol vectors

- Canonical manifest and certificate encoding.
- Signature and HPKE vectors.
- Domain-separation negatives across request, direct, group, history, and command protocols.
- Unknown, duplicate, reordered, truncated, and non-canonical fields.
- AAD mutation for every routing and semantic field.
- Epoch ID, encapsulation, and logical-ID collision handling.

### Fork and authority simulation

- Two valid managers create same-generation siblings.
- Two successors from one predecessor with different generation numbers.
- Add/remove race affecting the same device.
- Revoked manager signs after removal.
- Backend presents isolated valid branches indefinitely.
- Devices reconnect after long partition.
- Fork discovered after messages and commands were processed.
- Recovery-root branch conflicts with the old-root branch.
- Pin loss/reinstall cannot accept backend “latest” silently.

No implementation approval until the selected serialization/transparency mechanism survives these tests or the residual split-view weakness is explicitly accepted.

### Removal and rotation

- Contact offline during removal.
- Backend suppresses the successor.
- Removed device retains old key and listing capability.
- Messages race disable, share publication, contact pinning, and expiry.
- Partial rotation across many relationships.
- Dual-epoch overlap proves the old device can decrypt every dual-encrypted message.
- Stale sender behavior after signed cutoff.
- Addition remains future-only and cannot decrypt pre-activation epochs.

### Command safety

- Same command delivered to several devices.
- Duplicate across `v1` and `v2`.
- Duplicate across epoch rotation.
- Same ID with changed payload.
- Crash before claim, after claim, during side effect, after side effect, and before ack.
- Lease expiry and two executors racing.
- External action with and without native idempotency.
- Command from stale, forked, expired, recovered-unverified, and revoked sender-auth states.
- Notification replay separated from command execution replay.

### Sender authentication

- Shared-key compromise scenario.
- Sender-auth rotation racing messages.
- Removed sender device continues signing.
- Recovery creates a new sender-auth root.
- Account-authenticated chat rejected as command authority where policy requires stronger authorization.
- Recipient cannot forge inbound authorship using receive material.

### Backend abuse and privacy

- Selective share suppression.
- Selective message omission and reordering.
- Ghost/stale manifests.
- Unauthorized listing capability.
- Cursor rollback.
- TTL deletion races.
- Backend inventory at 20 and 200 enabled-device tiers.
- Timing and row-count leakage during addition/removal.
- Debug boolean polling cannot reveal churn or relationship status.
- Release builds contain no inspector interfaces or sensitive event history.

### Migration

- Each direction migrates independently.
- Old clients cannot cause silent downgrade.
- Cutover-racing messages deduplicate correctly.
- Legacy retries after epoch pinning are rejected or quarantined.
- Old `v1` ciphertext remains target-bound until expiry.
- Reinstall without a pin enters a safe blocked state.
- No server-side reinterpretation or re-encryption of legacy ciphertext.

Required approval gates:

1. protocol/security review;
2. product wording review;
3. recovery ceremony review;
4. agent-command execution review;
5. backend metadata/privacy review;
6. mixed-version migration review;
7. native cryptographic construction and test-vector review;
8. live adversarial Windows/Android dogfood only after all preceding gates pass.

## 6. Questions the project owner and the development manager must answer

1. Is protection against permanently isolated split views required? If yes, what mandatory transparency, quorum, or sequencer mechanism supplies it?

2. Can multiple trusted devices independently manage membership, or must epoch transitions be serialized through one active manager?

3. What exact signer set authorizes a successor, and how does a contact validate that authorization without learning device membership?

4. When two valid successors exist, who selects the canonical branch? What happens to messages and commands processed on the losing branch?

5. Does device removal favor confidentiality or availability? Is old-epoch sending paused, quarantined, or allowed for a bounded period?

6. What does “removal complete” mean per relationship, given offline contacts and an adversarial backend?

7. What maximum duration/message count may one static receive key cover?

8. Is static-epoch confidentiality an accepted long-term model, or must the design retain a path to ratchet-style post-compromise recovery?

9. Is sender authorship account-level for all content, or do agent commands require a stronger automation/device/operator credential?

10. Which device executes an account-directed command? Is there one designated agent terminal, an account-wide claim service, or intentionally multi-device execution?

11. Which delivery/handling states are sender-visible, and what privacy leakage is acceptable from them?

12. Does discontinuous recovery require contact re-verification before ordinary chat, before commands only, or before all sends?

13. Can an alias remain bound through a safety-root replacement without explicit contact consent?

14. What backend membership, entitlement, cursor, and retention inventory is accepted as unavoidable?

15. Is a relationship count large enough that removal-time `relationships × devices` work is acceptable? What are the target limits and completion SLA?

16. Are debug indicators permitted only locally, or can inspector tooling query another device? What exact threat model covers the validation channel?

17. Must new devices always be future-only at the messaging layer, with old history exclusively handled by a separate opt-in transfer/backup protocol?

18. Is the existing seven-day custody period retained, changed, or deliberately left without a user promise?

## 7. Alternative architecture

I would not replace the staged hybrid yet. The directional per-relationship receive unit remains the best fit after fixes because it:

- removes sender-side recipient target enumeration;
- avoids account-wide decryption compromise;
- preserves recipient control of receive state;
- keeps request-phase and group security models separate;
- maps cleanly to account-level relationship addressing.

But I would change its control plane substantially.

The preferred hardened direction is:

- directional per-relationship HPKE receive keys;
- explicit bounded epoch lifetimes;
- distinct account-authenticated sender keys with a complete lifecycle;
- a mandatory serialization mechanism for membership transitions;
- a separate command-authorization and account-wide execution protocol;
- a recovery state that treats discontinuous root replacement as a safety identity change;
- no claim of unique current state unless transparency/quorum/sequencing actually establishes it.

If the project owner and the development manager will not accept mandatory serialization or transparency and will not accept prolonged removal ambiguity, the safer answer is to reject the epoch pivot and retain per-device fanout. The current per-device baseline leaks target shape but has a much clearer endpoint cutoff and compromise model. Hiding device shape is not worth replacing a visible privacy debt with an under-specified control-plane security failure.
