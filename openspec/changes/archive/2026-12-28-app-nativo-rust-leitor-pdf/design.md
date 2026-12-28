# Design: App desktop nativo em Rust com leitor de PDF integrado

## Context

Veja `proposal.md` para motivação e escopo. O repositório atual é um projeto sem `Cargo.toml` contendo:
- `livros/`: PDFs/EPUBs locais (fora do git).
- `relatorios/<slug>/`: `objetivo.md`, `00-mapa.md` e `NN-*.md` (ex.: `relatorios/fundamentals-of-software-architecture/`).
- `scripts/gerar_leitor.py` e `leitor/template.html`: leitor HTML legado que permanece intacto.
- `.github/workflows/validar.yml`: CI em `ubuntu-latest` que dispara `cargo test` automaticamente quando `Cargo.toml` existe e há alterações em `src/` ou `tests/`.
- `docs/telas/01-biblioteca` a `05-enviar-livro`: referências congeladas (`screen.png`, `code.html`) e fichas (`ficha.md`) do protótipo Stitch em `1440x900`.

## Goals / Non-Goals

**Goals:**
- Binário desktop nativo em Rust voltado para **Windows desktop** (com suíte de testes compatível com o CI `ubuntu-latest`), fiel ao protótipo Editorial Reading Studio (`1440x900`) e fontes embutidas (`Newsreader`, `Inter`, `JetBrains Mono`).
- Leitura 100% compatível com as convenções atuais de `livros/` e `relatorios/` descritas em `CLAUDE.md` e `scripts/gerar_leitor.py`.
- Captura headless determinística (`1440x900` PNG) rodando via `cargo test --test <alvo>` sem precisar de servidor gráfico, atendendo ao gate visual do `telas.md`.
- Motor de PDF integrado com PDFium dinâmico + fallback editorial transparente em Rust puro + leitura de capítulos EPUB + busca textual no documento.

**Non-Goals:**
- Chamadas a APIs externas de LLM ou sincronização em nuvem (Notion/Obsidian).
- Empacotamento/distribuição para Linux/macOS (Linux é apenas ambiente de execução do `cargo test` no CI).
- Reescrever ou remover o gerador HTML legado (`scripts/gerar_leitor.py`).

## Decisions

### 1. Stack GUI nativo: `eframe` + `egui` com fontes TTF embutidas
- **Escolha:** `eframe` / `egui` (100% Rust puro).
- **Alternativas descartadas:** Tauri (WebView + stack JS/HTML); Iced (maior boilerplate para split panes e captura headless); GPUI (dependências pesadas no Windows/CI).
- **Motivo:** controle exato de cores/medidas do `DESIGN.md`, fontes TTF embutidas (`include_bytes!`), suporte nativo a texturas RGBA para páginas de PDF e saída tesselada que viabiliza captura headless em testes.

### 2. Captura headless determinística (`src/captura.rs` + `tests/captura_telas.rs` + `tests/tela_*.rs`)
- **Escolha:** executar `egui::Context::run` com `screen_rect = 1440x900` por 2 frames, rasterizar as malhas e atlas de fontes em buffer RGBA via `image` em `src/captura.rs` e salvar em `.capturas/<tela>.png`.
- **Alternativa descartada:** `egui_kittest` com `wgpu` (pode falhar em máquinas/CI sem adaptador gráfico configurado).
- **Motivo:** atende ao gate visual de `telas.md` sem depender de GPU/display. A Onda 3 (`01-biblioteca`) valida o padrão visual e a paridade antes de liberar a Onda 4.

### 3. Motor de PDF integrado: `MotorPdf` com PDFium dinâmico explícito + fallback transparente + `LeitorEpub`
- **Escolha:** abstrair o motor atrás do trait `MotorPdf` em `src/pdf/mod.rs`:
  1. `PdfiumMotor` (`pdfium-render`): procura a biblioteca dinâmica na ordem (1) variável `PDFIUM_LIB_PATH`, (2) ao lado do executável (`pdfium.dll` / `libpdfium.so`), (3) `assets/pdfium/`. Documentar no `README` de build a versão compatível de `pdfium-binaries` para Windows x64. Renderiza páginas em bitmap RGBA com alta fidelidade (diagramas, fontes, imagens) e expõe busca textual + caixas de destaque quando localizadas.
  2. `FallbackTextoMotor` (`lopdf` + leitura de `livros/<slug>.txt`): usado quando PDFium não está instalado ou em testes headless sem DLL; extrai contagem de páginas e texto por página, suporta busca textual e sinaliza `modo_fallback = true` para a UI exibir um aviso discreto de que a renderização gráfica completa requer `pdfium.dll`.
  3. `LeitorEpub` (`zip` + `quick-xml`): abre `.epub`, lê `META-INF/container.xml` → OPF spine → XHTML dos capítulos e expõe seções navegáveis e busca textual no mesmo painel direito.
