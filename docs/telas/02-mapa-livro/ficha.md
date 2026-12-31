# 02-mapa-livro
Protótipo: Google Stitch (DESIGN_V2) | aprovado em 2026-12-27 | 1440x900
Dados da captura: livro `Fundamentals of Software Architecture (2ª ed.)`, autores `Mark Richards e Neal Ford`, tese central em 3 linhas, `Offset do PDF: página impressa + 14`, 8 capítulos visíveis na tabela com Cap. 4 selecionado (`#F7EAE5`), painel direito "Índice de conceitos" com 7 conceitos e páginas `p. 91`, `p. 43`, `p. 39`, `p. 52`, `p. 55`, `p. 102`, `p. 15`.

## Medidas, cores, fontes e ícones
| Elemento | Medidas (px) | Cor | Fonte | Ícone |
| :--- | :--- | :--- | :--- | :--- |
| Barra superior (chrome) | altura 40px (`h-10`), padding X 16px, borda inferior 1px | fundo `#F4F1EA`, borda `#E2DDD3`, breadcrumb `#57534E` e item atual `#1C1917` | Inter 13px (`label-md`) | `dock_to_left`, `chevron_right`, `search`, `tune` |
| Busca superior | largura 288px (`w-72`), altura 28px (`h-7`), raio 6px | fundo `#ECE8DF`, texto `#57534E` | Inter 13px + JetBrains Mono 12px (`Ctrl+K`) | `search` 16px |
| Barra lateral esquerda | largura 232px (`w-[232px]`), padding 16px/8px, borda direita 1px | fundo `#F4F1EA`, borda `#E2DDD3`, item ativo `#F7EAE5` / `#8C3215` | Inter 14px/13px + JetBrains Mono 12px (`00-mapa.md`) | seletor `unfold_more`, `map`, `menu_book`, `quiz`, `arrow_back` |
| Seletor de livro (sidebar) | largura 100%, padding 8px, raio 6px, borda 1px | fundo `#FAF8F5`, borda `#E2DDD3`, texto `#1C1917` / `#8C857B` | Inter 13px 500 + 12px | `unfold_more` 16px |
| Resumo de prioridades (sidebar) | abaixo de divisória 1px `#E2DDD3`, pontos 8px | `#C2410C` (Ler no original), `#B45309` (Só relatório), `#A8A29E` (Referência) | JetBrains Mono 12px + Inter 13px | pontos circulares 8px |
| Área central (Mapa) | flex-1, fundo `#FAF8F5`, padding 32px | fundo `#FAF8F5`, título `#1C1917`, autores `#57534E`, offset `#8C857B` | Newsreader 28px 600 (título), Inter 14px/15px (autores e tese), JetBrains Mono 12px (offset) | — |
| Botão primário `Abrir leitor` | altura 32px (`h-8`), padding X 16px, raio 6px | fundo `#B84A27` (hover `#9E3C1D`), texto `#FFFFFF` | Inter 13px 500 | — |
| Tabela de capítulos | 4 colunas (`Capítulo`, `Prioridade`, `Páginas`, `Estado`), linha divisória 1px `#E2DDD3`, linha ativa `#F7EAE5` | texto `#1C1917`, metadados `#57534E`, linha ativa texto `#8C3215`, pontos 8px | Inter 14px (capítulo), Inter 13px (prioridade/estado), JetBrains Mono 12px (`pp. 47–64`) | `arrow_forward` 15px por linha |
| Painel direito (Índice de conceitos) | largura fixa ~320px, borda esquerda 1px `#E2DDD3`, padding 24px | fundo `#F4F1EA`, borda `#E2DDD3`, input busca `#ECE8DF` | Newsreader 18px 500 (título), Inter 14px (conceito), JetBrains Mono 12px (`p. 91`) | `search` 15px |

## Estados
- Vazio: se o livro não tiver `00-mapa.md`, exibir aviso claro com ação para voltar ou gerar mapa; se filtro de conceito não achar resultado, exibir "Nenhum conceito encontrado".
- Carregando: carregamento instantâneo do arquivo local; sem spinner desnecessário.
- Erro: se `00-mapa.md` estiver malformado ou sem offset, exibir aviso discreto ("Offset do PDF não encontrado") e permitir leitura do mapa sem saltar página automaticamente.
- Foco: linhas da tabela e itens do índice de conceitos navegáveis por clique e teclado.
- Desabilitado: capítulo sem relatório `NN-*.md` aparece como `Pendente` e ao clicar abre o PDF diretamente na página inicial do capítulo (ou informa que o relatório ainda não foi gerado).

## Só no app
- Deslocamento real lido de `00-mapa.md` (`página impressa + N`, `- N` ou `deslocamento zero`, ex.: `+ 24` no livro real do repositório) | exibido no mesmo campo `Offset do PDF:` do cabeçalho.

## Diferenças aceitas
- Controles de janela nativos do Windows no modo janela normal | adaptação de sistema operacional.
- Topo sem os três círculos e sem o ícone de ajustes, que não faziam nada; o caminho começa por `Biblioteca`, e cada parte, o menu e o nome do livro na lateral clicam | pedido do Lucas (spec `fluxo-leitura`).
- Capítulo sem relatório fica apagado, sem a seta e sem clique; conceito que só leva a página sem relatório também | pedido do Lucas (spec `fluxo-leitura`).

## Comparação
2026-12-29 | claude | texto e tabelas do relatório legíveis e tese inteira no Mapa (spec `fluxo-leitura`, fatia 4); app.png refeito em 1440x900 e telas conferidas com os livros reais em 960, 1100 e 1440 de largura
2026-12-28 | claude | pendentes sem clique e seletor do livro centralizado; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640, 1440x900 e 1918x1064
2026-12-28 | claude | topo refeito pela spec `fluxo-leitura`; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640 e 1918x1064
2026-12-28 | agy (gemini-4-neon, medium) | abertas: alta 0, média 0, baixa 4 (revalidado após R1 em 6c15b78; app.png bit-a-bit idêntico)
- baixa | peso Regular das fontes locais (Newsreader/Inter da base 2.3) versus semibold/medium sintético do protótipo.
- baixa | aproximação vetorial dos ícones Material Symbols (`unfold_more`, `quiz`, `arrow_forward`).
- baixa | offset do PDF em `#8C857B` conforme a ficha (contraste levemente menor que `#57534E` do HTML).
- baixa | placeholder da busca superior no chrome compartilhado permanece em uma linha sem quebra por overflow.
