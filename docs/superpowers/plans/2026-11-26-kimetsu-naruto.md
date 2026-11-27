# Temas Kimetsu no Yaiba e Naruto Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the themes Nezuko, Muzan, Douma (group "Kimetsu no Yaiba") and Madara (group "Naruto") to the face theme picker.

**Architecture:** Same pattern as the existing themes: one Rust `Theme` variant and one TS `Theme` key per theme, one entry in `THEMES` (now with an optional `group`), and one CSS file per theme scoped to `.island.t-<theme>`. The settings selects render `<optgroup>`s.

**Tech Stack:** Rust (serde), TypeScript + Vitest/jsdom, CSS.

**Spec:** `docs/2026-11-26-kimetsu-naruto-design.md` (visual reference `docs/mockups/kimetsu.html`)

## Global Constraints

- Keys: `nezuko`, `muzan`, `douma`, `madara`. Labels: `Nezuko`, `Muzan`, `Douma`, `Madara`. Groups: `Kimetsu no Yaiba` (Nezuko, Muzan, Douma), `Naruto` (Madara).
- Existing themes stay first, ungrouped, in current order.
- Unknown theme key keeps falling back to `classic`.
- CSS only, no image files. Selectors always `.island.t-<theme>…`; no comments in code.
- Any animation on `.face-inner` includes `scale(var(--s))`.
- No commits (user commits later from the personal account).

## Review Focus

- Muzan eyes are rotated; the random blink (`.blink .eye { transform … !important }`) would undo the tilt → Muzan is in `NO_BLINK` (test in Task 2).
- Face animations (shake, tilt, bounce) dropping the pill scale in Minimal/Compact → checked by screenshot in Task 3.
- Decorations (bamboo, kanji, horns, fx, tears) leaking out of the small pill → hidden in `.minimal`/`.compact`, checked by screenshot in Task 3.
- "Aplicar a todas" must offer the same grouped options as the per-face selects (test in Task 2).
- Old config with a new key on an older build is out of scope; new build reading old config needs no change.

---

### Task 1: Theme keys in Rust and TS

**Files:**
- Modify: `crates/island-core/src/config.rs` (enum `Theme`, its `Deserialize`, tests)
- Modify: `src/types.ts:67`

**Interfaces:**
- Produces: `Theme::{Nezuko, Muzan, Douma, Madara}` serialized as `"nezuko" | "muzan" | "douma" | "madara"`; TS `Theme = 'classic' | 'xmas' | 'pixel' | 'cat' | 'nezuko' | 'muzan' | 'douma' | 'madara'`.

- [ ] **Step 1: Failing test** `anime_themes_round_trip` in `config.rs` tests: save a config with `idle: Nezuko, thinking: Muzan, happy: Douma, error: Madara`, assert the file contains `"idle": "nezuko"` and `"error": "madara"`, and `load_or_create` returns the same config.
- [ ] **Step 2:** `cargo test -p island-core anime_themes_round_trip` → FAIL (no variant).
- [ ] **Step 3:** Add the 4 variants and the 4 match arms in `Deserialize`; extend the TS union.
- [ ] **Step 4:** `cargo test -p island-core` → all pass; `npx tsc --noEmit` → clean.

### Task 2: Grouped picker and blink

**Files:**
- Modify: `src/view/themes.ts`, `src/settings/form.ts`, `src/view/blink.ts`
- Test: `src/settings/form.test.ts`, `src/view/blink.test.ts`, `src/view/render.test.ts`

**Interfaces:**
- Consumes: TS `Theme` from Task 1.
- Produces: `THEMES: { key: Theme; label: string; group?: string }[]` with the 4 new entries at the end, in spec order.

- [ ] **Step 1: Failing tests**
  - form: `groups the anime themes in the picker` — `theme-idle` has 8 options; `optgroup` labels of `theme-idle` are `['Kimetsu no Yaiba', 'Naruto']`; the `Naruto` group contains one option `madara`; `theme-all` has the same two optgroups.
  - form: `saves an anime theme for a single face` — change `theme-error` to `madara` → `savePrefs` called with `themes: { ...CLASSIC_THEMES, error: 'madara' }`.
  - form: update the existing `toHaveLength(4)` to 8.
  - blink: `does not blink in the muzan theme` (same shape as the pixel test).
  - render: `applies an anime theme` — themes `{ ...CLASSIC_THEMES, thinking: 'douma' }`, thinking session → island has `t-douma`.
- [ ] **Step 2:** `npx vitest run` → the new form and blink tests FAIL; the render test may already pass (render just interpolates the key) — that is expected, it pins the behavior.
- [ ] **Step 3:** Add entries to `THEMES`; build `THEME_OPTIONS` as ungrouped `<option>`s followed by one `<optgroup label="…">` per distinct `group`, in list order; add `'t-muzan'` to `NO_BLINK`.
- [ ] **Step 4:** `npx vitest run` → all pass.

### Task 3: Theme stylesheets

**Files:**
- Create: `src/styles/themes/nezuko.css`, `muzan.css`, `douma.css`, `madara.css`
- Modify: `src/styles/island.ts` (import the 4 files)
- Modify: `src/dev/samples.ts` only if needed to preview a theme on the dev server

**Interfaces:**
- Consumes: island markup from `render.ts` — `.face-inner > .eye ×2, .mouth, .zz, .deco.head.head-l, .deco.head.head-r, .deco.hat`; `.island > .deco.fx`; size classes `.minimal/.compact/.expanded`; face classes `.s-<face>`.

- [ ] **Step 1:** Port each theme from `docs/mockups/kimetsu.html`, mapping mockup → island: `.card.t-X.s-Y` → `.island.t-X.s-Y`; `.face` → `.face-inner`; `.eye.a/.eye.b` → `.eye:first-child/.eye:nth-child(2)`; `.ear.l/.ear.r` → `.head-l/.head-r` (with `display:block`); `.fx` → `.deco.fx`. Keyframes get theme-prefixed names (`nezuko-…`, `muzan-…`, `douma-…`, `madara-…`); keyframes on `.face-inner` include `scale(var(--s))`. Card background gradients are not ported (island stays black).
- [ ] **Step 2:** Small pill rules per theme: in `.minimal` and `.compact` hide `.mouth`, `.head`, `.deco.fx`, Douma's kanji (`.eye::after`); keep Nezuko/Muzan slit pupils and Madara's tomoe.
- [ ] **Step 3:** `npx tsc --noEmit && npx vitest run && npx vite build` → clean.
- [ ] **Step 4: Visual check** on the Vite dev server (`localhost:1420`) with Playwright: each of the 4 themes × 6 faces expanded, plus Minimal and Compact (thinking and surprised). Expected: matches the mockup; nothing leaks out of the pill; Douma thinking tilt and Nezuko/Muzan/Madara error shake keep the pill scale. Delete screenshots afterwards.

### Task 4: Docs

**Files:**
- Modify: `docs/2026-11-26-personalizar-design.md` (theme table gains the 4 themes and their groups)

- [ ] **Step 1:** Update the table; full suite `cargo test --workspace && npx vitest run` → all pass.
