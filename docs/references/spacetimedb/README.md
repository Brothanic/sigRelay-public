# SpacetimeDB References

This folder holds curated local reference notes for SpacetimeDB work relevant to `sigRelay`.

Purpose:
- reduce repeated web searching
- give agents stable local starting context
- record what was actually observed locally versus what only exists in official docs

## How To Use
For any task that touches SpacetimeDB:
1. read the task file
2. read the relevant files in this folder
3. only go back to official docs when the local packet is missing something or may be stale

## Current Files
- `cli.md` — observed local CLI install status and useful command/help facts
- `quickstart-typescript.md` — historical April quickstart observations and source lookup; the unused experiment was removed in cleanup C06

## Important Live-Interop Reminder
For HTTP bridge work, do not stop at source-level reasoning if a live local module/runtime is available.
This project has already hit real SpacetimeDB mismatches that only showed up against the live server, including:
- exposed procedure names using snake_case
- SQL table/column identifiers using snake_case
- SQL row keys surfacing as snake_case
- timestamps arriving in singleton-list form instead of bare integers
- stricter request `Content-Type` expectations than generic client helpers suggested

When a task touches SpacetimeDB transport or decoding behavior, treat a real local smoke test as high-value context, not optional polish.

## Status
This packet is intentionally small right now and should grow from real experiments, not from indiscriminate doc dumping.
