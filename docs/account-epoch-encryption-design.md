# Account-Epoch Encryption Design

Status: historical exploratory design note; superseded for the M8-019
architecture direction by `docs/account-conversation-epoch-contract.md` as of
2026-07-11

This note captures the project owner and the development manager redev thread from M8-015.
It is not an implementation contract. The M8-019 normative architecture draft
now lives in `docs/account-conversation-epoch-contract.md`.

## 2026-07-11 Lineage Correction

The exploratory phrase "account identity is what contacts relate to" did not
mean that sigRelay should expose its stable internal `accountId` or introduce a
global contact-visible cryptographic account root. That later interpretation is
rejected.

The properties carried forward into M8-019 are:

- `accountId`, backend relationship records, device/grant inventory, and
  account-authority proofs remain backend-private;
- aliases and request targets remain opaque, replaceable first-contact handles
  with non-enumerating request behavior;
- established outer routing remains CRDH-only, or uses an opaque successor with
  equivalent sender-scoped privacy;
- peer-verifiable cryptographic continuity uses independently generated,
  domain-separated keys scoped to one established relationship direction;
  compromise of one direction cannot derive or authorize the other, while the
  participants necessarily know both directions belong to their relationship;
  and
- no global safety root, global epoch manager, reusable membership commitment,
  permanent root device, or contact-visible account fingerprint is part of the
  accepted design.

The historical discussion below should be read as motivation for hiding device
shape from established senders, not as permission to collapse sigRelay's
identifier layers into a public account identity.

## Starting Question

M8-015 initially assumed Signal-style established-message fanout: when Alice
sends to Bob, Alice resolves Bob's currently enabled trusted-device targets and
encrypts one E2E envelope per target.

That model is conservative and well understood, but it also makes recipient
device shape visible to the sender client. Even if the app does not show "Bob
has three devices", the sender-side protocol has to know that there are three
delivery targets.

The design question is whether sigRelay should instead make the account or
conversation epoch the cryptographic receive unit, while treating devices as
trusted terminals attached to that account.

## Signal-Style Per-Device Fanout

Signal's multi-device model treats each device as its own cryptographic
endpoint. A sender encrypts separately to each recipient device, and the
recipient's devices do not share one account-wide private message key.

This solves several problems cleanly:

- device private/session keys are not copied to every linked device;
- devices can be independently reachable without another device forwarding;
- removed devices can stop receiving future per-device envelopes;
- pairwise ratchet state remains endpoint-specific instead of shared across
  several devices;
- compromise is easier to scope to a particular endpoint/session.

The tradeoff is sender-visible target shape. A sender client needs enough
recipient device information to encrypt the per-device envelopes.

This is a natural fit for a phone-number-bound identity system where contacts
relate to a stable human-facing identity and linked devices are explicit
cryptographic participants under that identity.

## Account-Epoch Alternative

sigRelay's identity model is different. It does not require a phone number or a
global real-world identifier. A more natural framing may be:

> Contacts address an established private relationship. The backend privately
> resolves it to the account's trusted terminals.

In an account-epoch model:

- contacts encrypt to an account/conversation epoch, not to a visible list of
  recipient devices;
- current trusted devices share the receive capability for that epoch;
- adding or removing a device rotates the relevant epoch material;
- new epoch material is distributed internally to current trusted devices using
  device-specific authority or transport;
- device-management authority stays separate from message decryption material;
- sender clients do not need to learn the number of recipient devices.

This does not destroy E2E by itself. It trades device-level compartmentalization
for account-level route privacy and a simpler account-oriented sender model.

## Security Trade

Account-epoch encryption is not "Signal-style, but hidden". It is a different
security model.

What it can improve:

- hides recipient device count from established contacts;
- keeps sender semantics closer to "send to this account/route";
- avoids making per-device target inventory a normal protocol/client concept;
- aligns with sigRelay's credentialless/private-route identity model;
- preserves account-oriented local behavior without exposing a reusable global
  account identity to contacts.

What it weakens compared with per-device fanout:

