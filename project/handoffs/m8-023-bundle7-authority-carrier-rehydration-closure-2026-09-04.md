# M8-023 Bundle 7 authority-carrier and rehydration closure

## Status and authority

- Candidate disposition:
  `STAGE_FACT_OWNERSHIP_REPAIR_PENDING_FRESH_REVIEW`.
- Superseding bounded-repair input checkpoint:
  `6e500c77d25d5202515fe11c60d753ae0418e34c`.
- Original authority-gap repository base:
  `c3e24ccb5601a29505ba173537c057b482279b8c`.
- Prior accepted contract:
  `project/handoffs/m8-023-bundle7-abi-dart-contract-2026-09-04.md`
  at SHA-384
  `32e9bfa29c609df4ea793715ad06072b0b9054861e7576177c5a9cbfb6e0b99d8a47968ce93d77aadc85f735f1f17b15`.
- Scope: contract repair only. This file authorizes no source implementation,
  export, Dart consumer, platform action, loader, persistence implementation,
  ordinary runtime, production, release, delivery, or shipping path.

The prior contract remains accepted for every unaffected decision: exactly 37
final allowlisted symbol names, seven coarse statuses, caller-owned
non-overlapping buffers, all-or-none state-plus-result publication, one opaque
endpoint secret-state input and replacement output, no handles or generic
dispatcher, opaque Dart, and complete release exclusion.

The repair is narrower. The manifest slice cannot yet freeze an honest slot
manifest because several Bundle 6B inputs and results are nominal Rust
authorities with no canonical byte representation and no production
reconstruction path. This addendum closes how those values cross or are
reconstructed. It does not invalidate the symbol set or change any Bundle 6B
behavior.

The first Slice 1 implementation attempt exposed one further contract defect:
a shared 48-byte digest and a nominal stage type do not prove ownership of the
public facts that a projection consumes. A constructor that accepts a
transcript, source wrapper, relationship projection, collision census, or
finalization binding beside that digest would allow the caller to substitute
provenance while preserving the digest. This superseding repair therefore
freezes the exact in-memory ownership and transition contract below before
source implementation resumes. It does not freeze the later ABI byte layout or
cap.

No owner gate is created by this repair. It carries already-approved workflow,
replay, collision, finalization, and crash semantics across the accepted ABI.
Changing those semantics, expanding secret state, adding a second native state
or handle, exposing per-key values to Dart, or assigning a new product storage
model would be a separate owner/ReDev gate.

### Independent authority-gap reconciliation

The parallel source audit's blocker is accepted. Direct reconstruction of the
current `Bundle3ConditionalTerminal` would require the complete Bundle 3
validator graph, including a variable bootstrap-reply human payload and both
raw receive-possession challenge plaintexts. Those values may not become ABI
or persisted rehydration inputs. This addendum adopts a distinct
`Bundle7RedactedPublicAuthority`. It is not, and may never be described as, a
serialized, redacted, reconstructed, equivalent-layout, or substitute
`Bundle3ConditionalTerminal`.

The audit also correctly requires a lossless durable source for every member
of `BootstrapControlOperationProgress`; neither endpoint-state shape nor the
called symbol proves chronology. Its proposed single per-endpoint
progress/terminal record is narrowed here to fixed, individually named prior
`Completed` result members plus the minimal challenge and finalization lane
projections below. This preserves the same complete facts without creating a
serialized evolving progress token or second native state. The semantic
finding is accepted; only the carrier shape is made stricter. If the manifest
slice's mechanical census proves that this fixed decomposition cannot
rehydrate every member exactly, it must stop and return this addendum to review
rather than introduce a general progress record.

## Normative boundary rule

An internal Rust type crosses Bundle 7 in exactly one of three ways:

1. **Named existing canonical predecessor.** The ABI receives the already
   assigned canonical object, envelope, digest, ID, nonce, generation, role,
   direction, bucket, or timestamp in its own individually named slot. Native
   parses it into the nominal type.
2. **Existing fixed-width value slot.** An M8-025-owned fact already has an
   accepted canonical fixed-width spelling, such as a typed 32-byte ID,
   48-byte digest, `u16be` role/direction, `u32be` length, or `u64be`
   generation/timestamp. The slot remains operation-specific and nominal.
3. **New minimal operation-specific local projection.** Only facts that cannot
   be reconstructed losslessly from categories 1 and 2 may use a new
   release-excluded local projection. Such a projection is not an M8-022 wire
   object, generic ABI request/response envelope, dispatcher input, handle,
   secret-state extension, per-key API, or ordinary-runtime DTO.

The eventual 37-row manifest must name one of those dispositions for every
input and every complete result member. An internal struct name by itself is
not a canonical source type.

### Carrier-classification ledger

- **Named existing canonical predecessor:** `SRV2SECR`; request-target and
  authenticated-capability cores; invitation, reply, bootstrap-control,
  finalization, challenge, and established envelopes/objects; their canonical
  headers, bindings, and typed digests. Complete `Completed` result members are
  consumed once by their named stage transition and thereafter are owned inside
  the next `Bundle7RedactedPublicAuthority`; they are not independently
  resupplied to a later operation.
- **Existing fixed-width value slot:** every typed 32-byte ID/nonce, 48-byte
  digest/commitment already defined by source, 1,216-byte X-Wing public value,
  1,988-byte hybrid public value, canonical role/direction/generation/length/
  timestamp scalar, established intent field, expiry timestamp, and optional
  replay digest pair. Presence rules below apply; none is a generic slot.
- **New minimal local projection:** `Bundle7RedactedPublicAuthority`; the two
  existing domain-separated 48-byte challenge collision commitments when their
  authenticated producer result cannot otherwise be named; the fixed
  local-finalization carrier; and only a mechanically proven residual
  capability or invitation/reply collision projection. No pre-cutoff or
  retirement projection is defined by this addendum.
- **Rehydrated only; never a byte carrier:** every independent witness,
  `Bundle3ConditionalTerminal` (legacy-only and removed from the Bundle 7
  operation path), `ExactEndpointStateBindings`,
  `EndpointWorkflowInventory`, `ExactEndpointInventoryAuthority`, all
  operation-specific state/public authorities,
  `BootstrapControlOperationProgress`, challenge follow-up/response
  authorities, finalization barriers/open authorities, established intent and
  replay authorities, family/direction markers, and enclosing
  `LifecycleResult<T>`/`Completed<T>` nominal wrappers.
- **Complete results:** canonical envelope/object outputs use the first class;
  typed scalar members use the second; a graph transition uses the reviewed
  projection class; sensitive consuming text remains the already-accepted
  bounded one-use output. No nominal Rust result struct crosses as a memory
  image.

This ledger is exhaustive by disposition, while the 37-row inventory below is
exhaustive by symbol. The manifest slice must join the two mechanically; it may
not assign an unlisted fourth disposition.

## Secret-state immutability

`EndpointSecretState` remains exactly the accepted Bundle 6A version-1
`SRV2SECR` encoding. Its magic, version, cap, role union, generations, slot
order, seed ownership, canonical subset acceptance, public-binding checks, and
zeroization behavior remain byte-identical.

`SRV2SECR` contains no:

- workflow phase, endpoint inventory, or transcript role selector;
- authenticated public graph or public predecessor;
- bootstrap-control operation ID, content nonce, content digest, or next step;
- challenge record, replay decision, intent, deadline decision, or clock fact;
- local/peer finalization receipt, persisted-lane marker, or terminalized bit;
- retry cache, outbox fact, durable-commit proof, parser cursor, or diagnostic.

No Bundle 7 adapter may infer a workflow phase from a secret-role subset. No
adapter may wrap `SRV2SECR` in a new outer state record and continue calling it
the same endpoint state. State expansion would change M8-025 custody,
corruption, freeze, migration, and crash semantics and is outside this repair.

## `Bundle7RedactedPublicAuthority` and staged provenance

Bundle 7 requires a distinct release-excluded local authority family named
`Bundle7RedactedPublicAuthority<S>`, where `S` is a native-only nominal stage.
Its canonical bytes are opaque to Dart. It is not secret state, a serialization
of `Bundle3ConditionalTerminal`, a general progress token, a request envelope,
or a generic object container. No production Bundle 7 path may construct,
rehydrate, retain, or require a `Bundle3ConditionalTerminal`.

Each successful typed operation consumes the exact prior-stage authority and
publishes the exact next-stage authority atomically with state and the complete
result. M8-025 persists those bytes but may not edit, merge, or synthesize
them. Stage selection is fixed by the typed symbol and its fixed predecessor
presence pattern; the bytes contain no caller-chosen phase, ordinal,
`next_step`, terminalized flag, or open-ended variant tag.

### First constructors

There are four initial constructors, all inside the safe core facade:

- successful invitation seal constructs the initiator's invitation authority
  only from `SealedInvitationConstruction`, the exact request target,
  authenticated capability, request intent, and collision authority consumed
  by that call;
- successful invitation open constructs the responder's invitation authority
  only after `OpenSealedInvitationAuthority` has owned and consumed a complete
  operation-input `InvitationReplyCollisionAuthority`. Before any provider or
  candidate work, native validates that authority's local completeness and its
  binding to the exact request-target/authenticated-capability pair; malformed,
  incomplete, substituted, or locally misbound authority is
  `AuthenticatedStateConflict`. Native then runs the accepted invitation-open
  authentication chain. Only after that chain succeeds may it compare
  candidate-derived invitation, reply, and bootstrap-control identities,
  nonces, state-key IDs, and public material against the complete collision
  authority. Because C1 establishes no peer authorship, a candidate-derived
  collision remains `RejectedUnauthenticated` even after successful Base-mode
  open; it never becomes `AuthenticatedStateConflict`. Successful open moves the
  consumed collision authority together with `OpenedSealedInvitation`, the exact
  authenticated candidate envelope, and request-target/capability graph into
  the responder invitation-stage `Bundle7RedactedPublicAuthority`;
- successful bootstrap-reply seal consumes the responder invitation authority
  and constructs the responder reply-complete authority only from the exact
  `BootstrapReplyConstruction`, public reply-intent fields, invitation graph,
  local native construction result, and the responder's exact contribution
  construction authenticated by C2, while the separately validated local
  reply reservation is returned alongside it. The authenticated local role
  selects the P0 or P1 responder-origin nominal type; and
- successful bootstrap-reply open consumes the initiator invitation authority
  and constructs the initiator reply-complete authority only from the exact
  `OpenedBootstrapReply`, authenticated candidate envelope, public reply-intent
  fields, invitation graph, exact authenticated responder C2 contribution, and
  the local control public projections/collision provenance generated by the
  same reply-open operation, while the separately validated local reply
  reservation is returned alongside it. The authenticated local role selects
  the P0 or P1 initiator-origin nominal type.

The seal/open origins are locally distinct. They share only the reviewed
peer-authenticated fact subset when their canonical facts match; their local
role, origin, control ownership, and collision facts never converge. Neither
reply constructor retains the human reply text. A failed or uncommitted
invitation/reply call constructs no authority.

### Incremental transition schedule

The reply-complete authority contains only invitation/reply facts already
validated by its constructor. Thereafter one local endpoint advances its own
authority once per successful seal or open of the applicable chronological
step. Seal authenticates native-generated construction facts; open
authenticates the exact peer candidate. Seal and open are alternative local
transitions for the same step, not two transitions chained on one endpoint.

### Exact in-memory ownership model

