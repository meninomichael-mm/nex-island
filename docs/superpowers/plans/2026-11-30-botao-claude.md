# Botão Claude Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Botão com o logo do Claude na ilha compacta: clique abre uma aba nova do Windows Terminal com `claude`; hover expande a ilha mostrando o uso (sessão de 5h e semanal).

**Architecture:** Regras puras (token, parse, cache, comando de abertura) no `island-core`/`src-tauri` com testes Rust. O app Tauri expõe `get_usage` (busca HTTP com `reqwest`, cache de 2 min) e `new_claude_session`. No front, um novo painel `'usage'` no `UiState` reaproveita o mecanismo de painel expandido das tarefas.

**Tech Stack:** Rust (Tauri 2, reqwest, serde, chrono), TypeScript + Vitest/jsdom.

**Spec:** `docs/2026-11-30-botao-claude-design.md`

## Global Constraints

- Endpoint: `GET https://api.anthropic.com/api/oauth/usage`, cabeçalhos `Authorization: Bearer <accessToken>` e `anthropic-beta: oauth-2025-04-20`.
- Token: `~/.claude/.credentials.json` → `claudeAiOauth.accessToken`, `claudeAiOauth.expiresAt` (epoch ms). A ilha só lê; nunca renova nem grava.
- O token nunca vai para o front nem para log.
- Cache: só resultados `ok`, por 120 s.
- Pasta padrão: `<home>\Documents\GitHub`; pasta inexistente → `<home>`.
- Terminal: `wt.exe -w 0 nt -d <pasta> claude`; se `wt.exe` não iniciar, `cmd /c start "" /D <pasta> cmd /k claude`.
- Cores: `< 80` normal (azul `#2f7de1`), `80–94` alerta (laranja `#ff9f1a`), `>= 95` crítico (vermelho `#ff4040`).
- Textos (pt-BR): título "Uso do Claude"; linhas "Sessão atual" e "Semanal (todos)"; "Carregando…"; "Uso indisponível — <motivo>".
- Motivos: sem arquivo/token → "faça login no Claude Code"; token vencido ou HTTP 401 → "abra o Claude Code para renovar o login"; erro de rede ou outro status → "sem conexão com a Anthropic"; JSON inesperado → "resposta inesperada".
- Reset: hoje → `zera às HH:MM`; outro dia → `zera <weekday short pt-BR>, HH:MM` (ex.: `zera sáb., 05:00`); sem data → texto vazio.
- Logo: SVG inline (asterisco de 8 raios), cor `#d97757`, 26×26 como o ☰.
- Sem comentários no código. Commits só com autorização do usuário, sem trailer de IA.

## Review Focus

- Resposta com `five_hour` ou `seven_day` = `null` (conta sem uso na janela) → barra em 0% sem data, não "resposta inesperada". Teste na Task 1.
- Hover rápido entra/sai antes da resposta chegar → a resposta tardia não reabre o painel. Teste na Task 3 (`showUsage` ignora resultado se `ui.panel !== 'usage'`).
- Pedido de permissão chega com o painel de uso aberto → a decisão aparece, não o uso. Teste na Task 3.
- `utilization` acima de 100 → barra limitada a 100%, texto mostra o valor real. Teste na Task 3.
- Pasta configurada inexistente → abre na home, não falha silenciosamente. Teste na Task 2.

---

### Task 1: Núcleo do uso (token, parse, cache)

**Files:**
- Create: `crates/island-core/src/usage.rs`
- Modify: `crates/island-core/src/lib.rs` (expor `pub mod usage`)

**Interfaces:**
- Produces:
  - `pub struct UsageBar { pub percent: f64, pub resets_at: Option<String> }` (Serialize, snake_case)
  - `#[serde(tag = "status", rename_all = "snake_case")] pub enum UsageView { Ok { session: UsageBar, weekly: UsageBar }, Unavailable { reason: String } }`
  - `pub enum UsageError { NoLogin, Expired, Network, Unexpected }` com `fn reason(&self) -> &'static str` (textos dos Global Constraints) e `impl From<UsageError> for UsageView`
  - `pub fn read_token(credentials_json: Option<&str>, now_ms: i64) -> Result<String, UsageError>`
  - `pub fn parse_usage(body: &str) -> Result<UsageView, UsageError>`
  - `pub struct UsageCache` com `fn get(&self, now: Instant) -> Option<UsageView>` e `fn put(&mut self, now: Instant, view: UsageView)`; `put` ignora `Unavailable`; TTL 120 s.

