# 03-estudio-pdf
Protótipo: Google Stitch (DESIGN_V2) | aprovado em 2026-12-27 | 1440x900
Dados da captura: livro `Fundamentals of Software Architecture`, aba `Leitura` ativa, `Cap. 4 — Características Arquiteturais` selecionado, relatório com seções `Ideia central`, `Argumentos e trade-offs`, `Aplicação prática`, citações `p. 47`, `p. 49`, `p. 52–55 ⇄` (ativa em `#B84A27`), `p. 58`, rodapé `Sincronizado com folha 61 do PDF` + botão `Praticar fixação`, leitor PDF à direita na folha `61 / 422`, zoom `110%`, trecho destacado em amarelo com sublinhado terracota.

## Medidas, cores, fontes e ícones
| Elemento | Medidas (px) | Cor | Fonte | Ícone |
| :--- | :--- | :--- | :--- | :--- |
| Barra superior (chrome) | altura 40px (`h-10`), padding X 16px, borda inferior 1px | fundo `#F4F1EA`, borda `#E2DDD3` | Inter 13px + JetBrains Mono 12px (`Ctrl+K`) | `dock_to_left`, `chevron_right`, `search`, `tune` |
| Barra lateral esquerda (capítulos) | largura 220px (`w-[220px]`), borda direita 1px `#E2DDD3`, padding 12px/8px | fundo `#F4F1EA`, item ativo `#F7EAE5` / `#8C3215`, pontos 8px (`#C2410C`, `#B45309`, `#A8A29E`) | Inter 13px | `unfold_more` |
| Seletor segmentado `Mapa / Leitura / Fixação` | altura 32px, padding 3px, raio 6px | fundo trilho `#ECE8DF`, aba ativa `#FFFFFF` texto `#1C1917`, inativa `#57534E` | Inter 12px 500 | — |
| Coluna central (Relatório) | largura flexível (aprox. 50% do restante), fundo `#FAF8F5`, conteúdo `max-w-[520px]` ou largura fluida limpa, padding 28px/32px | fundo `#FAF8F5`, texto `#1C1917`, subtítulos `#1C1917`, prioridade `#C2410C`, link `Ir para fixação` `#57534E` | Newsreader 28px 600 (título cap.), Newsreader 18px 500 (seções), Inter 14px/22px (corpo) | ponto 8px, `arrow_forward` |
| Chips de citação clicáveis | padding 2px 6px (`px-1.5 py-0.5`), raio 4px (`rounded-sm`) | padrão: fundo `#F7EAE5` texto `#8C3215`; ativa/sincronizada: fundo `#B84A27` texto `#FFFFFF` | JetBrains Mono 12px (`tabular-nums`) | `sync_alt` 12px na citação sincronizada |
| Rodapé do relatório | altura 56px, borda superior 1px `#E2DDD3`, padding X 28px | fundo `#FAF8F5`, texto `#57534E`, botão `Praticar fixação` fundo `#B84A27` texto `#FFFFFF` altura 32px raio 6px | Inter 12px / Inter 13px 500 | — |
| Painel direito (Leitor PDF) | flex-1, fundo viewport `#ECE8DF`, borda esquerda 1px `#E2DDD3` | viewport `#ECE8DF` | — | — |
| Barra de ferramentas do PDF | altura 40px (`h-[40px]`), borda inferior 1px `#E2DDD3`, padding X 16px | fundo `#F4F1EA`, borda `#E2DDD3`, controles `#57534E` / `#1C1917`, botão `Modo foco PDF` fundo `#FAF8F5` borda `#E2DDD3` altura 28px | JetBrains Mono 12px (`61 / 422`, `110%`), Inter 12px (`Modo foco PDF`) | `chevron_left`, `chevron_right`, `remove`, `add`, `search`, `fit_width`, `fullscreen` |
| Folha do PDF | margem interna 24px, página centralizada `#FFFFFF`, sombra `0 1px 3px rgba(28,25,23,0.06)`, raio 2px | folha `#FFFFFF`, destaque `rgba(253, 230, 138, 0.45)` com sublinhado inferior 2px `#B84A27` | página renderizada pelo motor PDF (ou folha tipográfica no fallback) | — |

