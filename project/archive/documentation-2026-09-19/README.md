# Documentation history preserved on 2026-09-19

These records describe the pre-reorganization project. Historical “current”,
“next”, “pending” and “SHIP” statements apply to their recorded stage and scope. Start with the [live task](../../tasks/m8-023-implement-native-v2-application-suite-runtime.md)
for present work and the [authority index](../../../docs/knowledge-base.md) for requirements.

The task ledger contains a public account of the technical decisions and
results. The original source records, including their private coordination
details, are held in development history. New progress belongs in a bounded
phase record linked from the live task.

## Original files and SHA-384

- Original README (private development history) — `77a08c1542f6414a3cba857587bbdae0a80b5adb640539d9cc7118292e8e8d2f367dc2df70ce3a8c095c57588387fc18`
- [docs/architecture.md](architecture-before.md) — `0995922a6b6a1e4ecbb9c1c6df8a0bcd02cc06ef20810fc57a998769e2f7e9d7c86dd28e1efc59b6c370e0fdd90c4974`
- Original task board (private development history) — `3c45ba851be54e51b050459cefaf7d200b4afad3a30be86306c08ed53d972fc1f53d63bb3efdb0f5df22b4219730ecda`
- Original task ledger (private development history) — `f610945581e7263b4763a3f990f66d2d8679767a3fa0b13285a23d3ffefc81c916c4bd39af9e642bf6019a27651ee24f`. See the [public ledger](m8-023-history.md).

The original file paths now lead to current-state documents. The digests above
identify the original files. The public ledger gives the detailed chronology.

## Milestones and decisions

- Milestones 6 and 7 were complete. Milestone 8 had established trusted-device
  authority, protected local authority storage, joining-device completion,
  private reachability, and a live Windows-to-Android baseline for per-device
  fanout. The design kept readable message history and cryptographic authority
  on devices and the shared core independent of the UI.
- M8-019 closed the epoch contract in July 2026 and selected directional receive
  epochs for established relationships. Suite `0x8001` was assigned for
  development only. M8-021 accepted a five-task roadmap for an isolated
  one-device v2 scaffold. M8-020 kept production controller integration as a
  separate design task.
- M8-022 qualified a 179-row partial development wire profile. The owner
  subsequently accepted the v3 and v4 evidence packages after independent
  review. The v4 package bound invitation proofs to the completed prelude and
  contribution. On August 31, independent review accepted the v7 correction
  for a reused reply commitment. Qualification remained limited to development
  evidence, with ordinary runtime and shipping approval still withheld.
- M8-023 had implemented the first wave of a release-excluded native runtime
  with an opaque C-compatible byte-buffer interface and a replaceable Dart
  binding. Later reviews accepted bounded core work on state encoding,
  invitation and reply handling, bootstrap control, and retained-state checks.
  In September, the owner approved using the authenticated typed contribution
  nonce in results and retained history. Independent review accepted that
  correction. Broader core evidence and integration remained open.
- The planned sequence after M8-023 was an isolated relay and custody namespace
  (M8-024), client state and protected storage (M8-025), and integrated scaffold
  validation (M8-026). Windows and Android were the live qualification targets.
  Linux and iOS qualification was deferred.

## Reorganization verification

The live task was reduced from 11,411 to 108 lines; the board and README now
route to it rather than repeat the execution diary. The requirements index
links authoritative topic sections and the N1 amendment without rewriting them.
Workspace status routes to the existing blocked-final-review handoff, preserving
both original status/report snapshots outside this repo.

Checked on 2026-09-19: 118 live-document Markdown links/anchors resolve;
all six repo/workspace snapshots exactly preserve their original text;
99 protected file hashes (including contracts, frozen repair, control and Git
index) are unchanged; all 175 pending-repair execution pins still match.
Git diff whitespace checks pass. No code tests, runtime operations, reviewer
launches, commit or push were performed. Obsidian itself was not launched;
repo-local links are ordinary Markdown and require no plugin or vault copy.
At documentation-only closeout, edits were left uncommitted to preserve the
engineering handoff's HEAD/index pending final repair acceptance. That review
subsequently accepted M4, saved separately as `430fccf`; see the
[bounded acceptance](../../handoffs/m8-023-m4-result-id-repair-acceptance-2026-09-19.md).
The documentation reorganization is checkpointed separately, without changing
these preserved snapshots.
