# Aba Personalizar Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Per-expression face themes (Clássico, Natal, Pixel retrô, Gatinho) chosen in a new "Personalizar" settings tab.

**Architecture:** `UiPrefs.themes` stores one theme per face. The island adds class `t-<theme>` for the current face; each non-classic theme is a CSS file. The settings window gets tabs; Personalizar renders a live preview per face using the island markup.

**Tech Stack:** Rust (island-core, serde), Vite + vanilla TS, Vitest + jsdom.

**Spec:** `docs/2026-11-26-personalizar-design.md` (mockup `docs/mockups/temas.html`)

## Global Constraints

- Theme keys: `classic`, `xmas`, `pixel`, `cat`. Labels: Clássico, Natal, Pixel retrô, Gatinho.
- Face keys: `idle`, `thinking`, `happy`, `surprised`, `error`, `sleeping`. Labels: Ocioso, Pensando, Pronto, Precisa de você, Erro, Dormindo.
- Default `classic` for every face. A missing field means `classic`.
- No comments in code. Code in English, UI copy in pt-BR.
- Theme CSS selectors are always scoped as `.island.t-<theme>`.
- Tray icon and exe icon unchanged.
- No commits without user approval.

## Review Focus

- Old config without `themes` (or with a partial `themes` object) loads with classic for the missing faces. Covered by the Task 1 tests.
- Unknown theme string in config.json (hand-edited): config must not fail to load as a whole. Covered by the Task 1 test `unknown_theme_falls_back_to_classic`.
- A face change swaps the theme class without leaving the previous `t-*` class behind. Covered by a Task 2 test.
- Decorations clipped in minimal/compact, in both floating and notch. Checked visually in Task 3.
- Settings "Aplicar a todas" followed by a single-face change keeps the other five. Covered by a Task 4 test.

---

### Task 1: Theme preferences in core

**Files:** Modify `crates/island-core/src/config.rs`.

**Interfaces:** Produces:
- `enum Theme { Classic (default), Xmas, Pixel, Cat }`, serde `snake_case`.
- `struct FaceThemes { idle, thinking, happy, surprised, error, sleeping: Theme }`, `serde(default)`.
- `UiPrefs.themes: FaceThemes`.
- An unknown string deserializes to `Classic`, via a custom `deserialize_with` that falls back to the default.

- [ ] Tests:
  - `themes_default_to_classic`: `UiPrefs::default().themes.thinking == Theme::Classic`.
  - `partial_themes_fill_with_classic`: `{"ui":{"themes":{"thinking":"xmas"}}}` gives thinking Xmas and idle Classic.
  - `unknown_theme_falls_back_to_classic`: `"thinking":"lava"` gives Classic and the config still loads.
  - Extend `save_persists_ui_prefs` with `themes.happy = Cat` round-trip.
- [ ] Run `cargo test -p island-core config` and confirm it fails. Implement, then confirm it passes.

### Task 2: Island applies the theme of the current face

**Files:**
- Modify `src/types.ts`, `src/view/render.ts`, `src/main.ts`, `src/view/blink.ts`.
- Tests: `src/view/render.test.ts`, `src/view/blink.test.ts` (if missing, the test goes into render.test).

**Interfaces:**
- `type Theme = 'classic' | 'xmas' | 'pixel' | 'cat'`.
- `type FaceThemes = Record<Face, Theme>`.
- `UiPrefs.themes: FaceThemes`.
- `export const CLASSIC_THEMES: FaceThemes` in `src/view/themes.ts`, together with `THEMES: { key: Theme; label: string }[]` and `FACES: { key: Face; label: string }[]`.
- `render(root, snap, ui, actions, themes: FaceThemes = CLASSIC_THEMES)`.
- `FACE_MARKUP` gains the decorations inside `.face-inner`, before the eyes: `<i class="deco ear ear-l"></i><i class="deco ear ear-r"></i><i class="deco hat"></i>`. The island gains a first child `<i class="deco fx"></i>`.

- [ ] Tests:
  - `applies the theme chosen for the current face`: themes thinking=xmas, render a thinking snapshot, and the island has `t-xmas`.
  - `swaps the theme class when the face changes`: next render happy with happy=cat gives `t-cat` and no `t-xmas`.
  - `defaults to classic`: no themes argument gives `t-classic`.
- [ ] Implement:
  - `render` removes every `t-*` class and adds the current one.
  - `main.ts` keeps `themes` from prefs (`applyPrefs`) and passes them to `render`.
  - `startBlinking` skips while the island has `t-pixel`.

### Task 3: Theme stylesheets

**Files:**
- Create `src/styles/themes/xmas.css`, `pixel.css`, `cat.css`.
- Import them from `src/styles/face.css` or `main.ts`.
- `.deco { display: none; }` goes in `face.css`.

- [ ] Port the mockup rules to app markup:
  - Eyes are `.eye:first-child`/`.eye:nth-child(2)` only if decorations are moved after the eyes. Otherwise use the classes `.eye-a` and `.eye-b`, which `FACE_MARKUP` adds.
  - Scale comes from `.face-inner` (`--s`).
  - The mouth is hidden in `cat`, and whiskers sit at eye height.
- [ ] Minimal/compact: decorations fit inside the pill. Tune per theme with `.minimal`/`.compact` overrides.
- [ ] Visual check in the Vite dev page (Playwright) for each theme × face, in compact and expanded, and in notch for the xmas and cat themes. Screenshots go to the scratchpad or are deleted after.

### Task 4: Settings tabs and Personalizar

**Files:**
- Modify `src/settings/form.ts`, `src/settings/main.ts`, `src/styles/settings.css`.
- Test: `src/settings/form.test.ts`.

**Interfaces:**
- `TEMPLATE` gains a tab bar with `button[data-tab="general"]` and `button[data-tab="customize"]`, and panels `[data-panel="general"]` and `[data-panel="customize"]`.
- Customize panel:
  - `select[name="theme-all"]`, with a first option `""` labelled "Escolher…".
  - Per face: `select[name="theme-<face>"]` and `.preview[data-face="<face>"]`.
- The preview uses `render()` from `src/view/render.ts`, with a snapshot `{ face, primary: null, decisions: [], sessions: 0 }`, ui expanded, no-op actions and `themes`. Wrapped in `.preview-root`.

- [ ] Tests:
  - `starts on the general tab`: the customize panel is hidden.
  - `switches to the customize tab`: clicking shows customize and hides general.
  - `fills each face theme`.
  - `saves a single face theme keeping the others`.
  - `apply to all sets every face and resets the picker`.
  - `apply to all then one face keeps the other five`.
  - The existing tests stay green.
- [ ] Implement. The settings window imports `face.css` and the theme CSS for previews. The window size stays at 440×600; the customize panel scrolls if needed.

### Task 5: Verify and document

- [ ] Run `cargo test --workspace`, `npx vitest run` and `npx tsc --noEmit`, and `npm run build` (vite).
- [ ] Do a real-app check with the user (no simulated mouse on the desktop).
