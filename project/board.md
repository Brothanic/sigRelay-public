# sigRelay Task Board

[Project entry](../README.md) · [Requirements index](../docs/knowledge-base.md)

The
[owner-signed v2_dev_2 spec](../spec/v2.md), its amendments and each assigned
charter govern implementation. M8-023 remains in progress at the prototype and
device-qualification stage. The cleanup transition has landed; the old
`cleanup/step5` assignment is historical.

## Merged units

Landing commits below are on main's first-parent history. A landing may include
several commits; Git retains implementation and review-fix history.

| Unit | Result | Landing commit |
|---|---|---|
| U1 | Strict PROTO wire profile | `a6ea7b7` |
| U0a/U0b/U2 | Wire/crypto codecs and independent vectors | `307f40d` |
| U3/U3b | Messaging, store formats, login crypto and native client shell | `36b4f46` |
| U3c | Client crypto and gate follow-ups | `ee340e9` |
| U4a | Provisioning and capability-fetch checks (A3) | `70fe5a5` |
| U4b | Relay port, TLS edge/native transport and conformance | `f4b2409` |
| U4a follow-up | Bind generation-one auth to provisioning commitments | `d0de728` |
| U7a | Typed native host bridge and memory-only Mac sender | `f99c2dd` |
| U7b | Frozen Android native toolchain and single C ABI library | `e65815e` |
| U7-K | Protected snapshots and Android Keystore integration | `c3381b2` |
| U8a | Pinned Flutter Android development shell | `1e96708` |
| U8b | Protected PROTO reference-account app provisioning | `d0338de` |
| U4-GEN-1 | Relogin and full TLS conformance follow-up | `4edb3c8` |
| U9a | Calibrated measurement core and reference loopback smokes | `f6e8b74` |
| U6 | PostgreSQL adapter and residual gate | `53669d8` |
| U6 hardening | Role isolation, definer paths and regressions | `cabf6c7` |
| U9b | TLS/PostgreSQL development measurement smokes | `29e4b5e` |
| Follow-ups | Measurement, PostgreSQL controls, session retirement, gate supervision | `f48933c`, `76f442a`, `266c9d9`, `e7a14e4` |

U6-N4 host wiring landed in `004ab22`: the measurement host uses the adapter
hooks; real 30-second-heartbeat tests verify targeted append/control wakes.

U5 (SpacetimeDB adapter) was omitted: SpacetimeDB 2.12.0 was ruled ineligible
on 2026-11-12; recheck supported retention at each milestone. It was not measured.

## Open work

| Item | State / next step |
|---|---|
| U10 device session | Chunks 1–4 merged, including r2–r4 device fixes. First S23 sessions 2026-11-14: reference checklist steps 1–4 and 7 passed (5–6 pending). TLS login over USB, lifecycle checks and 23/23 network rounds completed, but final reconciliation failed by operator miscount. Measurements remain indicative. Manual-count tooling landed in `b3561edc`; a clean baseline repeat remains pending. Reduced scope remains one phone, synthetic identities, no Windows, shaping or backend comparison. See [measurement scope](../docs/validation/prototype-measurement.md). |
| MACH-2 | A macOS development build-tool stall was diagnosed on November 13, 2026. Its investigation is retained with the development records. |
| META042-OPEN | Owner chose option 2 (bounded engine-metadata maintenance) 2026-11-14; implementation in progress. Real users stay blocked until it passes and the owner signs the spec addition. No full V2-META-042 claim; the residual scan does not settle it. |
| Verification pilot and state-machine rebuild | Initial K1 structural decoder proofs have landed. Pilot evidence is pending. [Spec §19.3](../spec/v2.md#193-verification-pilot-kani) governs full pilot acceptance. The state-machine rebuild remains planned. |

Source/build and local development smoke passes do not close multi-device,
platform, production or shipping gates. The PostgreSQL adapter's
[limits](../relay/postgres/README.md#gates-and-limits) still apply.
The board records engineering status. Live assignments and authorization are maintained in the development records.

## History

The [M8-023 task](tasks/m8-023-implement-native-v2-application-suite-runtime.md)
retains historical scope and contract links; its cleanup-era checkpoint awaits
separate reconciliation. Historical commits and tags refer to the original development repository. Earlier M8 rows and dependencies remain in that history and
[board history](archive/board-history.md). The
[September milestone account](archive/documentation-2026-09-19/README.md#milestones-and-decisions)
summarizes the pre-reorganization board and README.
The v1 stack is [retired at the frozen reference](../docs/frozen-references.md#retired-c09-v1-stack).
