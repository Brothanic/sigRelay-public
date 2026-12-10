# First S23 session: owner sheet draft

This is a draft for the separately authorized Samsung Galaxy S23 Ultra session.
No device session has run. One phone, one Mac, synthetic identities/messages;
no second phone, Windows, emulator, shaping or backend comparison.

The reviewed PROTO-network app connects through USB reverse to a disposable
PostgreSQL relay on Mac loopback. Its temporary port and fresh CA are compiled
into this one session APK. The independent Mac native peer owns its own keys;
no client secrets enter the relay or its setup. This synthetic registration
is not real enrollment, Genesis, generation-one binding or grants. No background,
subscription, shipping or production security claim follows.

Installed: one SHA-384-verified profile APK, “sigRelay development”, package
`dev.sigrelay.sigrelay_memory`, user 0. Encrypted test state stays in CE no-backup
storage under its Android Keystore namespace. Every profile APK (including the
reference profile) is debuggable: whoever controls the authorized adb host
controls this development app. No personal data belongs in it.

Your actions: connect USB, enable USB debugging, disable wireless debugging,
authorize the Mac, unlock when needed, keep the test app foreground, and follow
the fixed checklist. You may stop at any time. Afterwards disable USB debugging
and revoke authorization if desired. The runner does not change those settings.
Wireless is future reviewed work, including address-change identity and duplicate
USB/Wi-Fi handling. It is not an accepted value in this session.

Before installation, **U10-S23-CHECK** must demonstrate that the unfiltered
`pm list packages --user all` query returns real package rows. Empty success
refuses the run. An existing test package in any user/profile, including Secure
Folder/work profile, refuses installation and removal until ownership is resolved.
No personal app, data, account, biometric, backup or router/firewall change.

Record pass/fail/pending/not-applicable for each item locally; no free-text ids,
content, screenshots, logcat or raw command output:

1. Manager reviews source, APK and configuration fingerprints before install.
   Check debuggability/run-as capability; do not infer device success from a build.
2. Create synthetic state once. If Create fails after partial creation, abort:
   reconcile, then explicit Reset and Create; never repair by Open. Verify CE
   no-backup placement/modes through a separately reviewed narrow inspector.
3. The runner reads/removes just the bounded 0600 public setup export. No protected
   state is exported. Edge setup must report serving readiness before Login.
4. For the reference profile, background (paused) to close, then Open; it has no
   Close button. For the network profile, explicit Login; exchange one seed message each way, then Close/Open and fresh Login. Verify identity/history/pending/
   cursor continuity, not merely “admitted”. Shade/system dialog (`inactive`)
   pauses polling; actual pause/hidden/detached closes and requires Open/Login.
5. Back/root + relaunch preserves process; separately force-stop/relaunch and
   Open/Login. Verify UI clearing and synthetic state continuity. Same immutable
   APK replacement uses the same key; no cross-version migration claim.
6. Verify three manual messages each way, then keep foreground for three warmups
   and twenty serial 256-byte-bucket echo rounds. RTT measures two deliveries,
   native commit, polling and echo scheduling using the Mac monotonic clock.
   Report counts and n/min/median/p95/max; warmups excluded from timing. Unknown
   admission stops rather than retrying. Resource use may be not measured.
7. Broad key loss/corruption/copied-blob/reset interruption/contention/backup/
   transfer/pre-first-unlock checks remain pending their dedicated harnesses.
   Do not alter personal settings or delete app-private files to simulate them.
8. Cleanup: app stopped; exact owned reverse removed/verified; test package and
   process absent; export gone; peer/edge/cluster stopped; listener closed; owned
   private runtime removed. Each is a separate Boolean in the receipt. Uninstall
   is the test sandbox/Keystore removal boundary, not forensic erasure.

INT/TERM/HUP/QUIT, EOF and deadline take the same bounded teardown path. Disconnect,
changed device, SIGKILL, power loss or a hung OS may leave unresolved resources.
A missing receipt or any false cleanup Boolean requires reconciliation of the
original phone/resources before another run. Never remove another mapping or app.

