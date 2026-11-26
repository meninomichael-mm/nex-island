# Claude Island - design

Data: 2026-11-25 · Status: aprovado

## Intenção

Aplicativo pessoal para Windows, instalado como `.exe`, que exibe uma "ilha" preta no topo da
tela, no estilo Dynamic Island do iPhone. A ilha mostra um rostinho de robô animado que reflete o
que as sessões do Claude Code estão fazendo e permite responder pedidos de permissão sem trocar
de janela.

Motivo: hoje é preciso ficar olhando o VS Code para saber se um prompt terminou ou se o Claude
está parado esperando uma decisão. Com várias sessões abertas em repos diferentes, o tempo
parado passa despercebido.

## Objetivos

- Avisar, de forma visível e sem roubar o foco, quando um prompt termina.
- Avisar quando o Claude espera uma decisão e permitir **aprovar ou negar pela própria ilha**.
- Identificar de qual sessão ou projeto veio cada aviso.
- Ter personalidade: o rostinho é a interface, e a expressão comunica o estado.
- Ser leve o bastante para ficar aberto o dia todo.

## Não-objetivos (v1)

- Painel de informações do trabalho (cards do Jira, agenda, notificações de outros apps). A
  ilha nasce com espaço para isso, mas a v1 cobre só o Claude. *(Decisão minha: entrega o
  principal primeiro.)*
- Responder perguntas de múltipla escolha do Claude (`AskUserQuestion`) pela ilha. É viável,
  porque o hook pode devolver `updatedInput` com as respostas, mas fica para a v2. Na v1 elas
  avisam e oferecem "Abrir sessão".
- Suporte a macOS/Linux, multiusuário ou sincronização entre máquinas.

## Anti-objetivos

- A ilha não pode roubar o foco do teclado nem atrapalhar o que está na tela.
- Se a ilha estiver fechada ou travar, o Claude Code tem que continuar funcionando normalmente,
  com o prompt de permissão de sempre. A ilha nunca pode ser ponto de falha.
- Não pode aprovar nada sozinha. Toda aprovação vem de um clique.

## Abordagens consideradas

| Abordagem | Prós | Contras |
| --- | --- | --- |
| **Tauri (escolhida)** | Reaproveita o HTML/CSS do mockup; instalador ~10 MB; pouca memória; janela transparente sempre no topo | Parte nativa em Rust |
| Electron | Tudo em TypeScript/Node | ~150 MB e alto consumo de memória para algo sempre aberto |
| WPF / .NET | Nativo e leve | Animações refeitas em XAML; o mockup vira só referência |

Escolha do usuário: **Tauri**, por aproveitar o visual aprovado e ser leve rodando o dia todo.

## Decidido com o usuário

- Plataforma: Windows, distribuído como instalador `.exe`.
- Stack: Tauri.
- Decisões de permissão podem ser respondidas pela ilha (Aprovar / Negar / Abrir sessão).
- Visual: o mockup em [`mockups/robo-ilha.html`](mockups/robo-ilha.html) é a referência
  aprovada (rostinho, expressões, tamanhos e comportamento).

## Visual e comportamento

Referência executável: `mockups/robo-ilha.html`.

### Rosto

- Fundo preto da própria ilha; dois olhos em pílula vertical, ciano (`#7ef9ff`) com glow.
- Boca opcional, só no tamanho expanded.
- Desenhado com HTML/CSS, sem imagens. Transições com spring entre expressões.
- Piscada em intervalos aleatórios (1,8 s a 5,3 s, às vezes dupla), com squash nos olhos.
- Animações contínuas liberadas (não há a limitação das Live Activities do iOS).

### Estados

| Estado | Quando | Expressão |
| --- | --- | --- |
| idle | Nenhuma sessão trabalhando | Olhos abertos, piscando |
| thinking | Sessão processando um prompt | Olhos menores, olhando para cima e para os lados |
| happy | Prompt terminou | Olhos em arco (^ ^), pulinho; dura alguns segundos e volta a idle |
| surprised | Esperando decisão do usuário | Olhos redondos âmbar (`#ffd27a`) pulsando; ilha expande sozinha |
| error | Ferramenta ou sessão falhou | Olhos caídos vermelhos (`#ff6b6b`) |
| sleeping | Sem eventos há muito tempo | Olhos em linha, "z" flutuando |

Com várias sessões, a ilha mostra o estado de maior prioridade:
`surprised > error > happy > thinking > idle > sleeping`.

### Tamanhos

- **minimal**: só os olhos, bem pequenos.
- **compact** (padrão): olhos + uma linha com o projeto e um título curto.
- **expanded**: olhos maiores, boca, projeto, título, detalhe e botões.

Clique na ilha alterna entre compact e expanded. Em `surprised`, a ilha expande sozinha.

### Ações

- **Aprovar / Negar**: respondem o pedido de permissão pendente.
- **Abrir sessão**: traz para frente a janela do VS Code do projeto da sessão. Para sessões de
  CLI, tenta a janela do Windows Terminal; se não achar, não faz nada. *(Decisão minha.)*

### Várias decisões ao mesmo tempo

A ilha mostra a decisão mais antiga primeiro, com um contador ("1 de 3") e setas para navegar.
Cada decisão exibe sempre o projeto e a ferramenta, para não aprovar a coisa errada. Os botões
respondem só a decisão exibida. *(Decisão minha.)*

## Arquitetura

