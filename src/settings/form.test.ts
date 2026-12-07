// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { SettingsView } from '../types';
import { renderSettings, type SettingsActions } from './form';
import { CLASSIC_THEMES } from '../view/themes';

const view = (over: Partial<SettingsView> = {}): SettingsView => ({
  prefs: { shape: 'floating', default_size: 'compact', monitor: 'B', anchor: 'right', left: 400, right: 30, y: 20, center: 700, themes: CLASSIC_THEMES, session_dir: null },
  monitors: [
    { name: 'A', label: 'Monitor 1 · 1920×1080 · principal' },
    { name: 'B', label: 'Monitor 2 · 1707×960' },
  ],
  currentMonitor: 'B',
  hooksInstalled: true,
  autostart: false,
  islandVisible: true,
  platform: 'windows',
  ...over,
});

function makeActions(): SettingsActions {
  return {
    savePrefs: vi.fn(async () => undefined),
    setHooks: vi.fn(async (enabled: boolean) => enabled),
    setAutostart: vi.fn(async (enabled: boolean) => enabled),
    setVisible: vi.fn(async (visible: boolean) => visible),
  };
}

let root: HTMLElement;
const field = <T extends HTMLElement>(name: string) => root.querySelector<T>(`[name="${name}"]`)!;
const change = (el: HTMLInputElement | HTMLSelectElement, value: string | boolean) => {
  if (typeof value === 'boolean') (el as HTMLInputElement).checked = value;
  else el.value = value;
  el.dispatchEvent(new Event('change'));
};

beforeEach(() => {
  document.body.innerHTML = '<div id="app"></div>';
  root = document.getElementById('app')!;
});

