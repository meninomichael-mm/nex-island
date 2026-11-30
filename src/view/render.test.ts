// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AlertView, DecisionView, IslandSnapshot, SessionView } from '../types';
import { render, type IslandActions } from './render';
import { initialUiState, PILL_SIZE, type UiState } from './ui-state';
import { CLASSIC_THEMES } from './themes';

const decision = (id: string, project = 'api-mate'): DecisionView => ({
  id,
  sessionId: `s-${id}`,
  project,
  toolName: 'Bash',
  summary: `cmd ${id}`,
  createdAt: 1,
});

const expanded: UiState = { ...initialUiState('compact'), size: 'expanded' };

function makeActions(): IslandActions {
  return {
    approve: vi.fn(),
    deny: vi.fn(),
    openSession: vi.fn(),
    page: vi.fn(),
    hover: vi.fn(),
    openTasks: vi.fn(),
    newSession: vi.fn(),
    showUsage: vi.fn(),
    confirmAlert: vi.fn(),
    snoozeAlert: vi.fn(),
    pageAlert: vi.fn(),
    shiftDay: vi.fn(),
    goToday: vi.fn(),
    newTask: vi.fn(),
    edit: vi.fn(),
    toggleDone: vi.fn(),
    close: vi.fn(),
    save: vi.fn(),
    cancel: vi.fn(),
    remove: vi.fn(),
  };
}

let root: HTMLElement;

beforeEach(() => {
  document.body.innerHTML = '<div id="root"></div>';
  root = document.getElementById('root')!;
});

afterEach(() => {
  vi.restoreAllMocks();
});

const contentHeight = (px: number) =>
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return this.classList.contains('info') ? px : 0;
  });

const claudeSession = (state: SessionView['state']): SessionView => ({
  sessionId: 's1',
  project: 'api-mate',
  state,
  source: 'claude',
  title: '',
  detail: '',
  updatedAt: 1,
});

const withSession = (face: SessionView['state'], source: SessionView['source'] = 'claude'): IslandSnapshot => ({
  face,
  primary: { ...claudeSession(face), source },
  decisions: [],
  sessions: 1, alerts: [], overdue: false
});

const badge = () => root.querySelector<HTMLElement>('.source')!;

const asking: IslandSnapshot = { face: 'surprised', primary: null, decisions: [decision('a')], sessions: 1, alerts: [], overdue: false };

const buttons = () => Array.from(root.querySelectorAll('.actions button')).map((b) => b.textContent);

