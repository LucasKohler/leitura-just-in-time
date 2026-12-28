# Notas de orquestração: app-nativo-rust-leitor-pdf
Sessão 1 | agy (gemini-4-neon, medium) | 2026-12-27 | ADE: Orca | branch: LucasKohler/app-nativo-rust-leitor-pdf
Próxima tarefa: Publicar PR prévio de docs/telas/ na dev e iniciar Onda 1 (1.1 e 1.2) em sessão nova de agy.

## Decisões (com o porquê)
- Proposta OpenSpec aprovada em modo autônomo (até 28/12 08:17) após revisão do Codex (ctx_ec07dcf8a0d0): 12 achados (5 altos, 6 médios, 1 baixo), todos corrigidos em proposal/specs/design/tasks/ficha 03 e registrados via fila(acao=decidir).
- Stack nativa Rust: eframe/egui com fontes embutidas, PDFium dinâmico + fallback editorial transparente + EPUB, captura headless 1440x900 em CPU pura.

## Preferências e correções do Lucas
- Seguir rigorosamente o protótipo Stitch congelado em docs/telas/, telas.md e deslop-ui.

## Tentativas rejeitadas (tarefa: motivo)

## Pendências e dúvidas abertas
- PR prévio de docs/telas/ na dev (trilha Direta, sem change) antes da Onda 1 para worktrees filhos enxergarem screen.png/code.html/ficha.md (telas.md seção 1.3).
- Fatia 1.2 (.agents/validadores.txt) exige merge do Lucas (LIMITE no modo autônomo).

## Workers em andamento (dispatch: tarefa)
