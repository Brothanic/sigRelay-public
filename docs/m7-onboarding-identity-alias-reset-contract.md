# M7 Onboarding, Identity, Alias, and Reset Contract

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This document is the M7 source of truth for generated single-device account onboarding, current-account persistence, contact aliases/contact codes, reset/regeneration semantics, and validation planning.

It is normative for M7 implementation tasks unless a later task explicitly supersedes it. `docs/m7-backend-provisioning-alias-resolver-contract.md` refines the backend provisioning, active alias serving set, and resolver contract for M7-003 while preserving this document's privacy decisions. `docs/m7-account-control-signing-counter-contract.md` refines the account-control signing and replay model for M7-004.

## Goals

M7 replaces configured/dev-account dogfood setup with an in-app first-run flow that creates this device's sigRelay account and enough private/local state to use the messenger.

M7 must also stop treating raw `accountId` values as the normal shared contact code. User-shared links, QR codes, and contact codes use opaque generated contact aliases.

## Non-goals

M7 does not define or implement:

- phone/email/username/password account access;
- account recovery;
- multi-device account access, fanout, sync, or device revocation;
- production controller pairing or local agent tooling authority;
- public searchable profiles or directories;
- production encrypted-at-rest/unlock policy for local stores.

Those are later design tracks, not hidden assumptions in this contract.

## Terminology and user-facing copy rules

Preferred user-facing terms:

- **Create account** — first-run action that provisions this device's sigRelay account.
- **this device's account** — the local account state on this install.
- **Reset local account** — destructive local-only action that returns this install to first-run state.
- **Regenerate contact code** — account-authorized action that creates a fresh default contact alias/contact code and removes the previous default alias from the production active alias serving set. “Retires” may be used as product shorthand, but must not imply a production tombstone/history state.
- **contact code** — user-facing presentation of an opaque contact alias, often shared through a link or QR code.

User-facing copy must avoid implying reusable account access, server-side account deletion, or a password-style identity system. Avoid these terms in product copy unless explicitly warning implementers not to use them: login, logout, sign in, sign out, recovery, credentials.

Recommended first-run copy shape:

- Explain that sigRelay creates an account for this device.
- Say no phone number, email, or password is required.
- Say there is no account recovery yet in a calm, non-alarming way.
- Offer an optional local display name.
- Primary action: **Create account**.
- After success, land on home/profile/share with a contact code ready.

## Account and local current-account model

M7 accounts are generated, app-native, and single-device for now.

A successful provisioning operation creates a coherent account bundle:

- generated internal `accountId`;
- current device/endpoint routing and protocol publication material;
- request-inbox public seal target/material for first-contact requests;
- account-control public verifier stored by the backend;
- account-control private signing key stored locally;
- initial/default opaque contact alias;
- local current-account/profile/session/bootstrap/private state shape needed by the app.

The `accountId` remains internal product/protocol state. It is not the normal contact code, link payload identifier, QR payload identifier, or user-facing route.

Possession of the local account-control private key and local account/private state is the only M7 account-control authority. Losing it means this install can no longer mutate that backend account or decrypt/use the old local private state.

## Provisioning atomicity and failure semantics

From the client/app point of view, the account exists locally only after both of these have completed:

1. the backend provisioning request succeeds and returns the required account bundle metadata; and
2. the client successfully persists the local current-account/private state.

Before full success, the app stays in onboarding and shows a retryable error. It must not enter a half-created local current-account state.

M7 may tolerate orphaned backend accounts caused by crashes, network failures, or persistence failures after a backend-side create. That is acceptable because M7 accounts are generated, non-identifying, and non-recoverable for now. Later cleanup/abuse policy may revisit this.

## Account-control signing

Account/routing mutations, including **Regenerate contact code**, require proof of account control.

M7 uses a simple single-device account-control signing key:

