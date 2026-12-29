# fluxo-leitura
Trilha: Curta
Orquestrador: claude (a pedido do Lucas) · Revisor: codex
## Contrato
Problema: a barra do topo é só desenho (busca, menu, ajustes e caminho não clicam), não há volta à Biblioteca no Estúdio nem na Fixação, a página do PDF abre pequena, só existe foco para o PDF e o leitor deixa andar pelo livro inteiro.
Cenários:
1. WHEN estou em qualquer tela THEN o caminho no topo começa por "Biblioteca", e clicar em cada parte dele leva àquela tela.
2. WHEN clico no ícone de menu THEN a lista lateral some ou volta. WHEN clico no nome do livro na lateral THEN escolho outro livro.
3. WHEN clico na busca ou uso Ctrl+K em qualquer tela THEN digito ali mesmo, sem sair da tela. Na Biblioteca ela acha livros e conceitos; dentro de um livro, acha capítulos, conceitos e trechos das páginas disponíveis. Esc fecha.
4. WHEN abro um capítulo THEN o leitor só mostra as páginas que o relatório cobre: a faixa do capítulo mais as páginas que ele cita fora dela. Setas, contador, busca e links respeitam isso, e o contador usa o número impresso ("17 / 36").
5. WHEN o capítulo não tem relatório THEN ele aparece apagado como "Pendente" e não abre.
6. WHEN escolho Relatório, Híbrido ou PDF THEN vejo só o texto (em coluna confortável), os dois ou só a página. Na Fixação as opções são Perguntas, Híbrido e PDF.
7. WHEN abro o PDF THEN a página ocupa a largura do painel, até 1.100 px, nítida em qualquer zoom; 100% é o tamanho real da página. Modo e zoom continuam ao trocar de capítulo ou de aba.
8. WHEN troco de página ou de capítulo THEN a leitura começa no topo. As setas ← e → trocam de página, menos quando estou digitando.
9. WHEN abro a Fixação THEN o PDF começa no capítulo, não na capa do livro.
10. WHEN leio um relatório, um mapa ou um card THEN não aparecem `**` nem `*` crus, o cabeçalho sai sem pedaços soltos ("· ·") e as tabelas aparecem como tabelas, com os títulos das colunas.
11. WHEN olho o topo THEN não há os três círculos nem o ícone de ajustes, que não fazem nada.
Fora de escopo: o cálculo do progresso do livro, divisória arrastável no Híbrido, interface em 150% na janela mínima, tela Enviar além do topo.
Risco e como desfazer: `git revert` de cada PR basta; nenhum relatório nem livro é alterado.
Dependências novas: nenhuma
Migração: nenhuma
Aprovação: Lucas, em 2026-12-28 ("Aprovo a spec")
Fatias: 4, no `tasks.md`
## Notas técnicas
Páginas disponíveis: lista ordenada calculada do cabeçalho do relatório ("PDF 41–60"), com o mapa como reserva, mais as citações navegáveis. EPUB não tem páginas fixas: fica sem limite.
Nitidez: hoje a página é desenhada em `zoom_pct / 100` e esticada; passa a ser desenhada no tamanho exibido.
Conferir em 960x640, 1440x900 e 1918x1064. As capturas `app.png` e as fichas das telas mudam; as diferenças do protótipo ficam registradas nelas.
Limite aceito pelo Lucas em 2026-12-28 ("Pode fazer o merge"), já existente antes deste change: com a mesma pergunta aberta em duas janelas, se uma salva o rascunho no instante em que a outra salva a resposta verificada, a verificada pode se perder, porque ler, mesclar e gravar o arquivo de estado não é uma operação única.
