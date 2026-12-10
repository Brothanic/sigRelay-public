# v2_dev_2 independent vectors

This is the shared CRYPTO-COMPLETION (CC) and MULTI-DEVICE (MD) ledger
for [spec §19.2](../../spec/v2.md#192-independent-vectors). The initial
spec input is `spec/v2.md` at `eae73ef9fbd48249ca93cd08303568fc149955e6`,
including its signed amendments. The chunk columns identify the consumers
in the two implementation plans (for example, CC 4a and MD 4).

- [coverage.tsv](coverage.tsv) inventories Appendix A and §19.2, including
  retained W dependencies that change interpretation or embed changed bytes.
  Each object needs both canonical bytes and applicable V2-ENC-006 rejection
  cases. Both relationship profiles need vectors; ReqTup is shared across
  profiles and the verified environment still separates them.
- [regressions.tsv](regressions.tsv) maps the catalogue's named defects and
  all 31 unresolved tests to successor rules. The rule associations are
  proposed coverage targets. Recover the named test's scenario from the
  frozen source when writing its successor. Review-only and deferred
  entries have their own dispositions.
- [SHA384SUMS](SHA384SUMS) pins every file in this directory except itself.

`planned` means a file is reserved in the plan; `pending` means a required
spec decision is open; `generated` means independent bytes exist and can be
regenerated. A generated row still needs review and an implementation test
that consumes it. A shared file can have rows at different stages.

## Generator provenance

For each generated set, record its author and model family, exact source
revision and rule IDs, generator path, interpreter or tool/library versions,
and whether the expected result is encoded bytes, a cryptographic result,
or a transition. The generator author must be separate from the product
implementer. Prefer the other model family. If that family has no capacity,
use a separate worker and cross-family review of the derivation (CC-OPUS-02).
Read the signed spec and its normative references, including W and C for
retained layouts. Use independent libraries or reference code. Commit expected
bytes before or alongside the product change. The product implementer consumes
the bytes unchanged. Fixture corrections come from the independent vector
author and are reviewed with the affected consumers. Use public synthetic
inputs, deterministic generator outputs and a read-only `--check` mode.

For existing reader and provenance details, see the
[parent index](../README.md). Existing [codec vectors](../codecs),
[context vectors](../contexts.tsv), [HPKE vectors](../hpke-u3.tsv),
[profile tuples](../profiles/tuples.tsv) and [protected store vectors](../protected-v1.tsv)
are inputs to future coverage reconciliation. Structural codec fixtures can
contain synthetic crypto fields. HPKE primitive fixtures with supplied frames
cover a narrower layer than a complete sealed object. Historical relocation
and qualification data retain their original version and provenance.

## Checks

Run `python3 -B test-vectors/v2_dev_2/check_coverage.py --check` from
the repository root. It verifies the manifest, checks rule citations against
declared rule IDs, and reports explicit MUST clauses without a generated
vector citation in this corpus. A citation means evidence exists for the
mapped case; review determines whether it exercises every part of the rule.
Product tests and proofs outside this corpus are tracked elsewhere.

After deliberate independent updates, run the generator then run
`python3 -B test-vectors/v2_dev_2/check_coverage.py --write-manifest`.

## Chunk 1a KDF vectors

[kdf.py](kdf.py) and [kdf.tsv](kdf.tsv) were authored by GPT-6.2 Sol
(OpenAI/Codex), independently of the planned Claude/Rust implementation. The
source is the signed spec at the revision above (§3–§5.2, §13, §16,
Appendix A.17 and Appendix B). The generator uses Python 3.9.6 stdlib
`struct`, `hmac` and `hashlib` (host LibreSSL 2.8.3); it imports no
product code, generated product data or external package.

Run `python3 -B test-vectors/v2_dev_2/kdf.py --check`. Each row is keyed by
`(profile, case)`. In a `derive` row, `info_hex` is the complete A.17
object, `salt_hex` and `ikm_hex` are public inputs, and `okm_hex` is the
exact derived output. A salt of `-` in a derive row denotes zero octets.
The two explicit control-seed columns split the 64-byte output Ed25519 first.
The Q8 column gives the delay in days from the unsigned big-endian 8-byte
output; its initial case uses the synthetic bootstrap instance ID as the salt.
Other inapplicable cells are `-`. For `reject_info`, decode the supplied info
under the named profile and require rejection before deriving.

The vectors exercise both relationship profiles, including a valid tuple for
the opposite profile as a negative. Same-input label cases must yield
distinct outputs. Two direction cases differ only in how they express empty
salt and must yield identical output. The reserve boundary uses the largest
representable `b = 4*J_max+3`, using the A6 index ceiling (V2-SCHED-028).

The A6 refresh by GPT-6.2 Sol uses signed `spec/v2.md` at
`fbc9d9d964da80ae800ae572caeeaa907393ce1c` (through A6b) and the same
Python 3.9.6 and LibreSSL 2.8.3. It adds A_CHAIN_STEP derived bytes under
both profiles (V2-KDF-003, A.17 and Appendix B). The vectors use the prior
A-chain value as salt, the contribution followed by the item digest as
IKM, and the incoming direction context with `a = k` and `b = 0` in info.

## HPKE header AAD vectors

[hpke_aad.py](hpke_aad.py) and [hpke_aad.tsv](hpke_aad.tsv) were authored
by GPT-6.2 Sol (OpenAI/Codex) using Python 3.9.6's `struct` and `hashlib`.
The inputs are the signed spec at `df3b3e634a612483ef5c14b964340f5f52479231`
(V2-ENC-001/002, V2-VER-001/004, V2-CRY-004/011, V2-WIRE-001/005/015,
and §5.4), the referenced C framing layouts and retained W registries,
and the public local environment IDs from the 2026-11-10 OQ-1 technical
decision. The established-message header uses the 256-octet payload bucket
(`0x8700`) assigned in the [spec-side codec vectors](../../spec/vectors/codecs.py).
The generator reads no implementation or fixture data.

Run `python3 -B test-vectors/v2_dev_2/hpke_aad.py --check`. For each wire
version and call site, the TSV records the exact header core body and all
72 bytes of AAD. The positive row hashes a type-specific ObjectDigestFrame.
The `changed_core` row flips one byte of the message deadline or login
expiry and recomputes the AAD for that header. That AAD cannot authenticate
the original header. The `wrong_digest` row places SHA-384 of the bare
core body in the AAD and must also fail against the original header.
