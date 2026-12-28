# perguntas-fixacao Specification

## Purpose

TBD - created by archiving change app-nativo-rust-leitor-pdf. Update Purpose after archive.

## Requirements

### Requirement: Extração das 3 perguntas de fixação do relatório
The system SHALL extract the numbered fixation questions from the `## Perguntas de fixação` section of a chapter report `NN-*.md` and associate a page chip only when a page citation is explicitly present in that question.

#### Scenario: Relatório com 3 perguntas numeradas
- **WHEN** a chapter report contains a `## Perguntas de fixação` section with 3 numbered items
- **THEN** the fixation view lists all 3 questions with progress indicator `N de 3 respondidas` and clickable page chips only for questions that carry an explicit page citation

#### Scenario: Relatório sem seção de perguntas de fixação
- **WHEN** a chapter report does not contain a `## Perguntas de fixação` section
- **THEN** the fixation view shows an empty-state explanation and a link back to the `Leitura` tab

### Requirement: Resposta, verificação local, gabarito opcional e persistência estável
The system SHALL allow typing an answer for the active question, verifying it locally, revealing reference key points when available (or guiding self-review when the report has no dedicated answer key), and persisting answers keyed by a stable hash of the normalized question prompt.

#### Scenario: Submissão de resposta válida e persistência por hash do enunciado
- **WHEN** the user writes a non-empty answer and clicks `Verificar resposta`
- **THEN** the question transitions to `Respondida`, displays the local review block and `Aprofundar conceito →` link (jumping to the cited page when present or to the chapter report on `Leitura`), increments the answered counter, and saves the state to disk keyed by the normalized prompt hash

#### Scenario: Tentativa de verificar resposta vazia
- **WHEN** the user clicks `Verificar resposta` with an empty or whitespace-only answer
- **THEN** the system keeps the question open and shows an inline validation error without modifying saved progress

#### Scenario: Revelar gabarito sem alterar resposta
- **WHEN** the user clicks `Revelar gabarito`
- **THEN** the system displays relevant excerpts/key points extracted from the chapter report (or states that no dedicated answer key exists and offers self-review cues) without marking the question as answered

#### Scenario: Clicar no chip de página sem revelar gabarito
- **WHEN** the user clicks a question's page chip (e.g. `p. 51`)
- **THEN** the adjacent PDF viewer jumps to the resolved PDF page without revealing the answer key or changing the question's answered state