- [ ] **Step 1: Testes que falham** (módulo `tests` em `usage.rs`)
  - `reads_access_token`: `{"claudeAiOauth":{"accessToken":"abc","expiresAt":2000}}`, now 1000 → `Ok("abc")`.
  - `missing_file_is_no_login`: `None` → `Err(NoLogin)`; `{}` → `Err(NoLogin)`.
  - `expired_token`: expiresAt 1000, now 2000 → `Err(Expired)`.
  - `parses_both_windows`: `{"five_hour":{"utilization":36.0,"resets_at":"2026-11-30T16:10:00+00:00"},"seven_day":{"utilization":6.0,"resets_at":"2026-12-05T08:00:00+00:00"}}` → `Ok { session: 36.0 / Some(..16:10..), weekly: 6.0 / Some(..) }`.
  - `null_window_is_zero`: `"five_hour":null` → session `percent 0.0`, `resets_at None`.
  - `garbage_is_unexpected`: `"oops"` e `{"x":1}` → `Err(Unexpected)`.
  - `cache_keeps_ok_for_two_minutes`: put em t0; get(t0+119s) = Some; get(t0+121s) = None.
  - `cache_ignores_unavailable`: put Unavailable → get = None.
  - `serializes_with_status_tag`: `serde_json::to_value(Ok{..})["status"] == "ok"`; Unavailable → `"unavailable"` com `reason`.

- [ ] **Step 2:** `cargo test -p island-core usage` → FAIL (módulo inexistente).
- [ ] **Step 3:** Implementar em `usage.rs`. Parse com `serde_json::Value`; `five_hour`/`seven_day` ausentes ambos → `Unexpected`; um deles `null` → zero.
- [ ] **Step 4:** `cargo test -p island-core usage` → PASS; `cargo test --workspace` verde.

### Task 2: Pasta da sessão, comandos do app

**Files:**
- Modify: `crates/island-core/src/config.rs` (`UiPrefs.session_dir: Option<String>`, default `None`)
- Create: `src-tauri/src/claude.rs`
- Modify: `src-tauri/src/lib.rs` (`mod claude`, registrar comandos, `UsageCache` em `Mutex` no estado gerenciado)
- Modify: `src-tauri/Cargo.toml` (`reqwest = { version = "0.13.5", features = ["json"] }`)

**Interfaces:**
- Consumes: Task 1 (`read_token`, `parse_usage`, `UsageCache`, `UsageView`, `UsageError`).
- Produces:
  - `pub fn session_dir(configured: Option<&str>, home: &Path) -> PathBuf` (configurada se existir; senão `<home>\Documents\GitHub` se existir; senão `home`)
  - `pub fn launch_commands(dir: &Path) -> [(String, Vec<String>); 2]` (wt primeiro, cmd depois, args dos Global Constraints)
  - `#[tauri::command] async fn get_usage(state) -> UsageView`
  - `#[tauri::command] fn new_claude_session(state) -> bool` (tenta cada comando em ordem com `std::process::Command::spawn`, `CREATE_NO_WINDOW` só no `cmd`; `true` se algum iniciou)

- [ ] **Step 1: Testes que falham** (em `claude.rs` e `config.rs`)
  - `session_dir_prefers_configured` (tempdir existente) → ela mesma.
  - `session_dir_falls_back_to_github_then_home`: configurada inexistente + `home/Documents/GitHub` existente → GitHub; sem GitHub → home.
  - `launch_uses_windows_terminal_first`: `launch_commands(dir)[0] == ("wt.exe", ["-w","0","nt","-d",dir,"claude"])`; `[1].0 == "cmd"` e args terminam em `["cmd","/k","claude"]`.
  - `ui_prefs_without_session_dir_loads` (config.rs): JSON antigo sem o campo → `session_dir == None`.
- [ ] **Step 2:** `cargo test --workspace` → FAIL nos novos testes.
- [ ] **Step 3:** Implementar. `get_usage`: cache válido → retorna; senão lê `~/.claude/.credentials.json` (`std::fs::read_to_string(...).ok()`), `read_token`, GET com timeout 8 s; status 401 → `Expired`, outro não-2xx ou erro → `Network`; corpo → `parse_usage`; `put` no cache. Home via `std::env::var("USERPROFILE")`.
- [ ] **Step 4:** `cargo test --workspace` → PASS. Rodar via PowerShell (bash dá exit 107 no cargo).

### Task 3: Front — estado, painel de uso e botão

**Files:**
- Modify: `src/types.ts` (`UsageBar`, `UsageView`, `UiPrefs.session_dir: string | null`)
- Modify: `src/view/ui-state.ts` (`Panel` ganha `'usage'`; `openUsage`, `hover` fecha o painel de uso)
- Create: `src/view/usage.ts`, `src/view/usage.test.ts`
- Modify: `src/view/render.ts`, `src/view/render.test.ts`, `src/view/ui-state.test.ts`
- Modify: `src/styles/tasks.css` (botão e barras)

