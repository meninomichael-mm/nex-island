export type Face = 'sleeping' | 'idle' | 'thinking' | 'happy' | 'error' | 'surprised';

export type Source = 'claude';

export interface SessionView {
  sessionId: string;
  project: string;
  state: Face;
  source: Source | null;
  title: string;
  detail: string;
  updatedAt: number;
}

export interface DecisionView {
  id: string;
  sessionId: string;
  project: string;
  toolName: string;
  summary: string;
  createdAt: number;
}

export interface IslandSnapshot {
  face: Face;
  primary: SessionView | null;
  decisions: DecisionView[];
  sessions: number;
}

export type Theme = 'classic' | 'xmas' | 'pixel' | 'cat';
export type FaceThemes = Record<Face, Theme>;

export type Shape = 'floating' | 'notch';
export type DefaultSize = 'minimal' | 'compact';
export type Anchor = 'left' | 'right';

export interface UiPrefs {
  shape: Shape;
  default_size: DefaultSize;
  monitor: string | null;
  anchor: Anchor;
  left: number | null;
  right: number | null;
  y: number | null;
  themes: FaceThemes;
}

export interface MonitorOption {
  name: string;
  label: string;
}

export interface SettingsView {
  prefs: UiPrefs;
  monitors: MonitorOption[];
  currentMonitor: string;
  hooksInstalled: boolean;
  autostart: boolean;
  islandVisible: boolean;
}
