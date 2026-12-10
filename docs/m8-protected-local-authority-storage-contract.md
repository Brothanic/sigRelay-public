# M8 Protected Local Authority Storage Contract

This document is the normative M8-003 contract for protecting local
account-authority, protocol, contact, and readable-history state.

M8-002 defines which backend grant may act. This contract defines where the
local secrets and account-bound data live, how they are protected, and what
Reset local account must wipe before M8-004 may implement the grant foundation.

The first downstream sequence remains single-device and unrecoverable.

## Goals

- Classify current and near-term local stores by authority/privacy risk.
- Define the product-grade protected-storage target for:
  - account-authority private signing material;
  - grant/key ids and counters;
  - pending signed mutation envelopes and result-read retry state;
  - protocol identity/session state;
  - request-inbox private keys;
  - readable history;
  - contacts and local labels;
  - local audit/diagnostic records;
  - temporary, corrupt, quarantine, and migration leftovers.
- Define Reset local account wipe semantics.
- Define platform validation gates for Android and Windows.
- Preserve the M7/M8 privacy story: readable history and secrets are
  device-local, but durable local plaintext is only a development stepping
  stone, not the product-grade end state.

## Non-Goals

This contract does not define or authorize:

- account recovery;
- backup/restore of account authority;
- second-device sync or retained-message fanout;
- production controller grants;
- backend account deletion;
- backend revocation API;
- server-readable local state;
- cloud backup of private grant, protocol, request-inbox, contact, or readable
  history state;
- implementation of encrypted storage, PIN unlock, biometric unlock, DPAPI,
  Android Keystore, or migration code.

## Current Runtime Inventory

The current Flutter runtime uses app-support file stores as a stepping stone.
These stores are account-bound unless explicitly classified otherwise.

```text
sigrelay/current_account/current-account.json
  accountId
  endpointId
  defaultContactAliasToken
  localProfileLabel
  locatorLookupValue
  account-control key id
  account-control private key bytes
  account-control public verifier bytes
  next counter
  pending regenerate signed envelope

sigrelay/protocol_state/*.json
  accountId
  endpointId
  public protocol identity key
  opaque protocol engine state

sigrelay/protocol_state/*.request-inbox.json
  request-inbox private key
  request-inbox public key
  target token
  seal key id

sigrelay/readable_history/*.json
  conversations
  participant identifiers
  server/client message ids
  sender identifiers
  plaintext message bodies
  delivery state

sigrelay/local_contacts/contacts.json
  local contact ids
  local nicknames
  contact aliases / address identifiers
  linked account refs
  relationship route ids
  conversation refs
  hidden/deleted/contact state
```

Current implementation notes:

- `path_provider.getApplicationSupportDirectory()` places these under platform
  application-support storage, which is appropriate for app support files that
  should not be exposed directly to the user, but it is not encryption by
  itself.
- Current JSON stores are plaintext development storage. They must not be
  described as protected local authority storage.
- Reset local account currently clears current-account files, contact store,
  readable-history store, and protocol-state store through account-bound store
  seams.
- Corrupt current-account/readable-history/contact files may be quarantined by
  renaming them next to the original file. Those quarantine files remain
  sensitive account-bound state.

## State Classification

### Class A: Authority Secrets

Compromise lets an attacker act as this account/device or decrypt inbound
account-bound material.

Includes:

- account-authority private signing key;
- M7 account-control private key until migrated;
- account-authority grant private key material;
- request-inbox private key;
- protocol engine private identity/session/ratchet/prekey state;
- any future local storage encryption root key or content-encryption key.

Requirements:

- Must be protected at rest before M8-004 can claim protected storage.
- Must never be written to normal logs, debug summaries, validation evidence,
  crash reports, or safe inspector output.
- Must be wiped by Reset local account.
- Must not be copied into Android Auto Backup, Android device-transfer rules,
  Windows roaming/profile backup, cloud sync, exported artifacts, or handoff
  folders.
- Must be unrecoverable after total device loss in the first downstream
  sequence.

### Class B: Authority Metadata And Replay State

Compromise does not necessarily grant signing/decryption power, but can expose
private account structure, aid replay/oracle attacks, or corrupt authority
sequencing.

Includes:

