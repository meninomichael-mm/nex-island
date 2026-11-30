import { describe, expect, it } from 'vitest';
import { hitRegion } from './region';

const compact = { w: 300, h: 30 };

describe('hitRegion', () => {
  it('covers only the island centered in a floating window', () => {
    expect(hitRegion(compact, 348, 'floating')).toEqual({ x: 24, y: 8, w: 300, h: 30 });
  });

  it('stays centered while the window is still wider than the island', () => {
    expect(hitRegion(compact, 488, 'floating')).toEqual({ x: 94, y: 8, w: 300, h: 30 });
  });

  it('includes the notch ears and starts at the top', () => {
    expect(hitRegion(compact, 348, 'notch')).toEqual({ x: 12, y: 0, w: 324, h: 30 });
  });
});
