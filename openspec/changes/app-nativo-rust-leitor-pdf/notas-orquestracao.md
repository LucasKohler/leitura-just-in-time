# Notas de orquestração: app-nativo-rust-leitor-pdf
Sessão 4 | agy (gemini-4-neon, medium) | 2026-12-28 | ADE: Orca (Run run_b616c06c6a6c) | branch: LucasKohler/app-nativo-rust-leitor-pdf
Próxima tarefa: Iniciar Onda 4 em paralelo: 4.1 (02-mapa-livro), 4.2 (03-estudio-pdf), 4.3 (04-fixacao-pdf) e 4.4 (05-enviar-livro) a partir de origin/dev (85733725).

## Decisões (com o porquê)
- Onda 1 concluída na dev (80852795): PR #1 (docs/telas), PR #2 (1.2 validadores), PR #3 (1.1 base Rust/parsers/captura).
- Onda 2 concluída na dev (119b1c41, 64 testes verdes): PR #4 (2.2 motor PDF/EPUB), PR #5 (2.3 base visual + fontes OFL), PR #6 (2.1 biblioteca/ingestão/estado).
- Onda 3 concluída na dev (85733725, dev verde): PR #7 (3.1 Tela 01-biblioteca, 14/14 testes, gate visual alta 0/média 0/baixa 3). R1 Codex (8 achados) -> 5 altos/médios corrigidos; R2 Codex (3 médios residuais de edge case) e portão de imagem da 1a tela aprovados via modo autônomo (gate_337af13ecc34 e gate_b4cad25ebc9a).
- Nas telas da Onda 4 (4.1, 4.2, 4.3, 4.4), lançar os 4 workers em paralelo a partir de origin/dev (85733725), usar fonte_editorial_para(ctx, px) e incluir src/ui/telas/mod.rs nos ALVOS de cada fatia para exportar o módulo da tela; seguir padrão de src/ui/telas/biblioteca.rs.
- Usar orca.exe via python subprocess para bodies longos no Windows; modo autônomo ligado até 29/12 02:32.

## Preferências e correções do Lucas
- Seguir rigorosamente o protótipo Stitch congelado em docs/telas/, telas.md (gate visual comparando app.png vs screen.png) e deslop-ui.

## Tentativas rejeitadas (tarefa: motivo)
- 2.1 gate 3: registrar_resposta gravava verificada=false; corrigido pelo mesmo worker (ctx_90734fbaa230).

## Pendências e dúvidas abertas
- Iniciar Onda 4 em paralelo (4.1 mapa, 4.2 estudio, 4.3 fixacao, 4.4 enviar) a partir de origin/dev (85733725) no Run run_b616c06c6a6c.
- Remover worktree filho antigo app-nativo-rust-leitor-pdf-3-1 (PR #7 já MERGED) quando handle do Windows liberar.

## Workers em andamento (dispatch: tarefa)
