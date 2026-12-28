# Tasks — app-nativo-rust-leitor-pdf

> **Bloqueio de implementação:** nenhuma tarefa abaixo começa antes da aprovação da proposta (pelo Lucas ou via revisão do modo autônomo conforme a skill `tarefa`).
> **Pré-requisito antes da Onda 1 (`telas.md` seção 1.3):** publicar `docs/telas/` (referências congeladas `screen.png`, `code.html`, `DESIGN.md` e fichas `ficha.md`) na `dev` em PR próprio de documentação (trilha Direta, sem `change`) para que todos os worktrees filhos enxerguem os arquivos.

## Onda 1

- [x] 1.1 [worker] Base do projeto Rust, contratos de domínio, parsers de Markdown/citações e infraestrutura de captura headless `1440x900`
  - ALVOS: `Cargo.toml`, `.gitignore`, `src/lib.rs`, `src/modelos.rs`, `src/parsers/mod.rs`, `src/parsers/objetivo.rs`, `src/parsers/mapa.rs`, `src/parsers/relatorio.rs`, `src/parsers/citacoes.rs`, `src/captura.rs`, `tests/captura_telas.rs`, `tests/parsers_e_captura.rs`
  - DEPENDE DE: nada
  - REF: `openspec/changes/app-nativo-rust-leitor-pdf/design.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/mapa-e-relatorios/spec.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/captura-visual-nativa/spec.md`, `scripts/gerar_leitor.py`, `relatorios/fundamentals-of-software-architecture/objetivo.md`, `relatorios/fundamentals-of-software-architecture/00-mapa.md`, `relatorios/fundamentals-of-software-architecture/02-architectural-thinking.md`
  - TESTES: criar `Cargo.toml` com as dependências aprovadas, modelos em `src/modelos.rs` (incluindo `pagina_pdf_inicio: Option<u32>` e `hash_enunciado`), parsers testados contra os arquivos reais em `relatorios/fundamentals-of-software-architecture/` (offset `+N`/`-N`/`zero`/`None`, prioridades 🔴/🟡/⚪, destinos múltiplos `6–8, 487–496`, citações `p. 30–33`/`PDF 54–57`/coluna `Páginas`, 3 perguntas de fixação), rasterizador CPU headless `src/captura.rs` e `tests/captura_telas.rs` (teste de fumaça gerando PNG `1440x900` válido em `.capturas/`, ignorado no `.gitignore` junto com `.leitura-estado.json`).
  - VALIDADOR: `cargo test`

- [x] 1.2 [worker] Registrar comandos de captura headless no `.agents/validadores.txt` (PR próprio, merge exclusivo do Lucas)
  - ALVOS: `.agents/validadores.txt`
  - DEPENDE DE: nada
  - REF: `openspec/changes/app-nativo-rust-leitor-pdf/proposal.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/captura-visual-nativa/spec.md`
  - TESTES: manter `cargo test` e adicionar em `.agents/validadores.txt` as linhas `cargo test --test captura_telas`, `cargo test --test tela_biblioteca`, `cargo test --test tela_mapa`, `cargo test --test tela_estudio`, `cargo test --test tela_fixacao` e `cargo test --test tela_enviar`.
  - VALIDADOR: `cargo test`

## Onda 2

- [x] 2.1 [worker] Biblioteca local, ingestão atômica de livros PDF/EPUB e persistência de estado (`.leitura-estado.json`)
  - ALVOS: `src/biblioteca.rs`, `src/ingestao.rs`, `src/estado.rs`, `tests/ingestao_estado.rs`
  - DEPENDE DE: 1.1
  - REF: `openspec/changes/app-nativo-rust-leitor-pdf/design.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/biblioteca-e-ingestao/spec.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/perguntas-fixacao/spec.md`, `CLAUDE.md`
  - TESTES: resolução da raiz da biblioteca (`--raiz`, `LEITURA_JIT_ROOT`, cwd, ancestrais), descoberta em `livros/` e `relatorios/` (PDF presente, ausente e pré-existente sem mapa com caminho para criar mapa sem sobrescrever), filtros (`Biblioteca`, `Em leitura`, `Concluídos`), busca rápida `Ctrl+K`, ingestão atômica PDF/EPUB com extração de `.txt` (`\f`), `objetivo.md`, `00-mapa.md` marcado como `Rascunho inicial` e rollback em erro de escrita, e persistência em `.leitura-estado.json` com respostas indexadas por hash do enunciado.
  - VALIDADOR: `cargo test`

