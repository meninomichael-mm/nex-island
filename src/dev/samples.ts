import type { AlertView, DecisionView, IslandSnapshot, SessionView, Task, UsageView } from '../types';

const session = (state: SessionView['state'], title: string, detail: string, project = 'api-orders'): SessionView => ({
  sessionId: `s-${project}`,
  project,
  state,
  source: 'claude',
  title,
  detail,
  updatedAt: Date.now(),
});

const decision = (id: string, project: string, toolName: string, summary: string): DecisionView => ({
  id,
  sessionId: `s-${project}`,
  project,
  toolName,
  summary,
  createdAt: Date.now(),
});

export const samples: Record<string, IslandSnapshot> = {
  idle: { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: false },
  thinking: {
    face: 'thinking',
    primary: session('thinking', 'Trabalhando…', 'Ajustando a migration de aprovação de movimentos.'),
    decisions: [],
    sessions: 1, alerts: [], overdue: false
  },
  happy: {
    face: 'happy',
    primary: session('happy', 'Pronto!', 'Migration criada e testes passando.'),
    decisions: [],
    sessions: 1, alerts: [], overdue: false
  },
  decide: {
    face: 'surprised',
    primary: session('surprised', 'Preciso de você', '', 'web-dashboard'),
    decisions: [
      decision('d1', 'web-dashboard', 'Bash', 'npm install'),
      decision('d2', 'api-store', 'Write', 'C:\\Users\\x\\api-store\\src\\app.ts'),
    ],
    sessions: 2, alerts: [], overdue: false
  },
  error: {
    face: 'error',
    primary: session('error', 'Deu ruim', 'Os testes falharam (3 de 42).', 'api-store'),
    decisions: [],
    sessions: 1, alerts: [], overdue: false
  },
  sleeping: { face: 'sleeping', primary: null, decisions: [], sessions: 1, alerts: [], overdue: false },
  alert: { face: 'surprised', primary: null, decisions: [], sessions: 0, alerts: [alertSample('a1', 'Reunião de deploy'), alertSample('a2', 'Enviar relatório')], overdue: false },
  overdue: { face: 'idle', primary: null, decisions: [], sessions: 0, alerts: [], overdue: true },
};

function alertSample(taskId: string, title: string): AlertView {
  const due = new Date(Date.now() + 5 * 60_000);
  const pad = (n: number) => String(n).padStart(2, '0');
  const date = `${due.getFullYear()}-${pad(due.getMonth() + 1)}-${pad(due.getDate())}`;
  const time = `${pad(due.getHours())}:${pad(due.getMinutes())}`;
  return { taskId, title, description: 'Validar checklist com o time de infra', date, time, dueAt: `${date}T${time}`, alertAt: `${date}T${time}` };
}

const taskSample = (id: string, title: string, date: string, time: string, doneAt: number | null = null): Task => ({
  id,
  title,
  description: '',
  date,
  time,
  leadMinutes: 5,
  source: 'manual',
  doneAt,
  alertAckAt: null,
  createdAt: 1,
});

export function sampleTasks(today: string, yesterday: string): Task[] {
  return [
    taskSample('y', 'Atualizar planilha', yesterday, '10:00'),
    taskSample('a', 'Reunião de deploy', today, '16:00'),
    taskSample('b', 'Enviar relatório', today, '17:30'),
    taskSample('c', 'Revisar PR #377', today, '09:00', 1),
  ];
}

export function sampleUsage(now: Date): UsageView {
  const at = (hours: number) => new Date(now.getTime() + hours * 3_600_000).toISOString();
  return { status: 'ok', session: { percent: 36, resets_at: at(3) }, weekly: { percent: 84, resets_at: at(100) } };
}
