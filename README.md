<div align="center">

<img src="docs/images/hero.gif" alt="NEX Island mostrando as expressões: ocioso, pensando, pronto, precisa de você, erro e dormindo" width="720">

# NEX Island

**Uma ilha no topo da tela, no estilo Dynamic Island, que mostra em tempo real o que o Claude Code está fazendo.**<br>
Aprove pedidos, acompanhe tarefas e veja o uso do plano sem trocar de janela.

![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D6?logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-12%2B-000000?logo=apple&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-núcleo-DEA584?logo=rust&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-front-3178C6?logo=typescript&logoColor=white)
[![Release](https://img.shields.io/github/v/release/meninomichael-mm/nex-island?color=d97757)](../../releases)

[Instalação](#instalação) · [Funcionalidades](#funcionalidades) · [Temas](#temas-de-expressão) · [Desenvolvimento](#desenvolvimento)

</div>

---

## Funcionalidades

| | |
| --- | --- |
| 🙂 **Rosto que reage** | Seis expressões acompanham o estado das sessões: ocioso, pensando, pronto, precisa de você, erro e dormindo. |
| ✅ **Aprova pela ilha** | Pedidos de permissão aparecem em texto legível, com **Aprovar**, **Negar** e **Abrir sessão**. |
| ⏰ **Tarefas com alerta** | Lista do dia com criação rápida e alerta que abre a ilha na hora certa, mesmo oculta. |
| 📊 **Uso do plano** | Passe o mouse no botão Claude para ver a sessão de 5 horas e o limite semanal. |
| 🎭 **8 temas** | Cada expressão pode ter um tema próprio: Clássico, Natal, Pixel retrô, Gatinho, Nezuko, Muzan, Douma e Madara. |
| 🔒 **100% local** | Tudo roda em `127.0.0.1`. Nada sai da máquina. |

### Acompanha o Claude Code

A expressão do rosto muda com o estado das sessões. Ao lado dele aparecem o projeto e o que está acontecendo.

<p align="center">
  <img src="docs/images/compact.png" alt="Ilha no tamanho compacto" width="520">
</p>

### Aprova ou nega pela ilha

Quando o Claude pede permissão, a ilha abre com o pedido em texto legível. A ferramenta aparece em letra pequena acima da descrição (Bash, Write, WebFetch, AskUserQuestion…). Com vários pedidos ao mesmo tempo, as setas navegam entre eles.

<p align="center">
  <img src="docs/images/approval.gif" alt="Pedido de permissão com navegação entre pedidos" width="720">
</p>

### Tarefas com alerta

No tamanho compacto, o botão ☰ abre a lista do dia, com navegação entre dias e criação de tarefas (nome, descrição, data, horário e antecedência do alerta). Marcar o círculo conclui ou reabre a tarefa.

<p align="center">
  <img src="docs/images/tasks.gif" alt="Lista de tarefas: concluir, navegar entre dias e criar uma tarefa" width="720">
</p>

No horário do alerta a ilha aparece, mesmo se estiver oculta, com **Depois** (adia e marca como atrasada) e **Confirmar** (conclui a tarefa). Pedidos do Claude têm prioridade sobre alertas.

<p align="center">
  <img src="docs/images/alert.gif" alt="Alerta de tarefa com os botões Depois e Confirmar" width="720">
</p>

### Botão Claude

No tamanho compacto, o botão com o logo do Claude (ao lado do ☰):

- **Clique:** abre uma aba nova no Windows Terminal rodando `claude` na pasta configurada (padrão `Documents\GitHub`). Sem Windows Terminal, abre um console comum. No macOS, abre o Terminal na pasta configurada (padrão `~/Documents/GitHub`).
- **Mouse parado em cima (meio segundo):** a ilha expande e mostra o uso do plano — sessão atual (janela de 5 horas) e semanal de todos os modelos, com o percentual e quando cada limite zera. Azul até 79%, laranja de 80% a 94%, vermelho a partir de 95%. O painel também tem o botão "Nova sessão".

<p align="center">
  <img src="docs/images/usage.gif" alt="Painel de uso do plano ao passar o mouse no botão Claude" width="720">
</p>

O uso vem do mesmo endpoint que o `/usage` do Claude Code consulta, autenticado com o login de `~/.claude/.credentials.json` (no macOS, do Chaveiro, item "Claude Code-credentials"; na primeira vez o macOS pergunta se libera o acesso: clicar em **Sempre permitir**). O token é lido só localmente e enviado só para a Anthropic; o resultado fica em cache por 2 minutos. O endpoint não é documentado: se mudar, a ilha mostra "Uso indisponível" e o clique continua funcionando.

### Temas de expressão

Em **Configurações → Personalizar**, cada expressão pode usar um tema diferente, ou o mesmo tema para todas com "Aplicar a todas".

<p align="center">
  <img src="docs/images/themes.gif" alt="Temas alternando na mesma expressão" width="720">
</p>

| Tema | Grupo |
| --- | --- |
| Clássico, Natal, Pixel retrô, Gatinho | — |
| Nezuko, Muzan, Douma | Kimetsu no Yaiba |
| Madara | Naruto |

![Temas Clássico, Natal, Pixel retrô e Gatinho em todas as expressões](docs/images/themes.png)

![Temas Nezuko, Muzan, Douma e Madara em todas as expressões](docs/images/anime-themes.png)

### Configurações

- **Formato:** flutuante ou notch (saindo do topo da tela).
- **Tamanho padrão:** compacto, ou mínimo (abre ao passar o mouse).
- **Monitor e posição:** escolha da tela e arraste da ilha para qualquer ponto do topo.
- **Pasta das sessões novas:** onde o botão Claude abre o terminal.
- **Iniciar com o Windows** (ou com o macOS).

## Instalação

1. Baixar o `NEX Island_<versão>_x64-setup.exe` em [Releases](../../releases).
2. Executar o instalador. Ele não é assinado: na tela "O Windows protegeu o computador", clicar em **Mais informações → Executar assim mesmo**. A instalação é por usuário e não pede administrador.
3. Abrir a NEX Island, ir em **Configurações** e clicar em **Instalar hooks**.
4. Reiniciar as sessões do Claude Code abertas, para carregarem os hooks.

Requisitos: Windows 10/11 com WebView2 (já incluso no Windows 11) e uma versão do Claude Code com hooks HTTP.

### macOS

1. Baixar o `NEX Island_<versão>_universal.dmg` em [Releases](../../releases) (Apple Silicon e Intel).
2. Abrir a `.dmg` e arrastar a NEX Island para **Aplicativos**.
3. Abrir a NEX Island. O app não é assinado pela Apple, então na primeira vez o macOS bloqueia: ir em **Ajustes do Sistema → Privacidade e Segurança**, rolar até o aviso da NEX Island e clicar em **Abrir Mesmo Assim**. É o equivalente ao "O Windows protegeu o computador".
4. A ilha fica no ícone da barra de menus (não aparece no Dock). Ir em **Configurações** e clicar em **Instalar hooks**, depois reiniciar as sessões do Claude Code.
5. Para clicar numa sessão e ir até a janela do VS Code ou do Terminal, o macOS pede **Acessibilidade** (Ajustes do Sistema → Privacidade e Segurança → Acessibilidade → ativar a NEX Island) e, uma vez, permissão para controlar o "System Events".

Requisitos: macOS 12 ou mais recente.

Depois de atualizar para uma versão nova, o macOS pode esquecer as permissões (o app não tem assinatura fixa da Apple). Se o clique na sessão parar de funcionar, remover a NEX Island da lista de Acessibilidade (botão **−**) e ativar de novo.

### Como a conexão funciona

- Na primeira execução, o app cria `%APPDATA%\nex-island\config.json` (no macOS, `~/Library/Application Support/nex-island/config.json`) com a porta (padrão `47823`) e um token aleatório. Dados de versões anteriores em `%APPDATA%\claude-island` são migrados automaticamente para a nova pasta, sem sobrescrever arquivos já existentes.
- **Instalar hooks** grava em `~/.claude/settings.json` hooks HTTP para `http://127.0.0.1:<porta>/hooks/<evento>`, com o cabeçalho `Authorization: Bearer <token>`. Antes de gravar, faz backup em `settings.json.nex-island.bak`.
- Tudo roda em `127.0.0.1`: nada sai da máquina.
- Se a porta estiver ocupada, a ilha mostra "Porta ocupada".

As tarefas ficam em `%APPDATA%\nex-island\tasks.json`. Tarefas concluídas há mais de 30 dias são removidas.

## Desenvolvimento

Pré-requisitos: Node.js 22+, Rust estável e os [pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/) (no Windows, Build Tools do C++ e Windows SDK; no macOS, `xcode-select --install`).

```bash
npm install
npm run tauri dev
```

No servidor de desenvolvimento (`http://localhost:1420`) a ilha roda em modo demonstração, sem o app nativo: as teclas `1` a `8` alternam entre estados de exemplo (ocioso, pensando, pronto, pedido de permissão, erro, dormindo, alerta e atrasada), e as tarefas de exemplo podem ser concluídas e criadas. É o modo usado para gerar as imagens e GIFs deste README.

| Comando | O que faz |
| --- | --- |
| `npm test` | Testes do front (Vitest) |
| `cargo test --workspace` | Testes do núcleo e do app (Rust) |
| `npm run tauri build` | Gera o instalador em `target/release/bundle/nsis/` (Windows) |
| `npm run tauri build -- --target universal-apple-darwin` | Gera a `.dmg` em `target/universal-apple-darwin/release/bundle/dmg/` (macOS; antes, `rustup target add aarch64-apple-darwin x86_64-apple-darwin`) |

Cada push numa branch que não seja `main` roda o workflow [`macos.yml`](.github/workflows/macos.yml): testes no Windows e no macOS e uma `.dmg` de teste em **Actions → Build macOS → Artifacts** (`nex-island-macos-dmg`).

### Conferência manual no macOS

O código nativo do macOS não tem teste automático. Antes de publicar, conferir:

- [ ] A ilha fica acima da barra de menus, em todas as mesas e sobre apps em tela cheia; no MacBook com notch, no formato notch, fica logo abaixo do notch.
- [ ] Trocar a ilha entre a tela do MacBook e um monitor externo (Configurações → Monitor) a coloca na posição e no tamanho certos.
- [ ] Clicar na ilha não tira o foco do app da frente.
- [ ] O clique atravessa a parte transparente em volta da ilha.
- [ ] O formulário de tarefas aceita digitação e Cmd+V; ao fechar, o foco volta ao app anterior.
- [ ] Aprovar e negar pedidos do Claude.
- [ ] O alerta de tarefa aparece com a ilha oculta.
- [ ] O botão Claude abre o Terminal na pasta certa e o hover mostra o uso.
- [ ] Clicar numa sessão traz para a frente a janela do VS Code e a do Terminal.
- [ ] Iniciar com o macOS.
- [ ] Depois de instalar uma versão nova, as permissões continuam (ou o passo de reativar a Acessibilidade resolve).

### Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `crates/island-core` | Núcleo em Rust: servidor dos hooks, estado das sessões, tarefas e configuração |
| `src-tauri` | App Tauri: janela, bandeja, foco, comandos e alertas |
| `src` | Front em TypeScript: ilha, painel de tarefas, configurações e temas (`src/styles/themes`) |
| `docs` | Designs, planos e mockups de cada funcionalidade |

## Publicação

O workflow [`release.yml`](.github/workflows/release.yml) roda os testes no Windows e no macOS e publica o instalador `.exe` e a `.dmg` em Releases a cada tag `v*`:

1. Atualizar a versão em `package.json`, `src-tauri/tauri.conf.json` e `src-tauri/Cargo.toml`.
2. Commitar, criar a tag e enviar:

   ```bash
   git tag v0.2.0
   git push origin main --tags
   ```

O workflow também pode ser disparado à mão em **Actions → Release → Run workflow**, publicando a versão que está no `tauri.conf.json`.
