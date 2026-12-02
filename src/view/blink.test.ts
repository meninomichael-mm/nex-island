// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { startBlinking } from './blink';

let el: HTMLElement;
let stop: () => void;

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(Math, 'random').mockReturnValue(0.9);
  el = document.createElement('div');
});

afterEach(() => {
  stop?.();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe('startBlinking', () => {
  it('blinks the classic face', () => {
    el.className = 'island s-idle t-classic';
    stop = startBlinking(el);
    vi.advanceTimersByTime(1_800);
    expect(el.classList.contains('blink')).toBe(true);
  });

  it('does not blink in the pixel theme, which has its own blink', () => {
    el.className = 'island s-idle t-pixel';
    stop = startBlinking(el);
    vi.advanceTimersByTime(1_800);
    expect(el.classList.contains('blink')).toBe(false);
  });

  it('does not blink in the muzan theme, whose eyes are tilted', () => {
    el.className = 'island s-idle t-muzan';
    stop = startBlinking(el);
    vi.advanceTimersByTime(1_800);
    expect(el.classList.contains('blink')).toBe(false);
  });

  it('pauses blinking while the island changes size', () => {
    el.className = 'island s-idle t-classic size-transitioning';
    stop = startBlinking(el);
    vi.advanceTimersByTime(1_800);
    expect(el.classList.contains('blink')).toBe(false);
  });
});
