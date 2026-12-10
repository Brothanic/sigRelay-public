> **Correction notice, 3 December 2026. This notice is not part of the signed text and changes no rule.**
> Everything below the line is unchanged from the text recorded with amendment A13b (summary SHA-384 starting
> `9774daa8`, full value in [decisions](../docs/decisions.md)). It describes a design. Some statements are too strong:
>
> - **Not built yet.** The prototype relay cannot handle first-contact requests, release new keys, remove a device or
>   exchange witness notes. First-contact limits are therefore not enforced. The prototype makes no security claim.
> - **Relay.** The tested path sends it encrypted messages. It holds its own TLS key. It sees who talks to whom,
>   when, message sizes and device counts. The storage list binds an honest relay. An operator could record more.
> - **Contacts.** They get no device list, but not identical traffic. A visible emergency removal reveals at least two
>   devices. Contacts with an established chat can tell when you are away once the supplied keys run out. Timing
>   after that can hint at device count. Reconnecting after losing the last control keys shows a key change. The
>   operator can reveal device information. Contacts can infer a block or chat deletion.
> - **Copied device.** "About a day", "about 8 days" and "about 2 weeks" are design goals with conditions, not promises. An old
>   receive key is kept until it has ended and its messages are processed or expire, at most through retention
>   after it ends while the device runs. An offline device delays deletion. A parked chat keeps its last key
>   while that key is current. Nothing that
>   a device can reach is protected while a thief controls it and it is still on the account.
> - **Removing a device** ends its access at a cooperating relay. Keys change later, chat by chat. Copied keys and
>   history are not affected. Automatic reconnection is not built. Until it is specified and tested, the design
>   requires a new-invitation notice for every chat that lost its last control keys.
> - **Deletion within one hour** is a rule for files the relay manages. No database has fully passed its test. Copies
>   held elsewhere and traces on disk can remain.
> - **Cryptography.** Post-quantum methods cover the operations the spec names, not everything. Formal checks cover
>   selected parts.
> - **Invitations.** The design relies on a trusted invitation link or QR code, checks by the sender's device,
>   and uncompromised endpoint keys.
> - **Proof of messages.** Ordinary chat carries no transferable sender signature. Relay records can still
>   link a stored message to the sending account. Screenshots and witnesses can provide other evidence.
> - **Retries.** After the original 24-hour send deadline a cooperating relay refuses new admissions. It may
>   still confirm an earlier acceptance through an authorized replay, and the message can arrive later. "Not shown twice" depends on saved data that is never rolled back.
> - **Expired sends.** The app says "Delivery unconfirmed. Retries stopped. Your message may still arrive.
>   Sending again may create a duplicate." See the [wording decision](../docs/decisions.md#decision-log).
> - **Witness notes (A6b, A8).** A note is dated by the device that signed it. It shows neither the exact arrival time
>   nor that a person read the message. A dishonest device can lie about the time. The relay can link an acknowledgement to the device
>   that sent it. A cooperating relay may keep that record until the covered messages' deadline, up to 30 days
>   from admission, or delete it earlier as the witness rules require. An operator could keep a separate record.
> - **First key change (A12).** The first slot is scheduled within 24 hours of opening a chat. Publishing and
>   device adoption can be later.

---

# sigRelay v2_dev_2: summary for the owner

Final candidate r6, 2026-11-10. The scope is what the prototype and the first two design stages need: message format,
encryption, the message path, the relay interface and the list of what the relay may keep. Other operational
topics are listed as "not yet specified", each with a deadline. The other model family (Sol) reviewed it over
six rounds; the last three (r4: two fixes; r5: your answers below; r6: shared invitations and profiles per
identifier) were accepted with no open findings.
You do not need to read `spec/v2.md`.

## Two words used here

- An **identifier** is what tells the server which account a message goes to. Today it is a random code; later it
  can also be an email address or phone number.
- An **invitation** is a package that gives someone an identifier, together with keys, so the server can neither
  read the first message nor swap in its own keys. You share it as a QR code or link.

