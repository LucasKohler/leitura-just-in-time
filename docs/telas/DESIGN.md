# Leitura Just-in-Time — Editorial Reading Studio (App Nativo Rust)

Aplicativo desktop nativo em Rust para leitura assistida de livros técnicos e de produto com biblioteca local de livros enviados, mapas de leitura, relatórios por capítulo, perguntas de fixação e leitor de PDF integrado.

## Personalidade & Estética
- Estúdio de leitura editorial, calmo, rápido e de alta precisão — inspirado em Zed, Linear e Readwise Reader.
- Conforto visual extremo para sessões longas de leitura de PDF e análise técnica.
- Tipografia editorial nítida, espaçamento generoso por proximidade, divisórias finas de 1px e zero ruído visual.

## Sistema de Cores (Papel Editorial Claro)
- Chrome da janela / barra lateral: #F4F1EA (alabastro quente)
- Superfície principal de leitura (relatório e listas): #FAF8F5 (papel de arquivo suave)
- Superfície elevada / folha do PDF: #FFFFFF (página limpa com sombra sutil 0 1px 3px rgba(28, 25, 23, 0.06))
- Fundo da viewport do leitor de PDF e campos de busca: #ECE8DF
- Divisórias estruturais (1px): #E2DDD3
- Texto primário: #1C1917 (carvão quente)
- Texto secundário: #57534E (pedra)
- Texto discreto (metadados): #8C857B
- Acento primário: Terracota Queimada #B84A27 (hover #9E3C1D, fundo suave #F7EAE5 para item ativo e citação selecionada)
- Marcação de trecho sincronizado no PDF: rgba(253, 230, 138, 0.45) com sublinhado inferior 2px em #B84A27
- Indicadores de prioridade de leitura (pontos circulares de 8px, sem badges poluídos):
  - Ler no original: #C2410C
  - Só relatório: #B45309
  - Referência: #A8A29E

## Tipografia
- Títulos de livro, títulos de capítulo e cabeçalhos editoriais: Newsreader (weight 500–600, letter-spacing -0.015em, sentence case)
- Interface, navegação, botões, tabelas e texto corrido: Inter (weight 400–600, alta legibilidade)
- Números de página, atalhos de teclado (Ctrl+K), nomes de arquivo (00-mapa.md, objetivo.md) e termos técnicos (.NET, K8s): JetBrains Mono (tabular-nums)

## Regras Estritas de UI/UX (deslop-ui)
- Apenas 1 botão primário preenchido (#B84A27) por tela, com verbo de ação literal ("Adicionar livro", "Abrir leitor", "Gerar mapa", "Verificar resposta").
- Zero glows, zero gradientes, zero sombras pesadas, zero ícones decorativos e proibido usar ícone de estrelinhas de IA (IconSparkles).
- Mínimo de bordas: use espaço em branco e divisórias sutis de 1px entre painéis; NUNCA aninhe bordas (card com borda dentro de outro) e NUNCA use borda lateral colorida decorativa.
- Zero eyebrow labels, zero numeração com zero à esquerda (nunca "01", "02" na UI), zero títulos TUDO EM MAIÚSCULAS.
- Nunca junte palavras com separadores de texto ("a · b", "a | b"); separe sempre com layout, colunas ou espaçamento limpo.
- Sem cards de KPI decorativos ou contadores que não geram ação direta.
- Inputs têm apenas 1 label (sem sublabels explicativas).
- Linhas clicáveis têm indicação visual clara antes do hover; 1 elemento dominante por tela; conteúdo principal acima da dobra em 1440x900.
- Todo texto estritamente em português do Brasil (pt-BR), direto e sem jargão técnico vazado para a interface.

## Chrome Nativo Desktop (1440x900)
- Barra superior nativa enxuta (38px de altura, #F4F1EA, borda inferior 1px #E2DDD3): controles discretos de janela à esquerda, breadcrumb contextual no centro-esquerda, atalho de busca rápida (Ctrl+K) e ação principal à direita.
- Barra lateral esquerda colapsável (232px em #F4F1EA, borda direita 1px #E2DDD3) presente nas telas de navegação e leitura, mantendo consistência absoluta entre todas as 5 telas.
