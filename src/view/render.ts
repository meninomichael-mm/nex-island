import type { AlertView, DecisionView, Face, FaceThemes, IslandSnapshot, Source, Task, UsageView } from '../types';
import { renderPanel, type PanelActions } from './tasks-panel';
import { CLASSIC_THEMES, THEMES } from './themes';
import { renderUsage } from './usage';
import { expandedHeight, MINIMAL_WITH_SOURCE, PILL_SIZE, type UiState } from './ui-state';

export interface IslandActions extends PanelActions {
  approve(id: string): void;
  deny(id: string): void;
  openSession(sessionId: string): void;
  page(delta: 1 | -1): void;
  hover(inside: boolean): void;
  openTasks(): void;
  newSession(): void;
  showUsage(): void;
  confirmAlert(taskId: string): void;
  snoozeAlert(taskId: string): void;
  pageAlert(delta: 1 | -1): void;
}

export interface RenderExtras {
  tasks?: Task[];
  today?: string;
  now?: Date;
  formError?: string;
  usage?: UsageView | null;
}

const DEFAULT_TITLE: Record<Face, string> = {
  idle: 'Tudo tranquilo',
  thinking: 'Trabalhando…',
  happy: 'Pronto!',
  surprised: 'Preciso de você',
  error: 'Deu ruim',
  sleeping: 'Zzz',
};

const FACE_CLASSES = ['s-idle', 's-thinking', 's-happy', 's-surprised', 's-error', 's-sleeping'];
const SIZE_CLASSES = ['minimal', 'compact', 'expanded'];
const THEME_CLASSES = THEMES.map((t) => `t-${t.key}`);

interface Content {
  tag: string;
  title: string;
  subtitle?: string;
  detail: string;
  buttons: { action: string; label: string; css: string; run: () => void }[];
  counter: string | null;
  onPage?: (delta: 1 | -1) => void;
}

const CLAUDE_LOGO =
  '<svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true"><g stroke="#d97757" stroke-width="2.6" stroke-linecap="round">' +
  '<path d="M12 3v18M3 12h18M5.6 5.6l12.8 12.8M18.4 5.6 5.6 18.4"/></g></svg>';

const USAGE_HOVER_MS = 400;

const FACE_MARKUP =
  '<div class="face"><div class="face-inner"><div class="eye"></div><div class="eye"></div>' +
  '<div class="mouth"></div><span class="zz">z</span>' +
  '<i class="deco head head-l"></i><i class="deco head head-r"></i><i class="deco hat"></i></div></div>' +
  '<span class="source" hidden></span>' +
  '<div class="info"><div class="headline"><span class="tag"></span> <span class="title"></span></div>' +
  '<div class="subtitle" hidden></div><div class="detail"></div><div class="actions"></div><div class="pager-slot"></div><div class="panel-slot"></div></div>' +
  '<div class="btn-stack"><button class="claude-btn" data-action="claude" title="Nova sessão do Claude" aria-label="Nova sessão do Claude">' +
  CLAUDE_LOGO +
  '</button>' +
  '<button class="task-btn" data-action="tasks" title="Tarefas" aria-label="Tarefas">☰<i class="dot" hidden></i></button></div>' +
  '<i class="deco fx"></i>';

let currentActions: IslandActions | null = null;

function ensureIsland(root: HTMLElement): HTMLElement {
  let island = root.querySelector<HTMLElement>('.island');
  if (island) return island;
  island = document.createElement('div');
  island.className = 'island';
  island.innerHTML = FACE_MARKUP;
  island.querySelector<HTMLButtonElement>('.task-btn')!.addEventListener('click', () => currentActions?.openTasks());
  const claudeButton = island.querySelector<HTMLButtonElement>('.claude-btn')!;
  let usageTimer: ReturnType<typeof setTimeout> | undefined;
  const cancelUsage = () => clearTimeout(usageTimer);
  claudeButton.addEventListener('mouseenter', () => {
    cancelUsage();
    usageTimer = setTimeout(() => currentActions?.showUsage(), USAGE_HOVER_MS);
  });
  claudeButton.addEventListener('mouseleave', cancelUsage);
  claudeButton.addEventListener('click', () => {
    cancelUsage();
    currentActions?.newSession();
  });
  island.addEventListener('mouseenter', () => currentActions?.hover(true));
  island.addEventListener('mouseleave', () => currentActions?.hover(false));
  const shell = document.createElement('div');
  shell.className = 'shell';
  const ear = (side: string) => {
    const el = document.createElement('span');
    el.className = `ear ear-${side}`;
    return el;
  };
  shell.append(ear('l'), island, ear('r'));
  root.appendChild(shell);
  return island;
}