`Bundle7RedactedPublicAuthority<S>` is an owned aggregate with three sealed
parts. None of the parts has a public or crate-visible field constructor.

1. `PeerSharedHandshakeFacts` owns only facts that both endpoints obtain from
   the same authenticated invitation/reply exchange: the exact canonical request target,
   authenticated capability, sealed-invitation header, invitation core,
   request-attempt binding, sealed-invitation envelope digest,
   bootstrap-reply header, reply-attempt binding, exact bootstrap-reply
   envelope and envelope digest, bootstrap instance ID, reply intent ID,
   reserved logical-message
   ID, logical-payload ID, reply deadline, authenticated initiator/responder
   role map, both completed prelude digests, the initiator invitation-owned
   bootstrap-control commitment, and the responder contribution construction
   authenticated by C2. The last item includes the responder's exact phase
   role, contribution ID and nonce, relationship directions and direction-
   context ID, sender/receive-control key IDs, generations and public material,
   bootstrap-control key ID/generation/public material/nonce, canonical
   `ContributionCore` and digest, plus the exact invitation-possession proof
   wrapper and terminal that authenticate that construction. It does not own
   an initiator contribution ID, initiator contribution nonce, initiator
   direction-context ID, a contribution proof wrapper that C3 has not yet
   produced/authenticated, or a second endpoint's merely expected facts. No
   human reply text is owned.
2. `StageOwnedPublicFacts<S>` owns the exact locally accepted prefix listed in
   the stage map below. A retained canonical wrapper/core is owned by this
   part, not supplied beside it to a consumer. Where the legacy wrapper is
   larger than a later consumer needs, the in-memory owner may retain a
   lossless typed projection instead, but only after the dual-path and
   every-field mutation gates prove it equivalent. The later layout slice,
   not this contract, decides its byte spelling.
3. `LocalStageAndCollisionProvenance<S>` owns the complete
   `InvitationReplyCollisionAuthority` consumed by the invitation operation,
   its exact request-target/capability binding, the local role and
   invitation/reply origin, the local reply-reservation `ClientSubmissionId`,
   and the collision facts added by completed key and challenge operations.
   On the local reply-open path it also owns the exact initiator-local outgoing
   sender-control and incoming receive-control key IDs, generations and public
   projections created by that already-accepted Bundle 6B reply-open, together
   with their collision provenance. Their secret owners remain solely in
   `SRV2SECR`. They are not redrawn at contribution seal. It is never
   reconstructed from the peer-shared root.

The owner derives two different seals and they are not interchangeable:

- `peer_shared_root` is a domain-separated digest of only
  `PeerSharedHandshakeFacts`. Matching peers may converge on it. It proves no
  local collision census, local role, operation completion, or finalization
  state.
- `local_stage_provenance` is a domain-separated digest chain over the exact
  predecessor `local_stage_provenance`, nominal transition name, local role,
  collision-provenance digest, exact produced/authenticated canonical wrapper
  (or the exact lossless source-owned projection accepted for that row), exact
  canonical core, proof-terminal digest, and every complete typed result fact
  consumed by that transition. The digest frames each component with its
  nominal row/type and exact length. It proves the locally accepted prefix. It
  is not a relationship or peer-consensus digest, and an unchanged ordinary
  content/envelope digest cannot hide a substituted randomized proof/wrapper.

Both seals are derived from the owned facts. No constructor or transition may
accept either seal as a substitute for the underlying owner, and no projection
may accept a separately supplied transcript, source wrapper, relationship
projection, collision authority, binding, pin, head, manifest, scope, or
direction fact. Digest equality is an additional consistency check, never the
source of a fact.

### Exact reply-complete fact map

Invitation and reply seal/open ingress remains operation-specific. Invitation
seal constructs its invitation/header/binding from the typed local intent,
complete collision authority, request target, capability and native-generated
values; it accepts no invitation source wrapper. Invitation open obtains the
invitation only from the C1 candidate after local authority validation. Reply
seal constructs its reply from the responder invitation owner, typed local
reply intent/reservation, consuming sensitive text and native-generated values;
it accepts no reply source wrapper. Reply open obtains the reply only from the
C2 candidate and authenticates the invitation-possession proof before any
proof-covered contradiction is conflict-eligible. Only complete success moves
the exact locally produced or candidate-authenticated wrapper/core/result
facts into the invitation or reply-complete stage.

The two invitation stages own the invitation subset of
`PeerSharedHandshakeFacts` and the complete local collision provenance. The
reply-complete transition adds the reply header, reply-attempt binding, reply
envelope digest, bootstrap instance and reply-intent fields, and the exact
local reply reservation to `LocalStageAndCollisionProvenance`. It then derives and
owns only the genuinely common authenticated fact set listed above, including
the responder's exact C2-authenticated contribution construction. Reply seal
and reply open must derive byte-identical `PeerSharedHandshakeFacts` for the
same accepted exchange, but their `LocalStageAndCollisionProvenance` retains
its distinct local role and seal/open origin. The local role is independently
P0 or P1; responder never means P1 and initiator never means P0.

The reply-complete `StageOwnedPublicFacts` retains the exact locally produced
or authenticated bootstrap-reply envelope plus a lossless typed redacted
projection of the responder prelude/contribution seed, canonical contribution
core/digest, invitation-possession proof wrapper/terminal and role map. That
projection excludes the human reply text while preserving every C2 fact later
needed to prove the responder-origin C3 contribution and the C4 transcript.

The responder reply-seal transition may consume only
`Completed<BootstrapReplyConstruction>` plus its responder invitation-stage
owner and the already-bound reservation. The initiator reply-open transition
may consume only `Completed<OpenedBootstrapReply>` plus its initiator
invitation-stage owner and the already-bound reservation. The consuming result
adapter extracts the facts internally before sensitive text is handed off.
No free `ReplyCompleteStage`, root-only constructor, caller-supplied transcript,
or caller-supplied reply fact is accepted.

The exact private adapter names are
`complete_responder_reply_from_local_seal` and
`complete_initiator_reply_from_authenticated_open`. They return nominal
types selected by both origin and authenticated local role. The four exact
types are `ResponderReplySealCompleteAtP0`,
`ResponderReplySealCompleteAtP1`, `InitiatorReplyOpenCompleteAtP0`, and
`InitiatorReplyOpenCompleteAtP1`. The adapter's role-specific branch returns
only the matching type. Those nominal types share the common fact schema but
are not mutually constructible or convertible, and no origin-only or
role-only reply-complete supertype may authorize a transition. `AtP0` always
means local P0 with peer P1; `AtP1` always means local P1 with peer P0. On a
responder-origin owner that peer is the initiator, while on an initiator-origin
owner that peer is the responder.

### Exact contribution ownership at steps 0 and 1

The responder's contribution is constructed once during local bootstrap-reply
seal and authenticated once by the peer during bootstrap-reply open. Its exact
C2 construction is retained in the reply-complete owner on both endpoints.
When its chronological C3 row is later sealed, native reuses that exact core,
ID, nonce, directions, context ID and control public material; it creates only
that row's contribution proof/wrapper/envelope results and never regenerates or
substitutes the C2 construction. When the peer opens that row, C3 must
authenticate the exact candidate and prove equality with the retained C2
construction before absorbing the wrapper/core/proof terminal and result.

The initiator's local control keypairs retain Bundle 6B's existing single
generation point: successful bootstrap-reply open. Their exact public
projections and collision provenance are owned locally in
`LocalStageAndCollisionProvenance`; their secret owners remain in the endpoint
state. The initiator contribution ID, contribution nonce and incoming
relationship-direction context ID do not exist at reply completion. Native
generates each exactly once inside the initiator's applicable local
contribution-seal path (step 0 when the initiator is P0, step 1 when it is P1),
checks them against the complete owned collision census, combines them with
the already-owned local control public projections, and constructs/signs/wraps
the contribution once. No caller template, ABI slot, Dart value, retry cache,
or precomputed authority may supply any of those values. Success atomically
absorbs the new identifiers/context, their collision provenance, the exact
core/wrapper/proof terminal, complete result and replacement state; failure or
an uncommitted result leaves none reusable. The already-owned keypairs are
never redrawn in this step.

The four role/order/origin paths are fixed separately:

| Reply-complete nominal owner | Step 0 (`P0Contribution`) | Step 1 (`P1Contribution`) |
|---|---|---|
| `ResponderReplySealCompleteAtP0` | local responder seal reuses the retained responder-origin C2 P0 construction; no contribution construction value is regenerated | local responder opens the peer initiator-origin P1 candidate under C3 and absorbs it; no peer value is generated |
| `ResponderReplySealCompleteAtP1` | local responder opens the peer initiator-origin P0 candidate under C3 and absorbs it; no peer value is generated | local responder seal reuses the retained responder-origin C2 P1 construction; no contribution construction value is regenerated |
| `InitiatorReplyOpenCompleteAtP0` | local initiator seal generates its missing P0 contribution ID, nonce and direction-context ID once, uses the reply-open-owned control public projections, and atomically absorbs the construction/result | local initiator opens the peer responder-origin P1 candidate under C3, proves exact equality with the retained C2 construction, and absorbs it; no peer value is generated |
| `InitiatorReplyOpenCompleteAtP1` | local initiator opens the peer responder-origin P0 candidate under C3, proves exact equality with the retained C2 construction, and absorbs it; no peer value is generated | local initiator seal generates its missing P1 contribution ID, nonce and direction-context ID once, uses the reply-open-owned control public projections, and atomically absorbs the construction/result |

An authenticated-open transition always obtains contribution facts from its
exact peer candidate. It may validate them against owned C2 facts when the
peer is the responder, but it never creates, fills, predicts, or regenerates a
peer-origin contribution.

### Exact 24-step stage fact map

Let `C(n)` be the nominal stage after chronological control step `n`, with
`C(-1)` the reply-complete owner. `C(n)` owns all facts in `C(n-1)` plus exactly
the row addition below. Every row addition contains the typed control operation
ID, content nonce, content digest, envelope digest, and deadline from the same
successful `Completed` result. It additionally owns the exact
produced-or-authenticated canonical wrapper/core and derived proof-terminal or
binding facts in that row.

Seal construction and open authentication are different contracts. A seal may
never accept a pre-signed, proof-complete or terminal-complete wrapper that the
seal operation itself is responsible for producing. Its semantic construction
core is derived from `C(n-1)` wherever possible. Only a semantic field that the
mechanical census proves non-derivable may cross in that row's explicitly named
untrusted unsigned construction template. Such a template contains no
operation ID, generated content nonce, generated key ID/material, signature,
proof, wrapper terminal or final digest. The row-specific constructor validates
every template field against the predecessor and then native performs exactly
one generation/signing/wrapping/sealing execution.

Open accepts no seal construction template. Its source is the exact candidate
wrapper obtained through HPKE open and authenticated under the row's C3--C15
chain. The open path compares the authenticated semantic core with the owned
predecessor and absorbs the exact authenticated wrapper/core/proof terminal
only on complete success. There is no shared `Validated<Row>Source` spanning
seal/open and no signed wrapper echo from Dart.

The fixed split and stage addition are:

