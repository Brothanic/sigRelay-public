# M6-012 — Add Windows dev protocol handler for contact links

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** project owner and the development manager
- **Branch:** task/m6-012-add-windows-dev-protocol-handler
- **Depends on:** M6-010
- **Unblocks:** Windows dogfood for clickable `sigrelay://contact` links without a full installer
- **Created:** 2026-05-19
- **Updated:** 2026-05-19

## Why This Task Exists
M6-010 made contact share links work on Android and documented Windows as unsupported. The project owner asked whether Windows needs a full installer/deinstaller for link handling. It does not for dogfood: a current-user registry registration plus an unregister script is enough for a small first slice.

The full installer/uninstaller should be deferred. This task adds a deliberately dev-safe Windows protocol handler path instead of pretending the debug build has production-grade packaging.

## Scope
- Add a Windows current-user registration script for `sigrelay://`:
  - writes only under `HKCU:\Software\Classes\sigrelay`;
  - points to a caller-supplied or default debug `flutter_app.exe` path;
  - validates that the executable exists unless explicitly forced.
- Add a matching unregister script that removes only the `sigrelay` current-user protocol key.
- Add cold-launch handling in the Flutter app:
  - Windows launches `flutter_app.exe "sigrelay://contact?..."`;
  - Dart entrypoint args detect the contact link and route through the existing M6-010 parser/review flow;
  - no account lookup or message send.
- Document this as dogfood/dev support only.
- Surface the register/unregister scripts as explicit mcp-app-inspector cockpit/MCP controls, gated by operator lease and configured paths.

## Out of Scope
- Full Windows installer/uninstaller.
- Admin/system-wide protocol registration.
- Single-instance forwarding to an already-running app.
- Browser-specific packaging or Microsoft Store integration.

## Acceptance Criteria
- Scripts exist and are documented:
  - register current debug build as `sigrelay://` handler;
  - unregister cleanly.
- Flutter app cold-launches from a command-line `sigrelay://contact?...` argument into the Add contact code review flow.
- Tests cover the Dart argument extraction/routing path where practical.
- Mac-side gates pass; Windows live validation can be done after Syncthing/build on the project owner’s PC.
- mcp-app-inspector exposes explicit register/unregister controls for the configured Windows protocol handler through cockpit and MCP; no generic command runner is added.

## Implemented
- Added current-user HKCU registration script: `scripts/register-sigrelay-protocol.ps1`.
- Added matching unregister script: `scripts/unregister-sigrelay-protocol.ps1`.
- Added Dart cold-launch argument extraction for `sigrelay://contact?...` links via `main(List<String> args)`.
- Reused the existing M6-010 local parser/review flow; no account lookup or send behavior.
- Updated `docs/contact-share-links.md` with Windows dogfood instructions and limitations.
- Recorded full Windows installer/uninstaller lifecycle as deferred in `docs/deferred-decisions.md`.
- Added mcp-app-inspector configured protocol-handler controls for the sigRelay Windows debug app (`app.protocolHandler` lease capability, cockpit buttons, `app.protocolHandler.set` MCP tool, broker route, schema/config/docs, generated Windows dogfood config, and smoke coverage).

