# Retained operation disposition (U0b / U2)

Base `a6ea7b7`. Each row is a reason-bearing allow attribute, not a warning count.
U0a deleted all three store sites. U0b resolves the five crypto sites with checked
slice access, fallible fixed-array conversion and reverse iterator comparisons.
Provider width, modulus/high-bit/low-order, entropy failure and one-shot tests
exercise those paths. Canonical scalar generation already rejects zero and wrap.
Wire sites below were replaced/deleted in U2. New checked borrowed cursors replace
the historical indexing helpers; no production deferral remains. U3 still owns
executable composition.

| Base location | Operation | Deferred lints | Disposition |
|---|---|---|---|
| `core/crypto/src/bundle5_provider.rs:206` | `validate_xwing_public_key` | indexing_slicing | checked U0b |
| `core/crypto/src/bundle5_provider.rs:222` | `validate_xwing_encapsulation` | indexing_slicing | checked U0b |
| `core/crypto/src/bundle5_provider.rs:257` | `is_canonical_x25519_u` | indexing_slicing | checked U0b |
| `core/crypto/src/private_os_random.rs:31` | `derive_provider_keypair` | expect_used, indexing_slicing | checked U0b |
| `core/crypto/src/strict_ed25519.rs:57` | `has_canonical_edwards_y` | indexing_slicing | checked U0b |
| `core/store/src/secret_state.rs:185` | `entry_count` | arithmetic_side_effects | deleted U0a |
| `core/store/src/secret_state.rs:203` | `encoded_len` | arithmetic_side_effects | deleted U0a |
| `core/store/src/secret_state.rs:443` | `validate_provider_bindings` | indexing_slicing | deleted U0a |
| `core/wire/src/leaf_codec.rs:374` | `copy_field` | arithmetic_side_effects | replaced/deleted U2 |
| `core/wire/src/leaf_codec.rs:384` | `take_field` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/leaf_codec.rs:396` | `read_u16` | indexing_slicing | replaced/deleted U2 |
| `core/wire/src/leaf_codec.rs:405` | `read_u64` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/authenticated_invitation_capability_core.rs:131` | `parse_exact` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/bootstrap_prelude_seed_core.rs:45` | `parse_exact` | indexing_slicing | replaced/deleted U2 |
| `core/wire/src/leaf_codec/bootstrap_reply_header_core.rs:133` | `parse_exact` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/bootstrap_reply_public_key_commitment_core.rs:91` | `parse_exact` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/chat_text_payload_commitment_core.rs:40` | `payload_byte_length` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/chat_text_payload_commitment_core.rs:52` | `payload_text` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/chat_text_payload_commitment_core.rs:60` | `encoded_len` | arithmetic_side_effects | replaced/deleted U2 |
| `core/wire/src/leaf_codec/chat_text_payload_commitment_core.rs:79` | `parse_exact` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/leaf_codec/hybrid_signing_public_key_material_bytes.rs:158` | `encoded_len` | arithmetic_side_effects | replaced/deleted U2 |
| `core/wire/src/leaf_codec/hybrid_signing_public_key_material_bytes.rs:188` | `parse_exact` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/leaf_codec/request_seal_target_core.rs:76` | `parse_exact` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/sealed_invitation_header_core.rs:117` | `parse_exact` | expect_used | replaced/deleted U2 |
| `core/wire/src/leaf_codec/v2_bootstrap_invitation_core.rs:169` | `parse_exact` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest.rs:151` | `put_u16` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest.rs:160` | `put_u32` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest.rs:169` | `read_u16` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest.rs:178` | `read_u32` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/authenticated_invitation_capability.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/authenticated_invitation_capability.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/authenticated_invitation_capability.rs:111` | `validate_authenticated_invitation_capability_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_instance.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_instance.rs:61` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_instance.rs:112` | `validate_bootstrap_instance_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_prelude.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_prelude.rs:61` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_prelude.rs:106` | `validate_bootstrap_prelude_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_prelude_seed.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_prelude_seed.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_prelude_seed.rs:111` | `validate_bootstrap_prelude_seed_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_reply_header.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_reply_header.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_reply_header.rs:111` | `validate_bootstrap_reply_header_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_reply_public_key_commitment.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_reply_public_key_commitment.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/bootstrap_reply_public_key_commitment.rs:111` | `validate_bootstrap_reply_public_key_commitment_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/chat_text_payload_commitment.rs:20` | `encoded_len` | arithmetic_side_effects | replaced/deleted U2 |
| `core/wire/src/object_digest/chat_text_payload_commitment.rs:28` | `encode` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/chat_text_payload_commitment.rs:78` | `parse_exact` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/chat_text_payload_commitment.rs:140` | `validate_chat_text_payload_commitment_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/contribution.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/contribution.rs:56` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/contribution.rs:107` | `validate_contribution_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/invitation_possession_proof_input.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/invitation_possession_proof_input.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/invitation_possession_proof_input.rs:117` | `validate_invitation_possession_proof_input_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/public_key_material_commitment.rs:24` | `encoded_len` | arithmetic_side_effects | replaced/deleted U2 |
| `core/wire/src/object_digest/public_key_material_commitment.rs:32` | `encode` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/public_key_material_commitment.rs:80` | `parse_exact` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/public_key_material_commitment.rs:137` | `validate_public_key_material_commitment_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/reply_attempt_binding.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/reply_attempt_binding.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/reply_attempt_binding.rs:111` | `validate_reply_attempt_binding_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/request_attempt_binding.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/request_attempt_binding.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/request_attempt_binding.rs:111` | `validate_request_attempt_binding_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/request_seal_target.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/request_seal_target.rs:61` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/request_seal_target.rs:106` | `validate_request_seal_target_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/responder_contribution_commitment_seed.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/responder_contribution_commitment_seed.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/responder_contribution_commitment_seed.rs:111` | `validate_responder_contribution_commitment_seed_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/sealed_invitation_header.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/sealed_invitation_header.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/sealed_invitation_header.rs:111` | `validate_sealed_invitation_header_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/v2_bootstrap_invitation.rs:19` | `encode` | expect_used | replaced/deleted U2 |
| `core/wire/src/object_digest/v2_bootstrap_invitation.rs:66` | `parse_exact` | expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/object_digest/v2_bootstrap_invitation.rs:112` | `validate_v2_bootstrap_invitation_prefix` | expect_used | replaced/deleted U2 |
| `core/wire/src/profile.rs:118` | `parse_exact` | indexing_slicing | replaced/deleted U2 |
| `core/wire/src/signature_tbs.rs:148` | `put_u16` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/srbe.rs:66` | `parse_structural_srbe_frame` | arithmetic_side_effects, expect_used, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/srbe.rs:188` | `read_u16` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |
| `core/wire/src/srbe.rs:197` | `read_u32` | arithmetic_side_effects, indexing_slicing | replaced/deleted U2 |

