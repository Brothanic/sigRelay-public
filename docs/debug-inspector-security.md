# Debug inspector integration security

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

## Purpose

M6-008 defined the safeguards for exposing the v1 app to a debug inspector.

The goal is agent-assisted validation without creating an app backdoor, message exfiltration surface, or generic remote-control channel.

## Scope Clarification - 2026-07-11

This historical design governs the inspector’s debug and validation interface.
Production controller architecture is a separate design.

A future production controller trust plane must be provider-neutral and
separate: explicit pairing, controller-owned identity, typed app-owned grants,
consent, visibility, revocation, audit, and privacy-preserving failure behavior.
An assistant deployment is external to sigRelay’s roles, principals, grants and
executor classes. Inspector
tokens, debug verbs, mappings, and leases must never be promoted into production
authority. The architecture comparison is routed to M8-020.

## Two perspectives to preserve

### sigRelay perspective: the app owns privacy and product rules

sigRelay must treat every integration request as untrusted input, including calls made through the inspector.

The app owns:

- whether debug integration is compiled and enabled;
- pairing/token checks;
- allowed verbs;
- bounded outputs;
- message/contact privacy rules;
- audit records;
- refusing any request that would bypass normal product behavior.

No inspector or agent tool may become a shortcut around sigRelay's own rules.

### Inspector perspective: the operator tool owns authority and audit

`mcp-app-inspector` remains a constrained operator tool, not a generic app-control pipe.

The inspector owns:

- locked-by-default posture;
- local operator lease/arming;
- configured project/app allowlists;
- MCP tool contracts;
- cockpit parity for write/action verbs;
- audit logs and denial reasons;
- no generic shell, HTTP proxy, IPC tunnel, selector, path, process, or UI-control escape hatch.

An external assistant can request a tool call; it must not be able to arm the inspector, mint app credentials, bypass cockpit parity, or silently escalate from read-only validation into sending messages.

## Current implementation status

As of M6-008 design start, sigRelay already has an M5-era debug integration surface for validation dogfooding:

- The app process always constructs a `DebugIntegrationIpcServer` in `main.dart`, but the server returns without listening unless all runtime gates pass.
- Gates are compile-time Dart defines: `SIGRELAY_ENABLE_DEBUG_INTEGRATION=true`, `SIGRELAY_DEBUG_INTEGRATION_ENABLED=true`, non-release mode, and a non-empty `SIGRELAY_DEBUG_INTEGRATION_PAIRING_TOKEN`.
- Requests must use JSON-RPC over a local Unix socket or Windows named pipe and include the pairing token.
- Allowed app verbs are currently fixed to `integration.ping`, `status.read`, `conversation.status.read`, `conversation.snapshot.read`, `conversation.draft.set`, and `conversation.draft.submit`.
- `scripts/run-m5-windows.ps1` only passes those Dart defines when invoked with `-EnableDebugIntegration`; the Android M5 runner does not enable debug integration.
- mcp-app-inspector also requires a configured app integration, configured allowed verbs, local transport, and pairing token before it can call the app.

This is acceptable as a dogfood validation seam. It is not an early production
controller consent model and must not evolve into one by incremental expansion.
Known validation gaps before expanding the M6 debug interface:

- no in-app user-visible pairing/consent screen;
- no visible “debug controller connected” indicator;
- no app-side per-capability grants beyond the fixed method allowlist;
- `run-m5-windows.ps1 -EnableDebugIntegration` has a test fallback token if no token env var is set, which is convenient but too easy to cargo-cult;
- write/send verbs already exist for M5 validation and must not be expanded or normalized without stronger confirmation/cockpit parity.

## Non-negotiable constraints

- No production-enabled remote control surface.
- No hidden MCP-only powers.
- No generic `app.control`, `shell.run`, `http.request`, `ipc.send`, `eval`, selector, coordinate, process, file, or database access.
- No unbounded plaintext message history or contact export.
- No background agent sending real messages without an explicit operator-approved path.
- No global lookup/account discovery/account-existence oracle.
- No silent fallback from denied app-native verbs to UI automation.
- All write/action verbs require cockpit parity and an inspector operator lease.

## Threats to design against

| Threat | Mitigation |
|---|---|
| Compromised/over-curious agent reads all messages or contacts | Only bounded summaries/previews; no full dumps; per-verb output caps; app-side privacy filtering |
| Agent sends messages as the user | Split `draft.set` and `draft.submit`; lease-gated submit; cockpit parity; audit; consider per-action confirmation for real sends |
| MCP client bypasses cockpit/operator | MCP cannot arm; broker enforces lease; app enforces token/runtime gate |
| Inspector becomes generic transport tunnel | Explicit verb allowlist only; no caller-provided paths/URLs/IPC/method names beyond known verbs |
| Debug integration ships enabled | compile-time + runtime disabled by default; release-mode denial tests |
| App pairing token leaks | short-lived/dev-only pairing; do not persist in docs/logs; deny on missing/mismatch; rotate by rebuild/restart for now |
| Contact/share surfaces become enumeration tools | Return local state only; never “account exists/found/available”; use Not-in-contacts/local wording |
| UI automation bypasses app-native checks | Prefer app-native debug verbs; no automatic downgrade to desktop input; keep UI automation as separately leased validation fallback |

