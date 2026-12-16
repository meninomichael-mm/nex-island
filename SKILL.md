---
name: nex-island
description: Use the NEX Island desktop companion to monitor Claude Code sessions, review permission requests, manage local tasks and alerts, and inspect Claude usage from Windows or macOS. Use when the user asks to install, configure or troubleshoot NEX Island.
compatibility: Windows 10/11 or macOS 12+, Claude Code with HTTP hooks, and tool-using agents with local filesystem access.
metadata:
  category: developer-tools
  tags: [claude-code, desktop, windows, macos, tauri, productivity]
---

# NEX Island

NEX Island is a local desktop companion for Claude Code. It shows live session state, permission requests, local tasks and plan usage through a floating or notch-style window.

**Repository:** https://github.com/meninomichael-mm/nex-island

## Trigger and scope

Use this skill when the user asks to install NEX Island, connect Claude Code hooks, configure the island, diagnose a missing or stale session, or manage local tasks and alerts.

Do not use it for cloud deployment, for Claude API billing decisions, or to claim that NEX Island stores or sends session data remotely. The app is local: hook traffic uses `127.0.0.1` and Claude credentials are read only for the local usage panel.

## Required context

Before making a change, determine:

- Operating system: Windows or macOS.
- Whether the desktop app is already installed.
- Whether Claude Code hooks are already configured.
- The project or session directory involved.
- Whether the request is to install, configure, monitor or troubleshoot.

Never reveal or copy credentials, bearer tokens or Claude account data. Use the existing local config without printing its secret.

## Installation workflow

1. Confirm Node.js 22+, Rust stable and platform build prerequisites are available for source builds.
2. For a released app, use the Windows `.exe` or macOS `.dmg` from GitHub Releases.
3. Open the app and choose **Configurações > Instalar hooks**.
4. Restart existing Claude Code sessions so they load the hooks.
5. On macOS, configure Accessibility and Automation permissions only if session focus switching requires them.

For development:

```bash
npm install
npm run tauri dev
```

## Hook configuration

NEX Island creates an application config containing a local port and bearer token:

- Windows: `%APPDATA%\nex-island\config.json`
- macOS: `~/Library/Application Support/nex-island/config.json`

Claude hooks are written to `~/.claude/settings.json` at `/hooks/<event>` endpoints on the loopback address. The existing settings file must be backed up before modification. Do not replace unrelated hook configuration.

Supported events include session start/end, prompt submission, stop, tool success/failure, permission requests, notifications and permission denials.

## Troubleshooting

For a stale or missing session:

1. Confirm NEX Island is running and listening on localhost.
2. Confirm the selected project belongs to an active Claude Code session.
3. Verify `~/.claude/settings.json` contains NEX Island hooks.
4. Restart the Claude Code session after installing or changing hooks.
5. If a port conflict is reported, inspect the local config and restart the app.
6. Do not disable the bearer check or expose the loopback server beyond localhost.

For permission requests, preserve the app's allow/deny behavior. A permission request must never be approved automatically unless the user explicitly authorizes that action.

For macOS:

- Re-enable Accessibility if session switching stops working.
- Re-open the app through **Ajustes do Sistema > Privacidade e Segurança** after an unsigned build is blocked.
- Note that updating an unsigned app can invalidate or reset permissions.

## Output contract

Report the result as:

- **Platform:** Windows or macOS.
- **Status:** INSTALLED, CONFIGURED, MONITORING or BLOCKED.
- **Verified step:** the exact local check or command that passed.
- **Remaining action:** a single concrete action for the user or agent.
- **Safety:** whether credentials, hooks or permissions were changed.

## Boundaries

- Keep all hook traffic and task data local.
- Do not log, upload or print the bearer token or Claude credentials.
- Do not alter unrelated Claude Code settings.
- Do not approve destructive tool requests on behalf of the user.
- State when a result depends on an unsigned app, platform permission or undocumented Claude endpoint.
