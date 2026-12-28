# biblioteca-e-ingestao Specification

## Purpose

TBD - created by archiving change app-nativo-rust-leitor-pdf. Update Purpose after archive.

## Requirements

### Requirement: Descoberta local de livros enviados
The system SHALL discover books from the configured library root (`livros/` and `relatorios/`), associating each `relatorios/<slug>/` folder with its `objetivo.md`, `00-mapa.md`, chapter reports `NN-*.md`, and original PDF/EPUB file in `livros/`.

#### Scenario: Livro com relatório e PDF presente
- **WHEN** `relatorios/<slug>/objetivo.md` references `` `livros/<slug>.pdf` `` and that file exists on disk
- **THEN** the library lists the book with its title from `# <Título>`, authors, learning goal, format `PDF`, chapter counts by priority (`🔴`, `🟡`, `⚪`), and reading progress

#### Scenario: Livro com PDF declarado mas ausente no disco
- **WHEN** `objetivo.md` references a PDF path that does not exist in `livros/`
- **THEN** the library still lists the book and marks the PDF as unavailable without crashing or blocking report reading

#### Scenario: PDF ou EPUB pré-existente sem pasta de relatórios
- **WHEN** a `.pdf` or `.epub` file exists in `livros/` without a matching `relatorios/<slug>/` folder
- **THEN** the library lists the book with status `Sem mapa`, allowing the user either to open the file directly in the reader or to launch `Adicionar livro` pre-filled for that existing slug to create `objetivo.md` and `00-mapa.md` without overwriting the source file

### Requirement: Filtros de biblioteca, retomada e busca rápida
The system SHALL allow filtering books by `Biblioteca`, `Em leitura`, and `Concluídos`, resuming the last opened chapter/page, and searching across books and concepts via `Ctrl+K`.

#### Scenario: Filtragem por progresso na barra lateral
- **WHEN** the user selects `Em leitura` or `Concluídos`
- **THEN** only books with progress between 1% and 99% (for `Em leitura`) or 100% (for `Concluídos`) are displayed

#### Scenario: Busca rápida por livro ou conceito
- **WHEN** the user triggers `Ctrl+K` and types a query matching a book title, author, or concept from `00-mapa.md`
- **THEN** matching books and concepts are returned with direct navigation to the book or target page

#### Scenario: Retomar última leitura
- **WHEN** a book chapter and PDF page were previously opened and saved in local state
- **THEN** the "Retomar leitura" bar displays that book, chapter, and PDF page and opens directly at that position

### Requirement: Envio e ingestão atômica de novos livros PDF e EPUB
The system SHALL allow selecting a local `.pdf` or `.epub` file, entering the learning goal, compression profile, and optional PDF page offset, and atomically creating `livros/<slug>.<ext>`, `livros/<slug>.txt` (for PDFs, pages separated by `\f`), `relatorios/<slug>/objetivo.md`, and a clearly marked initial draft `relatorios/<slug>/00-mapa.md`.

#### Scenario: Ingestão válida de novo livro PDF
- **WHEN** the user selects a valid `.pdf` file, fills the learning goal, chooses `Arquitetura e Engenharia (~55%)`, sets offset `14`, and clicks `Gerar mapa`
- **THEN** the system writes `livros/<slug>.pdf`, extracts `livros/<slug>.txt` (when text is extractable), writes `relatorios/<slug>/objetivo.md` with the selected compression profile and goal, writes `relatorios/<slug>/00-mapa.md` marked as `Rascunho inicial` with `página impressa + 14` and any outline chapters found (or an explicit empty chapter section when the PDF has no outline), and opens the new book in the map view

#### Scenario: Ingestão válida de novo livro EPUB
- **WHEN** the user selects a valid `.epub` file and fills the learning goal
- **THEN** the system disables the numeric PDF offset field with an inline explanation, copies the file to `livros/<slug>.epub`, extracts chapter headings from the EPUB spine, and writes `objetivo.md` and `00-mapa.md` marked as `Rascunho inicial` referencing chapters/sections

#### Scenario: Validação de entrada inválida, duplicidade e rollback em erro de escrita
- **WHEN** the user submits without a file, with an unsupported extension, with an empty learning goal, with a slug that already has `relatorios/<slug>/`, or when an I/O failure occurs mid-ingestion
- **THEN** the system rejects or rolls back the operation, cleans up any newly created partial files or directories from that attempt, and displays an inline error without corrupting existing books