- `account_id`;
- `grant_id`;
- `key_id`;
- `endpoint_id`;
- default contact alias token;
- local profile label tied to the account;
- next local counter;
- pending signed mutation envelope;
- pending result-read retry envelope/state;
- client mutation ids;
- expected alias preconditions;
- local owner-authority audit records.

Requirements:

- Must be stored inside the same protected account-bound storage boundary as
  Class A, or inside a separately justified protected metadata store.
- Pending signed envelopes are sensitive. A pending envelope may authorize or
  recover owner-visible state and must be treated as account-authority state,
  not as a harmless retry cache.
- Counter/retry state must be serialized with local mutation save paths so Reset
  local account or account replacement cannot be resurrected by stale in-flight
  writes.
- Must be wiped by Reset local account.
- Must not be exposed through safe debug summaries, inspector summaries, or
  public/client-readable backend tables.

### Class C: Local Private User Data

Compromise does not directly grant account authority, but reveals private
communications, social graph, or user labels.

Includes:

- readable plaintext message history;
- conversation references and local delivery state;
- local contacts;
- contact aliases and imported share payloads;
- local nicknames/device labels/profile labels;
- request-shell state and visible first-contact state;
- local block/hide/delete state;
- local diagnostics containing message/contact/account context.

Requirements:

- Must be protected at rest before product-grade local privacy claims.
- Must be wiped by Reset local account.
- Must not be uploaded to the backend as readable state.
- Must not be exported by debug integration except through bounded, redacted,
  deliberately approved summaries.
- Must not be restored after Reset local account unless a future explicit
  recovery/backup contract defines that behavior. No such contract exists in
  the first downstream sequence.

### Class D: Public Or Reconstructable Local Data

Data that is already public or reconstructable without weakening privacy.

Includes:

- app version/build metadata;
- selected dev/staging environment, if explicitly classified as non-account;
- theme or purely visual preferences;
- debug flags that contain no account, key, contact, route, message, endpoint,
  alias lifecycle, or controller secrets.

Requirements:

- May survive Reset local account only when explicitly classified.
- Must not contain account-bound identifiers or labels.
- Must not become a covert place to store authority or social graph state.

## Protection Target

The protected-storage implementation must provide an app-owned encrypted local
store for Class A, B, and C data.

Minimum target:

- Encrypt account-bound local stores at rest with authenticated encryption.
- Keep encryption keys separate from encrypted payload files.
- Bind protected data to the local OS user/device where the platform supports
  it.
- Fail closed when protected data cannot be decrypted, authenticated, or
  migrated.
- Treat plaintext temp files and partially written files as sensitive until
  securely replaced or wiped.
- Provide a single account-bound wipe operation that covers active files,
  pending temp files, corrupt/quarantine files, migration backups, and local
  audit records.

This contract intentionally does not mandate one exact library. The downstream
implementation must choose a platform-appropriate design and document the
choice against official platform/library docs.

## Android Requirements

Android implementation must use official platform-backed primitives for the
local protection boundary.

Required stance:

- Use Android Keystore or an officially supported platform key boundary for
  non-exportable local key material or key-wrapping.
- Do not use deprecated Jetpack `security-crypto` APIs as the long-term
  protected-storage foundation.
- If using app files under `getFilesDir()` / Flutter application support, treat
  that as file placement only, not protection.
- Explicitly configure backup/data-extraction rules so Class A, B, and C state
  is not included in cloud backup, device-to-device transfer, or
  cross-platform-transfer unless a future recovery/backup contract explicitly
  approves it.
- The app manifest/build must not rely on platform defaults for backup behavior.
  If `allowBackup`, `fullBackupContent`, or `dataExtractionRules` are absent or
  ambiguous, implementation cannot claim the Android gate complete.
- Validate behavior on Android with backup rules for both Android 11-and-lower
  and Android 12-and-higher target behavior where relevant.
- Document whether user authentication is required to unlock stored state, what
  happens if device credentials or biometric enrollment change, and whether the
  app chooses a time-window unlock cache.
- If hardware-backed/StrongBox protection is requested, the implementation must
  handle unsupported devices gracefully and document fallback behavior. StrongBox
  is not required for the first implementation claim unless explicitly chosen.

## Windows Requirements

Windows implementation must bind protected local state to the intended Windows
user/device boundary.

Required stance:

- Use Windows DPAPI or a documented equivalent OS-backed protection primitive
  for wrapping local storage keys or protecting Class A material.
