# M8-023 Crypto Wave 2 pre-implementation blocker

## Outcome

Crypto Wave 2 is blocked before implementation. The accepted
`m8_022_application_suite_requalification_v2` successor corrects the earlier
signed-core/TBS object-type defect, but it preserves additional positive-vector
bytes that contradict the immutable M8-022 assignments and canonical schema.

No M8-023 runtime code was changed after this finding.

## Independently confirmed positive-vector conflicts

- `AuthenticatedInvitationCapabilityCore.reuse_policy`
  - assigned `SINGLE_ACTIVE_ATTEMPT = 0x8600`;
  - accepted raw core contains `0x8000` at offset `2156`;
  - the successor generator explicitly emits the wrong value.
- `RelationshipReadiness.readiness_role`
  - assigned `DIRECTION_SENDER = 0x8900` or
    `DIRECTION_RECEIVER = 0x8901`;
  - accepted signed core contains `0x8000` at offset `220`;
  - the generator falls through to its generic `0x8000` default.
- `SenderAuthHead.predecessor_absent`
  - canonical literal is `0x0000`;
  - accepted signed core contains `0x8000` at offset `2238`.
- `ReceiveEpochManifest.predecessor_absent`
  - canonical literal is `0x0000`;
  - accepted signed core contains `0x8000` at offset `1478`.
- `BootstrapControlCarrierHeaderCore`
  - sender transcript role is `P0 = 0x8200`;
  - recipient transcript role is also emitted as `P0 = 0x8200` because a broad
    string match makes the intended recipient branch unreachable;
  - the generated carrier labels byte-identical `PinAck` plaintext as
    `CONTRIBUTION = 0x8000` instead of `PIN_ACK = 0x8002`.
- Exact-direction coupling is broken in four authenticated positives:
  - `RelationshipReadiness` signed core uses direction `0x8301` while its TBS
    uses `0x8300`;
  - `ActivationArmed`, `ActivationCommit`, and `ActivationCommitAck` have the
    same signed-core `0x8301` versus TBS `0x8300` mismatch.

The four initially identified vector files are byte-for-byte identical between
the historical package and the accepted v2 successor. The successor inherited
these errors rather than introducing them.

There is also an unresolved assignment gap in the generated
`RequestAttemptBindingCore`: `request_protocol_family` and
`request_envelope_version` both fall back to `0x8000`, but the M8-022
assignment does not define those request-specific namespaces and the contract
requires them to remain distinct from the bootstrap family/version tuple.

## Why this blocks implementation

The sealed verifier proves deterministic regeneration and artifact closure. It
does not prove that every emitted field agrees with the assigned registry,
literal, and exact-direction semantics.

Wave 2 requires typed canonical codecs and accepted-positive conformance. A
strict runtime cannot both reject unassigned or illegal values and accept these
sealed positives. Hashing the bytes without typed validation would hide the
conflict rather than implement the approved runtime contract.

## Review status

- Contract mapping found the fourteen-family signed-core/TBS mapping complete.
- Independent Rust-seam review returned `REVISE` after finding the first four
  field conflicts.
- A separate adversarial review reproduced all four byte offsets, found the
  carrier and exact-direction conflicts above, and also returned `REVISE`.
- Wave 1 remains `SHIP`; this finding concerns the accepted qualification
  positives, not the existing structural native foundation.

## Recommended recovery

Use another append-only successor. Preserve every historical package, the v2
successor, all platform evidence, and both accepted owner digests unchanged.

The next successor should:

1. replace heuristic string matching and default `0x8000` emission with
   exhaustive typed registry/literal encoders that fail on unknown fields;
2. correct the carrier roles/content type and signed-core/TBS direction
   coupling;
3. explicitly resolve the request-family/version namespace gap;
4. generate every required readiness/direction instance;
5. add semantic parse-and-validate gates for every emitted core and
   authenticated object, including registry, literal, role, direction, and
   signed-core/TBS coupling checks;
6. rerun the Rust, CIRCL, provenance, macOS, Android, Windows, combined
   evidence, independent-review, and separate owner-acceptance chain.

Do not begin runtime conformance implementation until the project owner approves that
recovery direction and the resulting successor is accepted.

## Owner decision

The project owner approved the complete recommended recovery on 2026-07-26.

- Preserve every historical package, v2 successor, platform record, seal, and
  accepted owner digest byte-for-byte.
- Begin with exhaustive read-only generator and immutable-assignment audits.
- Reconcile and independently review the exact correction contract before
  successor implementation.
- Require typed generation with fail-closed semantic parsing/validation and the
  complete Rust/CIRCL/provenance/macOS/Android/Windows, combined-review,
  canonical-combiner, and separate owner-acceptance chain.
- Keep Crypto Wave 2 runtime conformance stopped until the new successor digest
  is explicitly accepted.
