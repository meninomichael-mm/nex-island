import type { DecisionView, IslandSnapshot, SessionView } from '../types';

const session = (state: SessionView['state'], title: string, detail: string, project = 'api-mate'): SessionView => ({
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
  idle: { face: 'idle', primary: null, decisions: [], sessions: 0 },
  thinking: {
    face: 'thinking',
    primary: session('thinking', 'Trabalhando…', 'Ajustando a migration de aprovação de movimentos.'),
    decisions: [],
    sessions: 1,
  },
  happy: {
    face: 'happy',
    primary: session('happy', 'Pronto!', 'Migration criada e testes passando.'),
    decisions: [],
    sessions: 1,
  },
  decide: {
    face: 'surprised',
    primary: session('surprised', 'Preciso de você', '', 'portal-mate'),
    decisions: [
      decision('d1', 'portal-mate', 'Bash', 'npm install'),
      decision('d2', 'api-store', 'Write', 'C:\\Users\\x\\api-store\\src\\app.ts'),
    ],
    sessions: 2,
  },
  error: {
    face: 'error',
    primary: session('error', 'Deu ruim', 'Os testes falharam (3 de 42).', 'api-store'),
    decisions: [],
    sessions: 1,
  },
  sleeping: { face: 'sleeping', primary: null, decisions: [], sessions: 1 },
};