- Prefer same-user/same-machine protection for the first sequence.
- Do not use machine-wide protection for account-authority secrets unless a
  reviewed reason exists; machine-wide protection can broaden decryption to
  other users on the same computer.
- Do not place protected state in synced folders, project folders, temporary
  validation folders, Google Drive, Syncthing shares, loose exports, or
  inspector artifact directories.
- Do not use Windows roaming app-data locations for Class A, B, or C state.
  First-sequence protected storage must be local to the OS user/device boundary,
  not a sync or portability mechanism by accident.
- Document how Windows uninstall, app data deletion, and Reset local account
  affect protected files and OS-protected keys.

## Unlock, Lock, And Cache Semantics

M8-003 does not require a user-facing PIN/biometric prompt in the first
implementation, but the implementation must define its posture explicitly.

Acceptable first sequence:

- OS-user/device-bound protected storage unlocks when the app process runs under
  the same authorized local OS user.
- The app may cache decrypted state in memory only for the current process and
  only as needed for active messaging/account-authority operations.
- Decrypted memory caches must be cleared on Reset local account and account
  replacement.
- Background/lock-screen behavior may remain platform-default, but must be
  documented honestly.

Deferred:

- app PIN;
- biometric unlock;
- per-operation user authentication;
- timed app lock;
- recovery phrase;
- recoverable encrypted backup.

If any of those are added later, they require their own contract because they
change the product's authority/recovery story.

## Reset Local Account

Reset local account is local-only. It must not call backend account deletion,
backend reset, grant revocation, alias regeneration, lost-device reporting, or
recovery status mutation.

Reset must wipe:

- active Class A, B, and C stores;
- pending mutation envelopes;
- pending result-read retry state;
- local counters/nonces;
- request-inbox keys;
- protocol identity/session/prekey state;
- readable history;
- local contacts;
- local account-bound profile/device labels;
- local audit/diagnostic records that contain account-bound data;
- temp files;
- interrupted write files;
- corrupt/quarantine files;
- migration backup files;
- deprecated plaintext stepping-stone stores.

Reset may preserve only explicitly classified Class D preferences.

Reset must be fail-fast:

- If any account-bound store refuses or fails to clear, the app must not claim a
  successful reset.
- The reset path must surface failure and leave the app in a conservative state:
  no fresh-install claim, no backend mutation, no alias regeneration, no
  revocation claim, and no silent continuation with partially wiped authority
  state.
- A later successful retry may finish the wipe.
- In-flight account-authority or protocol operations must not resurrect wiped
  local state after reset.

Reset does not guarantee that already delivered/readable plaintext has been
erased from OS-level backups, filesystem journals, snapshots, crash dumps,
swap/page files, or external screenshots. The product must not overclaim secure
forensic erasure.

## Total Device Loss

For the first downstream sequence, total device loss remains unrecoverable.

If the user loses the only device/local OS profile containing the protected
account-authority and protocol state:

- the old backend account may still exist;
- old aliases/routes may still receive generic custody/sink-shaped traffic;
- the user cannot mutate the old account;
- the user cannot decrypt old locally readable history unless it existed in an
  external user-made copy outside this contract;
- sigRelay does not provide recovery, restore, second-device access, or backend
  readable backup.

This is intentional. Recovery requires a future reviewed contract.

## Migration From Plaintext Stores

M8-004 may migrate current plaintext stepping-stone stores into protected local
storage only if the migration is explicit and testable.

Migration requirements:

- Detect old plaintext store versions.
- Import only recognized schema versions.
- Write protected replacement state before deleting old plaintext state.
- Delete old plaintext active files after protected write success.
- Delete old plaintext temp/corrupt/quarantine files that may contain Class A,
  B, or C material.
- Fail closed on unsupported future schema versions.
- Do not silently downgrade protected state back into plaintext.
- Do not write secrets into migration logs or validation evidence.
- Provide an idempotent retry path for interrupted migrations.

The app may temporarily support old plaintext stores only as a bounded migration
input. After migration support lands, tests must prove plaintext remnants do not
remain in the normal runtime directories after success.

## Corrupt, Quarantine, And Temporary Files

Corrupt/quarantine files are sensitive. They are not harmless evidence.

Requirements:

