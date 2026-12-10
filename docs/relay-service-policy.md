# Relay service policy: rate ceilings and refusals

This record pins the numbers and refusal layers that `V2-META-012` leaves to the relay. It adds no rule. The
signed spec governs where they differ.

- **Owner decisions, 2026-11-24:** the ceilings below. No fairness amendment for shared capacity.
- **Manager decision, 2026-11-24:** the refusal layers, from the adopted
  quota design review (internal process record).
- **Decision log:** [the 2026-11-24 row](decisions.md#decision-log).

## Ceilings

| Keyspace | Key | Ceilings | Charged | State |
|---|---|---|---|---|
| Established route | Sending route | 120 per 60 s and 3,000 per 3,600 s | Once per newly admitted logical send. Replay, stale refresh, deadline and other pre-admission refusals are not charged. Parked routes keep the limit (`V2-PARK-001`). | Enforced on `SUBMIT` in both backends (QUOTA-2). |
| Request phase | Sending `AccountId` | 20 per 60 s and 100 per 3,600 s, as signed (M5) | One unit per request send: an invitation, an invitation with its index-0 text, or a later request message. An exact retry of an admitted envelope is not charged. | Ledger ready. `REQUEST_SUBMIT` enforcement is QUOTA lane 3, on the real I13 path. |
| Login | Presented `DeviceRef` | 6 per 60 s | Each well-formed `LOGIN_CHALLENGE`, before any lookup or real/decoy work. `LOGIN` is not charged: a connection holds one single-use challenge. | Enforced (QUOTA-1). |

The ceilings are service policy, not wire fields. No response carries a retry delay, a count, a remaining quota,
a reason or a capacity class. Tests inject lower ceilings and their own clock.

## Refusal layers (`V2-RELAY-022`)

- **Established route: inner `TRY_LATER` inside outer `OK`.** This is mandated, not chosen. `V2-RELAY-022`
  allows an outer refusal for `SUBMIT` only at steps 1 and 2 of `V2-RECV-032`. The quota check follows step 3
  (replay), so its outcome travels inside `OK`. It comes after the replay, deadline and currency checks and
  before volume and custody. The `SubmitResultCore` carries no position fields. A replay of an admitted send
  still returns its original `ADMITTED`, even on a saturated route.
  - **Charge point.** The edge hands the backend a handle on its ledger with each admission
    (`storage::Admission::quota`), so every storage instance charges the ledger of the process that accepted
    the request. The backend reserves the unit inside its serialized admission. On PostgreSQL the order is
    permit, advisory lock, one relay-time reading, replay, deadline, currency, route limit, custody charge.
  - **Refusals are not charged.** A route refusal commits an XID-free transaction and leaves custody, the slot
    counter, replay and positions as they were. A unit reserved for an admission that is then refused (volume or
    custody) or rolled back before COMMIT is returned.
  - **Unknown outcomes are charged.** The unit becomes final immediately before COMMIT is invoked, with nothing
    fallible in between, so it stays when the outcome is unknown or the driver call unwinds (design review C1). The
    worst case is one extra unit per ambiguous commit, which ages out with its window.
  - **The reference backend** stages a whole admission before publishing it, and prunes expired replay records only
    on a successful admission, so a refusal changes no replay state.
- **Login: outer `TRY_LATER` with no entries.** The Authorization column of §14.4, as amended by A12, covers
  over-limit `LOGIN_CHALLENGE` requests directly under the `V2-META-012` login limit. A decoy challenge in its
  place would cost an X-Wing seal per refused attempt, which the limit exists to bound.
  - The refusal changes no state: a challenge already pending on the connection stays pending.
  - A `LOGIN` with no pending challenge gets the generic `REJECTED`.
  - No lookup happens, so the answer is the same for enabled, unknown, removed and disabled refs.
  - The native client maps it to `Unavailable`. A later attempt is a new attempt with its own 60,000 ms budget
    (`V2-RELAY-010`). There is no automatic login loop.
- **Request phase: outer `TRY_LATER` before processing.** §14.4 lists "session, M5 limits" as the Authorization,
  and `V2-REQ-005` orders limits before the serving set and replay. Lane 3 settles the charge point.

## The ledger

- **One per serving process.** The host builds it at startup and shares it across every TLS accept and storage
  instance. It is never kept per socket, address or device record.
  - A process exit, crash or reboot clears it (`V2-META-010`: memory only).
  - A reconnect, a device change or a database reconnect keeps it.
- **Clock.** Windows run on hostclock `E`, the suspend-counting monotonic clock. They never use the wall clock,
  relay time or request timestamps. A failed or backward clock refuses with the same `TRY_LATER` and clears
  nothing.
- **Windows.** Every window is exact: a debit taken at `t` counts toward its key's windows while
  `t <= now < t + W`, which is `(now - W, now]`. At expiry it stops counting toward those windows. It still
  occupies an entry until its key is pruned or swept. No window ever admits more than its ceiling.
  - Example: a key whose only binding window is full because of a debit at `t` is refused at `t + W - 1` ms and
    admitted again at `t + W`. That assumes a healthy clock, every other window of the key with room, and room in
    its keyspace.
  - A key below its ceilings can still get the same `TRY_LATER` when its keyspace is at a ceiling or the clock
    has failed.
  - A key keeps the exact elapsed times of its debits inside its longest window, and one list serves both of a
    route's or an account's windows.
  - A refused attempt is not debited, so retries do not extend a lockout.
- **Memory budget.** Ceilings per keyspace:

  | Keyspace | Keys | Entries | Worst case |
  |---|---:|---:|---:|
  | Login | 65,536 | 393,216 (6 per key) | 24.25 MiB |
  | Route | 16,384 | 1,048,576 | 20.56 MiB |
  | Account | 16,384 | 1,048,576 | 20.56 MiB |
  | Total | | | 65.4 MiB, plus allocator overhead |

  An entry is the 8-octet time of one debit. Both ceilings count what is held, including debits that expired but
  are not yet pruned or swept. Each worst case is two key tables sized for the key ceiling plus
  `2 * max_debits + 4 * max_keys` timestamp slots. A test computes the totals from the capacities that std
  allocates on the pinned toolchain.
  - **Timestamp storage follows the held entries.** After pruning, a list is compacted when its capacity exceeds
    `2 * len + 4` slots.
  - **Key tables are rebuilt by every sweep pass.** A pass moves the table aside as `pending`, visits its keys
    into a new table sized for them, and frees the old allocation when it ends.
  - **No tombstones.** Keys are removed only by a pass, so the live table grows by insertion alone, never by
    tombstones, and a peak never outlives the next pass. The second table in the worst case is the one a pass
    has moved aside.
  - **Turnover is tested.** A test keeps a keyspace at its key ceiling for 256 passes while keys turn over, and
    shows the table staying at its sized capacity and within this budget. An emptied keyspace keeps no table.
  - A keyspace at either ceiling refuses with the same `TRY_LATER`. It never evicts an entry.
  - For login, the key ceiling binds first. For routes and accounts the entry ceiling binds above 1,048,576 debits
    an hour across the keyspace, about 291 per second. The key ceiling binds above 16,384 senders or routes active
    in one hour.
- **Reclamation.** The host starts `Ledger::spawn_reclaimer` once, at startup. Its thread calls `reclaim()`
  every 500 ms (`RECLAIM_INTERVAL`), independent of the serving loop and of backend work. Backend work can block
  for seconds; worker retirement alone waits up to 5 s.
  - A sweep pass starts at most once a second per keyspace (`SWEEP_MS`).
  - A pass visits at most 1,024 keys per lock acquisition (`SWEEP_CHUNK`) and releases the lock between chunks. A
    charge does at most one chunk.
  - A test drives a 65,536-key pass, checks for exactly one lock acquisition per 1,024 keys, and measures each
    hold. In a debug build the worst hold was 13 to 44 ms, and the whole pass took 0.14 to 0.25 s.
  - **Cleanup delay.** With a healthy clock, expired debits, and keys left with none, are gone within
    `SWEEP_MS + RECLAIM_INTERVAL` of their expiry. That is 1.5 s, the nominal cadence. Added to it are:
    - the pass's own run time;
    - waits for the table lock behind serving, which holds it for one key's charge and at most one chunk;
    - OS scheduling.

    That sum is the longest that expired rate state stays in memory past its window (V2-META-010). Expired state
    is never counted toward a window.
  - On a failed or backward clock a pass changes nothing, so no entry is dropped.
  - The serving loops' own `reclaim()` calls are opportunistic. The thread holds only a weak reference and ends
    with the ledger.
- **No output.** No ledger type is printed, serialized, logged or exported as a metric (`V2-META-030`).

**Residual (design review C4).** Each presented ref has its own limit, so one client can present many distinct
refs. A spray of more than 65,536 refs within 60 s fills the login table. Login then answers `TRY_LATER` for
every new ref until debits age out, within 60 s. The refusal is recipient-neutral because no lookup happens.
Refs already in the table keep their own allowance. Per-connection pacing would be connection state that
`V2-META-012` does not list, so it needs its own decision. The route and account debit ceilings are the same kind
of residual. Only aggregate traffic of that keyspace can reach them, never one key within its own ceilings.

## Hosts

- `session-edge` (`relay/measure`) serves with this policy.
- The PROTO smoke host (`relay/measure` smoke) is a labelled fixture host. Its scenarios log each synthetic
  device in about once per two-second cell, and its stream cells send 21 per second on one route. So it lifts
  the login and route ceilings.
- Suites that are not about rate limits share `sigrelay_relay_conformance::limits::unmetered()` per fixture.

## Not covered yet

- The A6 decoy answer (`V2-RELAY-013`) is not implemented. After its charge, an unknown ref still gets
  `REJECTED`.
- Request enforcement waits for QUOTA lane 3. The relay has no `REQUEST_SUBMIT` operation or I13 request
  storage yet, so the account ledger is not charged anywhere. Read-only permit paths and typed capacity outcomes
  come with lane 5a.
- The relay models neither sink nor parked routes yet. When it does, both keep the route limit
  (`V2-SINK-001`, `V2-PARK-001`).
- One serving process per namespace is assumed. Several processes would multiply every limit.
