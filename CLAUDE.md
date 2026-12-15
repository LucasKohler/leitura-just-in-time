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
- As citações de página nos relatórios viram links que abrem o PDF original na página certa, num painel ao lado do relatório.

## Uma sessão por livro

O usuário trabalha cada livro numa sessão própria, e várias podem estar abertas ao mesmo tempo nesta pasta. Para não atrapalhar as outras:

- Mexa só em `livros/<slug>.*` e `relatorios/<slug>/` do **seu** livro.
- Não altere arquivos compartilhados (`README.md`, `CLAUDE.md`, `leitor/`, `scripts/`, `.claude/`) sem o usuário pedir. Se uma mudança neles parecer necessária, proponha em vez de fazer.
- Ao commitar, adicione só os arquivos do seu livro (`git add relatorios/<slug>/`), nunca `git add -A`. Commit só quando o usuário pedir.
- `leitor.html` é gerado e fica fora do git. Qualquer sessão pode regenerá-lo, porque ele sempre lê todos os livros.
- Para retomar um livro numa sessão nova, leia `relatorios/<slug>/objetivo.md` e o `00-mapa.md`, veja quais `NN-*.md` já existem e continue pela ordem.

## Fluxo de um livro

1. **Receber:** o usuário envia o livro e o objetivo de aprendizado. Se faltar o objetivo, pergunte antes de começar.
2. **Preparar:** copie o livro, extraia o texto e crie `objetivo.md` (convenções abaixo). Descubra o deslocamento entre página impressa e página do PDF.
3. **Mapa (Etapa 1 do brief):** leia o sumário, a introdução, a conclusão e o começo de cada capítulo. Gere o `00-mapa.md`. Calibre a classificação pela compressão alvo do tipo do livro (seção 3 do README).
4. **Relatórios (Etapa 2):** sob demanda, um por capítulo ou tema, no formato do README e dos relatórios já existentes (veja `relatorios/fundamentals-of-software-architecture/` como referência). Use a stack e o objetivo do usuário nos exemplos de mundo real.
5. **Fixação (Etapa 3):** quando o usuário responder às perguntas, avalie. Se ele travar, aprofunde só o ponto em que travou.
6. **Sempre:** revisor → ajustes → `python scripts/gerar_leitor.py` → entregar (também com `SendUserFile` quando o usuário estiver no celular).

## Novo livro: convenções

Quando o usuário enviar um livro novo:

1. **PDF/EPUB:** copie para `livros/<slug>.pdf`. O slug fica em minúsculas, com hífens, e inclui a edição se houver (ex.: `designing-data-intensive-applications-2e`). Extraia o texto para `livros/<slug>.txt` com `pdftotext -enc UTF-8` (páginas separadas por form feed). EPUB não tem páginas fixas: extraia o texto por capítulo (ele é um zip de XHTML) e use capítulo e seção como referência no lugar de páginas, avisando no mapa.
2. **Pasta:** crie `relatorios/<slug>/` com o mesmo slug.
3. **`objetivo.md`:** a primeira linha é `# <Título do livro> (<edição>)`, que vira o nome do livro no leitor. Depois vêm autores, editora/ano, arquivo, tipo (arquitetura/engenharia ou produto, com a compressão alvo), status e o objetivo de aprendizado do usuário. Escreva o caminho do PDF entre crases (`livros/<slug>.pdf`), que é de onde o leitor tira o original.
4. **`00-mapa.md`:** começa com `# Mapa do livro — <título>`. Logo abaixo do cabeçalho, registra o deslocamento entre página impressa e página do PDF com a frase `página impressa + N` (ou `página impressa - N`, ou `deslocamento zero`), que o leitor usa para converter as páginas. Segue a estrutura do brief: tese central, conceitos-chave, classificação 🔴/🟡/⚪ por capítulo, ordem de leitura e índice de conceitos com páginas.
5. **Relatórios:** um arquivo por capítulo, `NN-titulo-do-capitulo.md`, onde NN é o número do capítulo com 2 dígitos. A primeira linha é `# Cap. N — <Título>`. A segunda é um blockquote com a classe (🔴/🟡/⚪), as páginas impressas, as páginas do PDF e o tempo estimado, porque o leitor lê a classe desse cabeçalho.
6. **Citações de página:** escreva como `p. 30–33`, `PDF 54–57` ou ponha as páginas impressas numa coluna de tabela cujo cabeçalho começa com `Páginas`; o leitor transforma essas citações em links para o PDF.

## Convenções gerais

- Relatórios seguem a ordem do livro. A classe (🔴/🟡/⚪) decide como ler, não quando.
- Para checar cópia literal sem o revisor: `python scripts/verificar_trechos.py <relatorio> livros/<livro>.txt`.