describe('render', () => {
  it('renders counter "2 de 3" and pager only when more than one decision', () => {
    const snap: IslandSnapshot = {
      face: 'surprised',
      primary: null,
      decisions: [decision('a'), decision('b'), decision('c')],
      sessions: 3, alerts: [], overdue: false
    };
    render(root, snap, { ...expanded, decisionIndex: 1 }, makeActions());
    expect(root.querySelector('.counter')?.textContent).toBe('2 de 3');
    expect(root.querySelectorAll('.pager button')).toHaveLength(2);

    render(root, { ...snap, decisions: [decision('a')] }, expanded, makeActions());
    expect(root.querySelector('.counter')).toBeNull();
    expect(root.querySelector('.pager')).toBeNull();
  });

  it('approve button calls actions.approve with the shown decision id', () => {
    const actions = makeActions();
    const snap: IslandSnapshot = {
      face: 'surprised',
      primary: null,
      decisions: [decision('a'), decision('b', 'portal-mate')],
      sessions: 2, alerts: [], overdue: false
    };
    render(root, snap, { ...expanded, decisionIndex: 1 }, actions);
    expect(root.querySelector('.tag')?.textContent).toBe('portal-mate');
    expect(root.querySelector('.detail')?.textContent).toContain('cmd b');
    (root.querySelector('[data-action="approve"]') as HTMLButtonElement).click();
    expect(actions.approve).toHaveBeenCalledWith('b');
    expect(actions.openTasks).not.toHaveBeenCalled();
  });

  it('shows the tool as a subtitle above the readable text', () => {
    render(root, { ...asking, decisions: [{ ...decision('a'), toolName: 'mcp__jira__update_issue', summary: 'issue: MATE-1' }] }, expanded, makeActions());
    expect(root.querySelector<HTMLElement>('.subtitle')!.hidden).toBe(false);
    expect(root.querySelector('.subtitle')!.textContent).toBe('jira · update_issue');
    expect(root.querySelector('.detail')!.textContent).toBe('issue: MATE-1');
    render(root, asking, expanded, makeActions());
    expect(root.querySelector('.subtitle')!.textContent).toBe('Bash');
    render(root, withSession('thinking'), expanded, makeActions());
    expect(root.querySelector<HTMLElement>('.subtitle')!.hidden).toBe(true);
  });

  it('surprised without decisions shows only Abrir sessão', () => {
    const actions = makeActions();
    const snap: IslandSnapshot = {
      face: 'surprised',
      primary: {
        sessionId: 's1',
        project: 'api-store',
        state: 'surprised',
        source: 'claude',
        title: 'Preciso de você',
        detail: 'Claude is waiting for your input',
        updatedAt: 1,
      },
      decisions: [],
      sessions: 1, alerts: [], overdue: false
    };
    render(root, snap, expanded, actions);
    expect(buttons()).toEqual(['Abrir sessão']);
    (root.querySelector('[data-action="open"]') as HTMLButtonElement).click();
    expect(actions.openSession).toHaveBeenCalledWith('s1');
  });

  it('idle snapshot with no sessions shows "Tudo tranquilo" and class s-idle', () => {
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false }, expanded, makeActions());
    const island = root.querySelector('.island')!;
    expect(island.classList.contains('s-idle')).toBe(true);
    expect(island.classList.contains('expanded')).toBe(true);
    expect(root.querySelector('.title')?.textContent).toBe('Tudo tranquilo');
    expect(buttons()).toEqual([]);
  });

  it('hides the project tag while idle or sleeping and shows it while working', () => {
    const session = { sessionId: 's1', project: 'api-mate', source: 'claude' as const, title: '', detail: '', updatedAt: 1 };
    const tag = () => root.querySelector<HTMLElement>('.tag')!;
    render(root, { face: 'idle', primary: { ...session, state: 'idle' }, decisions: [], sessions: 1, alerts: [], overdue: false }, expanded, makeActions());
    expect(tag().textContent).toBe('');
    expect(tag().hidden).toBe(true);
    render(root, { face: 'sleeping', primary: { ...session, state: 'idle' }, decisions: [], sessions: 1, alerts: [], overdue: false }, expanded, makeActions());
    expect(tag().hidden).toBe(true);
    render(root, { face: 'thinking', primary: { ...session, state: 'thinking' }, decisions: [], sessions: 1, alerts: [], overdue: false }, expanded, makeActions());
    expect(tag().textContent).toBe('api-mate');
    expect(tag().hidden).toBe(false);
  });

  it('keeps the same face element across renders so animations are not restarted', () => {
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false }, expanded, makeActions());
    const face = root.querySelector('.face');
    render(root, { face: 'thinking', primary: null, decisions: [], sessions: 1, alerts: [], overdue: false }, expanded, makeActions());
    expect(root.querySelector('.face')).toBe(face);
    expect(root.querySelector('.island')!.classList.contains('s-thinking')).toBe(true);
    expect(root.querySelector('.island')!.classList.contains('s-idle')).toBe(false);
  });

  it('reports hover enter and leave on the island', () => {
    const actions = makeActions();
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false }, expanded, actions);
    const island = root.querySelector('.island')!;
    island.dispatchEvent(new MouseEvent('mouseenter'));
    island.dispatchEvent(new MouseEvent('mouseleave'));
    expect(actions.hover).toHaveBeenNthCalledWith(1, true);
    expect(actions.hover).toHaveBeenNthCalledWith(2, false);
  });

  it('wraps the island in a shell with two notch ears', () => {
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false }, expanded, makeActions());
    const shell = root.querySelector('.shell')!;
    expect(shell.querySelector('.island')).not.toBeNull();
    expect(shell.querySelectorAll('.ear')).toHaveLength(2);
  });

  it('grows the expanded island to fit its content and reports the size', () => {
    contentHeight(200);
    expect(render(root, asking, expanded, makeActions())).toEqual({ w: 440, h: 236 });
    expect(root.querySelector<HTMLElement>('.island')!.style.height).toBe('236px');
  });

  it('never shrinks the expanded island below its base height', () => {
    contentHeight(40);
    expect(render(root, asking, expanded, makeActions())).toEqual(PILL_SIZE.expanded);
  });

  it('caps the expanded height so long text scrolls', () => {
    contentHeight(900);
    expect(render(root, asking, expanded, makeActions())).toEqual({ w: 440, h: 300 });
  });

  it('uses the fixed pill size outside the expanded view', () => {
    contentHeight(200);
    render(root, asking, expanded, makeActions());
    const compact: UiState = { ...expanded, size: 'compact' };
    expect(render(root, asking, compact, makeActions())).toEqual(PILL_SIZE.compact);
    expect(root.querySelector<HTMLElement>('.island')!.style.height).toBe('');
  });

  it('animates the claude badge while claude is working', () => {
    render(root, withSession('thinking'), expanded, makeActions());
    expect(badge().hidden).toBe(false);
    expect(badge().dataset.source).toBe('claude');
    expect(badge().classList.contains('working')).toBe(true);
  });

  it('keeps the badge still in other active states', () => {
    for (const face of ['surprised', 'happy', 'error'] as const) {
      render(root, withSession(face), expanded, makeActions());
      expect(badge().hidden).toBe(false);
      expect(badge().classList.contains('working')).toBe(false);
    }
  });

  it('hides the badge when resting, without a session or without a source', () => {
    render(root, withSession('idle'), expanded, makeActions());
    expect(badge().hidden).toBe(true);
    render(root, withSession('sleeping'), expanded, makeActions());
    expect(badge().hidden).toBe(true);
    render(root, { face: 'thinking', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false }, expanded, makeActions());
    expect(badge().hidden).toBe(true);
    render(root, withSession('error', null), expanded, makeActions());
    expect(badge().hidden).toBe(true);
  });

  it('widens the minimal island to fit the badge', () => {
    const minimal: UiState = { ...expanded, size: 'minimal', userSize: 'minimal' };
    expect(render(root, withSession('thinking'), minimal, makeActions())).toEqual({ w: 84, h: 30 });
    expect(root.querySelector('.island')!.classList.contains('has-source')).toBe(true);
    expect(render(root, withSession('idle'), minimal, makeActions())).toEqual(PILL_SIZE.minimal);
    expect(root.querySelector('.island')!.classList.contains('has-source')).toBe(false);
  });

  it('applies the theme chosen for the current face', () => {
    render(root, withSession('thinking'), expanded, makeActions(), { ...CLASSIC_THEMES, thinking: 'xmas' });
    expect(root.querySelector('.island')!.classList.contains('t-xmas')).toBe(true);
  });

  it('applies an anime theme', () => {
    render(root, withSession('thinking'), expanded, makeActions(), { ...CLASSIC_THEMES, thinking: 'douma' });
    expect(root.querySelector('.island')!.classList.contains('t-douma')).toBe(true);
  });

  it('swaps the theme class when the face changes', () => {
    const themes = { ...CLASSIC_THEMES, thinking: 'xmas' as const, happy: 'cat' as const };
    render(root, withSession('thinking'), expanded, makeActions(), themes);
    render(root, withSession('happy'), expanded, makeActions(), themes);
    const island = root.querySelector('.island')!;
    expect(island.classList.contains('t-cat')).toBe(true);
    expect(island.classList.contains('t-xmas')).toBe(false);
  });

  it('defaults to the classic theme', () => {
    render(root, withSession('thinking'), expanded, makeActions());
    expect(root.querySelector('.island')!.classList.contains('t-classic')).toBe(true);
  });

  it('has the theme decorations inside the scaled face', () => {
    render(root, withSession('idle'), expanded, makeActions());
    expect(root.querySelectorAll('.face-inner .deco.head')).toHaveLength(2);
    expect(root.querySelector('.face-inner .deco.hat')).not.toBeNull();
    expect(root.querySelector('.island > .deco.fx')).not.toBeNull();
  });

  it('click on body does nothing', () => {
    const actions = makeActions();
    render(root, idle, compact, actions);
    (root.querySelector('.island') as HTMLElement).click();
    expect(actions.openTasks).not.toHaveBeenCalled();
    expect(actions.approve).not.toHaveBeenCalled();
  });
});

