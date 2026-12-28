# Notas de orquestração: app-nativo-rust-leitor-pdf
Sessão 6 | agy (gemini-4-neon, medium) | 2026-12-28 | ADE: Orca (Run run_b616c06c6a6c) | branch: LucasKohler/app-nativo-rust-leitor-pdf
Próxima tarefa: Concluído — todas as 10 tarefas (1.1 a 5.1) na dev verde (2b0c7eb3).

## Decisões (com o porquê)
- Todas as 5 ondas concluídas na dev (2b0c7eb3, dev verde): PR #1-#12 (docs/telas, base/parsers, validadores, ingestão/estado, motor PDF/EPUB, tema/fixtures, 5 telas aprovadas e integração final 5.1).
- Onda 5 (5.1, PR #12): integração do executável desktop (src/main.rs, src/app.rs, src/lib.rs, src/ui/telas/mod.rs), captura consolidada das 5 telas (tests/captura_telas.rs) e 13 testes ponta a ponta (tests/fluxo_integrado.rs).
- R1 Codex (ctx_456a6f0612ae): 10 achados corrigidos em 9e0e70b; R2 Codex (ctx_bdf3803aed72): 7 bordas raras justificadas e aceitas via gate_314063b8098e (modo autônomo).
- Portão final por imagem das 5 telas (telas.md seção 5, gate_03957e38e66b) aprovado via modo autônomo; change arquivado.

## Preferências e correções do Lucas
- Seguir rigorosamente o protótipo Stitch congelado em docs/telas/, telas.md (gate visual comparando app.png vs screen.png) e deslop-ui.

## Tentativas rejeitadas (tarefa: motivo)
- 2.1 gate 3: registrar_resposta gravava verificada=false; corrigido (ctx_90734fbaa230).
- 5.1 gate 3: resolver_raiz_aplicativo não lia LEITURA_JIT_ROOT; corrigido (ctx_78d2e7270c1c).

## Pendências e dúvidas abertas
- PR final de estado/arquivamento na dev, retain no Hindsight e avisar fábrica (terminou).

## Workers em andamento (dispatch: tarefa)
