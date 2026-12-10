# PROTO measurement harness (U9a)

This is development-only measurement machinery for INV-6/7 and
V2-META-034/036. It supplies no backend eligibility, device qualification, D3/D4
recommendation, or production latency/retention claim. The U9a driver is
**memory-only reference smoke** through the Mac native host/core/RelayPort.
It does not implement TLS LOGIN, durable custody, a rendered UI or three devices.

## Reduced first real-device session (U10; owner 2026-11-13)

This section supersedes the fleet, shaping, comparison and decision-rule
prerequisites below **for the first U10 session only**. Historical registry cells
and smoke evidence retain their definitions; none is relabelled a device result.
SpacetimeDB was ruled out; PostgreSQL is the sole remaining stack, so no backend
comparison/winner or 20% decision rule applies to this first baseline. This does
not edit the signed spec or claim broader milestone/production acceptance.

Use only the approved Galaxy S23 Ultra test device with synthetic identities in the
separate test package. Follow [first-session checklist items 1–7](../app-provisioning.md#first-device-session-u10)
and [owner boundaries](u10-device-session.md). Foreground only; second Android,
Windows, shaping, background behavior and comparison are deferred. Item 8 and
unsafe/unavailable manual subchecks are tracked as pending follow-ups.

Planned delivery path: phone loopback via USB `adb reverse tcp:P tcp:P` to the Mac
relay bound explicitly to `127.0.0.1:P`, OS-selected ephemeral port, with mapping,
owned host/cluster teardown and verification receipts even on partial failure.
No LAN/wildcard/Tailscale listener or router/firewall change. Baseline reports
record counts, delivery-time definition and available CPU/RSS/resource aggregates;
unavailable metrics stay unavailable. Cross-clock one-way time needs calibration;
local round-trip time must be labelled as such. No threshold-based acceptance rule.

**Not executable with the merged app:** Android provisioning uses the in-memory
reference relay. Native HTTPS exists but is not wired into that factory; compiled
PROTO trust, endpoint and public synthetic registration/session integration are
missing. `tools/u10-session/session.py` therefore performs local lifecycle only
and creates neither a host nor a reverse mapping. It cannot measure USB delivery.
The manager must accept a separate integration charter and review/build/gate
results before releasing that portion of a real session. Existing TLS, protected
storage and privacy obligations are preserved, not waived by reduced scope.

## Run and integration seam

With the pinned Rust first on PATH, `RUSTUP_TOOLCHAIN=1.95.0`, a lane-owned
`SIGRELAY_GATE_CACHE`, `CARGO_HOME` and `PUB_CACHE` (leave TMPDIR at its platform default), build:

```sh
cargo build --locked --offline --manifest-path client/native/Cargo.toml --no-default-features --features proto-cli --bin proto-sender
python3 tools/prototype-measure/driver.py --sender client/native/target/debug/proto-sender --scenario ordinary-baseline --output /task-owned-output/ordinary.json
python3 tools/prototype-measure/driver.py --sender client/native/target/debug/proto-sender --scenario stream-normal --output /task-owned-output/stream.json
```

Every smoke starts one explicit `127.0.0.1:0` control listener, connects the native
sender, closes/reaps it and verifies refusal. No address or port is retained in
reports. The CLI only connects to 127.0.0.1, bounds reads, counts and lifetime,
and never prints raw host events. This TCP channel carries synthetic workload
commands, clock samples and numerical observations. It is not a relay transport.
The ordinary smoke is 2 seconds at 1/s; stream is 2 seconds at 20 updates/s plus
ordinary 1/s, one synthetic receiver. Neither is a five-minute/three-device block.
The reference uses Send/Fetch with the existing core, not a new crypto/SQL path.
Its stream-shaped smoke does not exercise a persistent subscription. Direction
labels denote the synthetic schedule; no physical direction rotation is measured.
Persistent SUBSCRIBE and real direction/fanout drivers remain U9b integration gates.

`ReferenceDriver.sample()` is the transport observation seam; `Observation` and
`summarize()` are backend-independent accounting. A later adapter driver must use
its existing client/core/RelayPort transport, supply scheduled rows for every
receiver opportunity (including missing ones), and keep workload definitions
unchanged. Changing this seam needs cross-family review. Unsupported device,
engine, lifecycle, UI and resource metrics remain explicitly unavailable. The
present smoke has no background, reconnect or stop/restart executor.

## Registry and accounting

[scenarios.json](../../tools/prototype-measure/scenarios.json) is the single
canonical registry. It records 300 s warmup +300 messages at 1/s for ordinary
baseline/normal/poor cells, three paired blocks/backend with per-cell alternating AB/BA/AB and BA/AB/BA order,
1/5/15 minute background windows (ten sparse messages/window), and 180 s stream
cells (3,600 updates at 20 Hz plus 180 ordinary messages), three repeats/backend.
Ordinary direction/bucket combinations are balanced jointly. A→B has B and W
receiver opportunities; B→A has A. Stream has A/B/W receivers. Background repeats
use A home/locked/home and B locked/home/locked. Background uses X-P to A/B only; reconnect/restart use the ordinary A-B/B-A
directions and receiver map. `lifecycle_counts()` requires every opportunity in
each phase, groups by receiver and assigned state, and reports pre-resume and
post-resume cumulative snapshots separately (never sum the two). Stop/restart
repeats are per state/backend. This accounting is tested synthetically; device
lifecycle execution and its retained report schema remain U9b gates. Scenarios name clock calibration,
deadlines and denominators, including reconnect and distinct restart states.

`qualification.plan('fast')` and full preflight consume that same registry;
each cell declares its tier membership, consumed by `plan(tier)`.
`parity()` checks both against the entire registry and rejects missing, extra or
duplicate IDs; a regression mutates only fast membership and requires failure. Both gate tiers consume the
same test item, guarded by a machinery regression. Portable registry preflight
is **not** fast device execution coverage. U9b must implement the registered
lifecycle/device targets before the U10 ladder: microprobe, targeted fast,
two consecutive exact-commit fast passes, one full acceptance matrix, record,
verify. Missing mandatory fleet/cells keeps D3 OPEN.

Counts separate scheduled, attempted, admitted, rejected, admission-unknown,
unattempted and eligible admitted receiver opportunities. Processed, on-time,
late, missing, uncalibrated, duplicate and conflict counts remain separate.
Timeout includes every eligible opportunity without a valid on-time completion;
unknown admissions must be resolved before any correctness/eligibility claim.
An invalid calibration preserves processing counts, with no inferred latency.
Completed-only nearest-rank p50/p95/p99 carry their n; n<100 has no p99.
The current loopback latency includes source pacing backlog, control transport,
core encryption, memory admission, decrypt/commit and control return. It is
neither receiver one-way latency nor render latency. Native internal timings
are checked transiently, not promoted to unmeasured stage-level claims.

Source commands are scheduled at fixed monotonic deadlines. A delayed source
catches up without dropping ordinals; its lag remains in the reported latency.
Native/transport failures preserve all remaining scheduled ordinals, distinguish
unknown admission from rejection, and produce a failed sanitized report. Start-up
failure has no measured block and emits only a fixed diagnostic. No raw subprocess
output is retained by the smoke driver.

## Clock calibration

Registry clock settings control the number of exchanges, maximum error, drift
sanity limit and residual-wander budget. Four-timestamp exchanges bracket the
sample block **after warmup**, including its delivery/drain interval. Choose the
minimum corrected RTT exchange at each end, linearly interpolate its offset
at the message's source send time, and refuse extrapolation. The measured drift
must fit the 100 ppm sanity bound plus endpoint uncertainty. Error is maximum
endpoint RTT/2 plus the registered 1 ms residual-wander budget, not the full
oscillator allowance or half of corrected linear drift. This assumes approximately
linear drift within the block; unobserved nonlinear wander beyond the budget is
not proven absent. Perfect and tens-of-ppm clocks validate at 300/900 s; excessive
drift/reset and excess uncertainty invalidate comparisons.

Calibration MUST use the unshaped management path to the **same monotonic clocks**
that timestamp message send and receiver commit, never the normal/poor shaped
workload path. The API rejects other path declarations. The reference control
socket is this path for local smoke. Before real-device execution, U9b must prove
routing bypass and same-clock binding; a path label alone is not route evidence.
Raw timestamps/offsets never enter reports. Reversed or nonfinite samples and
missing exchanges fail closed.
No backend difference within clock error or overlapping repeat uncertainty may
be called a one-way latency winner. Local RTT remains independently usable.

## Report privacy and artifact scans

`sanitize()` accepts only fixed enums, coded roles, bounded finite counts/times,
the registry SHA-384 and aggregate percentiles; unknown/nested fields fail closed.
It retains no serials, IPs, accounts, absolute timestamps, paths, identifiers,
message bytes, nonces, ciphertext, signatures or raw private state. Run-local
ordinals exist only in transient observations. Keep local diagnostics at most
seven days; never place raw engine state in the evidence backup.

`scanner.Inventory` is supplied per adapter. Categories must be exhaustively
covered or explicitly justified as not applicable: data, history/WAL, snapshots,
logs/metrics, temp/crash, SDK/edge, swap. Reference has no durable categories;
a synthetic filesystem scanner test is not a scan of reference engine memory.
A real adapter must enumerate all internal/external roots and prove its codec,
association-query and dump/swap-protection declarations. N/A declarations are
reviewed facts, not automatic exceptions. Missing access, unknown compression,
unsupported encoding or retention observation makes eligibility unknown.

Canaries are random synthetic bytes kept in caller memory and placed only in
legitimate transient inputs by the owning adapter. Scan positive controls,
post-admission and post-expiry separately, at actual declared deadlines. Allowed
public controls use a separate role and never exempt an entire artifact. Every
regular file is searched for raw, hex (including PostgreSQL bytea), standard and URL-safe base64 all
alignment phases and three independent 16-byte fragments. A whitespace-stripped
view searches only base64 encodings for wrapped payloads, reporting additional
occurrences beyond the original file view; it does not duplicate already contiguous
hits or search raw/hex/fragments after removing whitespace. Counts across different
encoding labels remain search evidence, not unique canary occurrences. Contiguous BSATN
string/vector payloads are covered. PostgreSQL WAL also has a page-deframed view,
using each page's long-header flag, only for `pg_wal/<24 uppercase hex>`;
`.partial` and archived copies get byte/encoding searches but no WAL deframing. Only counts by category/role/encoding leave
the scan; no filenames, exception messages, byte offsets or token hashes.

`residual_gate()` requires matching scanned role sets and positive hits for each
forbidden role before accepting final zero. It cannot establish the caller used
the same token values, a complete inventory or correct event deadlines: the
adapter owns those same-run bindings. All forbidden hits fail, not just those in
a selected role subset. Every result explicitly says `qualification: false`.
Caller-supplied directory roots are resolved once into an explicit allowlist.
System `/tmp` and `/var` aliases and macOS `/private` infrastructure are allowed;
private/memory/credential names below a root, and sensitive ancestors other than
that system prefix, remain forbidden. Traversal and reads use root-anchored
directory descriptors with O_NOFOLLOW on every component; even a directory
swapped for an outside symlink cannot redirect a read. No discovered symlink is
resolved or followed. Live scans are bounded non-atomic observations. Symlinks, unreadable/missing or
changing files/directories, forbidden paths, special files, caps (256 MiB/file,
10k files, 60 s by default) and any gaps produce INCONCLUSIVE. No recursive retry
can hide a vanished file. There is no physical compression decoder, exhaustive
fragment/reassembly proof, process-memory scan or generic association detector.
U6's real-schema residual/retention gate remains separately mandatory; these
scanner tests neither run PostgreSQL nor supersede its Long gate.

## Network setup — documentation only

Recommend an owner-supplied isolated Linux AP/router using tc netem plus rate
queues per client in both directions. Freeze kernel/tool versions and preserve
existing state. Prove each phone/Windows traffic and return path traverses the
shaper, preserve management access, then calibrate achieved RTT, jitter, random
loss and throughput independently. Normal: added 40 ms RTT, ≥10 Mbit/s each way,
no loss. Poor: added 300 ms RTT, bounded ±100 ms jitter, 2% random packet loss,
512 kbit/s up and 1 Mbit/s down per client. Declare any unsupported-model
replacement before measurement. Mac stream sender remains identically unshaped.

macOS dnctl/pfctl is an alternative only after return-path proof; same-LAN paths
may bypass the host. Owner admin/network approval precedes all changes. Save
state, use only task-owned rules, remove those rules without a global flush and
verify restored connectivity. U9a executes no shaping, firewall/router action,
sudo, LAN listener or device probe.

Historical full-matrix owner inputs (deferred for reduced first U10): a second Android test device (use explicit fixture
identities and never reset personal accounts), Windows capability
and build/access, isolated router/admin/network authority, background/foreground
service choice, frozen builds/resources, measurement protocol and experimental
decision rule acknowledgement. No iPhone is available; iOS stays unmeasured.
The pre-registered rule is privacy eligibility → correctness → ≥20% repeatable
delivery improvement beyond clock/block uncertainty without material regressions
→ measured effort tie-break. This harness does not choose a backend or invent a
weighted score, battery-based energy winner or production SLA.

## U9b development PostgreSQL integration (hardened adapter)

Build `relay/measure` through `relay/Cargo.toml` with `-p sigrelay-measure-host
--no-default-features --features v2-dev-2-proto`. Run:

```sh
python3 tools/prototype-measure/postgres_smoke.py --binary relay/target/debug/sigrelay-measure-host --output /task-owned-output
python3 tools/prototype-measure/paired_smoke.py --binary relay/target/debug/sigrelay-measure-host --scenario ordinary-baseline --repeat 1 --output /task-owned-pair-output
```

These are **qualified development smoke on hardened adapter (cabf6c7); not measurement**. The public cluster helper verifies the pinned PostgreSQL build
and configuration. A separate TLS-edge process receives only public rotation
records; the native client process retains private fixture material. Both backends
use the same edge/TLS/exporter LOGIN, native encrypt/decrypt/store, persistent
SUBSCRIBE and fixed-deadline schedule. The reference maps U4's fixed fixture labels
at Storage; encrypted envelopes remain unchanged. It is a self-check, never a
candidate. Paired runs consume the registry's per-repeat AB/BA order and close/join
all transports and the entire first host/cluster before starting the next.

Ordinary A-B targets B/W; B-A targets A; stream M-Y targets A/B/W; background X-P
targets A/B. Every block explicitly activates sender sessions before calibration
and pacing. There is no automatic retry of an uncertain admission. Per-block
strictly validated completed-block receipts retain unknown/unattempted counts.
Native Pending and send errors map to unknown, never rejection. Unknown sends stay
in the scheduled/attempted denominators, but cannot supply an admitted delivery
latency. A fatal setup/later-phase failure may prevent the overall smoke receipt;
only already written block receipts survive. Default smokes use 2s ordinary blocks and a 2s stream at 20 updates/s
plus 1 ordinary/s. Source pacing lag is separate from calibrated source-to-native
commit-event latency. Direction/bucket/receiver groups and all-three stream fanout
include incomplete denominators; sparse p99 remains absent.

Lifecycle helpers explicitly disconnect receivers while admissions continue, then
freshly LOGIN/SUBSCRIBE or reconstruct NativeHost using the same serialized stores.
Suspension/os-death/force-stop/home/locked labels are **Mac simulations**, never
mobile OS results. Background smoke is explicitly accelerated to 1/s for 2s.
Complete per-receiver lifecycle schemas retain repeat/state/calibration and separate
cumulative pre/post-resume snapshots, validated through lifecycle_counts. Canonical
registry rates/durations, qualification tiers and thresholds are unchanged.

Opt-in numeric native timing hooks observe actual encryption/decryption; Store
wrappers time serialized commits. Submit totals include all orchestration. Render
is unavailable. Transport counters count request and decoded response application
frames, attempts, successes and closures at actual call sites. They exclude
HTTP/TLS/wire overhead and ignored heartbeat bodies. One-second exact owned-PID
samples retain gaps, sampled peak aggregate RSS (KiB) and overhead. Endpoint CPU
seconds and RSS are separated into client, edge/maintenance and engine processes;
logical/allocated engine disk bytes are retained. These are not physical peaks,
energy or device resource results. Client stores here are synthetic memory stores.

The native sender's random logical-id canary stays only in the control pipe and
runner memory, without token sidecars, hashes or raw events in reports. The scanner
reads the whole owned cluster tree, including WAL/data/log/temp files, after
admission and injected semantic expiry; a positive real-engine hit is required.
Category attribution, swap protection and engine associations remain unresolved,
so the scan deliberately stays INCONCLUSIVE. Application-clock injection plus real
maintenance must produce empty authoritative fetches, but does not establish
real-deadline physical expiry. ReturnVisit preserves the same live engine/token
binding and refuses visits before the unchanged 3600s R_res. It installs/starts no
scheduler; no one-hour visit is executed here. U6 Long remains separate evidence.

HostConfig/Backend use relay_serving for every serving Store and relay_maintenance
for initialization, provisioning and maintenance; bootstrap grants are unchanged.
The base supplies the full TLS conformance suite. On stop, the host preserves
listener-refusal and cleanup receipts in the output folder and removes its owned
cluster data and socket folders. These short smokes qualify only harness integration.
META042-OPEN remains explicit; no backend comparison, winner or production-fit
claim. Real devices, protected personal history, mobile lifecycle, UI render and
network shaping remain separately authorized sessions.


Development host bounds derive from each declared block schedule: cumulative sends
configure receiver capacity, event replies allow 64 bytes per event per slot, and
buffers drain after each block. Control lines remain bounded to 64 bytes; host
lifetime is bounded by the caller, rather than a 2048-command ceiling. The drain
waits up to the declared `deadline_s` after the last send or resume, stopping early
when all admitted opportunities complete. Latencies still use each send's own
clock, so arrivals past that deadline are late rather than on-time. Arrivals after
the observation window remain missing; this is not an unbounded late-arrival trace.
Lifecycle backlog-throughput calibration remains a device-run prerequisite.
Duplicate/conflict counts are JSON null (not measured), including lifecycle and
paired receipts. Integrity and Gap outcomes are likewise not measured by this
executor. A zero must not be inferred for any of these receive outcomes.


Pre-device harness accounting: `try_later` and `stale_refresh` are separate
non-admission counts alongside `rejected` and `admission_unknown`; all remain in
the attempted denominator. The exact count schema requires both fields in block,
group and lifecycle records. The drain matches each admitted sequence at every
expected receiver; prior-block and unknown-send events cannot satisfy that match.
Startup diagnostics retain an allowlisted waiting step number and name (1–14,
plus 15 for the final ready frame), including on the smoke test's outer timeout.
Cleanup-error categories are retained separately while the startup error remains
primary. These remain development smokes on main; not measurement.