| Step | Seal construction core/template | Open authenticated input | Facts owned only after the same call's `Completed` |
|---:|---|---|---|
| 0 | role/origin split: responder-origin P0 reuses the exact retained C2 construction; initiator-origin P0 generates its contribution ID, contribution nonce and direction-context ID once inside this seal, uses its reply-open-owned control public projections, and accepts no construction template | exact peer P0 candidate authenticated by C3; responder-origin candidate must also equal the retained C2 construction; open generates no peer fact | exact produced/authenticated wrapper, canonical core, proof-terminal digest, operation ID, construction identifiers/provenance where locally generated, content/envelope digests and deadline |
| 1 | role/origin split: responder-origin P1 reuses the exact retained C2 construction; initiator-origin P1 performs the same one-time local generation using owned control projections after the exact step-0 predecessor; no construction template is permitted | exact peer P1 candidate under C3; responder-origin candidate must also equal retained C2 construction; P0/P1 substitution rejected and open generates no peer fact | exact P1 wrapper/core/proof terminal and complete result; newly generated local identifiers/provenance are absorbed atomically and the bootstrap-transcript digest becomes derivable |
| 2 | `P0TranscriptConfirmationCore` derived from the owned transcript and both contributions; only a residual unsigned P0 confirmation template is permitted | candidate P0 confirmation wrapper under C4 | exact wrapper/core/proof terminal and result |
| 3 | symmetric P1 confirmation core derived from the same transcript and steps 0--2 | candidate P1 confirmation wrapper under C4 | exact P1 wrapper/core/proof terminal and result |
| 4 | `P0PinAckCore` derived from transcript and both confirmation facts; only a residual unsigned P0 pin template is permitted | candidate P0 pin wrapper under C5 | exact P0 wrapper/core/proof terminal and result |
| 5 | symmetric P1 pin core derived from transcript and confirmation/pin prefix | candidate P1 pin wrapper under C5 | exact P1 wrapper/core/proof terminal and result |
| 6 | P0-to-P1 `SenderAuthHeadCore` semantic template may carry only non-derivable head ID/relationship interval fields; native supplies sender-auth key ID/material and content nonce, then signs once | candidate P0-to-P1 head wrapper under C6 | exact wrapper/core/proof terminal, relationship ID, head ID/generation, generated sender-auth key ID/generation/public material, interval, nonce and result |
| 7 | symmetric P1-to-P0 unsigned head template; relationship ID must equal step 6 | candidate P1-to-P0 head wrapper under C6 | symmetric exact wrapper/core/proof terminal/head/key/result facts |
| 8 | P1-to-P0 `ReceiveEpochManifestCore` semantic template may carry only non-derivable epoch/interval fields; native supplies receive-key ID/material and content nonce, then signs once | candidate P1-to-P0 manifest wrapper under C7 | exact wrapper/core/proof terminal, epoch ID/generation, generated receive-key ID/generation/public material, interval, nonce and result |
| 9 | symmetric P0-to-P1 unsigned manifest template bound to the same relationship graph | candidate P0-to-P1 manifest wrapper under C7 | symmetric exact manifest/result facts; both direction bindings become derivable |
| 10 | P1-to-P0 response core is derived entirely from the owned P1 challenge and direction facts; native supplies only the content nonce and proof/signature | candidate P1-to-P0 response wrapper under C8 | exact wrapper/core/proof terminal, P1 challenge equality and result |
| 11 | symmetric response core derived from the owned P0 challenge | candidate P0-to-P1 response wrapper under C8 | exact symmetric wrapper/core/proof terminal/result |
| 12 | P1-to-P0 `ReceiverReadinessCore` derived from owned response/head/manifest facts; only a proven residual unsigned readiness template is permitted | candidate P1-to-P0 receiver-readiness wrapper under C9 | exact wrapper/core/proof terminal/result |
| 13 | symmetric P0-to-P1 receiver-readiness core | candidate P0-to-P1 receiver-readiness wrapper under C9 | exact wrapper/core/proof terminal/result |
| 14 | P0-to-P1 sender-readiness core derived from the complete readiness predecessor | candidate P0-to-P1 sender-readiness wrapper under C10 | exact wrapper/core/proof terminal/result |
| 15 | symmetric P1-to-P0 sender-readiness core | candidate P1-to-P0 sender-readiness wrapper under C10 | exact wrapper/core/proof terminal/result |
| 16 | P0-to-P1 proposal core derived from both owned directions/readiness facts; only a proven residual unsigned proposal template is permitted | candidate P0-to-P1 proposal wrapper under C11 | exact wrapper/core/proof terminal/result |
| 17 | P0-to-P1 armed core derived from step 16 and both directions | candidate P0-to-P1 armed wrapper under C12 | exact wrapper/core/proof terminal/result |
| 18 | P0-to-P1 commit core derived from steps 16/17 and both directions | candidate P0-to-P1 commit wrapper under C13 | exact wrapper/core/proof terminal/result |
| 19 | P0-to-P1 ACK core derived from steps 16--18 | candidate P0-to-P1 ACK wrapper under C14 | exact wrapper/core/proof terminal/result |
| 20 | P1-to-P0 proposal core derived from both directions/readiness and the complete first lane | candidate P1-to-P0 proposal wrapper under C11 | exact wrapper/core/proof terminal/result |
| 21 | P1-to-P0 armed core derived from step 20 and both directions | candidate P1-to-P0 armed wrapper under C12 | exact wrapper/core/proof terminal/result |
| 22 | P1-to-P0 commit core derived from steps 20/21 | candidate P1-to-P0 commit wrapper under C13 | exact wrapper/core/proof terminal/result |
| 23 | P1-to-P0 ACK core derived from steps 20--22 | candidate P1-to-P0 ACK wrapper under C14 | exact wrapper/core/proof terminal/result |

Steps 0 and 1 therefore have no circular signed-source dependency and no
contribution template. Their seal facades consume one of the four exact
reply-complete/or-after-step-0 owners above. A responder-origin seal reuses its
retained C2 `ContributionCore` and construction values exactly. An
initiator-origin seal generates only the missing contribution ID, contribution
nonce and incoming direction-context ID, combining them with the local control
public projections already generated/owned at reply open; it does not
regenerate those control keypairs. Both paths construct the exact canonical
core, create the required proofs/signatures, compute the proof-terminal digest,
wrap and seal exactly once. Neither accepts a contribution core, contribution
ID/nonce/context, control material, proof wrapper, proof terminal, signed
source, or residual semantic template from the caller. The open facade instead
authenticates the exact candidate wrapper through C3, additionally enforcing
retained C2 equality for a responder-origin candidate, and absorbs it without
generation. Steps 2--23 follow their own row-specific split, not a generic
template/source registry.

For each row there are exactly two private, operation-specific consuming
adapters: `advance_<row>_from_local_seal` accepts only the sender endpoint's
nominal `Completed<SealedBootstrapControl<RowFamily>>`, and
`advance_<row>_from_authenticated_open` accepts only the recipient endpoint's
nominal `Completed<OpenedBootstrapControl<RowFamily>>`. Each adapter verifies
the fixed sender/recipient roles, exact predecessor stage, complete result
members, exact produced-or-authenticated wrapper/core/proof-terminal equality,
state/public bindings, collision non-reuse, and predecessor seals before it
constructs `C(n)`. The two adapters are not a shared enum/trait dispatch
surface. Their private implementation may share non-authority parsing helpers,
but there is no generic
`transition<S,T,P>`, generic `ExactStageTransition`, function-pointer advance,
caller family tag, or reusable completion token.

The frozen `<row>` names, each with exactly the two suffixes above, are:

```text
p0_contribution
p1_contribution
p0_transcript_confirmation
p1_transcript_confirmation
p0_pin_acknowledgement
p1_pin_acknowledgement
p0_initial_heads
p1_initial_heads
p0_receive_manifest
p1_receive_manifest
p0_receive_possession_response
p1_receive_possession_response
p0_receiver_readiness
p1_receiver_readiness
p0_readiness
p1_readiness
p0_first_activation_proposal
p1_first_activation_armed
p0_first_activation_commit
p1_first_activation_commit_acknowledgement
p1_second_activation_proposal
p0_second_activation_armed
p1_second_activation_commit
p0_second_activation_commit_acknowledgement
```

These names describe private nominal adapters, not ABI symbols. There is no
method that accepts an arbitrary row name, `Family`, sender, predecessor, or
result payload.

Each adapter runs inside the operation-specific safe facade before the
`Completed` publication escapes. The prior authority is moved into that call,
and success returns replacement state, the complete operation result, and the
next authority together; there is no second caller-invoked “advance” call. For
seal, deadline and source equality come from the already validated typed input
and native construction. For open, they come from the successfully
authenticated candidate header/content. The adapter may extend the private
result with an owned stage-fact projection required for this atomic return, but
it may not ask the caller to echo those facts.

The generated sender-auth pair from steps 6 and 7 and the generated receive-key
pair from steps 8 and 9 are owned in both `StageOwnedPublicFacts` and the local
collision census. The stage validates their logical role, generation,
relationship/direction binding, public-material validity, and non-collision
before publication. A later state/public/direction projection borrows those
exact owned pairs; it cannot accept replacements beside the stage owner.

### Exact challenge-stage fact map

The challenge lane is interleaved between `C(9)` and `C(10)` and has two
nominal stages: `AfterP0Challenge` and `AfterP1Challenge`. For each sender,
the local-seal adapter consumes only
`Completed<SealedReceiveKeyPossessionChallenge>` and the authenticated-open
adapter consumes only
`Completed<OpenedReceiveKeyPossessionChallenge>`. Each extracts and owns:

- the fixed sender, recipient, relationship direction and context ID;
- bootstrap instance ID, transcript digest, P0 and P1 pin terminal digests;
- epoch ID/generation, receive-key ID/generation, manifest terminal and
  sender-head terminal for that direction;
- challenge ID, header digest, plaintext digest, ciphertext digest,
  encapsulation digest, envelope digest and expiry; and
- the domain-separated challenge-secret commitment and plaintext-nonce
  commitment from the same completed lane, but never either raw value.

Challenge seal has no caller source slot. It derives its public direction,
head, manifest, receive-key and pin facts only from `C(9)`, consumes the one
typed expiry/currentness authority, and generates the challenge ID, secret and
nonce inside the operation. Challenge open uses only the fixed candidate
envelope as untrusted source ingress and validates its structural/direction/
manifest/key bindings against `C(9)`. Under C16, even a successfully opened
Base-mode plaintext whose candidate-derived bindings disagree is
`RejectedUnauthenticated`, never conflict. Only a complete C16 success absorbs
the non-secret challenge projection into the next stage.

`AfterP1Challenge` owns both records and proves cross-lane uniqueness for the
challenge IDs, both collision commitments, plaintext digests and envelope
digests. Each record is bound to the exact `peer_shared_root`, its direction
facts from `C(9)`, and the local stage predecessor. The response transitions
at steps 10 and 11 consume the applicable owned challenge record to reconstruct
the 554-byte response core; no separate response core or challenge authority
may be supplied by a caller.

The exact private challenge adapters are
`record_p0_challenge_from_local_seal`,
`record_p0_challenge_from_authenticated_open`,
`record_p1_challenge_from_local_seal`, and
`record_p1_challenge_from_authenticated_open`. Each is defined only on its
exact predecessor authority and returns only its named next authority.

### Exact finalization and relationship-open map

`C(23)` owns the complete two-direction relationship facts:

- the one relationship ID and both context IDs/directions;
- both sender-head IDs/generations, sender-auth key IDs/generations/public
  materials, active intervals, nonces and terminal digests;