- [x] 2.2 [worker] Motor de PDF integrado (`PdfiumMotor` dinâmico + `FallbackTextoMotor` transparente), busca textual e leitor de capítulos EPUB
  - ALVOS: `src/pdf/mod.rs`, `src/pdf/pdfium.rs`, `src/pdf/fallback.rs`, `src/pdf/epub.rs`, `tests/motor_pdf.rs`
  - DEPENDE DE: 1.1
  - REF: `openspec/changes/app-nativo-rust-leitor-pdf/design.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/leitor-pdf-integrado/spec.md`
  - TESTES: trait `MotorPdf` com busca textual (`buscar_texto`) e destaques normalizados, ordem de busca de PDFium (`PDFIUM_LIB_PATH`, diretório do executável, `assets/pdfium/`), fallback editorial transparente (`modo_fallback = true`) sem pânico quando PDFium está ausente, clamping de páginas (`1..=total`), zoom/escala e leitura/busca em `.epub` de teste.
  - VALIDADOR: `cargo test`

- [x] 2.3 [worker] Base visual Editorial Reading Studio: fontes embutidas, paleta de cores, chrome desktop e componentes compartilhados
  - ALVOS: `assets/fonts/**`, `src/ui/mod.rs`, `src/ui/tema.rs`, `src/ui/chrome.rs`, `src/ui/componentes.rs`, `src/ui/fixtures.rs`, `tests/tema_tokens.rs`
  - DEPENDE DE: 1.1
  - REF: `docs/telas/DESIGN.md`, `docs/telas/01-biblioteca/ficha.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/captura-visual-nativa/spec.md`
  - TESTES: embutir fontes TTF (`Newsreader`, `Inter`, `JetBrains Mono`), configurar paleta exata (`#F4F1EA`, `#FAF8F5`, `#FFFFFF`, `#ECE8DF`, `#E2DDD3`, `#1C1917`, `#57534E`, `#8C857B`, `#B84A27`, `#9E3C1D`, `#F7EAE5`, `#8C3215`, `#C2410C`, `#B45309`, `#A8A29E`), chrome superior 40px, sidebar 232px/220px, chips de citação, pontos de prioridade 8px, fixtures com os dados exatos dos 5 protótipos e teste automatizado validando tokens e gerando `.capturas/base-visual.png`.
  - VALIDADOR: `cargo test`

## Onda 3

- [x] 3.1 [worker] Tela `01-biblioteca` (primeira tela, sozinha para definir o padrão e passar pelo portão de aprovação por imagem do Lucas)
  - ALVOS: `src/ui/telas/mod.rs`, `src/ui/telas/biblioteca.rs`, `tests/tela_biblioteca.rs`
  - DEPENDE DE: 1.2, 2.1, 2.3
  - REF: `docs/telas/01-biblioteca/screen.png`, `docs/telas/01-biblioteca/code.html`, `docs/telas/01-biblioteca/ficha.md`
  - TESTES: implementar `01-biblioteca` fiel à ficha (barra "Retomar leitura", grade de 4 cards com capas tipográficas, progresso, contagens de prioridade, tratamento de PDF ausente/sem mapa, sidebar com filtros e Recentes, busca `Ctrl+K`, botão primário `+ Adicionar livro`), validar cores/medidas e gerar `.capturas/01-biblioteca.png` em `1440x900` para comparação lado a lado com `screen.png`.
  - VALIDADOR: `cargo test` e `cargo test --test tela_biblioteca`

## Onda 4

- [x] 4.1 [worker] Tela `02-mapa-livro` (mapa do livro, tabela de capítulos com prioridades 🔴/🟡/⚪ e índice de conceitos pesquisável)
  - ALVOS: `src/ui/telas/mapa.rs`, `tests/tela_mapa.rs`
  - DEPENDE DE: 3.1
  - REF: `docs/telas/02-mapa-livro/screen.png`, `docs/telas/02-mapa-livro/code.html`, `docs/telas/02-mapa-livro/ficha.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/mapa-e-relatorios/spec.md`
  - TESTES: cabeçalho do livro, offset do PDF (ou aviso quando ausente), botão primário `Abrir leitor`, tabela de capítulos com prioridade/páginas/estado, painel direito "Índice de conceitos" com busca ao vivo e destinos múltiplos clicáveis, captura `.capturas/02-mapa-livro.png` em `1440x900`.
  - VALIDADOR: `cargo test` e `cargo test --test tela_mapa`

