# 05-enviar-livro
Protótipo: Google Stitch (DESIGN_V2) | aprovado em 2026-12-27 | 1440x900
Dados da captura: formulário centralizado (`max-w-[640px]`), arquivo selecionado `system-design-interview-v2.pdf` (`18,4 MB` `432 páginas`) com botão `Trocar arquivo`, objetivo preenchido `Dominar padrões de alta escala e desenho de sistemas distribuídos para arquitetura sênior`, perfil `Arquitetura e Engenharia (~55%)` selecionado, `Offset inicial do PDF (opcional)` com `14`, botões `Cancelar` e `Gerar mapa`.

## Medidas, cores, fontes e ícones
| Elemento | Medidas (px) | Cor | Fonte | Ícone |
| :--- | :--- | :--- | :--- | :--- |
| Barra superior e sidebar esquerda | idênticas à tela `01-biblioteca` (altura 40px; sidebar 232px; breadcrumb `Biblioteca > Adicionar livro`) | `#F4F1EA`, borda `#E2DDD3` | Inter 13px / 14px | `dock_to_left`, `chevron_right`, `search`, `tune`, `auto_stories`, `library_books`, `menu_book`, `check_circle` |
| Container do formulário | `max-w-[640px]`, padding X/Y 32px (`px-gutter-xl py-gutter-xl`), fundo página `#FAF8F5` | fundo `#FAF8F5` | — | — |
| Link `← Voltar à biblioteca` | margem inferior 12px | texto `#57534E` (hover `#1C1917`) | Inter 13px | `arrow_back` 15px |
| Título `Adicionar livro` | margem inferior 24px | `#1C1917` | Newsreader 28px/34px 600 | — |
| Área de arquivo (PDF ou EPUB) | padding 16px, raio 6px, borda 1px tracejada `#E2DDD3` | fundo `#F4F1EA`, ícone `#B84A27`, nome `#1C1917`, tamanho/páginas `#57534E`, botão `Trocar arquivo` fundo `#FAF8F5` borda `#E2DDD3` altura 32px | JetBrains Mono 12px (nome arquivo), Inter 12px (metadados), Inter 13px 500 (botão) | `description` 22px |
| Textarea `Objetivo de leitura (objetivo.md)` | largura 100%, altura ~96px, padding 8px 16px, raio 6px, borda 1px | fundo `#FFFFFF`, borda `#E2DDD3` (foco `#B84A27`), texto `#1C1917` | Inter 13px 500 (label), Inter 14px (campo) | — |
| Botões de perfil de compressão | 2 colunas iguais, altura 44px (`h-11`), padding X 16px, raio 6px | ativo: borda `#B84A27` fundo `#F7EAE5` texto `#8C3215`; inativo: borda `#E2DDD3` fundo `#FAF8F5` texto `#1C1917` | Inter 13px 500 | — |
| Input `Offset inicial do PDF (opcional)` | largura 96px (`w-24`), altura 32px (`h-8`), raio 6px, alinhado à direita | fundo `#FFFFFF`, borda `#E2DDD3`, texto `#1C1917` | JetBrains Mono 12px (`tabular-nums`) | — |
| Rodapé de ações | borda superior 1px `#E2DDD3`, padding topo 16px, botões alinhados à direita, gap 8px | `Cancelar` secundário (`#FAF8F5`, borda `#E2DDD3`), `Gerar mapa` primário (`#B84A27`, texto `#FFFFFF`), ambos altura 32px raio 6px | Inter 13px 500 | — |

## Estados
- Vazio: antes de escolher arquivo, a caixa de arquivo mostra botão `Selecionar arquivo PDF ou EPUB` (e aceita arrastar e soltar).
- Carregando: durante a cópia do arquivo e extração de metadados/texto, o botão primário muda para `Preparando livro...` desabilitado.
- Erro: validação inline abaixo do campo (arquivo inválido/não suportado, objetivo vazio, offset não numérico ou livro com mesmo slug já existente).
- Foco: borda `#B84A27` nos inputs e anel de foco nos botões.
- Desabilitado: `Gerar mapa` fica desabilitado com explicação inline quando não há arquivo selecionado ou objetivo preenchido; para EPUB, o campo de offset fica desabilitado com aviso ("EPUB usa capítulos em vez de páginas fixas").

## Só no app
- Seletor nativo de arquivos do sistema operacional (`rfd`) filtrando `.pdf` e `.epub`, mais drag-and-drop na janela | acionado pelo botão `Selecionar arquivo` / `Trocar arquivo`.
- Criação real no disco de `livros/<slug>.pdf` (ou `.epub`), `relatorios/<slug>/objetivo.md` e `relatorios/<slug>/00-mapa.md` inicial (pronto para leitura e enriquecimento pelo fluxo de mapa) | acionado por `Gerar mapa`.

## Diferenças aceitas
- O botão `Gerar mapa` executa o pipeline local de ingestão (copia o livro, extrai sumário/capítulos/páginas quando disponíveis no PDF/EPUB, grava `objetivo.md` e `00-mapa.md` estruturado no padrão do projeto) sem depender de chave de API externa; o mapa gerado já pode ser aberto na tela `02-mapa-livro` e enriquecido posteriormente pelo fluxo de IA do projeto | escopo offline-first do app nativo.
- Topo sem os três círculos e sem o ícone de ajustes, que não faziam nada; o caminho começa por `Biblioteca`, e cada parte, o menu e o nome do livro na lateral clicam | pedido do Lucas (spec `fluxo-leitura`).

## Comparação
2026-12-28 | claude | topo refeito pela spec `fluxo-leitura`; app.png refeito em 1440x900 e telas conferidas com os livros reais em 960x640 e 1918x1064
2026-12-28 | agy (gemini-4-neon, medium) | abertas: alta 0, média 0, baixa 2 (revalidado após R1 em 2e94ea0; app.png bit-a-bit idêntico)
- baixa | peso Regular das fontes locais (Newsreader/Inter da base 2.3) versus 600/500 do protótipo.
- baixa | aproximação vetorial dos ícones Material Symbols (`description`, `arrow_back`).
