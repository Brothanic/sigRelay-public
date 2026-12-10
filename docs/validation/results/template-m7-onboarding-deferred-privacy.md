# M7 Onboarding and Deferred Privacy Validation Result — YYYY-MM-DD

## Summary

- Result: pending
- Confidence level: full milestone validation / focused regression / smoke
- Operator(s):
- Branch:
- Commit:
- Working tree clean before run: yes/no
- Validation source: `docs/validation/m7-onboarding-deferred-privacy.md`

## Environment

- Backend URI:
- SpacetimeDB database:
- SpacetimeDB database identity:
- Fresh database: yes/no
- Transport mode: HTTPS/WSS / local plaintext / explicit dev plaintext
- Plaintext dev override used: yes/no + reason
- Mac host/IP used by Android:
- Windows device:
- Android device:
- debug inspector build/config used:
- Artifact folder or screenshot location:

## Client roles

Windows/Alice:

- Install state: fresh/reused
- Generated account reference: redacted/suffix only
- Current alias/share payload shape:
- Notes:

Android/Bob:

- Install state: fresh/reused
- Generated account reference: redacted/suffix only
- Current alias/share payload shape:
- Notes:

## Fast automated gates

- Backend typecheck:
  - Command: `cd backend/spacetimedb/module && npm run typecheck`
  - Result:
  - Notes/output:
- Backend tests:
  - Command: `cd backend/spacetimedb/module && npm test`
  - Result:
  - Notes/output:
- Backend build:
  - Command: `cd backend/spacetimedb/module && npm run build`
  - Result:
  - Notes/output:
- Shared core tests:
  - Command: `cd packages/shared_core && dart test`
  - Result:
  - Notes/output:
- Flutter analyze:
  - Command: `cd apps/flutter_app && flutter analyze`
  - Result:
  - Notes/output:
- Flutter tests:
  - Command: `cd apps/flutter_app && flutter test`
  - Result:
  - Notes/output:
- SpacetimeDB adapter tests:
  - Command: `cd packages/spacetimedb_adapter && npm test`
  - Result:
  - Notes/output:
- Whitespace check:
  - Command: `git diff --check`
  - Result:
  - Notes/output:

## Ciphertext-only sentinel evidence

- Established send sentinel absent from backend/adapter/HTTP inputs:
  - Result:
  - Evidence:
- First-contact request sentinel absent from backend/adapter/HTTP inputs:
  - Result:
  - Evidence:
- Alias/resolved-target request sentinel absent from backend/adapter/HTTP inputs:
  - Result:
  - Evidence:
- Request reply sentinel absent from backend/adapter/HTTP inputs:
  - Result:
  - Evidence:
- Notes on where sentinel plaintext is allowed locally:

## Scenario results

### M7-ODP-01 — Fresh install onboarding copy

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-02 — Generated account provisioning persists locally

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-03 — Provisioning failure does not create half-local account

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-04 — Restart after provisioning restores current account

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-05 — Profile/share/link/QR are alias-only

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Decoded payload shape, redacted:

```text
<version/identifier-kind/length only; no full long-lived payload unless ephemeral>
```

### M7-ODP-06 — Contact link import is local-only

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-07 — Active alias first send submits encrypted request envelope only

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-08 — Unknown alias behaves like generic custody/sink path

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Response-shape comparison:

```text
active alias:
never-created alias:
unavailable/request-disabled/no-bootstrap:
```

### M7-ODP-09 — Regenerate contact code rotates alias without sender oracle

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Old-vs-never alias comparison:

```text
old regenerated alias:
never-created alias:
```

### M7-ODP-10 — Reset local account is local-only

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-11 — Reset repeatability

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-12 — Post-reset old account/alias sends do not reveal reset

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-13 — M6-deferred destructive/privacy matrix

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Matrix comparison:

| Case | Sender-visible result | Public backend state | Recipient-local state | Notes |
| --- | --- | --- | --- | --- |
| valid pending target | | | | |
| nonexistent alias/target | | | | |
| unavailable/no-bootstrap/request-disabled | | | | |
| hidden/deleted local chat | | | | |
| privately blocked requester | | | | |
| old regenerated alias | | | | |
| post-reset old alias | | | | |
| established target | | | | |

### M7-ODP-14 — Transport mode evidence

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-15 — Ciphertext-only backend boundary regression

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M7-ODP-16 — Safe debug/inspector validation support

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

## Public/private backend inspection

Public SQL checked:

```text
<paste redacted public rows/excerpts here>
```

Private SQL denial checked:

```text
<paste private table denial excerpts here>
```

Forbidden exposure search/result:

```text
<raw endpoint IDs / private keys / plaintext bodies / alias lifecycle states absent or list blocker>
```

## Limitations

-

## Blockers

-

## Follow-up recommendations

-

## Final recommendation

Closeout / rerun required / split blockers first:
