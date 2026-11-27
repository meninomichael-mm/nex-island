// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Task } from '../types';
import { renderPanel, type PanelActions } from './tasks-panel';
import { initialUiState, openForm, openPanel, type UiState } from './ui-state';

const TODAY = '2026-11-26';

const task = (over: Partial<Task> = {}): Task => ({
  id: 't1',
  title: 'Reunião de deploy',
  description: 'Checklist',
  date: TODAY,
  time: '16:00',
  leadMinutes: 5,
  source: 'manual',
  doneAt: null,
  alertAckAt: null,
  createdAt: 1,
  ...over,
});

function makeActions(): PanelActions {
  return {
    shiftDay: vi.fn(),
    goToday: vi.fn(),
    newTask: vi.fn(),
    edit: vi.fn(),
    toggleDone: vi.fn(),
    close: vi.fn(),
    save: vi.fn(),
    cancel: vi.fn(),
    remove: vi.fn(),
  };
}

let root: HTMLElement;
const list: UiState = openPanel(initialUiState(), TODAY);
const q = <T extends HTMLElement>(sel: string) => root.querySelector<T>(sel)!;
const field = <T extends HTMLElement>(name: string) => q<T>(`[name="${name}"]`);

beforeEach(() => {
  document.body.innerHTML = '<div id="slot"></div>';
  root = document.getElementById('slot')!;
});

describe('list', () => {
  it('list header shows today label', () => {
    const actions = makeActions();
    renderPanel(root, list, [], actions, TODAY);
    expect(q('.day').textContent).toBe('Hoje · qui 26/11');
    renderPanel(root, { ...list, panelDate: '2026-11-27' }, [], actions, TODAY);
    expect(q('.day').textContent).toBe('sex 27/11');
    q<HTMLButtonElement>('[data-action="next-day"]').click();
    q<HTMLButtonElement>('[data-action="prev-day"]').click();
    q<HTMLButtonElement>('.day').click();
    q<HTMLButtonElement>('[data-action="new"]').click();
    q<HTMLButtonElement>('[data-action="close"]').click();
    expect(actions.shiftDay).toHaveBeenNthCalledWith(1, 1);
    expect(actions.shiftDay).toHaveBeenNthCalledWith(2, -1);
    expect(actions.goToday).toHaveBeenCalledTimes(1);
    expect(actions.newTask).toHaveBeenCalledTimes(1);
    expect(actions.close).toHaveBeenCalledTimes(1);
  });

  it('rows show alert and overdue meta', () => {
    const tasks = [
      task({ id: 'late', date: '2026-11-25', time: '10:00', title: 'Planilha' }),
      task({ id: 'open' }),
      task({ id: 'zero', time: '17:00', leadMinutes: 0 }),
      task({ id: 'done', time: '09:00', doneAt: 5 }),
    ];
    renderPanel(root, list, tasks, makeActions(), TODAY);
    const rows = Array.from(root.querySelectorAll<HTMLElement>('li'));
    expect(rows.map((r) => r.dataset.id)).toEqual(['late', 'open', 'zero', 'done']);
    expect(rows[0].classList.contains('late')).toBe(true);
    expect(rows[0].querySelector('.meta')!.textContent).toBe('atrasada · 25/11');
    expect(rows[1].querySelector('.time')!.textContent).toBe('16:00');
    expect(rows[1].querySelector('.meta')!.textContent).toBe('alerta 15:55');
    expect(rows[2].querySelector('.meta')!.textContent).toBe('alerta 17:00');
    expect(rows[3].classList.contains('done')).toBe(true);
    expect(rows[3].querySelector('.meta')!.textContent).toBe('');
  });

  it('shows an empty message', () => {
    renderPanel(root, list, [], makeActions(), TODAY);
    expect(q('.empty').textContent).toBe('Nenhuma tarefa neste dia');
  });

  it('dot click toggles done without opening the form', () => {
    const actions = makeActions();
    renderPanel(root, list, [task(), task({ id: 'd', doneAt: 5 })], actions, TODAY);
    q<HTMLButtonElement>('li[data-id="t1"] .check').click();
    q<HTMLButtonElement>('li[data-id="d"] .check').click();
    expect(actions.toggleDone).toHaveBeenNthCalledWith(1, 't1', true);
    expect(actions.toggleDone).toHaveBeenNthCalledWith(2, 'd', false);
    expect(actions.edit).not.toHaveBeenCalled();
    q<HTMLElement>('li[data-id="t1"] .name').click();
    expect(actions.edit).toHaveBeenCalledWith(task());
  });
});

