# M8-011 — ReDev account access product model

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-010-define-transitive-paired-device-authority
- **Depends on:** M8-009, suspended M8-010 draft review
- **Unblocks:** revised trusted-device enrollment, credential-based account access planning, controller-pairing planning, and future implementation tasks
- **Multi-Agent:** required
- **Created:** 2026-06-23
- **Updated:** 2026-06-25

## Why This Task Exists

M8 successfully built important account-authority substrate: explicit
`user_device` grants, protected authority storage, credentialless
trusted-device enrollment, and a minimal disable escape hatch.

However, the M8-010 discussion exposed that the project does not yet have a
clear product model for account access. Terms such as "pairing", "login",
"add device", "use existing account", and "recovery" were being used too
loosely. That made the next implementation task easy to steer into random
capability work instead of a coherent account-access experience.

This task pauses implementation and defines the product/security model before
more trusted-device or credential work continues.

## Working Vocabulary

### Credentialless Trusted-Device Enrollment

User-facing wording:

- `Use existing account from another device`
- `Add this device using a trusted device`
- `Add trusted device`

Meaning:

- the user has an existing trusted sigRelay device;
- the new device becomes a user-owned trusted device through approval by an
  existing trusted device;
- this is the current M8 mechanism for using the same account on another device;
- it is not normal credential login;
- it is not recovery after losing all trusted devices;
- it is not controller pairing.

This is a special path, not the intended long-term common path. It exists now
because sigRelay currently has no password, passkey, server session, or recovery
credential.

### Credential-Based Account Access

User-facing wording is not chosen yet.

Meaning:

- the user can access an existing account on a new install using credentials
  such as password, passkey, recovery key, or another explicit recovery factor;
- this is the intended normal/common account-access path in the long run;
- because sigRelay must not make the server owner of readable history or private
  keys, credentials cannot simply unlock server-held plaintext account data;
- credentials may authorize or decrypt only deliberately recoverable state.

Initial target under discussion:

- recover account authority;
- recover account identity/profile/contact-alias state;
- enable the new device to send and receive going forward;
- optionally catch up on retained encrypted server messages still inside the
  bounded retention window where protocol state allows it;
- do not promise old local readable history, local-only contacts, old message
  sessions, or request-inbox private keys unless a later encrypted backup/sync
  design explicitly provides them.

### Pair Controller

Meaning:

- The development manager/tool integration or another external actor receives scoped
  visible authority;
- the actor is not a full user device;
- permissions are capability-scoped, revocable, auditable, and likely require
  per-action confirmation for sensitive actions;
- this should use "pairing" language more naturally than user-device login.

### Recover Account

Meaning:

- regain some account access when no trusted device is available;
- not implemented yet;
- must define what is recoverable and what remains lost;
- should likely share primitives with credential-based account access, but the
  product semantics are different from adding a device when one is still
  available.

## Current M8 Reality

Completed or mostly completed:

- M8-002/M8-004: existing-device account-authority `user_device` grant
  foundation.
- M8-003/M8-006: protected local authority/protocol/request-inbox storage
  foundation for Class A+B state.
- M8-007/M8-008: credentialless trusted-device enrollment, historically
  described in those tasks as account-authority-only second-device pairing.
- M8-008A/M8-008B: validation support and stale add-device recovery.
- M8-009: minimal enrolled/trusted-device disable escape hatch.

Important limitations:

- M8-008 enrollment is account-authority-only.
- A newly enrolled device is not honestly "logged in" in the full product sense
  if it cannot participate in messaging going forward.
- Message reachability, endpoint/request-inbox fanout, contact/history sync, and
  credential-based recovery remain unresolved.
- Server-retained ciphertext is bounded catch-up input, currently documented as
  7 days, not a readable-history archive.

## ReDev Questions

1. What is the minimum honest definition of a logged-in sigRelay device?
2. For credentialless trusted-device enrollment, what must be transferred,
   generated, or registered before the new device can be called logged in?
3. What account identity/profile/contact-alias state should be recoverable via
   credentials?
4. What is the first credential-based account-access target: authority only,
   authority plus profile/contact aliases, future messaging, bounded retained
   ciphertext catch-up, or something else?
5. How does credential-based access avoid server-readable history, private-key
   custody, account-existence oracles, and recovery-status leaks?
6. How should user-facing language distinguish:
   - using an existing account from another trusted device;
   - signing in with credentials;
   - recovering with no trusted device;
   - pairing a controller?
7. Which parts of M8-010's suspended capability discussion should be kept,
   discarded, or deferred after the product model is clear?

## Decision Brief — 2026-06-24

### Recommended Product Model

Use four separate account-access modes:

1. **Create account**
   - First install creates a new generated sigRelay account.
   - No phone, email, password, credential login, recovery, or synced device
     graph is implied.

2. **Use existing account from another trusted device**
   - This is the current M8 credentialless trusted-device enrollment path.
   - It should become a real logged-in user-device path, not stay permanently
     account-authority-only.
   - It requires an already trusted device and therefore is not recovery.

3. **Sign in / recover with credentials**
   - This is the intended normal long-term account-access path.
   - It uses a password, passkey, recovery key, or equivalent credential.
   - It must recover only explicitly designed recoverable state, not imply
     server-readable history, server-held private keys, old local contacts, or
     old local readable history.

4. **Pair controller**
   - This is for the development manager/tools and other external actors.
   - It is capability-scoped, visible, revocable, auditable, and not a user
     device.
   - It should keep "pairing" language more naturally than user-device account
     access.

### Minimum Honest Logged-In Device Definition

A sigRelay device should be called logged in only when it has all of these:

- account identity and local profile/current-account state;
- an enabled `user_device` account-authority grant with normal user-device
  capabilities;