Only local closed-schema receipt data is kept: approved hashes, model/Android,
fixed scope/checklist outcomes, aggregate metrics and cleanup Booleans. No serial,
PID, port/address, stable ids, content, key/proof/exporter, screenshots, capture or
logcat. Delete diagnostics at their recorded expiry, at most seven days; no
automatic off-machine backup. See [runner](../../tools/u10-session/README.md).


Reverse exposure precondition: keep global-scope phone IP paths absent for
the measured session, including WLAN, cellular, USB networking and VPN/tunnels
such as Tailscale. USB adb is the only runner transport. All-interface reverse
listeners can expose the edge to LAN/tailnet connection-budget disruption despite
TLS/LOGIN. The runner only observes settings/interfaces; it never disables them.
Link-local and dummy interfaces are not paths. Unknown observations refuse.
To accept unknown evidence use `--accept-unknown-network-state`; to accept known
exposure use `--accept-network-exposure`. Each accepts only its named condition.
Write operator acceptance and reason here; the fixed receipt records the interface
classes seen and overrides used without names or addresses. Do not use Ctrl-Z
while the runner owns a reverse mapping. Sampling cannot guarantee paths
remain absent between checks. A later wireless transport must use Tailscale;
transport redesign is outside this session.

Record verifier preflight off/on/default. Do not tap any install verification
prompt on the runner's behalf. A prompt or install timeout fails closed and an
unsettled installer requires original-device reconciliation. Replacement stops
the app first and has a 120-second install bound. Launch checks wait up to ten
seconds for PID plus resumed app, retry Samsung's package-update activity once,
and otherwise refuse. Record `U10-RELAUNCH-RACE` separately from any Play Protect
`U10-REINSTALL-TIMEOUT`/`install_verification_prompt` outcome.

## Abstract reverse qualification

By default the network runner uses a fresh Android abstract socket for each session
(compiled SRNETCFG v2, TLS name `localhost`). The Mac peer stays on reserved loopback TCP.
The runner requires the exact mapping and readable before/after socket tables; if a table
cannot be read, the run stops. Other apps on the phone can still connect to the socket
and disrupt or block a session. The app's fixed check that the peer is UID 2000
(non-root adbd) must be confirmed from the real app on the S23 before this route is
accepted. Mac UNIX-pair TLS tests do not cover Android abstract addressing, SELinux or
peer credentials, and a profile build is not device qualification.

`--legacy-tcp-reverse` selects the older TCP route and its known network exposure. Its
override flags apply only to that route and cannot waive the abstract checks. Schema 3
adds `reverse_endpoint_kind`, `reverse_endpoint_check`, `reverse_peer_check` and the
`no_ip_listener` scope. Schema 2 receipts are unchanged. `reverse_peer_check` stays
`not_checked` until the app reports its own result to the runner (the app already enforces
the check). Never record `expected_adbd` from shell output.

Before accepting the S23 route, run a correct-CA positive control and a wrong-CA
negative control from the actual app, with the same fixed UID policy. The positive
control must complete TLS and LOGIN. If both fail immediately with `connect_tls`,
stop qualification and use a separately reviewed app-context peer-credential probe
to distinguish local peer refusal from TLS failure; do not infer a UID from shell
data or accept an arbitrary observed value. A wrong-CA failure is useful only with
a passing correct-CA control.

Confirm readable TCP/TCP6 tables within 256 KiB each and a UNIX table within 2 MiB,
including unrelated paths with spaces. Verify that the first post-reverse listener
set matches the pre-reverse baseline; later unrelated listener changes survive,
while any non-loopback listener owned by the app's UID refuses the session; app
loopback listeners are allowed. Raw UIDs/tables stay in memory and are not written
to receipts.

Confirm that `run-as` returns the app's UID and that the `uid` column of the TCP
tables is visible.
