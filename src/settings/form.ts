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
  (f) => `<article class="face-card">
    <div class="preview" data-face="${f.key}" aria-hidden="true"></div>
    <label for="theme-${f.key}">${f.label}</label>
    <select id="theme-${f.key}" name="theme-${f.key}" autocomplete="off">${THEME_OPTIONS}</select>
  </article>`,
).join('');

const TEMPLATE = `
<div class="settings-shell">
  <aside class="settings-sidebar">
    <div class="brand-lockup">
      <svg class="brand-mark" aria-hidden="true" viewBox="0 0 128 128">
        <path d="M42 41h3a9 9 0 0 1 9 9v28a9 9 0 0 1-9 9h-3a9 9 0 0 1-9-9V50a9 9 0 0 1 9-9Zm41 0h3a9 9 0 0 1 9 9v28a9 9 0 0 1-9 9h-3a9 9 0 0 1-9-9V50a9 9 0 0 1 9-9Z" />
      </svg>
      <span>NEX Island</span>
    </div>
    <p class="sidebar-caption">SEU ESPAÇO</p>
    <nav class="settings-nav" role="tablist" aria-label="Seções de configurações" aria-orientation="vertical">
      <button type="button" role="tab" id="settings-tab-general" aria-controls="settings-panel-general"
        data-tab="general" aria-selected="true" tabindex="0">
        <span class="nav-index">01</span>
        <span><strong>Geral</strong><small>Exibição & integração</small></span>
      </button>
      <button type="button" role="tab" id="settings-tab-customize" aria-controls="settings-panel-customize"
        data-tab="customize" aria-selected="false" tabindex="-1">
        <span class="nav-index">02</span>
        <span><strong>Personalizar</strong><small>Temas & expressões</small></span>
      </button>
    </nav>
    <div class="sidebar-footer"><span class="sidebar-footer-rule"></span><span>FEITO PARA FICAR POR PERTO</span></div>
  </aside>
  <main class="settings-main">
    <header class="settings-header">
      <div>
        <p class="eyebrow"><span class="eyebrow-mark" aria-hidden="true"></span>NEX ISLAND <span>/</span> PREFERÊNCIAS</p>
        <h1>Sua ilha, do seu jeito.</h1>
        <p class="page-description">Um pequeno espaço para deixar o seu dia mais fluido.</p>
      </div>
      <div class="save-indicator" data-state="idle" role="status" aria-live="polite">
        <span class="save-indicator-mark" aria-hidden="true"></span><span data-save-label>Salvo automaticamente</span>
      </div>
    </header>
    <div class="settings-content">
      <section data-panel="general" id="settings-panel-general" role="tabpanel" aria-labelledby="settings-tab-general" tabindex="0">
        <div class="panel-heading">
          <div><p class="section-kicker">01 <span>/</span> BASE</p><h2>O essencial</h2><p>Como e onde a ilha acompanha você.</p></div>
        </div>
        <div class="general-grid">
          <section class="settings-card">
            <header class="card-heading"><span class="card-index">01</span><div><h3>Aparência</h3><p>Visibilidade e formato</p></div></header>
            <label class="setting-row toggle-row" for="visible">
              <span class="setting-copy"><strong>Mostrar a ilha</strong><small>Exibir a ilha sobre as janelas</small></span>
              <input id="visible" class="switch" type="checkbox" name="visible" />
            </label>
            <div class="setting-field">
              <label for="shape">Formato</label>
              <select id="shape" name="shape" autocomplete="off">
                <option value="floating">Flutuante</option>
                <option value="notch">Notch (saindo do topo)</option>
              </select>
            </div>
            <div class="setting-field">
              <label for="default-size">Tamanho padrão</label>
              <select id="default-size" name="default_size" autocomplete="off">
                <option value="compact">Compact</option>
                <option value="minimal">Minimal (abre ao passar o mouse)</option>
              </select>
            </div>
          </section>
          <section class="settings-card">
            <header class="card-heading"><span class="card-index">02</span><div><h3>Posição</h3><p>Escolha onde a ilha fica</p></div></header>
            <div class="setting-field">
              <label for="monitor">Monitor</label>
              <select id="monitor" name="monitor" autocomplete="off"></select>
            </div>
            <div class="position-action">
              <p class="hint">Você também pode arrastar a ilha para reposicioná-la.</p>
              <button class="button-secondary" type="button" data-action="center">Centralizar no topo</button>
            </div>
          </section>
          <section class="settings-card">
            <header class="card-heading"><span class="card-index">03</span><div><h3>Claude Code</h3><p>Suas sessões, aqui por perto</p></div></header>
            <div class="hooks-row">
              <div class="hooks-indicator"><span class="hooks-dot" aria-hidden="true"></span><span class="hooks-status" aria-live="polite"></span></div>
              <button class="button-secondary" type="button" data-action="hooks"></button>
            </div>
            <div class="setting-field">
              <label for="session-dir">Pasta das sessões novas</label>
              <input id="session-dir" type="text" name="session-dir" placeholder="{{session-dir-hint}}" spellcheck="false" autocomplete="off" />
              <small class="field-hint">Usada ao abrir uma nova sessão pelo botão Claude.</small>
            </div>
          </section>
          <section class="settings-card">
            <header class="card-heading"><span class="card-index">04</span><div><h3>Com o {{os}}</h3><p>Uma presença discreta no seu dia</p></div></header>
            <label class="setting-row toggle-row" for="autostart">
              <span class="setting-copy"><strong>Iniciar com o {{os}}</strong><small>Abrir a NEX Island ao entrar no {{os}}</small></span>
              <input id="autostart" class="switch" type="checkbox" name="autostart" />
            </label>
          </section>
        </div>
      </section>
      <section data-panel="customize" id="settings-panel-customize" role="tabpanel" aria-labelledby="settings-tab-customize" tabindex="0" hidden>
        <div class="panel-heading">
          <div><p class="section-kicker">02 <span>/</span> EXPRESSÃO</p><h2>Um rosto para cada momento</h2><p>Escolha os temas que dão personalidade à ilha.</p></div>
        </div>
        <div class="theme-toolbar">
          <div><strong>Aplicar tema em todas</strong><small>Substitui o tema atual de cada expressão.</small></div>
          <label class="visually-hidden" for="theme-all">Aplicar um tema a todas as expressões</label>
          <select id="theme-all" name="theme-all" autocomplete="off"><option value="">Escolher…</option>${THEME_OPTIONS}</select>
        </div>
        <div class="faces">${FACE_ROWS}</div>
      </section>
      <p class="error" role="alert" aria-live="assertive" hidden></p>
    </div>
  </main>
</div>
`;

