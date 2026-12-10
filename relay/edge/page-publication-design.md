# Ordering page publication with loss of authority

## Current race and requirement

The TLS edge checks live session and queue authority after preparing each FETCH
response or SUBSCRIBE push. PostgreSQL observes authority at the final query's
statement snapshot. Memory observes it under the store mutex. A removal can
commit after that observation and before any bytes belonging to the page
reach TLS. The FETCH HTTP header and the subscription chunk-length line add
places where the writer can stall before sending the body. The initial
subscription HTTP header contains no page data.

V2-RELAY-011 requires serializing authority checks with mutation, rechecking
prepared reads and pushes before publication, and ending stale subscriptions.
The current check meets the literal recheck timing. V2-RELAY-035 also limits
service to current entitlement and says to stop at once on removal. Read
together, these rules require removal to win against a page that is still
private when removal commits. The spec leaves the exact server publication
point implicit and gives no guarantee about the arrival time of bytes already
published.

## Proposed local publication point

Treat transfer of an encoded page to its connection's output slot as
publication. Reserve the empty slot before entering the authority section.
Allow one page per connection, up to 1 MiB of encoded SRBE data and a fixed
descriptor. As an initial process limit, reserve at most 64 such pages
(64 MiB of payload) across preparing and handed-off responses. Debit capacity
before preparing a candidate and return it when the writer finishes or
discards the candidate. Return empty reservations before waiting for a wake
or retrying selection. Admission to that budget uses the existing response
deadline. Any protocol framing, TLS and socket work happens outside the
authority section.

- **Memory.** Reserve capacity, acquire the same Memory mutex used by
  removal, disable, generation changes and entitlement changes, and validate
  the session and first position from that guard. Move the owned page into
  the reserved slot with one nonblocking local state change, then release the
  mutex. All in-process writers and mutators must use that same instance.
- **PostgreSQL.** Reserve capacity, enter the existing maintenance read gate
  with zero XID permits, then start a read-only READ COMMITTED transaction.
  Take the shared transaction advisory lock for key `684614`. Run the final
  authoritative lookup in a separate statement after lock acquisition so its
  snapshot includes the last exclusive holder's commit. Validate the session's
  device, account and generation, queue entitlement and first position from
  this lookup. While holding the same transaction, move the page into the
  reserved slot and then end the transaction and release the maintenance
  guard. Existing removal and generation control take the maintenance read
  gate, then the exclusive transaction advisory lock on `684614`, through
  commit. Every serving-time authority mutation, including LOGIN promotion,
  disable, enrollment and floor changes, must follow that order through
  commit. Audit any alternate host or provisioning paths before using this
  as the common publication rule. Every process that serves the database
  must participate. A mutex in one edge process cannot fence another process.

The guarded handoff is a move into a reserved slot, with no allocation,
serialization, output-capacity wait, network I/O or writer lock acquisition.
Use a try-lock statement on the PostgreSQL path and retry only outside the
transaction within the response budget. A candidate for initial qualification
is a 50 ms elapsed budget per attempt including the authority query and
handoff. Check the deadline again before publishing and fail closed or retry
within the response budget if it has expired. This is an application deadline,
with scheduling and database cleanup contributing to actual lock hold time.
The writer drains each published slot in order using the existing output
deadline. Removal winning the guard yields a refusal for FETCH or a terminal
refusal and end for SUBSCRIBE, before exposing any framing for that page.

## Cost and limits

Memory lengthens the final authority mutex hold by a constant-time descriptor
transfer. PostgreSQL adds transaction start, a shared advisory-lock query and
transaction end to the final authority SELECT, with potential retries or
response refusal during contention. This performs no row locking, custody
writes or XID assignment. It keeps concurrent final PostgreSQL checks shared,
but their locks also contend with the existing exclusive admission lock.
Removal retains its existing SQL and XID charge. It may now wait for in-flight
final reads, the local transfer and transaction cleanup. A slow socket holds
only its reserved output capacity and existing connection resources. Measure
read latency, admission latency and removal delay before choosing budgets.

The order covers authority commits and local handoff while the guard is valid.
Page bytes handed off earlier can still reach TLS and the peer after removal,
including an entire page already in the output slot. It cannot retract bytes
from TLS buffers, the kernel or the network, or invalidate content the peer
already received. A deadline alone cannot make lock loss atomic with local
publication. If PostgreSQL releases the backend's lock on disconnect or
termination while the edge is still runnable, the edge can lack timely
knowledge of that loss. A guarantee spanning those events needs a topology
that couples authority ownership and publication, or an additional fence
that remains effective until the edge is quiescent.

## Recommendation

Agree on the reserved-slot transfer as the publication point and implement
that ordering before claiming the immediate-removal guarantee. Keep this
change in a separate integration unit so it can audit all authority mutators,
define the supported failure and deployment model, and qualify contention
and removal latency. Preserve the existing fresh recheck in the interim.