## Recommended first slice

Start read-only.

### Allow in first implementation

1. `m6.conversationList.summary.read`
   - bounded rows only;
   - local labels/subtitles/previews already visible in UI;
   - max rows and preview length;
   - no raw full history;
   - no backend state names.

2. `m6.contacts.summary.read`
   - bounded active local contacts;
   - local display labels and safe address labels;
   - no hidden/blocked contacts unless explicitly needed for a safety test, and then counts only;
   - no full export.

3. `m6.profileShare.summary.read`
   - profile label;
   - contact-code/link/payload metadata;
   - optionally the actual share link only when the operator explicitly arms the validation capability;
   - no identity-proof/account language.

4. `m6.firstContact.status.read`
   - current chat contact state summary such as `knownLocalContact`, `notInContactsVisible`, and visible action labels;
   - no recipient availability/existence conclusion.

### Defer initially

- `startChatByIdentifier`
- `contact.nickname.set`
- `contact.hide`
- `contact.block`
- `draft.set`
- `draft.submit`

These are useful, but they mutate local state or send externally. Add them only after read-only surfaces prove the gates and cockpit parity.

## Implemented M6-008 read-only slice

The project owner approved the first M6-008 implementation slice as read-only only. The app-side debug integration now allowlists these additional fixed methods:

- `m6.conversationList.summary.read` — returns at most 8 conversation-list rows with bounded local UI labels/subtitles/previews, row counts, truncation flags, and shape-only conversation references. It does not return full history or raw backend state names.
- `m6.contacts.summary.read` — returns at most 12 active local contact rows with bounded safe labels and up to 3 safe address labels per row. Hidden/blocked contacts are omitted rather than dumped.
- `m6.profileShare.summary.read` — returns profile/share metadata only: bounded profile label, identifier kind/value shape, share-link scheme/host/length, payload version/count/length. The actual share link and payload text are omitted in this first slice.
- `m6.firstContact.status.read` — returns local visible first-contact UX state booleans and visible action labels only. It must not claim account existence, availability, delivery, acceptance, rejection, or block status.

All four methods remain behind the existing debug compile/runtime/release/token gates. They are not write verbs and must not be silently expanded into start-chat, contact edit/hide/block, draft, send, arbitrary method forwarding, JSON tunneling, app control, or UI automation fallback.

## Candidate capability split

Inspector lease capabilities should be narrow:

- `app.integration.m6.read` — read bounded M6 summaries.
- `app.integration.contact.write` — local contact edits only, if later approved.
- `app.integration.chat.open` — open/start local request shell only, if later approved.
- `app.integration.conversation.draft.set` — existing bounded draft set.
- `app.integration.conversation.draft.submit` — high-risk explicit send path.

Do not bundle these into one `app.integration.control` capability.

## Required tests before dogfood

### sigRelay app-side tests

- integration disabled by default;
- not compiled denies;
- runtime disabled denies;
- release mode denies;
- missing/bad token denies;
- unknown method denies;
- read methods return bounded output;
- no forbidden copy: login/register/found account/account exists/available;
- production/release build cannot enable integration accidentally.

### mcp-app-inspector tests

- locked broker denies M6 tools;
- missing lease denies;
- wrong capability denies;
- MCP cannot arm itself;
- cockpit and MCP expose the same write/action controls;
- read outputs are bounded;
- unknown project/app/integration IDs deny;
- audit records include allow/deny reasons.

## Design review checklist

Before implementation starts, answer these for every proposed verb:

1. What exact user-visible purpose does this support?
2. Is it read-only or mutating?
3. Does it expose plaintext, contacts, identifiers, or message-send authority?
4. What is the maximum output size?
5. What local/operator/app gates must pass?
6. What cockpit control mirrors it?
7. What does the app audit?
8. What does the inspector audit?
9. What abuse case would make us regret this verb?
10. Can we validate M6 without it?

## Starting decision

M6-008 should begin with a reviewed read-only design/implementation slice. Write actions should remain blocked until read-only integration proves the end-to-end gate model.

## M7 identity/security note

The owner and the assistant noted that granting account access to another user device
and granting app access to a provider-neutral third-party controller are related
trust problems. A controller implementation must satisfy the provider-neutral trust contract.

For later planning, trusted controller pairing should be considered alongside
account identity/multi-device access while remaining a separate production trust
plane from ordinary debug tooling. It should use controller keypairs, visible
in-app pairing, signed requests, typed app-owned per-capability grants,
revocation, connected-controller state, and audit. It must not inherit broad
login/session authority or accept debug-to-production credential promotion.
M8-020 will compare app-local controller APIs, scoped ordinary-message
consumption, optional typed command envelopes, and a reviewed combination
without preselecting one.
