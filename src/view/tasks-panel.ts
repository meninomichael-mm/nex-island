import type { Task, TaskInput } from '../types';
import type { UiState } from './ui-state';

export interface PanelActions {
  shiftDay(delta: 1 | -1): void;
  goToday(): void;
  newTask(): void;
  edit(task: Task): void;
  toggleDone(id: string, done: boolean): void;
  close(): void;
  save(input: TaskInput): void;
  cancel(): void;
  remove(id: string): void;
}

const WEEKDAYS = ['dom', 'seg', 'ter', 'qua', 'qui', 'sex', 'sáb'];
const LEADS: [number, string][] = [
  [0, 'No horário'],
  [5, '5 min antes'],
  [10, '10 min antes'],
  [15, '15 min antes'],
  [30, '30 min antes'],
  [60, '1 h antes'],
];
const DEFAULT_LEAD = 5;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, props: Record<string, string | number> = {}, ...children: Node[]): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  Object.assign(node, props);
  node.append(...children);
  return node;
}

function parts(date: string): [number, number, number] {
  const [y, m, d] = date.split('-').map(Number);
  return [y, m, d];
}

function shortDate(date: string): string {
  const [, m, d] = parts(date);
  return `${String(d).padStart(2, '0')}/${String(m).padStart(2, '0')}`;
}

function dayLabel(date: string, today: string): string {
  const [y, m, d] = parts(date);
  const label = `${WEEKDAYS[new Date(Date.UTC(y, m - 1, d)).getUTCDay()]} ${shortDate(date)}`;
  return date === today ? `Hoje · ${label}` : label;
}

function alertTime(t: Task): string {
  const [h, mi] = t.time.split(':').map(Number);
  const total = (((h * 60 + mi - t.leadMinutes) % 1440) + 1440) % 1440;
  return `${String(Math.floor(total / 60)).padStart(2, '0')}:${String(total % 60).padStart(2, '0')}`;
}

function meta(t: Task, today: string): string {
  if (t.doneAt !== null) return '';
  if (t.date < today) return `atrasada · ${shortDate(t.date)}`;
  return `alerta ${alertTime(t)}`;
}

function button(action: string, text: string, css: string, run: () => void): HTMLButtonElement {
  const b = el('button', { type: 'button', className: css, textContent: text });
  b.dataset.action = action;
  b.addEventListener('click', run);
  return b;
}

function renderList(container: HTMLElement, ui: UiState, tasks: Task[], actions: PanelActions, today: string) {
  const day = el('button', { type: 'button', className: 'day', textContent: dayLabel(ui.panelDate, today) });
  day.addEventListener('click', () => actions.goToday());
  const head = el(
    'div',
    { className: 'panel-head' },
    button('prev-day', '‹', 'nav', () => actions.shiftDay(-1)),
    day,
    button('next-day', '›', 'nav', () => actions.shiftDay(1)),
    button('new', '+ Nova', 'new', () => actions.newTask()),
    button('close', '✕', 'close', () => actions.close()),
  );
  const rows = tasks.map((t) => {
    const done = t.doneAt !== null;
    const check = el('button', { type: 'button', className: 'check', title: done ? 'Reabrir' : 'Concluir' });
    check.addEventListener('click', (event) => {
      event.stopPropagation();
      actions.toggleDone(t.id, !done);
    });
    const row = el(
      'li',
      { className: [done ? 'done' : '', !done && t.date < today ? 'late' : ''].filter(Boolean).join(' ') },
      check,
      el('span', { className: 'time', textContent: t.time }),
      el('span', { className: 'name', textContent: t.title }),
      el('span', { className: 'meta', textContent: meta(t, today) }),
    );
    row.dataset.id = t.id;
    row.addEventListener('click', () => actions.edit(t));
    return row;
  });
  const body = rows.length > 0 ? el('ul', { className: 'tasks' }, ...rows) : el('p', { className: 'empty', textContent: 'Nenhuma tarefa neste dia' });
  container.replaceChildren(el('div', { className: 'task-list' }, head, body));
}

function formKey(ui: UiState): string {
  return ui.editing ? `edit:${ui.editing.id}` : `new:${ui.panelDate}`;
}

function labeled(text: string, control: HTMLElement, wide = false): HTMLLabelElement {
  return el('label', { className: wide ? 'wide' : '' }, document.createTextNode(text), control);
}

function renderForm(container: HTMLElement, ui: UiState, actions: PanelActions, error: string) {
  const existing = container.querySelector<HTMLFormElement>('form.task');
  if (existing && existing.dataset.key === formKey(ui)) {
    existing.querySelector<HTMLElement>('.form-error')!.textContent = error;
    return;
  }
  const t = ui.editing;
  const title = el('input', { name: 'title', value: t?.title ?? '', maxLength: 120, autocomplete: 'off' });
  const description = el('textarea', { name: 'description', value: t?.description ?? '', maxLength: 500 });
  const date = el('input', { name: 'date', type: 'date', value: t?.date ?? ui.panelDate });
  const time = el('input', { name: 'time', type: 'time', value: t?.time ?? '' });
  const lead = el('select', { name: 'lead' }, ...LEADS.map(([v, label]) => el('option', { value: String(v), textContent: label })));
  lead.value = String(t?.leadMinutes ?? DEFAULT_LEAD);
  const save = () =>
    actions.save({
      id: t?.id ?? null,
      title: title.value,
      description: description.value,
      date: date.value,
      time: time.value,
      leadMinutes: Number(lead.value),
    });
  const buttons = el('div', { className: 'form-actions' });
  if (t) buttons.append(button('delete', 'Excluir', 'btn-del', () => actions.remove(t.id)));
  buttons.append(button('cancel', 'Cancelar', 'btn-cancel', () => actions.cancel()), button('save', 'Salvar', 'btn-save', save));
  const form = el(
    'form',
    { className: 'task' },
    labeled('Nome', title, true),
    labeled('Descrição', description, true),
    labeled('Data', date),
    labeled('Horário', time),
    labeled('Alerta', lead),
    el('p', { className: 'form-error', textContent: error }),
    buttons,
  );
  form.dataset.key = formKey(ui);
  form.addEventListener('submit', (event) => event.preventDefault());
  form.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') actions.cancel();
    if (event.key === 'Enter' && event.target === title) {
      event.preventDefault();
      save();
    }
  });
  container.replaceChildren(form);
  title.focus();
}

export function renderPanel(container: HTMLElement, ui: UiState, tasks: Task[], actions: PanelActions, today: string, error = ''): void {
  if (ui.panel === 'form') renderForm(container, ui, actions, error);
  else renderList(container, ui, tasks, actions, today);
}
