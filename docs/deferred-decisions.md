# Deferred Decisions

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This file tracks intentional early-phase decisions that should be revisited later.

These are not automatically bugs or mistakes.
They are usually decisions made to keep an earlier milestone smaller, safer, or more legible.

Use this file when:
- a simplification is intentional for the current milestone
- a product/architecture choice is explicitly deferred
- forgetting to revisit the choice would create drift or confusion later

Priority meanings:
- **P0:** Must be considered during the next milestone/redev. Dangerous to keep building without addressing or explicitly deferring again.
- **P1:** Should be considered soon, especially when nearby work touches it.
- **P2:** Normal deferred decision. Keep visible, but it is not currently driving milestone planning.

## Entry Template

### <topic>
- **Priority:** P0 / P1 / P2
- **Decision for now:** <current temporary decision>
- **Why:** <why this was chosen now>
- **Revisit in:** <milestone/task/time>
- **Risk if forgotten:** <what goes wrong if this is never revisited>
- **Related files/tasks:** <paths>

## Deferred Items

### Compiler-enforced state-result pairing at internal handoffs (AS-R1)
- **Priority:** P2 — optional future hardening, not a current milestone blocker.
- **Decision for now:** Owner approved Route A on 2026-10-08: retain the exact
  reviewed implementation under the narrow source-bound representation
  qualification. The enclosing function retains the updated secret state while
  a fixed internal adapter consumes the authenticated result; success publishes
  the same state, result and next owner together. Private provenance remains in
  the enclosing concrete result. No demonstrated security failure was found.
- **Possible strengthening:** Move the whole state/result completion pair across
  the internal adapter boundary so the compiler enforces pair movement there,
  reducing reliance on source review to preserve that relationship. This does
  not by itself prove authenticity, zeroization or crash safety. Revisit related
  provenance placement explicitly; do not assume that pair movement settles it.
- **Why deferred:** Current behaviour and same-call custody were independently
  reviewed. Literal alignment needs a concrete private ownership/access design,
  not a rename; restructuring security-sensitive code has its own regression risk.
- **Revisit in:** The next substantive change to the staged reply, bootstrap
  control, challenge or finalization handoffs, or a dedicated security-hardening
  review. At that point assess and either select a reviewed design or explicitly
  defer again. No deadline, automatic refactor or extra current release gate.
- **Risk if forgotten:** Future maintenance could rely on a compiler guarantee
  that the current internal boundary does not provide. The accepted exception
  binds only the reviewed source identities, not future semantic changes.
- **If selected later:** Prepare a minimal concrete design and independent
  security/contract review; preserve privacy, error/drop custody and atomic
  publication. Do not widen visibility or add generic extractors as a shortcut.
  Compile/type checks and justified affected regressions follow reviewed design.
- **Owner request:** owner instruction (internal record), 2026-10-08; preserve this as
  a possible future improvement, not authorization to implement it now.
- **Related files/tasks:** [Accepted qualification](../project/handoffs/m8-023-authority-representation-qualification-2026-10-08.md),
  [decision history](../project/handoffs/m8-023-authority-representation-decision-2026-10-08.md),
  [M8-023](../project/tasks/m8-023-implement-native-v2-application-suite-runtime.md).


### Linux and iOS enablement and qualification
- **Priority:** P1
- **Decision for now:** Linux and iOS remain explicit product targets, but the
  current live evidence matrix remains Windows, macOS, and Android. Preserve
  the language-neutral Rust core, narrow C ABI, replaceable client binding,
  protected-storage ports, and release-selection boundaries now. Do not add
  Linux/iOS as blockers to M8-023 through M8-026 or claim either platform from
  cross-compilation, host results, or simulator-only evidence.
- **Why:** The necessary test environments are not currently available.
  Capturing the enablement and evidence contract now prevents accidental
  platform lock-in without turning unavailable hardware into a permanent
  milestone blocker.
- **Revisit in:** After the bounded M8-022 through M8-026 scaffold, or earlier
  when a suitable Linux runner/desktop or physical iPhone becomes available.
  Create deliberate platform contract, implementation, and qualification tasks
  rather than speculative active-board placeholders.
- **Risk if forgotten:** Portable core code could be mistaken for supported
  clients, OS-specific custody/lifecycle/packaging work could be discovered too
  late, or current platform assumptions could make later Linux/iOS support an
  unnecessary rewrite.
- **Related files/tasks:**
  `docs/deferred-linux-ios-enablement-qualification.md`,
  `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`,
  `project/tasks/m8-025-implement-client-v2-state-protected-storage.md`,
  `project/tasks/m8-026-integrate-live-validate-v2-scaffold.md`

### Transparent oversized text-message handling
- **Priority:** P1
- **Decision for now:** M8-022's bounded inline `ChatTextV1` accepts up to
  16,384 exact UTF-8 octets inside a complete envelope capped at 32 KiB. The
  final product must not answer larger human-authored text with a dead-end
  "message too long" error or require the sender to create and attach a file
  manually. Oversized text remains one logical text message from the user's
  perspective; a future separately reviewed `LongText`/chunked transport may
  implement that intent internally.
- **Why:** Human text, code, logs, drafts, and pasted material can exceed a sane
  inline cryptographic-object cap. Resource bounds are still necessary, but
  they should select a different internal transport rather than become a
  product-hostile composer restriction. The result must remain normal text for
  rendering, copy, search, replies, accessibility, and conversation history.
