use leitura_just_in_time::modelos::FormatoLivro;
use leitura_just_in_time::paginas::PaginasDisponiveis;
use leitura_just_in_time::parsers::mapa::parse_mapa;
use leitura_just_in_time::parsers::relatorio::parse_relatorio;

#[test]
fn cabecalho_com_impressa_e_pdf_define_faixa_e_inclui_citacoes() {
    let md = r#"# Cap. 2 — Pensamento arquitetural

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60) · leitura do original: ~45 min

## Ideia central

Texto dentro da faixa (p. 20) e uma citação fora da faixa (p. 341).
"#;
    let relatorio = parse_relatorio(md, Some(24));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        2,
        422,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), Some((41, 60)));
    assert_eq!(paginas.offset_pdf(), Some(24));
    assert!(!paginas.ilimitada());
    assert!(paginas.contem(41));
    assert!(paginas.contem(60));
    assert!(paginas.contem(365));
    assert!(!paginas.contem(61));
    assert!(!paginas.contem(340));
    assert!(paginas.paginas().windows(2).all(|par| par[0] < par[1]));
    assert_eq!(paginas.rotulo_contador(41, 422), "17 / 36");
    assert_eq!(paginas.rotulo_contador(60, 422), "36 / 36");
    assert_eq!(paginas.rotulo_contador(365, 422), "p. 341");
    assert!(paginas.citacao_fora_da_faixa(365));
    assert!(!paginas.citacao_fora_da_faixa(50));
    assert_eq!(paginas.rodape_sincronia(41), Some("Página 17".to_string()));
    assert_eq!(paginas.inicio_capitulo(), 41);
}

#[test]
fn cabecalho_so_com_pdf_sem_numeracao_impressa() {
    let md = r#"# Cap. 1 — Introdução

> 🟡 **Só relatório** · páginas do PDF 10–25 (sem numeração impressa)

## Ideia central

Texto com citação (PDF 30) fora da faixa.
"#;
    let relatorio = parse_relatorio(md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        1,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), Some((10, 25)));
    assert_eq!(paginas.offset_pdf(), None);
    assert!(paginas.contem(10));
    assert!(paginas.contem(25));
    assert!(paginas.contem(30));
    assert!(!paginas.contem(9));
    assert_eq!(paginas.rotulo_contador(10, 100), "10 / 25");
    assert_eq!(paginas.rotulo_contador(30, 100), "p. 30");
    assert!(paginas.citacao_fora_da_faixa(30));
}

#[test]
fn sem_faixa_no_cabecalho_usa_faixa_do_mapa() {
    let mapa_md = r#"# Mapa do livro — Livro Teste

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 24.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 3 | Modularidade | 37–54 | 🔴 | 03-modularidade.md |
"#;
    let mapa = parse_mapa(mapa_md);
    let md = r#"# Cap. 3 — Modularidade

## Ideia central

Texto (p. 40) e uma citação além do capítulo (p. 99).
"#;
    let relatorio = parse_relatorio(md, Some(24));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        Some(&mapa),
        3,
        300,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), Some((61, 78)));
    assert!(paginas.contem(61));
    assert!(paginas.contem(78));
    assert!(paginas.contem(64));
    assert!(paginas.contem(123));
    assert!(!paginas.contem(79));
    assert_eq!(paginas.rotulo_contador(61, 300), "37 / 54");
    assert_eq!(paginas.rotulo_contador(123, 300), "p. 99");
}

#[test]
fn faixa_invertida_e_paginas_alem_do_total_sao_descartadas() {
    let md = r#"# Cap. 4 — Faixa quebrada

> 🔴 **Essencial** · páginas 30–20

## Ideia central

Citações (p. 20–10) e (p. 120).
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        4,
        80,
        FormatoLivro::Pdf,
    );
    // Sem faixa válida no cabeçalho nem mapa, permanece sem limite.
    assert!(paginas.ilimitada());
    assert_eq!(paginas.faixa(), None);
    assert!(paginas.contem(80));

    let mapa_md = r#"# Mapa do livro — Livro Teste

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 14.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 4 | Capítulo | 16–26 | 🔴 | 04-capitulo.md |
"#;
    let mapa = parse_mapa(mapa_md);
    let relatorio = parse_relatorio(md, Some(14));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        Some(&mapa),
        4,
        80,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), Some((30, 40)));
    assert!(paginas.paginas().iter().all(|pagina| *pagina >= 1 && *pagina <= 80));
    assert!(paginas.contem(30));
    assert!(paginas.contem(40));
    assert!(!paginas.contem(120));
    assert!(!paginas.contem(134));
}

#[test]
fn setas_navegam_pela_lista_e_pedido_fora_cai_no_inicio() {
    let md = r#"# Cap. 2 — Navegação

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60)