- both epoch IDs/generations, receive-key IDs/generations/public materials,
  manifest intervals, nonces and terminal digests;
- both pin terminals, sender/receiver readiness terminals, and all eight
  activation proposal/armed/commit/ACK terminals; and
- the P0 and P1 bootstrap-control commitments, four direction/control
  commitments, and both phase-owned scope-binding digests.

There are exactly two branch-specific local-seal adapters. P0-local consumes
only `Completed<SealedBootstrapControl<OpenFinalization>>` produced with the
P0 endpoint proof map and yields `AfterLocalP0FinalizationSeal`; P1-local does
the symmetric operation and yields `AfterLocalP1FinalizationSeal`. Each stage
adds the local operation ID, content nonce, content digest, envelope and
envelope digest, deadline, local role, recipient role, local scope-binding
digest, peer scope-binding digest, and exact finalization core/terminal facts.
The adapter verifies that every finalization terminal/control fact is borrowed
from `C(23)`. A standalone scope digest, endpoint proof map, or finalization
source cannot be substituted.

Each finalization seal derives its P0 or P1 semantic core from the exact
`C(23)` readiness/activation terminals, direction controls, endpoint proof
map, roles and scopes. If the mechanical census proves one semantic field is
not derivable, only the branch's explicitly named unsigned finalization
construction template may carry it. That template contains no operation ID,
content nonce, proof, signature, wrapper terminal or final digest. The facade
validates it against `C(23)`, native supplies every generated value, creates
both endpoint-local strict proofs, constructs the wrapper and seals exactly
once. A pre-signed or proof-complete finalization wrapper is never a seal
input.

Finalization open accepts no expected signed source or construction template.
It obtains the peer finalization wrapper only from the exact
M8-025-selected candidate envelope, then applies C15's canonical and both
endpoint-local strict-proof chains against `C(23)`. Carrier,
inner-self-digest, final-digest and HPKE faults remain unauthenticated; only
C15 proof-covered contradictions may conflict after that chain. No raw scope,
proof map or relationship source crosses beside the stage owner.

Their exact private names are `seal_local_p0_finalization` and
`seal_local_p1_finalization`. The exact peer-open adapters are
`open_peer_p1_finalization_at_p0` and
`open_peer_p0_finalization_at_p1`. There is no common role-parameterized
finalization transition.

There are exactly two branch-specific peer-open adapters. The P0-local adapter
accepts only `AfterLocalP0FinalizationSeal`, the exact persisted P1 envelope
selected for P0 by M8-025, and
`Completed<OpenedBootstrapControl<OpenFinalization>>` for authenticated P1.
The P1-local adapter is symmetric. Each verifies local receipt equality, peer
sender/recipient, selected-for role, opposite scope binding, deadline,
envelope/digest equality, distinct operation ID/content nonce/envelope digest,
and the full `C(23)` relationship facts. It then owns the peer operation ID,
content nonce, content digest, envelope/digest, deadline, scope and terminal
facts and yields only `RelationshipOpenAtP0` or `RelationshipOpenAtP1`.

The relationship-open stages own both finalization lanes and the complete
`C(23)` relationship facts. Established seal/open projections may borrow only
the exact direction selected from that owner. A successful established-message
operation returns the same relationship-open owner unchanged beside the
complete result; it does not advance or rebuild it. Replay and established
intent remain separate operation-specific M8-025 authorities and are not added
to the staged public authority.

Established seal accepts only consuming `ChatTextV1` plus the fixed
operation-specific intent slots; direction, relationship, sender head,
manifest, keys, generations, pins and scope are borrowed from
`RelationshipOpenAtP0/P1`. Established open obtains all message source bytes
from its C17 candidate and may compare them only with that owned direction and
the typed replay authority. There is no direction/source/relationship input
beside the relationship-open owner. Successful established operations return
the same owner unchanged rather than absorbing message/replay facts into it.

### Global ownership and rejection rules

Every stage contains only its exact prefix, using the recurrence above. It must
reject a gap, reorder, duplicate, cross-role transition, changed
`peer_shared_root`, changed local collision provenance, result from another
endpoint, or fact whose producing operation is not the consumed `Completed`
value. It never contains bootstrap-reply or established human payload bytes; a
raw challenge secret or plaintext nonce; secret seeds, provider private keys,
or `SRV2SECR` entries; replay/pre-cutoff/retirement decisions; a serialized
operation-progress array; durable-commit/outbox claims; or arbitrary extension
fields.

Every public, direction, state-graph, progress, challenge, finalization and
relationship-open projection is a borrow or deterministic derivation from one
owned stage. A projection constructor that also accepts any authority-bearing
fact listed in this map is forbidden. In particular, matching a stage digest
while accepting a caller-supplied `BootstrapTranscriptProjection`,
`RelationshipBindingProjection`, `PriorKeyCollisionProjection`, scope-binding
digest, or finalization fact as authority is a contract violation. The sole
operation-byte ingress is either the seal row's explicitly named unsigned
semantic construction template, if its need is mechanically proven, or the
open row's exact candidate. A seal template becomes usable only as a private
row-specific validated construction input; an open candidate becomes usable
only after its exact C1--C17 authentication chain. Neither becomes a
projection-constructor argument, and no validated source spans seal and open.

### Error ordering for owned-stage validation

Operation-specific stage ownership is trusted local input. Its canonical
shape, exact nominal stage, local role/origin, complete presence, digest-chain
consistency, collision provenance, predecessor/result equality, state/public
binding and source-validation context are validated before endpoint-state
provider derivation, entropy, signing, HPKE or candidate authentication. Any
failure is `AuthenticatedStateConflict` and performs no provider or operation
work. A malformed candidate is not allowed to mask a defective local stage.

After local-stage validation, candidate and untrusted-source classification is
fixed exclusively by the accepted Bundle 6B C1--C17 matrix. There is no generic
“authenticated candidate mismatch becomes conflict” rule. The exact Bundle 7
mapping is:

- **C1 sealed invitation:** every candidate-derived defect remains
  `RejectedUnauthenticated`, including a successfully Base-mode-opened
  invitation whose contents disagree with retained facts. C1 establishes no
  initiator authorship and therefore permits no candidate-derived conflict.
  Only independently trusted local state/collision-authority faults may be
  `AuthenticatedStateConflict`.
- **C2 bootstrap reply:** only contradictions covered by the successful
  invitation-possession proof and complete request/reply/role/reservation chain
  may conflict. Outer final digest, framing, HPKE and every pre-proof defect
  remain unauthenticated.
- **C3 contribution:** only contradictions covered by both role-correct strict
  contribution-control proofs may conflict. Carrier, final-digest and HPKE
  defects remain unauthenticated.
- **C4 transcript confirmation:** only proof-covered transcript/predecessor
  contradictions may conflict. Unbound wrapper and final-digest defects remain
  unauthenticated.
- **C5 pin ACK:** only proof-covered pin/transcript contradictions may
  conflict. Carrier and self-digest defects remain unauthenticated.
- **C6 initial heads:** only proof-covered head/key/predecessor contradictions
  may conflict. Carrier, final-digest and HPKE defects remain unauthenticated.
- **C7 receive manifest:** only proof-covered manifest/key/predecessor
  contradictions may conflict. Carrier, final-digest and HPKE defects remain
  unauthenticated.
- **C8 receive-possession response:** only proof-covered response/replay
  contradictions may conflict. Carrier, final-digest and HPKE defects remain
  unauthenticated.
- **C9 receiver readiness:** only proof-covered receiver-readiness/predecessor
  contradictions may conflict. Wrong variant, wrapper, final-digest and HPKE
  defects remain unauthenticated.
- **C10 readiness:** only proof-covered sender-readiness/predecessor
  contradictions may conflict. Wrong variant, wrapper, final-digest and HPKE
  defects remain unauthenticated.
- **C11 activation proposal:** only proof-covered activation/predecessor
  contradictions may conflict. Wrapper, final-digest and HPKE defects remain
  unauthenticated.
- **C12 activation armed:** only proof-covered armed/predecessor contradictions
  may conflict. Wrapper, final-digest and HPKE defects remain unauthenticated.
- **C13 activation commit:** only proof-covered commit/predecessor
  contradictions may conflict. Wrapper, final-digest and HPKE defects remain
  unauthenticated.
- **C14 activation commit ACK:** only proof-covered ACK/predecessor
  contradictions may conflict. Wrapper, final-digest and HPKE defects remain
  unauthenticated.
- **C15 open finalization:** only contradictions covered by both endpoint-local
  role-correct finalization proofs over both lanes and every required
  predecessor may conflict. Carrier, inner-self-digest, final-digest and HPKE
  defects remain unauthenticated.
- **C16 receive-key-possession challenge:** every candidate-derived defect is
  `RejectedUnauthenticated`, including valid Base-mode plaintext with a bad
  direction, manifest, key, challenge or retained-graph binding. C16 permits no
  candidate-derived conflict because it has no sender-auth proof.
- **C17 established message:** only signed/HPKE-covered identity reuse,
  nonminimal/equality/payload or retained-graph contradiction may conflict
  after the strict sender-auth and Base-mode chains both succeed. The
  signature-external final envelope digest, prefix/body length, trailing
  wrapper bytes, proof bytes that fail verification and all bytes outside the
  TBS remain permanently unauthenticated.

Seal-side untrusted bytes, where a row's mechanical census permits a residual
unsigned semantic construction template, follow the existing Bundle 6B seal
rule: malformed/noncanonical containers that have not established typed
authority are `RejectedUnauthenticated`; invalid typed authority, wrong stage,
role/schedule mismatch, collision/reuse, or contradiction with the owned graph
is `AuthenticatedStateConflict`. A template may never contain or claim an
operation ID, generated nonce/key, proof, signature, wrapper terminal or final
digest. A divergence created only after successful native construction is
`InternalFailure`. Genuine provider availability retains its separate status.
No new diagnostic or sixth private result is introduced.

Invitation-open collision-authority completeness and request-target/capability
binding remain pre-provider local-stage checks. Candidate invitation/reply/
control collision facts are still C1 candidate facts and therefore remain
`RejectedUnauthenticated` even after Base-mode open; they do not become
conflict merely because a collision census exists.

### Mandatory pre-manifest core refactor

This is an implementation gate, not merely a layout calculation. Before the
37-row ABI manifest or any prototype can be frozen, the private core must add
the staged authority constructors/transitions above and refactor every Bundle
6B public/progress/state-graph consumer behind narrow proven-equivalent
projections:

- `BootstrapControlPublicAuthority<F>` must consume the applicable staged
  authority plus only the current seal row's private
  `Validated<Row>Construction` derived from owned facts and any permitted
  unsigned semantic template. Open obtains its source only from the
  authenticated candidate result. Both paths borrow every authority-bearing
  transcript/relationship/collision fact from the stage and must not call
  `Bundle3ConditionalTerminal::bootstrap_control_sources` or `source_for` to
  consult a future retained wrapper;
- `AuthenticatedBootstrapControlConstruction<F>` and
  `OpenedBootstrapControlContent<F>` must internally own the exact
  locally-produced or candidate-authenticated canonical wrapper (or the exact
  reviewed lossless source-owned projection), canonical core, and
  proof-terminal digest in addition to their existing operation ID, content
  nonce, and content digest. These provenance members have no independent
  getter or Dart/ABI output. The applicable named transition consumes them
  once into `StageOwnedPublicFacts<S>` so the stage digest is never computed
  from the three ordinary result fields alone;
