# Compatibilidade com macOS — design

## Por que

A NEX Island só roda no Windows. A ideia é usar a mesma ilha no Mac (macOS mais recente), com paridade completa: tudo o que funciona no Windows funciona no Mac, inclusive trazer para a frente a janela da sessão ao clicar nela.

O desenvolvimento continua no Windows. O Mac é só para testar, então ele precisa receber uma build pronta sem depender de compilar localmente (compilar no Mac continua possível para iterar mais rápido).

## Objetivos

- O app compila, roda e passa nos testes no macOS (Apple Silicon e Intel).
- Paridade com o Windows: ilha acima de tudo (inclusive da barra de menus), sem roubar o foco, clique atravessando a parte transparente, hooks, aprovações, tarefas e alertas, botão Claude (abrir sessão e uso do plano), ícone na barra de menus, iniciar com o sistema e foco na janela da sessão.
- O Windows continua funcionando exatamente como hoje.
- Uma `.dmg` universal gerada no GitHub Actions, baixável no Mac.

## Fora do escopo

- Linux.
- Assinatura com Apple Developer ID e notarização (ver "Assinatura").
- Esconder a ilha em compartilhamento de tela (content protection): fica desligado, como hoje.
- Atalhos globais de teclado (não existem no Windows hoje).

## O que não pode acontecer

- Regressão no Windows.
- Pedir a permissão "Gravação de Tela" no Mac: assusta e não é necessária.
- Exigir certificado, segredo ou conta de desenvolvedor para instalar.
- Mac perder as permissões concedidas a cada versão nova sem que o README explique o que fazer.

## Abordagens consideradas

1. **Tudo nativo (`objc2`)** — janela, processos e foco direto nas APIs da Apple (incluindo a API de Acessibilidade). Mais rápido e só uma permissão, mas é o maior volume de `unsafe`, e é o código mais difícil de acertar sem um Mac à mão.
2. **Quase tudo por ferramentas do macOS** (`lsof`, `ps`, `osascript`) — fácil de testar à mão no Terminal, mas ~100–300 ms por clique e duas permissões. A janela da ilha precisaria de código nativo de qualquer jeito.
3. **Híbrido** — escolhida. Nativo (`objc2`, que o Tauri já traz) no que roda o tempo todo: nível e comportamento da janela, painel que não ativa, sem ícone no Dock, clique atravessando. Ferramentas do macOS no caminho que só roda ao clicar: descobrir o processo da sessão e trazer a janela certa para a frente. Espelha a estrutura do Windows (`focus.rs` já separa a lógica pura da parte do sistema).

Referência: o Perssua (Electron, macOS/Windows/Linux, código fechado) segue o mesmo desenho de sobreposição. A documentação pública dele confirma as armadilhas listadas abaixo (pasta de dados por sistema, permissões no Mac que exigem reabrir o app).

## Decisões

