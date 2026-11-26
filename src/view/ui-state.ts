import type { IslandSnapshot } from '../types';

export type Size = 'minimal' | 'compact' | 'expanded';
export type RestingSize = Exclude<Size, 'expanded'>;

export interface UiState {
  size: Size;
  userSize: RestingSize;
  decisionIndex: number;
  hovering: boolean;
}

export const PILL_SIZE: Record<Size, { w: number; h: number }> = {
  minimal: { w: 58, h: 30 },
  compact: { w: 300, h: 36 },
  expanded: { w: 440, h: 150 },
};

export const MINIMAL_WITH_SOURCE = { w: 84, h: 30 };

const EXPANDED_PAD_Y = 36;
const EXPANDED_MAX_H = 300;

export function expandedHeight(contentHeight: number): number {
  return Math.min(EXPANDED_MAX_H, Math.max(PILL_SIZE.expanded.h, Math.ceil(contentHeight) + EXPANDED_PAD_Y));
}

export function initialUiState(defaultSize: RestingSize = 'compact'): UiState {
  return { size: defaultSize, userSize: defaultSize, decisionIndex: 0, hovering: false };
}

function restingSize(ui: UiState): RestingSize {
  return ui.userSize === 'minimal' && ui.hovering ? 'compact' : ui.userSize;
}

export function hover(ui: UiState, inside: boolean): UiState {
  const next = { ...ui, hovering: inside };
  return ui.size === 'expanded' ? next : { ...next, size: restingSize(next) };
}

export function toggleSize(ui: UiState): UiState {
  return { ...ui, size: ui.size === 'expanded' ? restingSize(ui) : 'expanded' };
}

export function withDefaultSize(ui: UiState, defaultSize: RestingSize): UiState {
  const next = { ...ui, userSize: defaultSize };
  return ui.size === 'expanded' ? next : { ...next, size: restingSize(next) };
}

export function nextUiState(prev: UiState, prevSnap: IslandSnapshot | null, snap: IslandSnapshot): UiState {
  const wasSurprised = prevSnap?.face === 'surprised';
  const isSurprised = snap.face === 'surprised';
  let size = prev.size;
  if (isSurprised && !wasSurprised) size = 'expanded';
  if (!isSurprised && wasSurprised) size = restingSize(prev);
  const maxIndex = Math.max(0, snap.decisions.length - 1);
  return { ...prev, size, decisionIndex: Math.min(prev.decisionIndex, maxIndex) };
}
