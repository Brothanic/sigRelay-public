# M2-003 — Evaluate concrete libsignal integration path for Flutter/Windows/Android

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m2-003-evaluate-concrete-libsignal-integration-path
- **Depends on:** M2-001
- **Unblocks:** completion of M2-002, M2 protocol-engine integration decision, downstream M2 implementation task set
- **Created:** 2026-04-23
- **Updated:** 2026-04-23

## Why This Task Exists
- M2 is now explicitly a proper libsignal-backed Signal-protocol milestone, not a decorative crypto upgrade.
- The project still needs an honest answer for how libsignal should actually enter a Flutter app that must run on Android and Windows.
- The most elegant path may be a unified Dart-facing wrapper around libsignal, but elegance without scrutiny is just future regret wearing a nice suit.

## Scope
- Inspect realistic libsignal integration paths for the current sigRelay target stack: Flutter app, Android, and Windows desktop.
- Evaluate whether `djx-y-z/libsignal_dart` is a credible first M2 integration candidate.
- Compare that route against direct platform-native binding approaches using official libsignal-supported surfaces.
- Recommend the architecture seam sigRelay should enforce around the chosen protocol engine path.
- Produce a concrete adopt / reject / adopt-with-fallback recommendation that can feed back into `M2-002`.

## Out of Scope
- Implementing the protocol engine.
- Rewriting sigRelay architecture during this task.
- Broad product decisions unrelated to the protocol integration path.
- Trusting a library just because its README sounds confident.

## Current Plan
1. Inspect upstream `signalapp/libsignal` for officially supported bindings, platform support, and integration expectations.
2. Inspect `djx-y-z/libsignal_dart` deeply enough to understand wrapper thickness, API coverage, maintenance signals, and trust boundaries.
3. Map the concrete M2 needs against what each route can realistically support.
4. Recommend the best near-term path and the abstraction seam that keeps sigRelay replaceable if reality gets annoying.

## Last Confirmed Checkpoint
- M2 is scoped as a single-device, 1-to-1, real Signal-protocol foundation milestone.
- `M2-002` now explicitly assumes a libsignal-backed implementation path.
- The development manager and the project owner have identified `libsignal_dart` as the most obvious candidate for an elegant unified Dart-facing route, but it has not yet been accepted.
- It is already known that the official `signalapp/libsignal` repo does not provide a first-party Dart binding.

## Questions This Task Must Answer
- Does `libsignal_dart` expose the concrete M2 primitives needed for first-contact bootstrap and encrypted messaging?
- Is `libsignal_dart` a thin wrapper around upstream libsignal, or is it adding enough behavior that the wrapper itself becomes a major trust boundary?
- What maintenance signals exist for `libsignal_dart` versus official libsignal-supported paths?
- What would sigRelay gain or lose by using official platform-native bindings instead of a unified Dart-facing wrapper?
- What architecture seam should sigRelay enforce so the protocol engine remains replaceable if the first chosen route disappoints us?
- Should sigRelay adopt `libsignal_dart`, reject it, or adopt it only behind an explicitly replaceable protocol-engine abstraction?

## Evaluation Criteria
1. **M2 primitive coverage**
   - identity key generation
   - signed prekey generation and publication shape
   - one-time prekey handling
   - bootstrap bundle processing
   - session establishment
   - encrypt/decrypt flow for direct messaging
   - persistent store integration points

2. **Wrapper thinness and trust boundary**
   - how much logic lives in the wrapper versus upstream libsignal
   - whether API behavior is mostly pass-through or significantly reinterpreted
   - whether the wrapper introduces avoidable security-sensitive behavior of its own

3. **Platform viability**
   - Android feasibility
   - Windows feasibility
   - Flutter integration sanity
   - expected build/runtime complexity

4. **Maintenance and risk**
   - upstream tracking cadence
   - test/build discipline
   - evidence of active maintenance
   - risk if the wrapper slows down or disappears