## Ideia central

Citações (p. 20) e (p. 365).
"#;
    let relatorio = parse_relatorio(md, Some(24));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        2,
        422,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.anterior(41), None);
    assert_eq!(paginas.proxima(60), Some(389));
    assert_eq!(paginas.anterior(389), Some(60));
    assert_eq!(paginas.proxima(389), None);
    assert_eq!(paginas.rotulo_contador(389, 422), "p. 365");
    assert_eq!(paginas.normalizar(200, 422), 41);
    assert_eq!(paginas.normalizar(0, 422), 41);
    assert_eq!(paginas.normalizar(389, 422), 389);
}

#[test]
fn epub_fica_sem_limite_mesmo_com_faixa() {
    let md = r#"# Cap. 1 — Introdução

> 🔴 **Essencial** · páginas 1–10 (PDF 5–14)

## Ideia central

Texto (p. 3).
"#;
    let relatorio = parse_relatorio(md, Some(4));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        1,
        100,
        FormatoLivro::Epub,
    );
    assert!(paginas.ilimitada());
    assert_eq!(paginas.faixa(), None);
    assert!(paginas.contem(1));
    assert!(paginas.contem(100));
    assert_eq!(paginas.rotulo_contador(7, 100), "7 / 100");
}

#[test]
fn cabecalho_com_faixa_alem_do_total_usa_faixa_do_mapa() {
    let mapa_md = r#"# Mapa do livro — Livro Teste

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 14.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Meio | 11–20 | 🟡 | 02-meio.md |
"#;
    let mapa = parse_mapa(mapa_md);
    let md = r#"# Cap. 2 — Meio

> 🔴 **Essencial** · páginas 11–20 (PDF 900–1000)

## Ideia central

Texto (p. 15).
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        Some(&mapa),
        2,
        80,
        FormatoLivro::Pdf,
    );
    assert_eq!(
        paginas.faixa(),
        Some((25, 34)),
        "faixa do cabeçalho além do total deve cair na faixa do mapa"
    );
    assert!(paginas.contem(25));
    assert!(paginas.contem(34));
    assert!(!paginas.contem(35));
}

#[test]
fn sem_relatorio_e_sem_mapa_fica_sem_limite() {
    let paginas = PaginasDisponiveis::calcular(None, None, 1, 200, FormatoLivro::Pdf);
    assert!(paginas.ilimitada());
    assert_eq!(paginas.faixa(), None);
    assert_eq!(paginas.rotulo_contador(61, 200), "61 / 200");
    assert_eq!(paginas.rodape_sincronia(61), None);
}

#[test]
fn relatorio_sem_faixa_limita_as_paginas_citadas_e_sem_citacoes_continua_ilimitado() {
    let md = r#"# Cap. 5 — Sem faixa no cabeçalho

## Ideia central

Texto com citações (p. 20), (p. 5) e uma referência explícita (PDF 50).

## Perguntas de fixação

1. Como aplicar? (p. 30)
   - resposta: aplicando.
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        5,
        100,
        FormatoLivro::Pdf,
    );
    assert!(!paginas.ilimitada());
    assert_eq!(paginas.faixa(), None);
    assert_eq!(paginas.paginas(), &[19, 34, 44, 50]);
    assert_eq!(paginas.inicio_capitulo(), 19);
    assert!(paginas.contem(19));
    assert!(paginas.contem(34));
    assert!(paginas.contem(44));
    assert!(paginas.contem(50));
    assert!(!paginas.contem(20));
    assert!(!paginas.contem(80));
    assert_eq!(paginas.anterior(34), Some(19));
    assert_eq!(paginas.proxima(34), Some(44));
    assert_eq!(paginas.normalizar(80, 100), 19);
    assert_eq!(paginas.normalizar(34, 100), 34);
    assert_eq!(
        paginas.rotulo_contador(34, 100),
        "p. 20",
        "sem faixa, mas com offset, o contador deveria mostrar o número impresso"
    );

    let sem_citacoes = r#"# Cap. 6 — Só texto

## Ideia central

Nenhuma referência de página aqui.
"#;
    let relatorio = parse_relatorio(sem_citacoes, Some(14));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        6,
        100,
        FormatoLivro::Pdf,
    );
    assert!(paginas.ilimitada());
    assert_eq!(paginas.faixa(), None);
    assert!(paginas.contem(1));
    assert!(paginas.contem(100));
    assert_eq!(paginas.rotulo_contador(34, 100), "34 / 100");
}