- **Revisit in:** The first content-schema/attachment task after the isolated
  M8-022 through M8-026 scaffold, before broader dogfood or production claims.
  Define one logical-message manifest, bounded encrypted chunks, ordering,
  completeness/atomic display, exact retry, partial custody, abuse/storage
  bounds, padding, cleanup, and recovery behavior.
- **Risk if forgotten:** A temporary inline validation cap could accidentally
  ship as a user-visible arbitrary text limit, or transparent chunking could be
  bolted on later with partial-message rendering, ordering/replay bugs, or
  internal file semantics leaking into the conversation UX.
- **Related files/tasks:** `docs/account-conversation-epoch-contract.md`,
  `project/tasks/m8-022-freeze-qualify-minimal-v2-wire-profile.md`,
  `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`,
  `project/tasks/m8-025-implement-client-v2-state-protected-storage.md`

### Transitive paired-device authority
- **Priority:** P1
- **Decision for now:** M8-010 is closed as a superseded draft. M8-011 accepted transitive device-management authority as an explicit, separately modeled capability enabled by default only for fully logged-in normal trusted devices. Do not use M8-010 as implementation scope.
- **Why:** Credentialless trusted-device enrollment, normal credential-based account access, controller pairing, and recovery require separate vocabulary and authority boundaries.
- **Revisit in:** The next implementation task that grants or consumes DeviceSet-management capability.
- **Risk if forgotten:** Implementation could revive discarded M8-010 semantics or conflate login, enrollment, controller, and recovery authority.
- **Related files/tasks:** `project/tasks/m8-007-define-second-device-account-authority-pairing-contract.md`, `project/tasks/m8-008-implement-account-authority-only-second-device-pairing.md`, `project/tasks/m8-009-implement-minimal-paired-device-disable-revoke.md`, `project/tasks/m8-010-define-transitive-paired-device-authority.md`, `project/tasks/m8-011-redev-account-access-product-model.md`, `docs/m8-account-authority-grant-foundation-contract.md`

### Credentialless enrollment vs credential-based account access
- **Priority:** P0
- **Decision for now:** Current M8 add-device work is credentialless trusted-device enrollment: "Use existing account from another device" / "Add this device using a trusted device." It is not the intended long-term normal login path. The intended normal path should be credential-based account access using a password, passkey, recovery key, or similar factor, but sigRelay credentials must not imply server-readable history or server-held private keys.
- **Why:** Users normally expect adding the app on a new phone or PC to mean logging in with credentials and receiving full normal account access. sigRelay started with existing-device-assisted enrollment because no credential/recovery model exists yet. That special case needs honest naming so it does not masquerade as ordinary login.
- **Revisit in:** M8-011 account-access product-model redev.
- **Risk if forgotten:** Product copy and implementation could keep calling the special credentialless flow "login", while credential-based recovery/access remains undefined and future devices get confusing partial authority states.
- **Related files/tasks:** `project/tasks/m8-011-redev-account-access-product-model.md`, `docs/m8-account-access-trust-authority-redev.md`, `docs/deferred-decisions.md`

### Credentialless trusted-device enrollment reachability
- **Priority:** P1
- **Decision for now:** M8-008 credentialless trusted-device enrollment is account-authority-only. It must not include endpoint/request-inbox reachability, message fanout, retained ciphertext fanout, readable history sync, profile/contact-alias sync, or contact sync for the newly enrolled device.
- **Why:** Adding a second account-authority grant is already security-sensitive. Making the device reachable touches protocol publication, request-inbox state, routing, and fanout, and deserves a separate design/validation slice after the authority ceremony is proven.
- **Revisit in:** M8-011 account-access product-model redev and the first post-redev trusted-device reachability task.
- **Risk if forgotten:** Credentialless enrollment could quietly expand into messaging fanout, leak endpoint/device metadata, or copy private protocol/request-inbox material from the existing device instead of generating joining-device-owned state.
- **Related files/tasks:** `project/tasks/m8-007-define-second-device-account-authority-pairing-contract.md`, `project/tasks/m8-008-implement-account-authority-only-second-device-pairing.md`, `docs/request-phase-encryption-design.md`, `docs/identifier-privacy-model.md`, `backend/spacetimedb/module/src/index.ts`

### Established-route trusted-device fanout privacy
- **Priority:** P0
- **Decision for now:** M8-012 accepted that a first established-message
  fanout implementation could expose approximate enabled trusted-device count to
  established contacts through real target count. During M8-015 redev,
  The project owner and the development manager identified account-epoch encryption as a serious
  alternative. M8-017A then proved the per-device path as a live-only baseline.
  M8-019 accepted directional per-established-relationship receive epochs as
  the durable `v2` architecture direction and closed as a contract task.
  M8-021 accepted only an isolated, release-excluded, one-current-device-per-
  account relationship-path scaffold and split it into five capped tasks,
  M8-022 through M8-026. M8-022 completed the exact partial-profile freeze,
  qualification, and immutable 179-row assignment while preserving
  ordinary-runtime rejection; M8-023 through M8-026 remain ordered
  release-excluded implementation and validation work. Typed payloads grant no
  controller/tool privilege, and production controller/command architecture
  remains separately routed to M8-020.
