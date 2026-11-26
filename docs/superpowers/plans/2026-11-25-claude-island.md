# Claude Island Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Windows tray app (Tauri 2) that shows an animated robot face in a top-of-screen "island", driven by Claude Code `http` hooks, and lets the user approve/deny permission requests from it.

**Architecture:** A single Tauri process. The Rust core runs an axum server on `127.0.0.1` that receives hook POSTs, keeps per-session state and a queue of pending permission decisions, and pushes an `IslandSnapshot` to the webview. The webview (Vite + vanilla TypeScript) renders the face from the approved mockup and sends clicks back through Tauri commands. `PermissionRequest` requests are held open until a click, a timeout, or a disconnect.

**Tech Stack:** Rust stable (MSVC), Tauri 2, axum 0.8, tokio, serde/serde_json, uuid, `windows` crate; tauri-plugin-autostart, tauri-plugin-single-instance; Vite + TypeScript, Vitest + jsdom. Spike only: Node 24 (already installed).

**Spec:** `docs/2026-11-25-claude-island-design.md` (visual reference: `docs/mockups/robo-ilha.html`)

## Global Constraints

- Platform: Windows 11 only. Distributed as an NSIS `.exe` installer.
- Code, identifiers, commits in English. UI copy and docs in pt-BR. No comments in code.
- Commits: Conventional Commits, imperative, lowercase, no trailing period. **Ask the user before every commit.** No AI co-author trailer.
- Server binds `127.0.0.1` only; every request must carry `Authorization: Bearer <token>`; otherwise `401`.
- The island never approves anything without a click. If the island is closed, slow or broken, Claude Code must behave as if it didn't exist: never use `onFailure: "block"`, and any internal error on a hook returns `200` with an empty body.
- Island window never takes keyboard focus and has no taskbar icon.
- Colors: eye `#7ef9ff`, surprised `#ffd27a`, error `#ff6b6b`. Blink interval random in 1.8 s–5.3 s, 25% chance of a double blink.
- Face priority: `surprised > error > happy > thinking > idle > sleeping`.
- Hook timeout in `settings.json`: `600`. Decision hold: `hold_seconds` from config (default `30`, set from the spike result in Task 1).
- Config file: `%APPDATA%\claude-island\config.json`. Defaults: `port 47823`, `hold_seconds 30`, `happy_seconds 5`, `sleep_minutes 30`, `decision_mode "hold"`, `token` = 64 random hex chars generated on first run.
- UI copy (from the mockup): `Aprovar`, `Negar`, `Abrir sessão`, `Tudo tranquilo`, `Trabalhando…`, `Pronto!`, `Preciso de você`, `Deu ruim`, `Zzz`, counter `"{i} de {n}"`.

## Review Focus

1. Malformed JSON, unknown `hook_event_name` or missing `session_id` → `200` empty, no state change, no panic. (Task 5 test `malformed_body_returns_200_empty`.)
2. Events for a session the island never saw a `SessionStart` for (island started mid-session) → session is created on the fly. (Task 3 test `event_without_session_start_creates_session`.)
3. Click on Aprovar after the request already timed out, was answered in VS Code or the connection dropped → returns `false`, no panic, decision disappears. (Task 4 test `resolve_unknown_id_returns_false`; Task 5 test `client_disconnect_removes_decision`.)
4. `settings.json` that already has other hooks, other keys or does not exist → preserved/created; invalid JSON → refuse with an error and do not overwrite. (Task 6 tests.)
5. Port 47823 already in use (second instance or other app) → second instance is blocked by single-instance; foreign process → face shows `error` with title `Porta 47823 ocupada` and tray tooltip says so. (Task 8 manual check.)

---

### Task 1: Spike – validate hook behavior

Answers the four open points of the spec before any product code. No tests; throwaway script kept under `spike/` for reference.

**Files:**
- Create: `spike/hook-probe.mjs`
- Create: `docs/spike-results.md`

**Interfaces:**
- Produces: values for `decision_mode` and `hold_seconds` defaults used in Task 2; choice of hook `type` (`http` or `command` bridge) used in Task 6.

