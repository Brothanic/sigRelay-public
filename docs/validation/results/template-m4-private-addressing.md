# M4 Private Addressing Validation Result — YYYY-MM-DD

## Summary

- Result: pending
- Confidence level: full milestone validation / focused regression / smoke
- Operator(s):
- Branch:
- Commit:
- Working tree clean before run: yes/no
- Validation source: `docs/validation/m4-private-addressing.md`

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

- Account ID: `acct-alice-m4`
- Label: `M4 Windows Alice`
- Peer account ID: `acct-bob-m4`
- Endpoint ID/suffix:
- Locator lookup value: `m4loc-acct-alice-m4`

Android/Bob:

- Account ID: `acct-bob-m4`
- Label: `M4 Phone Bob`
- Peer account ID: `acct-alice-m4`
- Endpoint ID/suffix:
- Locator lookup value: `m4loc-acct-bob-m4`

## Fast automated gates

- Backend tests:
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
- Android bridge build/stage:
  - Command: `./scripts/build-protocol-bridges.sh android`
  - Result:
  - Notes/output:
- Windows bridge build/stage:
  - Command: `powershell -ExecutionPolicy Bypass -File .\scripts\build-protocol-bridges.ps1 windows`
  - Result:
  - Notes/output:
- Validation helper syntax:
  - Command: `bash -n scripts/validation/m4-capture-evidence.sh`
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

### M4-PA-01 — Fresh backend publish/start

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M4-PA-02 — Fresh Android + Windows client setup

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M4-PA-03 — Alice-first request-only first contact

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M4-PA-04 — Bob reciprocal reply establishes pending route

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M4-PA-05 — Bidirectional established CRDH sends

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M4-PA-06 — Restart/durability

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

### M4-PA-07 — Public/private backend inspection

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Public SQL checked:

```text
<paste direct_conversation/ciphertext_envelope excerpts here>
```

Private SQL denial checked:

```text
<paste private table denial excerpts here>
```

Raw endpoint exposure search:

```text
<paste search result or statement that no raw endpoint IDs were present>
```

### M4-PA-08 — Negative privacy probes

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Probe notes:

- Nonexistent target:
- Unavailable/no-bootstrap target:
- Malformed/random never-issued CRDH:

### M4-PA-09 — Chat UX regressions: bursts, focus, and catch-up

- Result: pending/pass/fail/deferred
- Evidence:
- Notes:

Chat UX notes:

- Flutter widget regression tests:
- Android → Windows burst size:
- Windows was at/near bottom before burst: yes/no
- Newest burst message visible on Windows after delivery: yes/no
- Windows rapid send/composer focus checked: yes/no
- Windows → Android burst size:
- Android opened/caught up at newest message: yes/no
- Intentional scroll-up preservation checked: yes/no

### M4-PA-10 — Evidence capture and closeout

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
