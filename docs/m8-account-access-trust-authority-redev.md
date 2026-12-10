# M8 Account Access and Trust Authority ReDev

This note captures the M8-001 baseline inventory and option comparison for account access, device authority, controller trust, recovery, and protected local authority storage.

It is intentionally a design/redev note, not an implementation contract. The project owner approved the first M8 slice direction on 2026-06-02; downstream implementation tasks still need their own explicit contracts, boundaries, and validation gates before code changes start.

## Controller Scope Clarification - 2026-07-11

This historical redev must be read with four distinct concepts:

- inspector-based is the current debug/validation plane.
- A future production controller is provider-neutral and uses a separate trust
  plane with pairing, typed app-owned grants, consent, visibility, revocation,
  audit, and privacy review.
- local agent tooling is one possible implementation of that generic controller contract.
- The local assistant instance is only a local persona/deployment/dogfood instance, never a sigRelay
  protocol role, principal type, executor class, grant type, or dependency.

Debug credentials, verbs, mappings, and leases must never be promoted into
production controller authority. M8-020 owns the future architecture comparison.

## Terminology Correction — 2026-06-23

This document predates the M8-011 account-access product-model redev. Where it
talks about "second-device pairing" or "pairing-first device grants" for
user-owned devices, read that as the current special path:
**credentialless trusted-device enrollment**.

Future-facing docs and product copy should distinguish:

- `Use existing account from another device` / `Add this device using a trusted
  device`: user-owned credentialless enrollment approved by an already trusted
  device.
- Credential-based account access: the intended normal long-term path using a
  password, passkey, recovery key, or similar factor.
- Controller pairing: scoped authority for a provider-neutral production
  controller, not a full user device. Local agent tooling is one possible implementation.
- Account recovery: regaining some access when no trusted device is available.

The M8-007/M8-008 work implemented an authority-only first slice of
credentialless trusted-device enrollment. It should not be treated as the final
"login" model.

## Current M7 Guarantees To Preserve

- Account creation is generated, app-native, single-device, and does not imply phone, email, password, reusable login, or recovery.
- The local account-control private key plus local current-account/private state is the only M7 account mutation authority.
- The account-control key authorizes narrow account/routing mutations, especially Regenerate contact code. It is not a message E2E key, request-inbox key, transport credential, recovery credential, controller credential, or login credential.
- Signed account-control mutations bind to the account, operation/domain, environment, key id, and replay state. Mutation effects and counter advancement are atomic.
- Reset local account is local-only. It wipes this install's authority and private state, returns the app to first-run state, and does not delete, retire, recover, or mark the backend account.
- Raw `accountId` is internal. User-shared reachability uses opaque contact aliases/contact codes.
- Contact-code import is local-only. Backend alias resolution happens only when a user sends.
- Unknown, inactive, retired, unavailable, request-disabled, blocked, deleted, reset, abandoned, and private-denied targets converge to sender-indistinguishable generic sink behavior.
- Request-phase encryption uses request-inbox/sink seal targets, not normal libsignal bootstrap. Bob's reply is the explicit reciprocal signal that transitions to the normal relationship route.
- Backend coordination must not become server-readable plaintext message history, private-key storage, local contacts truth, or a public directory of real-world identifiers.
- The debug-inspector path remains validation/debug tooling: fixed typed verbs, compile/runtime/release gates, operator leases, bounded outputs, and no production controller authority.

## Deferred Decision Classification

### In Scope For M8 ReDev

- **Account-control signing model beyond single-device:** M8 must stop treating the M7 scalar account-control key/counter as something that can be stretched into devices, controllers, recovery, or shared administration.
- **Real account creation/login, recovery, and trusted controller pairing:** this is the main M8 topic. "Login" needs to be decomposed into device pairing, recovery, and controller grants instead of solved as one vague feature.
- **Temporary encrypted server retention:** multi-device and recovery decisions must define what retained ciphertext can and cannot do for catch-up. Retention must not become a server-side readable-history archive.
- **Opaque delivery endpoint handles vs concrete protocol device IDs:** multi-device/device-grant design must avoid normalizing endpoint IDs as user-facing or sender-visible product state.
- **Non-enumerating encrypted first-message requests:** multi-device request fanout must preserve request-inbox/sink non-enumeration and avoid libsignal/bootstrap oracles.
- **First-contact anti-enumeration and privacy gate:** every account/device/recovery/controller path must keep sender-visible response shapes phase-invariant.
- **Local readable-history/contact storage encryption at rest and unlock policy:** expanding authority increases the blast radius of local plaintext secrets; protected local authority storage is at least a companion slice and may be a prerequisite.