## Validation So Far
- 2026-05-19: `flutter analyze` in `apps/flutter_app` — passed.
- 2026-05-19: `flutter test test/widget_test.dart` in `apps/flutter_app` — passed, including command-line link arg extraction.
- 2026-05-19: `git diff --check` — passed for sigRelay and mcp-app-inspector.
- 2026-05-19: `npm run typecheck` in `mcp-app-inspector` — passed.
- 2026-05-19: `npm run smoke:cockpit` in `mcp-app-inspector` — passed, including dry-run protocol-handler register/unregister coverage.
- 2026-05-19: `npm run smoke:windows-dogfood-config` in `mcp-app-inspector` — passed, including generated `sigrelay://` protocol-handler config.
- 2026-05-19: Remote Windows MCP build via `app.build(projectId=sigrelay, buildId=flutter-windows-debug)` — passed; Flutter reported `Built build\windows\x64\runner\Debug\flutter_app.exe`.
- 2026-05-19: Remote Windows MCP launch via `app.launch(projectId=sigrelay, appId=flutter-windows-debug)` — passed; inspector-owned process started and `app.inspect` found the `flutter_app` window.
- 2026-05-19: Remote Windows MCP integration status read passed; debug integration was compiled/enabled/paired.
- 2026-05-19: Remote Windows protocol-handler registration initially blocked because the running Windows MCP bridge did not expose `app.protocolHandler.set`; `mcp-app-inspector` commit `d60d140` added that MCP tool.
- 2026-05-19: After Windows sync/restart, remote MCP `app.protocolHandler.set(projectId=sigrelay, appId=flutter-windows-debug, handlerId=sigrelay-contact-link, operation=register)` passed. PowerShell registered the current-user `sigrelay://` handler to `apps\flutter_app\build\windows\x64\runner\Debug\flutter_app.exe` with command `"...\flutter_app.exe" "%1"`.
- 2026-05-19: Post-registration remote `app.status` confirmed the Windows debug executable exists and no app process was left running.
- 2026-05-19: First approved Windows link smoke via MCP `app.protocolHandler.open` returned `opened: true` and started `flutter_app.exe`, but the project owner did not see a visible sigRelay window. MCP status showed one exact-path process running, while `app.inspect`, `app.screenshot`, and `focus-window` all failed with `matchingWindowCount=0`. Follow-up fix normalizes the Windows runner working directory to the executable directory before creating `DartProject(L"data")`, so protocol-handler launches are not dependent on the shell/caller working directory.
- 2026-05-19: After switching mcp-app-inspector URL opening to Windows ShellExecute, MCP `app.protocolHandler.open` successfully started a visible `flutter_app` window and `app.inspect` found the top-level window. A new bounded inline screenshot path confirmed the captured image content was essentially a dark/blank Flutter window rather than the Add contact review flow. Debug integration was compiled/enabled/paired and reported the app initialized into existing M5 conversation state. Added debug-only startup contact-link metadata to `status.read` so the next Windows rebuild can prove whether the `sigrelay://contact?...` arg reaches Dart and parses, without exposing raw args/link/identifier.
- 2026-05-19: Final Windows review-flow link smoke passed after rebuilding with startup contact-link debug metadata. Remote MCP `app.build` succeeded (`runId=2026-05-19T21-28-11-133Z-98e7f0db-7f7a-4ace-a56e-b186aebdf382`, Flutter build ~7.5s). MCP `app.protocolHandler.open` via Windows ShellExecute returned `opened: true`. `app.integration.status.read` startup metadata confirmed one entrypoint arg, one `sigrelay://contact` arg, `parseOk: true`, payload query length 150, primary identifier kind `accountId`, identifier value shape length 30, and bounded label `M6 Link Evidence` with raw args/link/identifier omitted. Inline MCP screenshot content (18,747 bytes, sha256 `91fe5df579df8533389709cb1ee789ae776d1af1f92bf9a44ced9a5428648a47`) showed the Add contact code review flow with `Contact code`, the populated contact code field, `M6 Link Evidence`, and `Save & start chat`.

## Windows Dogfood Plan
- Final Windows dogfood review-flow smoke is complete.
- The current-user `sigrelay://` handler is left registered for continued dogfood unless the project owner asks to unregister it.
- Protocol-launched app instances are not inspector-owned; close them manually with the window X / Task Manager, or use the configured inspector launch path for inspector-owned stop behavior.
- To unregister later, call MCP `app.protocolHandler.set` with `operation=unregister` or click the cockpit Unregister `sigrelay://` button.

## Notes
This is intentionally separate from M6-010 so Android-supported link handling remains closed and honest, while Windows dogfood support can iterate without dragging in installer work.

Full installer/uninstaller remains deferred. This task intentionally owns only current-user dogfood registration and cold-launch handling.
