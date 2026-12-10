# M8-019 Current PQ Provider/Vector Spike - 2026-07-15

## Status

**Verdict: PARTIAL**

The selected Rust provider path is executable against the current official
HPKE-PQ draft-05 receiver vector and can enforce strict Ed25519 plus ML-DSA-65
dual verification. This materially improves the earlier feasibility evidence,
but it does not satisfy the accepted gate for assigning a wire `suite_id`.
`0x8000` remains unassigned.

## Question

Can the current RustCrypto path execute the selected
`MLKEM768-X25519`/HKDF-SHA-256/ChaCha20-Poly1305 construction from official
HPKE-PQ draft-05 bytes, and can the current signature providers enforce the
accepted strict-AND rule over one identical input?

## Exact Inputs

- official `hpkewg/hpke-pq` tag `draft-ietf-hpke-pq-03`, commit
  `5e8eabce802a0a32e5ab627cfca5776d4e8b2ec2`;
- official `hpkewg/hpke-pq` tag `draft-ietf-hpke-pq-05`, commit
  `6433c8fce0b8b749dfc86c1095081a88698ccfab`;
- `hpke = 0.14.0` with `x-wing = 0.1.0`;
- Cloudflare CIRCL `v1.6.1` through the draft-05 repository's Go verifier;
- `ed25519-dalek = 3.0.0`; and
- `ml-dsa = 0.1.1` using ML-DSA-65.

The throwaway harness used a fixed provider-smoke input that is explicitly not
an SRBE object, accepted frame, or proposed protocol vector.

## Findings

### Draft-03 to draft-05 comparison

The selected entry is unchanged across the two official tagged drafts:

- KEM name: `MLKEM768-X25519`;
- KEM id: `0x647a`;
- encapsulation: 1,120 bytes;
- public key: 1,216 bytes; and
- shared secret: 32 bytes.

Draft-05 expands and refreshes the vector package, but it does not change that
selected mapping or its labeled KEM id.

### Exact official vector provenance

The file bundled by `hpke 0.14.0` as
`test-vectors/pq-6433c8f.json` is byte-for-byte identical to the official
draft-05 tag's `test-vectors.json`. Both have SHA-256:

```text
35c59f4a0132e5631e50ac039d8ca3a72e99f5e92dfd94d45338d6ae243f613c
```

This is stronger evidence than the crate's stale source comment that points to
HPKE-PQ draft-03. It also exposes a documentation-quality concern: the crate
README, X-Wing source comments, underlying X-Wing crate, and bundled vector
filename cite several different draft revisions. Exact bytes and executable
vectors must remain the authority for any future suite profile.

The draft-05 repository also includes a separate Go verifier backed by
Cloudflare CIRCL, with explicit support for X-Wing KEM `0x647a`. Running it
locally over the complete official file passed the selected vector with zero
failures. The official reference generator, CIRCL verifier, and `hpke 0.14.0`
receiver therefore agree on the selected draft-05 bytes.

### Executable HPKE receiver result

A minimal external harness used the official draft-05 file directly and
selected Base mode, KEM `0x647a`, KDF `0x0001`, and AEAD `0x0003`.

- all 10 ciphertexts opened sequentially to the specified plaintexts;
- modified AAD failed authentication;
- modified ciphertext failed authentication; and
- the encapsulation length was 1,120 bytes.

This proves current draft-05 receiver compatibility for the selected tuple and
adds an independent-provider check through CIRCL. It does not make the
candidate `hpke 0.14.0` provider independently reproduce the deterministic
sender side or exercise sigRelay's eventual exact HPKE info/AAD frames.

### Strict dual-signature provider result

One identical fixed provider-smoke input was signed independently with pure
Ed25519 and pure ML-DSA-65. A strict verifier accepted only when both components
verified. It rejected:

- a changed input;
- a missing Ed25519 component;
- a missing ML-DSA-65 component;
- an invalid Ed25519 component; and
- an invalid ML-DSA-65 component.

Measured raw sizes were:

- Ed25519 signature/public key: 64/32 bytes; and
- ML-DSA-65 signature/public key: 3,309/1,952 bytes.

This proves the provider API can express the accepted `AND` policy. It is not a
reviewed hybrid-signature wire vector because exact SRBE TBS bytes, component
tags/order, keyset metadata, and wrapper digest bytes are not yet assigned.

### Platform and quality gates

- macOS release execution: passed;
- `cargo clippy --release -- -D warnings`: passed; and
- Android ARM64 release compilation with the rustup stable toolchain: passed.

The Homebrew Rust toolchain cannot consume rustup-installed cross targets, so
the Android check must select the rustup toolchain explicitly. That was a local
toolchain-selection issue, not a provider failure.

The published `hpke 0.14.0` package's own `kat` test build currently references
the `rand` crate without declaring it in its normalized package manifest. The
external harness was therefore necessary to exercise the official vector from
the packaged provider. This is a release/test-packaging defect and counts
against assurance, even though the externally driven vector passed.

Provider assurance also remains insufficient for production selection:

- the `hpke` README reports no paid audit of the crate and cites an internal
  Cloudflare review of the much older 0.8 release;
- `x-wing 0.1.0` explicitly reports no independent audit; and
- `ml-dsa 0.1.1` explicitly reports no independent audit.

Windows DLL build/load/round-trip evidence was not part of this run and remains
open.

## Verdict And Consequence

The current RustCrypto path is a credible development provider candidate and
the draft-03-versus-draft-05 receiver-compatibility concern is closed for the
selected tuple. The overall spike remains `PARTIAL` because it lacks:

- deterministic sender-side reproduction from the candidate provider;
- exact SRBE digest/TBS/AAD/info/component-wrapper bytes;
- reviewed cross-provider positive and negative vectors over those exact bytes;
- provider assurance sufficient for the intended security claim; and
- Windows live native evidence.

Therefore this result does not allocate, reserve, or imply `suite_id = 0x8000`.
The next technical package should define one complete non-wire suite profile
and its exact SRBE frames, then generate cross-provider positive/negative
vectors before returning any suite-id assignment to the owners.
