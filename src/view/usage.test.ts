// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from 'vitest';
import type { UsageView } from '../types';
import { barLevel, formatReset, renderUsage } from './usage';

describe('barLevel', () => {
  it('maps percent to the color level', () => {
    expect(barLevel(79)).toBe('ok');
    expect(barLevel(80)).toBe('warn');
    expect(barLevel(94.9)).toBe('warn');
    expect(barLevel(95)).toBe('high');
  });
});

describe('formatReset', () => {
  const now = new Date(2026, 10, 30, 9, 0);

  it('shows only the time for today', () => {
    expect(formatReset(new Date(2026, 10, 30, 13, 10).toISOString(), now)).toBe('zera às 13:10');
  });

  it('shows the weekday for another day', () => {
    expect(formatReset(new Date(2026, 11, 5, 5, 0).toISOString(), now)).toBe('zera sáb., 05:00');
  });

  it('is empty without a date', () => {
    expect(formatReset(null, now)).toBe('');
  });
});

describe('renderUsage', () => {
  let slot: HTMLElement;
  const now = new Date(2026, 10, 30, 9, 0);
  const ok = (session: number): UsageView => ({
    status: 'ok',
    session: { percent: session, resets_at: new Date(2026, 10, 30, 13, 10).toISOString() },
    weekly: { percent: 6, resets_at: null },
  });

  beforeEach(() => {
    slot = document.createElement('div');
  });

  it('shows loading before the first answer', () => {
    renderUsage(slot, null, now);
    expect(slot.textContent).toContain('Carregando…');
  });

  it('shows why the usage is unavailable', () => {
    renderUsage(slot, { status: 'unavailable', reason: 'faça login no Claude Code' }, now);
    expect(slot.textContent).toContain('Uso indisponível — faça login no Claude Code');
  });

  it('shows both bars with percent, reset and level', () => {
    renderUsage(slot, ok(36), now);
    expect(slot.textContent).toContain('Uso do Claude');
    expect(slot.textContent).toContain('Sessão atual');
    expect(slot.textContent).toContain('Semanal (todos)');
    expect(slot.textContent).toContain('36%');
    expect(slot.textContent).toContain('zera às 13:10');
    const fill = slot.querySelector<HTMLElement>('.usage-fill')!;
    expect(fill.style.width).toBe('36%');
    expect(fill.classList.contains('ok')).toBe(true);
  });

  it('caps the bar at 100% but shows the real value', () => {
    renderUsage(slot, ok(120), now);
    const fill = slot.querySelector<HTMLElement>('.usage-fill')!;
    expect(fill.style.width).toBe('100%');
    expect(fill.classList.contains('high')).toBe(true);
    expect(slot.textContent).toContain('120%');
  });
});