- `BootstrapControlOperationProgress` must bind to the canonical redacted-
  authority's complete locally owned prefix rather than only a shared root,
  caller-supplied predecessor list, or `core::ptr::eq` terminal identity, while
  preserving exact prefix, collision, generated-key, state-binding,
  finalization, terminalization, and role-mask checks;
- `DirectionPublicAuthority` must be derived only from the direction facts,
  keys, manifests, heads, and canonical protocol-terminal digests present at
  and borrowed from its allowed stage; it must not accept a separately supplied
  `RelationshipDirectionBindingProjection`;
- `PriorKeyCollisionProjection`, endpoint inventory/state-authority
  construction, receive-possession checks, and established state-graph checks
  must preserve their complete existing validation and collision semantics;
  and
- finalization seals, persisted-envelope projections, barriers, and open-lane
  authorities must borrow the exact owned relationship and scope facts and
  bind the same peer-shared root, local-stage provenance, roles, deadlines,
  envelope digests, and local/peer distinction without storing a terminal
  pointer or accepting a scope/finalization fact beside the stage owner.

For every retained qualification vector, a test-only dual-path oracle must
prove the new narrow projection accepts exactly the public facts accepted by
the legacy terminal-backed consumer and produces the same canonical operation
core/result. Mutations of every consumed fact must fail in the same or earlier
authentication class. Production code may not use the legacy terminal as a
fallback after this proof.

Only after that refactor passes independent review may the exact stage field
census, ordering, local magic/version/domain separation, encoded lengths, and
caps be calculated and frozen. The calculation must prove that each retained
field has an actual later consumer and that all forbidden payload/secret ranges
are absent. Unknown numeric layout values remain unresolved; this addendum
does not guess them.

## Pure rehydration contract

Bundle 7 must add operation-specific safe core rehydrators. Every
rehydrator is pure and fallible. It may parse fixed bytes, compare values, and
perform deterministic canonical digest recomputation. It may not:

- call an OS entropy source or any injected RNG;
- generate an ID, nonce, key, signature randomizer, or encapsulation;
- derive or instantiate a provider private key;
- call HPKE seal/open, hybrid sign/verify, or any Bundle 6B production
  lifecycle/seal/open operation;
- mutate, consume, re-encode, or return a replacement endpoint state;
- create a retry cache, hidden counter, global/thread-local progress owner, or
  native handle; or
- publish a partial authority after any failure.

Provider-backed secret-state validation remains inside the one requested
Bundle 6B operation after caps, canonical inputs, public graph, M8-025 facts,
and rehydrated authority have passed their prescribed pre-provider checks.

### Redacted-authority parsing

The parser returns only the nominal `Bundle7RedactedPublicAuthority<S>` allowed
by the typed operation. It validates canonical shape, stage-specific presence,
the immutable root, every deterministic digest/equality binding, and the
current operation's exact predecessor prefix. For every present transition it
recomputes `local_stage_provenance` over the exact nominal row, predecessor,
role, collision facts, exact produced/authenticated wrapper or lossless
source-owned projection, canonical core, proof-terminal digest, and complete
typed result framing. It rejects wrapper/core/proof-terminal substitution or
recombination even when the ordinary content or envelope digest remains
unchanged. It never returns or internally constructs
`Bundle3ConditionalTerminal`; there is no terminal ABI slot, pointer identity,
serialized Rust-memory image, or legacy fallback.

### Endpoint inventory rehydration

`ExactEndpointStateBindings` is reconstructed from the applicable
`Bundle7RedactedPublicAuthority<S>` and public predecessors borrowed from that
same owner. The requested
typed symbol, authenticated role/direction, exact required predecessor
presence, and rehydrated chronological progress select the one permitted
`EndpointWorkflowInventory`.

The adapter then constructs `IndependentEndpointWorkflowWitness` and
`ExactEndpointInventoryAuthority` only after the complete equality and exact
inventory checks pass. It never accepts a raw phase number, inventory enum,
role-mask bitmap, capability-owner boolean, or `next_step` value from Dart.

The three empty-state meanings remain distinct. A non-deferred typed lifecycle
or invitation operation plus its exact authority/predecessor slots must
disambiguate them; empty `SRV2SECR` alone never does. The two deferred
lifecycle meanings gain no construction path from this rule.

### Bootstrap-control progress rehydration

`BootstrapControlOperationProgress` is reconstructed anew for one call from:

- the parsed stage-specific `Bundle7RedactedPublicAuthority<S>`, its owned
  chronological fact prefix, peer-shared root, and local-stage provenance;
- the current operation's exact state/public bindings;
- and the challenge and finalization records owned by that stage.

There is no canonical general progress token. The ABI never accepts or returns
a serialized `BootstrapControlOperationProgress`, raw 26-entry array, caller
count, iterator, map, list, bitmap, next-step field, or terminalized boolean.

The stage type fixes the exact predecessor set for each typed symbol. Every one
of the 26 chronological bootstrap-control steps has its own fixed identity:
family, sender role, recipient role, seal/open side, and ordinal. The
corresponding successful result already yields:

- one 32-byte control operation ID;
- one 32-byte content nonce; and
- one 48-byte typed content digest as a complete public result member.

These values enter the authority only when the operation-specific transition
consumes their `Completed` result. They are never later caller slots or one
caller-indexed array. The progress rehydrator reads the owned operation ID and
content nonce; the owned typed digest remains available to later
authority/result checks but is not falsely treated as a member of the present
Rust progress struct. The rehydrator requires exactly the prefix applicable to
the requested operation, rejects a gap, wrong family/role/ordinal, duplicate ID
or nonce, all-zero ID or nonce, or conflicting typed result binding, and
reconstructs the two fixed 26-member internal arrays losslessly.

The two `INITIAL_HEADS` steps additionally bind the generated P0 `A01` and P1
`A10` 32-byte keyset IDs plus exact 1,988-byte public material. The two
`RECEIVE_MANIFEST` steps bind the generated P0 `RE10` and P1 `RE01` 32-byte key
IDs plus exact 1,216-byte public material. Those bindings come from the
applicable staged `Bundle7RedactedPublicAuthority` and must match the current endpoint state
through the ordinary Bundle 6B provider-validation path. They are not exposed
as per-key Dart getters or caller-editable progress fields.

For each of the two receive-possession challenge lanes, rehydration accounts
for exactly:

- challenge ID: 32 bytes;
- domain-separated challenge-secret commitment: 48 bytes;
- domain-separated plaintext-nonce commitment: 48 bytes; and
- typed complete challenge-plaintext digest: 48 bytes.

The ID and plaintext digest are already typed canonical values. The two
commitments are new minimal local fixed-width values whose domain strings and
SHA-384 construction remain exactly those in Bundle 6B source. Raw secret and
raw plaintext nonce bytes are never returned or persisted by this boundary.
All four values publish atomically with the challenge state/envelope/result and
must be supplied together for a present lane. The first three reconstruct the
present Rust progress record exactly; the typed plaintext digest reconstructs
the later follow-up/response authority and 554-byte response core and is not
misrepresented as a progress member. The challenge ID must equal the ID in the
exact challenge envelope; every derivable digest/binding must be recomputed and
compared.

The single local-finalization record contains exactly the authenticated local
role selected by its fixed lane plus the 32-byte operation ID, 32-byte content
nonce, and 48-byte envelope digest from that successful finalization seal. The
role is implied by the typed lane slot and is not a caller boolean. Its exact
envelope and deadline are owned by the branch-specific local-finalization stage
and are not separate inputs to a later projection.

`next_step` is derived from the exact required predecessor prefix. The
terminalized condition is derived only from the complete local-finalization
record plus successful peer-finalization open result and exact state/public
bindings. Neither is accepted as bytes. This reconstructs losslessly all 26
operation IDs and nonces, all generated key bindings, both challenge records,
local finalization, terminalization, and chronological position without a
second durable native state.

### Finalization rehydration

The adapter reconstructs `P0FinalizationSeal` or `P1FinalizationSeal` from the
fixed local lane's successful construction fields and exact envelope. It
reconstructs the corresponding M8-025 persisted peer lane from the exact peer
envelope, digest, deadline, peer-shared root, local-stage provenance,
protocol-terminal digest bindings, scope binding, sender, and recipient already
present in the owned stage and the operation-specific M8-025 selection.

`FinalizationBarrier::bind_p0`/`bind_p1` semantics remain unchanged. The
adapter may construct `P0FinalizationOpenAuthority` or
`P1FinalizationOpenAuthority` only for the dedicated open-finalization symbol
after local and peer lanes, roles, scope, peer-shared root, local-stage
provenance, protocol terminal digest, envelope digest, and selection all match.

The ABI cannot cryptographically prove that M8-025 committed a row. It trusts
the operation-specific M8-025 invocation and exact persisted predecessor bytes
under the already-approved protected transaction. Bundle 7 therefore makes no
new durable-commit proof claim and adds no serialized persisted-lane token.

## Challenge follow-up and 554-byte response reconstruction

`ChallengeFollowUpAuthority` and `ChallengeResponseAuthority` never cross as
Rust structs. They are reconstructed from:

- the parsed applicable `Bundle7RedactedPublicAuthority` and direction;
- the exact canonical challenge envelope, envelope digest, and fixed
  challenge-lane record, including the plaintext digest, owned by that stage;
- the required expiry value; and
- the exact state/public receive-key binding.

The adapter recomputes the header, ciphertext, encapsulation, and envelope
digests available from the canonical envelope and compares every redundant
field. It reconstructs the challenge authority with no raw challenge secret or
plaintext nonce.

For receive-possession-response seal/open, the adapter consumes the appropriate
follow-up/response authority and reconstructs the exact 554-byte response core
using the accepted Bundle 6B field order. The first 522 bytes are fixed by the
authenticated graph, challenge ID, challenge envelope digest, challenge
plaintext digest, receive-key ID, and receive-key generation. Bytes `522..554`
remain zero in the expected-core template because the response operation
generates and inserts its own content nonce. The adapter must compare every
source-covered field used by `response_core_graph_matches`; it must not accept
a caller-provided raw 554-byte expected core as authority.

Positive tests must reproduce the production `into_response_core` bytes
exactly. A mutation of any graph/challenge field, wrong response sender,
nonzero template tail, or cross-lane substitution must fail before any Bundle
6B operation or provider call.

## M8-025-owned authority and intent slots

These slots transport facts that native cannot infer. They remain
operation-specific and are never combined into a generic invocation envelope.

### Pre-cutoff abandon authority

No canonical M8-025 attempt/workflow record currently exists from which native
can prove that capability-preserving abandon remains before the irreversible
cutoff. This addendum therefore defines no projection, codec, witness
constructor, cap, or ABI prototype for it.

The symbol name remains one of the exact 37 final allowlisted names and its
manifest row is fixed to `DEFERRED_M8_025_AUTHORITY`.
`sigrelay_v2dev_abi_v1_abandon_attempt_preserving_reusable_capability` must not
appear in the generated header, export table, native library, or Dart binding
until a separate M8-025 authority contract defines the durable attempt
identity, reset generation, state/public root binding, and positive committed
cutoff evidence and receives independent review. A stub returning an error is
also forbidden because it would freeze an unauthoritative prototype.

### Authenticated retirement authority

