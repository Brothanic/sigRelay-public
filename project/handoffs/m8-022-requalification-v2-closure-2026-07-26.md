# M8-022 append-only requalification-v2 closure

Date: 2026-07-26

Status: `ACCEPTED`

## Scope

The versioned successor at
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v2/` corrects the two
historical standalone positive families without changing or reallocating any
of the approved 179 assignments. Invitation possession signs core `0x800A`,
contribution possession signs core `0x800D`, and the remaining twelve families
sign cores `0x801A` through `0x8025`. Legacy wrapper-typed `0x8018` and both
`0x8019` alternates are explicitly rejected.

All historical allocation and evidence bytes remain immutable. Every
assignment remains ordinary-runtime `REJECT`; no runtime, persistence,
transport, release, production, stable-suite, provider-audit, complete
state-machine, or hermetic/cross-host attestation claim is added.

## Reviewed roots

- Vector package:
  `f180398ddfd47c00e54769f85599900758f5f4691398a57bbcdc097cf119942eaba093c1fa1056668d83809a3ccff741`
- CIRCL checked subset:
  `745087a84fdf251819da57044bdd973234ef797a85306e56d57bbf28424a8c39a7578855061e5b896985c1df71e052b5`
- Rust provenance:
  `2000924a18633763670204d4303af944c23835814916bd47ad41e5120dc1392c60199d64ebf811328d1366bf14296832`
- macOS/arm64:
  `df6be494a061eee7b640bbd995975a254eb4fab59dd3263f0d9ee0ddb5634c6cb210c05540b7713dbbd5575041be7524`
- Android/arm64:
  `117d317e0c0a53addc4fe3c97b43ab6ca49ed5d044bfcc7d2700d5d19a5e63c1fc513fcc75354d4bfc918dab862df2f6`
- Windows/x64:
  `e5eb1b91d407122cf21f2b74d446d4120d8f309b882fa32a1bb8b7459515a05118276062d07861a9aef6b44f7637be07`

Android and Windows both passed non-retaining self-test, independent record
authorization, append-only record, immediate read-only verification, cleanup,
and independent retained-closure review.

## Canonical owner-evidence bundle

Windows evidence baseline commit:
`b658f340704bb6ac24f1bd0c7c1b26e4e66ff687`

The fail-closed v2 combiner binds 13 exact baseline Git blobs, all 179
assignments in approved order, fourteen corrected mappings, three explicit
legacy-wrapper rejections, the six ordered evidence roots, and the preserved
nonclaims. It rejects noncanonical JSON, duplicate members, path traversal,
symlinks, authoritative input drift, receipt tampering, assignment/mapping/root
mutation, runtime acceptance, and Git replacement-object substitution.

Exact corrected owner-evidence SHA-384:

`5b7fb340960f42a01f4fce77b5e4f5f55ba809901978e0eeb26066370523e39714a31f1404224818cdb73c41e220bdfb`

Independent focused re-review returned `SHIP`: zero pending findings, zero
rejected findings, and all prior combiner findings handled.

## Owner decision

The project owner separately accepted the exact corrected digest above on 2026-07-26
in direct response to the full canonical SHA-384 gate.

The digest input artifact intentionally remains byte-for-byte
`PENDING_OWNER_ACCEPTANCE`; rewriting its status would change the accepted
digest. This separate decision record closes the owner gate and unblocks M8-023
Crypto Wave 2 against only the corrected positive-vector set.