describe('renderSettings', () => {
  it('shows the NEX logo beside the product name', () => {
    renderSettings(root, view(), makeActions());
    const logo = root.querySelector('.brand-lockup .brand-mark');
    expect(logo?.tagName.toLowerCase()).toBe('svg');
    expect(logo?.getAttribute('aria-hidden')).toBe('true');
    expect(root.querySelector('.brand-lockup')?.textContent).toContain('NEX Island');
  });

  it('shows the folder for new claude sessions', () => {
    renderSettings(root, view({ prefs: { ...view().prefs, session_dir: 'D:\\repos' } }), makeActions());
    const input = field<HTMLInputElement>('session-dir');
    expect(input.value).toBe('D:\\repos');
    expect(input.placeholder).toBe('Documents\\GitHub');
    expect(input.closest('.setting-field')!.textContent).toContain('Pasta das sessões novas');
    expect(root.querySelector<HTMLLabelElement>('label[for="session-dir"]')!.htmlFor).toBe('session-dir');
  });

  it('uses Windows wording for startup on Windows', () => {
    renderSettings(root, view(), makeActions());
    expect(root.textContent).toContain('Com o Windows');
    expect(root.textContent).toContain('Iniciar com o Windows');
    expect(root.textContent).toContain('Abrir a NEX Island ao entrar no Windows');
  });

  it('uses macOS wording and folder hint on mac', () => {
    renderSettings(root, view({ platform: 'macos' }), makeActions());
    expect(root.textContent).toContain('Com o macOS');
    expect(root.textContent).toContain('Iniciar com o macOS');
    expect(root.textContent).toContain('Abrir a NEX Island ao entrar no macOS');
    expect(root.textContent).not.toContain('Windows');
    expect(field<HTMLInputElement>('session-dir').placeholder).toBe('~/Documents/GitHub');
  });

  it('saves the folder for new sessions, empty as null', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLInputElement>('session-dir'), 'C:\\x');
    expect(actions.savePrefs).toHaveBeenLastCalledWith({ ...view().prefs, session_dir: 'C:\\x' });
    change(field<HTMLInputElement>('session-dir'), '  ');
    expect(actions.savePrefs).toHaveBeenLastCalledWith({ ...view().prefs, session_dir: null });
  });

  it('fills the form from the current settings', () => {
    renderSettings(root, view(), makeActions());
    expect(field<HTMLSelectElement>('shape').value).toBe('floating');
    expect(field<HTMLSelectElement>('default_size').value).toBe('compact');
    expect(field<HTMLSelectElement>('monitor').value).toBe('B');
    expect(field<HTMLSelectElement>('monitor').options).toHaveLength(2);
    expect(field<HTMLInputElement>('visible').checked).toBe(true);
    expect(field<HTMLInputElement>('autostart').checked).toBe(false);
    expect(root.querySelector('[data-action="hooks"]')!.textContent).toBe('Remover hooks');
    expect(root.querySelector('.hooks-indicator')!.getAttribute('data-installed')).toBe('true');
  });

  it('saves the shape keeping the other preferences', async () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('shape'), 'notch');
    expect(actions.savePrefs).toHaveBeenCalledWith({ shape: 'notch', default_size: 'compact', monitor: 'B', anchor: 'right', left: 400, right: 30, y: 20, center: 700, themes: CLASSIC_THEMES, session_dir: null });
  });

  it('saves the default size', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('default_size'), 'minimal');
    expect(actions.savePrefs).toHaveBeenCalledWith(expect.objectContaining({ default_size: 'minimal' }));
  });

  it('announces when preferences are saved', async () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('default_size'), 'minimal');
    await vi.waitFor(() => {
      expect(root.querySelector('.save-indicator')!.getAttribute('data-state')).toBe('saved');
      expect(root.querySelector('[data-save-label]')!.textContent).toBe('Alterações salvas');
    });
  });

  it('announces preference save errors', async () => {
    const actions = makeActions();
    actions.savePrefs = vi.fn(async () => {
      throw new Error('disco indisponível');
    });
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('default_size'), 'minimal');
    await vi.waitFor(() => {
      expect(root.querySelector('.save-indicator')!.getAttribute('data-state')).toBe('error');
      expect(root.querySelector('[data-save-label]')!.textContent).toBe('Não foi possível salvar');
      expect(root.querySelector('.error')!.textContent).toContain('disco indisponível');
    });
  });

  it('moving to another monitor centers the island on it', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('monitor'), 'A');
    expect(actions.savePrefs).toHaveBeenCalledWith(expect.objectContaining({ monitor: 'A', anchor: 'left', left: null, right: null, center: null, y: null }));
  });

  it('center button resets the position on the current monitor', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    root.querySelector<HTMLButtonElement>('[data-action="center"]')!.click();
    expect(actions.savePrefs).toHaveBeenCalledWith(expect.objectContaining({ monitor: 'B', anchor: 'left', left: null, right: null, center: null, y: null }));
  });

  it('toggles hooks and updates the button label', async () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    root.querySelector<HTMLButtonElement>('[data-action="hooks"]')!.click();
    await vi.waitFor(() => expect(root.querySelector('[data-action="hooks"]')!.textContent).toBe('Instalar hooks'));
    expect(actions.setHooks).toHaveBeenCalledWith(false);
  });

  it('shows the error when an action fails', async () => {
    const actions = makeActions();
    actions.setAutostart = vi.fn(async () => {
      throw 'acesso negado';
    });
    renderSettings(root, view(), actions);
    change(field<HTMLInputElement>('autostart'), true);
    await vi.waitFor(() => expect(root.querySelector('.error')!.textContent).toContain('acesso negado'));
    expect(field<HTMLInputElement>('autostart').checked).toBe(false);
  });
});

