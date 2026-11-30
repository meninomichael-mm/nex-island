# Ilha centralizada — design

## Por que

Com mínimo e compacto na mesma altura, a troca entre os dois deve parecer a ilha "abrindo" para os lados. Hoje a ilha fica presa pela borda esquerda (ou direita, quando arrastada para perto da borda direita) e cresce só para um lado.

## O que muda

- A ilha guarda a posição do **centro horizontal**. Mínimo, compacto e expandido crescem igualmente para os dois lados a partir dele.
- No mínimo o rosto fica centralizado; no compacto e no expandido, no canto esquerdo, sempre. O espelhamento para a direita (âncora direita) deixa de existir.
- Perto da borda da tela, a ilha encosta na borda em vez de ser cortada (comportamento atual mantido).
- Arrastar salva o centro (`center`, em pixels lógicos a partir da borda esquerda do monitor).
- Configuração antiga sem `center`: deriva o centro de `left` + metade da largura de referência (348 px) ou, com âncora direita, de `right`. Sem nenhum dos dois: centro do monitor.
- "Centralizar no topo" e troca de monitor limpam `center`.

## Abordagens

1. **Âncora pelo centro** — escolhida. Única que faz a ilha crescer para os dois lados.
2. Manter âncora esquerda/direita e animar só o conteúdo — descartada: a janela continuaria crescendo para um lado.

## Fora do escopo

- Mudar a altura ou o tamanho de qualquer estado.
- Tocar na faixa clara com "×" relatada (é a aba do navegador atrás da ilha).
