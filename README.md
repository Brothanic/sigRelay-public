# sigRelay

**A research prototype for end-to-end encrypted messaging, built by AI engineering agents under a
human owner's direction.**

sigRelay is unaudited. The prototype uses test accounts and is unsuitable for real communication.

The source is published for reading and evaluation. All rights reserved. See [LICENSE](LICENSE) and
the [third-party notices](THIRD_PARTY_NOTICES.md).

## What you can inspect

The repository contains a Rust protocol and cryptography core, a native client, a Flutter Android
development app and a TLS relay with reference and PostgreSQL backends. In the tested development
profile, the relay handles encrypted message payloads and routing metadata. Chat decryption keys
belong on devices. The relay process holds its own TLS key. The design keeps service-signing keys
in separate, isolated signers. The
[v2 specification](spec/v2.md) defines hybrid cryptography, including Ed25519 and ML-DSA-65 signatures
on specified control and authentication objects. Ordinary chat messages do not carry those
signatures.

Shared test vectors, conformance tests and bounded Kani checks cover parts of the design. The first
USB-connected Android network session completed TLS login, lifecycle checks and 23 of 23 scripted
rounds with test identities. Final reconciliation failed, so the run is indicative and a clean
repeat remains open. See the [task board](project/board.md#open-work).

## How it was built

The owner sets product direction, decides privacy tradeoffs and signs off protocol changes. A
manager agent scopes the work and coordinates implementation and review. Workers use separate
checkouts and return commits and test evidence for review. Dependency caches are checkout-local by
default and can be explicitly shared. In October 2026, a new manager took over through a written
handoff backed by retained engineering evidence.

Since November 2026, the merge script requires approval from a different reviewer family for changes
to [listed paths](gates/review-paths.txt), including protocol code, specifications, dependencies and
gate machinery. Fast checks provide lane feedback. Full checks run on the exact merge candidate, and
the merge requires passing results for applicable Long obligations. Outgoing commits are scanned for
secrets. The [engineering process](docs/process/README.md) includes examples of review findings and
merge evidence.

Local lanes share the macOS build slot pool. Remote Linux and Windows qualification runs check
separate parts of the prototype. See the [platform checks](docs/process/README.md#platform-qualification-checks).

## Some numbers

On November 30, 2026, the development main branch at `b2ea73c4` had 1,668 reachable commits,
counted across all parents. The same tree contained 81,963 Rust, 3,393 Dart and 29,656 Python code
lines across product files, tests, tooling and vendored sources. Tokei 15.0.0 counted code lines in
an export of tracked files, excluding comments and blank lines and applying the exclusion patterns
from the [repository statistics script](scripts/stats_report.py). The source history for these totals
is private.

## Work still open

Multi-device messaging and the receive and quarantine redesign are covered by signed design changes.
The relay's current interface cannot yet handle first-contact requests, release new message keys,
remove a device or exchange witness notes. The prototype makes no security claim. End-to-end
implementation and qualification remain open. Enforcing a chat direction's new sending settings
when a rotation is committed to both queues is a separate, unsigned proposal. Login and
established-route rate limits are implemented. Request-phase enforcement remains pending. See the
[relay service policy](docs/relay-service-policy.md). The PostgreSQL adapter is limited to local test
accounts. Bounded engine-metadata cleanup and its spec addition remain open; see the
[adapter limits](relay/postgres/README.md#gates-and-limits).

Dormant receive storage has landed for receive records and indexing, pending rows, account-root
transactions and the Unix filesystem layer. End-to-end receive integration remains open.

The Android app is a development client. Broader platform qualification, an iOS app, a production
deployment and an independent security audit remain outstanding.

## Further reading

- [Plain-language v2 overview](docs/v2-overview.md)
- [Architecture overview](docs/architecture.md)
- [How agents build sigRelay](docs/process/README.md)
- [Agent guide and gate commands](docs/agents/README.md)
- [Protocol specification](spec/v2.md)
- [Local configuration](docs/local-configuration.md)