- **M8-019 lineage boundary:** The stable internal `accountId`, backend
  relationship records, device/grant inventory, and account-authority proofs
  remain backend-private. Aliases/request targets and established CRDH routing
  retain their opaque, non-enumerating roles. The accepted `v2` design uses
  independently generated, domain-separated relationship-direction control
  keys bootstrapped through the existing authenticated established transcript;
  compromise of one direction cannot derive or authorize the other, while each
  participant necessarily knows both directions belong to its relationship. It
  rejects a global safety
  root, global epoch manager, reusable peer-visible membership commitment, and
  raw account/route ids in peer-visible or decrypted protocol state. Capable
  backend-private `user_device` grants serialize relationship transitions with
  expected-head compare-and-set.
- **Recovery boundary:** A surviving trusted device may preserve relationship
  continuity. A separately reviewed user-controlled E2EE backup restores only
  deliberately backed-up state. Without either, relationship secrets and
  readable history are permanently gone; credential recovery may restore the
  internal account, aliases, and future use only. An existing canonical DM may
  carry an inert rebootstrap proposal requiring explicit acceptance, and old
  relationship state never merges with or rolls back the new generation.
  Canonical-route delivery proves no old relationship cryptographic continuity;
  acceptance trusts fresh state, optionally strengthened by manual/out-of-band
  verification.
- **Removal boundary:** Backend retrieval revocation, incoming receive-key
  rotation, outgoing sender-auth revocation, and relationship-control
  revocation are separate states. Every relationship secret held by a removed
  device rotates, and full cryptographic removal is complete only after relevant
  peers adopt all replacement state. A malicious backend may still preserve an
  undetectable isolated stale branch under the accepted fork residual.
- **Post-quantum boundary:** The first completed `v2` slice now requires hybrid
  post-quantum confidentiality and authentication. The leading development
  families are `MLKEM768-X25519`/X-Wing HPKE and strict Ed25519 plus ML-DSA-65
  dual authentication. ML-KEM and ML-DSA are finalized NIST standards, but the
  hybrid wire constructions and evaluated libraries remain new. Replaceability
  therefore uses modular implementations behind immutable whole-suite ids and
  reviewed successor transitions; individual primitives are not runtime
  options, no assigned id may change meaning, and no fallback may accept only
  the weaker component. Typed application digests use full 48-byte SHA-384;
  pure Ed25519 and pure ML-DSA-65 sign the same exact typed TBS frame. SRBE-1 is
  the accepted strict schema-specific canonical encoding family, with native
  Rust as client authority and no JSON/Protobuf/permissive-CBOR authenticated-
  byte fallback. Development-only SRAE service-authority suite `0x8001` is now
  assigned to the reviewed strict Ed25519-plus-ML-DSA-65 tuple, without runtime
  enablement or stable promotion. Application suite `0x8000`, SRPA suite
  `0x8002`, remaining exact layouts/registries, QR capacity, and measured
  envelope/provisioning scale remain downstream design or qualification work,
  not M8-019 completion gates.
- **Why:** A newly completed trusted device is locally logged in and publishes
  private reachability, but established conversations still need a practical
  live multi-device path. Signal-style fanout is conservative and easy to scope,
  but leaks device shape to sender clients. Account-epoch encryption may better
  match sigRelay's identity model, but trades away some device-level
  compartmentalization and needs a careful epoch/membership/rotation design.
- **Revisit in:** M8-023 while implementing the exact assigned application
  package; revisit again before any multi-device epoch roadmap or before
  durable retention, history, recovery, or contact sync adopts the epoch
  receive model.
- **Risk if forgotten:** sigRelay could normalize sender-visible device counts,
  leak private device inventory through route/target/debug surfaces, or build
  request-phase fanout on top of an unpadded target set. Conversely, sigRelay
  could jump into account-epoch encryption without honestly documenting its
  weaker endpoint compartmentalization and rotation requirements.
- **Related files/tasks:** `docs/account-conversation-epoch-contract.md`, `docs/account-epoch-encryption-design.md`, `project/tasks/m8-015-established-route-trusted-device-fanout.md`, `project/tasks/m8-017a-automate-live-established-fanout-dogfood.md`, `project/tasks/m8-018-account-epoch-architecture-gate.md`, `project/tasks/m8-019-account-epoch-encryption-contract.md`, `project/tasks/m8-020-redev-generic-production-controller-integration.md`, `project/tasks/m8-021-redev-epoch-implementation-roadmap.md`, `project/tasks/m8-022-freeze-qualify-minimal-v2-wire-profile.md`, `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`, `project/tasks/m8-024-implement-isolated-v2-relay-custody.md`, `project/tasks/m8-025-implement-client-v2-state-protected-storage.md`, `project/tasks/m8-026-integrate-live-validate-v2-scaffold.md`

### Minimal enrolled-device disable/revoke before broad dogfood
- **Priority:** P0
- **Decision for now:** M8-008 may omit full product-grade device management, but a minimal disable/revoke follow-up is required before broad multi-device dogfood.
- **Why:** Adding a trusted device without any escape hatch is too sharp for normal dogfood. A minimal revoke/disable operation can block future account-authority mutations from a paired device without pretending to erase data already stored there.
- **Revisit in:** M8-009, immediately after M8-008.
- **Risk if forgotten:** Broad dogfood could normalize one-way trusted-device addition with no way to disable lost, sold, compromised, or mistaken paired devices. That would make the trust story look more complete than it is, which is how security debt puts on a tie.
- **Related files/tasks:** `project/tasks/m8-007-define-second-device-account-authority-pairing-contract.md`, `project/tasks/m8-008-implement-account-authority-only-second-device-pairing.md`, `project/tasks/m8-009-implement-minimal-paired-device-disable-revoke.md`, `docs/m8-account-authority-grant-foundation-contract.md`

