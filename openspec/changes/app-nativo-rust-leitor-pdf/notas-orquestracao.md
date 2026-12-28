# Notas de orquestração: app-nativo-rust-leitor-pdf
Sessão 5 | agy (gemini-4-neon, medium) | 2026-12-28 | ADE: Orca (Run run_b616c06c6a6c) | branch: LucasKohler/app-nativo-rust-leitor-pdf
Próxima tarefa: 5.1 [worker] Integração final do executável desktop (src/main.rs, src/app.rs), conexão das 5 telas e suíte consolidada de captura (tests/captura_telas.rs) a partir de origin/dev (e3718667).

## Decisões (com o porquê)
- Onda 1-3 concluídas na dev (85733725): PR #1-#7 (base, parsers, motor PDF/EPUB, tema/fixtures, ingestão/estado, Tela 01-biblioteca aprovada).
- Onda 4 concluída na dev (e3718667, dev verde) em paralelo (4 workers Pi): PR #9 (4.4 enviar, 15/15, 762cd664), PR #8 (4.1 mapa, 13/13, cec1e569), PR #10 (4.2 estudio, 21/21, 428936d1), PR #11 (4.3 fixacao, 22/22, e3718667).
- Gates visuais da Onda 4 aprovados (alta 0 / média 0 em todas); achados R1 corrigidos em todas e edge cases residuais da R2 aceitos via modo autônomo (gate_0a4a1959fa9f, gate_2192c21bb7f5, gate_a36a5dac2215, gate_7b94c5d85e5c).
- Na Onda 5 (5.1), ligar as 5 telas em src/app.rs usando TelaMapa::de_resumo_com_relatorios com lista real de NN-*.md; ao final, abrir portão final de aprovação por imagem do conjunto das 5 telas (telas.md seção 5), arquivar change e fazer retain.
- Usar python subprocess para comandos orca/gh com corpos longos ou JSON no Windows; modo autônomo ligado até 29/12 02:32.

## Preferências e correções do Lucas
- Seguir rigorosamente o protótipo Stitch congelado em docs/telas/, telas.md (gate visual comparando app.png vs screen.png) e deslop-ui.

## Tentativas rejeitadas (tarefa: motivo)
- 2.1 gate 3: registrar_resposta gravava verificada=false; corrigido pelo mesmo worker (ctx_90734fbaa230).

## Pendências e dúvidas abertas
- Executar Onda 5 (tarefa 5.1: src/main.rs, src/app.rs, src/ui/telas/mod.rs, tests/captura_telas.rs, tests/fluxo_integrado.rs) a partir de origin/dev (e3718667).
- Após 5.1 na dev: portão de aprovação final por imagem das 5 telas, arquivar change, PR final de estado, retain no Hindsight e fila(acao=avisar, pedido=terminou).

## Workers em andamento (dispatch: tarefa)
