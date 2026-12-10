# M7 Transport Security Baseline

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This document is the M7-002 contract for client-server transport security. It applies to sigRelay app/client connections to the backend, including provisioning, alias resolution, message request submission, account-control mutations, polling/subscriptions, validation bridges, and future WebSocket clients.

It does not replace app-layer E2E/request-envelope encryption. HTTPS/WSS protects transport metadata and account-control/provisioning traffic in flight; message/request bodies still require sigRelay's protocol privacy guarantees.

## Goals

M7 must stop treating plaintext backend transport as an ordinary configuration.

The baseline is:

- production/non-local backend transport uses HTTPS/WSS;
- plaintext HTTP/WS is allowed only for explicit local/dev validation setups;
- local plaintext usage is visible in config/docs/evidence rather than silently normalized;
- implementation gates reject accidental plaintext production-style URLs before onboarding/provisioning work depends on them.

## Non-goals

This task does not define:

- certificate pinning;
- production hosting/TLS termination architecture;
- user account authentication, login, or sessions;
- app-layer E2E/request encryption;
- mcp-app-inspector/operator transport policy;
- formal constant-time network behavior.

Those remain separate tracks.

## Scheme rules

Allowed by default:

- `https://...` for HTTP-style APIs;
- `wss://...` for WebSocket-style APIs;
- `http://localhost...`, `http://127.0.0.1...`, and `http://[::1]...` for loopback-only local development;
- `ws://localhost...`, `ws://127.0.0.1...`, and `ws://[::1]...` for loopback-only local development.

Allowed only with an explicit dev/plaintext opt-in:

- `http://10.x.x.x`, `http://172.16-31.x.x`, `http://192.168.x.x`, or `http://100.64-127.x.x`;
- `ws://10.x.x.x`, `ws://172.16-31.x.x`, `ws://192.168.x.x`, or `ws://100.64-127.x.x`;
- `.local` names used for local development.

The `RFC 6598 shared IPv4 range` allowance covers Tailscale/CGNAT-style validation addresses. It is still plaintext and still dev-only.

Forbidden unless a later reviewed contract supersedes this one:

- plaintext HTTP/WS to public/non-local hosts;
- silently enabling plaintext from production-like builds/configs;
- treating plaintext as equivalent to HTTPS/WSS because message bodies are E2E encrypted;
- relying on app-layer encryption to protect provisioning/account-control metadata from network observers.

## Flutter/Dart enforcement

The Flutter HTTP bridge validates `SIGRELAY_SPACETIMEDB_URI` through `SpacetimeHttpBridgeConfig` / `validateSpacetimeHttpTransportSecurity`.

Rules:

- `https` is accepted.
- `http` loopback is accepted for local development/tests.
- `http` private/LAN/Tailscale validation endpoints require:

```text
--dart-define=SIGRELAY_ALLOW_PLAINTEXT_DEV_TRANSPORT=true
```

- other `http` endpoints are rejected before the transport is used.
- non-HTTP schemes are rejected by the HTTP bridge.

The explicit define is intentionally long and dev-flavored so validation commands document the risk. A command line that uses `http://100.x` or `http://192.168.x` without this flag should fail loudly instead of quietly training future-us to ship plaintext. Future-us is clever, but not that clever.

## TypeScript/WebSocket adapter enforcement

The TypeScript SpacetimeDB adapter validates `uri` through `validateSpacetimeDbTransportSecurity`.

Rules:

- `wss` and `https` are accepted.
- `ws`/`http` loopback is accepted for local development/tests.
- `ws`/`http` private/LAN/Tailscale validation endpoints require `allowPlaintextDevTransport: true` in adapter config.
- other plaintext endpoints are rejected.

## Validation and evidence recording

Validation docs and result notes that use plaintext transport must record it as dev/plaintext explicitly.

Recommended evidence wording:

```text
Transport: plaintext HTTP dev validation over loopback/LAN/Tailscale, explicitly allowed with SIGRELAY_ALLOW_PLAINTEXT_DEV_TRANSPORT=true. Not production transport.
```

For M7 validation, include at least:

- positive HTTPS/WSS or loopback acceptance check;
- positive explicit-dev plaintext private/LAN/Tailscale check;
- negative public/non-local plaintext rejection check;
- evidence that app-layer E2E/request-envelope encryption is still required and not replaced by TLS.

## Error/copy expectations

Developer-facing errors may say plaintext HTTP/WS is refused outside local/dev mode and suggest HTTPS/WSS or the explicit dev flag.

User-facing product copy should not expose transport jargon during normal onboarding. If a development build is misconfigured, a diagnostic banner/error may mention that the backend URL is invalid for the selected runtime.

## Future work

Before non-dogfood production deployment, revisit:

- TLS certificate management and hosting topology;
- mobile platform network-security policies for release builds;
- whether release builds should hard-refuse all plaintext including loopback;
- certificate pinning or trust-on-first-use, if useful;
- separate transport policy for safe inspector/controller tooling.

## Related docs and tasks

- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/setup.md`
- `apps/flutter_app/README.md`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `packages/spacetimedb_adapter/src/index.ts`
- `project/tasks/m7-002-define-enforce-client-server-transport-security-baseline.md`
- `project/tasks/m7-005-implement-backend-account-provisioning-default-alias.md`
- `project/tasks/m7-011-create-m7-onboarding-deferred-privacy-validation-suite.md`