### Account-control signing model beyond single-device
- **Priority:** P1
- **Decision for now:** M7 may use a simple single-device account-control signing key for account/routing mutations such as regenerating the default contact alias. The client generates the account-control keypair during provisioning, the backend stores the public verifier, the private key stays local, and mutation requests sign a canonical operation payload with a per-account counter/nonce for replay protection. Transport encryption remains HTTPS/WSS, while the signature is the account-authority proof.
- **Why:** M7 has no login, recovery, or multi-device control plane yet. A single local account-control key is enough to prove authority for the current device’s generated account without conflating account mutations with message E2E keys or request-inbox keys.
- **Revisit in:** Any milestone that introduces multi-device login/sync/fanout, account recovery, controller pairing, device revocation, account deletion, or shared account administration.
- **Risk if forgotten:** The M7 single-device counter/signing model could be stretched into multi-device use where concurrent devices, lost devices, recovery flows, controller grants, key rotation, replay windows, and revocation semantics require a more explicit authority model.
- **Related files/tasks:** `docs/identifier-privacy-model.md`, `docs/debug-inspector-security.md`, `project/tasks/m6-008-expose-m6-surfaces-to-mcp-app-inspector.md`

### Rich contact alias / invite management
- **Priority:** P1
- **Decision for now:** M7 should introduce the minimal foundation for generated, retirable contact aliases/invite handles so shared links, QR codes, and contact codes no longer expose raw `accountId` as the default human-facing identifier. Keep the M7 slice small: likely one default alias per account, alias-based share/import payloads, backend alias resolution that preserves first-contact anti-enumeration, and retirement/rotation semantics at least in the contract/dev layer. Defer polished multi-alias management UX.
- **Why:** Contact aliases give sigRelay a clean separation between internal account identity and user-shared reachability handles. This avoids cementing raw account IDs as social identifiers and creates the first practical “retirable” identifier class before broader account/onboarding behavior hardens around the old shape.
- **Revisit in:** Later identifier-management/product-polish milestone after M7’s minimal alias foundation is validated.
- **Future ideas:** Multiple aliases per account; user labels such as “Discord friends”, “uni”, or “temporary invite”; alias expiry; per-alias retire/block; regenerate QR/contact link; single-use invites; different alias types with different persistence/reachability promises.
- **Open design question:** Treat invite aliases and established relationship routes as separate reachability identifiers from a user perspective. Decide whether invites map one-to-one to established relationships, many-to-one into the same relationship, or via a provenance model where established routes remember which invite/identifier created them. This affects whether “retire this identifier” means only “stop new requests through this invite” or can also mean “revoke/block established relationships that came through this invite.”
- **Risk if forgotten:** Raw account IDs could remain the de facto contact code/link forever, making later retirement, rotation, privacy-preserving invite flows, and user-friendly identifier management harder to retrofit. Even with aliases, users could misunderstand regeneration/retirement if the product hides the invite-vs-established-route distinction or fails to model one-to-one vs many-to-one invite establishment semantics deliberately.
- **Related files/tasks:** `docs/identifier-privacy-model.md`, `docs/contact-share-links.md`, `project/tasks/m6-006-add-profile-share-contact-code.md`, `project/tasks/m6-010-implement-working-contact-share-links.md`

### Windows `sigrelay://` protocol-handler installer lifecycle
- **Priority:** P1
- **Decision for now:** M6-012 should keep Windows `sigrelay://contact?...` registration as a current-user dogfood/dev workflow using explicit register/unregister scripts and mcp-app-inspector cockpit buttons. Do not build a polished Windows installer/uninstaller or production protocol lifecycle yet.
- **Why:** Windows live contact-link validation needs a practical way to register and remove the dev handler, but owning production installer behavior now would pull in packaging, upgrade, uninstall, user consent, default-app conflicts, stale executable paths, and registry cleanup work that is larger than the M6 contact-link slice.
- **Revisit in:** Windows packaging/installer planning, or before any non-dogfood Windows build asks users to rely on `sigrelay://` links.
- **Risk if forgotten:** Dev-only registry scripts could accidentally become the production installation story, leaving stale HKCU handlers, unclear unregister behavior, brittle debug executable paths, or link-opening behavior that bypasses a proper user-visible install/update/uninstall model.
- **Related files/tasks:** `project/tasks/m6-012-add-windows-dev-protocol-handler.md`, `scripts/register-sigrelay-protocol.ps1`, `scripts/unregister-sigrelay-protocol.ps1`, `docs/contact-share-links.md`

### Real account creation/login, recovery, and trusted controller pairing
- **Priority:** P1
- **Decision for now:** Real account creation/login and recovery remain separate
  identity work. Production controller integration is now routed to planned
  M8-020 for provider-neutral redev. The current
  inspector-based path remains validation-only and gated,
  not a production controller trust model. Local agent tooling is one possible future
  controller implementation; the local assistant instance is a local deployment/persona only.
- **Why:** Real onboarding is not just UI. It affects identity trust, device keys, recovery, account discovery, abuse resistance, privacy boundaries, future multi-device behavior, and which other devices/tools may act on behalf of the user. Granting access to the same account on another device and granting a third-party controller such as local agent tooling access to the app are related enough that both need an explicit trust/capability/revocation design rather than ad hoc debug tokens.
- **Revisit in:** M8-020 for production controller integration; account
  login/recovery remains routed through the relevant identity/account tasks.