## What signing means

- The format, the relay ("server") design and the relay's storage list become the plan the code is rebuilt against.
- Signing also assigns the spec's numbers, for development only (your answer to OQ-1).
- Contract changes your earlier decisions already called for take effect. Messages no longer carry signatures,
  so a contact cannot prove to a third person what you wrote, only that you have a chat (D5). The relay may keep
  messages for 1 to 30 days, your choice, default 7 (D2). Keys must be deleted on a schedule, not just "should".
  Bob's first reply is no longer committed to before the chat opens (D6).
- Nothing runs for real yet. Until the relay's checks are built and reviewed, normal builds reject every new
  number. The prototype may run earlier, with test accounts only.

## Amendment A4 (signed 2026-11-12)

Your decisions of 2026-11-12 on what "deleted" means for the relay, on invitation error text and the phone's
clock, and on the prototype machine, written into the spec, plus four small clarifications. Sol reviewed
it; it counts as signed under your standing rule that decisions you already made need no separate signature.

- **Deleted means gone from every file the relay and its database keep**, including the database's internal
  logs, at most **1 hour** after each deadline. This also covers old values the relay overwrote, such as
  counters. The 1 hour is the allowance you accepted; no database has yet passed the test for it, so the spec
  states no measured value. A faster test result does not lower it; changing the 1 hour comes back to you.
- **The disk itself is not wiped.** Someone with forensic tools could still recover deleted bytes from the
  disk. So every relay machine uses full-disk encryption (which protects a switched-off or discarded disk, not a
  running machine), and its unlock and recovery keys are never exposed together with that disk; nobody takes disk
  images or snapshots of a relay machine, and no text ever says relay data is "erased" or "wiped". This is looked
  at again before any non-local relay deployment.
- **The local prototype machine is exempt** from full-disk encryption and the no-snapshot rule while its relay
  holds only test accounts. The exemption ends before it holds any real user's account and before any non-local
  relay deployment, including on a remote machine we control. G-11 still requires a reviewed hosting decision
  before any non-local deployment.
- The database may keep a short technical note about each of the relay's own writes (which operation, when, by
  the relay itself) for the same 1 hour, only to run and recover its transactions, never anything about a user,
  device or chat, and nothing else of that kind.
- Each database is tested for this under its real settings, including overwritten values (timed from the
  overwrite), large values and a crash; a change to the settings means testing again.
