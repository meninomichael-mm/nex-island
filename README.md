# NEX Island

Uma "ilha" no topo da tela do Windows, no estilo Dynamic Island, com um rostinho animado que mostra o que as sessões do Claude Code estão fazendo. Pela própria ilha dá para aprovar ou negar pedidos de permissão e acompanhar uma lista de tarefas com alertas, sem trocar de janela.

![Ilha no tamanho compacto](docs/images/compact.png)

## O que faz

### Acompanha o Claude Code

A expressão do rosto muda com o estado das sessões: ocioso, pensando, pronto, precisa de você, erro e dormindo. Ao lado do rosto aparecem o projeto e o que está acontecendo.

### Aprova ou nega pela ilha

Quando o Claude pede permissão, a ilha abre com o pedido em texto legível. A ferramenta aparece em letra pequena acima da descrição (Bash, Write, WebFetch, AskUserQuestion…). Com vários pedidos ao mesmo tempo, as setas navegam entre eles.

![Pedido de permissão](docs/images/approval.png)

### Tarefas com alerta

No tamanho compacto, o botão ☰ abre a lista do dia, com navegação entre dias e criação de tarefas (nome, descrição, data, horário e antecedência do alerta). Marcar o círculo conclui ou reabre a tarefa.

![Lista de tarefas](docs/images/tasks.png)

No horário do alerta a ilha aparece, mesmo se estiver oculta, com **Depois** (adia e marca como atrasada) e **Confirmar** (conclui a tarefa). Pedidos do Claude têm prioridade sobre alertas.

![Alerta de tarefa](docs/images/alert.png)

### Botão Claude

No tamanho compacto, o botão com o logo do Claude (ao lado do ☰):

- **Clique:** abre uma aba nova no Windows Terminal rodando `claude` na pasta configurada (padrão `Documents\GitHub`). Sem Windows Terminal, abre um console comum.
- **Mouse parado em cima (meio segundo):** a ilha expande e mostra o uso do plano — sessão atual (janela de 5 horas) e semanal de todos os modelos, com o percentual e quando cada limite zera. Azul até 79%, laranja de 80% a 94%, vermelho a partir de 95%. O painel também tem o botão "Nova sessão".

O uso vem do mesmo endpoint que o `/usage` do Claude Code consulta, autenticado com o login de `~/.claude/.credentials.json`. O token é lido só localmente e enviado só para a Anthropic; o resultado fica em cache por 2 minutos. O endpoint não é documentado: se mudar, a ilha mostra "Uso indisponível" e o clique continua funcionando.

### Temas de expressão

Em **Configurações → Personalizar**, cada expressão pode usar um tema diferente, ou o mesmo tema para todas com "Aplicar a todas".

| Tema | Grupo |
| --- | --- |
| Clássico, Natal, Pixel retrô, Gatinho | — |
| Nezuko, Muzan, Douma | Kimetsu no Yaiba |
| Madara | Naruto |

![Temas Clássico, Natal, Pixel retrô e Gatinho](docs/images/themes.png)

![Temas Nezuko, Muzan, Douma e Madara](docs/images/anime-themes.png)

### Configurações

- **Formato:** flutuante ou notch (saindo do topo da tela).
- **Tamanho padrão:** compacto, ou mínimo (abre ao passar o mouse).
- **Monitor e posição:** escolha da tela e arraste da ilha para qualquer ponto do topo.
- **Pasta das sessões novas:** onde o botão Claude abre o terminal.
- **Iniciar com o Windows.**

## Instalação

1. Baixar o `NEX Island_<versão>_x64-setup.exe` em [Releases](../../releases).
2. Executar o instalador. Ele não é assinado: na tela "O Windows protegeu o computador", clicar em **Mais informações → Executar assim mesmo**. A instalação é por usuário e não pede administrador.
3. Abrir a NEX Island, ir em **Configurações** e clicar em **Instalar hooks**.
4. Reiniciar as sessões do Claude Code abertas, para carregarem os hooks.

Requisitos: Windows 10/11 com WebView2 (já incluso no Windows 11) e uma versão do Claude Code com hooks HTTP.

### Como a conexão funciona

- Na primeira execução, o app cria `%APPDATA%\nex-island\config.json` com a porta (padrão `47823`) e um token aleatório. Dados de versões anteriores em `%APPDATA%\claude-island` são migrados automaticamente para a nova pasta, sem sobrescrever arquivos já existentes.
- **Instalar hooks** grava em `~/.claude/settings.json` hooks HTTP para `http://127.0.0.1:<porta>/hooks/<evento>`, com o cabeçalho `Authorization: Bearer <token>`. Antes de gravar, faz backup em `settings.json.nex-island.bak`.
- Tudo roda em `127.0.0.1`: nada sai da máquina.
- Se a porta estiver ocupada, a ilha mostra "Porta ocupada".

As tarefas ficam em `%APPDATA%\nex-island\tasks.json`. Tarefas concluídas há mais de 30 dias são removidas.

## Desenvolvimento

Pré-requisitos: Node.js 22+, Rust estável e os [pré-requisitos do Tauri 2 para Windows](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev
```

No servidor de desenvolvimento (`http://localhost:1420`), as teclas numéricas alternam entre estados de exemplo da ilha (a lista aparece no console).

| Comando | O que faz |
| --- | --- |
| `npm test` | Testes do front (Vitest) |
| `cargo test --workspace` | Testes do núcleo e do app (Rust) |
| `npm run tauri build` | Gera o instalador em `target/release/bundle/nsis/` |

### Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `crates/island-core` | Núcleo em Rust: servidor dos hooks, estado das sessões, tarefas e configuração |
| `src-tauri` | App Tauri: janela, bandeja, foco, comandos e alertas |
| `src` | Front em TypeScript: ilha, painel de tarefas, configurações e temas (`src/styles/themes`) |
| `docs` | Designs, planos e mockups de cada funcionalidade |

## Publicação

O workflow [`release.yml`](.github/workflows/release.yml) roda os testes e publica o instalador em Releases a cada tag `v*`:

1. Atualizar a versão em `package.json`, `src-tauri/tauri.conf.json` e `src-tauri/Cargo.toml`.
2. Commitar, criar a tag e enviar:

   ```bash
   git tag v0.2.0
   git push origin main --tags
   ```

O workflow também pode ser disparado à mão em **Actions → Release → Run workflow**, publicando a versão que está no `tauri.conf.json`.