No canonical M8-025 authenticated-retirement decision record currently exists.
The exact request-seal target, authenticated capability, typed digests, and
state/public binding are necessary but cannot themselves prove the workflow's
retirement decision. This addendum therefore defines no projection, codec,
witness constructor, cap, or ABI prototype for it.

The `sigrelay_v2dev_abi_v1_retire_capability` name remains in the exact 37-name
final allowlist and its manifest row is fixed to
`DEFERRED_M8_025_AUTHORITY`. It is omitted from generated header, export table,
native library, and Dart binding until a separate reviewed M8-025 contract
defines positive authenticated decision evidence. Neither symbol invocation,
an expiry/delete flag, nor possession of the capability graph is retirement
authority.

These two deferred rows do not reopen the accepted symbol set. They reserve
the final names while allowing `initialize_capability` and the other 34
operation symbols to proceed through the repaired slices. The release-excluded
ABI contains 35 executable symbols until both deferred rows are separately
closed; its eventual complete v1 set is exactly the accepted 37 and no more.

### Receive-possession expiry authority

The expiry slot is required and exactly one canonical `u64be` timestamp. Its
meaning is the M8-025-selected expiry/currentness fact for this challenge. The
adapter constructs `IndependentReceivePossessionExpiryWitness` only for the
typed challenge symbol after the timestamp matches the applicable graph and
candidate/construction. There is no separate trusted-clock boolean, and native
makes no trusted-clock claim.

### Established intent authority

Established seal/open uses four required existing fixed-width slots:

- typed logical-message ID: exactly 32 bytes;
- typed client-submission ID: exactly 32 bytes;
- typed logical-payload ID: exactly 32 bytes; and
- client-created-at: exactly one canonical `u64be` timestamp.

The dedicated symbol and exact bindings permit construction of
`IndependentEstablishedIntentWitness` and `EstablishedIntentAuthority`.
There is no aggregate intent DTO, raw intent-valid boolean, or caller-selected
payload bucket.

Invitation and reply intent fields likewise remain individually named existing
canonical slots: sender-conversation reference, request-client-message ID,
client-created-at, reply-intent ID, reserved logical-message ID,
logical-payload ID, bootstrap-instance ID, and reply deadline, together with
the exact canonical predecessors consumed by their private operations.

The reply `ClientSubmissionId` decision is closed here. The accepted Bundle 6B
contract assigns it to the durable reply reservation, even though the current
private reply structs omit it. Both `seal_bootstrap_reply` and
`open_bootstrap_reply` therefore require one additional typed, nonzero,
exactly 32-byte `ClientSubmissionId` ABI input using the same nominal ID type
as established send intent, not a new reply-only namespace. Before either
prototype is frozen, the core must add a nominal
`ReplyIntentReservationAuthority` whose
production constructor consumes that ID together with the exact
`ReplyIntentId`, reserved-first-reply `LogicalMessageId`, reserved
`LogicalPayloadId`, bootstrap-instance ID, and reply deadline. The reply seal
input and open authority must consume it and return the same typed
client-submission ID as a complete local result member.

`ClientSubmissionId` is not added to an M8-022 wire object and is not a remote
authenticated claim. It remains a locally authoritative, opaque fixed slot;
M8-025 persists it with the reply intent and `Completed` result and must reuse
it unchanged after a crash. Native binds all reservation members within one
call, returns them as one typed result association, and rejects a mismatch
against the reservation association owned by the current invitation/reply
stage; M8-025 enforces equality when selecting the durable stage and intent
before a first call or crash retry. Exact
committed duplicates are served from the stored result without
resealing/reopening. No new aggregate reservation codec is introduced.

### Established replay authority

Established open receives two individually named optional prior-binding slots:

- prior established-content digest: absent or exactly 48 bytes; and
- prior established-envelope digest: absent or exactly 48 bytes.

They are all-or-none. Both absent means M8-025 has no prior successful result
for this exact durable intent. Both present means the prior binding is exactly
that pair. One present, a wrong length, all-zero digest, or a binding to a
different intent is invalid canonical authority. Presence replaces a raw
fresh/prior boolean.

The adapter constructs `EstablishedReplayAuthority::fresh` or `::prior` only
after binding the pair to the exact established intent. An exact committed
duplicate is served from M8-025's stored `Completed` result record without invoking
native. A changed reuse may invoke authenticated validation with the prior pair
and can become `AUTHENTICATED_STATE_CONFLICT` only under the accepted C17
classification.

## Optional presence and capacity rules

- Required byte slots have one exact accepted length, except existing
  variable-size canonical envelopes/text whose accepted min/max or discrete
  size set is already frozen.
- Optional presence is represented only by `len == 0` versus the slot's one
  exact present length. The pointer remains non-null and participates in the
  accepted pointer/alignment policy even when its byte range is empty.
- No optional slot accepts an all-zero fixed-width value as a spelling of
  absence. Existing type-level nonzero rules still apply when present.
- Paired or grouped presence is all-or-none: replay digest pair; every
  challenge lane's four values; every generated key's ID plus complete public
  material; and every finalization record's required fields.
- Each typed symbol has a fixed compile-time predecessor-presence pattern.
  There is no caller count, list length, array length, bitmap, map, iterator,
  or trailing extension section.
- Under-capacity behavior remains the prior contract's all-maxima/no-execution
  rule. Rehydration does not begin until every input cap and every output
  capacity has passed.
- Existing exact widths derivable from source may be entered directly in the
  manifest. After the mandatory core refactor, the exact encoded lengths/caps
  still requiring mechanical calculation are the staged
  `Bundle7RedactedPublicAuthority` encodings, capability collision projection
  if needed, and invitation/reply collision projection if needed. The two
  deferred lifecycle rows define no authority cap.

Collision graphs should be reconstructed from canonical public graph and
predecessor slots wherever complete. If source census proves that
`CompleteCapabilityCollisionAuthority` or `InvitationReplyCollisionAuthority`
contains required facts with no existing canonical enclosing predecessor, the
manifest may add one minimal fixed operation-specific opaque collision
projection for that operation family. It must preserve the current fixed
optional-array bounds, namespaces, completeness, and collision semantics. It
must not become individual per-key Dart inputs, a generic collection, or an
evolving native-owned collision database. Its exact layout and cap require the
same mechanical source census and independent review.

## Complete 37-symbol non-byte inventory

Every row below names all nominal internal authority/result categories that
must be eliminated or reconstructed before its ABI prototype is frozen.
`State` always means the one unchanged canonical `SRV2SECR` input and
replacement output and is not repeated as a new carrier.

1. `initialize_capability`: `InitializeCapabilityInput`,
   `CompleteCapabilityCollisionAuthority`, including
   `CapabilityIdentityCollisionGraph`, `AssignedStateKeyIdGraph`,
   `CompleteXWingPublicGraph`, and `CompleteHybridPublicGraph`; existing
   environment/request-target IDs and issue/expiry slots;
   complete `InitializedCapability` canonical cores and typed digests.
2. `abandon_attempt_preserving_reusable_capability`:
   `ExactEndpointInventoryAuthority`, `AuthenticatedCapabilityGraph`,
   `IndependentPreCutoffWorkflowWitness`, `PreCutoffAbandonAuthority`; nominal
   `AttemptAbandoned` has no success payload. Row status is exactly
   `DEFERRED_M8_025_AUTHORITY`; no prototype or export is frozen.
3. `retire_capability`: `ExactEndpointInventoryAuthority`,
   `AuthenticatedCapabilityGraph`,
   `IndependentRetirementAuthenticationWitness`,
   `AuthenticatedCapabilityRetirementAuthority`; `CapabilityRetired` becomes
   its typed capability ID and two existing typed digest slots. Row status is
   exactly `DEFERRED_M8_025_AUTHORITY`; no prototype or export is frozen.
4. `seal_sealed_invitation`: `InvitationSealStateAuthority`, request-target
   and capability canonical cores, invitation/request intent fields,
   `InvitationReplyCollisionAuthority`, including
   `InvitationReplyIdentityCollisionGraph`,
   `InvitationReplyStateKeyIdGraph`, its fixed eight-member optional X-Wing
   public array, and fixed fifteen-member optional hybrid-public array;
   `SealedInvitationConstruction` becomes
   its exact envelope, envelope digest, header, invitation, and request-binding
   canonical slots plus replacement state.
5. `open_sealed_invitation`: `InvitationOpenStateAuthority` and
   `OpenSealedInvitationAuthority`, which owns and consumes the required
   operation-input `InvitationReplyCollisionAuthority`, including
   `InvitationReplyIdentityCollisionGraph`,
   `InvitationReplyStateKeyIdGraph`, its fixed eight-member optional X-Wing
   public array, and fixed fifteen-member optional hybrid-public array. Native
   validates complete local collision authority and exact request-target/
   capability binding before provider/candidate work, then compares
   candidate-derived invitation/reply/control facts against it only after the
   accepted authentication chain while retaining C1's all-candidate-faults-
   unauthenticated rule. `OpenedSealedInvitation` becomes envelope
   digest, header, invitation, and request-binding canonical slots; successful
   open moves the consumed collision authority into the responder
   invitation-stage `Bundle7RedactedPublicAuthority`.
6. `seal_bootstrap_reply`: `ReplySealStateAuthority`, exact invitation graph,
   `ReplyIntentReservationAuthority`, including the required typed 32-byte
   `ClientSubmissionId`, `SensitiveBootstrapReplyText`, bootstrap instance and
   deadline, `InvitationReplyCollisionAuthority`; complete
   `BootstrapReplyConstruction` becomes exact envelope/digest/header/reply-
   binding slots, the same typed `ClientSubmissionId`, the responder's exact
   C2-authenticated contribution construction/provenance, and exactly one of
   `ResponderReplySealCompleteAtP0` or
   `ResponderReplySealCompleteAtP1` according to the authenticated local role.
7. `open_bootstrap_reply`: `ReplyOpenStateAuthority`,
   `OpenBootstrapReplyAuthority`, `ReplyIntentReservationAuthority`, including
   the required typed 32-byte `ClientSubmissionId`,
   `InvitationReplyCollisionAuthority`; `OpenedBootstrapReply` becomes exact
   envelope digest/header/reply binding, one consuming sensitive-text output,
   the same typed `ClientSubmissionId`, the exact authenticated responder C2
   construction, and exactly one of `InitiatorReplyOpenCompleteAtP0` or
   `InitiatorReplyOpenCompleteAtP1`. The transition also retains the existing
   reply-open-generated local control public projections and collision
   provenance; no initiator contribution ID, nonce, or direction-context ID is
   generated yet.
8. `seal_contribution`: parsed reply-complete
   `Bundle7RedactedPublicAuthority`,
   `BootstrapControlPublicAuthority<Contribution>`,
   `BootstrapControlStateAuthority`, exact prior progress and deadline. A
   responder-origin row reuses its exact C2 construction. An initiator-origin
   row generates the missing contribution ID, nonce and direction-context ID
   once in native, uses the reply-open-owned control projections, and accepts
   no construction template;
   `SealedBootstrapControl<Contribution>` becomes envelope/digest/deadline,
   the three fixed construction fields, exact wrapper/core/proof-terminal
   provenance, any same-call initiator construction/collision additions, and
   replacement state, all atomically.
9. `open_contribution`: the same family-specific staged-public/workflow/
   progress authorities and expected deadline plus the candidate; C3
   authenticates the exact peer contribution wrapper, enforces retained C2
   equality when the peer is the responder, absorbs the peer-origin facts, and
   no seal construction template or native generation crosses this path;
   `OpenedBootstrapControl<Contribution>` becomes envelope digest and the
   three fixed opened-content fields.
