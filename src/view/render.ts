import type { DecisionView, Face, FaceThemes, IslandSnapshot, Source } from '../types';
import { CLASSIC_THEMES, THEMES } from './themes';
import { expandedHeight, MINIMAL_WITH_SOURCE, PILL_SIZE, type UiState } from './ui-state';

export interface IslandActions {
  approve(id: string): void;
  deny(id: string): void;
  openSession(sessionId: string): void;
  toggleSize(): void;
  page(delta: 1 | -1): void;
  hover(inside: boolean): void;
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
  detail: string;
  buttons: { action: string; label: string; css: string; run: () => void }[];
  counter: string | null;
}

const FACE_MARKUP =
  '<div class="face"><div class="face-inner"><div class="eye"></div><div class="eye"></div>' +
  '<div class="mouth"></div><span class="zz">z</span>' +
  '<i class="deco head head-l"></i><i class="deco head head-r"></i><i class="deco hat"></i></div></div>' +
  '<span class="source" hidden></span>' +
  '<div class="info"><div class="headline"><span class="tag"></span> <span class="title"></span></div>' +
  '<div class="detail"></div><div class="actions"></div><div class="pager-slot"></div></div>' +
  '<i class="deco fx"></i>';

let currentActions: IslandActions | null = null;

function ensureIsland(root: HTMLElement): HTMLElement {
  let island = root.querySelector<HTMLElement>('.island');
  if (island) return island;
  island = document.createElement('div');
  island.className = 'island';
  island.innerHTML = FACE_MARKUP;
  island.addEventListener('click', (event) => {
    if ((event.target as HTMLElement).closest('button')) return;
    currentActions?.toggleSize();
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

function decisionContent(d: DecisionView, index: number, total: number, actions: IslandActions): Content {
  return {
    tag: d.project,
    title: DEFAULT_TITLE.surprised,
    detail: `${d.toolName}: ${d.summary}`,
    buttons: [
      { action: 'approve', label: 'Aprovar', css: 'btn-ok', run: () => actions.approve(d.id) },
      { action: 'deny', label: 'Negar', css: 'btn-no', run: () => actions.deny(d.id) },
      { action: 'open', label: 'Abrir sessão', css: 'btn-open', run: () => actions.openSession(d.sessionId) },
    ],
    counter: total > 1 ? `${index + 1} de ${total}` : null,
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

function renderPager(island: HTMLElement, counterText: string | null, actions: IslandActions) {
  const pagerSlot = island.querySelector<HTMLElement>('.pager-slot')!;
  if (counterText === null) {
    pagerSlot.replaceChildren();
    return;
  }
  const pager = document.createElement('div');
  pager.className = 'pager';
  const prev = document.createElement('button');
  prev.textContent = '‹';
  prev.addEventListener('click', () => actions.page(-1));
  const counter = document.createElement('span');
  counter.className = 'counter';
  counter.textContent = counterText;
  const next = document.createElement('button');
  next.textContent = '›';
  next.addEventListener('click', () => actions.page(1));
  pager.append(prev, counter, next);
  pagerSlot.replaceChildren(pager);
}

export function render(
  root: HTMLElement,
  snap: IslandSnapshot,
  ui: UiState,
  actions: IslandActions,
  themes: FaceThemes = CLASSIC_THEMES,
): { w: number; h: number } {
  currentActions = actions;
  const island = ensureIsland(root);
  island.classList.remove(...FACE_CLASSES, ...SIZE_CLASSES, ...THEME_CLASSES);
  island.classList.add(`s-${snap.face}`, ui.size, `t-${themes[snap.face]}`);

  const total = snap.decisions.length;
  const content =
    total > 0
      ? decisionContent(snap.decisions[Math.min(ui.decisionIndex, total - 1)], Math.min(ui.decisionIndex, total - 1), total, actions)
      : sessionContent(snap, actions);

  setText(island, '.tag', content.tag);
  island.querySelector<HTMLElement>('.tag')!.hidden = content.tag === '';
  setText(island, '.title', content.title);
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

  renderPager(island, content.counter, actions);
  renderSource(island, snap);
  return measure(island, ui);
}