## Historical-codec inventory disposition (U1 N5)

| Base users | U2 disposition |
|---|---|
| `core/wire/src/profile.rs` ConstructionTuple and historical registries | Delete V2_DEV_1 construction and parsers; keep selected build boundary and exact transcript-role enum |
| `core/wire/src/leaf_codec.rs`, `leaf_codec/*.rs` | Delete old implementations; U2 `codec/` implements the stated message, session, operation and fixed-bootstrap subset with selected profile validation |
| `core/wire/src/object_digest.rs`, `object_digest/*.rs`, `signature_tbs.rs` | Delete historical encoders and context-specific TBS; U2 exposes exact validated digest frames, U3 owns signing/HPKE contexts |
| `core/wire/src/srbe.rs` | Delete the permissive historical structural parser (also deletes duplicated test allow, N4); use complete family validation |
| `core/wire/src/error.rs` | Delete `UnexpectedConstructionTuple` |
| `core/wire/src/digest_provider.rs` | Delete legacy crypto callback trait and V2_DEV_1 digest composition |
| `core/crypto/src/{object_digest.rs,object_digest/tests.rs,digest_provider.rs}` | Delete old profile-bound hashing wrappers with their codec callers; retain provider signing/entropy/strict-validation tests |
| `core/crypto/tests/{bootstrap_instance,bootstrap_prelude,bootstrap_reply_header,contribution,invitation_possession_proof_input,invitation_possession_proof_tbs,responder_contribution_commitment_seed,sealed_invitation_header,v2_bootstrap_invitation}.rs` | Delete historical format integration tests; `hybrid_signature_set.rs` stays as primitive structural coverage |
| `core/protocol/src/tests.rs` | Migrate constructor/parser agreement to the current bootstrap instance body; preserve role-selection order/equality coverage |
| `core/wire/src/test_fixtures.rs`, existing `test-vectors/` | Keep immutable public primitive fixtures needed by strict provider and history scanners; no old wire decoder accepts them |
| `core/{crypto,protocol,store,ffi}/Cargo.toml` | Forward exactly one profile and disable dependency defaults, including crypto's fixture-only dev edge; both workspace profiles compile |

This intentionally deletes unsupported historical wire paths, not the provider
algorithms or formal models. The new subset is listed in `codec/Kind`; unsupported
families reject. Full bootstrap negotiation, schedule codecs and protocol transitions
outside the fixed bootstrap fixtures remain U3/later work, not a runtime fallback.
