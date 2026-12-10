# Identifier Privacy Model

This design note records the project's identifier privacy goals. The endpoint and Signal-style examples below describe the retired v1 design. The [v2 specification](../spec/v2.md) controls current account identifiers and relay storage.

The goal is simple:
- keep the server useful for coordination
- make stolen server data as useless as reasonably possible
- avoid turning the backend into a directory of real-world contact data

## Core Direction
sigRelay should avoid storing raw phone numbers or raw email addresses on the backend as normal server-readable account data.

Instead, the system should prefer:
- app-native account identifiers
- non-reversible or tightly controlled derived lookup representations when contact discovery or verification needs them
- minimal verification/linkage state
- explicit separation between public app identity and private real-world contact data

This is a privacy and blast-radius decision, not just an implementation detail.

## Why This Matters
If the server is compromised, raw phone numbers and email addresses are immediately useful to an attacker.
They can be:
- read directly
- correlated with other breaches
- used for phishing, harassment, and account mapping
- treated as a ready-made social graph and targeting database

By contrast, if the backend mainly stores app-specific identifiers plus limited derived lookup data, a breach is still bad, but less catastrophically informative.

The design goal is not magical zero-knowledge theater.
It is to make the stolen backend data much less valuable.

## Product Principle
sigRelay should treat real-world contact data as something the user controls, not as the backend's default source of truth.

That means the system should prefer:
- account IDs generated for sigRelay itself
- optional discovery/linkage mechanisms that reveal as little as possible
- device-local handling of especially sensitive contact data where practical

A good shorthand for the product philosophy is:
- require almost nothing
- make almost everything optional

## Account Identity Model
The intended default model is:
- every account has a generated internal `accountId`
- that generated account identity is the canonical identity inside the system
- no phone number or email address is required to create an account
- users may optionally attach other identifiers or discovery methods later, but those should be layered on top rather than made fundamental

This means sigRelay should be able to support an account that has:
- an internal generated identity
- a device identity
- protocol bootstrap material
- no phone number
- no email address
- no globally unique public username

## Human-Friendly Identifiers
Human-facing identifiers should be treated as optional convenience layers, not as the core identity model.

Examples may include:
- display names
- usernames
- avatars
- invite links
- QR codes
- optional verified contact methods

## Identifier Semantics
A key sigRelay rule is that not all identifiers should behave the same way.

Some identifiers should mean:
- this points to this exact account
- if the account disappears, the identifier stops working too

Other identifiers should mean:
- this is a current route to reach me
- I may later detach it from one account and bind it to another

This distinction is important because it gives users real control over how persistent different kinds of reachability should be.

### 1. Account-bound identifiers
Account-bound identifiers point to one specific account identity.

If that account is deleted or abandoned, the identifier should stop resolving rather than silently following the user to a replacement account.

Current intended examples:
- internal `accountId`
- the M2 shareable locator token
- any later invite/account token that is meant to identify a specific account rather than a movable route

Implication:
- if someone knows only an old account-bound identifier, they may permanently lose the ability to reach that user after account replacement

This is intentional. It gives users a way to truly sever reachability from old identifiers.

### 2. Reachability-bound identifiers
Reachability-bound identifiers are not the account itself. They are routes that may currently resolve to an account.

These may later be detached from one account and rebound to another.

Current intended examples:
- linked email address
- linked phone number
- later discovery/recovery identifiers that are meant to find a current account rather than identify one permanent account forever

Implication:
- if a user removes an email or phone linkage from one account and binds it to another, future resolution through that identifier should point to the new account, not the old one

This is also intentional. It lets users migrate reachability without forcing all known counterparties to learn a new direct account identifier first.

### Practical Example
The intended behavior is:
- if someone knows only your old `accountId` or old account-bound locator, and you delete that account, they are now effectively talking to a dead route
- if someone knows an email or phone identifier that you later rebind to a replacement account, they can find the new account through that rebindable route

This is a feature of the model, not a bug.
The whole point is that different identifier classes carry different persistence promises.

### M2 scope for this distinction
For M2, keep this simple:
- `accountId` is account-bound
- the M2 locator token is also account-bound
- email/phone rebinding behavior is future work, not an M2 implementation requirement

M2 therefore only needs to support the account-bound side of the model while leaving room for rebindable reachability identifiers later.

### M7 contact aliases
M7 introduces generated opaque contact aliases as the normal shared contact code/link/QR identifier. These aliases are reachability handles for first contact, not the canonical account identity and not raw `accountId` values. The M7 minimum is one default active alias per generated single-device account; regeneration creates a fresh alias and retires the old one.

Alias import remains local-only, and backend alias resolution happens at send time. Unknown, retired, unavailable, request-disabled, blocked, hidden, deleted-chat, and private-denial states must converge on generic sink behavior so senders do not learn account or alias existence/status. See `docs/m7-onboarding-identity-alias-reset-contract.md` for the normative M7 contract.

### Usernames
Current preferred direction:
- usernames should not be required
- usernames do not need to be globally unique
- usernames should be treated more like soft handles or profile labels than as the authoritative routing identity

If usernames are non-unique, they should not be the sole security-critical lookup key for messaging.
Actual contact/addressing should instead rely on something more explicit, such as:
- invite links
- QR-based adds
- direct account locator tokens
- explicit contact-request flows

