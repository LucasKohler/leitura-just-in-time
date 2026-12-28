# Notas de orquestração: app-nativo-rust-leitor-pdf
Sessão 2 | agy (gemini-4-neon, medium) | 2026-12-27 | ADE: Orca (Run run_b616c06c6a6c) | branch: LucasKohler/app-nativo-rust-leitor-pdf
Próxima tarefa: Iniciar Onda 2 em paralelo (2.1 biblioteca/ingestão/estado, 2.2 motor PDF/EPUB, 2.3 base visual Editorial Reading Studio) a partir de origin/dev (80852795) no Run run_b616c06c6a6c.

## Decisões (com o porquê)
- Proposta OpenSpec aprovada em modo autônomo (até 28/12 08:17) após revisão do Codex (ctx_ec07dcf8a0d0).
- PR #1 (docs/telas/, trilha Direta) mergeado na dev (ca7f417b), dev verde.
- PR #2 (fatia 1.2, .agents/validadores.txt + proposal.md) mergeado na dev (2ded8336) pela Fábrica com autorizado após revisão Codex (ctx_62f7c5c0b8ad, 0 abertos), dev verde e origin/dev trazido para a branch de estado.
- PR #3 (fatia 1.1, base Rust/modelos/parsers/captura headless) mergeado na dev (80852795), CI verde (25 testes), revisão Codex R1 (9 achados corrigidos) + R2 (ctx_06a9e9847237: 3 médios de edge case aceitos via modo autônomo em gate_980a84e02cc3, 2 baixos abertos). dev verde.
- PowerShell 5.1 no Windows: use here-string literal (@'...'@) com stdin (python - ou gh --body-file -) ao passar JSON/backticks para orca.cmd ou gh.

## Preferências e correções do Lucas
- Seguir rigorosamente o protótipo Stitch congelado em docs/telas/, telas.md e deslop-ui.

## Tentativas rejeitadas (tarefa: motivo)
- 1.1 CI: falhou no ubuntu-latest por eframe com default-features = false sem x11/wayland; corrigido com eframe = "0.31" (ctx_f8efbec53f18).

## Pendências e dúvidas abertas
- Se os worktrees filhos 1-1 ou 1-2 ainda estiverem presos por handle do Windows, remover com orca worktree rm ou limpar_worktrees (PRs #2 e #3 já estão MERGED).

## Workers em andamento (dispatch: tarefa)