- [ ] **Step 1: Write `spike/hook-probe.mjs`**

Node `http` server on `127.0.0.1:47899`. Logs every request (timestamp, path, `hook_event_name`, `session_id`, `tool_name`) to stdout. `POST /hooks/PermissionRequest` behavior chosen by env `PROBE_MODE`: `hold` (never answer; log `close` event of the request socket with elapsed time), `allow` (answer allow JSON after `PROBE_DELAY` seconds), `empty` (answer `200` empty after `PROBE_DELAY`), `error` (answer `500`). Every other path answers `200` empty immediately.

- [ ] **Step 2: Configure a throwaway project**

In a scratch folder (not a real repo) create `.claude/settings.local.json` with `http` hooks pointing at `http://127.0.0.1:47899/hooks/<Event>` for `PermissionRequest`, `Notification`, `Stop`, `UserPromptSubmit`, `PostToolUse`, `PermissionDenied`, `timeout: 600`. Project-level only, so the user's other sessions are untouched.

- [ ] **Step 3: Run the checks, in CLI and in the VS Code extension, ask Claude to run `echo hi` in Bash**

| # | Check | How |
|---|---|---|
| 1 | No answer / failure falls back to normal prompt | `PROBE_MODE=empty PROBE_DELAY=2`, then `PROBE_MODE=error`, then probe stopped entirely |
| 2 | http `PermissionRequest` works in VS Code | `PROBE_MODE=allow PROBE_DELAY=3` in both CLI and extension; command runs without a prompt |
| 3 | Disconnect is visible | `PROBE_MODE=hold`, answer the normal prompt (if shown) or press Esc; does the probe log `close`? |
| 4 | Normal prompt shown in parallel with the held hook | `PROBE_MODE=hold`; does the prompt appear before the hook answers? |

- [ ] **Step 4: Record results in `docs/spike-results.md` (pt-BR) and apply the gate**

One row per check: CLI result, VS Code result, observed logs. Then the decision, written in the file:
- Check 1 fails → `decision_mode = "notify_only"` (no Aprovar/Negar anywhere).
- Check 2 fails only for `http` → Task 6 installs a `command` hook running `claude-island.exe --hook <Event>` that pipes stdin to the server and prints the response (add `--hook` handling to Task 8).
- Check 4 = parallel → `hold_seconds = 570`; sequential → `hold_seconds = 30`.
- Check 3 fails → orphan cleanup relies only on later session events (Task 5 disconnect test stays, as defensive behavior).

- [ ] **Step 5: Show the results to the user and stop until they acknowledge them**, then commit (after asking): `chore(spike): validate claude code hook behavior`

---

### Task 2: Toolchain, scaffold and config

**Files:**
- Create: Tauri 2 project at repo root (`package.json`, `vite.config.ts`, `index.html`, `src/main.ts`, `src-tauri/**`)
- Create: `src-tauri/src/config.rs`
- Modify: `.gitignore` (already ignores `node_modules/`, `dist/`, `src-tauri/target/`)

**Interfaces:**
- Produces:
  ```rust
  pub enum DecisionMode { Hold, NotifyOnly }          // serde: "hold" | "notify_only"
  pub struct AppConfig { pub port: u16, pub token: String, pub decision_mode: DecisionMode,
                         pub hold_seconds: u64, pub happy_seconds: u64, pub sleep_minutes: u64 }
  pub fn load_or_create(dir: &Path) -> anyhow::Result<AppConfig>
  ```

