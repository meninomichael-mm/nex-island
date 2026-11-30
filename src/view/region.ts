import type { Shape } from '../types';

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

const ROOT_PAD_TOP = 8;
const NOTCH_EAR = 12;

export function hitRegion(pill: { w: number; h: number }, windowWidth: number, shape: Shape): Rect {
  const x = (windowWidth - pill.w) / 2;
  if (shape === 'notch') return { x: x - NOTCH_EAR, y: 0, w: pill.w + 2 * NOTCH_EAR, h: pill.h };
  return { x, y: ROOT_PAD_TOP, w: pill.w, h: pill.h };
}
