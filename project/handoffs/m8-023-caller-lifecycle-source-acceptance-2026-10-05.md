# M8-023 — conditional caller-lifecycle composition accepted

2026-10-05. All 24 source and 10 privacy requirements are satisfied; no pending
finding or required source repair. This is **conditional source composition**,
not execution of the four original tests. No new compilation or test occurred.

## Evidence

Evidence root: (internal process record).

- Independent `review-final/contract.json`: 48,275 bytes, SHA384 `c87aeed8e7ca3a6720ed364fce66ee84c191c99b40d4d0f5e651bbb70faf2e378bc1e95c6ff183dde15eed220dd9ca5f`.
- Private manager receipt: 50,888 bytes, SHA384 `7bc61653b3ebb2958df05519b6678dc9b00aa77a85057854ad5c3a7069d36b9bbb895c53aff7287ba1dba973748b528e`.
- Separately sealed design `618b6333` / 6,617 bytes and blind baseline `33e156b0` / 47,819 bytes remain immutable. Parent verified 4,300 references, all 4,224 frozen inputs, 12 source files / 133 source spans, 17 review artifacts and 87 native Rust HEAD blobs; index/staging and four unrelated changes preserved.
- Exact source remains 3,503,829 bytes, SHA384 `116f5ca7fe9c5e47e73365f9205ede27391164df48a314e1431e706fa39871757b57b2bdd2cf4adad14aea23f497c200`. No production or test-source edit.

## Exact accepted boundary

The accepted AP prefix returns from `row0_four` at current C60520. Under the
retained premises, C60523 moves the four endpoint states into the explicit tuple
and destroys them in tuple order. At C60524 the remaining initialized authorities
and own oracles are destroyed; their two reply payloads add two protected owners,
for six total. Moved-from bindings are not counted or dropped again. Ordinary
metadata/history/key boxes and vectors deallocate normally, not by association
with a protected field. The four already-ended ordinary before-state copies
remain two original sites used in two lanes, with lane-local lifetimes; AO's
three sites are distinct. No retrospective erasure is claimed.

Exact zeroize 1.9.0 dispatch is `Zeroizing::drop` → `Box<[u8]>::zeroize` →
`IterMut<u8>` → per-u8 volatile zero and optimization barrier, then ordinary Box
field destruction/deallocation. It is not the bulk-slice specialization. Source
invocation, conditional abstract writes and physical erasure are different claims.
Only the first two are supported under the stated semantics.

Selected application TLS values are finite ordinary data or absent options, with
no retained custom cross-key destructor dependency. No total TLS destruction
order is assumed. Standard/platform invocation and completion are explicit
hypotheses, not locally audited implementation evidence. The process-wide
lifecycle hook/Once persists after join; fresh TLS does not imply global isolation.

Each fixed wrapper is considered independently: P0/P1 × RestorePreflight /
SelectedNegative, current C60526–60580. Successful spawn, conditional body return,
normal selected application and runtime teardown, then join `Ok(())` imply the
second unwrap and unit test-function return. Stop before libtest scheduling,
result publication, process exit, other tests or later protocols. This is not a
four-test campaign observation. Retained per-arrangement prefix counts are
24 valid / 4 restored / 0 conflicts for RestorePreflight and 24 / 4 / 4 for
SelectedNegative; no new measured counts.

## Premises, interpretations and preserved errors

Retain exact AP P1–P5, AI/AK/AM resource extensions, AM-NORMAL-OUTPUT and AP-F-N1.
This includes complete source/provider/configuration/input correspondence,
finite successful-result repeatability, fresh nonreentrant TLS/inactive controls,
the original larger live graph and normal output/noninterfering process hooks.
Add explicit Rust move/drop/binding/field and standard container semantics,
trusted compiler/target zeroize behavior, normal finite allocator/deallocator
primitives, successful OS spawn, scheduling and normal thread/TLS runtime.
These primitive assumptions do not assume the selected application destructor
or whole test succeeds; finite owner traversal and callback closure were inspected.
The complete premise matrix is retained in the independent and parent reports.

AR-FINAL-N1–N4 preserve runtime-assumption visibility, noncircular allocator
conditions, exact six-buffer/copy scope and source-window rather than global
measured-zero claims. Private-key drops, metadata traces, allocator/barrier/TLS
and synchronization work are not globally zero. No initialized-TLS count was
observed. The designer heading-extraction error and reviewer's comment-matching
checker error were preserved and corrected; output truncations were recovered
by narrower reads. No product failure or execution retry occurred.

Before the local documentation commit, parent diff inspection refreshed Git index
stat metadata. The exact pre-commit guard refused it before commit side effects.
Both physical versions are retained; all 7,130 logical staged entries are identical,
staging is empty and HEAD/source are unchanged. The fresh checkpoint binds the
new index explicitly; no index restoration or consumed operation replay occurred.
Exact receipt: the private manager receipt under the evidence root.

## Remaining gates and next step

Actual original donor receiver/open/post-open finish, append/checkpoint, mutation
guard, positive reuse and full-caller behavior remain unobserved. Original normal
and failure-output privacy requires concrete qualification; AM-NORMAL-OUTPUT is
only a premise. The 32 MiB stack request proves no stack/RSS/time/disk sufficiency.
Abnormal cleanup, unconditional join and physical/all-copy/process-storage erasure
remain unproved. No fixture, source repair, compilation, test, runtime change or
push is released by this acceptance. AO's prior narrow actual observation remains
unchanged and consumed; do not replay it.

Next is one bounded source-only execution-readiness triage of the remaining
output/resource/actual-evidence gates, followed by the necessary concrete proposal
and independent review, not another invented conditional suffix. Canonical
2084/16/0 plus 18 deferred, broader equivalence, storage, ABI, multi-device and
shipping remain unchanged and open.