- [ ] **Step 1: Install toolchain** — `winget install Rustlang.Rustup`, `rustup default stable-msvc`; confirm Visual Studio Build Tools "Desktop development with C++" is present (install via `winget install Microsoft.VisualStudio.2022.BuildTools` with that workload if not). Verify: `rustc --version` and `cargo --version` print versions.
- [ ] **Step 2: Scaffold** — `npm create tauri-app@latest` into the repo root, template `vanilla-ts`, identifier `dev.personal.claude-island`, product name `Claude Island`. Add Vitest + jsdom dev deps and `"test": "vitest run"`. Verify: `npm run tauri dev` opens the default window.
- [ ] **Step 3: Write failing tests in `config.rs`**
  ```rust
  #[test] fn creates_defaults_when_missing() { /* tempdir → port 47823, hold 30, happy 5, sleep 30, Hold, token.len()==64 and is hex; file now exists */ }
  #[test] fn keeps_existing_values() { /* write file with port 50000 → loaded port 50000, token unchanged across two loads */ }
  #[test] fn fills_missing_fields_with_defaults() { /* file with only {"port":50001} → other fields default, token generated and persisted */ }
  ```
- [ ] **Step 4: Run** `cargo test --manifest-path src-tauri/Cargo.toml config` → FAIL (module missing).
- [ ] **Step 5: Implement `load_or_create`** — serde with `#[serde(default)]`, token from `rand` 32 bytes hex, write back pretty JSON when anything was filled. Set the defaults decided in Task 1.
- [ ] **Step 6: Run tests** → PASS.
- [ ] **Step 7: Commit (ask first)** — `build: scaffold tauri app and config loading`

---

### Task 3: Hook payload parsing and session store

**Files:**
- Create: `src-tauri/src/hooks/payload.rs`, `src-tauri/src/hooks/mod.rs`
- Create: `src-tauri/src/state/store.rs`, `src-tauri/src/state/mod.rs`, `src-tauri/src/state/snapshot.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct SessionRef { pub session_id: String, pub project: String, pub cwd: String }
  pub enum HookEvent {
      SessionStart, SessionEnd,
      UserPromptSubmit { title: String },
      Stop { summary: String }, StopFailure { error: String },
      PostToolUse, PostToolUseFailure { tool_name: String, error: String },
      PermissionRequest { tool_name: String, summary: String }, PermissionDenied,
      Notification { kind: String, message: String },
  }
  pub fn parse(body: &[u8]) -> Option<(SessionRef, HookEvent)>   // None = ignore

  #[derive(Ord, PartialOrd)] pub enum FaceState { Sleeping, Idle, Thinking, Happy, Error, Surprised }
  // serde rename_all = "lowercase"
  #[serde(rename_all = "camelCase")] pub struct SessionView { pub session_id: String, pub project: String,
      pub state: FaceState, pub title: String, pub detail: String, pub updated_at: u64 }
  #[serde(rename_all = "camelCase")] pub struct DecisionView { pub id: String, pub session_id: String,
      pub project: String, pub tool_name: String, pub summary: String, pub created_at: u64 }
  #[serde(rename_all = "camelCase")] pub struct IslandSnapshot { pub face: FaceState,
      pub primary: Option<SessionView>, pub decisions: Vec<DecisionView>, pub sessions: usize }

  impl SessionStore {
      pub fn new(happy_ms: u64, sleep_ms: u64) -> Self;
      pub fn apply(&mut self, s: &SessionRef, e: &HookEvent, now_ms: u64);
      pub fn tick(&mut self, now_ms: u64) -> bool;              // true if snapshot changed
      pub fn snapshot(&self, decisions: Vec<DecisionView>, now_ms: u64) -> IslandSnapshot;
      pub fn cwd_of(&self, session_id: &str) -> Option<String>;
  }
  ```

