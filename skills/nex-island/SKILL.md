---
name: NEX Island
description: Install, verify and repair the Claude Code hooks used by the NEX Island desktop companion, using a bundled script that backs up settings.json first. Use when the user asks to connect NEX Island to Claude Code, when sessions or permission requests do not show up in the island, or when hooks look stale after a port or token change.
summary: Inspect, install, refresh and remove the local Claude Code hooks that feed the NEX Island desktop companion, with an automatic settings backup and a clear MONITORING / CONFIGURED / BLOCKED verdict.
version: 1.0.0
tags: [claude-code, hooks, desktop, windows, macos, troubleshooting]
keywords: [nex island, claude code hooks, settings.json, permission requests, dynamic island, loopback hooks]
use_cases:
  - Connect Claude Code to NEX Island after installing the app
  - Find out why a session or permission request is missing from the island
  - Refresh hooks after the app port or token changed
  - Remove the NEX Island hooks without touching other hooks
compatibility: Windows 10/11 or macOS 12+, Claude Code with HTTP hooks, Python 3.9+, local filesystem access.
---

# NEX Island

NEX Island is a free desktop companion for Claude Code. It shows live session state, permission requests, local tasks and plan usage in a floating or notch-style window. This skill manages the one piece that connects it to Claude Code: the HTTP hooks in `~/.claude/settings.json`.

## Requires

- The NEX Island app installed and opened at least once, so it has created its local config. The app is a separate free download, not part of this package.
- Python 3.9+ (standard library only).
- Read and write access to `~/.claude/settings.json` and the app config folder.

## When to use

- The user wants to connect Claude Code to NEX Island.
- A session, tool event or permission request does not appear in the island.
- The app was reinstalled or its port or token changed.
- The user wants the NEX Island hooks removed.

Do not use this skill for cloud deployment, billing questions, or to claim that session data leaves the machine. All hook traffic goes to `127.0.0.1`.

## How to run

The bundled script is `scripts/nex_hooks.py`. It uses only the Python standard library and has three commands:

```bash
python nex_hooks.py status
python nex_hooks.py install --dry-run
python nex_hooks.py install
python nex_hooks.py uninstall
```

Always run `status` first. It prints a JSON report and changes nothing.

| Command | Effect |
| ------- | ------ |
| `status` | Reads the app config and `settings.json`, checks which hooks are present, whether the token matches, and whether the app is listening on the loopback port. |
| `install` | Backs up `settings.json` once as `settings.json.nex-island.bak`, removes older NEX Island hooks for the current port, then adds one hook for each of the ten events. Other hooks and settings are kept. |
| `uninstall` | Removes only the NEX Island hooks. `--port <n>` targets hooks left behind by an old port. |

Add `--dry-run` to `install` or `uninstall` to preview without writing. Use `--settings <path>` or `--app-config <path>` only when the files are not in their default locations.

Default locations:

- Settings: `~/.claude/settings.json`
- App config on Windows: `%APPDATA%\nex-island\config.json`
- App config on macOS: `~/Library/Application Support/nex-island/config.json`

## Workflow

1. Run `status` and read `status`, `events_missing`, `token_matches`, `stale_ports` and `app_listening`.
2. If `status` is `INSTALLED` (config found, hooks absent) or `BLOCKED` because of missing events, a token mismatch or stale ports, run `install --dry-run`, show the result to the user, then run `install`.
3. If `status` is `CONFIGURED`, the hooks are fine and the app is not running. Ask the user to start NEX Island.
4. If `status` is `BLOCKED` because a JSON file is invalid, stop. The script refuses to overwrite a file it cannot parse. Ask the user to fix or restore it, for example from the `.nex-island.bak` copy.
5. Tell the user to restart Claude Code sessions that were open before the hooks were installed. They only load hooks at start.
6. Run `status` again and confirm `MONITORING`.

## Hook events

Installed events: SessionStart, SessionEnd, UserPromptSubmit, Stop, StopFailure, PostToolUse, PostToolUseFailure, PermissionRequest, PermissionDenied and Notification. Each one posts to the loopback address `127.0.0.1`, port from the app config, path `/hooks/<event>` with a bearer token read from the app config.

## Troubleshooting

- **Session missing:** confirm the island is running, the session started after the hooks were installed, and `status` reports no `events_missing`.
- **Permission requests not appearing:** `PermissionRequest` must be in `events_installed`, and `token_matches` must not be `false`.
- **Port conflict or changed port:** run `status`; a non-empty `stale_ports` means old hooks point to another port. Run `uninstall --port <old>` and then `install`.
- **macOS focus switching stops working:** re-enable Accessibility for NEX Island in System Settings. Updating an unsigned build can reset it.
- **Unsigned app blocked on macOS:** open it once from Privacy and Security in System Settings.

## Output contract

Report the result as:

- **Platform:** Windows or macOS.
- **Status:** INSTALLED, CONFIGURED, MONITORING or BLOCKED, as returned by the script.
- **Verified step:** the `verified_step` value from the script.
- **Remaining action:** a single concrete action for the user.
- **Safety:** whether `settings.json` was changed and where the backup is.

## Boundaries

- Never print, copy or send the bearer token or any Claude account data. The script does not print them; do not read the app config yourself to display it.
- Do not change unrelated Claude Code settings or other hooks.
- Do not disable the bearer check or expose the app beyond `127.0.0.1`.
- Never approve a permission request on the user's behalf unless they explicitly authorize that action.
- State when a result depends on an unsigned app or a platform permission.
