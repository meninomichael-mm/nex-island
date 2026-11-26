# Resultados do spike de hooks

Data: 2026-11-25 · Claude Code 2.1.328 · Script: `spike/hook-probe.mjs` · Projeto de teste:
`spike/sandbox` (hooks em `.claude/settings.local.json`, só nesse projeto).

## Como rodar

```bash
cd spike
PROBE_MODE=hold node hook-probe.mjs          # modos: hold | allow | empty | error
# em outro terminal ou no VS Code, abrir spike/sandbox e pedir:
# "Use the Write tool to create a file named probe.txt containing the word hi"
```

`echo` e outros comandos já liberados nas permissões do usuário não geram `PermissionRequest`.
Usar uma escrita de arquivo.

## Resultados

| # | Ponto | CLI `-p` (automático) | CLI interativo | Extensão VS Code |
| --- | --- | --- | --- | --- |
| 1 | Sem resposta / falha volta ao prompt normal | Resposta vazia → fluxo normal (no `-p`, negado). Consistente com o esperado | Pendente | Não se aplica: o prompt normal já aparece junto com a ilha |
| 2 | `PermissionRequest` via `http` funciona | **OK**: `allow` após 2 s liberou o `Write` | Pendente | **OK**: Aprovar na ilha liberou o `Bash` |
| 3 | Ilha percebe desistência (conexão fechada) | Não testável no `-p` | Pendente | Coberto pelo teste `client_disconnect_removes_decision`; não observado no VS Code |
| 4 | Prompt normal aparece em paralelo ao hook | Não testável no `-p` | Pendente | **Sim**: o prompt do VS Code aparece junto com a ilha |

Observações:

- Eventos recebidos no `-p`: `UserPromptSubmit`, `PermissionRequest`, `PostToolUse`, `Stop`,
  `SessionEnd`. `SessionStart` não chegou no `-p`, o que confirma a necessidade de criar a sessão
  no primeiro evento.
- Na negação por resposta vazia, não chegou `PermissionDenied` nem `PostToolUse`; o próximo
  evento da sessão foi `Stop`.

## Decisão

- `decision_mode = "hold"`, `hold_seconds = 570` (margem de 30 s abaixo do `timeout` de 600 s do
  hook). Como o prompt do VS Code aparece em paralelo, a espera longa não atrasa quem responde no
  próprio VS Code.
- Hook `http` mantido.
- Clique na ilha não tira o foco do VS Code (janela com `focusable: false`), validado em
  2026-11-25.
