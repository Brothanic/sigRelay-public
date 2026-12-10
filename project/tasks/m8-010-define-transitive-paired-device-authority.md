# M8-010 — Define transitive paired-device authority

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-010-define-transitive-paired-device-authority
- **Depends on:** M8-009
- **Unblocks:** none; M8-011 superseded this draft
- **Multi-Agent:** required
- **Created:** 2026-06-12
- **Updated:** 2026-07-22

## Why This Task Exists

M8-008 intentionally makes paired devices non-transitive: a paired device can use the account, but cannot add another trusted device. The project owner accepts that for the first slice, but the product should eventually support transitive paired-device authority through an explicit design rather than an accidental capability leak.

## Suspension Notice — 2026-06-23

This task is **not a usable implementation contract**.

It captured a narrow capability discussion before the broader account-access
product model was re-opened. The project owner and the development manager later concluded that the
project was missing a clear vocabulary and vision for:

- credentialless trusted-device enrollment;
- normal credential-based account access;
- controller pairing;
- account recovery;
- what "logged in" means in sigRelay.

Do not implement from this task directly. Treat its later contract sections as
discarded draft material unless M8-011 explicitly re-adopts a point after the
account-access redev.

## Scope

- Define whether and when a paired `user_device` may receive `account.authority.user_device.add`.
- Decide whether transitive authority is automatic, opt-in during pairing, local-only policy, or a separately granted capability.
- Define UX language and warnings for granting the ability to add more devices.
- Define interaction with minimal disable/revoke semantics.
- Extend validation for authority chains, replay, least privilege, and non-enumerating failures.

## Out of Scope

- Implementing transitive authority before the first account-authority-only pairing slice is proven.
- Recovery, password login, controller authority, or public device inventory.
- Message/history/contact sync.

## Historical Next Step

Proceed to M8-011 account-access product-model redev. Do not implement
transitive trusted-device management authority from this task.

## Closure - 2026-07-22

M8-011 completed the required account-access redev and superseded this draft.
The accepted direction is an explicit, separately modeled device-management
capability enabled by default only for fully logged-in normal trusted devices.
No implementation may use the discarded M8-010 draft sections as an accepted
contract. Any future implementation scope must come from the later accepted
account-access and DeviceSet contracts.

## Exact Next Step

None. This task is complete as a superseded draft record.

## Starting Decision Input

The project owner's current product direction is that newly paired `user_device`
grants should default to the same capability level as the first/main device,
including the ability to add more trusted devices.

Reasoning:

- normal users expect a signed-in trusted device to have full account access;
- hidden missing controls or greyed-out flows create confusing product behavior;
- convenience versus security is a real tradeoff, not something the product can
  pretend away;
- the preferred first mitigation is transparency and control: visible trusted
  device inventory, clear pairing copy, new-device messaging, and working
  disable/revoke semantics;
- stronger confirmation such as biometrics/local re-auth may be added later if
  fully capable device pairing needs additional ceremony.

## Current Checkpoint

- M8-009 minimal trusted-device disable/revoke is implemented, committed, and
  dogfooded with Android owner-side disable plus Windows disabled-joining
  finalization proof.
- Branch `task/m8-010-define-transitive-paired-device-authority` is active.
- This task is a contract/design slice, not implementation.

## Multi-Agent Plan

Multi-agent review is required because this task changes account-authority trust
propagation and user-visible device-management semantics.

Planned agents:

- **Product/UX contract reviewer:** evaluate default full-capability pairing,
  user expectations, pairing copy, device inventory, notifications/messages, and
  future stronger-confirmation seams.
- **Protocol/security reviewer:** evaluate capability semantics, authority
  chains, replay/idempotency, disabled-grant behavior, non-enumerating failures,
  and least-privilege tradeoffs.
- **Adversarial reviewer:** look for ways automatic transitive authority could
  cause account takeover, confusing revocation semantics, public/private device
  inventory leaks, or accidental controller/recovery expansion.

Agents are advisory and read-only. The development manager will reconcile their findings into the
task file/docs, then update board state and commit only after manager-side review.

## Progress Log

### 2026-06-23 — Started

- The project owner approved starting M8-010 after M8-009 dogfood evidence was committed.
- Updated board/task state and recorded the project owner's product direction:
  convenience should win for normal trusted-device capability, while the
  security tradeoff must be made visible and controllable.

### 2026-06-23 — Review Pass

- Native local agent tooling subagents for product/UX, protocol/security, and adversarial
  review hit `Native hook relay unavailable` before file reads. Their results
  were treated as blocked or ungrounded advisory notes, not completed reviews.
- A local coding-agent fallback was attempted. The original harness settings are in private development history.
  completed repo-grounded read-only product/UX and adversarial/security reviews.