- client generates the account-control keypair during provisioning;
- backend stores the public verifier with the account;
- private key stays local and is wiped by Reset local account;
- mutation requests sign a canonical operation payload;
- signed payloads include operation-type/domain separation;
- signed payloads bind to the account being mutated;
- replay protection uses a monotonic per-account counter or nonce with server-side last-seen/replay rejection;
- mutation application and counter/nonce advancement are atomic.

M7-004 owns the exact payload format and counter/nonce storage design, but it must preserve those minimums.

The account-control key is distinct from message E2E keys, request-inbox envelope keys, transport security, controller authority, and any future recovery authority. It must not be reused as a Signal/session key, request-inbox key, transport authentication key, controller key, password substitute, or future recovery credential.

This single-device authority model must be revisited before multi-device access, account recovery, controller pairing, device revocation, account deletion, or shared administration.

## Contact alias/contact code model

M7 contact codes are opaque contact aliases, not raw account IDs.

Alias token requirements:

- globally unique random lookup material;
- optional product/version prefix such as `sr1_` is allowed for recognition;
- no embedded `accountId`, endpoint/device ID, creation time, state, shard, availability proof, or other meaningful metadata;
- no checksum or human-typeable structure is required for M7;
- tokens are never reused; collisions retry rather than reassigning old tokens.

M7 minimum product scope:

- one default active alias per account;
- share/profile surfaces expose the current default alias as the contact code/link/QR;
- **Regenerate contact code** creates a fresh default alias and removes the previous default alias from the production active alias serving set;
- richer multi-alias labels, expiry, single-use invites, and per-alias management are deferred.

## Contact share payloads and import

M7 contact-share payloads contain only:

- payload version/type;
- opaque contact alias token;
- optional label explicitly included by the sharer as a suggested local label.

Payloads must not include:

- raw `accountId`;
- endpoint/device IDs;
- backend availability/existence proof;
- public request-inbox/bootstrap material;
- hidden profile fields.

Import/open-link behavior is local-only:

1. decode and validate payload bounds/version;
2. show review UI;
3. let the user save the alias and optional suggested label locally;
4. create/open a local request-shell conversation as appropriate;
5. perform no backend lookup until the user sends.

Opening or saving a contact link must not confirm whether the account exists, is available, accepts requests, blocked the sender, or can currently receive messages.

Display/profile labels are local-only by default. A label may travel in the share payload only if the user explicitly shares it as a suggested label for the recipient's local contact list. The backend should not store or expose it as a public profile field in M7.

## Alias resolution and generic sink behavior

Alias resolution happens at send time, not import time.

The privacy-preserving backend shape is conceptually:

```text
resolveAlias(aliasToken, senderContext) -> requestSubmissionTarget
submitRequest(requestSubmissionTarget, sealedEnvelope) -> accepted/custody-like result
```

`requestSubmissionTarget` is an opaque backend submission target. It may be backed by real request-inbox material or by generic sink material, but downstream submission code must treat targets uniformly. “Sinkness” is not a client-visible, sender-visible, inspector-visible, or normal downstream semantic class.

Unknown, inactive, retired, unavailable, request-disabled, private-denied, blocked, hidden, deleted-chat, reset/abandoned-account, missing request-inbox material, and similar non-deliverable/private states must converge on generic sink behavior from the sender perspective:

- normal accepted/backend-custody style result;
- ordinary one-checkmark/request-sent conversation shell;
- no sender-visible `not found`, `retired`, `blocked`, `disabled`, `private`, or `unavailable` verdict;
- no notification to the owner of a retired/inactive/private-denial target;
- no account/alias existence oracle through status, response shape, errors, rate limits, or obvious timing classes.

Forbidden sender-visible response/status vocabulary includes, but is not limited to:

