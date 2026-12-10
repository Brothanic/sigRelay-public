# Android development-account lifecycle

The reference profile provisions one **synthetic reference account** through
native-generated client keys and the existing PROTO fixtures. It uses the U4
in-memory reference relay. The separate [U10 network profile](u10-network-build.md)
provides compiled PROTO TLS trust, LOGIN and a PostgreSQL relay session.
Both profiles use synthetic identities. Closing/restarting preserves
local encrypted history/pending/replay/cursor, not reference relay custody.

Open opens existing ciphertext only. Create is an explicit operation and refuses
existing ciphertext, temporary state or an existing namespace alias. Reset has a
confirmation, closes the current handle, acquires cross-process lifecycle and
blob locks, validates every entry before destroying the namespace platform key, deletes state.enc/state.next
(the latter can contain only ciphertext), and syncs the directory. Quarantine
is inside state.enc. Errors never silently reset or regenerate keys; an interrupted
reset may require an explicit reset retry. Unknown files are not recursively
deleted. Keep both lifecycle.lock and state.lock inodes permanently.

Native stores one SRV2ENC v1 bundle under credential-encrypted
noBackupFilesDir/sigrelay-proto-v1 (0700; rejects symlinks or wrong permissions).
Class A is SRDEVKEY v1: the store-owned DevelopmentAuthority record contains five
client-generated seed fields (share X-Wing 32, hybrid login signer 64, predecessor
signer 64, loopback message X-Wing 32, direction secret 32 bytes), followed by five
32-byte random public fixture ids (device, share key, auth keyset, predecessor
keyset, account). The predecessor seed is retained solely to rebuild this
release-excluded generation-2 fixture; this is not real account rotation policy.
Class B is the shared snapshot's replay/logical/pending/floor/cursor/quarantine
state; class C is its local history. Both native clients share the single atomic
A/B/C bundle. Class D: no persisted preferences. Seeds/root buffers zeroize;
no secret-bearing import, output, debug representation or plaintext file exists.

Kotlin supplies application Context to the sole JNI initializer. Native rejects
device-protected Context, derives the CE no-backup path and JavaVM, and retains
only VM/path. AndroidKeystore wraps roots on attached native threads. In production, native
denies unsafe code apart from three narrow, reviewed exemptions. The JNI symbol
declaration has a declaration-only exemption. The Login clock (`login_clock.rs`)
and Android abstract-socket transport (`transport/android.rs`) use unsafe blocks
for OS calls. All raw C pointer handling of the C ABI remains in core/ffi.

The C provisioning call accepts no input and returns only a LE opaque handle;
0=open, 1=create, 2=reset. Capacity checks precede all effects. Non-app builds have
no factory and return Unsupported. Status 12 means a missing namespace key;
Unavailable and Busy remain distinct and never trigger reset. Factory and host
registries serialize in-process calls; the lifecycle lease outlives the host's
secret config and protected store, excluding other app processes until drop.
The native factory tracks its one issued handle. Reinitializing for a new engine
or starting another open/create/reset closes that host first, dropping its lease;
a previously closed handle is harmless. A busy executing host must finish before
replacement can succeed. Reinitialization retains the original factory config.

This synthetic account dispatches send, fetch, next, retry, refresh,
acknowledge-expired, history, pending, status and cancel to the native host, and
handles reconnect itself; a dispatched operation can still return its own refusal.
Reconnect reopens the synthetic session; it does not establish TLS.
LOGIN, invitation, subscribe and high-water calls return Unsupported without
mutation in this subset. Existing general NativeHost implementations retain their full ABI.
The reference adapter seeds new row counters from the local processed position
on reopen; no old rows or pending deliveries are recreated.

Dart serializes create/open/reset/close with other ABI calls off the UI thread.
Pause/hide/detach clears compose and visible history and queues close; stale
in-flight UI results are discarded. Open is explicit after resume and reloads
up to 256 history rows (a visible bound). Native history remains complete. UI
strings, reference rows, event queues, authentication and streams are memory-only;
Dart GC and JVM/provider copies have no deterministic erasure claim.

Android allowBackup=false and checked legacy/Android 12 cloud/device-transfer
rules explicitly exclude every Android backup domain; no-backup data is intrinsically outside
Auto Backup. Actual OEM backup/transfer and CE/Keystore behavior remain U10 tests.
Ordinary Rust release DSOs have no lifecycle folder code or SRDEVKEY format code;
JNI initialization returns Unsupported without consulting Context or filesystem.
The build gate rejects those PROTO markers in release DSOs. Actual flock linkage
is required in the proto-app DSO that is packaged, and in Android test executables;
ordinary release DSOs need that check once Files becomes reachable there. The app uses a separate optimized
proto-app profile with debug assertions and fixture compile guards intact.
Gradle release variants remain disabled; this is not a release-ready app.