- **One message for every invitation link that does not work** (expired, replaced, retired, never existed,
  damaged, or failing the phone's checks): "Invitation not found. It may have expired. Ask the person who shared
  it to send you a new one." It tells nobody more than the relay's answer already does. The phone still checks
  the expiry itself but allows 10 minutes for a wrong clock; the relay keeps the exact time. Only when the phone
  rejects an otherwise good invitation as expired by more than that does the app add "If your phone's date and
  time are wrong, correct them and try again." The app today still shows the old texts; this needs a small code
  change with tests before it can be relied on.
- Clarifications: a device's provisioning id is never taken as its device id, even if the bytes
  match; ordinary reading continues after the last position this device has dealt with, and a fetch
  waits at most one second for new messages (a live connection simply stays open); the number of the
  one invitation type already in use (0x8600) is now listed in the spec.

## Amendment A6 (signed 2026-11-21)

Your decisions of 2026-11-21, two points the manager settled and told you about, and seven of the eight small
byte-level fixes, in one amendment that you sign once. The eighth, which received messages a checkpoint covers,
needs more design and comes in a separate amendment (A6b) with its own signature.

- **Missed messages:** the notice keeps saying only how many messages this device missed, also with several
  devices. A spec section for history sync, backups and recovery comes right after multi-device.
- **Last management device:** any change that would leave none of your devices able to add and remove devices is
  refused, including removing the phone in your hand; give another device that right first.
- **Trial relay:** the multi-device trial uses test chats on our own machine with no backups; if the relay loses
  its data, the test accounts, devices and chats are set up again. Relay backup and restore need a reviewed design
  before any real user's account is on a relay.
- **Account-change records:** each is kept only as long as it is needed, mostly while the device is in use; a
  new-device notice stays available for 31 days, or until the account is deleted if that is sooner; no lifelong
  device history. How long old device-list entries are kept is settled with the device-removal design, before
  multi-device.
- **Connections:** phones connect straight to the relay; boxes that unpack the encryption are refused.
- **Unknown, removed or disabled devices:** a login attempt gets an answer of the same shape and size, in the same
  timing class, as for a real device, and fails later. That its encrypted part cannot be told apart without that
  device's own keys is an assumption about the chosen encryption, not something tests prove. The relay writes no
  secret for this to storage.
- **Byte-level fixes:** an index limit nobody reaches, released keys arrive with their release marker, the latest
  block or unblock wins (ordered by each action's recorded time), exact file-chunk details, the stamp inside
  request messages, one key label and sorted lists, and the link between checkpoints.

## Amendment A6b (signed 2026-11-21)

The eighth byte-level fix, signed on its own as you chose ("Sign A6, b later as A6b (Recommended)"): what each
device's checkpoint covers.

- Each of your devices signs a record of the entries the relay handed it, in unbroken runs: messages and the relay's
  key-release notes. A page of entries counts only if all of it passes the device's checks, and then it adds only the
  positions the record does not yet cover. A message counts as received when it arrives in such a page, even if the
  device cannot open it.
- A recorded position never changes: a later copy of a received entry adds nothing, and a position recorded as skipped
  stays skipped even if the entry arrives later. If the relay skipped a position, the record breaks there; that says
  nothing about why.
- A device keeps what it received safely until it has signed it, also across a crash or restart.
- The relay must hand over, in order, every message it still holds for the device, including the backlog when a
  device starts listening, and must not skip past a message it is still saving.
- A message that can otherwise be read but that no device recorded in time is still delivered and, as the spec
  already says, shown with "your devices couldn't confirm when this arrived" in message details.
- The rules were checked in a small formal model before the text was written. Each weakened version we tested broke
  the property it protects. The checks are bounded (one device, small cases), and progress was checked only with two
  messages.

## Amendment A7 (signed 2026-11-25)

You chose option 1, “Keep until messages expire,” and answered “I'm fine with option one.”
The amendment records that decision following cross-family review.

When you remove a device, it loses relay access immediately. The relay must keep only the proof of that device's
key change that your other devices need to verify messages it covers. Only those devices can fetch the proof,
and only for that verification. The relay deletes it once they have consumed it or the covered messages reach
their deadline, whichever comes first. The existing one-hour storage cleanup bound applies.

- **Manager clarifications (2026-11-25).** For an active device's key binding the relay keeps just its newest
  certificate and deletes the replaced one from that binding. The witness proof counts as consumed once every
  remaining device entitled to verify those messages has saved it durably. The relay deletes the proof early if
  nobody can use it or no covered message is still live. It keeps only the extra data needed to check who can
  use the proof and when to delete it. Amendment A8 below defines how devices fetch the proof and confirm that
  they saved it.
- **Small fixes that preserve behaviour.** Put the padding inside encrypted account data (SA-SOL-02), list both
  invitation exceptions (SA-SOL-07), follow the field sizes in the exact layouts (SA-SOL-19), name the login
  challenge's schema exception (SA-SOL-20), and limit empty pages to fetch answers (SA-SOL-03).

## Amendment A8 (signed 2026-11-26)

You selected “Approve A8 (Recommended)” at 09:50 UTC after reviewing this summary.

Each day your devices change their keys and leave a signed note with the service, so your other devices can later check when messages arrived.

A8 lets your other devices collect those notes during normal syncing and tell the service once they have saved them. The service ends each note's use once all your devices that need it have saved it, or earlier when nobody can use it or the messages it covers expire. A device's current key record may still keep the same certificate. A key change still succeeds if no note could be published.

As you decided on 25 November, this also works after you remove a device, and the removed device gets no access back.

The service briefly knows which of your devices saved which note. Someone watching the network could roughly guess how many devices you have. Your contacts see nothing, and the app shows no new messages.

Fully confirming arrival times still needs a separate follow-up change. Until then, messages that can't be checked keep showing "your devices couldn't confirm when this arrived".

## Amendments A9 (RECV-STALL) and A10 (QUARANTINE-RESUME), signed 2026-11-26

- If this device can't accept a message, it shows a notice at that spot and keeps receiving later messages. Where a fix is possible it checks again for a limited time (for a message type the app doesn't know yet, once after you update). The usual "missed N messages" count stays.
- A corrected copy that arrives later is placed where it belongs, marked "arrived late" with when it was sent and when it actually arrived, and counts as a new unread message with a notification. A server can hold one message back and hand it over later, which is why it is marked "arrived late".
- A chat keeps receiving when copies that need a corrected version from the server fill storage. The app drops their original bytes under pressure and keeps a small record so it can still check for a corrected copy. If even those records fill up, the oldest check ends and the app keeps a notice. Successfully recovered messages still appear as new and are marked “arrived late.”
- Messages in a format this app cannot read yet need the original copy. As soon as the first such message is saved, the app marks it in the chat, shows “Update the app to read new messages” at the top of the chat, and marks the chat once in the main conversation list. The update reminder stays while any saved copy can still be recovered. Repeats do not mark the chat again. This happens entirely on your device. Receiving in that chat pauses only if these copies fill storage, with the message “Update the app to keep receiving.” A compatible update can still recover them for up to about 30 days, sometimes less. Newer messages can expire on the server while the chat is paused. The app shows the date by which space is due to free up on its own if you wait. That can be several weeks away. Receiving resumes by itself once space opens and the chat is otherwise ready. The prompt can appear before a compatible update is available. You can wait or clear the saved copies.
- You can choose **Clear and resume without updating**. Before you confirm, the app shows exactly how many saved copies it will give up and warns separately that an update cannot recover those copies once cleared. Already received messages stay.
- Each chat keeps up to 256 notices in their original places. Bursts within five minutes become dated lines. Notices next to each other can be shown on one line even if they are far apart in time, while the app still keeps their individual places until it runs out of room. When it folds notices to make room, it folds those the server can manufacture first and keeps a dated summary. This changes the earlier decision to preserve every individual position even when notices were shown together. The separate “This device missed N messages” count remains as before.
- Receiving in a chat still stops when copies in a newer format fill storage, keys or control information are missing, this device was removed or lost access, a key label is damaged, the chat is frozen, or the device itself runs out of storage. The server can tell that receiving in a chat has stopped and when it starts again, which may hint at when you chose to resume. Requests for corrected copies can also tell it which messages this device couldn't accept. It never receives a clear command or a list of cleared copies, and the check after an update happens only on the device.

## Development formats before the first release

This build keeps your account when it can read the stored format. If it cannot, your data stays on this device until you choose to reset it. Reset erases local keys, history, pending sends and saved copies awaiting an update. A compatible app update can still recover a saved message under the existing receive rules. An incompatible test relay database also requires an explicit operator reset.

## Amendment A12 (errata)

A new chat's first key change now always comes within 24 hours.

## What the spec does, and the conditions

- **One identity, many devices, contacts should not be able to count them.** Contacts see the same bytes and
  sizes whether you have one device or twenty, and nothing your contacts receive contains a device field or
  device list. Your own devices and the relay use device identifiers only for login and your account's
  private records. This is a design goal backed by partial models and simulations, not a complete proof.
  Exceptions: an emergency "remove now" shows you had at least two devices; after an absence longer than your
  key supply (default 7 days) timing can hint at your device count.
  People you have a chat with can also tell you are away once your key supply runs out: their new messages
  wait on their phone until you are back.
  If you lose your last full device, reconnecting your chats shows your contacts a key change.
- **The relay never reads messages or holds private keys.** It forwards encrypted data. It does know who talks to
  whom, when, and how many devices you have.
- **Every item the relay stores is listed, with its reason and how long it may stay.** Anything not listed is
  forbidden: no access logs, no IP addresses on disk, no device recorded against a message, no phone numbers or
  email addresses, and **no backups** of any kind for now. A relay with real users records nothing more about
  itself than a few local totals; extra logging is only for development builds with test accounts, and debugging
  a live relay follows the same rule. A dishonest operator can of course ignore the list.
- **Post-quantum encryption throughout**, with the algorithms you already accepted.
- **Keys change daily** (you accepted this design instead of a per-message ratchet). A message all your devices
  read cannot be decrypted from a device stolen later after about a day (offline device: retention plus a day),
  only while devices run and delete keys on time and the chat's daily keys continue; a chat that ran out of keys
  during a long absence has no such limit until you are back (for a contact with automatic restart turned off,
  until you write to them). A thief who silently copied a device loses new messages after about 8 days with the default 7-day key supply, and later with a longer supply
  setting (control keys about 2 weeks if the relay helps). This needs your devices to keep running
  and the chat to continue. Messages already saved on the copied device stay readable to the thief.
  Nothing is promised while an attacker controls an enrolled device.
- **Removing your last full device**, for example a stolen phone, works at once. If another of your devices can
  still renew chat keys, the app tells you by when to log in on it to keep receiving messages. If none can, the
  app tells you when the current keys run out and asks you to set up a device with full keys. It then reconnects
  each chat automatically through a request sent inside that chat. You and your contacts see a key-change notice
  and compare codes again if you had verified each other. A chat that does not reconnect needs a new invitation.
  Keeping the same chats instead needs the planned control recovery.
- **App, store and website text** describes only what was built and its conditions. It never calls sigRelay
  "secure", "unhackable" or similar, and never uses terms such as "forward secrecy" or "self-healing". All of it
  is checked against the spec before any release.
- **A message is not shown twice** because of a lost confirmation and a later retry, even if the relay misbehaves.
  The app may retry for up to 24 hours from the first actual send; after that the relay accepts no copy, and your
  phone refuses any copy more than 31 days past that point and remembers each message it received until then (ids
  and a short fingerprint, no text; kept on the phone). This holds as long as the phone's stored data is not
  rolled back; a phone clock set far ahead can make it miss late messages, never show one twice.
- **Blocking and deleting a chat stay invisible to the other person**; a small, accepted timing residual remains.
- **A message is at most 32 KiB; text at most 16 KiB inline.** Longer text, files and pictures go through a
  separate encrypted file store built right after basic messaging works, before day-to-day use.
- **First contact.** For now each account has one identifier, and you give it out as an invitation (QR code or
  link). The code holds a short pointer; opening it stays on the phone, and the app fetches and checks the
  invitation only when the first request is sent. The invitation can carry your name and the first request the
  sender's name; each is saved automatically and shown as "says they are ...", because nobody checked it. Neither
  is stored readable on the relay. A first request can carry text, and the relay limits how many requests one
  account sends per minute and per hour, across all its devices.
- **The relay stays replaceable** behind a small fixed interface, so another backend can be compared
  once one qualifies (D3); SpacetimeDB is out for now (decision 2026-11-12). **Live streams** are only
  a reserved slot.

## What it does not promise

- No hiding of who talks to whom, or when, from the relay; no hiding of timing or sizes from a determined observer.
- A dishonest relay can reveal your device count, presence or blocking to contacts, refuse delivery, or link
  stored messages to your account (accepted earlier).
- **No relay backups yet:** if the relay loses its database, retained messages, accounts and devices are gone,
  and accounts, devices and chats must be set up again. Backups come back only with a reviewed design.
- **Deleted relay data is not wiped from the disk** (A4 draft): it is gone from the relay's files within an hour
  of its deadline, but forensic recovery from the disk is not ruled out.
- A new device reads only messages sent after it joined, normally from the next day's key. Older
  history could come only from a future history sync or backup between your own devices (planned right
  after multi-device, A6). The notice about missed messages says only how many this device missed,
  not whether another of your devices read them.
- An invitation that "stops working" (you made a new one, retired the identifier or deleted the account) then
  looks expired to anyone who uses it; that cannot take back keys someone already has. Blocking a person stays
  invisible.
- No groups, no delivery or read receipts for contacts, history backup, recovery of old chats, push
  notifications or remote wipe. History sync, backups and recovery get their own spec section right after
  multi-device (A6).
- The formal proofs cover separate pieces within stated limits; they are not one proof of the whole system.

## Not yet specified (each must be decided before the point named)

Relay backups (before a relay must survive data loss, and before real users); the exact screens when a message is
not delivered within 24 hours, following your direction (shown as not delivered, "send again", warning that it may
arrive twice; before day-to-day use); history sync, backups and recovery (a section right after multi-device, A6);
the file store details (before it is switched on); the exact bytes of a device removal (before removing a device is
switched on, and before multi-device); hosting-provider logs
and, with A4, deleted-data leftovers on hosted disks (both before any non-local relay). **New, before production:** several identifiers per account (for example work,
friends, one-off); email addresses and phone numbers as identifiers; the server supplying keys when someone has no
invitation (trusted on first contact, so the app later asks you both to compare codes); identical-looking answers
with fake keys for identifiers that do not exist, so nobody can test whether an account exists; those keys change in exactly the same
way for real and made-up identifiers and never show whether you are online; and two separate actions, "new invitation" (new keys, old invitations stop working, identifier kept) and "retire identifier";
invitations that last as long as you choose, so one invitation can be shared with a whole group such as work
colleagues (today's limit is 7 days), with keys renewed in the background without breaking it; and an
optional profile per identifier (for example your full name on the work identifier, a nickname for friends),
chosen when you write first too, never readable on the relay. The
current design leaves room for all of these: they add to what is built now without changing it.

G-13 (V2-GATE-014) comes before multi-device and before relying on extra proof from another device to confirm when
a message arrived. A device can save a key-change note earlier. Confirmation needs the complete verified proof.

## Your answers (2026-11-10)

**OQ-1. Who assigns the numbers?** Signing the spec assigns them, still for development only. The manager handles it.

**OQ-2. What may we say about security?** You accept the daily-key design instead of a per-message ratchet, which
stays under watch. App and website text describes built features and their conditions only, with no "secure"
claims and no technical terms such as "forward secrecy", and is checked before every release.

**OQ-3. What may the relay record about itself?** Only what it needs to run correctly: a fixed list of totals,
kept on the machine, no crash reports leaving it. More only in development builds with test accounts. Debugging a
relay that has real users follows the same rule.

**OQ-4. How does an invitation fit in a QR code?** The QR code or link holds a short pointer; the app fetches and
checks the invitation when the first request is sent. One identifier per account for now; the identifier features
listed above come before production.

**OQ-5. How does Bob see who is asking?** An optional name in the invitation and in the first request, saved
automatically and shown as "says they are ...". A fuller encrypted profile card (later with a picture) comes
after basic messaging. Nothing of it is stored readable on the relay.

**OQ-6. Which message types come first?** Text plus files, pictures and long text now; replies, edits, deletion
and reactions later. (Files, pictures and long text work only in the development prototype until the file store
is designed and passes its gate, G-4.)

**OQ-7. What does a newly added device receive?** The authentication secrets it needs to read from the next daily
key, but no message keys or history. Older history only from a future backup. (A6 adds a future history sync; see above.)

**OQ-8. How long does the app keep trying to send one message?** 24 hours from the first actual send. Afterwards
(if no result is known by then) the app shows the message as not delivered and offers "send again"; a resend is a
new message and may arrive twice if the first one did arrive, and the app says so.