### Prerequisite Or Companion

- **Protected local storage and unlock policy:** should be designed before or alongside any new authority grant. At minimum, the first M8 contract must define which secrets are protected, what unlock means, and what remains unrecoverable.
- **Validation/debug release gates:** any controller-related work must keep the current debug integration from becoming a production-capable backdoor.

### Enabling Tooling Only

- **Debug/server-environment selector for validation builds:** useful for validating M8 flows across devices and networks, but it must not quietly expand production account/server trust semantics.
- **Windows validation automation bottleneck:** useful if M8 live validation becomes painful, but it is tooling, not account authority.

### Deferred Again Unless Explicitly Chosen

- **Rich contact alias / invite management:** related to grants and recovery only where aliases are grant/recovery-visible; polished multi-alias UX should remain outside the first M8 slice.
- **Expanded live validation permutations:** re-target after the chosen M8 contract exists.
- **Windows protocol-handler installer lifecycle, production request chrome, diagnostics/logging polish, toolchain freshness:** not part of M8 account authority unless a selected validation path directly depends on them.

## Problem Statement

M7 gave sigRelay a generated single-device account with a local account-control key. M8 must decide how account authority evolves without accidentally inventing account takeover, server-readable recovery, hidden controller powers, endpoint/device enumeration, or unusable key-loss semantics.

The core question is not "how do users log in?" The better question is:

```text
What kinds of local or external principals may act for an account, what authority proves each one, what can each one do, how are they named/revoked/audited, and what remains deliberately unrecoverable?
```

## Candidate Directions

### 1. Credentialless Trusted-Device Enrollment

An already-trusted device authorizes a new user-owned device through an
explicit enrollment ceremony. Earlier docs called this "pairing-first device
grants" or "second-device pairing"; M8-011 keeps "pairing" primarily for
controller/tool authority and treats this as a special credentialless account
access path.

Likely properties:

- each user device has its own account-authority grant id and signing key;
- grant type is `user_device`;
- each grant has a capability set and replay state;
- a trusted device signs the operation to add another trusted device;
- devices are visible locally with names and revocation state;
- product copy says "Use existing account from another device" or "Add this
  device using a trusted device", not generic "Log in".

Strengths:

- fits M7's generated-account model;
- avoids introducing server-side passwords or recovery credentials too early;
- creates real per-device revocation and audit concepts;
- gives controller pairing a model to reuse without making controllers ordinary devices.

Weaknesses:

- does not help if all trusted devices are lost;
- requires careful handling of request-inbox material, protocol publications, retained ciphertext fanout, and endpoint/device metadata;
- revocation cannot erase local plaintext/history already cached by a revoked device.

### 2. Recovery-Key Or Password-Style Account Access

A fresh install can regain some account authority using a recovery secret, passphrase, or server-mediated auth flow.

Likely properties:

- user receives or creates a high-entropy recovery factor;
- a fresh install proves recovery authority and registers a replacement device or grant;
- recovery semantics explicitly define what is recoverable.

Strengths:

- handles total device loss;
- aligns with ordinary user expectations around "account access".

Weaknesses:

- largest account-takeover surface;
- risks phishing, brute force, server-side auth/session drift, and recovery-status oracles;
- can easily overpromise by implying readable history, contacts, request-inbox private keys, or message sessions can be restored;
- may require protected local storage and recovery UX before it is honest.

If chosen, recovery should likely restore account-control authority only at first, not server-readable plaintext, readable history, or old message/session keys.

### 3. Separate Trusted Controller Grants

A provider-neutral assistant/tool implementation is paired as a controller with
scoped app-reviewed capabilities. Local agent tooling is one possible implementation.

Likely properties:

- controller identities are distinct from user devices;
- grant type is `controller`;
- capabilities are typed and app-defined, never provider-defined;
- read, draft, submit, contact mutation, alias mutation, and grant management are separate powers;
- message send and contact/account mutations likely need per-action confirmation;
- controller state is visible and revocable;
- debug validation APIs remain separate from production controller grants.