Open follow-ups include public enrollment and the real-relay I2 registration
contract, Windows DPAPI and atomic-files/location/reset integration, and
platform qualification. Approval for live persistent device messaging remains open.

Platform semantics reference: [Android Auto Backup](https://developer.android.com/identity/data/autobackup).

## First device session (U10)

Owner-approved scope (2026-11-12/13): a Galaxy S23 Ultra test device,
separate test install, synthetic identities only. First run checklist items 1–7
below in the foreground; item 8 remains a later latency study. No iPhone, older
phone, second Android, Windows PC, network shaping or backend comparison is in
this session. The original broad backup/fault/lifecycle subchecks below remain
coverage gaps unless separately exercised safely; never alter personal accounts,
credentials, biometrics, backup transports or settings to complete them.

[Owner boundaries](validation/u10-device-session.md) and the
[session helper/manual sheet](../tools/u10-session/README.md) govern preparation.
The helper automates install, PID checks, process restart and identical-APK
same-key replacement; manual `done` is not a passing test result. Fault injection,
second-process/OEM/backup coverage must remain pending without a reviewed harness.

The [network profile](u10-network-build.md) ran the phone-to-Mac PostgreSQL
session over USB reverse on 2026-11-14. TLS login, lifecycle checks and 23/23
network rounds completed. Final reconciliation failed by operator miscount,
so the foreground delivery-time and resource measurements are indicative.
The clean repeat and remaining qualification are tracked on the
[board](../project/board.md#open-work). Keep the relay bound to loopback and
use the runner's reviewed trust and reverse-mapping checks. Leave router and
firewall settings as configured.

Use throwaway synthetic state and the hashed profile APK. Retain the same
throwaway development signing key for upgrade samples; never commit it.

1. Verify CE no-backup location, 0700 folder, 0600 state/temp/lock files and stable
   lock inodes. Check before first unlock and after lock; no StrongBox or user-auth claim.
2. Create, send/fetch, close and Open, then process restart: generated identity and
   history/pending/replay/cursor persist, without duplicated history. Reference relay
   custody remains memory-only; no TLS or peer-delivery claim.
3. Finish the Activity with Back at its root route and relaunch while the process
   stays alive. Record PID before/after (adb shell pidof dev.sigrelay.sigrelay_memory);
   Open must succeed. Also pause/hide/lock/resume/kill during commands: clear UI,
   discard stale results and verify explicit Open. Inspect recents/app-switcher
   thumbnails before/after clearing; no FLAG_SECURE or inactive-state clearing exists.
4. Upgrade in place with adb install -r using the SAME signing key: alias and state
   survive. A different signing key requires uninstall, which removes alias/state;
   this is not an upgrade-persistence failure.
5. Missing/deleted/invalidated key, corrupt/truncated blob and absent state fail
   closed without auto-create/reset. Reset after KeyMissing must succeed even when
   the alias is absent (Keystore2 deleteEntry idempotency is device-only). Reset
   pending/quarantine/temp data, interrupt and retry; retain locks, invalidate old
   handles and reject a copied pre-reset blob after recreate. Unknown folder entries
   must reject reset without destroying the key; remove that entry and retry.
6. The app declares one process, so launching a second Activity is not a second-
   process lock test. Host child-process tests cover Busy/release; linked Android
   Files tests and the packaged DSO prove flock linkage only. On-device second-
   process contention is NOT covered until a separate Android test harness runs
   the linked lock executable; no run-as executable installation is assumed here.
7. Android <=11 legacy backup XML is static-gate-only on the S23 (Android >=12).
   Under a separately authorized device session, use adb shell bmgr enabled,
   adb shell bmgr list transports, adb shell bmgr backupnow dev.sigrelay.sigrelay_memory
   with an available configured test transport; inspect its skip/result and a
   disposable restore, never infer exclusion from command success alone. Exercise
   the owner's OEM transfer tool separately and verify no protected blob or key
   transfers. Uninstall/reinstall must not revive old keys. Check credential/biometric
   changes and locked-after-first-unlock under the no-user-auth-binding posture.
8. Measure Open latency with empty, many and >=256 history rows, including the UI
   bound. Each History call uses an isolate, key unwrap and full-blob decrypt; record
   elapsed time and responsiveness rather than assume acceptable device performance.

Broader relay/trust and Windows qualification have separate contracts and builds.
