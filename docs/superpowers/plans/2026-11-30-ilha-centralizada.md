# Ilha centralizada Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A ilha passa a ser ancorada pelo centro horizontal e cresce para os dois lados; rosto centralizado no mínimo e à esquerda no compacto/expandido.

**Architecture:** `UiPrefs.center: Option<f64>` (Rust e TS). `layout::island_origin` posiciona a janela por `center` (com migração dos campos antigos); `placement_of` devolve `center`. No front, o conteúdo fica centralizado na janela e a região de clique é calculada centralizada; somem as regras de âncora direita.

**Tech Stack:** Rust, TypeScript, Vitest.

**Spec:** `docs/2026-11-30-ilha-centralizada-design.md`

## Global Constraints

- Largura de referência para migração: `REFERENCE_WIDTH = 348` (já existe em `layout.rs`).
- `center` em pixels lógicos a partir de `m.x`; posição física = `m.x + center * scale - w / 2`, limitada a `[m.x, m.x + m.w - w]`.
- Campos `anchor`, `left`, `right` continuam no config só para leitura de configs antigas; `end_drag` grava `center` e zera `left`/`right`.
- Sem comentários no código; commits só com autorização.

## Review Focus

- Config antiga com âncora direita perto da borda → ilha continua no mesmo lado da tela. Teste na Task 1.
- Janela mais larga que o monitor restante (expandido encostado na borda) → não sai da tela. Teste na Task 1 (`keeps_island_inside_the_monitor` adaptado).
- Arrastar no monitor secundário com escala 1.5 → `center` salvo em lógico. Teste na Task 1.

---

### Task 1: Âncora pelo centro no núcleo e no app

**Files:** `crates/island-core/src/config.rs`, `crates/island-core/src/layout.rs`, `src-tauri/src/settings.rs`

**Interfaces:**
- Produces: `UiPrefs.center: Option<f64>`; `Placement { monitor, center: f64, y: f64 }`; `island_origin(m, win_w, win_h, prefs)` mesma assinatura.

- [ ] **Step 1: Testes que falham** (`layout.rs`)
  - `centers_on_top_by_default`: monitor 1920, janela 348 → x = 786; janela 488 → x = 716 (centro fixo em 960).
  - `grows_to_both_sides_around_saved_center`: `center: Some(500)`, janela 100 → 450; janela 300 → 350.
  - `migrates_left_anchor_to_center`: `left: Some(400)`, sem `center` → centro 574 (400 + 174).
  - `migrates_right_anchor_to_center`: `anchor: Right, right: Some(40)`, monitor 1920 → centro 1920 − 40 − 174 = 1706.
  - `keeps_island_inside_the_monitor` adaptado: `center: Some(5)` → x = 0; `center: Some(5000)`, janela 348 → x = 1572.
  - `placement_saves_logical_center`: monitor B (x 1920, escala 1.5), janela física x 2220 largura 300 → `center == (2220 + 150 − 1920) / 1.5 = 300`.
  - Remover/adaptar testes de âncora esquerda/direita que deixam de valer.
- [ ] **Step 2:** `cargo test -p island-core layout` → FAIL.
- [ ] **Step 3:** Implementar; `end_drag` grava `center`, `left/right = None`, `anchor = Left`.
- [ ] **Step 4:** `cargo test --workspace` (PowerShell) → PASS.

### Task 2: Front centralizado

**Files:** `src/types.ts`, `src/view/region.ts`, `src/view/region.test.ts`, `src/main.ts`, `src/settings/form.ts`, `src/settings/form.test.ts`, `src/styles/face.css`

**Interfaces:**
- Consumes: `UiPrefs.center` (JSON `center: number | null`).
- Produces: `hitRegion(pill, windowWidth, shape): Rect` com `x = (windowWidth − pill.w) / 2`.

- [ ] **Step 1: Testes que falham**
  - `region.test.ts`: compacto 300 em janela 348 → `{ x: 24, y: 8, w: 300, h: 30 }`; em janela 488 (janela ainda larga) → `x: 94`; notch → `{ x: 12, y: 0, w: 324, h: 30 }`.
  - `form.test.ts`: "Centralizar no topo" e troca de monitor salvam `center: null`.
- [ ] **Step 2:** `npx vitest run` → FAIL.
- [ ] **Step 3:** Implementar. CSS: `#root` com `justify-content: center`; remover regras `[data-anchor="right"]`; `.island.minimal { justify-content: center; }`. `main.ts`: `hitRegion` sem âncora, usando a largura real da janela (`windowSize.w`) quando a região é aplicada.
- [ ] **Step 4:** `npx vitest run` e `npx tsc --noEmit` → PASS.
- [ ] **Step 5:** Verificar no servidor de dev (mínimo → compacto cresce dos dois lados, rosto à esquerda) e pedir ao usuário a conferência no app.
