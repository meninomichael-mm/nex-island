import { describe, expect, it } from 'vitest';
import type { DecisionView, IslandSnapshot } from '../types';
import { hover, initialUiState, nextUiState, toggleSize, withDefaultSize } from './ui-state';

const decision = (id: string): DecisionView => ({
  id,
  sessionId: 's1',
  project: 'api-mate',
  toolName: 'Bash',
  summary: 'npm install',
  createdAt: 1,
});

const snap = (face: IslandSnapshot['face'], decisions: DecisionView[] = []): IslandSnapshot => ({
  face,
  primary: null,
  decisions,
  sessions: 1,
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

  it('starts compact', () => {
    expect(initialUiState()).toEqual({ size: 'compact', userSize: 'compact', decisionIndex: 0, hovering: false });
  });

  it('starts in the configured default size', () => {
    expect(initialUiState('minimal').size).toBe('minimal');
  });
});

describe('hover', () => {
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

describe('toggleSize', () => {
  it('expands and collapses back to the resting size', () => {
    const minimal = initialUiState('minimal');
    const expanded = toggleSize(minimal);
    expect(expanded.size).toBe('expanded');
    expect(toggleSize(expanded).size).toBe('minimal');
    expect(toggleSize({ ...expanded, hovering: true }).size).toBe('compact');
  });
});

describe('withDefaultSize', () => {
  it('applies a new default unless expanded', () => {
    expect(withDefaultSize(initialUiState('compact'), 'minimal').size).toBe('minimal');
    const expanded = { ...initialUiState('compact'), size: 'expanded' as const };
    const next = withDefaultSize(expanded, 'minimal');
    expect(next.size).toBe('expanded');
    expect(toggleSize(next).size).toBe('minimal');
  });
});
