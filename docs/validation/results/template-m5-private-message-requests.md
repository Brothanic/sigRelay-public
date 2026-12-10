# M5 Private Message Requests Validation Result — YYYY-MM-DD

## Summary

- Result: pending
- Confidence level: full milestone validation / focused regression / smoke
- Operator(s):
- Branch:
- Commit:
- Working tree clean before run: yes/no
- Validation source: `docs/validation/m5-private-message-requests.md`

## Environment

- Backend URI:
- SpacetimeDB database:
- SpacetimeDB database identity:
- Fresh database: yes/no
- Mac host/IP used by Android:
- Windows device:
- Android device:
- Artifact folder or screenshot location:

## Client roles

Windows/Alice:

- Account ID:
- Label:
- Peer account ID:
- Endpoint ID/suffix:
- Locator lookup value:

Android/Bob:

- Account ID:
- Label:
- Peer account ID:
- Endpoint ID/suffix:
- Locator lookup value:

## P0 decision coverage

- First-contact anti-enumeration/privacy gate:
  - Result:
  - Evidence:
- Non-enumerating encrypted first-message requests:
  - Implemented/design-only/deferred:
  - Result:
  - Evidence:
- Opaque endpoint/device abstraction cleanup:
  - Result:
  - Evidence:

## Fast automated gates

- Backend tests:
  - Command:
  - Result:
  - Notes/output:
- Backend typecheck:
  - Command:
  - Result:
  - Notes/output:
- Backend build:
  - Command:
  - Result:
  - Notes/output:
- Shared core tests:
  - Command:
  - Result:
  - Notes/output:
- Flutter analyze:
  - Command:
  - Result:
  - Notes/output:
- Flutter tests:
  - Command:
  - Result:
  - Notes/output:
- Validation helper/script checks:
  - Command:
  - Result:
  - Notes/output:
- Whitespace check:
  - Command: `git diff --check`
  - Result:
  - Notes/output:

## Local integration setup

- Backend start command:
- Backend publish command:
- Database cleanup/reset command, if any:
- Android reachability check:
- Evidence helper output pasted or linked:

## Scenario results

### M5-MR-01 — Fresh backend and client setup

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M5-MR-02 — Alice sends first-contact request

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M5-MR-03 — Bob sees inbound request

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M5-MR-04 — Accept/reply establishes route

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M5-MR-05 — Reject/ignore/block stays non-enumerating to sender

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Response-shape comparison:

```text
valid pending target:
nonexistent target:
request-disabled/unavailable target:
blocked/rejected path:
```

### M5-MR-06 — Nonexistent/unavailable target probes

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Probe notes:

- Nonexistent target:
- No-bootstrap/unavailable target:
- Request-disabled target:

### M5-MR-07 — Endpoint/device abstraction exposure audit

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Public SQL checked:

```text
<paste request/conversation/ciphertext excerpts here>
```

Private SQL denial checked:

```text
<paste private table denial excerpts here>
```

Raw endpoint exposure search:

```text
<paste search result or statement that no raw endpoint IDs were present>
```

### M5-MR-08 — Encrypted first-message decision validation

- Result: pending/pass/fail/deferred
- Implemented/design-only/deferred:
- Evidence:
- Notes:

### M5-MR-09 — Restart, catch-up, and chat UX regression gates

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Chat UX notes:

- Burst autoscroll checked: yes/no
- Rapid composer focus checked: yes/no
- Catch-up opens at newest checked: yes/no
- Intentional scroll-up preservation checked: yes/no

### M5-MR-10 — Evidence capture and closeout

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

## Limitations

-

## Blockers

-

## Follow-up recommendations

-

## Final recommendation

Closeout / rerun required / split blockers first:
