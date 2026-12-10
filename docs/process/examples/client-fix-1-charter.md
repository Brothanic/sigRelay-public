# CLIENT-FIX-1 lane charter

Source: November 25, 2026 CLIENT-FIX-1 implementation charter (sanitized excerpt).

**Base:** `9bc4d07504571a2db5511c1b4c68652ff80eacdc`.

**Scope:** Client recovery and user-visible correctness. Preserve the native and
Flutter contract and ABI codes unless a finding requires a change. The charter
excludes relay, wire, and cryptography changes.

- **CA-SOL-01.** A transient Fetch refusal keeps an authenticated client in
  session and polling with backoff.
- **CA-SOL-02.** After reconnect and login, re-evaluate whether a receive
  warning still blocks polling.
- **CA-SOL-03–06.** Reconcile cleanup when an admitted send survives a restart.
  Show the finished attempt state on a pending tile. Keep a promised exact
  retry when storage is full, or update the banner. Report a send as settled
  only after admitted-row cleanup completes.
- **CA-SOL-09.** Distinguish full quarantine from Fetch refusal in the app.

For each change, add a native or Flutter regression as appropriate and compare the base and
candidate. Run targeted native and Flutter tests, Flutter analysis, clippy on touched Rust crates,
Fast and the outgoing scan. Return the base, tip, results and sealed patch series for independent reviewer
review.