#[test]
fn offset_do_cabecalho_tem_prioridade_sobre_o_do_mapa() {
    let mapa_md = r#"# Mapa do livro — Livro Teste

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 20.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Pensamento arquitetural | 17–36 | 🔴 | 02-pensamento.md |
"#;
    let mapa = parse_mapa(mapa_md);
    assert_eq!(mapa.offset_pdf, Some(20));
    let md = r#"# Cap. 2 — Pensamento arquitetural

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60) · leitura do original: ~45 min

## Ideia central

Texto fora da faixa (p. 39).
"#;
    let relatorio = parse_relatorio(md, Some(20));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        Some(&mapa),
        2,
        422,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.offset_pdf(), Some(24));
    assert_eq!(paginas.faixa(), Some((41, 60)));
    assert_eq!(paginas.rotulo_contador(41, 422), "17 / 36");
    assert_eq!(paginas.pagina_pdf_de_impressa(39), 63);
    assert_eq!(paginas.rotulo_contador(63, 422), "p. 39");
    assert!(
        paginas.contem(63),
        "a citação p. 39 deveria ser convertida com o offset do cabeçalho (63), não com o do mapa (59)"
    );
}

#[test]
fn sem_as_duas_faixas_no_cabecalho_offset_do_mapa_vale() {
    let mapa_md = r#"# Mapa do livro — Livro Teste

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 20.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Pensamento arquitetural | 17–36 | 🔴 | 02-pensamento.md |
"#;
    let mapa = parse_mapa(mapa_md);
    let md = r#"# Cap. 2 — Pensamento arquitetural

> 🔴 **Essencial** · páginas 17–36

## Ideia central

Texto (p. 39).
"#;
    let relatorio = parse_relatorio(md, Some(20));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        Some(&mapa),
        2,
        422,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.offset_pdf(), Some(20));
    assert_eq!(paginas.faixa(), Some((37, 56)));
    assert_eq!(paginas.rotulo_contador(37, 422), "17 / 36");
    assert_eq!(paginas.pagina_pdf_de_impressa(39), 59);
}

#[test]
fn blockquote_do_corpo_nao_define_offset_nem_faixa() {
    let md = r#"# Cap. 1 — Introdução

## Ideia central

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60)

Texto (p. 20).
"#;
    let relatorio = parse_relatorio(md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        1,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.offset_pdf(), None);
    assert_eq!(paginas.faixa(), None);
    assert_eq!(
        paginas.rotulo_contador(41, 100),
        "41 / 100",
        "sem offset/faixa de cabeçalho, o contador não deveria virar 17 / 36"
    );
}

#[test]
fn offset_do_cabecalho_invalido_para_o_total_nao_vale() {
    let md = r#"# Cap. 2 — Faixa além do total

> 🔴 **Essencial** · páginas 11–20 (PDF 71–80)

## Ideia central

Texto (p. 15).
"#;
    let relatorio = parse_relatorio(md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        2,
        75,
        FormatoLivro::Pdf,
    );
    assert_eq!(
        paginas.offset_pdf(),
        None,
        "offset do cabeçalho não vale quando a faixa PDF passa do total de páginas"
    );
    assert_eq!(paginas.faixa(), None);
    assert_eq!(
        paginas.rotulo_contador(71, 75),
        "71 / 75",
        "faixa inválida do cabeçalho não deveria virar impresso"
    );
}

#[test]
fn sem_faixa_com_citacoes_usa_impresso_no_contador_quando_ha_offset() {
    let md = r#"# Cap. 5 — Sem faixa no cabeçalho

## Ideia central

Texto (p. 19) e (p. 39).
"#;
    let relatorio = parse_relatorio(md, Some(24));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        5,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), None);
    assert_eq!(paginas.offset_pdf(), Some(24));
    assert_eq!(paginas.rotulo_contador(43, 100), "p. 19");
    assert_eq!(paginas.rotulo_contador(63, 100), "p. 39");
    assert_eq!(paginas.pagina_pdf_de_impressa(39), 63);

    let sem_offset_md = r#"# Cap. 5 — Sem faixa e sem offset

## Ideia central

Texto (PDF 19).
"#;
    let sem_offset = parse_relatorio(sem_offset_md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&sem_offset),
        None,
        5,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), None);
    assert_eq!(paginas.offset_pdf(), None);
    assert_eq!(paginas.rotulo_contador(19, 100), "19 / 100");
    assert_eq!(paginas.pagina_pdf_de_impressa(39), 39);
}

#[test]
fn offset_derivado_do_cabecalho_quando_mapa_nao_tem_offset() {
    let md = r#"# Cap. 2 — Pensamento arquitetural

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60) · leitura do original: ~45 min

## Ideia central

