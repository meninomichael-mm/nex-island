# Temas Kimetsu no Yaiba e Naruto

## Por que

Ampliar a personalização do rosto com olhares de personagens de anime, agrupados por obra no seletor de temas.

## O que entra

- Dois grupos novos no seletor de temas da aba Personalizar (e no "Aplicar a todas"):
  - **Kimetsu no Yaiba:** Nezuko, Muzan e Douma.
  - **Naruto:** Madara.
- Os temas atuais (Clássico, Natal, Pixel retrô, Gatinho) continuam no topo da lista, fora de grupo.
- Cada tema tem as 6 expressões. Referência visual: [mockups/kimetsu.html](mockups/kimetsu.html).

| Tema | Chave | Visual |
| --- | --- | --- |
| Nezuko | `nezuko` | Olhos rosa com pupila em fenda; bambu na boca; bochechas coradas em Pronto e Dormindo; marcas de oni (chifrinhos) no Erro; cabeça tombada ao dormir. |
| Muzan | `muzan` | Olhar de fúria: esclera clara com veias vermelhas e contorno escuro, íris vermelha pequena com pupila em fenda, olhos inclinados para dentro e brilho "respirando". No Expandido, sorriso largo com presas (mais largo em Pronto, fechado em Pensando, dentes cerrados no Erro). Íris e pupila contraídas em Precisa de você; chifrinhos e tremor no Erro. |
| Douma | `douma` | Íris arco-íris com os kanji 上弦 e 弐; sorriso fixo em todas as expressões, inclusive no Erro; cristais de gelo caindo, mais rápidos em Precisa de você e Erro. |
| Madara | `madara` | Sharingan de 3 tomoe (Ocioso); tomoe girando (Pensando); Rinnegan com sorriso de canto (Pronto); Mangekyō Eterno girando (Precisa de você); Mangekyō com lágrima de sangue e tremor (Erro). |

- No Minimal e no Compact somem bambu, boca, kanji, efeitos de fundo e chifrinhos. Ficam a cor e o formato do olho; Nezuko e Muzan mantêm a fenda; o Sharingan do Madara continua visível.

## Fora do escopo

- Imagens oficiais ou arquivos de imagem: todo desenho é CSS.
- Ícone da bandeja e do `.exe`.
- Grupos novos além desses dois.

## O que seria um fracasso

- Decoração vazando ou cortada na pílula pequena.
- Piscada aleatória desfazendo a inclinação dos olhos do Muzan.
- Animação de rosto (tremor, inclinação, pulo) apagando a escala do tamanho da pílula.

## Abordagens

| Abordagem | Situação |
| --- | --- |
| **A. Um CSS por tema, como os atuais** | Escolhida. Segue o padrão da aba Personalizar: `src/styles/themes/<tema>.css`, uma linha na lista de temas e uma variante no `Theme` do Rust. |
| **B. Imagens (PNG/SVG) dos olhos** | Descartada. Pesa o instalador, não escala bem entre tamanhos e foge do estilo do rosto. |

## Decisões

- `Theme` (Rust e TS) ganha `nezuko`, `muzan`, `douma` e `madara`. Valor desconhecido continua caindo em `classic`.
- A lista `THEMES` ganha um campo opcional `group`. O seletor monta `<optgroup>` por grupo, na ordem da lista.
- Seletores sempre presos ao tema: `.island.t-<tema>.s-<expressão>`. Olhos individuais por `:first-child` / `:nth-child(2)`; decorações laterais usam `.head-l` / `.head-r`; efeito de fundo usa `.deco.fx`.
- Animações aplicadas em `.face-inner` sempre incluem `scale(var(--s))`.
- Muzan entra na lista de temas sem piscada aleatória (`blink.ts`).

## Fica a cargo de quem implementar

- Ajuste fino de tamanhos e posições por tamanho de pílula, conferido por captura de tela.

## Testes esperados

- **Rust:** os quatro temas novos fazem ida e volta no JSON.
- **Front (Configurações):** o seletor tem 8 opções, com os grupos "Kimetsu no Yaiba" e "Naruto"; escolher um tema novo salva só aquela expressão.
- **Front (ilha):** a ilha recebe `t-madara` (por exemplo) conforme a expressão.
- **Piscada:** não pisca com `t-muzan`.