| Forbidden class | Examples |
|---|---|
| Alias state | `alias_retired`, `alias_inactive`, `alias_unknown`, `alias_expired` |
| Account state | `account_missing`, `account_reset`, `account_abandoned`, `account_unavailable` |
| Privacy/user state | `blocked`, `private_denied`, `request_disabled`, `hidden`, `deleted_chat` |
| Bootstrap state | `bootstrap_unavailable`, `request_inbox_missing`, `no_request_material` |

Production logs, metrics, audit records, and serving tables must not record alias lifecycle labels such as retired/tombstoned/previously-existed for normal sender requests. Dev-only local validation logs may use precise labels only when explicitly excluded from production builds, production retention, normal clients, contact/share surfaces, sender-visible APIs, public/client-readable tables, and safe inspector summaries.

Implementation may choose deterministic sink targets, precomputed sink pools, target/epoch-scoped sink material, or another backend arrangement. That flexibility is allowed only if the sender-visible, data-model, and production-retention privacy requirements above remain true.

The preferred M7 resolution shape is that the normal send-time resolver cannot distinguish “this alias never existed” from “this alias existed before but is no longer active.” In practical terms, the resolver should operate on active aliases and route every non-active miss through the same generic sink derivation/path. It should not branch on retired/tombstoned/account-reset classes when serving sender requests.

Production backend state must not retain alias-retirement/tombstone/history records that let the serving system distinguish “never existed” from “previously existed but no longer active.” In production, alias deactivation should remove the alias from the active serving set; later sender requests see only a generic active-lookup miss and sink path.

Dev-only diagnostics may temporarily record alias lifecycle events for local validation, but those diagnostics must be explicitly non-production, excluded from normal serving data, excluded from client-readable/public tables, excluded from safe inspector summaries, and not retained as production abuse/debug/audit history. The production serving data model should therefore not reveal or depend on whether a sink target was generated for sinking from the start or became non-active later.

## Reset local account

**Reset local account** is local-only in M7.

It must:

- clear local current account/profile/session/bootstrap/private state for this install;
- return the app to first-run onboarding;
- leave account-local state indistinguishable from a fresh install, including after repeated resets;
- require clear destructive confirmation in the UI.

It must wipe at least:

- current `accountId` and current default alias/contact code;
- local profile/display-name state tied to the account;
- local contacts and contact aliases;
- conversations, readable message history, request state, and message state;
- protocol private keys, sessions, request-inbox private keys, account-control private key, counters/nonces, and account-tied caches;
- persisted bootstrap/publication state for the old account.

It may preserve only explicitly classified non-account preferences, such as selected dev environment, theme, or debug flags.

Reset survival summary:

| State class | After Reset local account |
|---|---|
| Account id/current account pointer | wiped |
| Account-control private key/counters/nonces | wiped |
| Message E2E/session/request-inbox private keys | wiped |
| Local contacts/contact aliases/conversations/history/request state | wiped |
| Account-tied profile/display name/bootstrap/publication caches | wiped |
| Non-account preferences explicitly classified as safe | may survive |
| Backend account/default alias/message custody state | not deleted or reset by this action |

It must not:

- call a backend account-delete operation;
- mark the backend account abandoned;
- retire aliases as part of reset;
- create a backend-observable reset event;
- imply that the old account is deleted or recoverable.

After reset, the old backend account/aliases may continue to exist and may accept/custody/sink future messages. The local install has lost the private/account-control state needed to use or mutate that old account.

## Regenerate contact code

**Regenerate contact code** is an account-authorized backend mutation.

It must:

- require account-control signing;
- create a fresh globally unique default contact alias;
- remove the previous default alias from the production active alias serving set so future resolution treats it as a generic non-active miss;
- update the local share/profile surface to use the fresh contact code/link/QR;
- keep existing local conversations/contacts/history for this device intact.

It must not notify holders of old links/codes. Attempts through old aliases fall through to the same generic sink behavior as unknown/unavailable/private-denied aliases.

## Transport security baseline reference

All non-local/non-dev client-server transport should use HTTPS/WSS. Plain HTTP/WS is allowed only for explicit local/dev setups with clear labeling/refusal outside dev-like builds.

