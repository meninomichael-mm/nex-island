# Botão Claude — design

## Por que

Abrir uma sessão nova do Claude Code e conferir quanto do limite de uso já foi consumido exige trocar de janela (terminal e claude.ai). O botão na ilha resolve as duas coisas sem sair do que se está fazendo.

## O que faz

No tamanho compacto, ao lado do botão ☰ (Tarefas), entra um botão com o logo do Claude.

- **Clique:** abre uma aba nova no Windows Terminal, na janela mais recente, rodando `claude` na pasta configurada.
- **Mouse em cima:** a ilha cresce para o tamanho expandido e mostra o uso, no mesmo formato da tela de limites do claude.ai:

```
 ✳  Uso do Claude
    Sessão atual          ███████░░░░░░░  36%   zera às 13:10
    Semanal (todos)       █░░░░░░░░░░░░░   6%   zera sáb., 05:00
```

  O painel abre depois de 400 ms com o mouse parado sobre o botão; um clique antes disso abre a sessão. O painel tem o botão "Nova sessão". Ao tirar o mouse da ilha, ela volta ao tamanho anterior (continua expandida se houver pedido de permissão ou alerta).

## Decisões

| Ponto | Decisão |
| --- | --- |
| Pasta da sessão | Padrão `%USERPROFILE%\Documents\GitHub`. Campo "Pasta das sessões novas" em Configurações para trocar. |
| Terminal | `wt.exe -w 0 nt -d <pasta> claude`. Sem Windows Terminal: console comum (`cmd /c start`) na pasta. Pasta configurada inexistente: usa `Documents\GitHub`; se também não existir, a pasta do usuário. |
| Fonte do uso | `GET https://api.anthropic.com/api/oauth/usage`, com o token de `~/.claude/.credentials.json` e o cabeçalho `anthropic-beta: oauth-2025-04-20`. Campos `five_hour` e `seven_day` (`utilization`, `resets_at`). |
| Onde a busca roda | No backend Rust (`src-tauri`), com `reqwest`. O token não chega ao front e só é enviado para a Anthropic. |
| Frequência | Só quando o mouse entra no botão. Resultado guardado por 2 minutos; dentro desse prazo não há nova chamada. |
| "Tooltip" | A janela do app tem o tamanho da ilha, então um balão fora dela seria cortado. A própria ilha cresce, como no painel de tarefas. |
| Falha | Sem token, sem rede ou resposta em formato inesperado: a ilha mostra "Uso indisponível" com o motivo curto (ex.: "faça login no Claude Code"). O clique continua funcionando. |
| Prioridade | Pedido de permissão e alerta de tarefa vencem o hover: com um deles na tela, o botão não aparece (a ilha já está expandida). |
| Cores das barras | Azul até 79%, laranja de 80% a 94%, vermelho a partir de 95%. |

## Abordagens consideradas

1. **Backend busca no hover, com cache de 2 minutos** — escolhida. Poucas chamadas, token fora do front, número no máximo 2 minutos defasado.
2. **Backend consulta a cada 5 minutos** — tooltip instantâneo e possibilidade de colorir o botão perto do limite, ao custo de chamadas o dia todo e mais código (agendador, push ao front). Pode ser acrescentada depois sem refazer a 1.
3. **Front busca pelo plugin HTTP do Tauri** — descartada: expõe o token ao webview e exige liberar rede no front.

## Fora do escopo

- Escolher a pasta a cada clique ou listar projetos recentes.
- Limite semanal por modelo (Opus/Sonnet) e créditos extras.
- Alerta automático ao chegar perto do limite.

## Riscos

- O endpoint de uso não é documentado e pode mudar sem aviso. Nesse caso só o painel de uso para de funcionar ("Uso indisponível").
- O token do Claude Code expira e é renovado pelo próprio Claude Code. A ilha só lê o arquivo, nunca renova; com token vencido, mostra "Uso indisponível — abra o Claude Code para renovar o login".

## Para quem constrói

- Logo: SVG inline do asterisco do Claude, na cor laranja `#d97757`, do mesmo tamanho do ☰.
- Formato da hora de reset: hoje → `zera às HH:MM`; outro dia → `zera <dia abreviado>., HH:MM`, em pt-BR e no fuso local.
- Testes: Rust para a leitura do token, o parse da resposta e o cache; Vitest para o botão, o hover e a renderização das barras (incluindo cores e "Uso indisponível").
