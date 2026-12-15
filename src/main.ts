import './styles/island';
import type { FaceThemes, IslandSnapshot, Shape, Task, TaskInput, UiPrefs, UsageView } from './types';
import { hitRegion } from './view/region';
import { startBlinking } from './view/blink';
import { render, type IslandActions } from './view/render';
import { enableDrag } from './view/drag';
import {
  closeForm,
  closePanel,
  goToday,
  hover,
  initialUiState,
  leaveTimeout,
  needsClock,
  nextUiState,
  openForm,
  openPanel,
  openUsage,
  PANEL_LEAVE_MS,
  PILL_SIZE,
  settle,
  SIZE_TRANSITION_MS,
  shiftDay,
  withDefaultSize,
  WINDOW_SHRINK_DELAY_MS,
  type UiState,
} from './view/ui-state';
import { sampleTasks, sampleUsage, samples } from './dev/samples';
import { CLASSIC_THEMES } from './view/themes';

const isTauri = '__TAURI_INTERNALS__' in window;
const root = document.getElementById('root')!;

let ui: UiState = initialUiState();
let renderedSize = ui.size;
let themes: FaceThemes = CLASSIC_THEMES;
let snap: IslandSnapshot = { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false };
let tasks: Task[] = [];
let formError = '';
let usage: UsageView | null = null;
let devTasks: Task[] | undefined;

const pad = (n: number) => String(n).padStart(2, '0');
const isoDate = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const today = () => isoDate(new Date());

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T | undefined> {
  if (!isTauri) {
    console.info('[dev] invoke', cmd, args);
    if (cmd === 'list_tasks') {
      devTasks ??= sampleTasks(today(), isoDate(new Date(Date.now() - 86_400_000)));
      const date = args?.date as string;
      return devTasks.filter((t) => (date === today() ? t.date <= date : t.date === date)) as T;
    }
    if (cmd === 'set_task_done' && devTasks) {
      const task = devTasks.find((t) => t.id === args?.id);
      if (task) task.doneAt = args?.done ? Date.now() : null;
      return undefined;
    }
    if (cmd === 'save_task' && devTasks) {
      const input = args?.input as TaskInput;
      const id = input.id ?? `dev-${devTasks.length}`;
      const task: Task = { ...input, id, source: 'manual', doneAt: null, alertAckAt: null, createdAt: Date.now() };
      devTasks = [...devTasks.filter((t) => t.id !== id), task];
      return task as T;
    }
    if (cmd === 'get_usage') return sampleUsage(new Date()) as T;
    return undefined;
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

const WINDOW_PAD = { w: 48, h: 32 };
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
    const shape = (root.dataset.shape ?? 'floating') as Shape;
    void call('set_hit_region', { rect: hitRegion(pill, pill.w + WINDOW_PAD.w, shape) });
  }, WINDOW_SHRINK_DELAY_MS + 50);
}

function resizeWindow() {
  const target = { w: pill.w + WINDOW_PAD.w, h: pill.h + WINDOW_PAD.h };
  clearTimeout(shrinkTimer);
  const grow = { w: Math.max(target.w, windowSize.w), h: Math.max(target.h, windowSize.h) };
  if (grow.w !== windowSize.w || grow.h !== windowSize.h) setWindowSize(grow.w, grow.h);
  if (grow.w !== target.w || grow.h !== target.h) {
    shrinkTimer = setTimeout(() => setWindowSize(target.w, target.h), WINDOW_SHRINK_DELAY_MS);
  }
  updateHitRegion();
}

let leaveTimer: ReturnType<typeof setTimeout> | undefined;
let sizeTransitionTimer: ReturnType<typeof setTimeout> | undefined;

function armLeaveTimer() {
  clearTimeout(leaveTimer);
  if (ui.hovering || !leaveTimeout(ui, snap)) return;
  leaveTimer = setTimeout(() => {
    if (!ui.hovering && leaveTimeout(ui, snap)) update(closePanel(ui));
  }, PANEL_LEAVE_MS);
}