Parsing rules: `project` = last non-empty segment of `cwd` split on `\` or `/`. `title` = first line of `session_title` or `prompt`, max 80 chars + `…`. Tool summary: `Bash` → `tool_input.command`; `Edit`/`Write`/`Read`/`NotebookEdit` → `tool_input.file_path`; otherwise compact JSON of `tool_input`; max 120 chars + `…`. `Stop.summary` = first line of `last_assistant_message`, max 120. Unknown event names → `None`.

Store rules (spec table): SessionStart → Idle; UserPromptSubmit → Thinking; Stop → Happy, then Idle after `happy_ms` via `tick`; StopFailure / PostToolUseFailure → Error; PermissionRequest → Surprised; Notification `permission_prompt` → Surprised only if not already Surprised (detail unchanged); other Notification kinds → Surprised with `message` as detail; PostToolUse / PermissionDenied → Thinking; SessionEnd → remove. `face`: no sessions or every session Idle with last event older than `sleep_ms` → Sleeping; else max state. `primary`: session with max state, ties broken by most recent `updated_at`. Title per state uses the UI copy from Global Constraints when the event gives none.

- [ ] **Step 1: Write failing tests** (`payload.rs` and `store.rs`):
  ```rust
  parse_bash_permission_request()      // tool_name "Bash", summary == command, project "api-mate" from cwd "C:\\Users\\x\\api-mate"
  parse_cwd_with_trailing_separator()  // "C:\\a\\b\\" → "b"
  parse_unknown_event_returns_none()
  parse_missing_session_id_returns_none()
  long_prompt_title_is_truncated()     // 200-char prompt → 81 chars ending in '…'
  event_without_session_start_creates_session()
  stop_shows_happy_then_idle_after_happy_ms()   // tick(now+4999) Happy, tick(now+5000) Idle
  surprised_beats_error_beats_thinking()        // three sessions → face Surprised, primary is the surprised one
  permission_prompt_notification_does_not_override_pending_request_detail()
  idle_sessions_fall_asleep_after_sleep_ms()
  session_end_removes_session()
  ```
- [ ] **Step 2: Run** `cargo test --manifest-path src-tauri/Cargo.toml` → FAIL.
- [ ] **Step 3: Implement** `parse` and `SessionStore` per the rules above (`HashMap<String, Session>`).
- [ ] **Step 4: Run tests** → PASS.
- [ ] **Step 5: Commit (ask first)** — `feat(core): parse hook payloads and track session state`

---

### Task 4: Decision queue

**Files:**
- Create: `src-tauri/src/decisions/mod.rs`, `src-tauri/src/decisions/queue.rs`

**Interfaces:**
- Consumes: `SessionRef`, `DecisionView` (Task 3)
- Produces:
  ```rust
  pub enum Verdict { Allow, Deny }
  impl DecisionQueue {
      pub fn new() -> Self;
      pub fn push(&mut self, s: &SessionRef, tool_name: &str, summary: &str, now_ms: u64)
          -> (String, tokio::sync::oneshot::Receiver<Verdict>);   // id = uuid v4
      pub fn resolve(&mut self, id: &str, v: Verdict) -> bool;
      pub fn remove(&mut self, id: &str) -> bool;
      pub fn discard_session(&mut self, session_id: &str) -> usize;
      pub fn views(&self) -> Vec<DecisionView>;                       // oldest first
  }
  ```

- [ ] **Step 1: Write failing tests**
  ```rust
  resolve_delivers_verdict_and_removes()        // receiver gets Allow; views() empty
  resolve_unknown_id_returns_false()
  resolve_twice_returns_false_second_time()
  views_are_oldest_first()
  discard_session_drops_only_that_session()     // receivers of dropped entries get Err (sender dropped)
  ```
- [ ] **Step 2: Run** → FAIL. **Step 3: Implement** (`Vec` of entries with `oneshot::Sender`). **Step 4: Run** → PASS.
- [ ] **Step 5: Commit (ask first)** — `feat(core): add pending decision queue`

---

### Task 5: Local HTTP server

**Files:**
- Create: `src-tauri/src/server/mod.rs`
- Test: `src-tauri/tests/server.rs` (spawns the router on port `0`, uses `reqwest`)

**Interfaces:**
- Consumes: Tasks 2–4
- Produces:
  ```rust
  pub struct Shared {
      pub config: AppConfig,
      pub store: std::sync::Mutex<SessionStore>,
      pub queue: std::sync::Mutex<DecisionQueue>,
      pub on_change: Box<dyn Fn(IslandSnapshot) + Send + Sync>,
      pub clock: Box<dyn Fn() -> u64 + Send + Sync>,
  }
  pub fn router(shared: Arc<Shared>) -> axum::Router;          // POST /hooks/{event}
  pub fn current_snapshot(shared: &Shared) -> IslandSnapshot;
  pub async fn serve(shared: Arc<Shared>, listener: tokio::net::TcpListener) -> anyhow::Result<()>;
  ```

Behavior: check bearer token (`401` otherwise). Parse body with `parse`; `None` → `200` empty. Apply to store; if event is PostToolUse / PostToolUseFailure / PermissionDenied / Stop / SessionEnd → `queue.discard_session`. Call `on_change` after every state change. `PermissionRequest` with `decision_mode == Hold`: push to queue, `on_change`, await receiver with `tokio::time::timeout(hold_seconds)`:
- Allow → `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}`
- Deny → same with `{"behavior":"deny","message":"Negado pelo usuário na Claude Island."}`
- timeout or sender dropped → remove, `200` empty (session stays Surprised).

A drop guard in the handler removes the decision and calls `on_change` if the future is dropped (client disconnect). `NotifyOnly` → apply and return `200` empty at once.

- [ ] **Step 1: Write failing tests**
  ```rust
  missing_token_returns_401()
  malformed_body_returns_200_empty()
  prompt_submit_sets_thinking()                 // snapshot via current_snapshot: face Thinking
  allow_click_returns_allow_json()              // spawn POST; poll queue.views() until 1; resolve Allow; body JSON matches exactly
  deny_click_returns_deny_json_with_message()
  hold_timeout_returns_empty_200()              // hold_seconds = 1 in test config
  client_disconnect_removes_decision()          // reqwest timeout 300ms; then queue.views() is empty within 1s
  later_event_discards_pending_decision()       // pending + PostToolUse same session → views empty, held request gets 200 empty
  notify_only_does_not_hold()
  ```
- [ ] **Step 2: Run** `cargo test --manifest-path src-tauri/Cargo.toml --test server` → FAIL.
- [ ] **Step 3: Implement.** **Step 4: Run** → PASS.
- [ ] **Step 5: Commit (ask first)** — `feat(server): receive hooks and hold permission requests`

---

### Task 6: Hook installer for `settings.json`

**Files:**
- Create: `src-tauri/src/installer.rs`

**Interfaces:**
- Produces:
  ```rust
  pub const EVENTS: [&str; 10] = ["SessionStart","SessionEnd","UserPromptSubmit","Stop","StopFailure",
      "PostToolUse","PostToolUseFailure","PermissionRequest","PermissionDenied","Notification"];
  pub fn install(settings_path: &Path, port: u16, token: &str) -> anyhow::Result<()>;
  pub fn uninstall(settings_path: &Path, port: u16) -> anyhow::Result<()>;
  pub fn is_installed(settings_path: &Path, port: u16) -> anyhow::Result<bool>;
  ```

Each event gets one matcher group `{"hooks":[{"type":"http","url":"http://127.0.0.1:{port}/hooks/{Event}","headers":{"Authorization":"Bearer {token}"},"timeout":600}]}`; for `PermissionRequest`, `PostToolUse`, `PostToolUseFailure` add `"matcher":"*"`. "Ours" = any hook whose `url` starts with `http://127.0.0.1:{port}/hooks/`. Install = uninstall ours, then append (idempotent, refreshes token). Write a `settings.json.claude-island.bak` copy before the first change. If Task 1 chose the `command` bridge, entries become `{"type":"command","command":"\"<exe path>\" --hook {Event}","timeout":600}` and "ours" = command containing `claude-island.exe --hook`.