Strengths:

- supports future private automation/controller use cases without selecting a
  command-channel architecture;
- avoids hidden debug-token drift;
- gives any controller implementation useful powers only through explicit app
  authority.

Weaknesses:

- easy to confuse with ordinary login;
- high confused-deputy risk if a controller can act without user-visible context;
- send/contact/account powers can become a remote-control backdoor if capability boundaries are broad.

### 4. Protected Local Authority Storage

Define how account-control keys, request-inbox keys, protocol/session state, contacts, readable history, and future grant material are protected locally.

Likely properties:

- app unlock policy using PIN, biometrics, platform secure storage, or an app encryption key;
- explicit key creation, unlock, cache, lock, wipe, migration, and reset semantics;
- clear statement of what can be recovered and what cannot.

Strengths:

- improves the local privacy story before broader authority increases risk;
- keeps later migration from becoming painful;
- gives revocation/recovery copy something honest to say.

Weaknesses:

- does not by itself solve multi-device, recovery, or controller access;
- platform details need official-docs-only lookup before implementation.

## Reconciled Recommendation

The safest first coherent M8 direction is an **account-authority foundation slice**, with protected local authority storage designed as an immediate companion.

Recommended first slice:

- replace the conceptual one local account-control authority with an explicit typed grant model for the existing device only;
- introduce grant id, grant type `user_device`, public verifier, capability set, per-grant replay counter, visible local authority inventory, and reset/wipe semantics;
- preserve current M7 behavior: still one user device, no reusable login, no recovery, no second-device message fanout, no production controller powers;
- define how this future model will attach `user_device`, `controller`, and possible `recovery` grant types without implementing those powers yet;
- define protected local authority storage requirements before granting broader account/controller power.

This changes the authority shape while adding almost no new power. That is the point. It creates a controlled place to attach device pairing, controller grants, revocation, and recovery later without stretching M7's single key/counter model until it breaks.

## Approved First Slice Decision — 2026-06-02

The project owner accepted the account-authority foundation as the first M8 implementation direction.

Approved first-slice stance:

- Start with the account-authority foundation, not recovery-first, password-login-first, second-device-first, or controller-send-first.
- Treat protected local authority storage as an immediate companion slice/design requirement, not unrelated polish.
- Keep total device loss unrecoverable for the first downstream implementation sequence.
- Preserve current M7 product behavior while reshaping authority: one existing user device, no reusable login, no recovery, no second-device message fanout, and no production controller powers.
- Rerun the adversarial privacy/storage/controller review now that native subagent file reads work again before approving downstream implementation tasks.

## Explicit Non-Recommendations For First M8 Implementation

- Do not implement password-style login first.
- Do not implement account recovery first.
- Do not grant any controller implementation production send authority first.
- Do not add a second trusted device before the grant/replay/revocation contract exists.
- Do not share one account-control private key across devices or controllers.
- Do not expose device inventory, endpoint IDs, recovery status, alias lifecycle, block state, request policy, or bootstrap availability through sender-visible APIs.
- Do not let debug integration mint grants, bypass counters, forward arbitrary methods, or act as generic IPC.

## Remaining Questions For Downstream Contracts

- If recovery is added later, what is recoverable: account-control authority, active aliases, contacts, readable history, request-inbox keys, message sessions, or only selected state?
- Should controllers initially be limited to bounded reads and draft preparation, with message submit/contact mutation held behind explicit confirmation?
- What should revocation promise when a revoked device/controller may already have cached local secrets or readable history?
- What audit should be local-only, backend-private, or visible to the user without creating privacy-sensitive telemetry?

## Required Review Before Downstream Tasks

- Privacy/oracle review across alias resolution, request submission, recovery status, device inventory, and controller status.
- Account-takeover review for recovery and pairing ceremonies.
- Confused-deputy review for controller capabilities and per-action confirmation.
- Storage/key-loss review for protected local authority storage and reset semantics.
- Validation feasibility review for Android, Windows, debug integration, release gates, and live smoke.

## Subagent Review Notes

Two advisory passes completed successfully: product/UX and protocol/security. Both independently favored a pairing/grant-oriented direction over recovery-first or controller-send-first.

