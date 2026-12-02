import type { IslandSnapshot, Task } from '../types';

export type Size = 'minimal' | 'compact' | 'expanded';
export type RestingSize = Exclude<Size, 'expanded'>;
export type Panel = 'none' | 'list' | 'form' | 'usage';

export interface UiState {
  size: Size;
  userSize: RestingSize;
  decisionIndex: number;
  hovering: boolean;
  panel: Panel;
  panelDate: string;
  editing: Task | null;
  alertIndex: number;
}

export const PILL_SIZE: Record<Size, { w: number; h: number }> = {
  minimal: { w: 58, h: 30 },
  compact: { w: 300, h: 30 },
  expanded: { w: 440, h: 150 },
};

export const MINIMAL_WITH_SOURCE = { w: 84, h: 30 };

export const PANEL_LEAVE_MS = 3000;
export const SIZE_TRANSITION_MS = 800;
export const WINDOW_SHRINK_DELAY_MS = SIZE_TRANSITION_MS + 100;

const EXPANDED_PAD_Y = 36;
const EXPANDED_MAX_H = 300;

export function expandedHeight(contentHeight: number): number {
  return Math.min(EXPANDED_MAX_H, Math.max(PILL_SIZE.expanded.h, Math.ceil(contentHeight) + EXPANDED_PAD_Y));
}

export function initialUiState(defaultSize: RestingSize = 'compact'): UiState {
  return {
    size: defaultSize,
    userSize: defaultSize,
    decisionIndex: 0,
    hovering: false,
    panel: 'none',
    panelDate: '',
    editing: null,
    alertIndex: 0,
  };
}

function restingSize(ui: UiState): RestingSize {
  return ui.userSize === 'minimal' && ui.hovering ? 'compact' : ui.userSize;
}

function needsExpanded(ui: UiState, snap: IslandSnapshot | null): boolean {
  return ui.panel !== 'none' || (snap !== null && (snap.decisions.length > 0 || snap.alerts.length > 0));
}

export function settle(ui: UiState, snap: IslandSnapshot | null): UiState {
  const clamp = (i: number, n: number) => Math.min(i, Math.max(0, n - 1));
  return {
    ...ui,
    size: needsExpanded(ui, snap) ? 'expanded' : restingSize(ui),
    decisionIndex: clamp(ui.decisionIndex, snap?.decisions.length ?? 0),
    alertIndex: clamp(ui.alertIndex, snap?.alerts.length ?? 0),
  };
}

export function hover(ui: UiState, inside: boolean, snap: IslandSnapshot | null = null): UiState {
  const next = { ...ui, hovering: inside };
  if (!inside && ui.panel === 'usage') return settle({ ...next, panel: 'none' }, snap);
  return ui.size === 'expanded' ? next : { ...next, size: restingSize(next) };
}

export function openUsage(ui: UiState): UiState {
  return ui.panel === 'none' ? { ...ui, panel: 'usage', size: 'expanded' } : ui;
}

export function withDefaultSize(ui: UiState, defaultSize: RestingSize): UiState {
  const next = { ...ui, userSize: defaultSize };
  return ui.size === 'expanded' ? next : { ...next, size: restingSize(next) };
}

export function openPanel(ui: UiState, today: string): UiState {
  return { ...ui, panel: 'list', panelDate: today, editing: null, size: 'expanded' };
}

export function closePanel(ui: UiState): UiState {
  return { ...ui, panel: 'none', editing: null, size: restingSize(ui) };
}

export function openForm(ui: UiState, task: Task | null): UiState {
  return { ...ui, panel: 'form', editing: task, size: 'expanded' };
}

export function closeForm(ui: UiState): UiState {
  return { ...ui, panel: 'list', editing: null };
}

function addDays(date: string, delta: number): string {
  const [y, m, d] = date.split('-').map(Number);
  return new Date(Date.UTC(y, m - 1, d + delta)).toISOString().slice(0, 10);
}

export function shiftDay(ui: UiState, delta: 1 | -1): UiState {
  return { ...ui, panelDate: addDays(ui.panelDate, delta) };
}

export function goToday(ui: UiState, today: string): UiState {
  return { ...ui, panelDate: today };
}

export function leaveTimeout(ui: UiState, snap: IslandSnapshot): boolean {
  return ui.panel === 'list' && snap.decisions.length === 0 && snap.alerts.length === 0;
}

export function needsClock(snap: IslandSnapshot): boolean {
  return snap.alerts.length > 0;
}

export function nextUiState(prev: UiState, prevSnap: IslandSnapshot | null, snap: IslandSnapshot): UiState {
  const viewing = prevSnap?.alerts[prev.alertIndex]?.taskId;
  const found = viewing === undefined ? -1 : snap.alerts.findIndex((a) => a.taskId === viewing);
  return settle(found >= 0 ? { ...prev, alertIndex: found } : prev, snap);
}