- [ ] **Step 1: Write failing tests**
  ```rust
  install_creates_file_when_missing()
  install_preserves_other_keys_and_foreign_hooks()   // existing "model", plus a foreign Stop hook → both still present
  install_is_idempotent()                            // twice → exactly one of ours per event
  install_refreshes_token()
  uninstall_removes_only_ours_and_empty_event_arrays()
  invalid_json_is_not_overwritten()                  // returns Err, file bytes unchanged
  ```
- [ ] **Step 2: Run** → FAIL. **Step 3: Implement** with `serde_json::Value` (preserve key order via `preserve_order` feature). **Step 4: Run** → PASS.
- [ ] **Step 5: Commit (ask first)** — `feat(installer): install and remove island hooks in claude settings`

---

### Task 7: Face and island UI

**Files:**
- Create: `src/styles/face.css` (ported from `docs/mockups/robo-ilha.html`: `.island`, `.face`, `.eye`, `.mouth`, `.zz`, `.s-*` and size classes, keyframes)
- Create: `src/types.ts`, `src/view/render.ts`, `src/view/blink.ts`, `src/view/ui-state.ts`
- Modify: `index.html`, `src/main.ts`
- Test: `src/view/render.test.ts`, `src/view/ui-state.test.ts`

**Interfaces:**
- Consumes: `IslandSnapshot` JSON (camelCase, Task 3)
- Produces:
  ```ts
  export type Face = 'sleeping'|'idle'|'thinking'|'happy'|'error'|'surprised';
  export type Size = 'minimal'|'compact'|'expanded';
  export interface UiState { size: Size; decisionIndex: number; userSize: Size }
  export function nextUiState(prev: UiState, prevSnap: IslandSnapshot | null, snap: IslandSnapshot): UiState;
  export function render(root: HTMLElement, snap: IslandSnapshot, ui: UiState, actions: IslandActions): void;
  export interface IslandActions { approve(id: string): void; deny(id: string): void;
      openSession(sessionId: string): void; toggleSize(): void; page(delta: 1 | -1): void }
  export function startBlinking(el: HTMLElement): () => void;
  export const PILL_SIZE: Record<Size, { w: number; h: number }> =
      { minimal: { w: 74, h: 30 }, compact: { w: 300, h: 36 }, expanded: { w: 440, h: 150 } };
  ```