const idle: IslandSnapshot = { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false };
const compact: UiState = initialUiState('compact');
const alertView = (taskId: string, time = '16:00'): AlertView => ({
  taskId,
  title: `Reunião ${taskId}`,
  description: 'Checklist com infra',
  date: '2026-11-26',
  time,
  dueAt: `2026-11-26T${time}`,
  alertAt: '2026-11-26T15:55',
});
const alerting = (...alerts: AlertView[]): IslandSnapshot => ({ ...idle, face: 'surprised', alerts });
const taskButton = () => root.querySelector<HTMLButtonElement>('[data-action="tasks"]')!;

describe('tasks button', () => {
  it('compact shows tasks button', () => {
    const actions = makeActions();
    render(root, idle, compact, actions);
    expect(taskButton().hidden).toBe(false);
    expect(taskButton().title).toBe('Tarefas');
    taskButton().click();
    expect(actions.openTasks).toHaveBeenCalledTimes(1);
  });

  it('minimal hides tasks button', () => {
    render(root, idle, initialUiState('minimal'), makeActions());
    expect(taskButton().hidden).toBe(true);
    render(root, idle, expanded, makeActions());
    expect(taskButton().hidden).toBe(true);
  });

  it('overdue shows dot', () => {
    render(root, idle, compact, makeActions());
    expect(taskButton().querySelector<HTMLElement>('.dot')!.hidden).toBe(true);
    render(root, { ...idle, overdue: true }, compact, makeActions());
    expect(taskButton().querySelector<HTMLElement>('.dot')!.hidden).toBe(false);
  });
});