describe('form', () => {
  it('new form defaults to panel date and five minutes', () => {
    renderPanel(root, openForm({ ...list, panelDate: '2026-11-27' }, null), [], makeActions(), TODAY);
    expect(field<HTMLInputElement>('title').value).toBe('');
    expect(field<HTMLInputElement>('date').value).toBe('2026-11-27');
    expect(field<HTMLSelectElement>('lead').value).toBe('5');
    expect(Array.from(field<HTMLSelectElement>('lead').options).map((o) => o.textContent)).toEqual([
      'No horário',
      '5 min antes',
      '10 min antes',
      '15 min antes',
      '30 min antes',
      '1 h antes',
    ]);
    expect(root.querySelector('[data-action="delete"]')).toBeNull();
  });

  it('edit form prefills and shows delete', () => {
    const actions = makeActions();
    renderPanel(root, openForm(list, task({ leadMinutes: 15 })), [], actions, TODAY);
    expect(field<HTMLInputElement>('title').value).toBe('Reunião de deploy');
    expect(field<HTMLTextAreaElement>('description').value).toBe('Checklist');
    expect(field<HTMLInputElement>('time').value).toBe('16:00');
    expect(field<HTMLSelectElement>('lead').value).toBe('15');
    q<HTMLButtonElement>('[data-action="delete"]').click();
    expect(actions.remove).toHaveBeenCalledWith('t1');
  });

  it('save sends the input with the id when editing', () => {
    const actions = makeActions();
    renderPanel(root, openForm(list, task()), [], actions, TODAY);
    field<HTMLInputElement>('title').value = 'Deploy';
    field<HTMLSelectElement>('lead').value = '30';
    q<HTMLButtonElement>('[data-action="save"]').click();
    expect(actions.save).toHaveBeenCalledWith({
      id: 't1',
      title: 'Deploy',
      description: 'Checklist',
      date: TODAY,
      time: '16:00',
      leadMinutes: 30,
    });
  });

  it('escape cancels, enter saves', () => {
    const actions = makeActions();
    renderPanel(root, openForm(list, null), [], actions, TODAY);
    field<HTMLInputElement>('title').value = 'Nova';
    field<HTMLInputElement>('time').value = '09:30';
    field<HTMLInputElement>('title').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    expect(actions.save).toHaveBeenCalledWith(expect.objectContaining({ id: null, title: 'Nova', time: '09:30', leadMinutes: 5 }));
    field<HTMLInputElement>('time').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(actions.cancel).toHaveBeenCalledTimes(1);
    q<HTMLButtonElement>('[data-action="cancel"]').click();
    expect(actions.cancel).toHaveBeenCalledTimes(2);
  });

  it('save error is shown', () => {
    renderPanel(root, openForm(list, null), [], makeActions(), TODAY, 'Informe o nome da tarefa');
    expect(q('.form-error').textContent).toBe('Informe o nome da tarefa');
  });

  it('keeps typed text when re-rendered with the same form open', () => {
    const ui = openForm(list, null);
    renderPanel(root, ui, [], makeActions(), TODAY);
    field<HTMLInputElement>('title').value = 'Digitando';
    renderPanel(root, ui, [], makeActions(), TODAY);
    expect(field<HTMLInputElement>('title').value).toBe('Digitando');
  });
});
