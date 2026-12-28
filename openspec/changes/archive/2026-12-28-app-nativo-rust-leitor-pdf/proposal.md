Orquestrador: agy · Revisor: Codex
Trilha: Completa
Dependências novas: eframe, egui, pdfium-render, lopdf, zip, quick-xml, pulldown-cmark, regex, serde, serde_json, rfd, image, tempfile
Migração: nenhuma (leitura direta de `livros/` e `relatorios/` existentes; estado local de leitura e fixação salvo em JSON fora do git)

# Proposal: App desktop nativo em Rust com leitor de PDF integrado

## Why

O Leitura Just-in-Time hoje depende de gerar manualmente um `leitor.html` estático (`python scripts/gerar_leitor.py`) aberto no navegador, com visualização de PDF limitada a um `<iframe>` sem sincronização real de trechos, sem fluxo integrado para responder às 3 perguntas de fixação e sem interface para enviar novos livros PDF/EPUB. Transformar o projeto em um app desktop nativo em Rust com leitor de PDF integrado entrega uma experiência editorial rápida, offline-first e unificada, preservando integralmente o formato de arquivos em `livros/` e `relatorios/` já usado pelo fluxo do projeto.

## What Changes

- Novo aplicativo desktop nativo em Rust (`Cargo.toml`, `src/`) seguindo o design system "Editorial Reading Studio" aprovado no Google Stitch (5 telas em `1440x900`).
- Descoberta e seleção local de livros pelos PDFs/EPUBs enviados (`livros/`) e relatórios (`relatorios/<slug>/`), lendo `objetivo.md`, `00-mapa.md` (tese, classificação 🔴/🟡/⚪, deslocamento de página, índice de conceitos) e `NN-titulo.md`.
- Leitor de PDF integrado lado a lado ao relatório e às perguntas de fixação, com navegação de páginas, zoom, ajuste de largura, modo foco PDF e suporte de leitura para capítulos extraídos de EPUB.
- Parsing de citações de página (`p. 30–33`, `PDF 54–57`, colunas `Páginas` em tabelas) convertidas em chips clicáveis que calculam o deslocamento (`página impressa ± N`) e saltam imediatamente para a folha correspondente no PDF com destaque visual.
- Fluxo interativo para as 3 perguntas de fixação extraídas de cada relatório `NN-*.md`, com resposta do usuário, revelação de gabarito, verificação local, persistência de progresso e vínculo de página com o PDF.
- Fluxo de envio de novos livros (PDF/EPUB) com seletor nativo de arquivo, registro de objetivo (`objetivo.md`), perfil de compressão, offset opcional e criação da estrutura inicial (`livros/<slug>.<ext>`, `relatorios/<slug>/objetivo.md` e `00-mapa.md`).
- Infraestrutura de captura headless (`1440x900` em PNG fora do git) e adição do comando de captura ao `.agents/validadores.txt` (em fatia própria, cujo merge é do Lucas).
- Mantém `scripts/gerar_leitor.py` e `leitor/template.html` intactos para não quebrar o fluxo atual durante a transição.

## Capabilities

### New Capabilities
- `biblioteca-e-ingestao`: Descoberta de livros locais em `livros/` e `relatorios/`, filtros de biblioteca, busca rápida (`Ctrl+K`) e envio/ingestão de novos livros PDF e EPUB (`objetivo.md` e `00-mapa.md` inicial).
- `mapa-e-relatorios`: Parsing de `00-mapa.md` (tese, prioridades 🔴/🟡/⚪, offset de páginas, índice de conceitos) e relatórios `NN-*.md` com citações clicáveis sincronizadas ao PDF.
- `leitor-pdf-integrado`: Renderização integrada de páginas de PDF (via PDFium dinâmico com fallback editorial puro em Rust), controles de página/zoom/largura/modo foco, destaque de trecho sincronizado e leitura de capítulos EPUB.
- `perguntas-fixacao`: Extração das 3 perguntas de fixação de `NN-*.md`, edição/verificação local de respostas, revelação de gabarito, persistência de progresso e salto direto para a página referenciada no PDF.
- `captura-visual-nativa`: Renderização headless determinística (`1440x900` em PNG) das 5 telas com dados do protótipo para o gate visual exigido por `telas.md`.

### Modified Capabilities
<!-- Nenhuma capability existente em openspec/specs/. -->

## Referência visual (protótipo aprovado no Stitch)