describe('customize tab', () => {
  const panel = (name: string) => root.querySelector<HTMLElement>(`[data-panel="${name}"]`)!;
  const tab = (name: string) => root.querySelector<HTMLButtonElement>(`[data-tab="${name}"]`)!;
  const lastThemes = (actions: SettingsActions) => vi.mocked(actions.savePrefs).mock.lastCall![0].themes;

  it('starts on the general tab', () => {
    renderSettings(root, view(), makeActions());
    expect(panel('general').hidden).toBe(false);
    expect(panel('customize').hidden).toBe(true);
  });

  it('switches to the customize tab', () => {
    renderSettings(root, view(), makeActions());
    tab('customize').click();
    expect(panel('customize').hidden).toBe(false);
    expect(panel('general').hidden).toBe(true);
    expect(tab('customize').getAttribute('aria-selected')).toBe('true');
  });

  it('moves between tabs with arrow keys and keeps one tab in the tab order', () => {
    renderSettings(root, view(), makeActions());
    const general = tab('general');
    const customize = tab('customize');

    general.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));

    expect(document.activeElement).toBe(customize);
    expect(customize.tabIndex).toBe(0);
    expect(general.tabIndex).toBe(-1);
    expect(panel('customize').hidden).toBe(false);

    customize.dispatchEvent(new KeyboardEvent('keydown', { key: 'Home', bubbles: true }));

    expect(document.activeElement).toBe(general);
    expect(panel('general').hidden).toBe(false);
  });

  it('fills each face theme with a live preview', () => {
    renderSettings(root, view({ prefs: { ...view().prefs, themes: { ...CLASSIC_THEMES, thinking: 'xmas' } } }), makeActions());
    expect(field<HTMLSelectElement>('theme-thinking').value).toBe('xmas');
    expect(field<HTMLSelectElement>('theme-idle').value).toBe('classic');
    expect(field<HTMLSelectElement>('theme-idle').options).toHaveLength(8);
    expect(root.querySelectorAll('.preview')).toHaveLength(6);
    expect(root.querySelector('.preview[data-face="thinking"] .island.t-xmas.s-thinking')).not.toBeNull();
  });

  it('saves a single face theme keeping the others', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('theme-happy'), 'cat');
    expect(actions.savePrefs).toHaveBeenCalledWith({ ...view().prefs, themes: { ...CLASSIC_THEMES, happy: 'cat' } });
    expect(root.querySelector('.preview[data-face="happy"] .island.t-cat')).not.toBeNull();
  });

  it('groups the anime themes in the picker', () => {
    renderSettings(root, view(), makeActions());
    const groups = (name: string) => [...field<HTMLSelectElement>(name).querySelectorAll('optgroup')];
    expect(groups('theme-idle').map((g) => g.label)).toEqual(['Kimetsu no Yaiba', 'Naruto']);
    expect([...groups('theme-idle')[0].querySelectorAll('option')].map((o) => o.value)).toEqual(['nezuko', 'muzan', 'douma']);
    expect([...groups('theme-idle')[1].querySelectorAll('option')].map((o) => o.value)).toEqual(['madara']);
    expect(groups('theme-all').map((g) => g.label)).toEqual(['Kimetsu no Yaiba', 'Naruto']);
  });

  it('saves an anime theme for a single face', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('theme-error'), 'madara');
    expect(actions.savePrefs).toHaveBeenCalledWith({ ...view().prefs, themes: { ...CLASSIC_THEMES, error: 'madara' } });
  });

  it('apply to all sets every face and resets the picker', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('theme-all'), 'pixel');
    expect(Object.values(lastThemes(actions))).toEqual(Array(6).fill('pixel'));
    expect(field<HTMLSelectElement>('theme-all').value).toBe('');
    expect(field<HTMLSelectElement>('theme-error').value).toBe('pixel');
  });

  it('apply to all then one face keeps the other five', () => {
    const actions = makeActions();
    renderSettings(root, view(), actions);
    change(field<HTMLSelectElement>('theme-all'), 'xmas');
    change(field<HTMLSelectElement>('theme-sleeping'), 'classic');
    expect(lastThemes(actions)).toEqual({ idle: 'xmas', thinking: 'xmas', happy: 'xmas', surprised: 'xmas', error: 'xmas', sleeping: 'classic' });
  });
});
