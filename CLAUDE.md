# Leitura Just-in-Time — regras do projeto

O brief completo está no `README.md`. Os livros ficam em `livros/` (fora do git), e os mapas e relatórios em `relatorios/<livro>/`.

## Revisão obrigatória dos relatórios

Depois de criar ou alterar um mapa ou relatório em `relatorios/`, e **antes de entregá-lo ao usuário**:

1. Chame o subagente `revisor-relatorios` passando o caminho do arquivo.
2. Se o veredito for **REPROVADO**, corrija os bloqueantes e chame o revisor de novo. Repita no máximo 2 vezes. Se ainda reprovar, entregue o relatório dizendo o que ficou pendente.
3. Se for **APROVADO COM AJUSTES**, aplique os ajustes que fizerem sentido. Não precisa revisar de novo.
4. Na entrega, diga em uma linha o veredito e o que foi corrigido.

## Convenções

- Relatórios seguem a ordem do livro. A classe (🔴/🟡/⚪) decide como ler, não quando.
- Nome do arquivo: `NN-titulo-do-capitulo.md` (ex.: `03-modularity.md`).
- Para checar cópia literal sem o revisor: `python scripts/verificar_trechos.py <relatorio> livros/<livro>.txt`.