5. **Architecture fit**
   - whether the route supports a clean protocol-engine abstraction
   - whether it preserves room for future replacement or platform-specific fallback
   - whether it creates elegant shared-core boundaries instead of protocol logic leaking everywhere

## Expected Outputs
- A short written comparison of the serious integration options.
- A concrete assessment of `libsignal_dart` against the M2 primitive list.
- A recommendation for one of these outcomes:
  - adopt `libsignal_dart` as the preferred M2 path
  - reject `libsignal_dart` and use official platform-native bindings
  - adopt `libsignal_dart` only behind a hard replaceable protocol-engine seam with documented fallback expectations
- Any required follow-up edits to `M2-002` so the chosen direction is reflected honestly.

## Suggested Starting Direction
The default recommended stance entering this task is:
- prefer the most elegant libsignal-backed path that still keeps the security-sensitive logic anchored in upstream libsignal rather than in custom Dart crypto behavior
- do not reject `libsignal_dart` merely because it appears AI-assisted
- do not trust `libsignal_dart` merely because it looks modern and convenient either
- insist on a narrow protocol-engine abstraction in sigRelay regardless of which integration path wins

## Assessment Outcome

### Short recommendation
**Recommend: adopt `libsignal_dart`, but only behind a hard replaceable protocol-engine seam with an explicit fallback plan.**

That is the honest middle ground.

`libsignal_dart` is credible enough to unblock M2 because it wraps upstream `libsignal-protocol` directly from Rust, exposes the concrete 1-to-1 session primitives M2 needs, and is the only realistic path here that keeps Flutter, Android, and Windows on one implementation surface.

It is **not** thin enough, nor official enough, to let sigRelay couple itself to the package API as if that were a forever decision.

### What inspection found

#### 1. M2 primitive coverage is strong enough
`libsignal_dart` appears to cover the concrete M2 protocol slice:
- identity key generation
- signed prekey generation
- one-time prekey generation and consumption
- kyber prekey support as required by current upstream session bootstrap shape
- prekey bundle construction and processing
- session establishment
- session encrypt/decrypt flow
- serializable session/prekey records plus store interfaces for persistence

The repo includes direct API and test coverage around:
- `SessionBuilder.processPreKeyBundle`
- `SessionCipher.encrypt`, `decrypt`, `decryptSignalMessage`, `decryptPreKeyMessage`
- `PreKeyRecord`, `SignedPreKeyRecord`, `KyberPreKeyRecord`, `PreKeyBundle`
- store interfaces plus in-memory implementations
- cross-party session establishment tests and callback-path tests

For M2's single-device, 1-to-1 bootstrap-and-message scope, this is enough.

#### 2. The wrapper is not just a trivial pass-through
This is the biggest caution.

`libsignal_dart` does **not** expose upstream libsignal to Dart through a very thin official bridge. Instead, it:
- depends directly on upstream Rust crates (`libsignal-protocol`, `libsignal-core`, `signal-crypto`) via git tags
- reconstructs temporary in-memory Rust stores from serialized Dart-owned bytes during operations
- serializes updated session state back into Dart after each operation
- uses FRB callback glue instead of upstream's official Java/Swift/TypeScript bridge layers

That means the wrapper itself is a meaningful trust and maintenance boundary, not just packaging.

#### 3. One concrete trust-boundary gap is already visible
`libsignal_dart` defines an `IdentityKeyStore.isTrustedIdentity(...)` API on the Dart side, but the inspected session builder / session cipher paths do not appear to call that app-defined trust callback during session setup or message processing.

Instead, the Rust bridge code creates temporary `InMemIdentityKeyStore` instances and later saves identities back to Dart.

That is important because:
- official libsignal-supported surfaces do bridge trust checks through the store interface
- sigRelay should not let identity-trust policy get silently hardcoded inside a convenience wrapper
- even though safety-number UX is out of scope for M2, the architecture should not erase the place where trust policy belongs