Referência congelada e fichas em `docs/telas/` (ver `docs/telas/DESIGN.md`):
1. `01-biblioteca`: `docs/telas/01-biblioteca/screen.png`, `docs/telas/01-biblioteca/code.html`, `docs/telas/01-biblioteca/ficha.md`
2. `02-mapa-livro`: `docs/telas/02-mapa-livro/screen.png`, `docs/telas/02-mapa-livro/code.html`, `docs/telas/02-mapa-livro/ficha.md`
3. `03-estudio-pdf`: `docs/telas/03-estudio-pdf/screen.png`, `docs/telas/03-estudio-pdf/code.html`, `docs/telas/03-estudio-pdf/ficha.md`
4. `04-fixacao-pdf`: `docs/telas/04-fixacao-pdf/screen.png`, `docs/telas/04-fixacao-pdf/code.html`, `docs/telas/04-fixacao-pdf/ficha.md`
5. `05-enviar-livro`: `docs/telas/05-enviar-livro/screen.png`, `docs/telas/05-enviar-livro/code.html`, `docs/telas/05-enviar-livro/ficha.md`

## Contrato

- **Problema:** O leitor HTML atual não oferece leitor de PDF nativo sincronizado, nem prática interativa das 3 perguntas de fixação, nem cadastro gráfico de novos livros PDF/EPUB.
- **Fora de escopo:**
  - Chamadas a APIs externas de LLM para gerar conteúdo de relatórios ou corrigir respostas na nuvem (o app é offline-first; "Gerar mapa" prepara e estrutura o livro/mapa localmente no formato do projeto, pronto para uso e enriquecimento posterior).
  - Sincronização com Notion, Obsidian ou nuvem.
  - Remoção ou reescrita de `scripts/gerar_leitor.py` e `leitor/template.html`.
  - Empacotamento/instalador MSI/DMG ou distribuição em loja.
- **Risco e como desfazer:** Todo o código do app nasce em arquivos novos (`Cargo.toml`, `src/`, `tests/`, `assets/`, `docs/telas/`) sem alterar `relatorios/` nem o leitor HTML legado. Um `git revert` dos PRs do change desfaz por completo o aplicativo no repositório; arquivos de livros, mapas gerados em execução (`livros/`, `relatorios/<slug>/`) e o estado local (`.leitura-estado.json`) são dados do usuário fora do código e permanecem preservados até remoção manual.
- **Alteração em validador/CI:** Uma fatia própria adiciona os comandos de captura (`cargo test --test captura_telas` e `cargo test --test tela_<nome>`) ao `.agents/validadores.txt`; o merge dessa fatia é exclusivo do Lucas. O `.github/workflows/validar.yml` já executa `cargo test` automaticamente quando `Cargo.toml` existe.
- **Fatias previstas:**
  1. PR prévio de `docs/telas/` na `dev` (referência congelada + fichas, trilha Direta antes da Onda 1).
  2. Onda 1 — Base do projeto Rust, contratos de domínio, parsers (`objetivo.md`, `00-mapa.md`, `NN-*.md`, citações) e captura headless + fatia separada de `.agents/validadores.txt` (merge do Lucas).
  3. Onda 2 — Lógica de negócio em paralelo: ingestão PDF/EPUB + estado local; motor de PDF integrado (`PdfRenderer` + fallback); base visual (fontes, paleta, chrome e componentes reutilizáveis).
  4. Onda 3 — Primeira tela sozinha (`01-biblioteca`), definindo o padrão visual e aguardando aprovação por imagem do Lucas (`telas.md` seção 5).
  5. Onda 4 — Demais telas em paralelo (`02-mapa-livro`, `03-estudio-pdf`, `04-fixacao-pdf`, `05-enviar-livro`), cada uma com gate visual e testes.
  6. Onda 5 — Integração final do roteamento/estado compartilhado do executável desktop e verificação do conjunto completo de 5 telas (portão de aprovação final por imagem).

## Impact

- Novos diretórios e arquivos: `Cargo.toml`, `Cargo.lock`, `assets/fonts/` (Newsreader, Inter, JetBrains Mono), `src/`, `tests/`, `docs/telas/`.
- Alteração pontual: `.agents/validadores.txt` (adição da linha de captura em PR próprio com merge do Lucas) e `.gitignore` (ignorar pasta de saída temporária das capturas, ex.: `target/` e `.capturas/`).
- Sem alteração nos arquivos existentes em `relatorios/`, `scripts/` ou `leitor/`.
