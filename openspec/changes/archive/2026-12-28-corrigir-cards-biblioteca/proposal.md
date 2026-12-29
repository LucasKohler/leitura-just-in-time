# corrigir-cards-biblioteca
Trilha: Curta
Orquestrador: claude (a pedido do Lucas) · Revisor: Codex
## Contrato
Problema: fora de 1440x900, passar o mouse em um card da biblioteca destaca o vizinho, e os botões "Abrir leitor" e "Mapa" piscam e perdem o clique. Com a janela maximizada, não dá para abrir nenhum livro.
Cenários:
1. WHEN o mouse está sobre um card, em 1440x900, 1920x1057 ou 960x640 THEN só aquele card fica destacado
2. WHEN o mouse para sobre "Abrir leitor" ou "Mapa" THEN os botões continuam visíveis, e o clique abre a tela do livro certo
3. WHEN o clique é no corpo do card THEN o leitor abre naquele livro
4. WHEN o mouse sai dos cards THEN nenhum fica destacado
5. WHEN a janela é estreita THEN a grade usa menos colunas, com card de no mínimo 220px, e os botões não se sobrepõem
Fora de escopo: PDFium, outras telas, marcação Markdown (`**`) que aparece no objetivo do card, regras do `telas.md`.
Risco e como desfazer: baixo; `git revert` basta.
Dependências novas: nenhuma
Migração: nenhuma
## Notas técnicas
- O destaque nasce do próprio card desenhado; `geometria()` devolve a última área desenhada.
- Diferença em relação ao protótipo: as ações aparecem em todos os cards (registrada na ficha da tela).
- Subiu de Direta para Curta pelo tamanho: 615 linhas no `classificar_risco`, a maior parte em `tests/`.