Rules: face `surprised` arriving → `size = 'expanded'`; leaving surprised → back to `userSize`. `decisionIndex` clamped to `decisions.length - 1`. Expanded with decisions shows the decision at `decisionIndex`: project as tag, tool + summary as detail, buttons Aprovar/Negar/Abrir sessão, counter `"{i} de {n}"` with ‹ › only when n > 1. Expanded surprised without decision shows only Abrir sessão. Blink skipped in happy/sleeping/error (as in mockup). The `.desk` background and control panel of the mockup are not ported; `body` is transparent.

- [ ] **Step 1: Write failing tests**
  ```ts
  'surprised snapshot auto-expands and restores user size after'
  'decision index is clamped when a decision disappears'
  'renders counter "2 de 3" and pager only when more than one decision'
  'approve button calls actions.approve with the shown decision id'
  'surprised without decisions shows only Abrir sessão'
  'idle snapshot with no sessions shows "Tudo tranquilo" and class s-idle'
  ```
- [ ] **Step 2: Run** `npm test` → FAIL. **Step 3: Implement.** **Step 4: Run** → PASS.
- [ ] **Step 5: Visual check** — `npm run dev`, feed sample snapshots from the console (`window.__island.render(...)`, dev-only hook) and compare each state side by side with the mockup.
- [ ] **Step 6: Commit (ask first)** — `feat(ui): port robot face and island layout`

---

### Task 8: Desktop integration