| Ponto | Decisão |
| --- | --- |
| Dependência `windows` | Vai para `[target.'cfg(windows)'.dependencies]`. No Mac entram `objc2`, `objc2-foundation` e `objc2-app-kit` em `[target.'cfg(target_os = "macos")'.dependencies]`, nas versões que o Tauri já usa. Sem `tauri-nspanel` (dependência por git, não oficial). |
| Pasta do usuário | `std::env::home_dir()` no lugar de `USERPROFILE` (`claude.rs`, `tray.rs`). Hoje, no Mac, "Instalar hooks" gravaria em um `.claude/settings.json` relativo. |
| Pasta de dados | Base de `config_dir()` vem de uma função pura por sistema: Windows `%APPDATA%` (igual a hoje), Mac `~/Library/Application Support`. A migração de `claude-island` continua igual. |
| Janela da ilha | No Mac, a janela vira um `NSPanel` (subclasse própria com `objc2`) com `NonactivatingPanel`: clicar não tira o foco do VS Code. `canBecomeKeyWindow` só retorna sim enquanto o formulário de tarefas pede teclado. Nível acima da barra de menus (`NSMainMenuWindowLevel + 1`), presente em todas as mesas e sobre apps em tela cheia (`CanJoinAllSpaces`, `Stationary`, `FullScreenAuxiliary`, `IgnoresCycle`). |
| `set_always_on_top` | `settings.rs` liga e desliga o "sempre no topo" ao abrir as Configurações; no Mac isso volta o nível para o de janela flutuante. Uma função `window::set_topmost` reaplica o nível próprio no Mac e chama `set_always_on_top` no Windows. |
| Dock | `ActivationPolicy::Accessory` no `setup`: sem ícone no Dock nem no Cmd+Tab, como o `skipTaskbar` no Windows. |
| Foco do teclado (`set_keyboard_focus`) | Mac: guarda o app que está à frente (`NSWorkspace.frontmostApplication`), torna o painel janela-chave e ativa o app; ao desligar, devolve a frente ao app guardado. Mesmo comando que o front já chama. |
| Clique atravessando (`set_hit_region`) | O Mac não tem região de janela. O comando guarda o retângulo; uma tarefa a cada ~50 ms lê a posição do cursor e chama `set_ignore_cursor_events(true)` fora do retângulo e `false` dentro. Com `rect: null`, a janela inteira recebe cliques. O teste "está dentro?" é função pura. |
| Posição e notch | `place()` no Mac usa `set_position`/`set_size` (o caminho que já existe fora do Windows). `MonitorBox` ganha `top_inset` (`NSScreen.safeAreaInsets.top`, 0 sem notch e no Windows). No formato notch, num Mac com notch físico, a ilha começa logo abaixo do notch (`y = m.y + top_inset`); sem notch, no topo como hoje. Contornar o notch ficou descartado (reescreveria o layout). |
| Botão Claude — abrir sessão | Mac (Terminal.app): grava um script `.command` temporário (`cd '<pasta>' && exec claude`, com a pasta escapada para shell) e roda `open -a Terminal <script>`. Não pede a permissão de Automação, que `osascript` pediria. Pasta padrão `~/Documents/GitHub`, igual ao Windows. |
| Botão Claude — uso do plano | No Mac, o Claude Code guarda o login no Chaveiro, não em `~/.claude/.credentials.json`. Ordem: arquivo (se existir), depois `security find-generic-password -s "Claude Code-credentials" -w`. O JSON tem o mesmo formato, então `read_token` não muda. Na primeira vez o macOS pergunta se libera o acesso ao Chaveiro ("Sempre permitir"). |
| Foco na sessão — processo | `pid_of_peer`: `lsof -nP -iTCP:<porta do cliente> -sTCP:ESTABLISHED -Fp`, ignorando o próprio pid. `parent_map`: `ps -axo pid=,ppid=`. Os dois com parsers puros e testados. |
| Foco na sessão — janela | Lista as janelas dos processos da cadeia por AppleScript (System Events: nome do processo, `unix id`, nomes das janelas) e escolhe com a lógica que já existe (`pick_session_window`). Traz para a frente com `AXRaise` + `frontmost`. Nunca usa `CGWindowListCopyWindowInfo` (os títulos exigiriam Gravação de Tela). |
| Títulos no Mac | O VS Code no Mac usa ` — ` como separador e não termina com "Visual Studio Code"; o processo é "Code"; o terminal é "Terminal" ou "iTerm2". `pick_window` passa a aceitar os dois separadores e reconhece VS Code e terminal pelo nome do processo por sistema. Testes com títulos reais do Mac. |
| Permissões | Foco na sessão precisa de Acessibilidade (e o macOS pede uma vez a Automação para "System Events"). Sem Acessibilidade: o clique devolve `false`, a ilha mostra um aviso curto, e o app abre o painel certo (`x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility`). O teste usa `AXIsProcessTrusted`. |
| Ícone na barra de menus | O tray do Tauri já funciona no Mac. Clique esquerdo abre as Configurações, como hoje. |
| Iniciar com o sistema | O plugin já usa `LaunchAgent` no Mac. No front, o texto fica "Iniciar com o macOS" no Mac e "Iniciar com o Windows" no Windows. `SettingsView` ganha `platform` (`"windows"` ou `"macos"`). O placeholder da pasta das sessões segue o mesmo campo. |
| Copiar e colar | Com `Accessory`, o Mac não mostra menu, mas Cmd+C/V/X/A nos campos dependem do menu Editar do app. Manter o menu padrão do Tauri no Mac e conferir no teste manual. |
| Bundle | `bundle.targets` passa a `["nsis", "dmg", "app"]`; o `icon.icns` já existe. `bundle.macOS.minimumSystemVersion` = `"12.0"` (para `safeAreaInsets`). |

