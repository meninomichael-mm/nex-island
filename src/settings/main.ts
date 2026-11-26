import '../styles/island';
import '../styles/settings.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { SettingsView, UiPrefs } from '../types';
import { renderSettings, type SettingsActions } from './form';

const root = document.getElementById('app')!;

const actions: SettingsActions = {
  savePrefs: (prefs: UiPrefs) => invoke('save_ui_prefs', { prefs }),
  setHooks: (enabled) => invoke<boolean>('set_hooks', { enabled }),
  setAutostart: (enabled) => invoke<boolean>('set_autostart', { enabled }),
  setVisible: (visible) => invoke<boolean>('set_island_visible', { visible }),
};

async function load() {
  renderSettings(root, await invoke<SettingsView>('get_settings'), actions);
}

void load();
void listen('island://prefs', () => {
  if (!root.contains(document.activeElement) || document.activeElement === document.body) void load();
});