This does **not** mean `libsignal_dart` is unusable for M2.
It does mean sigRelay should treat it as a replaceable engine dependency, and likely pin or fork it once implementation starts.

#### 4. Platform viability strongly favors the Dart-facing route
For sigRelay's actual target stack, `libsignal_dart` wins on integration sanity.

- **Android:** viable, with dedicated Android build/release automation and Flutter-native consumption story
- **Windows:** viable in a way official libsignal does not provide directly for Flutter, with Windows x64 CI/release artifacts already wired
- **Flutter shared code:** viable, because the protocol API is available directly to Dart instead of being split across per-platform adapters

By contrast, the serious official-first alternatives are awkward:
- **Android Java official binding:** good on Android only
- **Windows official Node binding:** real, but not a sane foundation for a Flutter desktop app
- **Custom Rust bridge against upstream non-bridge Rust crates:** plausible, and likely the best fallback, but that is a bespoke integration project sigRelay would own immediately
- **Direct use of upstream C/JNI/Node bridge internals:** explicitly unstable territory per upstream docs

#### 5. Maintenance signals are mixed but credible
Good signs from `libsignal_dart`:
- frequent upstream libsignal bumps in the changelog
- automated update workflow for new upstream libsignal releases
- multi-platform CI and release automation including Windows and Android
- broad test surface around protocol and store paths
- explicit platform support claims matching the repo build pipeline

Less comforting signs:
- it is effectively single-maintainer infrastructure
- it is not a first-party Signal binding
- its public README presents the package confidently, but the real architectural risk lives in the wrapper code, not the README
- shallow clone history here prevents a richer contributor-trend read, so this should not be oversold as battle-proven project governance

### Option comparison

#### Option A, adopt `libsignal_dart` directly with no seam
**Reject this option.**

That would over-trust a non-trivial wrapper and make later escape expensive.

#### Option B, reject it and go fully official/platform-native now
**Also reject this option for M2.**

It would likely force a split implementation story:
- Android on official Java bindings
- Windows on something else
- Flutter shared core losing the cleanest route to a single protocol API

That is too much architecture pain too early for the current milestone.

#### Option C, adopt with hard abstraction seam and fallback
**This is the recommended path.**

Use `libsignal_dart` to move M2 forward, but do it through a sigRelay-owned protocol-engine boundary that assumes replacement is possible.

### Required sigRelay abstraction seam
sigRelay should not let package types leak across the shared core.

The seam should own concepts like:
- local identity creation / loading
- prekey generation and publication payload creation
- bootstrap bundle ingestion
- session existence / session establishment
- encrypt outbound direct message
- decrypt inbound direct message
- local protocol-state persistence contracts
- identity-trust decision hook

The seam should **not** expose raw `libsignal_dart` classes throughout app code.
At most, a single adapter module should translate between sigRelay core models and package-specific types.

### Concrete risks sigRelay should document up front
1. **Wrapper trust-policy gap**
   - Current wrapper path appears not to honor app-defined identity trust checks.
   - sigRelay should treat this as a tracked integration risk, not a footnote.

2. **Serialized secret/session material crossing Dart boundary**
   - The wrapper loads/stores identity and session state as serialized bytes around Rust calls.
   - That is thicker than official Java bridging and should stay contained behind a narrow engine adapter.

3. **Maintainer concentration risk**
   - If the package stalls, sigRelay may need to pin, fork, or replace it.

4. **Windows architecture constraint**
   - The package advertises Windows x64, not a broad Windows matrix.
   - That is acceptable for current sigRelay scope, but it should be stated honestly.

### Fallback plan
If `libsignal_dart` blocks M2 implementation, lags upstream too hard, or proves unsafe to trust as-is, sigRelay should fall back to a **sigRelay-owned Rust bridge against upstream non-bridge Rust crates** for Android and Windows, keeping the same shared-core protocol-engine interface.

