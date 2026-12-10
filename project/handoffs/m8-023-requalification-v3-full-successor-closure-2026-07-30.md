# M8-023 requalification-v3 full-successor closure

Date: 2026-07-30

Status: `OWNER_ACCEPTED`

## Owner decision

The project owner explicitly accepted the exact canonical M8-022
application-suite requalification-v3 owner-evidence digest:

`511fd44e5e5df0dda2a9d1881967ab634bfaf7e1aed18e355ef95740c2c6ef06934a1f3eff232521d2d5b74dd158d3f3`

The accepted bytes remain:

- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/owner_evidence_input/OWNER_REQUALIFICATION_EVIDENCE_INPUT.json`
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/owner_evidence_input/OWNER_REQUALIFICATION_EVIDENCE_INPUT.sha384`

Output-only commit:

`990462374f051d9993f0fcf971936889b5881c89`

Combiner source-only activation commit:

`25da8e31489cd8705b34077e525f21bd25df787a`

Exact final evidence baseline:

`1918be436686e826662eb1b6b654b9da933777cd`

The manifest intentionally retains `PENDING_OWNER_ACCEPTANCE`. Acceptance is a
separate owner decision over its exact domain-separated digest; rewriting the
manifest after acceptance would create different bytes and a different digest.

## Exact ordered roots

1. `rust_package`
   `2074dc42da357c498993618cf01af509355ae190831820af89f04d95e8ddf43aaea338a011add902f6550c177529405e`
2. `circl_checked_subset`
   `37fe0f82a1a8614e29235b42f1691c10edbc1323c6e782a219b2ba488678fe63d143dcba5f8fdff8112085958f27e8b4`
3. `rust_provenance`
   `b6d6c594b020e6632111b849727d0b87fb240cbf6a58c2fb9b901b88dff797a47bc3eda00e9d281717179ef16d4a8245`
4. `macos_live`
   `3aeb26b2d6f69b1138413b451e8a14293f41e8da37deaccbeba06b1e22f6e1735382c1663348bf176d73e9c948418426`
5. `android_live`
   `a77e0e88835868752bb88e6da1a35b7c890906d7898826e50f1200c3d6a532f0587139f49f67db0bb93f4164ee0a0292`
6. `windows_live`
   `f92d62517d18c88eb7e253a0fed80679366c210c75d3159d85e53ecdf46c5c5faaa726419b73c0d551c7fea618c4c5f6`

Retained root checkpoints:

- package root introduced at `b3f1c2c0fd9efab653486d038ffc8b8f41c70b18`;
- CIRCL and Rust provenance evidence at
  `8bdd4740ba7a014ae718a356ba0016962cc6d42c`;
- macOS evidence at `79dd72471caa200110bb389aadd6feaa6aaf7718`;
- Android evidence at `70164286c726a526d27ce1abd35be4f11691ee4c`;
- Windows evidence at `1918be436686e826662eb1b6b654b9da933777cd`.

## Review and validation closure

- The typed package covers the exact historical 179-row prefix plus only the
  two approved registry-local rows, fourteen authenticated families, 29
  positive instances, 37 proof slots, and 28 HPKE instances.
- Independent parser/crypto review, retained CIRCL and Rust provenance review,
  macOS/arm64, Android/arm64, and Windows/x64 reviews all returned `SHIP`.
- The Windows promotion ladder closed with the targeted diagnostic, two
  consecutive exact-commit writer-race passes, one environment-corrected full
  acceptance pass, canonical record, read-only verify, and independent
  retained-evidence review.
- The first combiner postimplementation review returned `REVISE` for mutable
  snapshot separation, output-slot prevalidation, and historical-file-hash
  validation. All findings were repaired. The final source review and the
  independent generated-byte/full-successor review returned `SHIP`.
- The expanded combiner self-test passes 46 cases. Postcommit preflight and
  read-only verification pass at output commit `9904623`.
- No critical, high, medium, or low full-successor finding remains pending or
  rejected.

## Accepted scope and nonclaims

This decision accepts only the exact v3 canonical evidence bundle above as the
successor authority for continuing M8-023 Crypto Wave 2.

It does not:

- rewrite either historical qualification tree, owner input, receipt, or
  previously accepted digest;
- enable any development suite in an ordinary or release runtime;
- promote the development suite to a stable or production assignment;
- claim production readiness or complete protocol-state-machine execution;
- claim an audited provider, authenticated/hermetic build attestation, or
  cross-host reproducibility;
- establish checked Windows source-to-Git-commit causality beyond the retained
  Windows lane's explicit nonclaim;
- approve separate transport qualification for the two receiver-readiness
  positives or expand the exact 22-carrier census.

Ordinary-runtime disposition remains `REJECT`. The optional
receiver-readiness carrier expansion remains a separate unapproved contract
decision.

## Result

The append-only v3 successor-evidence gate is closed. Crypto Wave 2 may resume
against only this exact accepted bundle and the existing reviewed Wave 1
foundation.

M8-023 itself remains `in-progress`: runtime conformance, opaque Dart
round-trips, platform build/test gates, default-path non-regression, and final
protocol/security review still remain.

Exact next step: run a fresh read-only Crypto Wave 2 contract/seam mapping over
the accepted v3 package and `native/v2_dev_application_suite/`, reconcile the
typed implementation slices, and then assign the first bounded implementation
worker. Do not import qualification fixtures into the runtime or enable any
ordinary/release path.
