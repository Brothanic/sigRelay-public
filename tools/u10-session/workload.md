# Foreground PROTO workload, local control v2

This is release-excluded test orchestration. The relay still carries ordinary
synthetic text. No new message schema, operation or product receipt is defined.
Only the native PROTO-network phone wrapper echoes, driven by foreground Fetch /
Next after authenticated receive commit. History and duplicate events never echo.

The peer's legacy fixed opcodes/replies remain available. After public bootstrap,
byte 5 plus `U10P` and byte 2 selects v2. Commands are bytes: 0 stop, 1 Login,
2 send one ordinary manual text, 3 Fetch/drain, 4 one round, 5 final phone report, 6 local lifecycle snapshot.
One failed command emits one failure reply then exits 1; no retry. The caller
keeps polling during operator checkpoints (5 seconds; edge idle limit 60 seconds).

Each reply is exactly 463 bytes: `U10R`, version byte 2, echoed opcode, success
byte (0/1), then 57 big-endian u64 values. Unknown versions/opcodes fail closed.
Values: started/completed/timeout counts (including warmup); RTT summary (5);
Mac statistics (24); phone statistics (24, zero until final report); phone-present
Boolean (1). A summary is n/min/midpoint median/nearest-rank p95/max in
microseconds (midpoint rounded down to emitted microsecond precision). Empty wire summaries have n=0 and all values zero; receipt timing values are null.
Unmeasured Open is null in receipts, rather than zero latency.
Each side has committed/duplicate/conflict/expired/rejected receives (5),
submit attempted/admitted/unknown-or-rejected (3), timed submit summary (5),
Login summary (5), latest local Open duration (1), timed unknown/rejected submit summary (5). Each explicit lifecycle snapshot is retained separately: initial, reopen,
force-stop/relaunch and same-APK replacement. Mac Open is timed locally. Phone
Open/Login samples belong to the current native host; the runner snapshots them
before the next lifecycle boundary.

The peer generates a random 128-bit memory-only correlation token, sends one
probe, waits up to 30 seconds for its matching committed return, and only then
starts the next. Three warmups precede twenty timed rounds. The phone accepts
only serial indices 0..22 with that first token, never resends unknown admission,
and reports only aggregate counters/timings via one ordinary synthetic text.
RTT starts at the Mac native send call and stops at matching return processing;
it includes both deliveries, polling, crypto/storage and echo scheduling. It is
never halved. Round probe and echo fit the existing 256-byte text bucket. Final
report traffic may use a larger existing bucket and is outside timed rounds.
Correlation text, token and samples never enter control replies or receipts.

Three manual messages each way precede timed rounds. Each direction receives
32 ordinary messages on Mac (one seed response, four lifecycle responses, three manual, 23 rounds,
one final report) and 28 on the latest phone host (one lifecycle request, three
manual, 23 rounds, one final report request). Phone final submit counts exclude
its own reporting send (27 expected admitted); Mac submits include all four
lifecycle requests, one seed and final report (32). Warmup submits are counted but their
durations excluded. Optional resources remain not measured. No device evidence
is inferred from fake tests or host execution.

Receive counters are taken at the native receive commit, before cursor
publication or event draining. A failed later cursor commit cannot hide the
receive; a replay increments duplicate separately. A new wrapper/control phase
subtracts its initial numeric baseline, without changing history/replay state.

Submit timing summaries are separate for admitted and unknown/rejected local
outcomes. Unknown/rejected admission ends the workload, without retry; it is
never pooled into the admitted timing summary. Both endpoints retain at most
twenty admitted samples and one failed timed submit sample.