- **Alternativa descartada:** `mupdf` / `poppler` (exigem compilação C/C++ nativa e libs de sistema no Windows MSVC e Ubuntu).

### 4. Resolução da raiz da biblioteca e persistência local (`.leitura-estado.json`)
- **Escolha da raiz da biblioteca (`src/biblioteca.rs`):** ordem determinística: (1) argumento CLI `--raiz <pasta>`, (2) variável de ambiente `LEITURA_JIT_ROOT`, (3) diretório de trabalho atual se contiver `relatorios/` ou `livros/`, (4) diretórios ancestrais do executável até encontrar `relatorios/` ou `livros/`.
- **Persistência local (`src/estado.rs`):** grava `.leitura-estado.json` na raiz da biblioteca (fora do git, listado no `.gitignore`) com: última leitura (`livro_slug`, `capitulo_id`, `pagina_pdf`), progresso por livro/capítulo e respostas de fixação indexadas por `(livro_slug, capitulo_id, hash_enunciado_normalizado)` — garantindo que reordenar perguntas não troque respostas entre enunciados.

### 5. Ingestão atômica local (`src/ingestao.rs`)
- **Escolha:** preparar os arquivos de saída em diretório temporário na mesma partição (ou manter lista de rollback explícita) antes de publicar `livros/<slug>.<ext>`, `livros/<slug>.txt` (PDF com `\f` entre páginas, compatível com `scripts/gerar_leitor.py` e `CLAUDE.md`), `relatorios/<slug>/objetivo.md` e `relatorios/<slug>/00-mapa.md` marcado como `Rascunho inicial`. Em caso de erro em qualquer passo, limpar tudo o que foi criado na tentativa. Para PDFs/EPUBs pré-existentes em `livros/` sem pasta em `relatorios/`, reutilizar o arquivo existente sem sobrescrevê-lo.

## Risks / Trade-offs

- **Rasterizador CPU de `egui::Mesh` precisa cobrir clipping, UV do atlas de fontes e texturas RGBA** → Mitigação: testes unitários na Onda 1 conferindo dimensões `1440x900`, pixels não-vazios e cores exatas do tema antes de qualquer tela.
- **PDFium dinâmico ausente em máquina nova faz o app entrar em fallback textual** → Mitigação: aviso explícito no leitor quando `modo_fallback = true`, ordem documentada de busca de `pdfium.dll` e teste de verificação manual de PDF real na entrega final.
- **Variações de escrita em `00-mapa.md` e `NN-*.md`** → Mitigação: parsers tolerantes a espaços/hífens (`–`, `-`, `—`) e destinos múltiplos (`6–8, 487–496`), testados contra os arquivos reais em `relatorios/fundamentals-of-software-architecture/`.

## Paralelismo

### 1. Mapa de arquivos por módulo
- **Base do projeto, contratos, parsers e captura (Onda 1 — 1.1):** `Cargo.toml`, `.gitignore`, `src/lib.rs`, `src/modelos.rs`, `src/parsers/mod.rs`, `src/parsers/objetivo.rs`, `src/parsers/mapa.rs`, `src/parsers/relatorio.rs`, `src/parsers/citacoes.rs`, `src/captura.rs`, `tests/captura_telas.rs`, `tests/parsers_e_captura.rs`
- **Validador de captura (Onda 1 — 1.2, PR próprio com merge do Lucas):** `.agents/validadores.txt`
- **Biblioteca, ingestão atômica e estado local (Onda 2 — 2.1):** `src/biblioteca.rs`, `src/ingestao.rs`, `src/estado.rs`, `tests/ingestao_estado.rs`
- **Motor PDF e EPUB (Onda 2 — 2.2):** `src/pdf/mod.rs`, `src/pdf/pdfium.rs`, `src/pdf/fallback.rs`, `src/pdf/epub.rs`, `tests/motor_pdf.rs`
- **Base visual / Design System (Onda 2 — 2.3):** `assets/fonts/**`, `src/ui/mod.rs`, `src/ui/tema.rs`, `src/ui/chrome.rs`, `src/ui/componentes.rs`, `src/ui/fixtures.rs`, `tests/tema_tokens.rs`
- **Tela 01 — Biblioteca (Onda 3 — 3.1, sozinha por `telas.md`):** `src/ui/telas/mod.rs`, `src/ui/telas/biblioteca.rs`, `tests/tela_biblioteca.rs`
- **Telas 02 a 05 (Onda 4 — em paralelo):**
  - `4.1` (`02-mapa-livro`): `src/ui/telas/mapa.rs`, `tests/tela_mapa.rs`
  - `4.2` (`03-estudio-pdf`): `src/ui/telas/estudio.rs`, `tests/tela_estudio.rs`
  - `4.3` (`04-fixacao-pdf`): `src/ui/telas/fixacao.rs`, `tests/tela_fixacao.rs`
  - `4.4` (`05-enviar-livro`): `src/ui/telas/enviar.rs`, `tests/tela_enviar.rs`