function update(next: UiState) {
  const wasForm = ui.panel === 'form';
  ui = settle(next, snap);
  if (wasForm !== (ui.panel === 'form')) void call('set_keyboard_focus', { enabled: ui.panel === 'form' });
  armLeaveTimer();
  draw();
}

async function loadTasks() {
  if (ui.panel === 'none') return;
  const date = ui.panelDate;
  const loaded = (await call<Task[]>('list_tasks', { date })) ?? [];
  if (ui.panelDate !== date) return;
  tasks = loaded;
  draw();
}

function move(next: UiState) {
  update(next);
  void loadTasks();
}

async function saveTask(input: TaskInput) {
  try {
    await call<Task>('save_task', { input });
    formError = '';
    move(closeForm(ui));
  } catch (e) {
    formError = String(e);
    draw();
  }
}

const actions: IslandActions = {
  approve: (id) => void call('resolve_decision', { id, approve: true }),
  deny: (id) => void call('resolve_decision', { id, approve: false }),
  openSession: (sessionId) => void call('open_session', { sessionId }),
  hover: (inside) => {
    ui = hover(ui, inside, snap);
    armLeaveTimer();
    draw();
  },
  openTasks: () => move(openPanel(ui, today())),
  newSession: () => void call('new_claude_session'),
  showUsage: () => {
    if (ui.panel !== 'none') return;
    usage = null;
    update(openUsage(ui));
    void call<UsageView>('get_usage').then((view) => {
      if (ui.panel !== 'usage' || !view) return;
      usage = view;
      draw();
    });
  },
  close: () => update(closePanel(ui)),
  shiftDay: (delta) => move(shiftDay(ui, delta)),
  goToday: () => move(goToday(ui, today())),
  newTask: () => {
    formError = '';
    update(openForm(ui, null));
  },
  edit: (task) => {
    formError = '';
    update(openForm(ui, task));
  },
  cancel: () => {
    formError = '';
    update(closeForm(ui));
  },
  save: (input) => void saveTask(input),
  remove: (id) => {
    call<boolean>('delete_task', { id })
      .then((ok) => {
        if (ok === false) throw new Error('Não foi possível excluir a tarefa');
        formError = '';
        move(closeForm(ui));
      })
      .catch((e: unknown) => {
        formError = e instanceof Error ? e.message : String(e);
        draw();
      });
  },
  toggleDone: (id, done) => {
    void call('set_task_done', { id, done }).then(() => loadTasks());
  },
  confirmAlert: (id) => void call('set_task_done', { id, done: true }),
  snoozeAlert: (id) => void call('snooze_alert', { id }),
  pageAlert: (delta) => {
    const n = snap.alerts.length;
    if (n === 0) return;
    ui = { ...ui, alertIndex: (ui.alertIndex + delta + n) % n };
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
  const size = render(root, snap, ui, actions, themes, { tasks, today: today(), formError, usage });
  const island = root.querySelector<HTMLElement>('.island')!;
  if (renderedSize !== ui.size) {
    island.classList.add('size-transitioning');
    island.classList.remove('blink');
    clearTimeout(sizeTransitionTimer);
    sizeTransitionTimer = setTimeout(() => island.classList.remove('size-transitioning'), SIZE_TRANSITION_MS + 100);
    renderedSize = ui.size;
  }
  if (size.w !== pill.w || size.h !== pill.h) {
    pill = size;
    resizeWindow();
  }
}

function applyPrefs(prefs: UiPrefs) {
  root.dataset.shape = prefs.shape;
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

const CLOCK_MS = 15_000;

async function boot() {
  setInterval(() => {
    if (needsClock(snap)) draw();
  }, CLOCK_MS);
  void call('set_keyboard_focus', { enabled: false });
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
    await listen('island://tasks', () => void loadTasks());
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
