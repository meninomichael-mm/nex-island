import type { DefaultSize, Face, FaceThemes, Shape, SettingsView, Theme, UiPrefs } from '../types';
import { render, type IslandActions } from '../view/render';
import { CLASSIC_THEMES, FACES, THEMES } from '../view/themes';
import { initialUiState } from '../view/ui-state';

export interface SettingsActions {
  savePrefs(prefs: UiPrefs): Promise<void>;
  setHooks(enabled: boolean): Promise<boolean>;
  setAutostart(enabled: boolean): Promise<boolean>;
  setVisible(visible: boolean): Promise<boolean>;
}

const UNPLACED = { anchor: 'left', left: null, right: null, center: null, y: null } as const;

const noop = () => undefined;
const NOOP_ACTIONS: IslandActions = {
  approve: noop,
  deny: noop,
  openSession: noop,
  page: noop,
  hover: noop,
  openTasks: noop,
  newSession: noop,
  showUsage: noop,
  confirmAlert: noop,
  snoozeAlert: noop,
  pageAlert: noop,
  shiftDay: noop,
  goToday: noop,
  newTask: noop,
  edit: noop,
  toggleDone: noop,
  close: noop,
  save: noop,
  cancel: noop,
  remove: noop,
};

const themeOption = (t: (typeof THEMES)[number]) => `<option value="${t.key}">${t.label}</option>`;
const THEME_GROUPS = [...new Set(THEMES.flatMap((t) => (t.group ? [t.group] : [])))];
const THEME_OPTIONS =
  THEMES.filter((t) => !t.group).map(themeOption).join('') +
  THEME_GROUPS.map(
    (g) => `<optgroup label="${g}">${THEMES.filter((t) => t.group === g).map(themeOption).join('')}</optgroup>`,
  ).join('');

const FACE_ROWS = FACES.map(
  (f) => `<div class="face-row">
    <div class="preview" data-face="${f.key}"></div>
    <span class="face-name">${f.label}</span>
    <select name="theme-${f.key}">${THEME_OPTIONS}</select>
  </div>`,
).join('');

const TEMPLATE = `
<h1>Configurações</h1>
<nav class="tabs" role="tablist">
  <button type="button" role="tab" data-tab="general" aria-selected="true">Geral</button>
  <button type="button" role="tab" data-tab="customize" aria-selected="false">Personalizar</button>
</nav>
<div data-panel="general">
<section>
  <h2>Ilha</h2>
  <label class="row check"><input type="checkbox" name="visible" /> Mostrar a ilha</label>
  <label class="row">Formato
    <select name="shape">
      <option value="floating">Flutuante</option>
      <option value="notch">Notch (saindo do topo)</option>
    </select>
  </label>
  <label class="row">Tamanho padrão
    <select name="default_size">
      <option value="compact">Compact</option>
      <option value="minimal">Minimal (abre ao passar o mouse)</option>
    </select>
  </label>
</section>
<section>
  <h2>Posição</h2>
  <label class="row">Monitor <select name="monitor"></select></label>
  <div class="row"><span class="hint">Arraste a ilha para mudar a posição.</span>
    <button type="button" data-action="center">Centralizar no topo</button></div>
</section>
<section>
  <h2>Claude Code</h2>
  <div class="row"><span class="hooks-status"></span><button type="button" data-action="hooks"></button></div>
  <label class="row">Pasta das sessões novas
    <input type="text" name="session-dir" placeholder="Documents\\GitHub" spellcheck="false" />
  </label>
</section>
<section>
  <h2>Sistema</h2>
  <label class="row check"><input type="checkbox" name="autostart" /> Iniciar com o Windows</label>
</section>
</div>
<div data-panel="customize" hidden>
<section>
  <h2>Expressões</h2>
  <label class="row">Aplicar a todas
    <select name="theme-all"><option value="">Escolher…</option>${THEME_OPTIONS}</select>
  </label>
  <div class="faces">${FACE_ROWS}</div>
</section>
</div>
<p class="error" hidden></p>
`;

