# 01-biblioteca
Protótipo: Google Stitch (DESIGN_V2) | aprovado em 2026-12-27 | 1440x900
Dados da captura: 4 livros locais (Fundamentals of Software Architecture 2ª ed. 64%, The Mom Test 100%, Designing Data-Intensive Applications 22%, Building Microservices 2ª ed. 0%), barra "Retomar leitura" com Cap. 4 — Características Arquiteturais (`p. 61 no PDF`), primeiro card com estado destacado/hover visível mostrando ações `Abrir leitor` e `Mapa`.

## Medidas, cores, fontes e ícones
| Elemento | Medidas (px) | Cor | Fonte | Ícone |
| :--- | :--- | :--- | :--- | :--- |
| Barra superior (chrome) | altura 40px (`h-10`), padding X 16px, borda inferior 1px | fundo `#F4F1EA`, borda `#E2DDD3`, texto `#1C1917` / `#57534E` | Inter 13px (`label-md`) | controle sidebar (`dock_to_left`), seta breadcrumb (`chevron_right`), busca (`search`), preferências (`tune`) |
| Campo de busca superior | largura 320px (`w-80`), altura 28px (`h-7`), raio 6px, padding X 8px | fundo `#ECE8DF`, texto `#57534E`, atalho `Ctrl+K` em `#8C857B` | Inter 13px + JetBrains Mono 12px | `search` 16px |
| Barra lateral esquerda | largura 232px (`w-[232px]`), padding 16px/8px, borda direita 1px | fundo `#F4F1EA`, borda `#E2DDD3`, item ativo fundo `#F7EAE5` texto `#8C3215` | Inter 14px (`label-lg`) / 13px (`body-sm`) / JetBrains Mono 12px (`4 livros locais`, `v0.4`) | livro marca (`auto_stories`), biblioteca (`library_books`), em leitura (`menu_book`), concluídos (`check_circle`) |
| Cabeçalho da página | título + botão alinhados na mesma linha | título `#1C1917` | Newsreader 28px/34px 600 (`-0.015em`) | — |
| Botão primário `+ Adicionar livro` | altura 32px (`h-8`), padding X 16px, raio 6px | fundo `#B84A27` (hover `#9E3C1D`), texto `#FFFFFF` | Inter 13px 500 | `+` (`add`) 16px |
| Faixa "Retomar leitura" | padding 16px 24px, raio 8px (`rounded-md`), gap 24px | fundo `#F4F1EA`, título `#1C1917`, capítulo `#57534E`, pill página `#F7EAE5` / `#8C3215` | Inter 12px / Newsreader 18px / JetBrains Mono 12px | botão secundário `Abrir leitor` (altura 32px, fundo `#FAF8F5`, borda `#E2DDD3`) |
| Grade "Livros enviados" | 4 colunas em 1440px, gap 16px, superfície principal `#FAF8F5` | fundo página `#FAF8F5` | Inter 13px (`#57534E`) | — |
| Card de livro | borda 1px `#E2DDD3` (ativo/hover `#B84A27`), raio 8px, padding 16px | fundo `#FFFFFF`, capas: Arch `#7C2D12`/`#5C1F0C`, Product `#44403C`/`#292524`, Data `#334155`/`#1E293B`, Micro `#3F4E42`/`#2B362D` | Newsreader 18px (capa), Inter 14px 500 (título), Inter 13px (autor/objetivo), JetBrains Mono 12px (`PDF`, `%`) | ícone temático na capa + bookmark |
| Barra de progresso e prioridades | barra altura 4px (`#B84A27` sobre `#ECE8DF`), pontos 8px | Original `#C2410C`, Relatório `#B45309`, Referência `#A8A29E` | Inter 12px (`#57534E`) | pontos circulares 8px |

## Estados
- Vazio: quando não há livros enviados em `livros/` ou `relatorios/`, exibir mensagem limpa em português e botão primário `+ Adicionar livro`.
- Carregando: skeleton único no layout da grade, sem encadear skeletons.
- Erro: faixa discreta acima da grade informando erro de leitura de pasta/arquivo, sem travar livros válidos.
- Foco: anel 2px `#B84A27` em botões e cards focáveis via teclado; `Ctrl+K` foca a busca rápida.
- Desabilitado: filtro sem itens exibe estado vazio contextual ("Nenhum livro em leitura" / "Nenhum livro concluído").

## Só no app
- Indicador discreto quando um PDF declarado em `objetivo.md` está ausente na pasta `livros/` (sem impedir leitura dos relatórios) | a confirmar com Lucas na revisão da proposta (sugestão: texto discreto `PDF ausente` no lugar de `PDF` no card).
- Filtro real dos itens da barra lateral (`Biblioteca`, `Em leitura`, `Concluídos`) e busca rápida (`Ctrl+K`) filtrando livros e conceitos | já mapeados nos controles do protótipo.

## Diferenças aceitas
- Controles de janela nativos do Windows (minimizar/maximizar/fechar à direita) substituem os 3 círculos estilo macOS do mockup no modo janela nativa; na captura headless mantém-se o chrome do protótipo | adaptação de sistema operacional (Windows).
- `Abrir leitor` e `Mapa` aparecem em todos os cards, não só no destacado, e o card inteiro abre o leitor | escondidos até o hover, os botões piscavam e não recebiam o clique fora de 1440x900 (correção pedida pelo Lucas em 2026-12-28).
- Em janela com menos de 1224px de largura a grade usa menos colunas, com card de no mínimo 220px e capa de até 171px de altura | os botões se sobreporiam na janela mínima (960x640).
- Topo sem os três círculos e sem o ícone de ajustes, que não faziam nada; o caminho começa por `Biblioteca`, e cada parte, o menu e o nome do livro na lateral clicam | pedido do Lucas (spec `fluxo-leitura`).

## Comparação
2026-12-28 | claude | topo refeito pela spec `fluxo-leitura`; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640 e 1918x1064
2026-12-28 | Claude | abertas: alta 0, média 0, baixa 3 (correção dos cards; captura em 1440x900 e biblioteca real conferida em 1920x1057 e 960x640; revalidado após a R1 do Codex, que só mudou a área de clique: captura idêntica)
2026-12-28 | agy | abertas: alta 0, média 0, baixa 3 (revalidado após correções R1 Codex; captura idêntica ao commit anterior)
- baixa | Peso tipográfico mais leve nos títulos e botões (base visual 2.3 embute apenas variantes Regular de Newsreader, Inter e JetBrains Mono em `assets/fonts/`).
- baixa | Pontos de prioridade em 8px conforme ficha/tokens (`DIAMETRO_PONTO_PRIORIDADE = 8.0`), ligeiramente maiores que os 6px do HTML do mockup.
- baixa | Diferença de 1–2 caracteres na elipse da 2ª linha do objetivo no card 3 (`consistência e...` vs `consistência em...`) e kerning/antialias do rasterizador CPU.