function toolLabel(name: string): string {
  const mcp = /^mcp__(.+?)__(.+)$/.exec(name);
  return mcp ? `${mcp[1]} · ${mcp[2]}` : name;
}

function decisionContent(d: DecisionView, index: number, total: number, actions: IslandActions): Content {
  return {
    tag: d.project,
    title: DEFAULT_TITLE.surprised,
    subtitle: toolLabel(d.toolName),
    detail: d.summary,
    buttons: [
      { action: 'approve', label: 'Aprovar', css: 'btn-ok', run: () => actions.approve(d.id) },
      { action: 'deny', label: 'Negar', css: 'btn-no', run: () => actions.deny(d.id) },
      { action: 'open', label: 'Abrir sessão', css: 'btn-open', run: () => actions.openSession(d.sessionId) },
    ],
    counter: total > 1 ? `${index + 1} de ${total}` : null,
  };
}

function localDate(stamp: string): Date {
  const [date, time] = stamp.split('T');
  const [y, m, d] = date.split('-').map(Number);
  const [h, mi] = time.split(':').map(Number);
  return new Date(y, m - 1, d, h, mi);
}

function alertTag(a: AlertView, now: Date): string {
  const due = localDate(a.dueAt).getTime();
  const t = now.getTime();
  if (t < due) return `EM ${Math.ceil((due - t) / 60_000)} MIN · ${a.time}`;
  if (t < due + 60_000) return `AGORA · ${a.time}`;
  return `ATRASADA · ${a.time}`;
}

function alertContent(a: AlertView, index: number, total: number, actions: IslandActions, now: Date): Content {
  return {
    tag: alertTag(a, now),
    title: a.title,
    detail: a.description,
    buttons: [
      { action: 'snooze', label: 'Depois', css: 'btn-no', run: () => actions.snoozeAlert(a.taskId) },
      { action: 'confirm', label: 'Confirmar', css: 'btn-ok', run: () => actions.confirmAlert(a.taskId) },
    ],
    counter: total > 1 ? `${index + 1} de ${total}` : null,
    onPage: (delta) => actions.pageAlert(delta),
  };
}

function sessionContent(snap: IslandSnapshot, actions: IslandActions): Content {
  const p = snap.primary;
  const showOpen = p !== null && (snap.face === 'surprised' || snap.face === 'happy' || snap.face === 'error');
  const resting = snap.face === 'idle' || snap.face === 'sleeping';
  return {
    tag: resting ? '' : (p?.project ?? 'Claude'),
    title: p?.title || DEFAULT_TITLE[snap.face],
    detail: p?.detail ?? '',
    buttons: showOpen
      ? [{ action: 'open', label: 'Abrir sessão', css: 'btn-open', run: () => actions.openSession(p.sessionId) }]
      : [],
    counter: null,
  };
}

function setText(island: HTMLElement, selector: string, text: string) {
  const el = island.querySelector<HTMLElement>(selector);
  if (el && el.textContent !== text) el.textContent = text;
}

function activeSource(snap: IslandSnapshot): Source | null {
  if (snap.face === 'idle' || snap.face === 'sleeping') return null;
  return snap.primary?.source ?? null;
}

function renderSource(island: HTMLElement, snap: IslandSnapshot) {
  const source = activeSource(snap);
  const badge = island.querySelector<HTMLElement>('.source')!;
  badge.hidden = source === null;
  if (source === null) delete badge.dataset.source;
  else badge.dataset.source = source;
  badge.classList.toggle('working', source !== null && snap.face === 'thinking');
  island.classList.toggle('has-source', source !== null);
}

