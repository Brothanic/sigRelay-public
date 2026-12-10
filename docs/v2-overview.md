# v2 design overview

This overview describes the signed v2 design for the prototype and the first two design stages.
Implementation and qualification are in progress. See the [protocol specification](../spec/v2.md)
for the normative rules and [the task board](../project/board.md#open-work) for implementation
status.

## Account and message design

An invitation link or QR code carries a short pointer. In the design, when the sender starts a
request, the client fetches and validates invitation material and encrypts the request for the
recipient. This relies on a trusted pointer and uncompromised endpoint keys. Email and phone lookup
remain deferred.

Signing made the design the plan for the rebuild and assigned its protocol numbers for development
use only. Ordinary chat messages omit
transferable signatures over their text. Specified control objects use hybrid signatures. Local
prototype builds already run with test accounts, subject to the development profile and release
gates.

The multi-device design aims to keep device count out of contact-visible fields and sizes. Bounded
analyses cover selected scenarios. A visible emergency removal shows contacts that at least two devices
existed. Once the supplied keys run out, contacts with an established chat can tell that you are away.
After that, timing can also hint at your device count. Reconnecting after losing the last control keys
shows contacts a key change. A dishonest relay can reveal device information directly.

The design keeps message plaintext and chat decryption keys on devices. The relay handles ciphertext
and sees routing, timing, sizes and device metadata. The spec lists what a complying relay may keep.
An operator could record what the service sees. The relay also holds its own TLS key. The design
puts service-signing keys in isolated signers.

## Retention, cryptography and retries

Signed A4 sets a one-hour limit for prohibited residual data in relay and engine files after its
deadline. PostgreSQL prototype testing covers a narrower set of cases. No storage engine has a
reviewed pass for the full cleanup bound. Freed-media remnants are outside the file-level bound,
and the spec requires deployment safeguards.

The design uses hybrid classical and post-quantum primitives for specified encryption and
authentication operations. The design schedules daily receive-key changes while supplied keys last.
The prototype relay has no operation to release those keys yet, and the prototype makes no security
claim. A device keeps an old receive key until it has ended and its messages are processed or expire,
up to the retention period after the key ends while the device runs.
A parked chat can stay on its last key. A device that is off delays deletion until it runs again.
Someone with the matching secrets can still open captured messages. After a one-time copy, later
messages may become private again once devices adopt fresh keys the thief never obtained. There is
no guaranteed date. While a thief controls a device that is still on the account, nothing that device
can reach is protected.

A proposed, unsigned rule would make a cooperating relay switch one side's sending settings when it
records the planned change in both message queues together. While publishing keeps failing, the old
settings remain current, and other send checks still apply. The prototype lacks the check and the
release path.

The design stops retries at the original deadline. A cooperating relay may still confirm an
earlier acceptance through a valid replay, and the message can arrive later. Duplicate suppression
on a device depends on its saved state and clock. A manual resend can duplicate the message.
The design sends no block or chat-deletion notice to the contact. Timing or the operator can still
reveal the change. First contact uses invitation pointers and self-asserted names. The prototype
relay cannot handle first-contact requests yet, so their limits are also pending.

## Backends and verification

Both the reference engine and the PostgreSQL prototype sit behind a common interface. The spec
preserves the two-backend comparison requirement. The team ruled out the pinned SpacetimeDB
candidate in November and deferred the comparison. Live streams are a reserved extension.

The project has bounded Kani checks for selected structural decoder properties. Before A6b was
written, its checkpoint rules were checked in a small bounded model kept with the development
records. Neither establishes whole-system security or platform correctness.

## Signed amendments

The amendments describe requirements for the prototype’s successor. Implementation status varies.

A6b specifies what a device checkpoint covers. Under A7, a cooperating relay ends a removed device's
access when the removal is committed. Keys and history already copied survive removal. Changes to
each chat's receive, message-authentication and control keys have their own cutoffs. A8 specifies how
remaining devices collect and acknowledge retained witness evidence. With the complete verified
proof, a device can check that an eligible device signed a record of the exact message, dated
before a cutoff. That date comes from the signing device's own clock. The prototype relay cannot
remove devices or exchange witness notes yet. The exact device-removal encoding is still unspecified,
and full witness qualification remains open.

For removal of the last device that can renew chat keys, the owner approved
this interim notice while automatic reconnection is still pending design and
qualification under V2-DEV-026(b). The development app has no device-removal
screen.

> This is your last device that can renew chat keys. Your chats can receive messages until [date and
> time] at the latest. To reconnect a chat, set up a device with full keys and share a new invitation.
> You and your contacts will see a key-change notice.

If you previously compared verification codes with a contact, compare them again
after reconnecting.

A4 specifies the generic invitation error and conditional clock hint. Check current UI behavior
against the implementation and its tests.

Signed [A9 and A10](../spec/v2-summary.md#amendments-a9-recv-stall-and-a10-quarantine-resume-signed-2026-11-26)
cover durable receive progress and recovery after messages are held for a compatible update.

The signed [A11 amendment](../spec/v2-summary.md#development-formats-before-the-first-release)
covers incompatible development formats before first release.

Signed [A12](../spec/v2-summary.md#amendment-a12-errata) records the relay rate ceilings and
refusal layers and puts a new chat's first key change within 24 hours
([spec §21D](../spec/v2.md#21d-a12-owner-decisions-2026-11-30-informative)). Signed A13a and A13b
cover the remaining audit decisions, including paused chats with automatic restart, last-full-device
removal and re-establishment, the "Add this device again" prompt, sibling-proof qualification and
identifier lookup privacy ([spec §21E](../spec/v2.md#21e-a13b-owner-decisions-2026-11-30-informative)).
