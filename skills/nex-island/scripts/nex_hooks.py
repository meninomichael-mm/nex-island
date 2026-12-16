import argparse
import json
import re
import shutil
import socket
import sys
from pathlib import Path

EVENTS = [
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "Stop",
    "StopFailure",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionRequest",
    "PermissionDenied",
    "Notification",
]
WITH_MATCHER = {"PermissionRequest", "PostToolUse", "PostToolUseFailure"}
HOOK_TIMEOUT_SECONDS = 600
DEFAULT_PORT = 47823
HOOK_URL = re.compile(r"^http://127\.0\.0\.1:(\d+)/hooks/(\w+)$")


def platform_name():
    if sys.platform == "win32":
        return "Windows"
    if sys.platform == "darwin":
        return "macOS"
    return "Linux"


def default_app_config():
    home = Path.home()
    if sys.platform == "win32":
        return home / "AppData" / "Roaming" / "nex-island" / "config.json"
    if sys.platform == "darwin":
        return home / "Library" / "Application Support" / "nex-island" / "config.json"
    return home / ".config" / "nex-island" / "config.json"


def default_settings():
    return Path.home() / ".claude" / "settings.json"


def prefix(port):
    return f"http://127.0.0.1:{port}/hooks/"


def load_object(path):
    if not path.exists():
        return None
    text = path.read_text(encoding="utf-8-sig")
    if not text.strip():
        return {}
    try:
        value = json.loads(text)
    except json.JSONDecodeError as error:
        raise ValueError(f"{path} is not valid JSON: {error.msg}") from error
    if not isinstance(value, dict):
        raise ValueError(f"{path} is not a JSON object")
    return value


def iter_hooks(root):
    hooks = root.get("hooks")
    if not isinstance(hooks, dict):
        return
    for event, groups in hooks.items():
        if not isinstance(groups, list):
            continue
        for group in groups:
            inner = group.get("hooks") if isinstance(group, dict) else None
            if not isinstance(inner, list):
                continue
            for hook in inner:
                if isinstance(hook, dict):
                    yield event, hook


def is_ours(hook, port):
    url = hook.get("url")
    return isinstance(url, str) and url.startswith(prefix(port))


def strip_ours(root, port):
    hooks = root.get("hooks")
    if not isinstance(hooks, dict):
        return
    for event in list(hooks):
        groups = hooks[event]
        if not isinstance(groups, list):
            continue
        kept = []
        for group in groups:
            inner = group.get("hooks") if isinstance(group, dict) else None
            if not isinstance(inner, list):
                kept.append(group)
                continue
            remaining = [h for h in inner if not (isinstance(h, dict) and is_ours(h, port))]
            if remaining or not inner:
                group["hooks"] = remaining
                kept.append(group)
        if kept:
            hooks[event] = kept
        else:
            del hooks[event]
    if not hooks:
        del root["hooks"]


def our_group(event, port, token):
    hook = {
        "type": "http",
        "url": f"{prefix(port)}{event}",
        "headers": {"Authorization": f"Bearer {token}"},
        "timeout": HOOK_TIMEOUT_SECONDS,
    }
    group = {"hooks": [hook]}
    if event in WITH_MATCHER:
        group = {"matcher": "*", "hooks": [hook]}
    return group