- Reconciled result:
  - usability direction is accepted for normal trusted-device management
    authority;
  - "same as main device" is too broad unless narrowed to explicit capabilities;
  - transitive authority must not imply recovery, login, controller authority,
    synced contacts/history, public inventory, or debug grant management;
  - owner-visible inventory must be private and account-authority authenticated,
    not public/safe-inspector-visible;
  - disable semantics for authority chains must be normative now, not deferred.

### 2026-06-23 — Closed

- M8-010 selects transitive-by-default normal trusted-device management authority
  for paired `user_device` grants.
- The propagated capabilities are explicit:
  `account.authority.user_device.add`,
  `account.authority.user_device.disable`, and a private account-authority
  device-inventory capability defined by the implementation task.
- The M8-009 local-only disable escape hatch becomes the stepping stone toward
  private authenticated account-wide device management.
- Accepted child devices are independent trusted devices; lineage is retained
  for audit/UX/race handling, not as a permanent authority leash to the original
  device.

## Normative Contract

### Product Decision

Newly paired `user_device` grants are transitive by default for normal
trusted-device account authority and device-management authority.

In M8-010, "transitive" means:

- a newly paired user device receives the normal trusted-device management
  capability set by default;
- that device can add another trusted device through the same owner-approved
  pairing ceremony;
- that device can see and disable trusted devices through private,
  account-authority-authenticated device-management flows;
- this is intentional product behavior for usability, not an accidental
  capability leak.

In M8-010, "transitive" does **not** mean:

- password login;
- reusable session login;
- account recovery or restore after all devices are lost;
- controller authority;
- delegated sending;
- public or safe-inspector-visible device inventory;
- copied message history;
- copied contacts;
- endpoint/request-inbox reachability;
- protocol or request-inbox private-key transfer;
- remote wipe, logout, synced device-list management, or backend account reset.

The product stance is:

- trusted devices should behave like real trusted devices for normal account
  authority;
- the security tradeoff is acknowledged explicitly;
- transparency, clear copy, private management surfaces, new-device messaging,
  and disable semantics are the first mitigation;
- stronger local confirmation such as biometrics or local re-auth is a future
  hardening seam, not a prerequisite for the first transitive contract.

### Capability Contract

M8-010 adds no wildcard, admin, generic RPC, controller, recovery, login, or
debug capabilities.

The propagated normal trusted-device management capabilities are:

```text
account.authority.user_device.add
account.authority.user_device.disable
account.authority.user_device.inventory.private
```

A paired `user_device` grant may receive the normal account-authority capability
set:

- existing normal user-device capabilities, such as default contact-alias
  regeneration;
- `account.authority.user_device.add`;
- `account.authority.user_device.disable`;
- a private account-authority inventory capability such as
  `account.authority.user_device.inventory.private`.

The following capabilities remain separate and are not implied by transitive add
authority:

- recovery, restore, password-login, session approval, controller, delegated
  send, account deletion, remote wipe, or synced-data capabilities.

Device-management inventory is private owner-authority data. It is allowed only
after valid account-authority proof from an enabled trusted device and must
remain non-public and safe-inspector-redacted.

M8-010 intentionally avoids a permanent "root" or "main device" privilege model.
Once a paired device is fully accepted, it should be able to manage trusted
devices with the same normal user-device management capabilities as the device
that paired it. Anything less recreates the confusing half-device behavior this
task is meant to remove.

### Pairing UX Contract

The product feature remains:

- `Add trusted device`;
- `Pair device`;
- `Use existing account from another device`.

Disallowed wording remains:

- `login`;
- `sign in`;
- `recovery`;
- `restore`;
- `password`;
- `session`.

The owner-side pairing confirmation must state:

- this adds a trusted device to the account;
- the new trusted device can add more trusted devices;
- the new trusted device can view and disable trusted devices;
- the new trusted device does not receive message history;
- the new trusted device does not receive contacts;
- this is not account recovery;
- total trusted-device loss remains unrecoverable;
- disabling later blocks future account-authority mutations from the disabled
  device but does not remote wipe, log out, notify by magic, delete history,
  delete contacts, or remove protocol state from another device.

Device-management UI must make accepted trusted devices feel independent, not
subordinate to the first device. Lineage may be shown as private audit context
such as "Added by this device" when useful, but accepted devices should be
disabled explicitly by their own device record rather than silently disabled
because an ancestor was disabled.

### Backend Authority Contract

Creating any child `user_device` grant requires:

- an enabled issuer `user_device` grant for the same account;
- issuer possession proof through the signed account-authority envelope;
- issuer capability `account.authority.user_device.add`;
- requested child capabilities bound in both the joining-device proof and owner
  signed mutation;
- exact account/environment/operation/capability binding;
- per-issuer replay/idempotency enforcement.

The backend must store private lineage metadata sufficient to validate and
support private device management and race handling:

- issuer grant id;
- child grant id;
- account id;
- creation operation kind;
- requested/accepted child capability set;
- pairing session/proof digest or equivalent audit anchor;
- disabled state and disabled reason/epoch sufficient for central authority
  checks;