describe('alert card', () => {
  const at = (h: number, m: number, s = 0) => new Date(2026, 10, 26, h, m, s);
  const tag = () => root.querySelector('.tag')!.textContent;

  it('alert card shows copy and buttons', () => {
    const actions = makeActions();
    render(root, alerting(alertView('a')), expanded, actions, CLASSIC_THEMES, { now: at(15, 55) });
    expect(tag()).toBe('EM 5 MIN · 16:00');
    expect(root.querySelector('.title')!.textContent).toBe('Reunião a');
    expect(root.querySelector('.detail')!.textContent).toBe('Checklist com infra');
    expect(buttons()).toEqual(['Depois', 'Confirmar']);
    root.querySelector<HTMLButtonElement>('[data-action="snooze"]')!.click();
    root.querySelector<HTMLButtonElement>('[data-action="confirm"]')!.click();
    expect(actions.snoozeAlert).toHaveBeenCalledWith('a');
    expect(actions.confirmAlert).toHaveBeenCalledWith('a');
    expect(root.querySelector('.island')!.classList.contains('alerting')).toBe(true);
  });

  it('alert tag says now and late', () => {
    render(root, alerting(alertView('a')), expanded, makeActions(), CLASSIC_THEMES, { now: at(16, 0, 30) });
    expect(tag()).toBe('AGORA · 16:00');
    render(root, alerting(alertView('a')), expanded, makeActions(), CLASSIC_THEMES, { now: at(16, 2) });
    expect(tag()).toBe('ATRASADA · 16:00');
    render(root, alerting(alertView('a')), expanded, makeActions(), CLASSIC_THEMES, { now: at(15, 59, 1) });
    expect(tag()).toBe('EM 1 MIN · 16:00');
  });

  it('decision wins over alert', () => {
    render(root, { ...asking, alerts: [alertView('a')] }, expanded, makeActions());
    expect(buttons()).toEqual(['Aprovar', 'Negar', 'Abrir sessão']);
  });

  it('alert pager counts', () => {
    const actions = makeActions();
    render(root, alerting(alertView('a'), alertView('b')), { ...expanded, alertIndex: 1 }, actions, CLASSIC_THEMES, { now: at(15, 55) });
    expect(root.querySelector('.counter')!.textContent).toBe('2 de 2');
    expect(root.querySelector('.title')!.textContent).toBe('Reunião b');
    root.querySelector<HTMLButtonElement>('.pager button')!.click();
    expect(actions.pageAlert).toHaveBeenCalledWith(-1);
    expect(actions.page).not.toHaveBeenCalled();
  });

  it('alert wins over the open panel', () => {
    render(root, alerting(alertView('a')), { ...expanded, panel: 'list', panelDate: '2026-11-26' }, makeActions(), CLASSIC_THEMES, { now: at(15, 55) });
    expect(root.querySelector('.island')!.classList.contains('showing-panel')).toBe(false);
    expect(buttons()).toEqual(['Depois', 'Confirmar']);
  });

  it('an alert over the form keeps what was typed', () => {
    const form = { ...expanded, panel: 'form' as const, panelDate: '2026-11-26' };
    render(root, idle, form, makeActions(), CLASSIC_THEMES, { tasks: [], today: '2026-11-26' });
    root.querySelector<HTMLInputElement>('[name="title"]')!.value = 'Digitando';
    render(root, alerting(alertView('a')), form, makeActions(), CLASSIC_THEMES, { now: at(15, 55) });
    render(root, idle, form, makeActions(), CLASSIC_THEMES, { tasks: [], today: '2026-11-26' });
    expect(root.querySelector<HTMLInputElement>('[name="title"]')!.value).toBe('Digitando');
  });

  it('open panel replaces the session content', () => {
    render(root, idle, { ...expanded, panel: 'list', panelDate: '2026-11-26' }, makeActions(), CLASSIC_THEMES, { tasks: [], today: '2026-11-26' });
    expect(root.querySelector('.island')!.classList.contains('showing-panel')).toBe(true);
    expect(root.querySelector('.panel-slot')).not.toBeNull();
  });
});

