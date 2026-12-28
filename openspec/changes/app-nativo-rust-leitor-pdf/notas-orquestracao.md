# Notas de orquestração: app-nativo-rust-leitor-pdf
Sessão 3 | agy (gemini-4-neon, medium) | 2026-12-27 | ADE: Orca (Run run_b616c06c6a6c) | branch: LucasKohler/app-nativo-rust-leitor-pdf
Próxima tarefa: Iniciar Onda 3: fatia 3.1 (Tela 01-biblioteca, sozinha) a partir de origin/dev (119b1c41) no Run run_b616c06c6a6c, com gate visual (telas.md) e portão de aprovação por imagem antes da Onda 4.

## Decisões (com o porquê)
- Onda 1 concluída na dev (80852795): PR #1 (docs/telas), PR #2 (1.2 validadores), PR #3 (1.1 base Rust/parsers/captura).
- Onda 2 concluída na dev (119b1c41, 64 testes verdes): PR #4 (2.2 motor PDF/EPUB), PR #5 (2.3 base visual + fontes OFL em assets/fonts/), PR #6 (2.1 biblioteca/ingestão/estado). dev verde.
- R2 Codex em PRs #4/#5/#6: achados residuais de edge case/TOCTOU/fonte_editorial(px) aceitos via modo autônomo (gate_bdf05e46ce2c, gate_99535a954878, gate_75afbf0a99d7) após correção de todos os achados da R1.
- Nas telas das Ondas 3-5, usar fonte_editorial_para(ctx, px) em vez de fonte_editorial(px) para segurança no 1o passe; usar orca.exe (não orca.cmd) via python subprocess para enviar bodies longos no Windows.

## Preferências e correções do Lucas
- Seguir rigorosamente o protótipo Stitch congelado em docs/telas/, telas.md (gate visual comparando app.png vs screen.png + portão de imagem da 1a tela) e deslop-ui.

## Tentativas rejeitadas (tarefa: motivo)
- 2.1 gate 3: registrar_resposta gravava verificada=false; corrigido pelo mesmo worker (ctx_90734fbaa230).

## Pendências e dúvidas abertas
- Se algum worktree filho antigo (1-1, 2-1 ou 2-2) ainda estiver preso por handle do Windows, remover quando liberar (todos os PRs #3/#4/#5/#6 já estão MERGED).

## Workers em andamento (dispatch: tarefa)
