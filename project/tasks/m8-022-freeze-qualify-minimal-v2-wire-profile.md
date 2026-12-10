# M8-022 - Freeze and qualify minimal isolated v2 wire profile

## Metadata

- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-022-freeze-qualify-minimal-v2-wire-profile
- **Depends on:** M8-021
- **Unblocks:** M8-023 and M8-024
- **Multi-Agent:** required
- **Created:** 2026-07-22
- **Updated:** 2026-08-31

## Objective

Turn the accepted one-device relationship-path scaffold into one exact,
executable, independently reviewable development protocol package. Produce the
qualification evidence and digest-only allocation input, but assign no value
without the project owner's separate explicit approval.

## Scope

- Record the development-scaffold carveout from the full `v2` conformance gate.
- Freeze the isolated backend/project namespace, exact
  `protocol_schema_epoch`, pre-existing-account/current-grant eligibility, and
  canonical zero-sibling readiness statement.
- Define exact canonical bytes, caps, roles, registries, and vectors only for
  the authenticated invitation extension; reduced request/reply transcript,
  confirmation and pins; one-device readiness/open; first reserved reply; and
  ordinary bounded-static epoch envelope, initial chat payload, custody,
  replay, and processed acknowledgement.
- Select explicit finite epoch/sender-auth time, message, byte, overlap,
  retention, expiry, freeze, reset, and crash-reconciliation behavior.
- Qualify the complete application-suite tuple behind candidate `0x8000`,
  including provenance, cross-provider evidence, malformed-input negatives,
  and native macOS/Windows/Android evidence required by the profile.
- Produce one canonical digest-only allocation bundle covering `0x8000` and
  only the required companion registry assignments.

## Hard Boundaries

- No ordinary runtime, persistence, or transport accepts the assigned M8-022
  values.
- No `0x8001` runtime enablement, SRPA `0x8002`, object `0x0006`, fresh-account
  activation, DeviceSet provisioning, recovery, rotation successors, or
  production/stable claim.
- Qualification tooling is isolated from product runtime code.
- If the profile needs account/provisioning/service-authority behavior or an
  object outside the frozen census, stop for a separate roadmap decision.

## Primary Seams

- Normative development profile and exact canonical object/registry package.
- Isolated qualification fixtures, providers, vectors, and allocation evidence.

## Completion Criteria

- [x] The contract explicitly distinguishes this partial scaffold from full
      `v2` implementation approval and conformance.
- [x] Isolation, eligibility, zero-sibling readiness, invitation transfer, and
      initial payload semantics are exact.
- [x] Every in-scope object and registry tuple has canonical bytes, caps, role
      bindings, and positive/negative vectors.
- [x] Static epoch, sender-auth, custody, overlap, retention, expiry, freeze,
      reset, and crash-reconciliation limits are exact and finite.
- [x] Application-provider provenance, cross-provider checks, and required
      macOS/Windows/Android qualification pass.
- [x] Ordinary runtimes demonstrably reject all assigned M8-022 values outside
      an explicitly selected release-excluded development runtime.
- [x] Independent adversarial review has no pending or rejected security
      findings.
- [x] the project owner explicitly approves or rejects the exact digest-only allocation
      bundle; approval is recorded before any assignment occurs.

## Exact Next Step

No further action belongs in this closed task. M8-023 owns the incomplete native
runtime work under the current cleanup/rebuild sequence. The assigned package
is release-excluded; ordinary runtime remains `REJECT` until explicit selection
and the later implementation gates pass.

## Approved Reconciled Profile

The project owner approved this exact bounded development profile on 2026-07-22. It is
an accepted M8-022 architecture decision, but it is not a suite or registry
allocation.

1. **Isolation and reset.** Use a fully disjoint `v2_dev` backend/project,
   procedure, storage, replay, build, and run namespace. Reset fences only that
   exact run/schema epoch, clears or strands only its isolated state, and starts
   with a fresh non-reused run id and schema epoch. Live/default `v1` remains
   untouched.
2. **Eligibility and zero siblings.** Consume the existing current grant only
   as backend-private outer authorization. Current-grant identity,
   census/capability revision, and eligibility evidence remain only in
   backend-private authorization and final-open CAS state; they never enter
   peer-visible/decrypted readiness bytes or reusable commitments. A dedicated
   `ZERO_SIBLING_SCAFFOLD` readiness variant binds only the construction tuple,
   transcript, initial heads, possession evidence, `PinAck` values, and fixed
   scaffold profile, with no fake/all-zero provisioning ids or empty
   `ProvisioningAttempt`. Recheck private eligibility at every mutation and
   final-open CAS; drift closes before open and freezes the whole relationship
   afterward.
