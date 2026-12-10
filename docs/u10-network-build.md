# Session-bound PROTO network APK (build-only)

The U10b profile is a development distribution trust choice, not production
onboarding. No real enrollment, Genesis, generation-1 binding, grants, background
or subscription measurement is claimed. No device qualification follows from a
host test or APK build.

The supervisor retains the edge's actual `127.0.0.1:0` socket and takes port P
from its BOUND_READY reply. Build/setup has a separate deadline from the
interactive device window. Never probe/rebind a port or silently rebuild an
uncertain session. Follow the [session runner guide](../tools/u10-session/README.md)
for commands. The default reverse maps a session-scoped Android abstract
socket (`localabstract:NAME`) to the edge (`tcp:P`). The explicit
`--legacy-tcp-reverse` mode maps `tcp:P` to `tcp:P`.

In `tools/u10-session/trust.py`, call `issue_tls(directory)`, start the Mac peer
with the public CA, then call `compile_config` with the peer's public record
and the selected phone endpoint. Inputs use the chunk-2 bounded public
encoding. Native validates proofs, descriptors, tuple/environment and CA
before creating an account. The shared SessionPort config digest binds the
CA, verifier name, endpoint and PROTO boundary. The local session association is SHA-256 of the entire versioned config
(including its fresh token, public peer and descriptors), preserving whole-config
binding independently. Foreign state is rejected without reset.

The new task-owned directory is 0700 and files are 0600. The CA lasts two days.
The leaf is valid from five minutes before issuance through 24 hours after
issuance.
The leaf has DNS:localhost SAN and serverAuth usage. CA key deletion happens
immediately after leaf issuance, including issuance failure. `take_leaf_key`
opens and unlinks the owned PKCS8 DER before yielding the descriptor; frame it
over the edge's inherited private stdin. The edge receives no client private
material. Delete remaining TLS/config scratch only after session teardown. These
are operational inputs, never logs, receipts or retained public-record evidence.

With the pinned tools and lane-owned caches, run:

```
scripts/build-flutter --output /absolute/owned/build --network-config /absolute/owned/private/network-config.bin
```

Wrap this heavy command with the lane runner. It preserves the host TMPDIR,
uses only installed Android tools, compiles `proto-network-app` under the guarded
`proto-app` Rust profile, and selects `lib/network_main.dart`. No Dart define or
runtime input can change trust. The public CA DER, localhost name, selected phone endpoint, PROTO
boundary and public peer configuration are embedded in the native library;
no CA signing or leaf private key is compiled. Default native builds omit the
network config/factory/export API and markers. Ordinary release excludes all
fixture code; Gradle release variants remain disabled. Checks enforce all three.

The build checks the packaged APK's actual `application-debuggable` flag with
pinned aapt. This establishes the run-as build prerequisite. The runner's run-as
read of the public export precedes login, so the 2026-11-14 USB session, whose
TLS login and network rounds completed, exercised it on the owned phone; that
session's final reconciliation failed and the clean repeat remains open (see
[app provisioning](app-provisioning.md#first-device-session-u10)).

Create generates protected local authority and initializes the frozen public
peer without connecting. It writes exactly CE `no_backup/sigrelay-proto-network-export/session-public.bin`
(0600, create-new), never through Dart. The runner may read/remove only this file;
Close removes an owned residual export and Open never replaces it. Protected
network state uses a separate namespace from the reference account. Open is
unauthenticated; Login is explicit. Native event flag bit 3 marks this compiled
network profile for presentation only; bit 0 still reports actual authentication. Failed Open/Login never uses a reference
relay. Foreground FETCH uses wait=0 on one serialized native connection, with a
100 ms delay after completion; native queued page events are drained before the
next fetch. Pause/close stop scheduling and discard stale completions; resume
requires Open and a fresh Login. UI presentation retains at most 256 messages.

Full's network checks test missing config, every config truncation, trust/name/
expiry/plaintext rejection, protected factory Create/Open/Reset and native API
isolation. Expiry is tested with a rustls test TimeProvider; no system/device
clock is changed and the production verifier has no clock override. The build
fixture retains a loopback reservation but never serves, then verifies closure.

SessionPort is sealed to crate-owned transports, so an external wrapper cannot
assert a forged digest. Network-app provisioning obtains the connection only
through `NetworkAccount::host_endpoint` and `Deferred::bound_endpoint`.
Config decoding parses the public root without constructing a lower-level
transport. The supervisor sets up the
reverse mapping for the same phone endpoint compiled into the APK.

All profile APKs, including the reference profile, are deliberately debuggable.
An authorized adb host can run as the app and inspect its state or attach a
debugger: whoever controls that host controls this development app. This is a
synthetic local experiment, with no production trust claim. Reference Login and
Close buttons are restricted to the network profile; profile debuggability stays
explicit for both builds. Build scripts require explicit private gate/pub caches
under the lane Git ceiling, alongside the source/output. APK and native build
records include source commit and cache paths. The packaged network library is
checked for the exact compiled public config, independently of the Cargo output.

The openssl version is recorded. Root trust-anchor expiry is
not an independent rustls validation property; the leaf expiry and not-yet-valid
checks use the production verifier with a controlled test clock. No system or
phone clock is changed, and no insecure verifier is installed.

The network entry point alone enables a per-app-session `Sent: N` counter for
manual sends. It increments only for a successful native Send/Admitted result;
automatic benchmark echoes and report replies never increment it. Close/Open
keeps this count; restarting the app starts it at zero. Busy taps visibly report
that nothing was queued. Unknown/unavailable and rejected admissions leave the
count unchanged. Do not resend an unknown admission just to increase the count.
At seed/manual checkpoints the runner displays cumulative manual sends confirmed
by the peer (including the seed across restarts), excluding completed lifecycle
report responses. `done` refreshes that count, re-prompts below the target and
fails closed above it. Peer confirmation may lag the phone's admission display.
No message values or additional receipt fields are retained.
