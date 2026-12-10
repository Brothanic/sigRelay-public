# U10 host session seam (PROTO only)

This is synthetic generation-two fixture setup, not enrollment, Genesis,
generation-one binding, grants, background or subscription measurement.
Android build/trust compilation and the device runner are separate work.

`sigrelay-session-public` represents only public setup. SRNETPUB v1 uses an
explicit version, selected tuple/environment, nonzero account/device ids,
three strict capability bytes, generation 2, synthetic predecessor auth pin,
bounded exact rotation certificate (both proofs, 1 -> 2 / revision 2), incoming
receive public key/descriptor and assigned outgoing route/incoming queue.
Length-prefixed records are capped at 16384 bytes. Exactly P0 then P1 are frozen
before serving; duplicate ids, overlapping directions and changed setup reject.
Account associations and predecessor pins are trusted fixture inputs, not proof
of account ownership. No online replacement or public registration API exists.

Build `session-edge` from `relay/measure` with `--no-default-features --features
session-edge`. This target excludes native client, client crypto feature, store,
FFI and conformance fixtures. Its arguments identify only the owned PostgreSQL
Unix socket and port; roles are fixed. It reserves `127.0.0.1:0` and emits
`BOUND_READY P` on the private stdout pipe. Keep that socket during build/setup.
Its stdin takes u32 big-endian length + leaf DER, length + PKCS8 transport key
DER, two framed public records, then literal `SERVE\n`. It initializes both
PostgreSQL directions/devices in one transaction in a disposable namespace before accepting TLS,
then emits `SERVING_READY`. Setup failure never serves partial state; discard
that disposable namespace. `STOP\n` or EOF closes/reaps all connections, confirms
PostgreSQL serving-session retirement and port refusal, then emits `STOPPED`.
Unknown commands reject. No extra listener, reference fallback or SQL control.
Build/setup has a 30-minute deadline. After validated setup, a fresh 20-minute
interactive window bounds control and serving; build time does not consume it.
The edge retains at most four **live** connections. Finished workers and their
shutdown handles are pruned, so reconnects have no cumulative connection cap.
A fifth live connection, an accept/database failure or session expiry closes the
listener and connections and interrupts the control reader even while stdin
stays open. The process exits nonzero with its fixed error label, without
waiting for STOP. Ordinary disconnected clients are reaped without ending the
session. Errors and deadline/limit exits are fixed labels, never silent success.

Build `proto-peer` with native `proto-network,proto-cli`. It is an independent
memory-only native endpoint. Stdin first takes the u16 edge port, framed CA DER,
then two framed 116-byte descriptors (context[32], direction u16, item[48],
key id[32], slot u16), outgoing 8301 then incoming 8300. It generates its own
authority and receive key and emits one framed public record **before** waiting
for the framed phone public record. The supervisor can therefore compile the
peer's public key into the phone profile before Create/export. It then validates
the phone record and uses the real native host.
The peer's legacy control protocol uses fixed one-byte opcodes: 0 stop, 1 Login,
2 synthetic Send, 3 Fetch, 4 Reconnect.
Legacy opcodes 1–4 return three boolean bytes in order (completed, message committed, send admitted). Opcode 0 stops the peer without a reply.
Opcode 5 instead selects the v2 control framing that device sessions use
(`tools/u10-session/network.py`): v2 commands and their 463-byte replies are
documented in the [workload contract](../tools/u10-session/workload.md). The
rest of this paragraph describes the legacy protocol.
A failed host command writes [0,0,0] then exits nonzero, discarding memory-only
authority; successful commands start with 1. Receive no-message results still
aggregate duplicate/conflict/expired/rejected as no commit; detailed receive
counts remain a runner/measurement follow-up.
No plaintext, ids, raw errors, keys or certificates appear in replies. The pipe
holds operational setup, never retained diagnostics. Setup is bounded by 30 minutes;
receipt of the phone record starts a separate 20-minute interactive window.
There is no cumulative command cap within that window. EOF/stop is success;
deadline expiry is a nonzero exit. There is no automatic reconnect/retry.

`NetworkAccount::host` opens local protected views unauthenticated without a
socket. Only Login or explicit Reconnect connects, using CA-only TLS 1.3
with `localhost` verification over the compiled endpoint. Reconnect requires
a fresh Login.
`initialize_public_peer` validates the outgoing descriptor before the protected
Local -> Ready transition. Existing reference state never converts or falls back.
The two fixed synthetic direction A values live only in the native fixture.

The compiled session sets `Association.config` using
`host::network::endpoint_digest(endpoint, ca_der)`. This SHA-256 digest binds
the domain/version, PROTO tuple/environment, fixed verifier name `localhost`,
canonical endpoint kind and length-prefixed bytes, and length-prefixed CA DER.
The [session runner](../tools/u10-session/README.md) defaults to an Android
abstract socket and offers explicit legacy IPv4 loopback TCP mode. In that
mode the phone listener is reachable on all phone interfaces. The protected
bundle also binds the session ID, side and public descriptors.
`NetworkAccount::host_endpoint`, `Deferred::bound_endpoint` and generic `network::open`
check trust/endpoint agreement before connecting. `SessionPort` is sealed to
crate-owned transports, whose `session_config()` reports the constructed
transport's digest. `Deferred::new_endpoint` provides a lower-level transport
seam that `network::open` still checks.
Public SRNETPUB v1 and peer pipe framing are unchanged.

Both clients' A.12 proofs are verified when the immutable Pair is constructed;
current() copies those verified public pins instead of repeating proof checks
inside each measured relay request. Decode/encode also validate operational
records before Pair construction. This is still synthetic predecessor trust,
not enrollment authority. The fixed coverage label remains the synthetic
generation-two fixture label above; only the request-path caching changed.

Full's `test_session` uses a fresh CA/leaf, hardened disposable PostgreSQL and
separate edge/peer processes. The phone-side native host uses protected state
with a test-only platform-key provider, closes/reopens while edge/peer survive,
and verifies committed receive in both directions. The sender-exit and reopen
rounds run on a second, independent edge, phone and peer on their own disposable
cluster, so neither phone exceeds six login challenges per 60 s (V2-META-012), and
each invocation's time against its 300 s watchdog is printed to the gate log.
This is host evidence only.
TLS setup and public record buffers are deleted, not retained as run evidence.