3. **Typed request boundary.** Define an isolated canonical typed `v2` request
   target/capability representation. Do not promote the legacy string-shaped
   target into `v2` by implication. Keep request-envelope and bootstrap
   family/version/replay domains distinct. `bootstrap_instance_id` is a fresh
   nonzero typed 32-octet id; any SHA-384 aggregate is separately named
   `bootstrap_instance_digest` and remains 48 octets.
   Use two fresh independently generated attempt-scoped directional
   bootstrap-control receive HPKE keys: `INITIATOR` commits its receive public
   key and typed identity in the invitation, and `RESPONDER` commits its
   corresponding key in the reply. Later bootstrap-control objects use fresh
   encapsulations, a distinct purpose/parser/state/replay domain, and
   transcript-bound key identity. The keys are not reused by any request,
   reply, relationship, epoch, sender-auth, or control role and are destroyed
   after open or terminal attempt retention.
4. **Canonical proof and payload policy.** Each schema owns an exact fixed
   proof-slot set. When multiple participant/role slots exist, order them by
   `P0`, then `P1`, then the schema-defined role order; no object gains another
   participant's proof by implication. Contribution, confirmation, `PinAck`,
   and finalization remain endpoint-specific objects with exactly the two
   required local role proofs. Support only `ChatTextV1`: valid UTF-8 with no
   normalization or line-ending rewriting. It contains 1-16,384 exact payload
   octets. The encrypted core records that exact length and pads only the
   payload slot to the smallest fitting
   256/1,024/4,096/8,192/16,384-octet bucket; fixed core, AEAD, and wrapper
   overhead remain outside the bucket. The complete `EstablishedEpochEnvelope`
   is capped at 32 KiB.
5. **Finite static policy.** Per direction, co-terminate the initial receive
   epoch and sender-auth head at the earliest of 24 hours, 1,024 unique admitted
   messages, or 4 MiB cumulative exact authenticated ciphertext. There is no
   successor, overlap, grace acceptance, or late-old processing. Expiry,
   exhaustion, authenticated contradiction, clock rollback, or ambiguous
   durable state freezes the whole relationship and requires isolated reset
   and re-pair. The 4-MiB ceiling is the atomic sum of exact
   `ciphertext_length` values for uniquely admitted logical messages; exact
   retries increment neither the message nor byte counter.
6. **Timing, replay, and custody.** Invitation capability: 7 days. Each
   isolated run admits exactly its configured two pre-existing accounts,
   one active bootstrap attempt, and at most one successfully opened
   relationship. Attempt state is keyed privately by capability digest plus
   exact `RequestAttemptBinding`; account, grant, route, CRDH, device, alias,
   and other stable identifiers remain separate backend-private authorization
   state and never enter peer-visible bytes or reusable commitments. The
   request/reply deadline is `min(attempt_start + 24 hours,
   capability_expires_at)`; post-reply bootstrap/open is
   `min(reply_commit + 15 minutes, capability_expires_at)`. Permitted skew is 5
   minutes, with at most 8 automatic exact-byte retries per phase. Invitation
   replay records remain through `capability_expires_at + 24 hours + 7 days`.
   Custody expires at `min(insertion + 7 days, epoch_not_after)`. Processed
   state requires one atomic local commit of replay binding, allowlisted
   content, and exact ack outbox. Ordinary replay/outbox records remain through
   `max(terminal_at, epoch_not_after) + 7 days`; nonterminal records are never
   cleaned before their governing deadline. Pages contain at most 64 envelopes
   or 1 MiB canonical bytes.
7. **Bounded inert state.** Before authentication, malformed/unsupported input
   creates no durable protocol state. Per authenticated attempt, retain at most
   32 ahead-of-phase objects and 512 KiB until the attempt deadline. Preserve
   at most 8 redacted conflict records for 7 days, with no raw keys,
   signatures, nonces, full digests, or stable identifiers.
8. **Allocation boundary.** Freeze only the objects and registries required by
   invitation, reduced bootstrap/pins, initial heads/readiness/open, one ordinary
   envelope/payload, custody/replay, and processed acknowledgement. Common
   assigned SRBE-1 encoding/frame entries are reused in their own namespaces.
   Candidate `0x8000` and every new companion value remain qualification-only
   labels until a later canonical digest bundle receives separate explicit
   owner approval.

Rejected from this proposal: a fake empty provisioning attempt, live `v1`
request/storage reuse, nonzero epoch overlap, post-expiry custody acceptance,
direction-only automatic healing, variable proof lists, legacy string-id
promotion, or any service-authority/provisioning/runtime expansion.

## Owner Clarifications Resolved

