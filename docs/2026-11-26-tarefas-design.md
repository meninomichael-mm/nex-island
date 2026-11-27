# Tarefas e alertas no island

## Por que

O usuário tem compromissos em horários fixos (ex.: uma tarefa às 16h) e quer ser avisado alguns minutos antes, sem depender de outro app. O island já fica sempre visível no topo da tela; ele passa a lembrar dessas tarefas e, no horário do alerta, abre na versão máxima até o usuário confirmar.

Hoje o clique no island alterna entre o compacto e o máximo, o que só ocupa espaço sem mostrar nada novo. Essa função sai e o máximo passa a ter três usos: card do Claude (aprovação), lista de tarefas e alerta.

## O que entra

Referência visual: [mockups/tarefas.html](mockups/tarefas.html) (abrir pelo Vite: `http://localhost:1420/docs/mockups/tarefas.html`).

**Interação com o island**
- Clique no corpo do island não faz mais nada (remove `toggleSize`).
- Minimal + mouse em cima → Compact (comportamento atual, mantido).
- No fim do Compact há um botão só com ícone, **Tarefas**. Ele aparece apenas no Compact.
- Um ponto laranja no ícone indica tarefa em aberto cujo alerta já passou e foi dispensado com **Depois**. Não avisa alertas futuros.
- Clique no ícone abre o máximo com a **lista**.

**Lista**
- Cabeçalho: `‹ Hoje · qui 26/11 ›`, botão **+ Nova** e **✕**.
- ‹ › troca o dia; clique no rótulo do dia volta para hoje. Para outros dias o rótulo mostra a data (`sex 27/11`).
- Ordem: atrasadas (dias anteriores, em aberto) no topo, só quando o dia exibido é hoje; depois as em aberto do dia por horário; por fim as concluídas do dia, apagadas e riscadas.
- Cada linha: bolinha, horário, nome e, à direita, `alerta HH:MM` ou `atrasada · DD/MM`.
- Clique na bolinha conclui (ou reabre, se já concluída). Clique na linha abre o formulário preenchido.
- Mais tarefas do que cabe: a lista rola dentro do island (altura máxima do máximo continua 300px).
- Fechar: ✕, ou mouse fora do island por 3 s.

**Formulário**
- Campos: Nome (obrigatório), Descrição (opcional), Data (padrão: dia exibido na lista), Horário (obrigatório), Alerta (antecedência).
- Opções de antecedência: no horário, 5, 10, 15, 30 e 60 min antes. Padrão: 5 min.
- Botões: Salvar, Cancelar e, só na edição, Excluir (sem confirmação extra).
- Salvar e Cancelar voltam para a lista. Esc = Cancelar. Enter no Nome = Salvar.
- Enquanto o formulário está aberto, o island aceita teclado. Ao sair do formulário volta a não roubar foco e devolve o foco à janela que o tinha antes (ex.: o editor). *(decisão de design)*
- O formulário não fecha por mouse fora.

**Alerta**
- Momento do alerta = data + horário − antecedência, no fuso local do Windows.
- A partir desse momento, enquanto a tarefa estiver em aberto e o alerta não tiver sido dispensado, o alerta está ativo: o island abre no máximo com o rosto **Precisa de você** (no tema escolhido para essa expressão), mostrando `EM 5 MIN · 16:00` (ou `AGORA · 16:00` / `ATRASADA · 16:00` quando já passou do horário), nome, descrição, **Depois** e **Confirmar**.
- **Confirmar** conclui a tarefa; o island volta ao tamanho de antes.
- **Depois** dispensa o alerta sem concluir: a tarefa segue em aberto na lista (atrasada quando passar do horário), acende o ponto laranja e não alerta de novo. Mudar data, horário ou antecedência dela rearma o alerta.
- Reabrir uma tarefa concluída pela bolinha não rearma o alerta se o momento dele já passou (fica como dispensado).
- Island escondido pelas Configurações: um alerta ativo mostra o island mesmo assim. Quando não houver mais alerta ativo, ele volta a ficar escondido. A preferência salva não muda. Aprovações do Claude continuam como hoje.
- Vários alertas ativos: um por vez, paginados (`1/2`), como as aprovações.
- Alerta perdido (PC dormindo, app fechado): aparece assim que o app voltar, se a tarefa continuar em aberto.
- Sem "adiar" nesta versão.

**Prioridades no máximo**
1. Aprovação do Claude pendente.
2. Alerta ativo.
3. Lista/formulário abertos pelo usuário.

Se um alerta dispara com a lista ou o formulário aberto, o alerta passa na frente; ao confirmar, a lista/formulário volta como estava. Aprovação respondida → alerta volta, se ainda ativo.

## Fora do escopo

- Integração com o Outlook (a estrutura fica pronta: cada tarefa tem `source`).
- Tarefas recorrentes, adiar, som de alerta, notificação do Windows.
- Tela de tarefas na janela Configurações.
- Busca, filtros e histórico além da navegação por dia.

## O que seria um fracasso