The first adversarial privacy/storage/controller subagent could not read repository files because its tool hook failed with `Native hook relay unavailable`. Its output was treated as blocked preliminary risk framing, not as a completed adversarial review.

Native subagent file reads were revalidated on 2026-06-02. Two fresh read-only adversarial reviewers then completed the missing review pass.

Reconciled findings:

- No blocker was found against the approved account-authority foundation direction.
- The first implementation must be preceded by a normative contract. The redev note is not precise enough to gate code by itself.
- Authority inventory is authenticated owner-local state. No sender API, public/client-readable table, safe inspector summary, debug integration output, unauthenticated status endpoint, or unauthenticated error may reveal whether an account exists, how many grants/devices it has, whether recovery exists, whether a controller exists, or whether a grant was revoked.
- The first slice must not add dormant recovery, controller, pairing, fanout, grant-listing, grant-status, recovery-status, or restore endpoints "for future use".
- Future grant types may be named only as reserved design space in the contract, not implemented API surface.
- Failed authority checks must remain privacy-preserving until ownership is proven. Precise owner diagnostics are allowed only after valid current-grant authorization.
- Grant verifier state, replay state, capability set, revocation state, and audit must be backend-private or authenticated-owner-only.
- Device labels/names are local-only in the first slice unless a later reviewed task explicitly syncs them.
- Capabilities are typed app-reviewed constants only: no provider/controller-defined strings, wildcard powers, generic RPC, method forwarding, or debug minting.
- Reset local account remains local-only and must not create backend reset, lost-device, recovery, or account-deletion markers.
- Total device loss remains unrecoverable in the first downstream sequence: no backend marker, no recovery lookup, no reset signal, and no recoverable ciphertext/history promise.
- Revocation disables future authority only. It does not erase readable history, contacts, secrets, or ciphertext already cached on a revoked or lost device.
- Protected local authority storage must classify account-control/private grant keys, counters, pending signed mutation envelopes, request-inbox keys, protocol/session state, readable history, contacts, and local audit before implementation claims protected storage.
- Existing debug integration remains validation tooling. It must never mint, hold, list, revoke, or exercise production grants; bypass grant counters; or act as production controller authority.
- Alias resolution and request submission must continue to collapse unknown, random, retired, reset/lost, unavailable, blocked, request-disabled, revoked-device, and missing-request-inbox states into the same sender-visible sink behavior.
- Retained ciphertext remains ciphertext only. Authority changes must not create server-readable history, plaintext previews, readable backups, contact graph export, or a recovery promise for unreadable old ciphertext.

Required validation gates for downstream contracts:

- Public/private backend inspection must prove grant/verifier/replay state is not public or client-readable.
- Authority API negative matrix must cover unknown account, wrong grant id, wrong key id, bad signature, revoked grant, stale/future counter, wrong environment, wrong capability, cross-grant, cross-account, and cross-operation failures without existence leakage.
- Replay/capability tests must prove per-grant exact-next counters, exact duplicate idempotency only where intended, same-counter/different-payload rejection, and capability mismatch rejection without mutation.
- Migration tests must prove existing M7 account-control behavior becomes one `user_device` grant without changing Regenerate contact code, Reset local account, alias sink behavior, request submission UX, or first-contact anti-enumeration.
- Sender privacy matrix after M8 migration must compare active alias, random alias, retired alias, reset/lost account, blocked, request-disabled, missing request-inbox, and any revoked/unavailable authority state for equivalent resolve/submit response shape and rate-limit behavior.
- Reset/wipe tests must prove account-bound stores and grant material are wiped, including corrupt/quarantine/temp files and pending signed mutation state.
- Debug/release gates must prove production builds cannot enable debug/controller grant minting, generic IPC, counter bypass, or controller send authority.
- Redaction tests must prove debug summaries do not expose raw keys, counters, signatures, mutation ids, grant secrets, device inventory, recovery status, alias lifecycle, sink labels, or request policy.
- Protected-storage implementation cannot be claimed until Android and Windows platform behavior is validated or documented against official platform/library docs.

Downstream sequence selected from this review:

1. Define the M8 account-authority grant foundation contract.
2. Define protected local authority storage and wipe semantics as the immediate companion contract.
3. Implement the existing-device `user_device` grant foundation only after those contracts are complete.