- **Controller notes:** Treat trusted controller pairing as a sibling track to
  multi-device/account access: controller keypair identity, visible in-app
  pairing ceremony, signed requests, typed app-owned per-capability grants,
  revocation, connected-controller state, audit, and reviewed consent policy.
  Keep it separate from ordinary login and from the inspector/debug plane.
- **Risk if forgotten:** M6/M7 could accidentally grow a half-designed auth or controller-access system that weakens the privacy model, lets tools act as the user without a clear trust ceremony, or has to be ripped out when real identity/recovery is designed.
- **Related files/tasks:** `project/tasks/m6-001-define-usable-messenger-basics.md`, `project/tasks/m6-008-expose-m6-surfaces-to-mcp-app-inspector.md`, `docs/debug-inspector-security.md`, `project/tasks/m8-020-redev-generic-production-controller-integration.md`, `project/tasks/m5-008-run-end-to-end-private-message-request-validation.md`, `docs/message-request-state-api-contract.md`

### Expanded M6 live validation permutations after account creation
- **Priority:** P1
- **Decision for now:** Accept the M6-009 core Android ↔ Windows live validation pass for M6 closeout and defer a broader fresh live permutation matrix for add-to-contacts, hide/delete, block, nonexistent/no-bootstrap/request-disabled/retired-like states to M7 or the next validation milestone after real account creation/onboarding exists.
- **Why:** M6 already has fast gates, inherited M5 privacy/non-enumeration coverage, safe mcp-app-debug inspector integration checks, and a real Android ↔ Windows first-contact/reply/route-establishment pass. Re-running every negative/destructive permutation now would be high-friction because it still depends on configured/dev account scaffolding. Account creation/onboarding should make future setup cleaner and the validation evidence more product-representative.
- **Revisit in:** M7 identity/account onboarding planning and the first M7 validation plan.
- **Risk if forgotten:** M6-era confidence could be mistaken for exhaustive release-grade privacy validation, and later account/onboarding work might skip re-checking destructive/negative first-contact states under the new account model.
- **Related files/tasks:** `project/tasks/m6-009-run-usable-messenger-validation.md`, `docs/validation/results/2026-05-18-m6-usable-messenger-agent-assisted.md`, `docs/validation/results/2026-05-15-m5-private-message-requests-agent-assisted.md`, `project/tasks/m6-008-expose-m6-surfaces-to-mcp-app-inspector.md`

### Windows validation automation bottleneck
- **Priority:** P1
- **Decision for now:** Keep Windows validation manual during M5 closeout. A narrowly scoped launch and inspection tool would help capture evidence.
- **Why:** Android validation can use ADB for bounded launch and inspection. Manual Windows validation requires more operator steps and slows evidence capture.
- **Options to evaluate:**
  - local agent tooling node or another trusted local automation agent on the Windows PC.
  - SSH/PowerShell remoting with explicit user-controlled setup and narrow permissions.
  - A small validation-only companion process/CLI for launching the app, collecting logs/screenshots, and reporting UI state.
  - Debug-mode app API only if lower-risk host automation is insufficient; avoid adding app remote-control surface prematurely.
- **Recommendation:** Prefer a narrow validation/debug companion surface over broad host access if Windows automation becomes necessary. The hard requirement is near-perfect separation from production application behavior: debug-only entrypoints, separate build flags/targets where possible, no production registration, localhost-or-paired access only, explicit tokens, no arbitrary shell/filesystem access, high-level sigRelay validation actions only, and CI/release gates proving the companion/API cannot ship in production artifacts. Treat “accidentally became a backdoor” as the primary design failure mode.
- **Revisit in:** Next validation/tooling milestone after M5, or earlier if Windows manual testing continues to dominate validation time.
- **Risk if forgotten:** Windows remains the slow/manual side of every Android ↔ Windows validation run, reducing test coverage and increasing reliance on human-reported evidence.
- **Related files/tasks:** `scripts/run-m5-validation-windows-alice.ps1`, `scripts/run-m5-windows.ps1`, `docs/validation/results/2026-05-09-m5-private-message-requests.md`, `project/tasks/m5-008-run-end-to-end-private-message-request-validation.md`

### Production message-request chrome decluttering
- **Priority:** P2
- **Decision for now:** M5 validation may keep the request-state chrome explicit and slightly verbose: request-phase messages render as normal chat bubbles, while a bottom banner/chrome exposes Reply/Add to contacts/Delete chat/Block and explains that the conversation is still a request.
- **Why:** The explicit chrome made live validation easier and confirmed the corrected UX shape after the earlier mid-list “Message requests / N waiting” panel was removed. For production, the banner should be visually lighter and less wordy; the request state should remain clear without crowding the composer/chat surface.
- **Revisit in:** A later UI/product-polish task before non-validation builds or broader user testing.
- **Risk if forgotten:** The app could ship validation scaffolding as product UX: too much explanatory text, cluttered bottom controls, and a heavier-than-necessary request banner that distracts from the actual chat.
- **Related files/tasks:** `apps/flutter_app/lib/src/conversation/conversation_screen.dart`, `apps/flutter_app/lib/src/conversation/conversation_controller.dart`, `project/tasks/m5-008-run-end-to-end-private-message-request-validation.md`, `docs/validation/results/2026-05-09-m5-private-message-requests.md`