function measure(island: HTMLElement, ui: UiState): { w: number; h: number } {
  if (ui.size === 'minimal' && island.classList.contains('has-source')) {
    island.style.height = '';
    return MINIMAL_WITH_SOURCE;
  }
  if (ui.size !== 'expanded') {
    island.style.height = '';
    return PILL_SIZE[ui.size];
  }
  const h = expandedHeight(island.querySelector<HTMLElement>('.info')!.offsetHeight);
  island.style.height = `${h}px`;
  return { w: PILL_SIZE.expanded.w, h };
}

function renderPager(island: HTMLElement, counterText: string | null, onPage: (delta: 1 | -1) => void) {
  const pagerSlot = island.querySelector<HTMLElement>('.pager-slot')!;
  if (counterText === null) {
    pagerSlot.replaceChildren();
    return;
  }
  const pager = document.createElement('div');
  pager.className = 'pager';
  const prev = document.createElement('button');
  prev.textContent = '‹';
  prev.addEventListener('click', () => onPage(-1));
  const counter = document.createElement('span');
  counter.className = 'counter';
  counter.textContent = counterText;
  const next = document.createElement('button');
  next.textContent = '›';
  next.addEventListener('click', () => onPage(1));
  pager.append(prev, counter, next);
  pagerSlot.replaceChildren(pager);
}

export function render(
  root: HTMLElement,
  snap: IslandSnapshot,
  ui: UiState,
  actions: IslandActions,
  themes: FaceThemes = CLASSIC_THEMES,
  extras: RenderExtras = {},
): { w: number; h: number } {
  currentActions = actions;
  const island = ensureIsland(root);
  island.classList.remove(...FACE_CLASSES, ...SIZE_CLASSES, ...THEME_CLASSES);
  island.classList.add(`s-${snap.face}`, ui.size, `t-${themes[snap.face]}`);

  const total = snap.decisions.length;
  const alerts = snap.alerts.length;
  const showPanel = total === 0 && alerts === 0 && ui.panel !== 'none' && ui.size === 'expanded';
  const alertIndex = Math.min(ui.alertIndex, alerts - 1);
  const content =
    total > 0
      ? decisionContent(snap.decisions[Math.min(ui.decisionIndex, total - 1)], Math.min(ui.decisionIndex, total - 1), total, actions)
      : alerts > 0
        ? alertContent(snap.alerts[alertIndex], alertIndex, alerts, actions, extras.now ?? new Date())
        : sessionContent(snap, actions);
  island.classList.toggle('alerting', total === 0 && alerts > 0);
  island.classList.toggle('showing-panel', showPanel);
  const slot = island.querySelector<HTMLElement>('.panel-slot')!;
  if (showPanel && ui.panel === 'usage') renderUsage(slot, extras.usage ?? null, extras.now ?? new Date(), () => actions.newSession());
  else if (showPanel) renderPanel(slot, ui, extras.tasks ?? [], actions, extras.today ?? ui.panelDate, extras.formError ?? '');
  else if (ui.panel !== 'form') slot.replaceChildren();
  const taskButton = island.querySelector<HTMLButtonElement>('.task-btn')!;
  taskButton.hidden = ui.size !== 'compact';
  island.querySelector<HTMLButtonElement>('.claude-btn')!.hidden = ui.size !== 'compact';
  taskButton.querySelector<HTMLElement>('.dot')!.hidden = !snap.overdue;

  setText(island, '.tag', content.tag);
  island.querySelector<HTMLElement>('.tag')!.hidden = content.tag === '';
  setText(island, '.title', content.title);
  setText(island, '.subtitle', content.subtitle ?? '');
  island.querySelector<HTMLElement>('.subtitle')!.hidden = !content.subtitle;
  setText(island, '.detail', content.detail);

  const actionsEl = island.querySelector<HTMLElement>('.actions')!;
  actionsEl.replaceChildren(
    ...content.buttons.map((b) => {
      const button = document.createElement('button');
      button.className = b.css;
      button.dataset.action = b.action;
      button.textContent = b.label;
      button.addEventListener('click', b.run);
      return button;
    }),
  );

  renderPager(island, content.counter, content.onPage ?? ((delta) => actions.page(delta)));
  renderSource(island, snap);
  return measure(island, ui);
}