10. `seal_transcript_confirmation`: the common seal authorities/results for
    `TranscriptConfirmation`.
11. `open_transcript_confirmation`: the common open authorities/results for
    `TranscriptConfirmation`.
12. `seal_pin_ack`: the common seal authorities/results for
    `PinAcknowledgement`.
13. `open_pin_ack`: the common open authorities/results for
    `PinAcknowledgement`.
14. `seal_initial_heads`: the common seal authorities/results for
    `InitialHeads`, plus the generated sender-auth key ID/public binding added
    to state and redacted graph.
15. `open_initial_heads`: the common open authorities/results for
    `InitialHeads`, including the peer sender-auth binding added to the
    redacted graph/progress reconstruction.
16. `seal_receive_manifest`: the common seal authorities/results for
    `ReceiveManifest`, plus the generated receive-key ID/public binding added
    to state and redacted graph.
17. `open_receive_manifest`: the common open authorities/results for
    `ReceiveManifest`, including the peer receive-key binding added to the
    redacted graph/progress reconstruction.
18. `seal_receive_possession_response`: common response-family seal authority
    plus rehydrated `ChallengeResponseAuthority` and exact reconstructed
    554-byte expected response core; standard sealed-control result fields.
19. `open_receive_possession_response`: common response-family open authority
    plus rehydrated `ChallengeFollowUpAuthority` and exact reconstructed
    554-byte expected response core; standard opened-control result fields.
20. `seal_receiver_readiness`: the common seal authorities/results for
    `ReceiverReadiness`.
21. `open_receiver_readiness`: the common open authorities/results for
    `ReceiverReadiness`.
22. `seal_readiness`: the common seal authorities/results for `Readiness`.
23. `open_readiness`: the common open authorities/results for `Readiness`.
24. `seal_activation_proposal`: the common seal authorities/results for
    `ActivationProposal`.
25. `open_activation_proposal`: the common open authorities/results for
    `ActivationProposal`.
26. `seal_activation_armed`: the common seal authorities/results for
    `ActivationArmed`.
27. `open_activation_armed`: the common open authorities/results for
    `ActivationArmed`.
28. `seal_activation_commit`: the common seal authorities/results for
    `ActivationCommit`.
29. `open_activation_commit`: the common open authorities/results for
    `ActivationCommit`.
30. `seal_activation_commit_ack`: the common seal authorities/results for
    `ActivationCommitAcknowledgement`.
31. `open_activation_commit_ack`: the common open authorities/results for
    `ActivationCommitAcknowledgement`.
32. `seal_open_finalization`: common finalization-family seal authorities,
    the derived local P0/P1 finalization construction core plus only a
    mechanically proven unsigned semantic template validated before execution,
    `P0FinalizationSeal`/`P1FinalizationSeal`,
    `FinalizationEnvelopeForPersistence`, local finalization receipt fields,
    progress, and standard sealed-control result fields.
33. `open_open_finalization`: common finalization-family open authorities and
    the exact peer candidate authenticated under C15, plus
    `P0/P1FinalizationSeal`, `M8025PersistedP0/P1FinalizationEnvelope`,
    `FinalizationBarrier`, and `P0/P1FinalizationOpenAuthority`; standard
    opened-control fields and terminalized progress are reconstructed, not
    serialized.
34. `seal_receive_key_possession_challenge`:
    the step-10 staged `Bundle7RedactedPublicAuthority`,
    `ReceivePossessionStateAuthority`, `DirectionPublicAuthority`, progress,
    `ReceivePossessionExpiryAuthority` and witness;
    `SealedReceiveKeyPossessionChallenge` becomes exact envelope/digest,
    lossless challenge-lane fields, and rehydratable
    `ChallengeFollowUpAuthority` plus replacement state.
35. `open_receive_key_possession_challenge`:
    the step-10 staged `Bundle7RedactedPublicAuthority`,
    `ReceivePossessionStateAuthority`, `DirectionPublicAuthority`, progress,
    expiry authority and witness; `OpenedReceiveKeyPossessionChallenge`
    becomes lossless challenge-lane fields and rehydratable
    `ChallengeResponseAuthority` plus replacement state.
36. `seal_established_epoch_message`: the relationship-open staged
    `Bundle7RedactedPublicAuthority`, `EstablishedStateAuthority`,
    `DirectionPublicAuthority`, terminalized progress,
    `EstablishedIntentAuthority` and
    witness, `ChatTextV1`/`EncryptedContentCore`; complete
    `SealedEstablishedEpochMessage` becomes exact envelope and all six typed
    public identity/digest result members plus replacement state.
37. `open_established_epoch_message`: the relationship-open staged
    `Bundle7RedactedPublicAuthority`, `EstablishedStateAuthority`,
    `DirectionPublicAuthority`, terminalized progress,
    `EstablishedIntentAuthority` and
    witness, `EstablishedReplayAuthority` and witness; complete
    `OpenedEstablishedEpochMessage` becomes the one consuming
    `ValidatedChatTextV1` output plus every accepted typed ID, digest,
    direction, generation, custody, timestamp, bucket, and length member listed
    by Bundle 6B, together with replacement state.

For rows 8 through 33, “common” expands to the legacy
`Bundle3ConditionalTerminal` dependency that the mandatory refactor must
eliminate, the applicable staged `Bundle7RedactedPublicAuthority`,
`BootstrapControlPublicAuthority<F>`,
`ExactEndpointStateBindings`, `EndpointWorkflowInventory`,
`IndependentEndpointWorkflowWitness`, `ExactEndpointInventoryAuthority` ->
`BootstrapControlStateAuthority`,
`IndependentBootstrapControlProgressWitness`,
`BootstrapControlOperationProgress` (including rehydrated
`PriorKeyCollisionProjection`, `ReceiveChallengeCollisionRecord`, and
`LocalFinalizationRecord` members), and the applicable seal-only derived
construction core/residual unsigned template or open-only authenticated
candidate source,
`BootstrapControlSealInput<F>`/`BootstrapControlOpenInput<F>`,
`AuthenticatedBootstrapControlConstruction<F>` or
`OpenedBootstrapControlContent<F>`, each with its internal exact wrapper or
reviewed lossless projection, canonical core, proof-terminal digest, and three
ordinary result fields, plus enclosing `Completed<T>`. Only the already-frozen
ordinary result fields become ABI outputs; the provenance members move
directly into the next staged authority. The manifest may not abbreviate those
types away.

“Common” does not mean a generic source or template slot. The manifest must
spell the exact seal construction-core derivation, any proven residual unsigned
template, and open candidate family/type for each row in the 24-step map.
Challenge seal, invitation/reply seal, and established seal retain their
explicitly different construction rules above; every open obtains source only
through its fixed authenticated candidate path.

Rows 4 and 5 publish the applicable invitation authority; rows 6 and 7 consume
it and publish the reply-complete authority; every successful row 8 through 35
consumes its exact prior staged authority and publishes its exact next staged
authority; rows 36 and 37 require the relationship-open stage and return it
unchanged. No row may accept a later-stage authority or claim a sibling lane's
unseen result.

The 35 executable rows map the closed `LifecycleResult<T>` variants directly
to the accepted seven-code ABI table. The two deferred rows freeze neither a
prototype nor executable status behavior. No rehydrator creates a sixth
private result, changes authentication ordering, or introduces detailed
diagnostics.

## Dart and product privacy boundary

- The standalone qualification Dart binding moves every graph, authority,
  progress-predecessor, challenge, finalization, replay, and state value only
  as opaque `Uint8List`/nominal byte owners.
- Dart does not parse, combine, split, regenerate, normalize, inspect, log, or
  expose per-key fields from the redacted graph or local projections.
- A seal row may accept one explicitly named unsigned semantic construction
  template only if the mechanical census proves a residual field cannot be
  derived. Dart transports that opaque row-specific template but never creates
  or supplies operation IDs, generated nonces/keys, proofs, signatures,
  proof-terminals, signed wrappers or final digests. An open row transports
  only its opaque candidate and never a seal template or expected signed
  source.
- There is no Dart workflow-phase enum, generic authority builder, progress
  editor, generic semantic-template builder, signer/proof builder, replay
  boolean, key getter, candidate parser, or 554-byte response-core constructor.
- Sensitive bootstrap-reply and established-message text retains the prior
  exact-size zeroizing native ownership and one consuming M8-025 handoff.
  Dart-heap wiping remains best effort and is not a protected-memory claim.
- The new redacted/public local values reveal no human payload or raw challenge
  secret/nonce. They remain protected local workflow material because their
  IDs, timing, and relationship topology are metadata.
- The binding exposes only the 35 executable methods while the two lifecycle
  rows remain `DEFERRED_M8_025_AUTHORITY`. It must not declare placeholder
  methods or dynamically probe for those symbols.

No user-visible behavior changes. The practical cost is larger typed ABI
signatures, bounded deterministic rehydration, and additional protected local
metadata that M8-025 was already required to commit for crash/replay safety.

## Crash, replay, and persistence implications

- Every seal still commits replacement state, exact envelope and produced
  canonical wrapper/core/proof-terminal facts, operation intent, complete typed
  result, redacted graph update if any, and all new local projection fields in
  one M8-025 transaction before emission.
- Every open still commits replacement state, the exact authenticated candidate
  wrapper/core/proof-terminal facts and replay binding, complete typed
  result/readable payload, redacted graph update if any, and acknowledgement
  outbox in one transaction before acknowledgement or rendering.
- A crash before that transaction makes every returned state/result/projection
  nonexistent. Recovery reuses only caller-bound durable intent and invokes a
  fresh construction under the accepted rules.
- A crash after commit parses only the exact stored staged
  `Bundle7RedactedPublicAuthority`, whose owned fact map already contains the
  consumed prior `Completed` members, each exact produced/authenticated
  wrapper or accepted lossless source-owned projection, canonical core,
  proof-terminal digest, and fixed challenge/finalization facts, to rehydrate
  progress and narrow authorities.
  It never constructs a `Bundle3ConditionalTerminal`, reseals, redraws,
  reopens for discovery, or reconstructs a missing result by guessing.
- Missing or partially present grouped projection fields are ambiguous durable
  state and therefore conflict/freeze inputs under M8-025 policy, not a request
  to infer progress from `SRV2SECR`.
- A committed exact duplicate is answered from its stored `Completed` record without a
  native operation. Failure repetitions retain their existing coarse
  disposition rules.
- Bundle 7 itself owns no storage transaction, rollback detector, trusted
  clock, outbox, replay ledger, or freeze record.

## Rejected alternatives

The following remain forbidden:

- embedding public workflow/progress/replay/finalization facts in `SRV2SECR`;
- a second evolving native “progress state” input/output or serialized
  `BootstrapControlOperationProgress` token;
- a generic ABI request/response or authority envelope;
- a generic source slot, source-family enum, source token, source registry or
  router; treating untrusted source bytes as authority; or accepting a raw
  transcript/relationship graph beside a staged owner;
- any pre-signed, proof-complete or terminal-complete seal input; any seal-side
  signed-wrapper echo; a generic semantic template or template registry; or a
  raw signer/proof API or Dart reconstruction of a signature, proof,
  proof-terminal or signed wrapper;
- handles, callbacks, retained pointers, global/thread-local workflow state,
  generic dispatch, caller operation IDs, or dynamic symbol selection;
