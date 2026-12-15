import { describe, expect, it } from 'vitest';
import type { AlertView, DecisionView, IslandSnapshot, Task } from '../types';
import * as uiState from './ui-state';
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
  settle,
  SIZE_TRANSITION_MS,
  WINDOW_SHRINK_DELAY_MS,
  shiftDay,
  withDefaultSize,
} from './ui-state';

const decision = (id: string): DecisionView => ({
  id,
  sessionId: 's1',
  project: 'api-orders',
  toolName: 'Bash',
  summary: 'npm install',
  createdAt: 1,
});

const alert = (taskId: string): AlertView => ({
  taskId,
  title: 'Reunião',
  description: '',
  date: '2026-11-26',
  time: '16:00',
  dueAt: '2026-11-26T16:00',
  alertAt: '2026-11-26T15:55',
});

const task: Task = {
  id: 't1',
  title: 'Reunião',
  description: '',
  date: '2026-11-26',
  time: '16:00',
  leadMinutes: 5,
  source: 'manual',
  doneAt: null,
  alertAckAt: null,
  createdAt: 1,
};

const snap = (face: IslandSnapshot['face'], decisions: DecisionView[] = [], alerts: AlertView[] = []): IslandSnapshot => ({
  face,
  primary: null,
  decisions,
  sessions: 1,
  alerts,
  overdue: false,
});

describe('nextUiState', () => {
  it('surprised snapshot auto-expands and restores user size after', () => {
    const start = { ...initialUiState(), size: 'minimal' as const, userSize: 'minimal' as const };
    const expanded = nextUiState(start, snap('idle'), snap('surprised', [decision('a')]));
    expect(expanded.size).toBe('expanded');
    expect(expanded.userSize).toBe('minimal');
    const restored = nextUiState(expanded, snap('surprised', [decision('a')]), snap('thinking'));
    expect(restored.size).toBe('minimal');
  });

  it('decision index is clamped when a decision disappears', () => {
    const state = { ...initialUiState(), decisionIndex: 2 };
    const next = nextUiState(
      state,
      snap('surprised', [decision('a'), decision('b'), decision('c')]),
      snap('surprised', [decision('a'), decision('b')]),
    );
    expect(next.decisionIndex).toBe(1);
    const none = nextUiState(next, snap('surprised', [decision('a')]), snap('idle'));
    expect(none.decisionIndex).toBe(0);
  });

  it('alert forces expanded and restores the panel after', () => {
    const list = openPanel(initialUiState('minimal'), '2026-11-26');
    const alerted = nextUiState(list, snap('idle'), snap('surprised', [], [alert('a'), alert('b')]));
    expect(alerted.size).toBe('expanded');
    expect(alerted.panel).toBe('list');
    const clamped = nextUiState({ ...alerted, alertIndex: 1 }, null, snap('surprised', [], [alert('a')]));
    expect(clamped.alertIndex).toBe(0);
    const gone = nextUiState(clamped, null, snap('idle'));
    expect(gone.size).toBe('expanded');
    expect(gone.panel).toBe('list');
    expect(nextUiState(closePanel(gone), null, snap('idle')).size).toBe('minimal');
  });

  it('keeps showing the same alert when a new one sorts ahead', () => {
    const viewing = { ...initialUiState(), alertIndex: 1 };
    const before = snap('surprised', [], [alert('a'), alert('b')]);
    const after = snap('surprised', [], [alert('new'), alert('a'), alert('b')]);
    expect(nextUiState(viewing, before, after).alertIndex).toBe(2);
    expect(nextUiState(viewing, before, snap('surprised', [], [alert('a')])).alertIndex).toBe(0);
  });

  it('starts compact with no panel', () => {
    expect(initialUiState()).toEqual({
      size: 'compact',
      userSize: 'compact',
      decisionIndex: 0,
      hovering: false,
      panel: 'none',
      panelDate: '',
      editing: null,
      alertIndex: 0,
    });
  });

  it('starts in the configured default size', () => {
    expect(initialUiState('minimal').size).toBe('minimal');
  });
});

