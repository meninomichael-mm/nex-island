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

export interface AlertView {
  taskId: string;
  title: string;
  description: string;
  date: string;
  time: string;
  dueAt: string;
  alertAt: string;
}

export interface IslandSnapshot {
  face: Face;
  primary: SessionView | null;
  decisions: DecisionView[];
  sessions: number;
  alerts: AlertView[];
  overdue: boolean;
}

export type TaskSource = 'manual';

export interface Task {
  id: string;
  title: string;
  description: string;
  date: string;
  time: string;
  leadMinutes: number;
  source: TaskSource;
  doneAt: number | null;
  alertAckAt: number | null;
  createdAt: number;
}

export interface TaskInput {
  id: string | null;
  title: string;
  description: string;
  date: string;
  time: string;
  leadMinutes: number;
}

export type Theme = 'classic' | 'xmas' | 'pixel' | 'cat' | 'nezuko' | 'muzan' | 'douma' | 'madara';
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
  center: number | null;
  y: number | null;
  themes: FaceThemes;
  session_dir: string | null;
}

export interface UsageBar {
  percent: number;
  resets_at: string | null;
}

export type UsageView =
  | { status: 'ok'; session: UsageBar; weekly: UsageBar }
  | { status: 'unavailable'; reason: string };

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
  platform: 'windows' | 'macos';
}