- **Integração final do app desktop (Onda 5 — 5.1):** `src/main.rs`, `src/app.rs`, `src/ui/telas/mod.rs`, `tests/captura_telas.rs`, `tests/fluxo_integrado.rs`

### 2. Arquivos disputados e resolução
- `Cargo.toml` e `src/lib.rs`: fechados na Onda 1 (`1.1`) com todas as dependências aprovadas.
- Captura por tela na Onda 4: cada tela tem seu próprio binário de teste (`tests/tela_biblioteca.rs`, `tests/tela_mapa.rs`, `tests/tela_estudio.rs`, `tests/tela_fixacao.rs`, `tests/tela_enviar.rs`), todos registrados no `.agents/validadores.txt` na fatia `1.2`, evitando disputa de `tests/captura_telas.rs` entre tarefas paralelas. Na Onda 5 (`5.1`), `tests/captura_telas.rs` consolida a captura das 5 telas juntas.
- `src/ui/telas/mod.rs`: criado na Onda 3 (`3.1`) com `pub mod biblioteca;` e atualizado na Onda 5 (`5.1`) para exportar e conectar as 5 telas em `src/app.rs`. Na Onda 4 cada tela entrega seu módulo isolado e seu teste próprio sem tocar `mod.rs`.

### 3. Contratos fechados entre as partes
```rust
// src/modelos.rs (fechado na Onda 1)
pub enum Prioridade { LerNoOriginal, SoRelatorio, Referencia }
pub enum FormatoLivro { Pdf, Epub }
pub enum PerfilCompressao { ArquiteturaEngenharia, ProdutoNegocios }

pub struct CitacaoPagina {
    pub texto_original: String,
    pub pagina_impressa_inicio: Option<u32>,
    pub pagina_impressa_fim: Option<u32>,
    pub pagina_pdf_inicio: Option<u32>, // None quando offset desconhecido em citação impressa
    pub pagina_pdf_fim: Option<u32>,
    pub explicita_pdf: bool,
}

pub struct PerguntaFixacao {
    pub numero: usize,
    pub hash_enunciado: String,
    pub enunciado: String,
    pub citacao: Option<CitacaoPagina>,
    pub pontos_gabarito: Vec<String>,
}

// src/pdf/mod.rs (fechado na Onda 2)
pub struct RetanguloNormalizado { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

pub struct PaginaRenderizada {
    pub largura: usize,
    pub altura: usize,
    pub rgba: Vec<u8>,
    pub texto_pagina: Option<String>,
    pub modo_fallback: bool,
    pub destaques: Vec<RetanguloNormalizado>,
}

pub struct OcorrenciaBusca { pub pagina_1based: usize, pub trecho: String }

pub trait MotorPdf: Send + Sync {
    fn total_paginas(&self) -> usize;
    fn modo_fallback(&self) -> bool;
    fn renderizar_pagina(&self, pagina_1based: usize, escala: f32, termo_destaque: Option<&str>) -> Result<PaginaRenderizada, String>;
    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca>;
}
```

### 4. O que é sequencial e por quê
- **PR prévio de `docs/telas/`:** os worktrees filhos nascem de `origin/dev`; pela regra de `telas.md` seção 1.3, as referências congeladas e fichas precisam estar na `dev` antes da Onda 1.
- **Onda 1 (`1.1` e `1.2`) antes da Onda 2:** as fatias da Onda 2 dependem de `Cargo.toml`, `src/modelos.rs` e `src/captura.rs`; `1.2` tem PR próprio com merge exclusivo do Lucas para liberar os comandos de captura no `.agents/validadores.txt`.
- **Onda 2 (3 fatias paralelas) antes da Onda 3:** a primeira tela usa a base visual (`2.3`) e a biblioteca (`2.1`).
- **Onda 3 (`3.1` sozinha — `01-biblioteca`):** exigência de `telas.md` seção 2.3 ("Primeira tela, sozinha. Ela define o padrão: as outras têm `DEPENDE DE` nela e esperam a aprovação do Lucas").
- **Onda 4 (4 telas em paralelo):** módulos e testes independentes entre si.
- **Onda 5 (`5.1` sozinha — integração final):** conecta as 5 telas em `src/app.rs` / `src/main.rs` e consolida `tests/captura_telas.rs` para o portão final de aprovação por imagem.