**Interfaces:**
- Consumes: Task 2 (`get_usage` → `UsageView` JSON `{status:'ok', session:{percent,resets_at}, weekly:{...}}` ou `{status:'unavailable', reason}`).
- Produces:
  - `export function openUsage(ui: UiState): UiState` → `panel:'usage', size:'expanded'`; não abre se `ui.panel` for `'list'`/`'form'`.
  - `hover(ui, false)` com `panel === 'usage'` → `panel:'none'` e tamanho de repouso.
  - `export function formatReset(iso: string | null, now: Date): string`
  - `export function barLevel(percent: number): 'ok' | 'warn' | 'high'`
  - `export function renderUsage(slot: HTMLElement, view: UsageView | null, now: Date): void`
  - `IslandActions` ganha `newSession(): void` e `showUsage(): void`; `RenderExtras` ganha `usage?: UsageView | null`.

- [ ] **Step 1: Testes que falham**
  - `ui-state.test.ts`: `openUsage` expande; `openUsage` com painel `'list'` não muda nada; `hover(false)` fecha o uso e volta ao compacto; `settle` com decisão pendente e painel `'usage'` → expandido mostrando a decisão (render).
  - `usage.test.ts`: `barLevel(79)='ok'`, `(80)='warn'`, `(94.9)='warn'`, `(95)='high'`; `formatReset` hoje 13:10 → `'zera às 13:10'`; sábado 05:00 → `'zera sáb., 05:00'`; `null` → `''`; `renderUsage(null)` mostra "Carregando…"; `unavailable` mostra "Uso indisponível — faça login no Claude Code"; `ok` mostra título "Uso do Claude", "Sessão atual", "36%", barra com `style.width === '36%'` e classe do nível; `percent 120` → largura `100%`, texto `120%`.
  - `render.test.ts`: botão `.claude-btn` existe antes de `.task-btn`, visível só no compacto; clique chama `newSession`; `mouseenter` chama `showUsage`; com `ui.panel==='usage'` e expandido, o `.panel-slot` contém o painel de uso; com decisão pendente o slot não mostra o uso.
- [ ] **Step 2:** `npx vitest run` → FAIL nos novos testes.
- [ ] **Step 3:** Implementar. Em `render.ts`, `showPanel` renderiza `renderUsage` quando `ui.panel === 'usage'`, senão `renderPanel`. CSS: `.claude-btn` com `margin-left:auto`; `.task-btn` passa a `margin-left:6px`; barras com fundo `rgba(255,255,255,.12)` e preenchimento pela cor do nível.
- [ ] **Step 4:** `npx vitest run` → PASS; `npx tsc --noEmit` limpo.

### Task 4: Ligação no main, Configurações, documentação e verificação

**Files:**
- Modify: `src/main.ts`, `src/settings/form.ts`, `src/settings/form.test.ts`, `src/dev/samples.ts` (amostra de uso para o servidor de dev, se aplicável)
- Modify: `README.md`

**Interfaces:**
- Consumes: Tasks 2 e 3.

- [ ] **Step 1: Teste que falha** (`form.test.ts`): campo `session-dir` mostra `prefs.session_dir ?? ''`; ao mudar para `C:\x` chama `savePrefs` com `session_dir: 'C:\\x'`; vazio salva `null`. Rótulo "Pasta das sessões novas", placeholder `Documents\GitHub`.
- [ ] **Step 2:** `npx vitest run src/settings` → FAIL.
- [ ] **Step 3:** Implementar o campo. Em `main.ts`: `newSession` → `call('new_claude_session')`; `showUsage` → `update(openUsage(ui))`, depois `call<UsageView>('get_usage')` e, se `ui.panel === 'usage'` ainda, guarda em `usage` e `draw()`; `usage` volta a `null` ao fechar o painel para mostrar "Carregando…" só quando não houver cache no backend (o backend responde na hora quando há).
- [ ] **Step 4:** `npx vitest run` e `cargo test --workspace` → PASS.
- [ ] **Step 5:** README: em "O que faz", seção "Botão Claude" (clique e uso, aviso de endpoint não oficial); em Configurações, a pasta das sessões novas.
- [ ] **Step 6:** Verificar no app (`npm run tauri dev`): hover mostra números iguais aos do claude.ai; clique abre aba nova no Windows Terminal em `Documents\GitHub`. O usuário confere visualmente; não simular cliques no desktop real.