- O alerta não aparecer porque o island recarregou, o PC dormiu ou o app reiniciou.
- O island roubar o foco do editor fora do formulário.
- Uma aprovação do Claude ficar escondida atrás de um alerta.
- Perder tarefas por gravação interrompida do arquivo.

## Abordagens

| Abordagem | Situação |
| --- | --- |
| **A. Tarefas e agendador no Rust** | Escolhida. `island-core` guarda as tarefas, calcula os alertas ativos e os coloca no snapshot que o front já recebe. O front só desenha e chama comandos. Alerta independe da tela do island; prioridade com aprovações fica num lugar só; o Outlook entra depois como outra fonte no mesmo módulo. |
| **B. Tudo no front** | Descartada. Mais rápida, mas o timer depende da tela viva, a prioridade fica dividida e o Outlook exigiria mover tudo para o Rust. |
| **C. Janela de Tarefas separada** | Descartada. Resolveria o foco de teclado, mas o usuário pediu a lista dentro do island. |

## Decisões

**Modelo (Rust, `crates/island-core/src/tasks/`)**
- `Task { id, title, description, date: "YYYY-MM-DD", time: "HH:MM", lead_minutes: u32, source: TaskSource, done_at: Option<u64>, alert_ack_at: Option<u64>, created_at: u64 }`.
- Alerta ativo = `done_at` vazio, `alert_ack_at` vazio e `alert_at <= agora`. Atrasada dispensada (ponto laranja) = `done_at` vazio, `alert_ack_at` preenchido e `alert_at <= agora`.
- `save_task` limpa `alert_ack_at` quando data, horário ou antecedência mudam. Uma tarefa nova ou reaberta cujo alerta já passou nasce com `alert_ack_at` preenchido (não alerta).
- `TaskSource { Manual }`, serializado em minúsculas, com fallback para `Manual` em valor desconhecido (mesmo padrão do `Theme`).
- `id`: hex aleatório, como o token da configuração.
- Data e hora guardadas como texto local (não UTC), porque o compromisso é "às 16h onde eu estiver".
- O cálculo `alert_at(task, tz)` é uma função pura testável; o fuso vem de quem chama.

**Persistência**
- `tasks.json` no mesmo diretório do `config.json`, gravado a cada mudança com arquivo temporário + rename.
- Arquivo ausente = lista vazia. Arquivo corrompido = renomeado para `tasks.json.bak-<timestamp>` e começa vazio. O erro aparece como aviso passageiro no island (rosto Erro por 10 s, como o Pronto), sem usar o `startup_error`, que esconderia as aprovações. *(decisão de design)*
- Concluídas com mais de 30 dias são removidas ao carregar.

**Snapshot**
- `IslandSnapshot` ganha `alerts: Vec<AlertView>` (`taskId, title, description, date, time, alertAt, dueAt`) e `overdue: bool` (alimenta o ponto laranja).
- `face` vira `surprised` quando há decisão **ou** alerta ativo.
- O laço de 1 s que já existe em `start_server` passa a comparar os alertas ativos e emite `island://snapshot` quando mudam.

**Comandos Tauri**
- `list_tasks(date) -> Vec<Task>`: tarefas do dia; se `date` for hoje, inclui as atrasadas em aberto.
- `save_task(task) -> Task`: cria (sem id) ou atualiza.
- `set_task_done(id, done) -> bool`, `snooze_alert(id) -> bool` (o **Depois**), `delete_task(id) -> bool`.
- O laço de 1 s chama `show()` na janela quando surge alerta ativo com o island escondido e `hide()` quando os alertas acabam e a preferência é escondido.
- Toda mudança emite `island://tasks` para a lista recarregar e reavalia os alertas na hora (sem esperar o próximo tick).
- `set_keyboard_focus(enabled)`: tira/põe `WS_EX_NOACTIVATE` e a resposta `MA_NOACTIVATE` do subclass de `WM_MOUSEACTIVATE`; ao ativar, guarda a janela em primeiro plano e traz o island com foco; ao desativar, devolve o foco à janela guardada.

**Front**
- `UiState` ganha `panel: 'none' | 'list' | 'form'`, `panelDate` e `alertIndex`.
- `size = 'expanded'` quando há decisão, alerta ou `panel !== 'none'`; senão o tamanho de repouso atual.
- O conteúdo do máximo segue a ordem de prioridades acima.
- Lista e formulário são módulos novos em `src/view/` (`tasks-list.ts`, `task-form.ts`), cada um com teste em jsdom.
- O ícone de Tarefas é um `<button>` no Compact; o ponto laranja vem de `snap.overdue`.
- O CSS novo fica em `src/styles/tasks.css`, importado por `src/styles/island.ts`.
- Datas exibidas em pt-BR (`qui 26/11`).

## Deixado para quem implementar

- Biblioteca de data/fuso no Rust (`chrono` com `Local` é o caminho esperado).
- Detalhes visuais finos (espaçamentos, cor do ponto, ícone exato) seguindo o mockup.
- Atalhos extras de teclado além de Esc e Enter.
