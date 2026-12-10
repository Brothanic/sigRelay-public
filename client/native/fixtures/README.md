# PROTO fixture workaround

Enable `--no-default-features --features proto-fixtures` for a disposable local
fixture. It generates independent client-local private keys and public I2-shaped
records, constructs an actual A.12 `DeviceRotationCertCore` and both hybrid proofs,
and verifies that certificate before deriving the share-key binding content digest.
The fixture alone statically accepts its locally generated predecessor key tuple.
It uses generation **2**. This is a **PROTO fixture workaround**, not the
generation-1 provisioning path; **no generation-1 login claim is made**.
`proto-fixtures` and the store's `test-memory` backend are release-excluded.

The generation-1 LOGIN_SHARE path rejects until a signed amendment assigns the
canonical `ProvisioningIdentityBinding` layout, object type/schema and digest rule.
No replacement SRBE assignment is invented here. These fixtures do not enroll an
account, provide account-authority mutation, implement the complete relay API,
qualify multi-device behavior or support real conversations.
