# incluir-pdfium
Trilha: Curta
Orquestrador: claude (o Lucas pediu) · Revisor: codex
## Contrato
Problema: sem a biblioteca PDFium, o leitor mostra só o texto extraído, sem diagramas nem layout. E só colocar a DLL trava o app: ao trocar de livro ou capítulo, ou ir para a Fixação, um segundo PDFium abre com o primeiro ainda vivo e espera para sempre.
Cenários:
1. WHEN `python scripts/baixar_pdfium.py` roda numa máquina Windows x64 THEN baixa o PDFium 7543 do GitHub `bblanchon/pdfium-binaries`, confere o SHA-256 e grava `assets/pdfium/pdfium.dll`, fora do git.
2. WHEN o SHA-256 não bate, o download falha ou o sistema não é Windows x64 THEN o script sai com erro claro e não grava nem altera a DLL.
3. WHEN a DLL está em `assets/pdfium/` THEN o leitor e a Fixação mostram a página real do PDF.
4. WHEN o usuário troca de livro ou capítulo, ou alterna entre leitor e Fixação, com o PDFium em uso THEN a nova tela abre com a página certa, sem travar, e dois livros abertos ao mesmo tempo não se misturam.
5. WHEN a DLL não existe ou não carrega THEN o app continua no modo de texto, como hoje.
6. WHEN a suíte roda com ou sem a DLL THEN todos os testes passam.
Fora de escopo: nitidez no ajuste à largura, barra da Fixação em janela estreita, Linux e macOS no script, mudança no CI.
Risco e como desfazer: `git revert`; apagar `assets/pdfium/` volta ao modo de texto. O binário é de terceiros e de 2025-11: vale a versão exata pelo hash, sem as correções de segurança posteriores.
Dependências novas: nenhuma
Migração: nenhuma
Aprovação: o Lucas autorizou o download e pediu autonomia ("seja autonomo") em 2026-12-28.
## Notas técnicas
- `pdfium-render` 0.8.37 (feature `thread_safe`) segura uma trava global do `FPDF_InitLibrary` ao `FPDF_DestroyLibrary`. Por isso só pode haver um `Pdfium` vivo por processo.
- Solução: uma thread única por processo, dona do `Pdfium` (nunca destruído) e de todos os documentos abertos, por id. `PdfiumMotor` vira só um cliente e fecha o documento no `Drop`.
- Versão 7543: a que o `pdfium-render` 0.8.37 espera (`pdfium_latest`).
- Medido em 2026-12-28 com os dois livros: abrir em 0,1 s e 0,4 s; página em menos de 0,1 s.