## Build e entrega

- Novo workflow `.github/workflows/macos.yml`, disparado em `pull_request` para `main` e `workflow_dispatch`: roda `npm test` e `cargo test --workspace` em `macos-latest`, gera `npm run tauri build -- --target universal-apple-darwin` e publica a `.dmg` como artifact do Actions (sem criar Release).
- O `workflow_dispatch` do `release.yml` publica Release, por isso a build de teste do Mac fica em outro arquivo.
- `release.yml`: o job `test` vira matriz (`windows-latest`, `macos-latest`) e o `release` passa a anexar também a `.dmg` universal. Release continua só por tag.
- No Windows, `cargo check --target aarch64-apple-darwin -p nex-island` é tentado para pegar erros antes do CI. Se algum build script precisar do SDK da Apple, o CI do Mac decide.

## Assinatura

- Objetivo: a `.dmg` instala em qualquer Mac, como o `.exe` no Windows, sem segredo nem certificado de ninguém.
- Sem Apple Developer ID e notarização, nenhum app baixado abre direto no macOS. Na primeira abertura o Mac bloqueia, e no macOS 15+ o caminho é **Ajustes do Sistema → Privacidade e Segurança → Abrir Mesmo Assim** (uma vez). É o equivalente ao "O Windows protegeu o computador" do `.exe` sem assinatura. O README explica.
- A build usa assinatura ad hoc (`bundle.macOS.signingIdentity: "-"`), gratuita e obrigatória no Apple Silicon. Sem secrets no CI.
- Efeito colateral aceito: a assinatura ad hoc muda a cada versão, então depois de atualizar o macOS pode pedir de novo Acessibilidade e o acesso ao Chaveiro. O README explica como remover e adicionar o app de novo em Privacidade e Segurança.
- Se um dia houver Developer ID, o `tauri-action` usa os secrets `APPLE_CERTIFICATE`, `APPLE_ID` etc. sem mudar código.

## Testes

- Unitários (rodam no Windows e no Mac): base da pasta de dados por sistema; parsers de `lsof` e `ps`; títulos de janela do Mac no `pick_window`; script `.command` e escape da pasta; "cursor dentro do retângulo"; `island_rect` com `top_inset`; leitura do token pelo Chaveiro com saída simulada do `security`.
- Front: o texto de "Iniciar com…" e o placeholder conforme `platform` (Vitest, no padrão de `form.test.ts`).
- Os testes atuais com caminhos do Windows (`launch_uses_windows_terminal_first`, títulos `Code.exe`) passam a `#[cfg(windows)]` quando dependem do sistema.
- O código nativo do Mac não tem teste automatizado. Vai uma lista de conferência manual no README (seção macOS):
  - ilha acima da barra de menus e em tela cheia
  - não rouba o foco
  - clique atravessa a parte transparente
  - formulário de tarefas aceita digitação e Cmd+V
  - aprovar e negar pedidos
  - alerta aparece com a ilha oculta
  - botão Claude abre o Terminal e mostra o uso
  - foco na sessão com VS Code e com Terminal
  - iniciar com o macOS
  - permissões mantidas após instalar uma build nova

## Fica a cargo de quem implementar

- Estrutura dos módulos do Mac (ex.: `focus.rs` com `mod mac` ao lado de `mod win`, `window.rs` com blocos `cfg`). Seguir o padrão atual de `#[cfg(windows)]` / `#[cfg(not(windows))]`, trocando `not(windows)` por `target_os = "macos"` onde houver implementação.
- Intervalo exato do acompanhamento do cursor e o momento de pausá-lo (ex.: com a ilha oculta).
- Texto dos avisos (português, no tom dos atuais).
- README: seção de instalação e desenvolvimento no Mac.
