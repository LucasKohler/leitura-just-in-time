# captura-visual-nativa Specification

## Purpose

TBD - created by archiving change app-nativo-rust-leitor-pdf. Update Purpose after archive.

## Requirements

### Requirement: Captura headless determinística das 5 telas em 1440x900
The system SHALL provide a headless test command that renders each implemented screen offscreen at `1440x900` using the exact fixture data from its `docs/telas/<tela>/ficha.md` and writes a PNG file outside git tracking (`.capturas/<tela>.png`).

#### Scenario: Geração de PNG headless sem janela gráfica
- **WHEN** the capture test command (`cargo test --test captura_telas`) runs in a headless environment (Windows or Linux CI without display server)
- **THEN** it produces a valid `1440x900` RGBA PNG image for each registered screen in `.capturas/<tela>.png` with non-empty editorial content

#### Scenario: Coerência de tokens visuais do design system
- **WHEN** automated visual-token tests run against the theme and screen fixtures
- **THEN** the theme colors (`#F4F1EA`, `#FAF8F5`, `#FFFFFF`, `#ECE8DF`, `#E2DDD3`, `#1C1917`, `#B84A27`, `#C2410C`, `#B45309`, `#A8A29E`), typography sizes, and sidebar/chrome dimensions match the values declared in `docs/telas/*/ficha.md`