1. **Post-reply bootstrap-control encryption.** Recommendation: introduce two
   fresh attempt-scoped directional bootstrap-control receive HPKE keys. The
   `INITIATOR` receive public key is committed in the invitation; the
   `RESPONDER` receive public key is committed in the reply. Every later
   bootstrap-control object uses a fresh encapsulation under the recipient's
   exact key, a distinct control purpose/parser/replay domain, and
   transcript-bound key identity. The keys are independent from invitation,
   one-time reply, relationship receive, sender-auth, and control keys and are
   destroyed after open or terminal attempt retention. Alternative: reuse the
   request-seal target for `INITIATOR`-to-`RESPONDER` and the one-time reply
   target for `RESPONDER`-to-`INITIATOR` under a distinct purpose. That saves
   bytes and schemas but broadens both existing key roles and violates the
   cleaner one-purpose boundary.
2. **Reachable ciphertext-volume bound.** Recommendation: replace 16 MiB with
   4 MiB while retaining 24 hours and 1,024 messages. Under the 16-KiB complete
   envelope cap, 16 MiB cannot fire before the 1,024-message limit; even a
   zero-header upper bound reaches only 12,053,504 ciphertext octets. Four MiB
   is independently reachable for large payloads while message count remains
   meaningful for small payloads. Alternative: retain 16 MiB but explicitly
   document it as a redundant sanity ceiling rather than an independent
   termination trigger.

The project owner approved both recommendations on 2026-07-22. The alternatives above
are retained only as decision history and are not part of the accepted profile.

## Append-Only Requalification Gate

The original standalone Invitation/Contribution proof positives used wrapper IDs
`0x8018`/`0x8019` in `SignatureTbsFrame.object_type`; signed-core identity is
`0x800A`/`0x800D`. They are superseded, never alternate accepted encodings.
The [v2 requalification closure](../handoffs/m8-022-requalification-v2-closure-2026-07-26.md)
records independent six-root review and the separate owner acceptance on
2026-07-26. No assignment changed; the approved input's literal
`PENDING_OWNER_ACCEPTANCE` status is historical, not a reopened owner gate.

The original allocation was indivisible: stable `RELATIONSHIP_V2 0x0001`,
`V2_DEV_1 0x0002`, and 177 development assignments including application suite
`0x8000` (`M8-022-MINIMAL-V2-DEV`). Owner approval on 2026-07-23 bound baseline
`0eb1f55d0e9d8da4b9002c35274de94fe4124e00` and bundle SHA-384
`a8dfb8e8fdc0c6d57c931bb86b9b710bb0b40079a2ab5e318b315a5e01b8fed05d4033f33ce8943e8967ebacc2c22da8`.
All 179 values remain ordinary-runtime `REJECT`. No persistence, transport,
production, stable promotion, provider-registry, SRPA, DeviceSet, recovery,
rotation or long-text transport authority followed. Later successor evidence
inherits assignments under its own exact census; v7 has 183 rows.

## 2026-08-29 accepted-v6 established-chat commitment evidence correction

- Strict M8-023 `EncryptedContentCore` implementation found that accepted v6
  reuses one bootstrap-reply chat commitment digest in both established
  directions although each established core has a distinct adjacent logical
  payload ID. The canonical schema requires the commitment to bind that exact
  adjacent ID. This is a development-evidence defect, not a wire, product, or
  owner-approved semantic change.
- V6 remains immutable historical evidence. It is no longer current positive
  authority for either `EncryptedContentCore` or either
  `EstablishedEpochEnvelope` positive. Unaffected vectors retain predecessor
  authority; the native codec must not be weakened to accept the inconsistent
  positives.
- The append-only v7 correction contract is
  [m8-022-requalification-v7-established-chat-commitment-correction-contract-2026-08-29](../handoffs/m8-022-requalification-v7-established-chat-commitment-correction-contract-2026-08-29.md)
  at source-candidate SHA-384
  `19cae8539b27c194f85c142f5416f22ad3cf5c9d7330f6d98df80a546d8d5126b272a21993f4379e36270e3b8929c695`.
  This is an engineering-only repair inside the project owner's already-approved
  Bundle 6B semantics and introduces no new owner gate.
