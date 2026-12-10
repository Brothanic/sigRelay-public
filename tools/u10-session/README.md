# First S23 foreground session

Run only under the owner's separately released device charter. Source/fake tests
and Android build checks do not authorize a device session. Never use either
runner to discover a serial. The approved adb server must already be running;
otherwise even a read-only devices query can start it. No devices were used to
implement this code.

The reference checklist remains `session.py --apk ... --sha384 ...`; it creates
no edge or reverse. The network successor is:

```sh
python3 tools/u10-session/network.py --transport usb \
  --apkanalyzer /approved/sdk/cmdline-tools/latest/bin/apkanalyzer \
  --heavy-slot "$SIGRELAY_HEAVY_SLOT" \
  --output /owned/new-session
```

Set the device serial and heavy-slot path using the [local configuration guide](../../docs/local-configuration.md).
Use the lane environment (private pinned Rust/Flutter/gate/pub caches), run from
the clean reviewed checkout root, and supply the trusted Android analyzer.
`GIT_CEILING_DIRECTORIES` must equal the checkout parent; `--output`,
`SIGRELAY_GATE_CACHE` and `PUB_CACHE` must all sit under that parent. Build
commands refuse other cache ownership, working directories or a dirty tree. Build/setup
has 30 minutes, including queue/approval time; interactive work gets a separate
20 minutes after approval. Each adb operation is bounded to 30 seconds. The
owned peer/edge get 30 seconds to exit, then bounded TERM fallback. No listener
binds outside loopback; PostgreSQL reuses the qualified private Unix-socket
cluster helper.

The edge keeps one Mac loopback listener and picks its port P before the APK config is
built; the Mac peer connects to P. On the phone, the app connects to a fresh Android
abstract socket whose name is made for this session only. The reverse is exactly
`localabstract:NAME` → `tcp:P`. TLS still checks the name `localhost` against the fresh
session CA. If the abstract route fails, the session stops; the runner never switches to
TCP by itself.

Before Login, and again at every later network check, the default route requires all of
the following:

- the phone's TCP, TCP6 and UNIX socket tables can be read;
- the reverse list shows exactly this session's mapping;
- exactly one UNIX stream listener has this session's name;
- nothing on the phone listens on port P.

If any check fails or cannot be made, the session stops. The `--accept-*` override flags
do not change this. Wi-Fi, VPN and mobile data can stay on with this route; the runner does
not check them, and their receipt fields stay `unknown`.

The first check also requires that no new IP listener appeared after the reverse was
created. At every check, the session stops if any listener owned by the app's UID is
on a non-loopback address. App listeners on loopback (for example the profile build's
Dart debug service) and listeners of other apps are allowed. The app's UID is read
with `run-as` and kept in memory only.

Any app on the phone can still connect to this socket and take up the edge's four
connection slots, so another app can disrupt or block a session (denial of service). TLS
and LOGIN still stop such an app from logging in or reading messages.

Before TLS, the app checks that the other end of the socket is UID 2000 (adbd running as
the shell user, the normal non-root case) and refuses anything else. With `adb root`,
adbd runs as UID 0 and the app refuses the connection. This fixed value is not yet
confirmed from the real app on the S23. The app never accepts whatever UID it happens to
see.

The receipt records `reverse_peer_check=not_checked`. The app does enforce the UID
check, but it does not report the result to the runner, and the receipt records only what
the runner saw itself. A check run from `adb shell` does not count as the app's check.

`--legacy-tcp-reverse` selects the older TCP route (`tcp:P` → `tcp:P`). On the S23 its
phone listener is reachable on all of the phone's network interfaces. Use it only for
sessions already accepted on that route. The network checks and the `--accept-*`
overrides described below apply only to this route. The runner never switches to it by
itself after an abstract failure.

The first device operation is an **unfiltered all-users package query**. At least
one real package row must be returned. Empty success is refused, never interpreted
as app absence (U10-S23-CHECK). An existing test package in any user refuses all
installation/removal. Confirm this query's behavior on the S23 before proceeding.
Only USB transport is implemented. Wireless-debugging identity/address changes
and duplicate USB/Wi-Fi entries require a later reviewed transport extension.

The runner builds the session profile and verifies APK/config hashes. The manager
reviews the emitted source/APK/config fingerprints and types `approve SHA384`.
The runner stages/verifies immutable bytes and the exact manifest package before
install. All profile APKs, including reference, are debuggable: whoever controls
the authorized adb host controls the app. This is not a production trust boundary.

Create must succeed explicitly; a partial Create failure means abort and
reconcile, then **Reset and Create**, never Open. The runner reads only
`no_backup/sigrelay-proto-network-export/session-public.bin` via fixed run-as
stat/cat operations, checking regular type, 0600, one link and bounded size.
A native validator verifies its public proofs; only then are those memory-only
bytes piped to edge setup. The exact export is removed and absence checked.
No directory dumps, protected-state export, logcat, clipboard, screenshots or
arbitrary adb shell/control strings are available. No setup blobs are archived.

