# Local configuration

Set these values in the shell that launches the tool. Keep workstation values in
your shell session or a local configuration file outside the repository.

| Variable | Where it is used |
|---|---|
| `SIGRELAY_DEVICE_SERIAL` | Android device serial from `adb devices`. The USB session runners under `tools/u10-session/` read it when `--serial` is omitted. Examples that call ADB pass it explicitly. |
| `SIGRELAY_RELAY_HOST` | Hostname or IP reachable by the client in historical v1 validation examples. Those launchers lived in v1 and took a complete URI through `SIGRELAY_SPACETIMEDB_URI`. For example, set `SIGRELAY_SPACETIMEDB_URI="http://${SIGRELAY_RELAY_HOST}:3000"` using the host and port for that client. Current v2 USB sessions configure their own local TLS endpoint. |
| `SIGRELAY_HEAVY_SLOT` | Path to the approved slot-pool executable. Pass it as `--heavy-slot "$SIGRELAY_HEAVY_SLOT"` for the managed USB network session. |
| `SIGRELAY_EVIDENCE_STORE` | Existing absolute directory outside the checkout for `scripts/merge` evidence. Main and dev require this directory to resolve to the store pinned in `gates/evidence-store.txt`. Alternate merge targets may select a separate store. |
| `SIGRELAY_STATS_PUBLISH_DIR` | Explicit local output directory for `scripts/publish-stats.sh`, for example `"$HOME/sigrelay-stats"`. |
| `SIGRELAY_EVIDENCE_DIR` | Existing local directory for the historical validation examples, for example `"$HOME/sigrelay-test-evidence"`. Use synthetic test accounts for captures. |
| `SIGRELAY_INSPECTOR_CLIENT` | Optional path to a compatible local inspector client for the historical v1 tool-list example. |
| `SIGRELAY_REPO_ROOT` | Path to the authorized checkout when reading historical command examples. Modern repository tools resolve their own checkout. |

Historical records use `*.example.invalid` for redacted hosts and
`<device-serial>` for redacted device output. Substitute values for your own
environment before adapting an example. The v1 records describe past tests.
