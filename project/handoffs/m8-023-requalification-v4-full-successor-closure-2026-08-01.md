# M8-023 requalification-v4 full-successor closure

The canonical v4 owner bundle is independently final `SHIP` at exact digest:

`f9addb4acf3fdd9bf8ddbf50a8753a4d991e13a15b42aa1724c2effe606549fdb1fc7544a1deff9d005dcb114b96e41d`

This digest is provisional and **not owner-accepted**. The retained manifest
remains `PENDING_OWNER_ACCEPTANCE`; ordinary-runtime disposition remains
`REJECT`.

## Exact checkpoints

- six-root final evidence baseline:
  `83e99313ce013970f2e10d8e4e7ec3b4a5d49239`;
- reviewed source-only combiner activation:
  `a69d0bcbb3c50f81e5933fe8ab46b18032af4d7d`;
- canonical two-file output-only commit:
  `ebc935260cc066b54d7d557cef2c72a6086212fa`.

## Canonical ordered roots

1. `rust_package`:
   `f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`
2. `circl_checked_subset`:
   `462c3ac8da558ff8b14b14009b47a3e82d54cb74255c6769fa61c56d1acf077779f6f47424d7fae0756c7a8792c91730`
3. `rust_provenance`:
   `e69af52a4c3c62cc053a03fcfbb8ee53a3099331c2d91ef4c890973081cbdff58915732ef0f02672de75d4459d4b9fcb`
4. `macos_live`:
   `02cff95a59d15f231e14e842961a9c64386191f582b2c11075afc4e845448d324c2d6ef87bc96c22d70cdb89cabc5cc7`
5. `android_live`:
   `bd90b5804e1b846e49e52c0fa3bb5c0e66d0eef276a9fd845e080fd76d6f0c0ef3afda907a0bef2ea9149b5a40afb4c9`
6. `windows_live`:
   `9b95ec6101a930193a9b9dd36f9b34c155bc1a729d6506d70b5d32176a7594af3123e5eeff4566915d22cdff54746098`

## Activation review and repair

Initial source review returned `REVISE` for two defects:

- HIGH: accepted v3 owner evidence was described but not independently bound;
- MEDIUM: correction-matrix insertion order differed from the retained
  canonical BTreeMap bytes.

The final activation binds the exact accepted-v3 980-file tree, canonical
owner input and receipt, file hash, and domain-separated digest; adds both to
the 22 authoritative source bindings and historical-preservation manifest;
fixes the canonical matrix order; and adds focused negative tests. Both
original reviewers returned final `SHIP`. The HIGH and MEDIUM findings are
handled; nothing remains pending or rejected.

## Generated-byte and full-successor review

Independent read-only lanes reconstructed:

- the exact two-file output-only successor, both mode `100644`;
- the canonical 69,141-byte manifest and exact 140-byte receipt;
- all 22 source bindings against the pinned baseline;
- original, v2, and accepted-v3 tree inventories and domain-separated
  predecessor receipts;
- the exact ordered 179-plus-two assignment closure;
- Option A correction and supersession matrices;
- the 14/29/37/28 census;
- the 897-path differential: 355 changed / 542 unchanged, split 27 core / 147
  authentication / 181 HPKE;
- the six ordered fresh roots;
- the 22-carrier outgoing sender-readiness boundary, with two receiver
  positives still not separately transport-qualified; and
- the complete nonclaim/privacy boundary.

Both reviews returned final `SHIP`. No finding was pending, rejected, or
handled during the generated-byte/full-successor review. Source self-test (58
cases), full self-test (48 cases), preflight, canonical read-only verification,
and clean/upstream parity all pass.

## Separate owner gate

The project owner must separately accept the exact digest above. Acceptance attaches
through an append-only closure record and must not rewrite the canonical
manifest bytes.

Until that explicit decision is recorded, Crypto Wave 2 runtime slice 16 and
all ordinary/release enablement remain locked.