### Conversation emergence semantics
- **Priority:** P2
- **Decision for now:** Milestone 1 uses explicit direct-conversation creation instead of a lazy/emergent conversation model.
- **Why:** Explicit creation keeps the first vertical slice simpler, easier to debug, and easier to reason about while the encrypted message flow contract is still being established.
- **Revisit in:** Milestone 2 planning and any task that defines first-contact, discoverability, or message-request semantics.
- **Risk if forgotten:** The product could drift away from the intended model where, from a user's perspective, a conversation may not meaningfully exist until someone writes first or replies.
- **Related files/tasks:** `project/tasks/archive/m1-003-define-message-flow-contract.md`, `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`, `docs/architecture.md`

### Temporary encrypted server retention
- **Priority:** P2
- **Decision for now:** The backend should temporarily retain encrypted message envelopes for rehydration and delayed multi-device catch-up, with a default retention window of 7 days. The backend is not intended to be the permanent archive of message history.
- **Why:** This preserves the original privacy posture that readable history lives primarily on user devices and backups, while still allowing practical recovery for offline devices, reinstalls, delayed reconnects, and future multi-device account behavior within a bounded window.
- **Current M3 interpretation:** Recipient-side `incoming_acknowledged` is only bounded catch-up bookkeeping for retained ciphertext. Devices must still reconcile retained envelopes against local readable history after restart; that acknowledgment is not proof of permanent local plaintext availability and does not turn the backend into a readable-history archive.
- **Revisit in:** Milestone 2 planning and any task that introduces multi-device semantics, server-side cleanup jobs, account/device acknowledgment policy, or backup/recovery UX.
- **Risk if forgotten:** The product could drift into an accidental forever-archive on the server, or swing too far the other way into immediate deletion that breaks offline secondary devices and realistic multi-device synchronization.
- **Related files/tasks:** `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`, `project/tasks/archive/m1-003-define-message-flow-contract.md`, `project/tasks/archive/m1-008-validate-milestone-1-slice.md`, `docs/architecture.md`

### First-contact anti-enumeration and privacy gate
- **Priority:** P1
- **Decision for now:** M5-002 captured the implementation contract in `docs/message-request-state-api-contract.md`. First contact is represented to Alice as an ambiguous server-custody/request-sent conversation shell, never as proof that Bob exists, received/decrypted, accepted, rejected, blocked, or has requests enabled. Bob-side actions are reply/send first message, private add-to-contacts/allow, delete chat, and block. Add/allow is private and does not notify Alice; delete chat is local dismissal; block is private denial/sink behavior. Sender-visible limits and rate-limit responses must be phase-invariant across nonexistent, unavailable, request-disabled, request-phase, privately allowed, established, deleted-chat, and blocked states.
- **Why:** The product wants usable message requests without account-existence, request-policy, block-state, bootstrap-availability, or rejection oracles. Phase-specific UI/status/limit differences would leak the relationship/request state.
- **Revisit in:** M5-003/M5-004 implementation and every later task that touches first-contact semantics, message requests, spam resistance, or metadata minimization.
- **Risk if forgotten:** Implementation could accidentally create sender-visible status, rate-limit, or API differences that reveal recipient existence or relationship state.
- **Related files/tasks:** `project/tasks/m5-001-define-private-message-requests-and-p0-cleanup.md`, `project/tasks/m5-002-define-message-request-state-api-contract.md`, `docs/message-request-state-api-contract.md`, `project/tasks/m5-003-implement-backend-message-request-reducers-and-privacy-tests.md`, `project/tasks/m5-004-wire-shared-core-app-message-request-ux.md`, `docs/validation/m5-private-message-requests.md`, `docs/identifier-privacy-model.md`

### Non-enumerating encrypted first-message requests
- **Priority:** P1
- **Decision for now:** M5-006 selected a separate request-inbox sealed-envelope layer, documented in `docs/request-phase-encryption-design.md`. M5 request-phase bodies must not use normal libsignal prekey/bootstrap messages and must not return fake libsignal bootstrap material. Real recipients use a published request-inbox seal target; non-deliverable/private-denial states use valid-looking sender+target+epoch-scoped sink seal targets with similar response shape/expiry and no globally reused sink keys. M5-007 proved the request-flow wiring with a deliberately named validation cipher, and M5-007A must replace that validation seam with real local/native request-envelope crypto before M5-008 validation. Bob's reply remains the explicit reciprocal signal that transitions to the normal relationship route + CRDH/libsignal path.
- **Why:** Libsignal prekey lookup would create an account/bootstrap oracle, fake libsignal bundles are forbidden, and repeated pre-reply prekey messages are a fragile substrate for durable pending request threads. A separate request-inbox envelope keeps first-contact encryption independent from established-session bootstrap while preserving non-enumeration.
- **Revisit in:** M5-007A native request-envelope crypto and M5-008 validation; revisit later for multi-device request fanout, stronger request-inbox key authentication/key transparency, and measured timing hardening if validation finds a distinguisher.
- **Risk if forgotten:** Implementation could accidentally fetch/return real libsignal bootstrap during request phase, globally reuse sink seal keys, generate sink keys on the miss path, encode hidden classes in tokens/key ids, or otherwise recreate account-existence/request-policy oracles.
- **Related files/tasks:** `project/tasks/m5-001-define-private-message-requests-and-p0-cleanup.md`, `project/tasks/m5-006-design-non-enumerating-encrypted-request-messages.md`, `project/tasks/m5-007-implement-encrypted-request-phase-message-bodies.md`, `project/tasks/m5-007a-replace-validation-request-envelope-cipher-with-native-crypto.md`, `docs/request-phase-encryption-design.md`, `docs/validation/m5-private-message-requests.md`, `native/libsignal_bridge/src/libsignal_bridge.rs`, `packages/shared_core/lib/src/protocol/models.dart`, `docs/identifier-privacy-model.md`

