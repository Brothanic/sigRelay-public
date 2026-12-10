# Decisions and standing rules

This page summarizes the public engineering rules and decisions. The original
approval and operating records are held in private development history.
The [v2 specification](../spec/v2.md) and [security and privacy invariants](invariants.md)
govern product requirements. The [engineering process](process/README.md) explains
review, test evidence and acceptance.

## Standing rules

- The owner sets product scope, decides privacy and security guarantees,
  signs specifications and authorizes public releases. An amendment that only
  records owner decisions counts as signed after the required review.
- Agents work within an assigned charter. The manager owns integration, and
  independent reviewers assess the exact candidate. Protocol, cryptography and
  other review-required changes need cross-family approval. The merge gate
  verifies the approval and checks the exact tree before advancing main.
- Use synthetic accounts for validation. Bind development listeners to loopback
  on ephemeral ports and close them after the run. Scope test evidence to the
  hardware, software, fixture and property actually exercised.
- Keep secrets out of source, logs, assertions and visible test output. Use
  redacted secret scans for staged and outgoing changes. Use the reviewed
  bounded formatter gate for Rust and keep generated outputs outside Git.
- Keep implementation status, acceptance scope and pending work in the task
  record. Preserve released vectors and signed records byte for byte. Publish
  third-party licences and notices with any distributed source or components.

## Decision log