- Quarantined current-account, protocol, request-inbox, readable-history,
  contact, audit, or migration files remain account-bound and must be wiped by
  Reset local account.
- Protected-storage authentication failures must not produce plaintext copies
  for debugging.
- Temp files used for atomic writes must be protected the same way as final
  files, or kept in a protected directory and wiped on reset/migration failure.
- Debug builds may record that a corrupt file was found, but not its contents,
  identifiers, key ids, counters, signed envelopes, aliases, message bodies, or
  route state.

## Debug, Inspector, Logs, And Evidence

Debug integration and validation tooling must remain bounded.

Must not expose:

- private keys;
- encryption keys;
- request-inbox keys;
- protocol engine serialized state;
- account-authority grant ids or key ids;
- counters;
- signed envelopes;
- client mutation ids;
- contact aliases unless a specific sensitive export verb is explicitly armed;
- readable message bodies beyond already-approved bounded UI previews;
- raw account ids, endpoint ids, route ids, sink/real classification, or alias
  lifecycle distinctions.

Allowed:

- boolean presence/absence of current local account after a valid debug gate;
- bounded UI-equivalent summaries;
- redacted store health such as `protectedStorage: available|missing|locked`;
- counts only when they cannot classify hidden/private target state.

Any future storage diagnostics must pass the existing local agent tooling/mcp-app-inspector
rules: fixed verbs, release-disabled, token-gated, bounded outputs, no generic
file reads, and no hidden production controller authority.

## Revocation Interaction

Backend revocation, if later implemented, disables future authority. It does
not erase already cached local readable history, contacts, protocol state,
request-inbox keys, pending envelopes, logs, screenshots, or backups.

Therefore:

- local protected storage and local wipe remain necessary even with revocation;
- revocation must not be described as local erasure;
- local reset must not be described as backend revocation.

## Official Platform References Used

- Android Keystore system:
  <https://developer.android.com/privacy-and-security/keystore>
- Android cryptography / Jetpack security-crypto deprecation:
  <https://developer.android.com/privacy-and-security/cryptography>
- Android Auto Backup and data-extraction rules:
  <https://developer.android.com/identity/data/autobackup>
- Windows DPAPI `CryptProtectData`:
  <https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata>
- Flutter `path_provider.getApplicationSupportDirectory`:
  <https://pub.dev/documentation/path_provider/latest/path_provider/getApplicationSupportDirectory.html>

## Required Validation Gates

Downstream implementation must include gates for:

- storage inventory proving every Class A, B, and C current runtime store is
  protected or intentionally absent;
- no plaintext `current-account.json`, protocol-state JSON, request-inbox JSON,
  readable-history JSON, or contact JSON remains in normal runtime directories
  after successful migration;
- Reset local account clears active protected stores plus plaintext legacy
  stores, temp files, corrupt/quarantine files, migration backups, protocol
  state, request-inbox state, readable history, contacts, and local audit;
- reset failure is fail-fast and does not claim success;
- in-flight regenerate/protocol operations cannot resurrect account-bound state
  after reset;
- Android backup/data-extraction config excludes protected account-bound state
  for relevant target/API behavior;
- Android manifest/build review proves backup behavior is explicit rather than
  inherited from defaults;
- Android protected-key behavior is validated or documented on at least one real
  Android device;
- Windows DPAPI or equivalent protected-key behavior is validated or documented
  on Windows;
- Windows storage location review proves Class A, B, and C state is not roaming,
  synced, temp, project-local, or inspector-export-local;
- debug/release gates prove protected storage diagnostics do not expose secrets,
  identifiers, counters, signed envelopes, aliases, or readable history beyond
  approved bounded summaries;
- migration from plaintext development stores is idempotent and removes
  plaintext remnants after success;
- unsupported future protected-store schema fails closed;
- `git diff --check`, focused storage/reset tests, focused debug redaction
  tests, and relevant Flutter analyzer/tests pass before implementation is
  accepted.

## Downstream Handoff

M8-004 may implement only the existing-device account-authority grant foundation
after this protected-storage contract is satisfied or explicitly scoped into a
tracked implementation prerequisite.

If M8-004 chooses to implement the grant schema before full encrypted storage,
it must not claim protected storage complete and must not broaden authority
beyond the current device. That would be a temporary development state only,
not the M8 protected-storage claim.