Texto dentro da faixa e citação impressa fora dela (p. 39).
"#;
    let relatorio = parse_relatorio(md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        2,
        422,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.offset_pdf(), Some(24));
    assert_eq!(paginas.faixa(), Some((41, 60)));
    assert!(!paginas.ilimitada());
    assert_eq!(paginas.rotulo_contador(41, 422), "17 / 36");
    assert_eq!(paginas.rotulo_contador(60, 422), "36 / 36");
    assert_eq!(paginas.pagina_pdf_de_impressa(39), 63);
    assert_eq!(paginas.rotulo_contador(63, 422), "p. 39");
    assert!(paginas.contem(63));
    assert!(paginas.contem(41));
    assert!(!paginas.contem(61));
    assert_eq!(paginas.inicio_capitulo(), 41);
}

#[test]
fn relatorio_com_h2_e_citacao_no_topo_nao_define_offset_nem_faixa() {
    let md = r#"## Ideia central

> Páginas do PDF 17–36 · páginas 17–36 (PDF 41–60)

Texto da ideia central.
"#;
    let relatorio = parse_relatorio(md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        1,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.offset_pdf(), None);
    assert_eq!(paginas.faixa(), None);
    assert_eq!(paginas.rotulo_contador(41, 100), "41 / 100");
}

#[test]
fn offset_do_cabecalho_exige_que_a_faixa_pdf_do_par_caiba_no_livro() {
    let md = r#"# Cap. 2 — Estilos

> 🟡 **Só relatório** · Páginas do PDF 11–20 · páginas 11–20 (PDF 71–80)

## Ideia central

Texto.
"#;
    let relatorio = parse_relatorio(md, None);
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        2,
        75,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.offset_pdf(), None, "PDF 71–80 não cabe em 75 folhas");
    assert_eq!(paginas.faixa(), None);

    let paginas_validas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        2,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas_validas.offset_pdf(), Some(60));
    assert_eq!(
        paginas_validas.faixa(),
        Some((71, 80)),
        "a faixa deve ser a faixa PDF do par, não a primeira faixa do texto"
    );
}

#[test]
fn folha_anterior_a_numeracao_impressa_mostra_pdf() {
    let md = r#"# Cap. 1 — Antes da numeração

## Ideia central

Texto (PDF 5) e (p. 1).
"#;
    let relatorio = parse_relatorio(md, Some(24));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        None,
        1,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas.faixa(), None);
    assert_eq!(paginas.offset_pdf(), Some(24));
    assert_eq!(paginas.rotulo_contador(5, 100), "PDF 5");
    assert_eq!(paginas.rotulo_contador(24, 100), "PDF 24");
    assert_eq!(paginas.rotulo_contador(25, 100), "p. 1");
    assert_eq!(paginas.pagina_pdf_de_impressa(1), 25);
}

#[test]
fn cabecalho_com_faixas_de_tamanhos_diferentes_usa_pdf_escrito_sem_derivar_offset() {
    let mapa_md = r#"# Mapa do livro — Contraditório

A página do PDF é a página impressa + 20.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Estilos | 17–36 | 🔴 | 02-estilos.md |
"#;
    let mapa = parse_mapa(mapa_md);
    let md = r#"# Cap. 2 — Estilos

> 🔴 **Essencial** · páginas 17–36 (PDF 41–59) · leitura essencial

## Ideia central

Texto (p. 20).
"#;
    let relatorio = parse_relatorio(md, Some(20));
    let paginas = PaginasDisponiveis::calcular(
        Some(&relatorio),
        Some(&mapa),
        2,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(
        paginas.offset_pdf(),
        Some(20),
        "par com tamanhos diferentes não pode derivar offset; vale o offset do mapa"
    );
    assert_eq!(
        paginas.faixa(),
        Some((41, 59)),
        "faixa PDF escrita no cabeçalho vence a faixa impressa convertida"
    );
    assert_eq!(
        paginas.paginas(),
        (40..=59).collect::<Vec<u32>>(),
        "só a faixa escrita e a p. 20 citada no texto; o cabeçalho não acrescenta as folhas 37–39"
    );

    let md_invalido = r#"# Cap. 2 — Estilos

> 🔴 **Essencial** · páginas 17–36 (PDF 91–109) · leitura essencial

## Ideia central

Texto (p. 20).
"#;
    let relatorio_invalido = parse_relatorio(md_invalido, Some(20));
    let paginas_invalidas = PaginasDisponiveis::calcular(
        Some(&relatorio_invalido),
        Some(&mapa),
        2,
        100,
        FormatoLivro::Pdf,
    );
    assert_eq!(paginas_invalidas.offset_pdf(), Some(20));
    assert_eq!(
        paginas_invalidas.faixa(),
        Some((37, 56)),
        "PDF escrito fora do livro é rejeitado e cai na reserva do mapa"
    );
}
