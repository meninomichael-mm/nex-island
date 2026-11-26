// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { DecisionView, IslandSnapshot, SessionView } from '../types';
import { render, type IslandActions } from './render';
import { PILL_SIZE, type UiState } from './ui-state';
import { CLASSIC_THEMES } from './themes';

const decision = (id: string, project = 'api-mate'): DecisionView => ({
  id,
  sessionId: `s-${id}`,
  project,
  toolName: 'Bash',
  summary: `cmd ${id}`,
  createdAt: 1,
});

const expanded: UiState = { size: 'expanded', userSize: 'compact', decisionIndex: 0, hovering: false };

function makeActions(): IslandActions {
  return {
    approve: vi.fn(),
    deny: vi.fn(),
    openSession: vi.fn(),
    toggleSize: vi.fn(),
    page: vi.fn(),
    hover: vi.fn(),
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
  sessions: 1,
});

const badge = () => root.querySelector<HTMLElement>('.source')!;

const asking: IslandSnapshot = { face: 'surprised', primary: null, decisions: [decision('a')], sessions: 1 };

const buttons = () => Array.from(root.querySelectorAll('.actions button')).map((b) => b.textContent);

describe('render', () => {
  it('renders counter "2 de 3" and pager only when more than one decision', () => {
    const snap: IslandSnapshot = {
      face: 'surprised',
      primary: null,
      decisions: [decision('a'), decision('b'), decision('c')],
      sessions: 3,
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
      sessions: 2,
    };
    render(root, snap, { ...expanded, decisionIndex: 1 }, actions);
    expect(root.querySelector('.tag')?.textContent).toBe('portal-mate');
    expect(root.querySelector('.detail')?.textContent).toContain('cmd b');
    (root.querySelector('[data-action="approve"]') as HTMLButtonElement).click();
    expect(actions.approve).toHaveBeenCalledWith('b');
    expect(actions.toggleSize).not.toHaveBeenCalled();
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
      sessions: 1,
    };
    render(root, snap, expanded, actions);
    expect(buttons()).toEqual(['Abrir sessão']);
    (root.querySelector('[data-action="open"]') as HTMLButtonElement).click();
    expect(actions.openSession).toHaveBeenCalledWith('s1');
  });

  it('idle snapshot with no sessions shows "Tudo tranquilo" and class s-idle', () => {
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0 }, expanded, makeActions());
    const island = root.querySelector('.island')!;
    expect(island.classList.contains('s-idle')).toBe(true);
    expect(island.classList.contains('expanded')).toBe(true);
    expect(root.querySelector('.title')?.textContent).toBe('Tudo tranquilo');
    expect(buttons()).toEqual([]);
  });

  it('hides the project tag while idle or sleeping and shows it while working', () => {
    const session = { sessionId: 's1', project: 'api-mate', source: 'claude' as const, title: '', detail: '', updatedAt: 1 };
    const tag = () => root.querySelector<HTMLElement>('.tag')!;
    render(root, { face: 'idle', primary: { ...session, state: 'idle' }, decisions: [], sessions: 1 }, expanded, makeActions());
    expect(tag().textContent).toBe('');
    expect(tag().hidden).toBe(true);
    render(root, { face: 'sleeping', primary: { ...session, state: 'idle' }, decisions: [], sessions: 1 }, expanded, makeActions());
    expect(tag().hidden).toBe(true);
    render(root, { face: 'thinking', primary: { ...session, state: 'thinking' }, decisions: [], sessions: 1 }, expanded, makeActions());
    expect(tag().textContent).toBe('api-mate');
    expect(tag().hidden).toBe(false);
  });

  it('keeps the same face element across renders so animations are not restarted', () => {
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0 }, expanded, makeActions());
    const face = root.querySelector('.face');
    render(root, { face: 'thinking', primary: null, decisions: [], sessions: 1 }, expanded, makeActions());
    expect(root.querySelector('.face')).toBe(face);
    expect(root.querySelector('.island')!.classList.contains('s-thinking')).toBe(true);
    expect(root.querySelector('.island')!.classList.contains('s-idle')).toBe(false);
  });

  it('reports hover enter and leave on the island', () => {
    const actions = makeActions();
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0 }, expanded, actions);
    const island = root.querySelector('.island')!;
    island.dispatchEvent(new MouseEvent('mouseenter'));
    island.dispatchEvent(new MouseEvent('mouseleave'));
    expect(actions.hover).toHaveBeenNthCalledWith(1, true);
    expect(actions.hover).toHaveBeenNthCalledWith(2, false);
  });

  it('wraps the island in a shell with two notch ears', () => {
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0 }, expanded, makeActions());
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
    render(root, { face: 'thinking', primary: null, decisions: [], sessions: 0 }, expanded, makeActions());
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

  it('clicking the island body toggles size', () => {
    const actions = makeActions();
    render(root, { face: 'idle', primary: null, decisions: [], sessions: 0 }, expanded, actions);
    (root.querySelector('.island') as HTMLElement).click();
    expect(actions.toggleSize).toHaveBeenCalledTimes(1);
  });
});
