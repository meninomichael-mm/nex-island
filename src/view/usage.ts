import type { UsageBar, UsageView } from '../types';

export type BarLevel = 'ok' | 'warn' | 'high';

export function barLevel(percent: number): BarLevel {
  if (percent >= 95) return 'high';
  if (percent >= 80) return 'warn';
  return 'ok';
}

const pad = (n: number) => String(n).padStart(2, '0');

export function formatReset(iso: string | null, now: Date): string {
  if (!iso) return '';
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return '';
  const time = `${pad(at.getHours())}:${pad(at.getMinutes())}`;
  if (at.toDateString() === now.toDateString()) return `zera às ${time}`;
  const day = at.toLocaleDateString('pt-BR', { weekday: 'short' });
  return `zera ${day}, ${time}`;
}

function el(tag: string, className: string, text = ''): HTMLElement {
  const node = document.createElement(tag);
  node.className = className;
  node.textContent = text;
  return node;
}

function row(label: string, bar: UsageBar, now: Date): HTMLElement {
  const line = el('div', 'usage-row');
  const track = el('div', 'usage-track');
  const fill = el('div', `usage-fill ${barLevel(bar.percent)}`);
  fill.style.width = `${Math.min(100, Math.max(0, bar.percent))}%`;
  track.append(fill);
  line.append(
    el('span', 'usage-label', label),
    track,
    el('span', 'usage-pct', `${Math.round(bar.percent)}%`),
    el('span', 'usage-reset', formatReset(bar.resets_at, now)),
  );
  return line;
}

export function renderUsage(slot: HTMLElement, view: UsageView | null, now: Date, onNewSession?: () => void): void {
  const box = el('div', 'usage');
  const head = el('div', 'usage-head');
  head.append(el('span', 'usage-title', 'Uso do Claude'));
  if (onNewSession) {
    const start = el('button', 'usage-new', 'Nova sessão') as HTMLButtonElement;
    start.type = 'button';
    start.dataset.action = 'new-session';
    start.addEventListener('click', onNewSession);
    head.append(start);
  }
  box.append(head);
  if (view === null) box.append(el('div', 'usage-note', 'Carregando…'));
  else if (view.status === 'unavailable') box.append(el('div', 'usage-note', `Uso indisponível — ${view.reason}`));
  else box.append(row('Sessão atual', view.session, now), row('Semanal (todos)', view.weekly, now));
  slot.replaceChildren(box);
}
