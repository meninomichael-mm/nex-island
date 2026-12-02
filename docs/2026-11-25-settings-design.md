# Configurações da NEX Island — design

## Por que

A ilha fica fixa no centro do monitor principal, com formato único e tamanho inicial fixo, e as opções
ficam escondidas no menu da bandeja. Com vários terminais abertos ao mesmo tempo, a ilha precisa poder
sair de cima do conteúdo e ocupar o mínimo de espaço.

## O que entra

- Janela **Configurações**, aberta pela bandeja. Toda alteração vale na hora, sem botão de salvar.
- Enquanto a janela de configurações estiver aberta, a ilha deixa temporariamente o modo "sempre no
  topo" para não cobrir a janela; essa prioridade é restaurada ao fechar as configurações.
- Janela ampla e redimensionável, com navegação lateral e cartões em colunas para separar exibição,
  posição, integração e opções do sistema. Em larguras menores, os cartões e temas refluem para uma
  coluna, mantendo a rolagem apenas no conteúdo.
- Identidade visual própria da NEX Island: marca inspirada na ilha, hierarquia editorial numerada,
  superfícies planas e acento teal/ciano, sem depender de sombras ou gradientes decorativos.
- Tema claro/escuro do sistema, com superfícies neutras e o ciano da ilha como cor de destaque.
- Estado do salvamento automático anunciado ao usuário, incluindo falhas de persistência.
- **Posição**: a ilha é arrastada com o mouse para qualquer ponto da tela e lembra onde ficou. A tela de
  configurações escolhe o monitor e tem o botão "Centralizar no topo".
- **Formato**:
  - `Flutuante` — pílula com espaço até a borda superior (formato atual).
  - `Notch` — colada no topo, cantos superiores curvados para fora, como se saísse da borda do monitor.
    No notch o arraste é só horizontal.
- **Tamanho padrão**: `Minimal` ou `Compact`. No Minimal, o mouse em cima abre o Compact e, ao sair,
  volta ao Minimal. Pedido de decisão continua abrindo a ilha expandida.
- **Opções da bandeja** migradas: hooks do Claude (instalar/remover), iniciar com o Windows, mostrar a ilha.
  A bandeja fica só com `Configurações` e `Sair`.
- **Ícone**: rosto do robô desenhado pelo próprio app.
  - Bandeja: acompanha a expressão atual e anima (olhos indo e voltando ao trabalhar, pulsando ao pedir
    decisão). Ícone de bandeja no Windows não aceita GIF; a animação é feita trocando quadros.
  - `.exe` e instalador: rosto tranquilo, estático (limite do Windows).

## Abordagens consideradas

- Arrastar livre com escolha de monitor — **escolhida** pelo usuário.
- Posições fixas (esquerda, centro, direita) — descartada: não permite tirar a ilha de cima de um terminal
  específico.

## Decisões de implementação (minhas)

- Preferências em `config.json`, chave `ui`: `shape`, `default_size`, `monitor`, `x` (centro da ilha em
  relação à borda esquerda do monitor, em pixels lógicos) e `y` (distância do topo, só no flutuante).
  Sem `x`, a ilha fica centralizada.
- Ao soltar a ilha, o monitor passa a ser aquele que contém o centro dela.
- Cálculo de posição e desenho do ícone ficam no `island-core`, testáveis sem Tauri.
