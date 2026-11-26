# Marca de origem ao lado do rosto

## Por que

Hoje a ilha só recebe eventos do Claude Code, mas outros canais de notificação vão entrar. Cada sessão precisa mostrar de onde veio, e a do Claude precisa indicar quando ele está trabalhando.

## O que entra

- Cada sessão tem uma origem (`source`). Hoje a única é `claude`, porque o servidor de hooks só atende o Claude Code.
- Ao lado do rosto aparece a marca da origem da sessão principal:
  - **Claude:** asterisco laranja (`#D97757`).
  - **Trabalhando:** a marca anima, alternando os glifos `· ✢ ✳ ✶ ✻ ✽`, como o spinner do Claude Code.
  - **Outros estados ativos** (precisa de você, pronto, erro): a marca fica parada.
  - **Ocioso, dormindo ou sem sessão:** a marca some.
- **Minimal:** com a marca visível, a pílula alarga para 84px.
- **Compact:** a marca fica entre o rosto e o texto.
- **Expandido:** a marca fica no canto superior direito do rosto.

## Abordagens

| Abordagem | Situação |
| --- | --- |
| **A. Origem como dado da sessão e marca por origem** | Escolhida. Um novo canal só precisa declarar a própria origem e a própria marca. |
| **B. Animação fixa do Claude no rosto** | Descartada. É mais simples, mas teria de ser refeita quando outro canal entrar. |

## Decisões de implementação

- A origem fica em `SessionView.source`. O store marca toda sessão como `claude`. Quando entrar outro canal, a origem passa a vir no evento.
- A animação usa `content` em keyframes de CSS. O WebView2 é Chromium e anima `content` de forma discreta.
