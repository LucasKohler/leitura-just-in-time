# Tasks — fluxo-leitura

- [ ] 1.1 [worker] Topo que funciona: caminho clicável, menu lateral, troca de livro, sem enfeites (cenários 1, 2, 11)
  - ALVOS: `src/ui/chrome.rs`, `src/app.rs`, `src/ui/telas/biblioteca.rs`, `src/ui/telas/mapa.rs`, `src/ui/telas/estudio.rs`, `src/ui/telas/fixacao.rs`, `src/ui/telas/enviar.rs`, `tests/fluxo_integrado.rs`
  - DEPENDE DE: nada
  - REF: `openspec/changes/fluxo-leitura/proposal.md`
  - TESTES: clicar em cada parte do caminho, no menu e no seletor de livro, em todas as telas e em 960x640, 1440x900 e 1918x1064
  - VALIDADOR: `cargo test`

- [ ] 2.1 [worker] Páginas do relatório, modos de leitura e zoom (cenários 4 a 9)
  - ALVOS: `src/app.rs`, `src/pdf/mod.rs`, `src/ui/telas/estudio.rs`, `src/ui/telas/fixacao.rs`, `src/ui/telas/mapa.rs`, `tests/tela_estudio.rs`, `tests/tela_fixacao.rs`, `tests/fluxo_integrado.rs`
  - DEPENDE DE: 1.1
  - REF: `openspec/changes/fluxo-leitura/proposal.md`
  - TESTES: limites da faixa, citação fora da faixa, capítulo pendente, três modos nas duas telas, zoom mantido entre capítulos e abas, rolagem no topo, setas do teclado
  - VALIDADOR: `cargo test`

- [ ] 3.1 [worker] Busca no topo em todas as telas (cenário 3)
  - ALVOS: `src/ui/chrome.rs`, `src/app.rs`, `src/ui/telas/biblioteca.rs`, `src/ui/telas/mapa.rs`, `src/ui/telas/estudio.rs`, `src/ui/telas/fixacao.rs`, `tests/fluxo_integrado.rs`
  - DEPENDE DE: 2.1
  - REF: `openspec/changes/fluxo-leitura/proposal.md`
  - TESTES: abrir por clique e por Ctrl+K em cada tela, escolher capítulo, conceito e trecho, Esc, sem resultado
  - VALIDADOR: `cargo test`

- [ ] 4.1 [worker] Texto limpo e tabelas de verdade (cenário 10)
  - ALVOS: `src/parsers/relatorio.rs`, `src/ui/componentes.rs`, `src/ui/telas/biblioteca.rs`, `src/ui/telas/mapa.rs`, `src/ui/telas/estudio.rs`, `tests/tela_estudio.rs`, `tests/tela_mapa.rs`
  - DEPENDE DE: 3.1
  - REF: `openspec/changes/fluxo-leitura/proposal.md`
  - TESTES: relatórios reais dos dois livros sem marcação crua; tabela com cabeçalho e links de página
  - VALIDADOR: `cargo test`