That fallback is preferable to a split Android-Java plus Windows-other design because it preserves one protocol implementation shape across Flutter targets.

### Concrete extra work if sigRelay skips `libsignal_dart`
If sigRelay rejects `libsignal_dart` up front and takes the fallback route immediately, the extra work appears meaningful but not absurd. The likely added task cluster is:

1. **Rust bridge surface task**
   - define the sigRelay-owned Rust API against upstream libsignal crates
   - expose the exact M2 operations needed by the protocol-engine seam
   - make identity-trust, state load/save, and prekey/session flows explicit rather than inherited from a third-party wrapper

2. **Flutter integration and packaging task**
   - wire the custom Rust bridge cleanly into Flutter for Android and Windows
   - solve build/runtime packaging and target-specific integration details
   - ensure the app consumes one coherent Dart-facing engine API rather than per-platform behavior forks

3. **Bridge-focused verification task**
   - verify bootstrap, encrypt/decrypt, and persistence flows through the custom bridge
   - specifically validate identity-trust callback behavior, state serialization, and session continuity
   - confirm the custom path stays aligned with the M2 protocol contract rather than drifting into ad hoc wrapper behavior

Practical estimate:
- **minimum:** roughly one-and-a-half extra tasks worth of work beyond the `libsignal_dart` path
- **realistic:** about two to three extra tasks worth of work
- **worst case:** four tasks if build/distribution friction becomes annoying

Important nuance:
- this is more work, but not a whole extra milestone by itself
- much of the surrounding M2 work still exists either way, because sigRelay still needs the protocol-engine seam, persistence model, backend bootstrap flow, and validation pass
- the real delta is mostly the cost of owning the bridge layer directly instead of consuming an existing Dart-facing wrapper

### Final decision
- **Assessment result:** `libsignal_dart` was credible enough to use, but only with a hard abstraction seam and fallback plan
- **Project decision after review:** sigRelay will instead take the more controlled primary path and build a sigRelay-owned Rust bridge against upstream libsignal Rust crates
- **Why the assessment still matters:** it established that `libsignal_dart` was not the only sane route, clarified the wrapper risks, and helped justify choosing direct bridge ownership while the project is still early enough to absorb the extra work intentionally

## Exact Next Step
- Reflect the project decision into `M2-002`, then create the implementation tasks for the sigRelay-owned Rust bridge path against a sigRelay-owned protocol-engine seam.

## Blockers / Questions
- No blocker for closing this evaluation.
- The main remaining question is not whether to use `libsignal_dart` as primary, but how to slice the custom Rust-bridge implementation work into clean M2 tasks.

## Relevant Files
- `README.md`
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- `project/board.md`
- `project/tasks/m2-001-define-milestone-2-signal-protocol-foundation.md`
- `project/tasks/m2-002-define-m2-protocol-contract.md`
- `project/tasks/m2-003-evaluate-concrete-libsignal-integration-path-for-flutter-windows-android.md`

## Review Notes
- Treat this as a real architecture/security decision, not a package popularity contest.
- If the wrapper path wins, the justification should be specific and technical.
- If the wrapper path loses, the replacement plan should still preserve a clean protocol-engine seam instead of letting platform code sprawl into the app.

## Completion Criteria
- The realistic libsignal integration options have been compared against M2 needs.
- `libsignal_dart` has been evaluated as a concrete candidate rather than a vibe.
- sigRelay has a written recommendation for the M2 protocol-engine path and the abstraction boundary around it.
- `M2-002` can be tightened with the resulting decision instead of hand-waving around the integration route.

## Handoff / Recovery Notes
- This task is intentionally investigative and collaborative.
- The agent executing it should read repo code and docs, not just package landing pages.
- The result should be decision-ready enough that the project owner can say yes or no without needing another round of abstract philosophy first.