describe('claude button', () => {
  const compact = initialUiState('compact');
  const idle: IslandSnapshot = { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false };
  const usage = { status: 'ok' as const, session: { percent: 36, resets_at: null }, weekly: { percent: 6, resets_at: null } };

  it('sits before the tasks button and shows only in compact', () => {
    render(root, idle, compact, makeActions());
    const btn = root.querySelector<HTMLButtonElement>('.claude-btn')!;
    expect(btn.nextElementSibling!.classList.contains('task-btn')).toBe(true);
    expect(btn.parentElement!.classList.contains('btn-stack')).toBe(true);
    expect(btn.hidden).toBe(false);
    render(root, idle, expanded, makeActions());
    expect(btn.hidden).toBe(true);
  });

  it('opens a new session when clicked right after the mouse enters', () => {
    vi.useFakeTimers();
    const actions = makeActions();
    render(root, idle, compact, actions);
    const btn = root.querySelector<HTMLButtonElement>('.claude-btn')!;
    btn.dispatchEvent(new MouseEvent('mouseenter'));
    vi.advanceTimersByTime(150);
    btn.click();
    vi.advanceTimersByTime(1000);
    expect(actions.newSession).toHaveBeenCalled();
    expect(actions.showUsage).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it('shows usage only after the mouse rests on the button', () => {
    vi.useFakeTimers();
    const actions = makeActions();
    render(root, idle, compact, actions);
    const btn = root.querySelector<HTMLButtonElement>('.claude-btn')!;
    btn.dispatchEvent(new MouseEvent('mouseenter'));
    vi.advanceTimersByTime(399);
    expect(actions.showUsage).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(actions.showUsage).toHaveBeenCalled();
    vi.useRealTimers();
  });

  it('does not show usage when the mouse passes over the button', () => {
    vi.useFakeTimers();
    const actions = makeActions();
    render(root, idle, compact, actions);
    const btn = root.querySelector<HTMLButtonElement>('.claude-btn')!;
    btn.dispatchEvent(new MouseEvent('mouseenter'));
    btn.dispatchEvent(new MouseEvent('mouseleave'));
    vi.advanceTimersByTime(1000);
    expect(actions.showUsage).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it('offers a new session from the usage panel', () => {
    const actions = makeActions();
    render(root, idle, { ...expanded, panel: 'usage' }, actions, CLASSIC_THEMES, { usage });
    root.querySelector<HTMLButtonElement>('.usage [data-action="new-session"]')!.click();
    expect(actions.newSession).toHaveBeenCalled();
  });

  it('renders the usage panel in the expanded island', () => {
    render(root, idle, { ...expanded, panel: 'usage' }, makeActions(), CLASSIC_THEMES, { usage });
    expect(root.querySelector('.panel-slot .usage')!.textContent).toContain('Uso do Claude');
  });

  it('shows a pending decision instead of the usage panel', () => {
    render(root, asking, { ...expanded, panel: 'usage' }, makeActions(), CLASSIC_THEMES, { usage });
    expect(root.querySelector('.panel-slot .usage')).toBeNull();
    expect(buttons()).toContain('Aprovar');
  });
});
