# M8-020 - ReDev Generic Production Controller Integration

## Metadata

- **Status:** planned
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-020-redev-generic-production-controller-integration
- **Depends on:** accepted durable scope-correction handoff at
  `project/handoffs/m8-019-scope-correction-2026-07-11.md`; M8-019 completion
  is explicitly not a dependency
- **Blocks:** any production controller or automation implementation
- **Multi-Agent:** required
- **Created:** 2026-07-11
- **Updated:** 2026-07-11

## Purpose

Define the provider-neutral production controller trust plane for sigRelay.
This redev compares architectures; it does not select one, implement anything,
or make relationship-epoch messaging depend on controller work.

local agent tooling may later implement the selected controller contract. The development manager is a local
persona/deployment and never a protocol role, executor class, principal type,
grant type, or dependency.

## Required Separation

The current inspector-based path is a debug/validation
plane. It remains explicitly armed, fixed-verb, bounded, release-excluded, and
incapable of minting, holding, exercising, or being promoted into production
controller authority.

A production controller must use a separate trust plane with explicit pairing,
controller-owned identity, typed app-owned capabilities, consent, user-visible
state, revocation, audit, and privacy-preserving failure behavior.

## Architectures To Compare

1. **App-local paired controller API:** a paired controller invokes bounded
   app-owned operations locally through explicit grants.
2. **Capability-scoped ordinary-message consumption:** a paired controller may
   consume selected ordinary messages under separately reviewed capabilities;
   ordinary chat authorship still grants no privileged authority.
3. **Optional typed command envelopes:** a distinct protocol carries typed
   commands with independent authorization and semantic replay rules.
4. **Reviewed combination:** combine only the minimal compatible parts after
   analyzing confused-deputy, metadata, consent, revocation, and recovery risks.

The redev must compare product value, trust ceremonies, capability granularity,
local/remote attack surface, metadata exposure, offline behavior, recovery,
revocation, confirmation, replay/idempotency, and migration. It must not assume
that command envelopes or a designated executor are required.

## Conditional Wave 2 Research

The command-safety material in
`project/handoffs/m8-019-wave2-reconciliation-2026-07-11.md` is conditional
research only. Executor topology, command ledgers, confirmation classes,
ambiguous external outcomes, receipts, and witnessing may be imported only if
the selected architecture actually needs them and after fresh provider-neutral
review. The designated the development manager executor recommendation is retracted.

## Non-Goals

- No code, backend schema, app API, or protocol implementation.
- No architecture selection without the project owner review.
- No production use of inspector tokens, debug mappings, or validation verbs.
- No generic RPC, wildcard capability, provider-defined authority string, or
  debug-to-production promotion.
- No dependency from M8-019 relationship epochs onto this task.

## Completion Criteria

- [ ] Current validation plane and future production trust plane are mapped.
- [ ] All four candidate architectures are compared against a shared threat and
      product model.
- [ ] Pairing, consent, typed app-owned grants, visibility, revocation, audit,
      recovery, privacy, and release boundaries are explicit.
- [ ] Conditional Wave 2 findings are accepted, rejected, or deferred with
      reasons after an architecture direction is chosen.
- [ ] the project owner approves a provider-neutral direction or explicitly defers it.
- [ ] Any implementation tasks are split only after the redev is accepted.

## Exact Next Step

Keep planned. Pick up separately after M8-019's scope correction is durable and
when the project owner wants to redev production controller integrations.