def save_with_backup(path, root):
    path.parent.mkdir(parents=True, exist_ok=True)
    backup = path.with_name(path.name + ".nex-island.bak")
    if path.exists() and not backup.exists():
        shutil.copy2(path, backup)
    path.write_text(json.dumps(root, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return str(backup) if backup.exists() else None


def read_app_config(path):
    config = load_object(path)
    if config is None:
        return None
    port = config.get("port")
    token = config.get("token")
    return {
        "port": port if isinstance(port, int) else DEFAULT_PORT,
        "token": token if isinstance(token, str) and token else None,
    }


def port_listening(port):
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=1):
            return True
    except OSError:
        return False


def inspect_hooks(root, port, token):
    ours = set()
    stale_ports = set()
    token_matches = True
    for event, hook in iter_hooks(root):
        url = hook.get("url")
        match = HOOK_URL.match(url) if isinstance(url, str) else None
        if not match or match.group(2) not in EVENTS:
            continue
        if int(match.group(1)) == port:
            ours.add(event)
            header = (hook.get("headers") or {}).get("Authorization")
            if token and header != f"Bearer {token}":
                token_matches = False
        else:
            stale_ports.add(int(match.group(1)))
    return {
        "events_installed": sorted(ours),
        "events_missing": [e for e in EVENTS if e not in ours],
        "token_matches": token_matches if ours else None,
        "stale_ports": sorted(stale_ports),
    }


def build_report(app_config_path, settings_path):
    report = {
        "platform": platform_name(),
        "app_config_found": False,
        "settings_found": False,
        "safety": "read-only check; no file was changed and no secret was printed",
    }
    try:
        app = read_app_config(app_config_path)
        report["app_config_found"] = app is not None
        root = load_object(settings_path)
    except ValueError as error:
        report.update(
            status="BLOCKED",
            verified_step="parse local JSON files",
            remaining_action=f"Fix the invalid file: {error}",
        )
        return report
    report["settings_found"] = root is not None
    if app is None:
        report.update(
            status="BLOCKED",
            verified_step=f"look for app config at {app_config_path}",
            remaining_action="Install and open NEX Island once so it creates its config, then run status again.",
        )
        return report
    report["app_config_found"] = True
    report["port"] = app["port"]
    report["token_present"] = app["token"] is not None
    hooks = inspect_hooks(root or {}, app["port"], app["token"])
    report.update(hooks)
    listening = port_listening(app["port"])
    report["app_listening"] = listening
    if not hooks["events_installed"]:
        report.update(
            status="INSTALLED",
            verified_step="read the Claude Code settings file for NEX Island hooks",
            remaining_action="Run the install command, then restart open Claude Code sessions.",
        )
    elif hooks["events_missing"] or hooks["token_matches"] is False or hooks["stale_ports"]:
        report.update(
            status="BLOCKED",
            verified_step="compare installed hooks with the app config",
            remaining_action="Run the install command to refresh the hooks, then restart open Claude Code sessions.",
        )
    elif not listening:
        report.update(
            status="CONFIGURED",
            verified_step=f"connect to 127.0.0.1:{app['port']}",
            remaining_action="Start the NEX Island app; hooks are installed but nothing is listening.",
        )
    else:
        report.update(
            status="MONITORING",
            verified_step=f"connect to 127.0.0.1:{app['port']} and match hooks to the app config",
            remaining_action="None. Restart Claude Code sessions opened before the hooks were installed.",
        )
    return report


def run_install(app_config_path, settings_path, dry_run):
    app = read_app_config(app_config_path)
    if app is None or not app["token"]:
        raise ValueError("NEX Island config with a token not found; open the app once first")
    root = load_object(settings_path) or {}
    strip_ours(root, app["port"])
    hooks = root.setdefault("hooks", {})
    if not isinstance(hooks, dict):
        raise ValueError('"hooks" in the settings file is not an object')
    for event in EVENTS:
        groups = hooks.setdefault(event, [])
        if not isinstance(groups, list):
            raise ValueError(f'"hooks.{event}" is not a list')
        groups.append(our_group(event, app["port"], app["token"]))
    result = {"action": "install", "port": app["port"], "events": EVENTS, "dry_run": dry_run}
    if not dry_run:
        result["backup"] = save_with_backup(settings_path, root)
    return result


def run_uninstall(app_config_path, settings_path, port, dry_run):
    if port is None:
        app = read_app_config(app_config_path)
        port = app["port"] if app else DEFAULT_PORT
    root = load_object(settings_path)
    if root is None:
        return {"action": "uninstall", "port": port, "changed": False, "dry_run": dry_run}
    before = json.dumps(root, sort_keys=True)
    strip_ours(root, port)
    changed = json.dumps(root, sort_keys=True) != before
    result = {"action": "uninstall", "port": port, "changed": changed, "dry_run": dry_run}
    if changed and not dry_run:
        result["backup"] = save_with_backup(settings_path, root)
    return result


def main():
    parser = argparse.ArgumentParser(description="Inspect and manage NEX Island hooks for Claude Code.")
    parser.add_argument("command", choices=["status", "install", "uninstall"], nargs="?", default="status")
    parser.add_argument("--settings", type=Path, default=default_settings())
    parser.add_argument("--app-config", type=Path, default=default_app_config())
    parser.add_argument("--port", type=int, default=None)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    try:
        if args.command == "status":
            output = build_report(args.app_config, args.settings)
        elif args.command == "install":
            output = run_install(args.app_config, args.settings, args.dry_run)
        else:
            output = run_uninstall(args.app_config, args.settings, args.port, args.dry_run)
    except ValueError as error:
        print(json.dumps({"status": "BLOCKED", "error": str(error)}, indent=2))
        return 1
    print(json.dumps(output, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