- protected local authority state for that grant;
- device-owned messaging/protocol state needed to send and receive going
  forward;
- a published or otherwise registered reachability path for future messages and
  first-contact requests;
- enough local state to render the account as usable without depending on the
  approving device staying online.

Logged in does **not** require:

- old readable message history;
- old local contacts or local nicknames;
- old request-inbox private keys;
- old established-session private state;
- server-readable plaintext backup;
- ability to recover after all trusted devices are lost;
- controller authority.

This means M8-008's account-authority-only joined state is an important
substrate checkpoint, but it is not a final logged-in product state.

### Recommended Path

Proceed with a **trusted-device enrollment completion path** before designing
credential login in detail.

The next implementation sequence should make `Use existing account from another
trusted device` finish as a normal trusted device by adding the missing
reachability/messaging pieces:

- joining device creates and protects its own protocol/request-inbox material;
- backend stores device-specific reachability/public material without exposing a
  public device graph;
- future inbound routing/fanout includes enabled trusted devices without leaking
  device inventory to senders;
- request-phase behavior remains non-enumerating and sink-shaped for private
  denial states;
- existing retained ciphertext may be used only as bounded catch-up input where
  protocol state allows it;
- old readable history/contact sync remains out of scope.

After that, define credential-based account access/recovery as a separate
milestone or later M8 track. Its first target should be:

- recover account authority;
- recover account identity/profile/default contact-alias state;
- allow future send/receive after new device setup;
- maybe catch up retained encrypted server messages still inside the bounded
  retention window when decryptable;
- not recover old local readable history, local-only contacts, old sessions, or
  request-inbox private keys unless a later encrypted backup/sync contract
  deliberately provides them.

### M8-010 Disposition

Keep from the suspended M8-010 draft:

- normal trusted devices should not feel like half-devices forever;
- transitive trusted-device management authority is a reasonable product
  default once the device is genuinely logged in;
- capabilities must be explicit, not "same as main device" as a vague blanket;
- private authenticated device management and disable semantics remain needed;
- accepted devices are independent trusted devices, with lineage retained only
  for audit/race handling.

Discard or supersede from M8-010:

- "paired-device" as the future-facing name for user-owned devices;
- any implication that account-authority-only enrollment is full login;
- any implementation sequencing that expands transitive capabilities before the
  logged-in-device model is settled.

Defer:

- full synced device inventory UX;
- contact sync;
- readable history sync or encrypted backup;
- credential login/recovery implementation;
- controller pairing implementation;
- remote wipe/logout claims.

### Viable Alternatives

**Alternative A — Keep trusted-device enrollment authority-only for now**

- Smaller next slice.
- Avoids immediate protocol/fanout work.
- Bad product fit: users would still "add account" and land in a not-quite-
  logged-in state. This preserves the exact confusion M8-011 exists to remove.

**Alternative B — Credential login/recovery first**

- Aligns with normal user expectations for new installs.
- Much larger security surface: password/passkey/recovery ceremony, account
  existence oracles, anti-abuse, credential storage, recoverable-state contract,
  and key-loss semantics all arrive at once.
- Not recommended before the device-owned reachability model is clarified.

**Alternative C — Owner/admin device hierarchy**

- Gives stronger control over which devices may add or disable others.
- Adds surprising product behavior and forces users to remember which old phone
  is the "real" one.
- Not recommended unless the project owner explicitly wants an admin-device model.

### Required Project owner Decisions

1. Accept or reject the minimum logged-in-device definition above. **Accepted
   by the project owner on 2026-06-25.**
2. Choose whether the next post-M8-011 implementation track is trusted-device
   enrollment completion, credential login/recovery, or another direction.
   **Trusted-device enrollment completion accepted by the project owner on
   2026-06-25.**
3. Decide whether normal logged-in trusted devices should eventually receive
   transitive device-management authority by default, with explicit capability
   limits and honest copy. **Accepted by the project owner on 2026-06-25 as a properly
   separate capability enabled by default only when a trusted device is fully
   logged in.**
4. Decide whether credential-based access should initially target authority +
   profile/contact-alias + future messaging only, leaving history/contact sync
   for a later encrypted backup/sync design. **Accepted by the project owner on
   2026-06-25.**

### Decision Updates

- 2026-06-25: the project owner accepted the minimum honest logged-in-device
  definition from the 2026-06-24 decision brief.
- 2026-06-25: the project owner accepted trusted-device enrollment completion as the
  next implementation track, because it also establishes the logged-in-device
  basis credential-based access will need later.
- 2026-06-25: the project owner accepted transitive device-management authority as an
  explicit, separately modeled capability that is enabled by default for normal
  trusted devices only once they are fully logged in.
- 2026-06-25: the project owner accepted the first credential-based access/recovery
  target as account authority plus profile/contact-alias state plus future
  messaging, with readable history sync and broader contact sync deferred to a
  later encrypted backup/sync design.

## Proposed ReDev Outputs

- Account-access vocabulary and UX contract.
- Logged-in-device minimum definition.
- Credentialless trusted-device enrollment claim boundary.
- Credential-based account-access/recovery first target.
- Revised task sequence after M8-011.
- Explicit list of suspended M8-010 claims that are rejected, kept, or deferred.
- Validation themes for account access, non-enumeration, retained ciphertext
  catch-up, local protected storage, and debug/release boundaries.

## Out of Scope

- Implementing credential login, password recovery, passkeys, or recovery keys.
- Implementing message fanout, contact sync, history sync, encrypted backup, or
  controller pairing before the redev decision.
- Treating M8-010 as already-approved implementation scope.

## Exact Next Step

Run the M8-011 redev conversation with the project owner. Use advisory agents only after
the vocabulary and product questions are explicit, and treat agent output as
review input rather than decision authority.