### Opaque delivery endpoint handles vs concrete protocol device IDs
- **Priority:** P1
- **Decision for now:** M5-005 audited the current M5 request/app-facing surfaces and keeps raw endpoint/device concepts quarantined to server-private routing/protocol tables, local protocol publication/state, and the native/libsignal bridge boundary. Normal M5 request submission/list/reply DTOs, app UI copy, public/client-readable backend tables, and validation evidence must use account/contact/request/relationship/CRDH semantics instead of stable raw endpoint targeting. When a CRDH must be fed into the local protocol engine address slot, shared-core wraps it as a `protocolAddressHandle` rather than naming it an app endpoint.
- **Why:** Opaque raw endpoint IDs are still stable device-ish metadata handles if exposed to normal clients. M5 message requests should not normalize device inventory or endpoint targeting as product-visible concepts, and CRDH-as-protocol-address is an implementation boundary rather than product state.
- **Revisit in:** Later multi-device fanout/device-management work, or any task that exposes protocol publication/bootstrap, request-message encryption, public tables, validation SQL, diagnostics/logging, or app request UI.
- **Risk if forgotten:** Request UX and future multi-device behavior could leak or normalize stable device-ish identifiers, making block/contact-policy state and device correlation harder to hide.
- **Related files/tasks:** `project/tasks/m5-001-define-private-message-requests-and-p0-cleanup.md`, `project/tasks/m5-005-endpoint-device-abstraction-audit-and-cleanup.md`, `packages/shared_core/lib/src/messaging/models.dart`, `packages/shared_core/lib/src/protocol/models.dart`, `packages/shared_core/lib/src/protocol/ports.dart`, `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`, `backend/spacetimedb/module/src/index.ts`, `docs/identifier-privacy-model.md`

