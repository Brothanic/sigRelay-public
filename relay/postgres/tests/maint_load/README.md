# postgres-maint-load (C9)

Run the registered Long obligation under an exclusive heavy slot using the
lane's pinned Rust and cache environment.

```sh
scripts/check --long --only postgres-maint-load
```

The Long item selects the full-scale test exactly. For a local smoke under
the lane tool, use the separately named test with eight warm-up windows.

```sh
cargo test --manifest-path relay/Cargo.toml --offline --locked -p sigrelay-relay-postgres --test maint_load small_maint_load_smoke -- --ignored --exact --nocapture --test-threads=1
```

The full test opens the full 8,044-slot pool with product PostgreSQL settings,
the real maintenance login and 13 concurrent serving connections. It creates
stale candidates using real admitted transactions aborted at the fixture hook.
All 13 initial fetches probe 256 candidates. Later calls see tightened bounds.
Each reader pauses 10 ms between fetch cycles and submits an admission every
fourth cycle until the maintenance tick returns. The test requires zero
unexpected serving, gate, permit, worker and maintenance refusals across
the tick. It records candidate counts and nearest-rank fetch p50/p99, and
checks progress and permit headroom during pre-burn. At least one fetch must
wait behind a maintenance hold or request. The count, max and nearest-rank
p99 cover successful fetches that entered the gate's wait path, from the
first encounter until read admission. Both wait statistics must meet the
catalog design §5.4 block-pause bound of `B_wait − 1 s`. It measures per-gap permits,
the post-CLOCK cap and the age and span margins.

The physical phases separately seed raw 1-byte and 4-KiB parts to the largest
admitted charge sum for the fixed 128 MiB limit. Each pattern moves from an
unfrozen source into a destination without a VM fork, moves again with a
synchronized-scan hint that wraps around the source, then expires. The test
checks physical allocation and the capacity model after each phase. A file-only
sampler watches all initially non-FREE slots and the first 64 FREE heads. It
adds one page to account for the new index metapage during reindex. Its peak is
sampled, with the all-times bound supplied by the CAP-MOVE capacity model.
Exact gate-pause p99 must stay within `B_wait − 1 s` in every measured phase.

WAL insertion positions and visible checkpoint counter deltas bracket each
warm-up or measured attempt. The checkpointer is asynchronous, so its counters
describe what became visible between the samples. The concurrent phase also
reports fetch latency for requests completed entirely inside pre-burn. The
run keeps production settings and does not isolate checkpoint cost from the
rest of maintenance. The test asserts two synthetic seeded startups, one on
the live test's end state and one on a fresh fixture pool. The end-state
seed uses the non-FREE slots from the preceding unseeded restart.

Record wall time and sampled process RSS and cluster disk externally. The
shared cluster fixture stops each cluster, confirms the loopback port closed
and removes its private files on drop.