- accepted/finalized state sufficient to distinguish pending child grants from
  fully accepted trusted devices.

Lineage metadata is private authority state. It must not become:

- a public device graph;
- a public or safe-client-readable grant list;
- a grant count;
- a platform/name/label/last-seen/status surface;
- a safe-inspector authority summary;
- a paste-by-grant-id management fallback.

### Disable And Descendant Semantics

M8-010 chooses **independent accepted-device authority** with private lineage for
audit and race handling.

If grant B was created by grant A and B has fully finalized, B is an independent
trusted device. Disabling A later must not automatically disable B.

Consequences:

- any enabled trusted device with the private inventory/disable capability can
  view and disable trusted devices through the private account-authority
  device-management flow;
- disabling a paired device blocks future authority from that device;
- descendants already fully accepted before the disable remain enabled until
  explicitly disabled;
- descendants are not remote-wiped, logged out, notified by magic, or stripped
  of already-local readable data;
- descendants cannot recover authority by replaying old pairing or result-read
  material;
- disabled issuer grants cannot authorize or finalize pending child grants.

Pending descendants are different from accepted descendants:

- if A disables B before C has finalized from B's approval, C must not finalize;
- if C already finalized before B was disabled, C remains an independent trusted
  device and must be disabled explicitly if the user does not trust it.

This avoids locking the account into the first device while still closing the
race where a disabled issuer finalizes a not-yet-accepted child.

### Replay, Race, And Finalization Contract

Transitive pairing must preserve the M8-007 and M8-009 replay model:

- same-counter different-payload fails closed;
- exact duplicate retry may return only the same bounded result;
- expired, consumed, cancelled, wrong-account, wrong-environment, and malformed
  pairing material fails generically;
- disabled issuer grants cannot create new child grants;
- disabled issuer grants cannot finalize not-yet-accepted child grants;
- disabled child grants cannot be resurrected by replaying old result material;
- concurrent attempts for the same proposed child grant/key/verifier converge to
  one accepted grant or fail without broadening capability.

### Privacy And Debug Contract

M8-010 does not relax the M8 authority privacy model.

The backend and safe client/debug surfaces must not reveal:

- account existence;
- grant existence;
- grant count;
- device count;
- lineage shape;
- disabled status;
- current grant status;
- pairing availability;
- capability sets;
- public verifiers, grant ids, key ids, counters, signatures, mutation ids, or
  proof digests.

Precise diagnostics are allowed only inside already-authorized owner-authority
flows and must still avoid exposing unrelated accounts, devices, grants,
controllers, recovery state, or sender-visible distinctions.

mcp-app-debug inspector debug support remains validation tooling only. It
must not mint, hold, list, revoke, exercise, or expose production grants, and it
must not become controller authority by naming accident.

### Validation Matrix

Downstream implementation must validate:

- A can pair B with the normal trusted-device management
  capability set;
- B can pair C by default using its propagated add capability;
- B can view and disable trusted devices through the private account-authority
  device-management flow;
- a grant without add capability cannot pair another device;
- requested capabilities are bounded exactly and cannot smuggle recovery,
  controller, password, session, debug, public inventory, sync, or remote-wipe
  powers;
- A disables B and B can no longer perform account-authority mutations;
- A disables B after C has already finalized, and C remains enabled until
  explicitly disabled;
- B approves C, A disables B before C finalizes, and C cannot finalize;
- replay after disable cannot recreate, re-enable, or broaden B or C;
- duplicate successful pairing retry does not create duplicate grants;
- same-counter different-payload fails closed;
- cross-account, wrong-grant, wrong-key, wrong-environment, wrong-operation,
  wrong-capability, expired, malformed, consumed, and unavailable cases fail
  through non-enumerating response shapes;
- public SQL, safe inspector summaries, debug status, error text, timing, and
  logs do not reveal grant count, device count, lineage, disabled state,
  capability set, or private identifiers;
- UI string tests reject `login`, `sign in`, `recovery`, `restore`, `password`,
  `session`, and ambiguous `remove` where `disable` is meant;
- live dogfood covers at least A -> B -> C pairing, B-managed device inventory,
  explicit C disable, and disabled-issuer-before-finalize rejection.

### Implementation Handoff

The next implementation slice should be narrow:

- propagate normal trusted-device management capabilities to newly paired
  user-device grants by default;
- add private backend lineage metadata;
- add private account-authority-authenticated device inventory/disable flows;
- enforce disabled-issuer and disabled-target authority checks centrally;
- update pairing confirmation copy;
- update local/private UI status copy only as needed;
- add focused backend/shared-core/app tests for transitive add, private
  inventory, independent accepted-device disable, and disabled-issuer
  finalization rejection.

It should not add:

- public or safe-inspector-visible device inventory;
- public or safe-inspector grant listing;
- recovery, login, controller, message fanout, contact/history sync, or endpoint
  reachability.