This keeps the product flexible and human-friendly without turning the username system into the backend's source of identity truth.

## What The Backend May Store
Allowed backend-visible account/identifier data should usually be limited to things like:
- internal account IDs
- device IDs
- usernames or app handles, if sigRelay uses them
- public profile fields that are intentionally public in the product
- public protocol bootstrap material such as public identity keys, signed prekeys, and related public device metadata
- derived lookup representations used for controlled discovery or verification
- minimal verification/linkage state
- timestamps, status flags, and operational metadata needed to run the service

## What The Backend Should Avoid Storing As Normal Plaintext Data
The backend should avoid storing, as ordinary readable account fields:
- raw phone numbers
- raw email addresses
- full contact lists uploaded in plaintext
- other directly identifying real-world contact data unless the product deliberately and explicitly chooses that tradeoff later

If any such data ever becomes necessary, it should be treated as an explicit reviewed exception, not the casual default.

## Derived Lookup Representations
When sigRelay needs discovery or verification tied to contact data, the preferred direction is to store something derived rather than the raw identifier itself.

Examples of the kind of thing this section means, conceptually:
- keyed hashes
- blinded lookup tokens
- verification artifacts tied to a contact method without preserving the raw value as a routine backend field

This document does **not** lock in a specific cryptographic construction yet.
That should be chosen carefully when the relevant feature is in scope.

What matters at the architecture level is the principle:
- the server should not casually retain raw real-world identifiers when a safer derived representation can support the product need

## Verification / Linkage State
Some features may still require the system to know facts like:
- this account proved control of some email address earlier
- this account proved control of some phone number earlier
- this discovery token is linked to this account

That kind of state can exist without making the raw underlying identifier a normal server-readable field.

So the intended split is:
- proof/linkage state may exist
- raw underlying identifiers should be minimized or avoided

## Relationship To Anti-Enumeration
This identifier model interacts directly with anti-enumeration.

If the backend exposes too much about:
- whether an identifier exists
- whether a lookup matched
- whether a recipient is discoverable
- whether bootstrap material is available

then privacy is lost even if raw phone numbers or emails are not stored.

So sigRelay should treat these as connected design goals:
1. do not casually store raw real-world identifiers
2. do not expose existence/discoverability or relationship state through backend behavior

## Relationship To The Protocol Layer
This decision does **not** mean the protocol layer can ignore identity.
A Signal-style protocol still needs real account/device identity concepts and public bootstrap material.

The separation is:
- protocol identity and device identity are required for secure messaging
- real-world contact identifiers should be minimized and carefully handled

In other words, the backend may know:
- account ID
- device ID
- public protocol material

without also becoming a comfortable archive of phone numbers, emails, and contact-book truth.

## Current Account vs Endpoint Reality
The current milestone slice needs a sharper distinction between account continuity and endpoint/private-state continuity:
- `accountId` is the stable account-facing identity.
- `endpointId` is currently an opaque routing/protocol handle, not a user-facing device-management concept.
- Even though it is opaque, a raw `endpointId` is still a stable device-ish metadata handle if normal clients can see it.
- The current backend seam keeps one current endpoint per account, which is enough for delayed catch-up realism but is not full multi-device behavior.
- Reusing the same endpoint with refreshed bootstrap material preserves that endpoint's protocol continuity.
- Replacing an account's endpoint without private-state transfer preserves account continuity only. It can break decryptability for retained ciphertext that was addressed to the previous endpoint state.

Long-term preferred direction:
- only the server should need to see raw endpoint routing identifiers
- normal client-facing addressing should move toward accounts, contacts, conversations, or sender-scoped virtual endpoint handles instead of stable raw endpoint IDs

## Relationship To Readable History
This follows the same larger philosophy already used elsewhere in sigRelay:
- readable message history should be device-local where possible
- private key and session state should stay client-side
- raw real-world identifiers should not become normal server-readable state unless there is a compelling, reviewed reason

The recurring theme is straightforward:
keep the server good at coordination, not rich in secrets.

## Current Practical Status
This is an architectural direction already chosen for sigRelay, but the detailed implementation breakdown is still future work.

What is already decided:
- the backend should avoid raw phone/email storage as the normal model
- app-specific identifiers are preferred
- derived lookup representations are preferred over raw contact data when feasible
- sigRelay should distinguish between account-bound identifiers and rebindable reachability-bound identifiers
- for M2, the shareable locator token should behave as an account-bound identifier, not a movable alias

What is not yet fully specified:
- the exact discovery model
- the exact verification/linkage mechanism
- the exact derived token/hash/blinding scheme
- how later anti-enumeration and message-request behavior should interact with discovery
- the exact future rules for rebinding linked email/phone-style identifiers

## Design Rule For Future Tasks
Future tasks should assume the following default:

**Do not introduce raw phone numbers, raw email addresses, or similar real-world identifiers into normal backend-readable account storage unless the project owner explicitly chooses that tradeoff and it is documented as an exception.**

## Related Files
- `README.md`
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- [M2 foundation task](../project/tasks/archive/m2-001-define-milestone-2-signal-protocol-foundation.md)
- [M2 protocol contract task](../project/tasks/archive/m2-002-define-m2-protocol-contract.md)
