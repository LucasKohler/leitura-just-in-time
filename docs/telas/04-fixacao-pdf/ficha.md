# 04-fixacao-pdf
Protótipo: Google Stitch (DESIGN_V2) | aprovado em 2026-12-27 | 1440x900
Dados da captura: livro `Fundamentals of Software Architecture`, aba `Fixação` ativa, `Cap. 4 — Características Arquiteturais` selecionado, cabeçalho `Fixação – Cap. 4: Características Arquiteturais` e `1 de 3 respondidas`, Pergunta 1 respondida (com caixa de resposta `#F4F1EA` + feedback `Acerto central:` + chip `p. 53` + link `Aprofundar conceito →`), Pergunta 2 aberta para resposta (com chip ativo `p. 51 ⇄`, textarea, botões `Revelar gabarito` e `Verificar resposta`), Pergunta 3 recolhida (`p. 59`), painel PDF à direita na folha `65 / 422` com `Referência da Pergunta 2 [p. 51]` destacada.

## Medidas, cores, fontes e ícones
| Elemento | Medidas (px) | Cor | Fonte | Ícone |
| :--- | :--- | :--- | :--- | :--- |
| Barra superior e sidebar esquerda | idênticas à tela `03-estudio-pdf` (altura 40px; sidebar 220px com aba `Fixação` ativa) | `#F4F1EA`, borda `#E2DDD3`, aba ativa `#FFFFFF` | Inter 13px / 12px | `dock_to_left`, `chevron_right`, `search`, `tune`, `unfold_more` |
| Cabeçalho de fixação | título à esquerda, progresso `1 de 3 respondidas` à direita | título `#1C1917`, progresso `#57534E` | Newsreader 22px 600 (`headline-md`), Inter 13px | — |
| Bloco de pergunta respondida | borda inferior 1px `#E2DDD3`, padding Y 20px, caixa "Sua resposta" raio 6px padding 12px 16px | fundo caixa `#F4F1EA`, texto `#1C1917` / `#57534E`, status `Respondida` `#8C857B` | Newsreader 18px 500 (enunciado), Inter 14px (resposta e feedback) | `arrow_forward` (`Aprofundar conceito`) |
| Bloco de pergunta ativa | textarea altura ~88px, padding 8px 16px, raio 6px, borda 1px | fundo textarea `#FFFFFF`, borda `#E2DDD3` (foco `#B84A27`), chip ativo `#B84A27` / `#FFFFFF` | Newsreader 18px 500, Inter 14px, JetBrains Mono 12px (`p. 51`) | `sync_alt` 12px |
| Botões de ação da pergunta | altura 32px (`h-8`), padding X 16px, raio 6px; `Revelar gabarito` à esquerda, `Verificar resposta` à direita | secundário: fundo `#FAF8F5` borda `#E2DDD3` texto `#1C1917`; primário: fundo `#B84A27` texto `#FFFFFF` | Inter 13px 500 | — |
| Bloco de pergunta recolhida | título + seta expandir à direita + chip `p. 59` abaixo | texto `#1C1917`, chip `#F7EAE5` / `#8C3215` | Inter 14px, JetBrains Mono 12px | `expand_more` 18px |
| Painel direito (Leitor PDF) | idêntico à tela `03-estudio-pdf` (`65 / 422`, `110%`, `Modo foco PDF`) | viewport `#ECE8DF`, folha `#FFFFFF`, destaque amarelo + sublinhado `#B84A27` | JetBrains Mono 12px, Inter 12px | `chevron_left`, `chevron_right`, `remove`, `add`, `search`, `fit_width`, `fullscreen` |

## Estados
- Vazio: se o relatório do capítulo não tiver seção `## Perguntas de fixação`, exibir aviso claro e link para voltar à aba `Leitura`.
- Carregando: não se aplica (perguntas e respostas são locais).
- Erro: se o usuário clicar em `Verificar resposta` com o campo vazio, exibir sublabel de validação discreto ("Escreva sua resposta antes de verificar").
- Foco: borda `#B84A27` na textarea ativa; apenas 1 pergunta expandida em modo edição por vez (1 botão primário preenchido por vista, conforme `deslop-ui`).
- Desabilitado: não se aplica.

## Só no app
- Persistência local das respostas do usuário e status de revisão por capítulo (arquivo de estado local fora do git), para não perder progresso ao fechar o app | salvo automaticamente no diretório de dados local do app.
- Avaliação offline determinística (comparação com pontos-chave do relatório + gabarito extraído das seções referenciadas do relatório), sem exigir chamada externa de API para funcionar offline | compatível com uso 100% local.

## Diferenças aceitas
- Sem chamada de LLM em nuvem nesta versão, o bloco de feedback mostra os pontos-chave do relatório para autoavaliação assistida e link `Aprofundar conceito →` que salta direto para a seção/página correspondente no relatório e no PDF | escopo offline-first do app nativo.
- Em painel estreito, a barra do PDF encolhe como na tela `03-estudio-pdf`: o controle de modo vira só ícones e, no menor nível, a porcentagem do zoom some | os controles não cabem e ficavam sobrepostos em 960x640.
- Topo sem os três círculos e sem o ícone de ajustes, que não faziam nada; o caminho começa por `Biblioteca`, e cada parte, o menu e o nome do livro na lateral clicam | pedido do Lucas (spec `fluxo-leitura`).
- Controle `Perguntas / Híbrido / PDF` no lugar de `Modo foco PDF`, sempre no canto superior direito; em janela com menos de 1200px vira ícones com dica. A página abre na largura do painel (até 1100px) e 100% é o tamanho real | pedido do Lucas (spec `fluxo-leitura`): a página ficava pequena e faltava o foco no texto.
- Capítulo sem relatório fica apagado e não clica, e o contador de páginas vai só até o fim do capítulo | pedido do Lucas (spec `fluxo-leitura`).

## Comparação
2026-12-28 | claude | modos de leitura, zoom e páginas do relatório; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640, 1440x900 e 1918x1064
2026-12-28 | claude | topo refeito pela spec `fluxo-leitura`; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640 e 1918x1064
2026-12-28 | agy (gemini-4-neon, medium) | abertas: alta 0, média 0, baixa 4 (revalidado após R1; app.png conferido em 1440x900; barra estreita conferida em 960x640 e 1100x700, com a captura 1440x900 idêntica)
- baixa | travessão en-dash da fixture no título versus em-dash do HTML do protótipo.
- baixa | peso Regular das fontes locais (Newsreader/Inter da base 2.3) com reforço sintético versus 500/600 do protótipo.
- baixa | altura do textarea da pergunta ativa em 88px conforme a ficha versus ~84px no HTML.
- baixa | aproximação vetorial dos ícones da barra do PDF e seta de expandir.