- 2026-11-13 · Carry approval across a clean rebase only when scripts/merge verifies identical ordered verbatim patch ids, identical raw file deltas and disjoint base movement, recording both commits and checks; candidate gates remain required.
- 2026-11-08 · OD-1(a): manager merges to main through scripts/merge after gates pass.
- 2026-11-08 · OD-2(a): protocol/crypto changes need cross-family review and owner spec sign-off.
- 2026-11-09 · C08 may move exactly 26 v1 size-baseline entries unchanged to legacy/v1 paths, then C09.
- 2026-11-09 · Remove 23 frozen modules, obsolete provenance/ABI/materializer machinery and the quickstart experiment.
- 2026-11-09 · Pin formatter debt for the two giant frozen files until C07, expiry at most 30 days.
- 2026-11-09 · Extend formatter debt to five more files: three frozen until C07, bundle5_provider/leaf_codec until split.
- 2026-11-10 · Delete the v1 stack (bridge, Flutter app, shared_core, SpacetimeDB adapter, backend, run scripts) instead of moving it to legacy/v1; supersedes the 26-key baseline move.
- 2026-11-10 · Stop the C01 old-suite relocation run.
- 2026-11-10 · Publishing requires the licences and notices of every third-party library we ship.
- 2026-11-10 · Sign spec/v2.md (v2_dev_2, prototype + S0/S1) from spec/v2-summary.md at c7b33cb; spec SHA-384 5994cfdb2db3c153852a48830300e8a3eb128a69b580709a54d0fc29e323b13916a04963f5a8a3eb3e6a2fd65930c0d2, summary SHA-384 fdebe275844d055efed5b17f1a2c551644de896c78e791673b8488751193c17a79b1bc663550e44ea36b5d63eba78157; Appendix B values assigned for development only (OQ-1).
- 2026-11-10 · OQ-2..OQ-8 answered as recorded in spec §21 (daily-key design accepted; product text describes built features, never "secure"; production relays record only what operation needs; identifier/invitation model; optional names and per-identifier profiles; 24 h send deadline with manual resend).
- 2026-11-10 · Before production: several identifiers per account, email/phone identifiers, relay-supplied keys with later code comparison, no existence oracle, separate new-invitation and retire-identifier actions, user-chosen invitation lifetime, optional profile per identifier (spec G-10).
- 2026-11-10 · Review rounds are a progress sanity check (process §6.4 rewritten; cap five rounds per unit).
- 2026-11-12 · Standing rule: a spec amendment that only records decisions the owner already made, and that passed its review, counts as signed; no separate signature step.
- 2026-11-12 · Spec amendment A4 signed under the standing rule (owner decisions of 2026-11-12 on relay retention: L semantics, R_res 1 hour, full-disk encryption, disclosed media residual, prototype host exemption; one neutral invitation failure text; 10-minute client clock tolerance with the clock hint beyond it; plus manager clarifications of FetchCore from_seq/wait_ms, provisioning_identity_id vs DeviceRef via I2 and Appendix B 0x8600, all independently reviewed). spec SHA-384 9dc6487cee7653f7f2aa4245587a6a0fe36793b43a0284fa5185fc539927d435a3ae76f2a346bc86ee5a1e03cc5fca1a, summary SHA-384 0ef55227f0de53fe279e94035aabef76e12e97f60e02dea3fa872b46e27687160b4f07a3cc9774b98c50a3a1bdc387ed.
- 2026-11-11 · Sign spec amendment A3 at 1cde3cf (A.12a ProvisioningIdentityBindingCore 0x8138 for the generation-1 key binding; identity_binding_revision equals the key generation; V2-RELAY-022 outer status vs per-envelope results; V2-RELAY-036 CAPABILITY_FETCH). Owner decision with the signature: an invitation ends on new invitation, identifier retirement or account delete/reset, and then answers like an expired or never-assigned one for fetch and for later request envelopes (V2-REQ-005 exception, inner REJECTED before replay lookup); requests admitted before the end stay pending; blocking a contact or chat, request-disabled, disabled and unavailable keep sinking. Signed on the 97d3e73 content plus that decision; 4bb42c5 and 1cde3cf (independent reviewer A3-OD-01/02 wording) implement it. spec SHA-384 6cb231745249638e9d1f927470a7ebd5e6fe0422f81b6e12748034646e2e1429eac54681bd0ae11f6042539b134e2d4f, summary SHA-384 a321ac3cedd30b6bea2c5a00fdfcd5adbbdfea445fecea073b725bd13b2e9bce0c5d94a558361849a8a30538a1c31ccc.
- 2026-11-12 · Relay retention: "deleted" means logical removal, no copy or superseded value left in any file the relay or its storage engine manages, within a residual R_res of 1 hour after the lifetime ends; relay hosts use full-disk encryption; the media residual is disclosed, not claimed erased (no media erasure, M). Drafted as spec amendment A4 (V2-META-040..043, G-11); A4 (which also carries manager clarifications) is not normative until independent review, owner sign-off and merge, and R_res = 1 hour is an accepted allowance not yet qualified by an engine test.
- 2026-11-12 · For A4 (draft): every unusable invitation link (relay miss, damaged, failed integrity/structure/key check, expired) shows one neutral text, "Invitation not found. It may have expired. Ask the person who shared it to send you a new one."; the client keeps its own expiry check with a 10-minute clock tolerance after the integrity, structure and key checks, the relay keeps the exact expiry, and only a valid capability expired beyond the tolerance adds "If your phone's date and time are wrong, correct them and try again." (V2-REQ-002, V2-RELAY-036; client code and boundary tests follow before it is relied on). The local prototype relay host holding only development (test) accounts is exempt from full-disk encryption and no-snapshot (V2-META-041) until any real user account or non-local deployment; G-11 still gates the latter.
- 2026-11-10 · Sign spec amendment A2 at fedbdb4 (UploadCore.release_at presence; A.21 sums 5,482/12,141; bare A.18 content embedding; container/fetch measurement; SRV2SECR aggregate retired, roles kept, V2_DEV_1 dev state reset not migrated, §20 supersession of Bundle 6B/7 SRV2SECR clauses and the M8-023 task line); spec SHA-384 4c7177c5716a105164868327f519685d6c1ed932334bb1c718425c62a5cb532063003043975b94e1c5f7dff1903790ff.
- 2026-11-10 · Sign spec amendment A1 (V2-CRATE-003: relays may use public-data SHA-384, relay-assigned signature verification, OS randomness and HPKE Base sealing with a device's public share key solely for LOGIN_SHARE; never client secret keys, protocol secrets or store) at 198142e; spec SHA-384 4bd4c43f8e6df7efa46330583ccf95fc4dde1c0f37ad9d9964206dc6fe0cb6097e5da0ebb1d775552a622a815b4b745f.
- 2026-11-12 · SpacetimeDB 2.12.0 is ineligible as pinned (no supported retention; commit log and connection-credential history persist); its adapter (U5) and device matrix are omitted; PostgreSQL is the only candidate; recheck at each milestone.
- 2026-11-21 · Sign spec amendment A6 (G-3 gap notice kept for MD; G-12 history sync/backup/recovery section after MD; G-5 no change may leave no management device, V2-DEV-025; G-1 disposable local MD trial relay; G-8 I3 horizons and lifetime ends V2-META-060 + §15.1a, DeviceSet lifetimes with T-9; G-6 direct TLS only V2-RELAY-012; G-7 uniform login answer V2-RELAY-013 with decoy seal V2-CRY-014, challenge-to-generation binding V2-RELAY-014 and the A.14a challenge without the share-key selector at schema 0x8001; OQ-A a and c-h: V2-SCHED-028, V2-RELAY-038, V2-SINK-008, V2-LC-002/007, V2-VER-008, V2-KDF-003 + A.14 order, A.11/A.12/A.23 content digests; OQ-A b (checkpoint coverage) deferred to amendment A6b); spec SHA-384 ff5eae15c2a07f47049d6bb8ff888eeed624692d02a2863003fe2594510968af06112b09e74dd02fa564d47776e4a9e1, summary SHA-384 1de285a7022905e12e294080381d5cfbc5853f62b5a6a0f765ab3c88fa5813980329900b489aa2cfb154788181b2de10.
- 2026-11-21 · Sign spec amendment A6b (OQ-A item b, checkpoint coverage, from the TLA+-checked rule set CV-1..CV-9: V2-RECV-028 coverage position, -029 page validation, -042 intake, -043 durability order, -044 subscriptions, -045 processing order with the disclosed fetch-only limit, -046 signing batches, -047 meaning of a final gap; V2-RELAY-039 page selection and completeness with the unresolved-admission and backlog duties; V2-RECV-020 cadence on batches; A.11 gap-free range); spec SHA-384 82643d321a9d1e6e3c9018f556a04c5a63760deaa0e2650294ec37aa98c85e9810ebe59b835a45f11bb699d53cc3f3f4, summary SHA-384 83894ea0a1ded6921a3b6c28293e0d5e60a02ae72f381793734cfba13c0a3576c24aefcc3034d15a0c6e99fbe38ef344.
- 2026-11-24 · Relay rate ceilings and refusal layers for V2-META-012: established route 120 per 60 s and 3,000 per 3,600 s; login 6 per 60 s per presented DeviceRef, charged before any lookup; request phase 20/100 as signed; no fairness amendment for shared capacity. Route refusals are inner TRY_LATER inside OK (V2-RELAY-022); the login refusal is outer TRY_LATER with no entries, recorded as a clarification of the LOGIN_CHALLENGE Authorization column. The ceilings are service policy and stay off the wire.
- 2026-11-25 · Record the owner’s retention decision in spec amendment A7 (immediate revocation and end of the active I2 binding, I11 witness-only retention for the remaining devices until consumption or the covered-message deadline, and normal residual cleanup under V2-META-040). Manager clarifications (2026-11-25) cover I2 deletion of superseded certificates, durable consumption by all entitled devices, early deletion when no eligible witness or live covered message remains, and minimum association and cutoff data. Behaviour-preserving errata cover SA-SOL-02 (A.13 padding inside the sealed plaintext), SA-SOL-07 (V2-REQ-005 exception list), SA-SOL-19 (named field widths), the schema correction (V2-VER-004 schema wording), and the empty-fetch correction (V2-RECV-042 empty FETCH). Spec SHA-384 f98072c20156ab93a3d82f5787d8b32992b93b4643efe78c8b87bd3b0c473069ecfdfb594f605852ac665b185498efc2, summary SHA-384 0faa0b04cbc1628dbd89576bf59c4e467963e598c8545ad00e2a8eb0af51f3a7c4ffa53d613ebe975a79cf722663a7e6.
- 2026-11-25 · Sign spec amendment A7 under the standing rule (the owner’s retention decision) (immediate revocation and end of the active I2 binding, I11 witness-only retention for the remaining devices until consumption or the covered-message deadline, and normal residual cleanup under V2-META-040). Manager clarifications (2026-11-25) cover I2 deletion of superseded certificates, durable consumption by all entitled devices, early deletion when no eligible witness or live covered message remains, and minimum association and cutoff data. Behaviour-preserving errata cover SA-SOL-02 (A.13 padding inside the sealed plaintext), SA-SOL-07 (V2-REQ-005 exception list), SA-SOL-19 (named field widths), the schema correction (V2-VER-004 schema wording), and the empty-fetch correction (V2-RECV-042 empty FETCH). Final spec SHA-384 82a08a76bffec0cc8b784be4f114ca3d0736648d9915116aa6a56aca263861e115ea7b5707946a301999e6219dd71e86, summary SHA-384 a921b9435351ae66e6135a6c506eee52db792609befd1265cd99652721abeb5377497eaff8d085ed5bc0a678419face2.
- 2026-11-26 · Sign spec amendment A8 (account-private rotation witness retrieval, durable acknowledgement, unchanged A7 cutoffs and uniform login; development-only assignments `0x9116`, `0x8139`, `0x813A`; `V2-RELAY-040`, `V2-META-062`, `V2-RECV-048`, `V2-WIRE-027` and `V2-DEV-011`). Cross-family review round 3 ready for signature; applied R3-01 (read `r_cert` inside the rotation commit). Spec SHA-384 b4209c308ea6ce6737a3cc8be9e7d361232ece6fdb7eb7dafcd81449bd4bee23fbc772ead991d083a67f87f4c93d15d2, summary SHA-384 063caf3099bd73b32727df8c3dae484ca70a2ebfb4edd6b3f652b26fa5f208f43a567e5edc0292c35c33b7c2e9ef98df.
- 2026-11-26 · Sign spec amendment A9 (RECV-STALL, `V2-RECV-049`–`051`). Durable fetch progress may pass a definitively refused message, with bounded re-checks and late-arrival presentation. Supersedes the A6b fetch-only limit. The owner prioritized the follow-up for resuming a conversation paused by full quarantine. Spec SHA-384 cd22210e6d34e92b90646a7327a98e608a022ad8e1eddd21f3b74302581fb384a0ed73e7571c6d3adc19868097134d63, summary SHA-384 0eec3add98ea4af8e4ec62689ef8896bd99c3589f4239c179fd7c0e14aedebbf8bbc02d97b670859500eb0e9787a8dfd.
- 2026-11-26 · Sign spec amendment A10 (QUARANTINE-RESUME, `V2-RECV-052`–`054`) with the first-message update prompt. Receiving continues under relay-dependent quarantine pressure. A full newer-format tier holds the conversation until space opens or the user confirms clear after seeing the exact count and separate recovery warning. Notice folding prioritizes compacting bursts while retaining isolated positions within the limits. Spec SHA-384 c27fe4d7cddd7a8bcab62947b11f671465f150b0a0042f76aa871523bcf4b1ad5cf337fda201a2f02b18268653ac59c0, summary SHA-384 9ef892bad22752adffa7e1bf589419892ef25745c5f56d8d611fc2c8098050e4819e1b816b07726344932692e4a5dbe4.
- 2026-11-29 · Sign spec amendment A11 (pre-release format reset) under the standing rule of 2026-11-12 upon cross-family approval. Assign new versions to incompatible formats, refuse unsupported state and require explicit Reset before fresh initialization. Preserve authenticated unsupported-content recovery on compatible updates. Spec SHA-384 71efddcf363e2f8f1b46323f2985938153a5181f652a3b7f9e9a1139c5728d8a9c8f9a5c3a58a7549793c78260c65acc, summary SHA-384 0a25bb4b2175dc480a86639e54a8d73dfbdf61bb6c3bb5571517dd9fd7b16841463ebd6783002ee63d658e88b4d31e44.
- 2026-11-30 · Sign spec amendment A12 (spec audit errata) under the standing rule of 2026-11-12 upon cross-family approval. Apply 34 errata, including the relay rate ceilings and refusal layers (A12-13, 2026-11-24) and SpacetimeDB eligibility (A12-14, 2026-11-12). Apply the owner's Q1 decision: the first daily key change is the first scheduled time after chat open, always within 24 hours. Record the owner's 2026-11-30 Q2 (SCH-03: pause) and Q3 (DEV-06: allow removal with a log-in-again deadline) decisions in §21D; their rules follow in a later amendment. Spec SHA-384 1c7b050c7eb698ed783364f2ebfcda17e5a445ea696efa65d5e45b8ee2052a1966013567451b153ce3945aea2518fe5a, summary SHA-384 aeda2053f308872165c8c5c9515bfe4eeb81196840306648176c4ca7bde46224f737b39256a0f66304e0e2b849248698.
- 2026-11-30 · Sign spec amendment A13a (REC-04, REC-05, REC-08) under the standing rule of 2026-11-12 upon cross-family approval. Specify established empty fetches, protected enrollment retirement, and the enrollment floor and first readable key. Spec SHA-384 35f67ce85ab33b8a1b4120013e781812863dcaf0f11d0d690776035a0924e7e72afdb021ce683bcf4ad2fdd013c1e9a3, summary SHA-384 aeda2053f308872165c8c5c9515bfe4eeb81196840306648176c4ca7bde46224f737b39256a0f66304e0e2b849248698.
- 2026-11-30 · Sign spec amendment A13b (remaining audit decisions) under the standing rule of 2026-11-12 upon cross-family approval. SCH-03 pauses new admissions at exhaustion and defaults to automatic restart upon return. DEV-06 (V2-DEV-026) allows immediate last-full-device removal, shows the actual deadline, and requires automatic fresh first contact authorized inside each established chat after control loss, with qualification before MD and required CONTROL-RECOVERY design. REC-06 uses the future-only "Add this device again" prompt. VER-10 requires the G-13 sibling-proof test for multi-device readiness. G-10(h) requires presence-independent identifier lookups. DEV-05 uses Option A with zero appends on mixed-target refusal and conformance covering both commit orders. Spec SHA-384 c6940c7ac3c786cd50913bd4d539c29c0f92e57c8ffa8fa9350e2c8f3e69992fbe079e5dfe6e967af07e85f8ab135d4e, summary SHA-384 9774daa8897b5b0fd5a51fa897fb2875da646784b6fd675c163da50f096e5035c198db8f59fc5d8945d3296217910aac.
- 2026-12-03 · Approve the unsigned correction notice above the A13b summary, the interim last-device notice and the explanations of the privacy rules. The signed summary begins after the divider and retains its recorded SHA-384.
- 2026-12-03 · Correct the app caption for expired pending sends from "Not delivered" to "Delivery unconfirmed. Retries stopped. Your message may still arrive. Sending again may create a duplicate.".

## Transition requirements

The cleanup removed the v1 stack, retired its obsolete tooling and preserved
historical provenance. The owner-signed [v2 specification](../spec/v2.md) governs
prototype and S0/S1 work. The [authority index](knowledge-base.md) describes the
scope of earlier contracts. Core or source-level acceptance leaves storage,
integration, platform and shipping gates open.

## 2026-11-10 — Development-only profile environments (manager technical decision)

Under the owner’s OQ-1 delegation,
the manager retains U1's development-only profile literals: V2_DEV_2 environment
`sigrelay-dev-2-main-------------` and namespace `sigrelay-local-v2-dev-2`;
V2_DEV_2_PROTO environment `sigrelay-dev-2-proto------------` and namespace
`sigrelay-local-v2-dev-2-proto`. They are disposable local development bindings,
not registry assignments, production deployment identities or runtime selection.
Every U2 decoder checks the host boundary and any encoded tuple/environment against
them. Changing deployments requires a reviewed build/configuration decision.
The basis is OQ-1 in the owner-signed specification.

## 2026-11-12 — U10 device test boundary (owner)

The owner approved a single Android device for an isolated test app with
synthetic accounts and debugging limited to validation sessions.

## 2026-11-13 — Reduced U10 first device baseline (owner)

Decision: first run existing first-session checklist items 1–7 on the approved Galaxy S23 Ultra test device, then
foreground phone-to-Mac PostgreSQL delivery over USB adb reverse to a loopback-
only Mac relay; record delivery time and resource use as a baseline, with no
pass/fail decision rule. Second Android, Windows, shaping, background work and
backend comparison/its decision rule are deferred. Why: SpacetimeDB was ruled
out, leaving one stack; establish the smallest real-device baseline first.
The owner approved this boundary on November 13, 2026. Network integration was
still a prerequisite at that checkpoint.