- a compromised trusted device can export epoch receive material for that epoch;
- compromise blast radius is account/conversation-epoch scoped rather than
  endpoint scoped;
- removed-device cutoff depends on prompt epoch rotation;
- forensics cannot prove which trusted device sent or decrypted a message unless
  a separate device-authorship layer is added;
- concurrent multi-device ratchet/session state needs a deliberate design.

The "past compromise" cost may be acceptable for sigRelay's threat model. If an
attacker fully compromises an authorized device, they can already read messages
arriving there while the device remains trusted. The extra risk is that copied
epoch material may decrypt captured ciphertext for that epoch until rotation.
That window is bounded if device removal, suspicious changes, or recovery events
rotate epoch material.

## Important Separations

Shared message receive material must not imply shared account-management
authority.

Keep these authority classes separate:

- account/device management signing keys;
- credential/recovery/access authority;
- trusted-device enrollment authority;
- account/conversation message epoch material;
- optional message-author signing material, if sigRelay ever wants
  device-authored messages.

If sigRelay chooses account-level message authorship, messages are from the
account, not provably from one specific device. That may be acceptable and may
even be desirable for plausible deniability. sigRelay should not accidentally
promise device-level accountability when its broader identity model is
credentialless/private-route oriented.

## Design Requirements

Before account-epoch encryption can replace or supersede per-device fanout, the
project needs a real contract for:

- account/conversation epoch identity and versioning;
- who is allowed to rotate epochs;
- how epoch updates are authenticated to contacts;
- how current devices receive new epoch material;
- how removed devices are cut off from future epochs;
- how contacts detect or accept meaningful epoch changes;
- how the backend is prevented from adding ghost devices or ghost epochs;
- how request-phase behavior differs from established-route behavior;
- how retained ciphertext and acknowledgements work per device or per epoch;
- how multi-device send ratcheting avoids shared-state corruption.

Historical mechanisms considered here included:

- account-signed device membership epochs;
- contact-visible epoch commitments or safety-state changes;
- per-device encrypted epoch-key distribution inside the account;
- rotation on device add/remove/recovery;
- local-only device labels/inventory;
- optional transparency/audit log for membership epochs.

The account-signed/global-membership interpretation of those ideas is rejected
by the M8-019 lineage correction. The accepted replacement uses independently
generated, domain-separated relationship-direction control keys plus
backend-private capable-grant checks and expected-head compare-and-set
serialization.

## Current M8-015 Implication

M8-015 should not blindly implement Signal-style per-device fanout until this
tradeoff is resolved.

Two viable paths remain:

1. Ship conservative Signal-style per-device fanout as the immediate live
   multi-device slice, while documenting device-count leakage as accepted
   first-slice privacy debt.
2. Pause implementation and define a smaller account-epoch established-route
   contract first, accepting that this is a larger protocol design problem but
   may better match sigRelay's identity model.

The account-epoch direction is promising enough to treat as a first-class design
track, not as a vague future optimization.

## 2026-07-01 Advisory Review Outcome

The M8-015 advisory review found account-epoch encryption viable but not ready
for immediate implementation. It is a protocol pivot, not a smaller variant of
the current CRDH fanout path.

Before this design can replace per-device fanout, sigRelay needs a normative
contract for epoch identity, contact-visible authentication, rotation authority,
per-device epoch-share distribution, ghost-device prevention, migration from
endpoint/CRDH/libsignal semantics, retained/listing/ack behavior, and
multi-device ratchet safety.

The recommended M8-015 immediate slice is therefore conservative established
per-device fanout with the privacy debt explicitly recorded, while keeping
account-epoch as a separate first-class follow-up design track.

The project owner accepted that timing on 2026-07-01: prove live established
multi-device delivery first, then run the account-epoch architecture track before
retained catch-up, history sync, contact/profile sync, recovery, or broader
multi-device protocol commitments make the per-device model expensive to unwind.

That timing is intentional. Live fanout should create a working baseline and
surface concrete integration problems. Account-epoch architecture should then
run as a gate before durable multi-device features entrench endpoint/lineage
assumptions throughout storage, ack, retention, recovery, sync, and product
language.
