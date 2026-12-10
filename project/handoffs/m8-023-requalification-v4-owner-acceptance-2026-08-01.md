# M8-023 requalification-v4 owner acceptance

Date: 2026-08-01

Status: `OWNER_ACCEPTED`

## Owner decision

The project owner explicitly accepted the exact canonical M8-022 application-suite
requalification-v4 owner-evidence digest:

`f9addb4acf3fdd9bf8ddbf50a8753a4d991e13a15b42aa1724c2effe606549fdb1fc7544a1deff9d005dcb114b96e41d`

The accepted bytes remain:

- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v4/owner_evidence_input/OWNER_REQUALIFICATION_EVIDENCE_INPUT.json`
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v4/owner_evidence_input/OWNER_REQUALIFICATION_EVIDENCE_INPUT.sha384`

Canonical two-file output-only commit:

`ebc935260cc066b54d7d557cef2c72a6086212fa`

Reviewed combiner source-only activation:

`a69d0bcbb3c50f81e5933fe8ab46b18032af4d7d`

Exact six-root evidence baseline:

`83e99313ce013970f2e10d8e4e7ec3b4a5d49239`

The manifest intentionally retains `PENDING_OWNER_ACCEPTANCE`. Acceptance is a
separate owner decision over its exact domain-separated digest; rewriting the
manifest after acceptance would create different bytes and a different digest.

## Accepted scope

This decision accepts only the exact v4 canonical evidence bundle above as the
successor authority for continuing M8-023 Crypto Wave 2.

It closes the slice-16 predecessor conflict in favor of the already approved
completed-core semantics. Runtime slice 16 must implement the accepted v4
`InvitationPossessionProofInputCore` contract:

- exact core length: 400 bytes;
- exact typed ObjectDigestFrame length: 428 bytes;
- exact SHA-384:
  `f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`;
- the disputed child fields bind completed `BootstrapPreludeCore` and
  `ContributionCore` digests.

The retained v3 digest
`8fcb94af532557d3fec052c3bfc4927b62709da42915131b32feb3a3976bf0a9e8723e72bdeb3b5841b7c89ce059f78e`
remains immutable predecessor evidence and is forbidden as slice-16 runtime
authority.

## Nonclaims and remaining locks

This decision does not:

- rewrite or reinterpret original, v2, accepted-v3, or accepted-v4 evidence;
- enable the development suite in any ordinary or release runtime;
- promote the development suite to a stable or production assignment;
- authorize signing or authenticated-wrapper APIs;
- authorize provider, private-key, RNG, HPKE, secret-bearing ABI, or state work;
- authorize qualification evidence mutation, record, or verify actions;
- approve receiver-readiness carrier expansion; or
- claim production readiness, complete state-machine execution,
  authenticated/hermetic build attestation, or cross-host reproducibility.

Ordinary-runtime disposition remains `REJECT`.

## Result

The append-only v4 successor-evidence gate is closed. M8-023 remains
`in-progress`. Crypto Wave 2 runtime slice 16 may proceed against only this
exact accepted v4 closure and the existing reviewed core foundation.