export function renderSettings(root: HTMLElement, view: SettingsView, actions: SettingsActions): void {
  root.innerHTML = TEMPLATE;
  let prefs: UiPrefs = { ...view.prefs, themes: { ...CLASSIC_THEMES, ...view.prefs.themes } };
  let hooksInstalled = view.hooksInstalled;

  const q = <T extends HTMLElement>(selector: string) => root.querySelector<T>(selector)!;
  const shape = q<HTMLSelectElement>('[name="shape"]');
  const size = q<HTMLSelectElement>('[name="default_size"]');
  const monitor = q<HTMLSelectElement>('[name="monitor"]');
  const visible = q<HTMLInputElement>('[name="visible"]');
  const autostart = q<HTMLInputElement>('[name="autostart"]');
  const hooks = q<HTMLButtonElement>('[data-action="hooks"]');
  const hooksStatus = q<HTMLElement>('.hooks-status');
  const error = q<HTMLElement>('.error');
  const sessionDir = q<HTMLInputElement>('[name="session-dir"]');

  for (const m of view.monitors) {
    const option = document.createElement('option');
    option.value = m.name;
    option.textContent = m.label;
    monitor.append(option);
  }
  shape.value = prefs.shape;
  size.value = prefs.default_size;
  monitor.value = view.currentMonitor;
  visible.checked = view.islandVisible;
  autostart.checked = view.autostart;
  sessionDir.value = prefs.session_dir ?? '';

  const showHooks = () => {
    hooks.textContent = hooksInstalled ? 'Remover hooks' : 'Instalar hooks';
    hooksStatus.textContent = hooksInstalled ? 'Hooks instalados' : 'Hooks não instalados';
  };
  showHooks();

  const showError = (e: unknown) => {
    error.textContent = `Erro: ${String(e)}`;
    error.hidden = false;
  };
  const run = async <T>(task: () => Promise<T>): Promise<T | undefined> => {
    error.hidden = true;
    try {
      return await task();
    } catch (e) {
      showError(e);
      return undefined;
    }
  };
  const save = (next: UiPrefs) => {
    prefs = next;
    void run(() => actions.savePrefs(next));
  };

  shape.addEventListener('change', () => save({ ...prefs, shape: shape.value as Shape }));
  size.addEventListener('change', () => save({ ...prefs, default_size: size.value as DefaultSize }));
  sessionDir.addEventListener('change', () => save({ ...prefs, session_dir: sessionDir.value.trim() || null }));
  monitor.addEventListener('change', () => save({ ...prefs, monitor: monitor.value, ...UNPLACED }));
  q<HTMLButtonElement>('[data-action="center"]').addEventListener('click', () =>
    save({ ...prefs, monitor: monitor.value || prefs.monitor, ...UNPLACED }),
  );

  for (const t of root.querySelectorAll<HTMLButtonElement>('[data-tab]')) {
    t.addEventListener('click', () => {
      for (const other of root.querySelectorAll<HTMLButtonElement>('[data-tab]')) {
        const active = other === t;
        other.setAttribute('aria-selected', String(active));
        q<HTMLElement>(`[data-panel="${other.dataset.tab}"]`).hidden = !active;
      }
    });
  }

  const faceSelect = (face: Face) => q<HTMLSelectElement>(`[name="theme-${face}"]`);
  const showThemes = (themes: FaceThemes) => {
    for (const { key } of FACES) {
      faceSelect(key).value = themes[key];
      render(
        q<HTMLElement>(`.preview[data-face="${key}"]`),
        { face: key, primary: null, decisions: [], sessions: 0, alerts: [], overdue: false },
        initialUiState('minimal'),
        NOOP_ACTIONS,
        themes,
      );
    }
  };
  const saveThemes = (themes: FaceThemes) => {
    save({ ...prefs, themes });
    showThemes(themes);
  };
  showThemes(prefs.themes);
  for (const { key } of FACES) {
    faceSelect(key).addEventListener('change', () =>
      saveThemes({ ...prefs.themes, [key]: faceSelect(key).value as Theme }),
    );
  }
  const all = q<HTMLSelectElement>('[name="theme-all"]');
  all.addEventListener('change', () => {
    const theme = all.value as Theme;
    all.value = '';
    if (theme) saveThemes(Object.fromEntries(FACES.map((f) => [f.key, theme])) as FaceThemes);
  });

  visible.addEventListener('change', async () => {
    const wanted = visible.checked;
    const now = await run(() => actions.setVisible(wanted));
    visible.checked = now ?? !wanted;
  });
  autostart.addEventListener('change', async () => {
    const wanted = autostart.checked;
    const now = await run(() => actions.setAutostart(wanted));
    autostart.checked = now ?? !wanted;
  });
  hooks.addEventListener('click', async () => {
    hooks.disabled = true;
    const now = await run(() => actions.setHooks(!hooksInstalled));
    if (now !== undefined) hooksInstalled = now;
    hooks.disabled = false;
    showHooks();
  });
}