```
Claude Code (várias sessões, CLI e extensão do VS Code)
   │ hooks type "http" (~/.claude/settings.json)
   ▼  POST 127.0.0.1:<porta>/hooks/<evento>
Claude Island (Tauri)
   ├─ núcleo Rust: servidor HTTP local, estado das sessões, fila de decisões,
   │  bandeja, início com o Windows
   └─ webview: rostinho e UI (HTML/CSS/TS)
        │ clique em Aprovar/Negar
        ▼
   resposta HTTP do PermissionRequest → Claude Code
```

### Componentes

1. **App Tauri**
   - Janela sem borda, transparente, sempre no topo, centralizada no topo do monitor principal,
     sem ícone na barra de tarefas e sem receber foco ao aparecer.
   - Ícone na bandeja: mostrar/ocultar, iniciar com o Windows, sair.
   - Servidor HTTP local em `127.0.0.1`, porta fixa configurável, com token compartilhado.
   - Guarda o estado de cada sessão (`session_id`, projeto, estado, última mensagem, horário) e a
     fila de decisões pendentes.

2. **Hooks `http`** em `%USERPROFILE%\.claude\settings.json`, chave `hooks`, valendo para todos
   os projetos e para CLI e extensão do VS Code. Sem executável intermediário: o Claude Code
   faz `POST` com o JSON do evento direto no servidor da ilha.
   - Token no header `Authorization: Bearer <token>`, gravado literalmente no `settings.json`
     pelo próprio app ao instalar os hooks. O servidor recusa requisição sem token.
     *(Decisão minha: variável de ambiente só valeria depois de reiniciar o VS Code e os
     terminais; o arquivo é do usuário, e o servidor só escuta em `127.0.0.1`.)*
   - Eventos informativos: o servidor responde `200` vazio na hora.
   - `PermissionRequest`: o servidor segura a requisição até o clique e responde
     `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}`
     ou `"behavior":"deny"` com `message`.
   - Tempo de espera da decisão (escolha do usuário): se o prompt normal só aparece depois que o
     hook responde, a ilha segura o pedido por **30 s** (configurável) e então responde sem
     decisão, devolvendo o pedido ao prompt normal. Se o prompt normal aparece em paralelo, a
     ilha pode segurar até o `timeout` do hook. Nos dois casos, a ilha fica em surprised até o
     pedido ser resolvido por qualquer lado.
   - Ilha fechada ou sem resposta: a falha de um hook `http` não bloqueia, e o fluxo normal de
     permissão segue. Não usar `onFailure: "block"`.
   - O app instala ou remove esses hooks pelo menu da bandeja, preservando o resto do arquivo.

### Mapeamento de eventos

Campos comuns usados de todo evento: `session_id`, `cwd`, `hook_event_name`.

| Evento do Claude Code | Estado na ilha | Texto exibido |
| --- | --- | --- |
| `SessionStart` | registra a sessão (idle) | - |
| `UserPromptSubmit` | thinking | `session_title` ou início do `prompt` |
| `Stop` | happy por alguns segundos → idle | início de `last_assistant_message` |
| `StopFailure`, `PostToolUseFailure` | error | `error` / `tool_name` |
| `PermissionRequest` | surprised + Aprovar / Negar | `tool_name` e resumo de `tool_input` |
| `Notification` (`idle_prompt`, `elicitation_dialog`, `agent_needs_input`) | surprised + Abrir sessão | `message` |
| `Notification` (`permission_prompt`) | ignorado se já houver `PermissionRequest` pendente da sessão | - |
| `SessionEnd` | remove a sessão | - |
| Nenhum evento por N minutos | sleeping | - |

O projeto exibido é o nome da pasta do `cwd`.

### Decisão respondida fora da ilha

O prompt normal continua aparecendo no VS Code em paralelo, e vale o que decidir primeiro.
Quando o usuário responde lá, a requisição pendente fica órfã na ilha. A ilha descarta a decisão
pendente de uma sessão quando chega qualquer evento posterior dessa sessão (`PostToolUse`,
`PostToolUseFailure`, `PermissionDenied`, `Stop`) ou quando o Claude Code fecha a conexão.
Por isso `PostToolUse` e `PermissionDenied` também são registrados.

### Pontos a validar antes de construir

A documentação não confirma estes comportamentos. A primeira tarefa do plano é um teste rápido
de cada um:

1. Hook `PermissionRequest` sem resposta (ou com falha) cai no prompt normal.
2. `PermissionRequest` via hook `http` funciona igual na extensão do VS Code e na CLI.
3. A ilha percebe quando o Claude Code desiste da requisição (conexão fechada).
4. O prompt normal aparece **ao mesmo tempo** que o hook segura a requisição, e não só depois
   que o hook responde.

Se o item 1 falhar, a ilha não pode bloquear nada: a decisão vira só aviso + Abrir sessão.
Se o item 2 falhar só pelo tipo `http`, troca-se por um hook `command` mínimo que repassa o
JSON para o mesmo endpoint e devolve a resposta. *(Decisão minha.)*

## Deixado para quem constrói

- Estrutura de pastas, frontend (TS puro ou framework leve) e crates Rust.
- Servidor HTTP em Rust (ex.: axum) dentro do processo Tauri.
- Porta padrão, formato do token e local do arquivo de configuração.
- Tempo de `happy`, limite para `sleeping` e timeout de espera da decisão.
- Estratégia de foco da janela do VS Code a partir do `cwd` da sessão.
- Instalador (o Tauri gera MSI/NSIS).