### Validation/debug error surfacing vs normal user error policy
- **Priority:** P2
- **Decision for now:** Milestone 2 validation mode may expose raw or semi-raw runtime errors in the conversation UI, including transient socket/poller failures and protocol bridge exceptions, because that feedback is useful while proving the stack.
- **Why:** During live validation, raw errors helped quickly distinguish server downtime, SpacetimeDB HTTP shape mismatches, bridge failures, and recoverable mobile network hiccups. Hiding them too early would slow down diagnosis.
- **Revisit in:** a later UI/product-hardening task, likely around Milestone 3 durable/private messaging polish or before any non-validation user-facing build.
- **Risk if forgotten:** Normal users would see alarming low-level transport/debug errors for recoverable conditions. The app should eventually classify errors into validation diagnostics vs normal user-visible states, suppress or downgrade transient poll/socket failures, surface persistent reconnect/send/decrypt failures appropriately, and keep raw details in a copyable diagnostics/log view.
- **Related files/tasks:** `apps/flutter_app/lib/src/conversation/conversation_controller.dart`, `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`, `project/tasks/m2-008-validate-rust-bridge-signal-path.md`, `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

### Structured diagnostics and local logging system
- **Priority:** P2
- **Decision for now:** M3-005 should classify and present errors without building a full diagnostics/logging subsystem yet. Raw error detail may remain copyable in validation/diagnostic paths, but normal runtime should not depend on a broad log viewer, log export pipeline, or durable structured event store.
- **Why:** A real private messenger will eventually need useful local diagnostics for debugging transport, protocol bridge, decrypt/session, and persistence failures. Building that now would distract from the narrower M3 goal: separate normal user-facing errors from validation noise.
- **Revisit in:** A later diagnostics/devtools/product-hardening task, especially before broader non-validation testing or whenever support/exportable troubleshooting becomes important.
- **Risk if forgotten:** The app may end up with calmer user-facing errors but no durable way to inspect what actually happened, forcing future debugging back into ad hoc raw banners, terminal logs, or guesswork. Conversely, rushing it now could accidentally create privacy-sensitive log retention without a clear redaction/export policy.
- **Related files/tasks:** `apps/flutter_app/lib/src/conversation/conversation_controller.dart`, `apps/flutter_app/lib/src/conversation/conversation_screen.dart`, `project/tasks/m3-005-separate-normal-user-errors-from-validation-diagnostics.md`

### Debug/server-environment selector for validation builds
- **Priority:** P1
- **Decision for now:** Validation builds may keep using launch-time `--dart-define` server/database settings for the current M3 closeout, but this should not remain the only way to switch between local LAN, Tailscale, and future staging backends.
- **Why:** A validation build configured for a LAN-only endpoint could not switch to a routable endpoint when it left that network. A development environment selector would make this test setup easier to change.
- **Revisit in:** P1 before broader remote validation, Maincloud/staging work, or any task that expects the project owner to test away from the macOS development host/USB deployment setup.
- **Risk if forgotten:** Live testing will keep depending on preinstalled builds with baked-in endpoints, causing false server/offline failures and wasted debugging. It may also blur local-dev, Tailscale-dev, staging, and production environments instead of making environment intent explicit.
- **Related files/tasks:** `scripts/run-m2-android.sh`, `scripts/run-m2-windows.ps1`, `apps/flutter_app/lib/src/conversation/conversation_screen.dart`, `project/tasks/m3-007-validate-durable-private-messaging-foundation.md`

### Local readable-history/contact storage encryption at rest and unlock policy
- **Priority:** P1
- **Decision for now:** Milestone 3 introduced durable device-local readable-history persistence as a local plaintext store, and M6 introduced local contact storage using the same stepping-stone pattern. That is acceptable for current milestone development, but not the product-grade end state. The long-term goal is protected local app storage for readable history and contacts with an explicit unlock policy, likely using a PIN and/or platform biometrics.
- **Why:** Keeping readable history and contacts device-local preserves the backend privacy boundary, but durable plaintext on disk is not enough for a serious private messenger. Local contacts add sensitive social graph/address-book data, so nearby storage work should avoid making encrypted-at-rest migration harder. A later protected-storage milestone should define how local keys are created, unlocked, cached, locked, rotated, and recovered or deliberately not recovered.
- **Revisit in:** soon, especially before adding more durable local stores or broader M6/M7 surfaces that expose readable history/contacts; at minimum in a post-M6 local-security/privacy-hardening task.
- **Risk if forgotten:** The project could correctly avoid server-readable history while still leaving durable local plaintext and contact/social-graph data too exposed on-device, creating a misleading privacy story. It could also paint itself into a corner where adding PIN/biometric unlock later requires a painful storage migration.
- **Related files/tasks:** `project/tasks/m3-002-implement-device-local-readable-history-persistence.md`, `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`, `project/tasks/m6-002-add-local-contact-model.md`, `apps/flutter_app/lib/src/local/milestone_local_services.dart`, `docs/architecture.md`

### Periodic toolchain and dependency freshness
- **Priority:** P2
- **Decision for now:** Security/toolchain updates should follow a repeatable workflow instead of ad hoc blanket upgrades. The first project-side workflow is captured in `docs/toolchain-freshness-workflow.md`.
- **Why:** sigRelay depends on security-sensitive and platform-sensitive pieces. Updating everything at once risks breaking the validation stack; never updating them is worse. A controlled, repeatable process lets the project stay current while preserving evidence.
- **Revisit in:** Milestone 3 planning and periodically after major milestones or relevant security advisories.
- **Risk if forgotten:** The project may drift onto stale tooling or vulnerable dependencies, or future maintainers may perform unsafe broad upgrades without clear rollback/validation boundaries.
- **Related files/tasks:** `docs/toolchain-freshness-workflow.md`, `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`, `docs/setup.md`

### Importing chat history from other messengers (unverified, inline)
- **Priority:** P2. This is a future feature idea. It is not a milestone blocker, and nothing is authorized to implement it now.
- **Decision for now:** Not built. On 2026-10-12 the owner and manager agreed on the direction below, so it can be picked up later without being re-derived.
  - Per chat, the user can choose to import that chat's old messages, for example from a WhatsApp export.
  - Imported messages appear **inline**, above the real sigRelay history.
  - They are clearly marked as unverified. They use a different colour, and a warning icon sits where the delivery ticks normally are.
- **Hard requirements, agreed:**
  1. **Cropped screenshots are safe.** Every imported bubble carries its own marker: an icon plus a label or texture, never colour alone. Screen readers announce "imported, not verified".
  2. **Hard time boundary.** Imported messages sit only before the first verified sigRelay message in that chat, whatever timestamps the export claims. A visible divider marks the boundary ("Earlier messages imported from <app>, not verified by sigRelay"), together with a header that stays visible while the imported region is on screen.
  3. **The marker travels with the content.** This covers quotes and replies, forwards, search results, pins, media galleries, link previews and later exports. A forward is either disallowed or always arrives labelled. Imported content never appears in notifications.
  4. **Forged-file protection.** Before importing, a confirmation says the messages cannot be verified and that only exports the user made personally should be imported. The divider shows the source app and the import date.
  5. **The asymmetry is clear.** The contact does not see the imported history, and the UI does not suggest that both sides share it.
- **Storage rules:**
  - Imported messages live in a separate local store. They only appear inline.
  - They never enter verified message data, protocol state, recovery, sync or the server.
  - The user links an imported chat to a contact explicitly, and the app labels that link as made by the user. It never infers the link from phone numbers or names.
  - Deleting the archive is a single action.
- **Parsing rules:** Export files (zip, HTML, JSON, media) are parsed in an isolated, sandboxed component. That component is fully separate from the security-critical Rust core.
- **Why deferred:** Migration value is high, because leaving history behind is a major barrier to switching messengers. The feature comes after the core protocol and its verified-provenance guarantees are complete. Export formats differ per app and change over time; Signal, for example, offers no plaintext export. That makes the feature an ongoing maintenance cost.
- **Revisit in:** Post-core product planning, or whenever onboarding or migration features are planned. Choosing to build it is an owner product/privacy decision at that point.
- **Risk if forgotten:** Low for the feature itself. The principle that verified and unverified content must never be confusable also applies to any other feature that displays content sigRelay cannot authenticate.
- **Owner request:** owner instruction (internal record), 2026-10-12. Preserve this as a future feature with the agreed safeguards.
- **Related files/tasks:** none yet.
