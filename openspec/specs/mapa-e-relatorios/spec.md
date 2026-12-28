# mapa-e-relatorios Specification

## Purpose

TBD - created by archiving change app-nativo-rust-leitor-pdf. Update Purpose after archive.

## Requirements

### Requirement: Parsing estruturado de 00-mapa.md
The system SHALL parse `00-mapa.md` to extract the central thesis, PDF page offset (`página impressa + N`, `página impressa - N`, `deslocamento zero`, or unknown/absent), chapter classification table with priorities (`🔴`, `🟡`, `⚪`), and the concept index with chapter and page references.

#### Scenario: Extração de deslocamento positivo, negativo, zero ou ausente
- **WHEN** `00-mapa.md` contains `página impressa + 24`, `página impressa - 3`, `deslocamento zero`, or omits the offset declaration
- **THEN** the parser returns `Some(24)`, `Some(-3)`, `Some(0)`, or `None` respectively

#### Scenario: Classificação de capítulos e status de relatório
- **WHEN** `00-mapa.md` lists chapters with `🔴`, `🟡`, or `⚪` and `relatorios/<slug>/` contains some `NN-*.md` files
- **THEN** each chapter entry exposes its priority (`Ler no original`, `Só relatório`, `Referência`), printed page range, and whether its report is `Relatório pronto` or `Pendente`

#### Scenario: Índice de conceitos com destinos múltiplos e busca
- **WHEN** a concept index row lists multiple page ranges separated by commas (e.g. `6–8, 487–496`) and the user filters concepts
- **THEN** matching concepts are displayed with an individual clickable page reference for each range

### Requirement: Parsing de relatórios NN-titulo.md e citações clicáveis
The system SHALL parse chapter reports `NN-*.md` preserving editorial headings, lists, blockquotes, and tables, and SHALL detect clickable page citations (`p. 30–33`, `p. 47`, `PDF 54–57`, and table columns starting with `Páginas`).

#### Scenario: Citação de página impressa convertida pelo deslocamento
- **WHEN** a report contains `p. 47` or `p. 52–55` and the book offset is `Some(14)`
- **THEN** the citation resolves to PDF page `Some(61)` or `Some(66)` (with range end `Some(69)`), clamping or rejecting out-of-range targets safely without panicking

#### Scenario: Citação impressa com deslocamento desconhecido vs citação explícita PDF
- **WHEN** the book offset is `None` (unknown) and a report contains both `p. 47` and `PDF 54–57`
- **THEN** `p. 47` is rendered as non-navigable with an inline hint that the PDF offset is missing, while `PDF 54–57` still resolves directly to PDF page `54` and jumps normally

#### Scenario: Citação em coluna de tabela Páginas
- **WHEN** a Markdown table has a column header starting with `Páginas` containing ranges such as `30–33` or `6–8, 487–496`
- **THEN** each range becomes an individual clickable citation mapped through the book offset when known