The runner runs `reverse --no-rebind` only after checking that no mapping
already uses this exact phone endpoint and, on the abstract route, that no
socket already has this name. The runner records ownership only after
successful creation. A conflicting mapping is preserved; an ambiguous create
leaves cleanup incomplete rather than removing a mapping whose creator cannot
be proved. Changed/disconnected devices prevent mutation. Never remove-all or
target a replacement phone to repair cleanup.

For the reference profile, background the app (paused) to close, then Open;
there is no Close button. Explicitly Login for network sessions, then use the lifecycle prompts (Close/Open; Activity-only
restart with PID continuity; force-stop/relaunch; same-APK replacement). Every
resume needs Open and fresh Login. Notification shade/system-dialog `inactive`
only pauses polling; actual paused/hidden/detached closes. Confirm the app is
foreground/authenticated before each workload. The peer polls while waiting for
manual work, within the edge's 60-second idle limit. Edge/peer loss ends the
session; no automatic resend or rebuild/reinstall recovery is attempted.

In the PROTO-network app, Send or Close during a foreground fetch waits for that
fetch and its receive drain to finish on the same connection. Close takes priority,
drops any queued Send and stops further polling; its queued notice stays visible
on other control taps. Inactive pauses the queue until foreground return; actual
background closure clears it. A Send already in flight may still be admitted.
The phone counter counts only replies that explicitly report admission, so a
Pending send admitted later can leave it below the peer-confirmed count. Do not
resend an unknown admission: the runner's peer count remains authoritative.
The runner checks counts every five seconds but prints only changes and explicit
`done` rechecks. A repeated unchanged count still fails closed if it exceeds the
target; suppressing output never suppresses reconciliation.

Three manual messages each way precede 3 warmups + 20 serial timed rounds.
[Workload control and aggregation](workload.md) defines the metric and counter
boundaries. `done` records only that manual checks were written on the owner
sheet; it does not certify their success. RTT includes two deliveries, polling,
crypto/storage and echo scheduling. No one-way timing, threshold, backend
comparison, background or subscription claim follows.

On EOF/deadline/INT/TERM/HUP/QUIT/failure, cleanup attempts each independent resource:
stop app, exact export and owned reverse, uninstall test package, verify process
and all-user package absence, stop/reap peer and edge, verify port refusal, stop
owned cluster and remove quiescent private runtime files. Device cleanup retries at most three passes, one second apart, re-guarding the
original USB serial for every command. Failed uninstall still queries package and
process absence independently. Signals only set a
flag, so cancellation at finally entry cannot bypass cleanup/receipt. SIGKILL,
power loss, OS hangs or lasting disconnects cannot guarantee cleanup. Do not use
Ctrl-Z (TSTP): it suspends cleanup while the reverse remains active. Missing receipts,
false cleanup booleans or residual runtime require reconciliation on the original
resources before another session. No forensic-erasure claim.

`receipt.json` is a closed numeric/enum schema with hashes, model/Android,
aggregate metrics, fixed checklist labels and cleanup booleans. Unknown fields,
raw exception text, serials, PIDs, ports, ids, content and raw samples are refused.
Diagnostics stay private/local, with the day-coarsened expiry within seven days in the receipt.
Delete the session receipt/directory by that expiry; do not back it up off-machine.
Private TLS/APK/signing/database/runtime artifacts are removed after quiescence;
a failed cleanup preserves them only for bounded original-resource reconciliation.

```sh
python3 -B -m unittest discover -s tools/prototype-measure/tests -p 'test_u10*.py'
```

All test adb/edge/peer commands here are task-owned fakes. The Full host integration
also exercises the native peer and phone echo over actual TLS/PostgreSQL, without
Android or adb. Device visibility, Keystore, run-as and exact S23 semantics remain
separate owner-session evidence.

Cleanup booleans refer only to owned resources; the separate fixed `owned` flags
show which resources were attempted/created. A pre-existing refused package or
reverse is preserved, never described as removed by this session.


With `--legacy-tcp-reverse`, a session needs no non-loopback network path to the
phone's reverse port, unless the operator explicitly accepts the exposure (see below).
The S23 reverse listener was observed binding all interfaces, including potential
LAN and Tailscale reachability. TLS and LOGIN protect authentication/content;
reachability still exposes the four-connection budget to disruption. Before setup,
after reverse creation and periodically during the session, the runner reads
`ip -o addr show`, `ip -o link show` and `/proc/net/tcp{,6}`. It retains only
`reverse_listener_scope` (loopback/all_interfaces/unknown), `wlan_address`,
`vpn_tunnel`, `non_loopback_network` and `reverse_network_path` classifications.
When link queries are denied, address queries still derive the same path classes;
`link_data` records unknown rather than claiming observed link flags.
Global-scope WLAN, VPN/tunnel (including Tailscale), mobile/rmnet, Wi-Fi-calling/epdg
and other IP paths refuse with `network_precondition`. Link-local addresses and
dummy interfaces do not count as a path. `interface_classes` retains only the
fixed class names for paths seen, never interface names or addresses. Unreadable
listener tables are unknown; absent paths are safe regardless of listener scope.
Checks are sampled, not a firewall or continuous isolation proof. The operator
must keep paths absent. `--accept-unknown-network-state` accepts only unknown
evidence; `--accept-network-exposure` accepts only known exposure. Neither implies
the other. `network_overrides` records which acceptance was actually used (both
can be needed as state changes); document acceptance on the owner sheet. The runner
never changes phone settings. Transport remains USB only; later wireless use must
follow the owner's Tailscale rule. That rule applies to both routes.

