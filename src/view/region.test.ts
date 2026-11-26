import { describe, expect, it } from 'vitest';
import { hitRegion } from './region';

const compact = { w: 300, h: 36 };

describe('hitRegion', () => {
  it('covers only the island in a left anchored floating window', () => {
    expect(hitRegion(compact, 348, 'left', 'floating')).toEqual({ x: 24, y: 8, w: 300, h: 36 });
  });

  it('follows the island to the right edge when anchored right', () => {
    expect(hitRegion(compact, 488, 'right', 'floating')).toEqual({ x: 164, y: 8, w: 300, h: 36 });
  });

  it('includes the notch ears and starts at the top', () => {
    expect(hitRegion(compact, 348, 'left', 'notch')).toEqual({ x: 12, y: 0, w: 324, h: 36 });
  });
});