export function renderSettings(root: HTMLElement, view: SettingsView, actions: SettingsActions): void {
  const mac = view.platform === 'macos';
  root.innerHTML = TEMPLATE.replace(/{{os}}/g, mac ? 'macOS' : 'Windows').replace(
    '{{session-dir-hint}}',
    mac ? '~/Documents/GitHub' : 'Documents\\GitHub',
  );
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
  const saveIndicator = q<HTMLElement>('.save-indicator');
  const saveLabel = q<HTMLElement>('[data-save-label]');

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
    hooksStatus.parentElement?.setAttribute('data-installed', String(hooksInstalled));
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
  const setSaveState = (state: 'saving' | 'saved' | 'error') => {
    saveIndicator.dataset.state = state;
    saveLabel.textContent = state === 'saving' ? 'Salvando…' : state === 'error' ? 'Não foi possível salvar' : 'Alterações salvas';
  };
  let saveSequence = 0;
  const save = (next: UiPrefs) => {
    prefs = next;
    const sequence = ++saveSequence;
    error.hidden = true;
    setSaveState('saving');
    void (async () => {
      try {
        await actions.savePrefs(next);
        if (sequence === saveSequence) setSaveState('saved');
      } catch (e) {
        if (sequence === saveSequence) {
          setSaveState('error');
          showError(e);
        }
      }
    })();
  };

  shape.addEventListener('change', () => save({ ...prefs, shape: shape.value as Shape }));
  size.addEventListener('change', () => save({ ...prefs, default_size: size.value as DefaultSize }));
  sessionDir.addEventListener('change', () => save({ ...prefs, session_dir: sessionDir.value.trim() || null }));
  monitor.addEventListener('change', () => save({ ...prefs, monitor: monitor.value, ...UNPLACED }));
  q<HTMLButtonElement>('[data-action="center"]').addEventListener('click', () =>
    save({ ...prefs, monitor: monitor.value || prefs.monitor, ...UNPLACED }),
  );

  for (const t of root.querySelectorAll<HTMLButtonElement>('[data-tab]')) {
    t.addEventListener('click', () => activateTab(t));
    t.addEventListener('keydown', (event: KeyboardEvent) => {
      const tabs = [...root.querySelectorAll<HTMLButtonElement>('[data-tab]')];
      const index = tabs.indexOf(t);
      const next = event.key === 'ArrowDown' || event.key === 'ArrowRight' || event.key === 'Home' || event.key === 'End';
      const previous = event.key === 'ArrowUp' || event.key === 'ArrowLeft';
      if (!next && !previous) return;
      event.preventDefault();
      const target = event.key === 'Home' ? tabs[0] :
        event.key === 'End' ? tabs[tabs.length - 1] :
        tabs[(index + (next ? 1 : tabs.length - 1)) % tabs.length];
      activateTab(target);
      target.focus();
    });
  }

  function activateTab(activeTab: HTMLButtonElement): void {
    for (const tab of root.querySelectorAll<HTMLButtonElement>('[data-tab]')) {
      const active = tab === activeTab;
      tab.setAttribute('aria-selected', String(active));
      tab.tabIndex = active ? 0 : -1;
      q<HTMLElement>(`[data-panel="${tab.dataset.tab}"]`).hidden = !active;
    }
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
    visible.disabled = true;
    const now = await run(() => actions.setVisible(wanted));
    visible.checked = now ?? !wanted;
    visible.disabled = false;
  });
  autostart.addEventListener('change', async () => {
    const wanted = autostart.checked;
    autostart.disabled = true;
    const now = await run(() => actions.setAutostart(wanted));
    autostart.checked = now ?? !wanted;
    autostart.disabled = false;
  });
  hooks.addEventListener('click', async () => {
    hooks.disabled = true;
    hooks.setAttribute('aria-busy', 'true');
    hooks.textContent = hooksInstalled ? 'Removendo…' : 'Instalando…';
    const now = await run(() => actions.setHooks(!hooksInstalled));
    if (now !== undefined) hooksInstalled = now;
    hooks.disabled = false;
    hooks.removeAttribute('aria-busy');
    showHooks();
  });
}