describe('panel', () => {
  it('click no longer expands', () => {
    expect('toggleSize' in uiState).toBe(false);
  });

  it('opens the list on today', () => {
    const ui = openPanel(initialUiState('minimal'), '2026-11-26');
    expect(ui.panel).toBe('list');
    expect(ui.panelDate).toBe('2026-11-26');
    expect(ui.size).toBe('expanded');
  });

  it('form returns to the list', () => {
    const list = openPanel(initialUiState(), '2026-11-26');
    const form = openForm(list, task);
    expect(form.panel).toBe('form');
    expect(form.editing).toEqual(task);
    const back = closeForm(form);
    expect(back.panel).toBe('list');
    expect(back.editing).toBeNull();
  });

  it('closing the panel goes back to the resting size', () => {
    const closed = closePanel(openPanel(initialUiState('compact'), '2026-11-26'));
    expect(closed.panel).toBe('none');
    expect(closed.size).toBe('compact');
  });

  it('shift day crosses month and year', () => {
    const ui = openPanel(initialUiState(), '2026-11-30');
    expect(shiftDay(ui, 1).panelDate).toBe('2026-12-01');
    expect(shiftDay({ ...ui, panelDate: '2027-01-01' }, -1).panelDate).toBe('2026-12-31');
    expect(goToday(shiftDay(ui, 1), '2026-11-30').panelDate).toBe('2026-11-30');
  });

  it('mouse leave does not close the form', () => {
    const list = openPanel(initialUiState(), '2026-11-26');
    expect(leaveTimeout(list, snap('idle'))).toBe(true);
    expect(leaveTimeout(openForm(list, null), snap('idle'))).toBe(false);
    expect(leaveTimeout(list, snap('surprised', [], [alert('a')]))).toBe(false);
    expect(leaveTimeout(initialUiState(), snap('idle'))).toBe(false);
  });

  it('hover keeps the panel open', () => {
    const list = openPanel(initialUiState('minimal'), '2026-11-26');
    expect(hover(list, false).size).toBe('expanded');
    expect(hover(list, false).panel).toBe('list');
  });

  it('settle keeps a decision expanded after the panel closes', () => {
    const list = openPanel(initialUiState('minimal'), '2026-11-26');
    expect(settle(closePanel(list), snap('surprised', [decision('a')])).size).toBe('expanded');
  });
});

describe('needsClock', () => {
  it('ticks only while an alert is on screen', () => {
    expect(needsClock(snap('surprised', [], [alert('a')]))).toBe(true);
    expect(needsClock(snap('idle'))).toBe(false);
  });
});

describe('hover', () => {
  it('keeps the native window large until the 800 ms size transition completes', () => {
    expect(SIZE_TRANSITION_MS).toBe(800);
    expect(WINDOW_SHRINK_DELAY_MS).toBeGreaterThan(SIZE_TRANSITION_MS);
  });

  it('opens compact while hovering a minimal island and closes on leave', () => {
    const entered = hover(initialUiState('minimal'), true);
    expect(entered.size).toBe('compact');
    expect(hover(entered, false).size).toBe('minimal');
  });

  it('does not change a compact or expanded island', () => {
    expect(hover(initialUiState('compact'), true).size).toBe('compact');
    const expanded = { ...initialUiState('minimal'), size: 'expanded' as const };
    expect(hover(expanded, true).size).toBe('expanded');
    expect(hover(expanded, false).size).toBe('expanded');
  });
});

describe('withDefaultSize', () => {
  it('applies a new default unless expanded', () => {
    expect(withDefaultSize(initialUiState('compact'), 'minimal').size).toBe('minimal');
    const expanded = { ...initialUiState('compact'), size: 'expanded' as const };
    const next = withDefaultSize(expanded, 'minimal');
    expect(next.size).toBe('expanded');
    expect(settle(next, snap('idle')).size).toBe('minimal');
  });
});

describe('usage panel', () => {
  const compact = initialUiState('compact');

  it('expands the island when the usage panel opens', () => {
    const next = openUsage(compact);
    expect(next.panel).toBe('usage');
    expect(next.size).toBe('expanded');
  });

  it('does not replace the tasks panel', () => {
    const list = openPanel(compact, '2026-11-30');
    expect(openUsage(list)).toEqual(list);
  });

  it('closes when the mouse leaves the island', () => {
    const open = hover(openUsage(compact), true);
    const left = hover(open, false);
    expect(left.panel).toBe('none');
    expect(left.size).toBe('compact');
  });

  it('stays expanded for a pending decision when the mouse leaves the usage panel', () => {
    const asking: IslandSnapshot = { face: 'surprised', primary: null, decisions: [decision('a')], sessions: 1, alerts: [], overdue: false };
    const left = hover(openUsage(compact), false, asking);
    expect(left.panel).toBe('none');
    expect(left.size).toBe('expanded');
  });

  it('keeps the tasks panel open when the mouse leaves', () => {
    const list = openPanel(compact, '2026-11-30');
    expect(hover(list, false).panel).toBe('list');
  });
});

describe('pill sizes', () => {
  it('grows only sideways from minimal to compact', () => {
    expect(uiState.PILL_SIZE.compact.h).toBe(uiState.PILL_SIZE.minimal.h);
    expect(uiState.PILL_SIZE.compact.w).toBeGreaterThan(uiState.PILL_SIZE.minimal.w);
  });
});
