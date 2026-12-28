# leitor-pdf-integrado Specification

## Purpose

TBD - created by archiving change app-nativo-rust-leitor-pdf. Update Purpose after archive.

## Requirements

### Requirement: Renderização integrada de páginas de PDF com controles de leitura e busca
The system SHALL render PDF pages inside the native application pane with navigation (previous/next/direct jump), page counter (`atual / total`), zoom controls (`-`, `%`, `+`), fit-to-width toggle, in-document text search, and `Modo foco PDF`.

#### Scenario: Salto sincronizado a partir de citação do relatório
- **WHEN** the user clicks a citation chip targeting PDF page `61`
- **THEN** the integrated PDF viewer jumps to page `61`, updates the counter to `61 / <total>`, and updates the footer synchronization indicator

#### Scenario: Busca de texto dentro do PDF
- **WHEN** the user opens the PDF toolbar search input and searches for a term present in the book
- **THEN** the viewer finds matching pages, shows result count, and allows jumping between matches

#### Scenario: Navegação respeitando limites de página e Modo foco PDF
- **WHEN** the viewer is on page `1` or `<total>`, or the user toggles `Modo foco PDF`
- **THEN** out-of-bounds navigation is clamped with disabled controls, and `Modo foco PDF` hides/restores the adjacent report or fixation column

### Requirement: Motor PDF resiliente com PDFium explícito, fallback transparente e suporte a EPUB
The system SHALL render PDFs through PDFium when the dynamic library (`pdfium.dll` / `libpdfium.so`) is found (next to the executable, in `assets/pdfium/`, or via `PDFIUM_LIB_PATH`), SHALL fall back cleanly to a pure-Rust editorial text renderer when PDFium is absent with an explicit inline notice, and SHALL render extracted EPUB chapters in the same viewer pane.

#### Scenario: PDF aberto sem biblioteca PDFium instalada
- **WHEN** a valid PDF is opened in an environment where `pdfium` dynamic library is unavailable
- **THEN** the viewer falls back to rendering extracted page text in an editorial white sheet without panicking and displays a discreet banner stating that graphical PDF rendering requires PDFium, keeping navigation, search, and zoom functional

#### Scenario: Livro em formato EPUB aberto no leitor
- **WHEN** the user opens a book whose source file is `.epub`
- **THEN** the viewer displays the extracted chapter text with section navigation and in-book search instead of fixed PDF page numbers

### Requirement: Destaque visual de referência sincronizada
The system SHALL display a synchronized visual indicator when opened from a citation or fixation question: highlighting the matched text region (`rgba(253, 230, 138, 0.45)` fill with `2px` `#B84A27` bottom border) when text/coordinates are matched on the page, or showing a discreet synchronized page header marker (`Referência sincronizada · p. N`) when only a page number is available.

#### Scenario: Destaque com trecho localizado vs referência apenas de página
- **WHEN** a citation jumps to a PDF page with a matched snippet or with only a page number
- **THEN** the viewer highlights the matched snippet when located and never fabricates a highlight over unrelated text when only the page number is known