- Frozen v7 scaffold:
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v7/`. Its in-memory
  comparator proves 28 changed existing vectors, 6 added canonical
  commitment artifacts, 941 unchanged existing vectors, and projected census
  975 vectors / 980 manifest artifact records / 982 complete package files.
  It also proves exact direction-local digests `23cd2bcd…2c380b8` and
  `2d8becb6…9ffc01` and rejects the structurally valid other-direction-ID
  commitment semantically. All 183 assignments are inherited exactly from
  accepted v6, with zero added rows or values and no new owner acceptance.
- Those were source-only checkpoints, not qualified positive authority. The
  required Rust, CIRCL, provenance, macOS, Android, Windows and combined review
  were subsequently completed only at the exact v7 closure below. The full
  failed/intermediate source-review and no-follow/pin repairs stay in Git.

## 2026-08-31 v7 full-successor development-evidence closure

- The frozen v7 activation is
  `5d97a6f28e049cffae2315ab9075de0393634ed5`. Its exact evidence-only child is
  `a51c2b348ddc675b8d79c898c1326a3b34457c49`, and the canonical six-root
  owner-evidence digest is
  `a4059be13874791aa43a39e7222ac6a6a4bb51fae33938070e207ab2dae1f6390fe7cf73a881da8d1795e8efb5881496`.
- The ordered root closure is exact:
  - Rust package:
    `41b12e2806849bebb7ad187455b8ec8d42a5410971ff8d062bcd73121f0fdf745dfb1313ce191feb37bc5705d228977a`;
  - CIRCL checked subset:
    `aa76863855c333a525c3d244932e8e48b1d6ba47793e6740c9950095e605359f2f99546d8c106de31156a1358246e1f2`;
  - Rust provenance:
    `bac4c0b4059c2d662d8b53042ba82095ad769462cb11492aacc3319649be660fef289b3ec9d2c61da0f7c5715f9b3a32`;
  - macOS/arm64:
    `8ceaef1b1b481c9aaf57adead42884a186ae361ae7fa8107d1947470469e0f8c68171ab706073cc66b8462e4a5088959`;
  - Android/arm64:
    `4370aa55f40af58f0ec1a589766a649fdd3febc3e28517ca9a24e4429b9a08eff5a9b6606053f289f3584fbf75aa6dfc`;
  - Windows/x64:
    `ff052099f87d6142255666d270f5c083e7ea0df5a93f6354b09d2bf6fa983a61d249378ecb0a1652d3706d0dfd24863c`.
- Independent reconstruction matched all 18 authoritative source bindings/pins
  and all 26 Rust-provenance source blobs. V6-to-v7 assignment row/value
  closure is zero delta across all 183 rows; accepted `PENDING_OWNER` rows take
  only their already-proposed immutable assigned states, with no new owner
  decision. The transport differential remains exactly 28 changed, 6 added,
  941 unchanged, and 0 removed vectors. The two exact direction-local
  commitment digests are
  `23cd2bcd7b034455c82b5b1ad98c209fa03312465530518e24873fab0fa7fa888c00b99fb1ca29b831fdafb082c380b8`
  and
  `2d8becb6f93643ac839d6c4a51bf11e45b1a96461e9892b88ebbbcf306d5910a8c23d1605d4491ba6a82549a089ffc01`.
- Independent full-successor review returned `ACCEPT` with no High, Medium, or
  Low findings. Earlier rejected and unqualified checkpoints remain immutable
  history; v6 remains immutable predecessor evidence.
- This closes M8-022 v7 development evidence only. Ordinary runtime, release,
  production, delivery, and shipping remain `REJECT`; no ABI/app, state,
  HPKE/provider, or production-consumer expansion is authorized.

## Governing requirements and successor evidence

- The new application package must pin `draft-ietf-hpke-pq-05` commit
  `6433c8fce0b8b749dfc86c1095081a88698ccfab` with
  `draft-irtf-cfrg-concrete-hybrid-kems-04` commit
  `e76e1939fb5bec71d3d6c206de20ca2c008f1f80`. Historical F1 evidence names
  concrete draft-03; selected KEM bytes are unchanged, but that sealed evidence
  is not edited or reused as application qualification.
- [Minimal wire profile](../../docs/m8-022-minimal-v2-wire-profile.md) and
  [account/relationship contract](../../docs/account-conversation-epoch-contract.md#approved-isolated-one-device-development-scaffold)
  govern the accepted development carveout and its exclusions.
- [M8-021 roadmap](m8-021-redev-epoch-implementation-roadmap.md) supplies the roadmap boundary.
- [Frozen qualification roots](../../docs/frozen-references.md#qualification-roots)
  retain the v1–v7 recipes; [moved vectors](../../test-vectors/MANIFEST.tsv)
  retain live conformance inputs. C02 exact-source checkers are
  [retired](../../docs/c02-invariant-mapping.md), not current passes.
- V7 closure above supersedes the v6 commitment correction only for its affected
  families. Earlier rejected evidence remains rejected. The original receipt
  chain, six-root digests and assignment are retrievable from Git below.

No further qualification work is assigned here. M8-023 is still incomplete;
cleanup and the step-7 rebuild supersede the old runtime implementation sequence.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.

## Related contracts and review records

- [requalification v2 closure](../handoffs/m8-022-requalification-v2-closure-2026-07-26.md)