**Files:**
- Create: `src-tauri/src/window.rs`, `src-tauri/src/focus.rs`, `src-tauri/src/tray.rs`
- Modify: `src-tauri/src/lib.rs`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src/main.ts`

**Interfaces:**
- Consumes: everything above
- Produces (Tauri commands / events):
  ```rust
  #[tauri::command] fn resolve_decision(id: String, approve: bool, state: State<Arc<Shared>>) -> bool;
  #[tauri::command] fn open_session(session_id: String, state: State<Arc<Shared>>) -> bool;
  #[tauri::command] fn set_island_size(width: f64, height: f64, app: AppHandle);   // logical px
  #[tauri::command] fn get_snapshot(state: State<Arc<Shared>>) -> IslandSnapshot;
  // event "island://snapshot" with IslandSnapshot payload
  pub fn focus_project_window(project: &str) -> bool;                              // focus.rs
  ```

- [ ] **Step 1: Window** — `tauri.conf.json`: `decorations false`, `transparent true`, `alwaysOnTop true`, `skipTaskbar true`, `focus false`, `resizable false`, `shadow false`. In `window.rs` set `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` on the HWND. `set_island_size` sizes the window to pill + 24 px each side and centers it horizontally on the primary monitor at `y = 8` (monitor scale-aware). Frontend calls it whenever `ui.size` changes.
- [ ] **Step 2: Wiring** — on setup: `load_or_create(%APPDATA%\claude-island)`, build `Shared` with `on_change` emitting `island://snapshot`, bind `127.0.0.1:{port}`; on bind failure emit a snapshot with face `error`, title `Porta {port} ocupada`, and set tray tooltip to the same. A 1 s tokio interval calls `store.tick` and emits on change. Frontend: `get_snapshot` on load, then listen.
- [ ] **Step 3: Focus** — `focus_project_window`: `EnumWindows`, first visible window whose title contains `project` and ends with `Visual Studio Code`; else one whose title contains `project` and the process is `WindowsTerminal.exe`; bring it forward with `ShowWindow(SW_RESTORE)` + `SetForegroundWindow` (use `AttachThreadInput` with the foreground thread when the plain call fails). Returns `false` when nothing matched. `open_session` resolves `project` from the store by `session_id`.
- [ ] **Step 4: Tray** — menu (pt-BR): `Mostrar/ocultar ilha`, `Instalar hooks do Claude` / `Remover hooks do Claude` (label from `is_installed`, settings path `%USERPROFILE%\.claude\settings.json`), `Iniciar com o Windows` (checkbox, tauri-plugin-autostart), `Sair`. Installer errors show in the tray tooltip and as an `error` snapshot titled `Erro ao instalar hooks`.
- [ ] **Step 5: Single instance** — tauri-plugin-single-instance; the second launch only shows the island of the first.
- [ ] **Step 6: Manual verification** (record in the commit message body is not needed; report to the user):
  1. Install hooks from tray; in VS Code ask Claude for something → thinking, then happy, then idle after 5 s.
  2. Ask for a Bash command → island expands amber with Aprovar/Negar; Aprovar runs it; repeat with Negar → Claude reports the denial.
  3. Two sessions waiting → counter `1 de 2`, buttons act on the shown one.
  4. Close the island, ask for a Bash command → normal VS Code prompt, no delay beyond the spike-measured fallback.
  5. Typing in VS Code while the island changes state → focus never leaves VS Code.
  6. Abrir sessão focuses the right VS Code window.
  7. Start a second `claude-island.exe` → no second island, no port error.
- [ ] **Step 7: Commit (ask first)** — `feat(app): wire window, tray, focus and hook server`

---

### Task 9: Installer and documentation

**Files:**
- Modify: `src-tauri/tauri.conf.json` (`bundle.targets: ["nsis"]`, icon from a 1024 px PNG of the face via `npm run tauri icon`)
- Create: `docs/claude-island.md` (single functional doc, pt-BR, by screen/feature: ilha e estados, decisões, bandeja, configuração `config.json`, hooks instalados)
- Create: `README.md` (pt-BR: requisitos, `npm install`, `npm run tauri dev`, `npm run tauri build`, onde fica o instalador)

- [ ] **Step 1: Build** — `npm run tauri build`. Verify: `src-tauri/target/release/bundle/nsis/Claude Island_0.1.0_x64-setup.exe` exists.
- [ ] **Step 2: Install from the `.exe`** on the machine, enable "Iniciar com o Windows", reboot or sign out/in → island appears with no window focus stolen.
- [ ] **Step 3: Write `docs/claude-island.md` and `README.md`** describing current behavior only.
- [ ] **Step 4: Run** `npm test` and `cargo test --manifest-path src-tauri/Cargo.toml` → all PASS.
- [ ] **Step 5: Commit (ask first)** — `docs: add functional doc and build instructions`
