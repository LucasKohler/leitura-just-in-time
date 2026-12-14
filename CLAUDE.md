# Leitura Just-in-Time — regras do projeto

O brief completo está no `README.md`. Os livros ficam em `livros/` (fora do git), e os mapas e relatórios em `relatorios/<livro>/`.

## Revisão obrigatória dos relatórios

Depois de criar ou alterar um mapa ou relatório em `relatorios/`, e **antes de entregá-lo ao usuário**:

1. Chame o subagente `revisor-relatorios` passando o caminho do arquivo.
2. Se o veredito for **REPROVADO**, corrija os bloqueantes e chame o revisor de novo. Repita no máximo 2 vezes. Se ainda reprovar, entregue o relatório dizendo o que ficou pendente.
3. Se for **APROVADO COM AJUSTES**, aplique os ajustes que fizerem sentido. Não precisa revisar de novo.
4. Na entrega, diga em uma linha o veredito e o que foi corrigido.

## Leitor HTML

O usuário lê os relatórios pelo `leitor.html`, gerado a partir dos .md (o arquivo gerado fica fora do git).

- **Sempre** que criar ou alterar um .md em `relatorios/` (ou o `README.md`/`CLAUDE.md`), rode `python scripts/gerar_leitor.py` depois da revisão e antes da entrega.
- Para mudar o visual ou o comportamento, edite `leitor/template.html`, nunca o `leitor.html`.
- O leitor descobre sozinho cada pasta em `relatorios/`. Ele só funciona bem se as convenções abaixo forem seguidas.

## Novo livro: convenções

Quando o usuário enviar um livro novo:

1. **PDF/EPUB:** copie para `livros/<slug>.pdf`. O slug fica em minúsculas, com hífens, e inclui a edição se houver (ex.: `designing-data-intensive-applications-2e`). Extraia o texto para `livros/<slug>.txt` com `pdftotext -enc UTF-8` (páginas separadas por form feed).
2. **Pasta:** crie `relatorios/<slug>/` com o mesmo slug.
3. **`objetivo.md`:** a primeira linha é `# <Título do livro> (<edição>)`, que vira o nome do livro no leitor. Depois vêm autores, editora/ano, arquivo, tipo (arquitetura/engenharia ou produto, com a compressão alvo), status e o objetivo de aprendizado do usuário.
4. **`00-mapa.md`:** começa com `# Mapa do livro — <título>`. Logo abaixo do cabeçalho, registra o deslocamento entre página impressa e página do PDF. Segue a estrutura do brief: tese central, conceitos-chave, classificação 🔴/🟡/⚪ por capítulo, ordem de leitura e índice de conceitos com páginas.
5. **Relatórios:** um arquivo por capítulo, `NN-titulo-do-capitulo.md`, onde NN é o número do capítulo com 2 dígitos. A primeira linha é `# Cap. N — <Título>`. A segunda é um blockquote com a classe (🔴/🟡/⚪), as páginas impressas, as páginas do PDF e o tempo estimado, porque o leitor lê a classe desse cabeçalho.

## Convenções gerais

- Relatórios seguem a ordem do livro. A classe (🔴/🟡/⚪) decide como ler, não quando.
- Para checar cópia literal sem o revisor: `python scripts/verificar_trechos.py <relatorio> livros/<livro>.txt`.
