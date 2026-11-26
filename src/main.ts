import './styles/island';
import type { Anchor, FaceThemes, IslandSnapshot, Shape, UiPrefs } from './types';
import { hitRegion } from './view/region';
import { startBlinking } from './view/blink';
import { render, type IslandActions } from './view/render';
import { enableDrag } from './view/drag';
import { hover, initialUiState, nextUiState, PILL_SIZE, toggleSize, withDefaultSize, type UiState } from './view/ui-state';
import { samples } from './dev/samples';
import { CLASSIC_THEMES } from './view/themes';

const isTauri = '__TAURI_INTERNALS__' in window;
const root = document.getElementById('root')!;

let ui: UiState = initialUiState();
let themes: FaceThemes = CLASSIC_THEMES;
let snap: IslandSnapshot = { face: 'idle', primary: null, decisions: [], sessions: 0 };

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T | undefined> {
  if (!isTauri) {
    console.info('[dev] invoke', cmd, args);
    return undefined;
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

const WINDOW_PAD = { w: 48, h: 32 };
const SHRINK_DELAY_MS = 550;
let windowSize = { w: 0, h: 0 };
let shrinkTimer: ReturnType<typeof setTimeout> | undefined;

function setWindowSize(w: number, h: number) {
  windowSize = { w, h };
  void call('set_island_size', { width: w, height: h });
}

let pill = PILL_SIZE[ui.size];
let regionTimer: ReturnType<typeof setTimeout> | undefined;

function updateHitRegion() {
  clearTimeout(regionTimer);
  void call('set_hit_region', { rect: null });
  regionTimer = setTimeout(() => {
    const anchor = (root.dataset.anchor ?? 'left') as Anchor;
    const shape = (root.dataset.shape ?? 'floating') as Shape;
    void call('set_hit_region', { rect: hitRegion(pill, pill.w + WINDOW_PAD.w, anchor, shape) });
  }, SHRINK_DELAY_MS + 50);
}

function resizeWindow() {
  const target = { w: pill.w + WINDOW_PAD.w, h: pill.h + WINDOW_PAD.h };
  clearTimeout(shrinkTimer);
  const grow = { w: Math.max(target.w, windowSize.w), h: Math.max(target.h, windowSize.h) };
  if (grow.w !== windowSize.w || grow.h !== windowSize.h) setWindowSize(grow.w, grow.h);
  if (grow.w !== target.w || grow.h !== target.h) {
    shrinkTimer = setTimeout(() => setWindowSize(target.w, target.h), SHRINK_DELAY_MS);
  }
  updateHitRegion();
}

const actions: IslandActions = {
  approve: (id) => void call('resolve_decision', { id, approve: true }),
  deny: (id) => void call('resolve_decision', { id, approve: false }),
  openSession: (sessionId) => void call('open_session', { sessionId }),
  toggleSize: () => {
    ui = toggleSize(ui);
    draw();
  },
  hover: (inside) => {
    ui = hover(ui, inside);
    draw();
  },
  page: (delta) => {
    const n = snap.decisions.length;
    if (n === 0) return;
    ui = { ...ui, decisionIndex: (ui.decisionIndex + delta + n) % n };
    draw();
  },
};

function draw() {
  const size = render(root, snap, ui, actions, themes);
  if (size.w !== pill.w || size.h !== pill.h) {
    pill = size;
    resizeWindow();
  }
}

function applyPrefs(prefs: UiPrefs) {
  root.dataset.shape = prefs.shape;
  root.dataset.anchor = prefs.anchor;
  themes = { ...CLASSIC_THEMES, ...prefs.themes };
  ui = withDefaultSize(ui, prefs.default_size);
  draw();
  updateHitRegion();
}

let dragQueue: Promise<unknown> = Promise.resolve();
let pendingMove: { dx: number; dy: number } | null = null;
function queue(cmd: string, args?: Record<string, unknown>) {
  dragQueue = dragQueue.then(() => call(cmd, args)).catch(() => undefined);
}
function flushMove() {
  if (!pendingMove) return;
  const move = pendingMove;
  pendingMove = null;
  queue('drag_island', move);
}

function apply(next: IslandSnapshot) {
  ui = nextUiState(ui, snap, next);
  snap = next;
  draw();
}

async function boot() {
  draw();
  const island = root.querySelector<HTMLElement>('.island')!;
  startBlinking(island);
  enableDrag(island, {
    begin: () => queue('begin_drag'),
    move: (dx, dy) => {
      const first = pendingMove === null;
      pendingMove = { dx, dy };
      if (first) requestAnimationFrame(flushMove);
    },
    end: () => {
      flushMove();
      queue('end_drag');
    },
  });
  resizeWindow();
  if (isTauri) {
    const prefs = await call<UiPrefs>('get_ui_prefs');
    if (prefs) applyPrefs(prefs);
    const { listen } = await import('@tauri-apps/api/event');
    await listen<IslandSnapshot>('island://snapshot', (e) => apply(e.payload));
    await listen<UiPrefs>('island://prefs', (e) => applyPrefs(e.payload));
    const first = await call<IslandSnapshot>('get_snapshot');
    if (first) apply(first);
    return;
  }
  Object.assign(window, { __island: { apply, samples, applyPrefs } });
  const keys = Object.keys(samples);
  window.addEventListener('keydown', (e) => {
    const i = Number(e.key) - 1;
    if (i >= 0 && i < keys.length) apply(samples[keys[i]]);
  });
  console.info('[dev] press 1-' + keys.length + ' to switch sample snapshots:', keys.join(', '));
}

void boot();