- [x] 4.2 [worker] Tela `03-estudio-pdf` (relatório Markdown com citações clicáveis lado a lado ao leitor de PDF integrado com busca)
  - ALVOS: `src/ui/telas/estudio.rs`, `tests/tela_estudio.rs`
  - DEPENDE DE: 2.2, 3.1
  - REF: `docs/telas/03-estudio-pdf/screen.png`, `docs/telas/03-estudio-pdf/code.html`, `docs/telas/03-estudio-pdf/ficha.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/leitor-pdf-integrado/spec.md`
  - TESTES: sidebar de capítulos (220px) com abas `Mapa / Leitura / Fixação`, renderização do relatório com chips clicáveis (`p. 47`, `p. 52–55 ⇄`, `PDF N`), rodapé sincronizado + `Praticar fixação`, painel direito com barra do PDF (`61 / 422`, zoom `110%`, busca interna, largura, `Modo foco PDF`), aviso discreto quando em fallback textual, destaque sincronizado (trecho localizado ou cabeçalho de página sincronizada), captura `.capturas/03-estudio-pdf.png` em `1440x900`.
  - VALIDADOR: `cargo test` e `cargo test --test tela_estudio`

- [x] 4.3 [worker] Tela `04-fixacao-pdf` (3 perguntas de fixação interativas lado a lado ao leitor de PDF integrado)
  - ALVOS: `src/ui/telas/fixacao.rs`, `tests/tela_fixacao.rs`
  - DEPENDE DE: 2.2, 3.1
  - REF: `docs/telas/04-fixacao-pdf/screen.png`, `docs/telas/04-fixacao-pdf/code.html`, `docs/telas/04-fixacao-pdf/ficha.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/perguntas-fixacao/spec.md`
  - TESTES: cabeçalho com progresso `N de 3 respondidas`, pergunta respondida com feedback e `Aprofundar conceito →`, pergunta ativa com textarea, `Revelar gabarito` (sem marcar respondida) e `Verificar resposta` (validando resposta vazia), chip `p. 51 ⇄` sincronizando o PDF ao lado sem revelar gabarito, captura `.capturas/04-fixacao-pdf.png` em `1440x900`.
  - VALIDADOR: `cargo test` e `cargo test --test tela_fixacao`

- [x] 4.4 [worker] Tela `05-enviar-livro` (envio de novos livros PDF/EPUB com seletor nativo, objetivo, perfil de compressão e offset)
  - ALVOS: `src/ui/telas/enviar.rs`, `tests/tela_enviar.rs`
  - DEPENDE DE: 3.1
  - REF: `docs/telas/05-enviar-livro/screen.png`, `docs/telas/05-enviar-livro/code.html`, `docs/telas/05-enviar-livro/ficha.md`, `openspec/changes/app-nativo-rust-leitor-pdf/specs/biblioteca-e-ingestao/spec.md`
  - TESTES: formulário `max-w-[640px]`, seletor de arquivo PDF/EPUB (`rfd` + drag-and-drop), suporte a livro pré-existente sem mapa, textarea `Objetivo de leitura (objetivo.md)`, seletor de perfil de compressão, campo `Offset inicial do PDF (opcional)` (desabilitado com aviso para EPUB), validação inline e ingestão atômica via `src/ingestao.rs`, captura `.capturas/05-enviar-livro.png` em `1440x900`.
  - VALIDADOR: `cargo test` e `cargo test --test tela_enviar`

## Onda 5

- [x] 5.1 [worker] Integração final do executável desktop (`src/main.rs`, `src/app.rs`), conexão das 5 telas e suíte consolidada de captura (`tests/captura_telas.rs`)
  - ALVOS: `src/lib.rs`, `src/main.rs`, `src/app.rs`, `src/ui/telas/mod.rs`, `tests/captura_telas.rs`, `tests/fluxo_integrado.rs`
  - DEPENDE DE: 4.1, 4.2, 4.3, 4.4
  - REF: `openspec/changes/app-nativo-rust-leitor-pdf/design.md`, `docs/telas/DESIGN.md`
  - TESTES: conectar todas as 5 telas em `src/app.rs` com roteamento completo (Biblioteca → Mapa → Estúdio PDF → Fixação PDF → Enviar livro), busca global `Ctrl+K`, persistência de estado entre aberturas, teste integrado ponta a ponta e `tests/captura_telas.rs` gerando todas as 5 imagens `.capturas/01-biblioteca.png` a `.capturas/05-enviar-livro.png` em `1440x900` para o portão final de imagem do Lucas.
  - VALIDADOR: `cargo test` e `cargo test --test captura_telas`

Próximo passo: sessão nova de agy neste worktree, pedindo: aplicar app-nativo-rust-leitor-pdf.
