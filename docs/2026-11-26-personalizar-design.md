# Aba Personalizar: temas de expressão

## Por que

O rosto da ilha tem um único visual. A ideia é personalizar por época e por gosto, começando por um tema de Natal, sem perder o rosto atual.

## O que entra

- A janela Configurações passa a ter duas abas:
  - **Geral:** o conteúdo atual.
  - **Personalizar:** a nova aba.
- Há oito temas, cada um com as 6 expressões (Ocioso, Pensando, Pronto, Precisa de você, Erro e Dormindo). Referências visuais: [mockups/temas.html](mockups/temas.html) e [mockups/kimetsu.html](mockups/kimetsu.html).

  | Tema | Grupo | Chave | Visual |
  | --- | --- | --- | --- |
  | Clássico | — | `classic` | O rosto atual. |
  | Natal | — | `xmas` | Gorro, neve e enfeites. |
  | Pixel retrô | — | `pixel` | Blocos verdes, linhas de CRT e animação quadro a quadro. |
  | Gatinho | — | `cat` | Orelhas, pupilas em fenda e bigodes na altura dos olhos, sem boca. |
  | Nezuko | Kimetsu no Yaiba | `nezuko` | Olhos rosa com pupila em fenda e bambu na boca. |
  | Muzan | Kimetsu no Yaiba | `muzan` | Olhar de fúria com esclera injetada, íris vermelha e sorriso com presas; sem piscada aleatória. |
  | Douma | Kimetsu no Yaiba | `douma` | Íris arco-íris com kanji, sorriso fixo e gelo caindo. |
  | Madara | Naruto | `madara` | Sharingan, Mangekyō Eterno e Rinnegan conforme a expressão. |

- Os temas com grupo aparecem no seletor dentro de um grupo com o nome da obra, depois dos temas sem grupo. Detalhes em [2026-11-26-kimetsu-naruto-design.md](2026-11-26-kimetsu-naruto-design.md).
- A aba Personalizar lista as 6 expressões. Cada linha tem:
  - o nome da expressão;
  - uma prévia animada;
  - um seletor com os 8 temas.
- No topo da aba, o seletor **"Aplicar a todas"** coloca o mesmo tema nas 6 expressões de uma vez.
- Toda alteração vale na hora, sem botão de salvar, como no resto da tela.
- Na ilha, cada expressão usa o tema escolhido para ela. Exemplo: com Pensando = Natal e Pronto = Gatinho, a ilha troca de tema ao terminar o trabalho.
- O padrão é Clássico em todas as expressões. Uma configuração antiga, sem temas, abre assim.

## Fora do escopo

- **Ícone da bandeja e do `.exe`:** continuam no Clássico.
- **Troca automática por data** (Natal em dezembro, por exemplo): não entra.
- **Temas criados pelo usuário ou importados:** não entram.
- **Cor da marca de origem:** o asterisco do Claude não muda com o tema.

## O que seria um fracasso

- Decoração (gorro ou orelhas) cortada ou vazando para fora da pílula no Minimal ou no Compact.
- Troca de expressão que "pisca" o rosto ou reinicia a animação de forma brusca, pior do que acontece hoje.
- Tema que deixa o texto ou os botões da ilha expandida ilegíveis.

## Abordagens

| Abordagem | Situação |
| --- | --- |
| **A. Tema por expressão, em CSS** | Escolhida. A ilha recebe a classe `t-<tema>` conforme a expressão atual, e cada tema é uma folha de estilo. A marcação do rosto ganha os elementos de decoração (orelhas, gorro e camada de efeito), ocultos por padrão. Acrescentar um tema é escrever um arquivo de CSS e uma linha na lista de temas. |
| **B. Rosto em SVG ou canvas por tema** | Descartada. Dá mais controle do desenho, mas reescreve o rosto atual e as animações, e não ganha nada que o CSS do mockup já não mostre. |
| **C. Um tema global único** | Descartada. Foi o usuário que pediu a escolha por expressão. |

## Decisões

**Preferências**
- O `UiPrefs` ganha `themes`, com um campo por expressão (`idle`, `thinking`, `happy`, `surprised`, `error`, `sleeping`).
- Cada campo é `classic`, `xmas`, `pixel` ou `cat`. Um campo ausente vale `classic`.
- O salvamento passa pelo `save_ui_prefs` e pelo evento `island://prefs` que já existem.

**CSS**
- O Clássico continua em `face.css`.
- Os outros temas ficam em `src/styles/themes/<tema>.css`. Os seletores são sempre presos ao tema, no formato `.island.t-<tema>.s-<expressão>`.

**Decorações**
- As decorações ficam dentro de `.face-inner`, que já é escalado por tamanho. Assim, encolhem junto com o rosto.
- No Minimal e no Compact, cada tema ajusta escala e posição para a decoração caber inteira na pílula.
- Isso se confere por captura de tela nos três tamanhos e nos dois formatos (Flutuante e Notch), e não por teste automatizado.

**Prévia na aba Personalizar**
- Usa a mesma marcação e o mesmo CSS da ilha, sempre no tamanho expandido, com a expressão fixa.

## Fica a cargo de quem implementar

- Ajuste fino de tamanhos e posições das decorações em cada tamanho de pílula.
- Piscar (`blink.ts`): um tema pode desligar a piscada aleatória onde ela brigar com a própria animação (por exemplo, a piscada quadro a quadro do Pixel).
- Ordem e texto das opções do seletor, mantendo os nomes da tabela acima.

## Testes esperados

**Rust (core)**
- Padrão Clássico em todas as expressões.
- Configuração antiga sem `themes` carrega o padrão.
- Ida e volta do JSON preservando os temas.

**Front (ilha)**
- A ilha recebe `t-<tema>` conforme a expressão atual.
- A classe troca quando a expressão muda.
- As preferências novas são aplicadas sem recarregar.

**Front (Configurações)**
- A troca de abas funciona.
- O seletor de uma expressão salva só aquela expressão.
- "Aplicar a todas" salva as 6.
- A aba Geral continua funcionando como hoje.