Preflight reads `verifier_verify_adb_installs` as off/on/default; it never writes
it. Install/reinstall have a separate 120-second command bound (ordinary commands
30 seconds), with bounded read-only foreground probes during idle waits and after
timeout. Replacement first force-stops the app and confirms no PID. A foreground
verification activity records `install_verification_prompt`; the runner never
taps through it. Timeout or prompt leaves `cleanup.install_settled=false`, even
when package removal succeeds: reconcile the original installer before another
session. Additional bounded probes/termination can extend wall-clock teardown.

After every automated start, wait up to ten seconds for a PID and the app's
resumed activity. `LaunchState: UNKNOWN` alone is neither success nor failure.
Samsung PackageUpdateActivity records `oem_update_seen`, with one bounded relaunch
per start and no system-UI input. A repeated screen fails `oem_package_update`;
missing PID fails `launch_timeout`, and a PID without app foreground fails
`app_not_resumed`. These checks also apply to the reference lifecycle helper.

### Login diagnostics (explicit network profile only)

After each failed Login the app shows `Login failed: CODE`. At any runner
checkpoint type `login CODE` exactly, or `login success` for an authenticated
attempt, before `done`. Login and lifecycle Login checkpoints require at least one new code. `login_diagnostics` retains up to 32 ordered fixed codes
as **operator transcriptions**, without timestamps or arbitrary UI text. Record
both first and second Login after Open (without Reconnect), then Reconnect +
Login if both fail; repeat after Close/Open. Counts are unaffected.

Codes: `connect_tls`, `challenge_exchange`, `exporter`, `proof_preparation`,
`proof_submission` (including relay refusal), `local_storage` (post-accept read),
`ffi_decode` (Dart boundary/loader/decode failure), and
`challenge_validation` (non-time opening checks). Login never consults the phone's
wall clock, so no expiry/skew buckets are emitted or accepted. No raw exceptions,
exact times or challenge/proof data are shown or retained.

Login follow-up codes distinguish `no_native_host`, `account_busy`, `key_missing`,
`native_panic_or_internal` (ABI InternalFailure, which includes panic), and
`wrapper_error` from Dart loader/decode/bridge exceptions (`ffi_decode`). Native
monotonic-clock failures and attempt-budget exhaustion are `budget_clock` and `budget_expired`;
`proof_submission` therefore denotes the emitter/request/relay path.

Mistyped or overlong Login code lines re-prompt without retaining or echoing the
line. The runner prints remaining slots. At 32 records, further codes are ignored
with a fixed warning, and `done` can advance; no extra code or raw text is stored.
Receipt schema 3 keeps the 32-entry cap on Login codes.

Receipts use schema 3: `reverse_endpoint_kind` (`tcp`/`android_abstract`),
`reverse_endpoint_check` (`not_checked`/`verified`/`failed`/`unknown`),
`reverse_peer_check` (`not_checked`), and the `no_ip_listener` scope.
TCP-kind receipts pin both checks to `not_checked`.
On the abstract route, `reverse_network_path=absent` is recorded only when
`reverse_endpoint_check=verified` and `reverse_listener_scope=no_ip_listener`; otherwise
it is `unknown`. `no_ip_listener` means no IP listener comes from this reverse, not that
the phone has none. The schema 3 checker refuses schema 2 receipts. Their `all_interfaces`
results keep their original meaning and are never reread as schema 3.
Names, socket tables, inodes and raw credentials are never retained in receipts.
Cleanup first tries to stop the app, then removes only the mapping this session created,
then checks that the mapping and the abstract listener are gone. If the creation result
was ambiguous, the mapping is not removed and cleanup is reported incomplete.
On the abstract route, removal waits for confirmation that the app stopped. Any
remaining accepted-connection rows with the same name keep `reverse_removed=false`
until a later cleanup pass. On the legacy TCP route, removal is still attempted
if the app cannot be confirmed stopped; `app_stopped` stays false.

SRNETCFG v2 encodes the fixed header/tuple/environment/localhost followed by a
one-byte kind and a u32 big-endian length plus canonical endpoint bytes. Kind 1
uses 127.0.0.1 (four bytes) and a nonzero u16 big-endian port. Kind 2 uses exactly
sr-u10- followed by 32 lowercase hex digits. Remaining token, certificate time,
descriptors, route/queue, peer and CA fields retain their bounded encodings.
Trust digest domain is sigRelay U10 session trust v2 followed by NUL; tuple and
environment precede length-delimited localhost, kind, length-delimited endpoint,
and length-delimited CA DER (all lengths u32 big endian). The protected session
association hashes the entire config. Old v1 configs are refused without reset.