This document records that requirement because onboarding and provisioning depend on it. M7-002 owns the detailed transport-security contract and enforcement work; do not bury that implementation in M7-001 follow-up tasks.

App-layer E2E/request-envelope privacy remains required even when transport is HTTPS/WSS.

## Lightweight validation TODO matrix (non-normative scaffold)

This matrix is a planning scaffold for later M7 validation tasks, especially M7-011/M7-012. It is not itself an implementation requirement list, but it names the scenarios the implementation should make cheap to validate.

| Area | Scenario | Expected evidence shape |
|---|---|---|
| First-run onboarding | Fresh install/no current account shows onboarding and **Create account** | No configured/dev account needed; no forbidden account-access copy |
| Provisioning success | Create account provisions account bundle and persists local current account | App lands on home/profile/share; contact code ready; restart keeps same current account |
| Provisioning failure | Backend/network/persistence failure before full success | App remains in onboarding with retryable error; no half-created local state |
| Contact share payload | Generated link/QR/payload contains alias + optional explicit label only | No raw `accountId`, endpoint/device ID, bootstrap material, or availability proof |
| Import/open link | Open valid contact link | Local review/save only; no backend lookup; request-shell copy remains ambiguous |
| First send through active alias | Sender sends to saved alias | Sender sees accepted/request-sent/custody-style state; recipient can receive/decrypt request |
| Unknown alias | Sender sends to random syntactically valid alias | Sender-visible behavior matches active/private-denial classes except no recipient notification |
| Retired alias | Sender sends through old alias after Regenerate contact code | Sender sees normal request-sent/custody shell; owner receives no notification |
| Request-disabled/private-denied/blocked/hidden/deleted-chat | Sender sends through aliases/routes in those states | No distinguishable status, response shape, rate limit, or obvious timing class |
| Regenerate contact code | Owner regenerates code | New share code works; old code sinks generically; existing local state remains |
| Reset local account | Confirm reset | App returns to fresh onboarding; old contacts/conversations/history/protocol/account-control state gone |
| Reset repeatability | Reset, create fresh account, reset again | Account-local state remains fresh-install equivalent after each reset |
| Post-reset old account | Someone sends to old alias/account route | Old install receives nothing; sender gets generic custody/sink behavior; no backend reset signal needed |
| Restart/catch-up | Restart after provisioning, import, regenerate, reset | Current-account state survives when expected and is absent after reset |
| Copy audit | Onboarding/settings/profile/share/error copy | Uses Create account, this device's account, Reset local account, Regenerate contact code; avoids forbidden account-access wording |
| SQL/inspection privacy | Public/client-readable tables and inspector summaries | No raw shared account IDs as contact codes; no sink/real target verdicts exposed to normal clients |

Validation should include both app-level UX evidence and backend/public-data inspection where practical. Timing hardening should be treated as a privacy check if obvious class differences appear, but M7 does not need formal constant-time guarantees. The repeatable runbook/result template live in `docs/validation/m7-onboarding-deferred-privacy.md` and `docs/validation/results/template-m7-onboarding-deferred-privacy.md`.

## Related docs and tasks

- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/m7-transport-security-baseline.md`
- `docs/identifier-privacy-model.md`
- `docs/contact-share-links.md`
- `docs/message-request-state-api-contract.md`
- `docs/request-phase-encryption-design.md`
- `docs/deferred-decisions.md`
- `project/tasks/m7-001-define-m7-onboarding-identity-alias-reset-contract.md`
- `project/tasks/m7-002-define-enforce-client-server-transport-security-baseline.md`
- `project/tasks/m7-003-define-backend-provisioning-alias-resolver-contract.md`
- `project/tasks/m7-004-define-account-control-signing-counter-model.md`
- `project/tasks/m7-011-create-m7-onboarding-deferred-privacy-validation-suite.md`