- raw phase/inventory/next-step/terminalized/fresh/prior/pre-cutoff/retire
  booleans;
- caller arrays, maps, counts, arbitrary predecessor lists, per-key slots, or
  Dart key/public-graph inspection;
- retaining bootstrap-reply human content in the redacted graph;
- retaining raw challenge secret/plaintext nonce or exposing them to Dart;
- adding ordinary app imports, loaders, `jniLibs`, Windows `third_party`, CMake
  install rules, staging, packaging, release selectors, backend paths, or
  existing libsignal-bridge changes.

## Revised implementation order

This addendum inserts a core design/implementation gate before the prior
manifest slice. Acceptance of the prior contract did not authorize bypassing
this repair.

0. Freeze this authority-carrier/rehydration closure and obtain independent
   exact-byte ABI/security and Dart/privacy acceptance.
1. Implement and independently review the staged
   `Bundle7RedactedPublicAuthority` constructors/transitions and refactor every
   legacy terminal-backed Bundle 6B public/progress/state-graph/finalization
   consumer behind proven-equivalent narrow projections. Add the typed reply
   `ClientSubmissionId`/`ReplyIntentReservationAuthority` seam. No ABI
   manifest, FFI prototype, or export is frozen in this slice.
2. Mechanically calculate the staged authority and any unavoidable minimal
   local projection layouts/caps; freeze the complete 37-row manifest, with
   exactly two `DEFERRED_M8_025_AUTHORITY` rows, the 35 executable prototypes,
   generated C header, seven-code table, secrecy/presence/rehydration rules,
   and absence gates. No export executes a core operation.
3. Add the staged authority parser and pure inventory, progress, challenge,
   and finalization rehydrators with complete mutation and no-provider/
   no-operation call-graph tests. No FFI export.
4. Add the narrow safe operation-specific core facade and complete typed
   member serialization/consumption tests. No FFI export.
5. Add internal multi-input/multi-output caller-memory machinery and exhaustive
   atomic-publication boundary tests.
6. Add only the `initialize_capability` lifecycle export. The abandon and
   retirement names remain unexported deferred rows.
7. Add invitation/reply exports and complete first-constructor transition
   coverage, including durable reply `ClientSubmissionId` reuse.
8. Add the thirteen bootstrap-control family pairs with full staged-authority
   provenance and 26-step crash/rehydration coverage.
9. Add receive-possession-challenge and established-message pairs, including
   challenge/replay projection coverage.
10. Add the standalone 35-method opaque Dart binding and compile/source absence
    gates for both deferred symbols.
11. Run the approved release-excluded macOS, Android, and Windows ABI cadence.
12. Run final conformance, source/provenance, export, ordinary-path absence,
    existing-libsignal regression, and independent security/privacy review.

Every slice still requires bounded independent review before the next security
surface broadens.

## Acceptance gates for this repair

- Before manifest work begins, production Bundle 7 operation paths contain no
  `Bundle3ConditionalTerminal` construction, reconstruction, pointer identity,
  `bootstrap_control_sources`, `source_for`, or legacy fallback. Test-only
  equivalence oracles remain isolated from production.
- The staged transition suite proves both invitation/reply origins and every
  contribution, confirmation, pin, head, manifest, challenge, possession,
  readiness, activation, and finalization transition accepts only its exact
  prior stage and never exposes or claims a future fact.
- Static/source gates reject a generic stage transition trait, generic
  transition struct, function-pointer transition, generic completion token,
  root-only constructor, caller family/step tag, and any production projection
  constructor that accepts an authority-bearing transcript/source/
  relationship/collision/scope/direction/finalization fact beside a stage
  owner. Each named transition consumes its exact nominal `Completed` result.
- The owned-fact mutation matrix substitutes every field named in the
  reply-complete, 24-step, challenge, finalization, and relationship-open maps
  independently. It covers omission, zeroing, cross-peer substitution,
  cross-role substitution, same-kind substitution from a second valid graph,
  wrong predecessor, wrong result, and digest-preserving recombination. Every
  mutation fails before provider/operation work unless it is an untrusted
  source/candidate mutation governed by its exact C1--C17 row above.
- Provenance mutation tests independently replace the exact wrapper (or
  accepted lossless source-owned projection), canonical core, and
  proof-terminal digest with the corresponding field from a second valid
  randomized construction while holding the ordinary typed result,
  content digest, and envelope digest fixed wherever their format permits.
  Parsing and the next transition reject every recombination before provider
  or operation work. The matrix covers both locally produced seal facts and
  authenticated-open facts and never treats an unchanged result digest as
  proof of wrapper provenance.
- Type/source gates prove each bootstrap-control `Completed` owner carries its
  exact produced/authenticated wrapper or reviewed lossless projection,
  canonical core, and proof-terminal digest until its named transition moves
  them into the next stage. No three-field-only
  operation-ID/content-nonce/content-digest transition, caller resupply,
  public getter, or ABI/Dart provenance output exists.
- Seal/open ingress tests cover every named row under the split contract. For
  steps 0 and 1 they cover all four reply-complete nominal owners, both
  initiator/responder role orderings, and both local seal/authenticated-open
  origins. They prove responder-origin seal reuses the exact retained C2
  contribution construction; initiator-origin seal generates its contribution
  ID, nonce and direction-context ID exactly once, uses but never redraws the
  reply-open-owned control key projections, and atomically binds the new
  collision provenance. Contribution seal accepts no semantic template,
  caller-generated identifier/context/control material, or proof wrapper.
  Contribution open authenticates and absorbs only the exact peer candidate,
  generates nothing, and enforces C2 equality when that peer is the responder.
  Every later seal likewise derives its semantic core and
  rejects any template field for operation ID, generated nonce/key, proof,
  signature, proof-terminal, wrapper terminal or final digest. Every open
  authenticates only its exact candidate under C1--C17 and accepts no seal
  template or expected signed source. Omission, wrong family/role/direction/
  schedule, cross-graph substitution, noncanonical bytes and independently
  mutated fields receive the exact accepted seal or C1--C17 disposition. No
  construction input or validated source crosses rows, and no generic source
  slot, semantic template, enum, token, list, registry or router exists.
- Reply/contribution role-origin mutation tests prove all four exact nominal
  reply-complete types exist and no role-only or origin-only substitute exists.
  For each of the four matrix rows, they reject local-role flips, responder/
  initiator origin swaps, C2 responder-construction substitution, reuse of an
  initiator ID/nonce/context from another valid attempt, redraw of reply-open
  control keypairs, caller-supplied initiator construction facts, regeneration
  on retry, and any open path that generates or predicts peer values. Crash
  tests prove an uncommitted initiator seal publishes no generated identifier,
  context, collision fact, wrapper, result, or state, while retry after a
  committed `Completed` consumes the persisted owner and never redraws it.
- Invitation-open provenance tests prove omission, incomplete local presence,
  cross-request-target/capability substitution, and pre-provider ordering
  mutations in `InvitationReplyCollisionAuthority` fail as
  `AuthenticatedStateConflict` before provider/candidate work. Candidate-byte
  mutations that prevent authentication remain `RejectedUnauthenticated`;
  every candidate-derived collision or retained-graph mismatch remains
  `RejectedUnauthenticated` under C1 even after successful Base-mode open.
- The final manifest has exactly 37 rows, exactly two rows marked
  `DEFERRED_M8_025_AUTHORITY`, and exactly 35 executable prototypes. Every
  non-deferred non-byte input/result is expanded to a reviewed canonical
  source, fixed-width slot, or minimal local projection.
- The complete source census proves whether each capability and invitation/
  reply collision datum is derivable from canonical predecessors; any residual
  projection is exact, bounded, operation-specific, and opaque.
- Golden/mutation tests prove `Bundle7RedactedPublicAuthority` retains every
  required public fact while excluding bootstrap-reply/established plaintext,
  raw challenge secret/nonce, secret state/seeds, and progress/replay/
  finalization markers.
- Dual-path equivalence is measured over independently built legacy and staged
  owners for every retained vector: it compares the complete derived
  public/direction/progress/finalization projection and canonical operation
  core/result, then performs the every-field substitutions above. A test that
  builds both paths from the same terminal allocation, checks only pointer or
  root equality, or exercises only the happy-path terminal is not evidence.
- Static call-graph and injected-counter tests prove authority parsing,
  inventory, progress, challenge, and finalization rehydration call no RNG,
  provider, Bundle 6B operation, state mutation, or hidden cache.
- All 26 operation IDs/content nonces reconstruct in exact order, while every
  associated typed content digest remains a complete validated result member;
  every omission, gap, reorder, wrong role/family, duplicate, or mutation fails
  before provider/operation execution.
- Both generated sender-auth and receive-key bindings reconstruct and match the
  authenticated graph and endpoint state through the ordinary operation path.
- Both challenge lanes reconstruct ID, secret commitment, plaintext-nonce
  commitment, and plaintext digest exactly; no raw secret/nonce crosses.
- The exact 554-byte response-core reconstruction matches production positive
  bytes and rejects every source-field, lane, sender, and zero-tail mutation
  with C8's exact classification.
- Finalization rehydration proves both local seals precede either peer open,
  exact persisted peer-envelope selection, correct role/scope/public-authority
  root binding, and no serialized durable-commit claim.
- Reply tests prove the required 32-byte `ClientSubmissionId` is bound to the
  exact reply reservation on seal and open, returned unchanged, persisted in
  the complete result, and rejects changed/cross-intent reuse without changing
  any M8-022 byte.
- Export/header/Dart absence tests prove abandon and retirement remain absent
  while their rows are `DEFERRED_M8_025_AUTHORITY`; no stub or guessed codec
  exists. Later activation requires a separately reviewed M8-025 authority
  contract.
- Replay tests cover both-absent, both-present matching, one-present, wrong
  length, all-zero, cross-intent, exact duplicate bypass, and authenticated
  changed-reuse conflict.
- Crash tests at every publication boundary prove no partial state, envelope,
  result, graph, challenge record, finalization record, or progress predecessor
  becomes observable or rehydratable.
- Exact recursive source/ABI/Dart absence gates reject state expansion, general
  progress token, generic envelopes/dispatch, handles, raw flags, per-key Dart
  access, sensitive graph retention, ordinary app paths, loaders, staging,
  packaging, backend, release, delivery, and shipping exposure.
- Classification tests reproduce every accepted C1--C17 negative, including
  C1 candidate-derived collision/graph disagreement, all C16 Base-mode-only
  binding cases, and C17 signature-external digest/wrapper mutations. Those
  cases must never return `AuthenticatedStateConflict`.

## Next gate

Independent exact-byte review of this superseding repair against input
checkpoint `6e500c77d25d5202515fe11c60d753ae0418e34c`, original authority-gap base
`c3e24ccb5601a29505ba173537c057b482279b8c`, and the accepted Bundle 6B/7
contracts.

- `ACCEPT` permits only revised Slice 1's mandatory staged-authority core
  refactor, reply-reservation seam, legacy dual-path equivalence tests, and
  independent review. It does not yet permit manifest/header/export work.
- `REPAIR_REQUIRED` returns only this addendum to bounded repair and fresh
  review.
- `OWNER_GATE` applies only if review finds that closure requires changed
  product behavior, wire bytes, custody/persistence semantics, retry/freeze
  behavior, ordinary runtime selection, release, or delivery.
- Drift stops fail-closed.