## Estados
- Vazio: capítulo sem relatório exibe aviso com botão para abrir apenas o PDF na página do capítulo.
- Carregando: renderização assíncrona da página do PDF mantém a página anterior ou folha neutra `#FFFFFF` sem flicker.
- Erro: se o arquivo PDF não existir em `livros/`, o painel direito exibe estado explicativo ("PDF não encontrado em livros/<slug>.pdf") mantendo o relatório 100% legível à esquerda.
- Foco: `Modo foco PDF` oculta a coluna do relatório e expande o leitor de PDF para a largura útil; clicar novamente restaura a divisão lado a lado.
- Desabilitado: setas `<` na página 1 e `>` na última página ficam desabilitadas visualmente.

## Só no app
- Suporte a EPUB (sem páginas fixas): painel direito exibe o texto do capítulo/seção extraído em folha editorial limpa com controles de seção no lugar de `folha / total` | decisão alinhada com `CLAUDE.md`.
- Divisor central redimensionável por arraste entre relatório e PDF | melhora ergonomia em monitores variados mantendo 50/50 como padrão.

## Diferenças aceitas
- Páginas reais de PDFs externos são renderizadas como bitmap fiel do documento original (via PDFium); quando há trecho textual localizado, aplica-se destaque sobre o trecho, e quando a referência é apenas de página, exibe-se marcador discreto de página sincronizada no topo da folha | natureza de documentos PDF reais.
- Na fixture estática de captura visual, mantêm-se os rótulos literais do protótipo (`p. 52–55` e `Folha PDF 61`) para comparação fiel com `screen.png`; nos testes comportamentais da spec, valida-se o cálculo aritmético exato `pagina_impressa + offset` (`47 + 14 = 61`, `52 + 14 = 66`) | coerência entre gate visual e cálculo real de deslocamento.
- Topo sem os três círculos e sem o ícone de ajustes, que não faziam nada; o caminho começa por `Biblioteca`, e cada parte, o menu e o nome do livro na lateral clicam | pedido do Lucas (spec `fluxo-leitura`).
- Controle `Relatório / Híbrido / PDF` no lugar de `Modo foco PDF`, sempre no canto superior direito; em janela com menos de 1400px vira ícones com dica. A página abre na largura do painel (até 1100px) e 100% é o tamanho real | pedido do Lucas (spec `fluxo-leitura`): a página ficava pequena e faltava o foco no texto.
- Capítulo sem relatório fica apagado e não clica, e o contador de páginas vai só até o fim do capítulo | pedido do Lucas (spec `fluxo-leitura`).

## Comparação
2026-12-29 | claude | texto e tabelas do relatório legíveis e tese inteira no Mapa (spec `fluxo-leitura`, fatia 4); app.png refeito em 1440x900 e telas conferidas com os livros reais em 960, 1100 e 1440 de largura
2026-12-28 | claude | modos de leitura, zoom e páginas do relatório; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640, 1440x900 e 1918x1064
2026-12-28 | claude | topo refeito pela spec `fluxo-leitura`; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640 e 1918x1064
2026-12-28 | agy (gemini-4-neon, medium) | abertas: alta 0, média 0, baixa 3 (revalidado após R1; app.png conferido em 1440x900)
- baixa | peso Regular das fontes locais (Newsreader/Inter da base 2.3) com reforço sutil nos títulos versus 500/600 do protótipo.
- baixa | pequenas diferenças de quebra de linha no texto da folha do PDF e altura total da folha.
- baixa | aproximação vetorial dos ícones da barra de ferramentas do PDF (`fit_width`, `fullscreen`).
