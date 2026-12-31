use std::path::PathBuf;

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::biblioteca::{ResumoLivro, StatusLivro};
use leitura_just_in_time::estado::EstadoLocal;
use leitura_just_in_time::modelos::{
    BlocoRelatorio, FormatoLivro, PerguntaFixacao, Prioridade, RelatorioCapitulo,
};
use leitura_just_in_time::parsers::mapa::{parse_mapa, separar_lista_numerada};
use leitura_just_in_time::parsers::relatorio::parse_relatorio;
use leitura_just_in_time::parsers::{sanitizar_markdown, sanitizar_markdown_com_negritos};
use leitura_just_in_time::ui::busca::{self, BuscaGlobal, GrupoBusca, ResultadoBusca};
use leitura_just_in_time::ui::leitura::ModoLeitura;
use leitura_just_in_time::ui::telas::biblioteca::TelaBiblioteca;
use leitura_just_in_time::ui::telas::estudio::TelaEstudio;
use leitura_just_in_time::ui::telas::fixacao::{EstadoPergunta, TelaFixacao};
use leitura_just_in_time::ui::telas::mapa::TelaMapa;

fn entrada(largura: f32, altura: f32, eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, altura))),
        time: Some(0.0),
        events: eventos,
        ..Default::default()
    }
}

fn coletar_textos(shape: &egui::Shape, textos: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(texto) => {
            let rect = Rect::from_min_size(texto.pos, texto.galley.size());
            textos.push((texto.galley.text().to_string(), rect));
        }
        egui::Shape::Vec(formas) => {
            for forma in formas {
                coletar_textos(forma, textos);
            }
        }
        _ => {}
    }
}

fn textos_da_saida(saida: &egui::FullOutput) -> Vec<(String, Rect)> {
    let mut textos = Vec::new();
    for clipped in &saida.shapes {
        coletar_textos(&clipped.shape, &mut textos);
    }
    textos
}

fn juntar(textos: &[(String, Rect)]) -> String {
    textos
        .iter()
        .map(|(texto, _)| texto.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn textos_logicos(textos: &[(String, Rect)]) -> Vec<(String, Rect)> {
    let mut saida: Vec<(String, Rect)> = Vec::new();
    for (texto, rect) in textos {
        let duplicado_enfase = saida.iter().rev().take(6).any(|(anterior, rect_anterior)| {
            anterior == texto
                && (rect_anterior.top() - rect.top()).abs() <= 1.5
                && (rect_anterior.left() - rect.left()).abs() <= 1.5
        });
        if !duplicado_enfase {
            saida.push((texto.clone(), *rect));
        }
    }
    saida
}

fn textos_e_cores_da_saida(
    saida: &egui::FullOutput,
    ctx: &egui::Context,
) -> (Vec<(String, Rect)>, Vec<[u8; 4]>) {
    let textos = textos_da_saida(saida);
    let mut cores = Vec::new();
    for primitiva in ctx.tessellate(saida.shapes.clone(), 1.0) {
        if let egui::epaint::Primitive::Mesh(malha) = primitiva.primitive {
            for vertice in &malha.vertices {
                cores.push(vertice.color.to_array());
            }
        }
    }
    (textos, cores)
}

fn aquecer_estudio_com_cores(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
) -> (Vec<(String, Rect)>, Vec<[u8; 4]>) {
    for tempo in [0.0, 0.016] {
        let saida = ctx.run(entrada(largura, altura, Vec::new()), |ctx| {
            tela.mostrar(ctx)
        });
        if tempo > 0.0 {
            return textos_e_cores_da_saida(&saida, ctx);
        }
    }
    unreachable!()
}

fn aquecer_estudio(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
) -> Vec<(String, Rect)> {
    for tempo in [0.0, 0.016] {
        let saida = ctx.run(entrada(largura, altura, Vec::new()), |ctx| {
            tela.mostrar(ctx)
        });
        if tempo > 0.0 {
            return textos_da_saida(&saida);
        }
    }
    unreachable!()
}

fn clicar_estudio(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
    pos: Pos2,
) {
    for (indice, pressed) in [true, false].into_iter().enumerate() {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, altura))),
                time: Some(0.1 + indice as f64 * 0.016),
                events: vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::default(),
                    },
                ],
                ..Default::default()
            },
            |ctx| tela.mostrar(ctx),
        );
    }
}

fn resumo_livro() -> ResumoLivro {
    ResumoLivro {
        slug: "livro-teste".to_string(),
        titulo: "Livro Teste".to_string(),
        autores: vec!["Autora Teste".to_string()],
        objetivo: "Objetivo de leitura de teste.".to_string(),
        formato: FormatoLivro::Pdf,
        status: StatusLivro::ComMapa,
        arquivo_origem: Some(PathBuf::from("livros/livro-teste.pdf")),
        arquivo_presente: true,
        progresso_pct: 40,
        total_ler_original: 1,
        total_so_relatorio: 1,
        total_referencia: 1,
        mapa: None,
    }
}

fn assert_sem_markdown_cru(textos: &[(String, Rect)], contexto: &str) {
    let unido = juntar(textos);
    for proibido in ["**", "__", "`", "](", "· ·"] {
        assert!(
            !unido.contains(proibido),
            "{contexto}: markdown cru {proibido:?} apareceu no texto desenhado: {unido}"
        );
    }
    assert!(
        unido.contains("snake_case"),
        "{contexto}: snake_case foi alterado: {unido}"
    );
    assert!(
        unido.contains("2 * 3"),
        "{contexto}: 2 * 3 foi alterado: {unido}"
    );
}

#[test]
fn nenhuma_tela_desenha_markdown_cru_e_preserva_snake_case_e_multiplicacao() {
    // Estúdio (relatório).
    let md = r#"# Cap. 1 — **Título** com `snake_case`
> 🔴 **Essencial** · páginas 10–12 (PDF 24–26) · leitura do original: ~45 min · relatório: ~10 min
> **Como usar:** Leia o **texto** com `snake_case` e 2 * 3.
## Ideia central
Texto com **negrito**, *itálico*, `código`, [link](https://exemplo.test) e snake_case em 2 * 3.
| Conceito | Descrição |
| --- | --- |
| **Alfa** | `snake_case` e **2 * 3** |
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let mut estudio = TelaEstudio::de_relatorio("Livro **Teste**", &relatorio);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer_estudio(&mut estudio, &ctx, 1440.0, 900.0);
    assert_sem_markdown_cru(&textos, "Estúdio");

    // Mapa.
    let mapa_md = r#"# Mapa do livro — **Livro** `snake_case`
## 1. Tese central
Tese com **forte**, *ênfase*, `código`, [link](https://exemplo.test), snake_case e 2 * 3.
## 3. Classificação dos capítulos
| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | **Capítulo** _um_ | 1–10 | 🔴 | 01.md |
## 5. Índice de conceitos
| Conceito | Cap. | Páginas |
|---|---|---|
| **Conceito** `snake_case` | 1 | 6 |
"#;
    let mut resumo = resumo_livro();
    resumo.titulo = "**Livro** com `snake_case`".to_string();
    resumo.objetivo = "**Objetivo** com _ênfase_ e 2 * 3.".to_string();
    resumo.mapa = Some(parse_mapa(mapa_md));
    let mut mapa = TelaMapa::de_resumo(&resumo);
    mapa.tese_central = format!("{} snake_case 2 * 3", mapa.tese_central);
    let ctx_mapa = egui::Context::default();
    ctx_mapa.set_pixels_per_point(1.0);
    let _ = ctx_mapa.run(entrada(1440.0, 900.0, Vec::new()), |ctx| mapa.mostrar(ctx));
    let saida_mapa = ctx_mapa.run(entrada(1440.0, 900.0, Vec::new()), |ctx| mapa.mostrar(ctx));
    assert_sem_markdown_cru(&textos_da_saida(&saida_mapa), "Mapa");

    // Biblioteca.
    let mut resumo_bib = resumo_livro();
    resumo_bib.titulo = "Livro **Teste** `snake_case`".to_string();
    resumo_bib.objetivo = "Objetivo **forte** com _ênfase_, snake_case e 2 * 3.".to_string();
    let mut biblioteca = TelaBiblioteca::de_resumos(vec![resumo_bib]);
    let ctx_bib = egui::Context::default();
    ctx_bib.set_pixels_per_point(1.0);
    let _ = ctx_bib.run(entrada(1440.0, 900.0, Vec::new()), |ctx| {
        biblioteca.mostrar(ctx)
    });
    let saida_bib = ctx_bib.run(entrada(1440.0, 900.0, Vec::new()), |ctx| {
        biblioteca.mostrar(ctx)
    });
    assert_sem_markdown_cru(&textos_da_saida(&saida_bib), "Biblioteca");

    // Fixação.
    let rel_fix = RelatorioCapitulo {
        titulo: "Cap. 1 — **Fixação**".to_string(),
        numero: Some(1),
        prioridade: Some(Prioridade::LerNoOriginal),
        offset_pdf: Some(14),
        blocos: Vec::new(),
        perguntas: vec![PerguntaFixacao {
            numero: 1,
            hash_enunciado: "hash".to_string(),
            enunciado: "Explique **forte** e `snake_case` com 2 * 3.".to_string(),
            citacao: None,
            pontos_gabarito: vec!["Ponto **forte** com _ênfase_, snake_case e 2 * 3.".to_string()],
        }],
    };
    let mut fixacao = TelaFixacao::de_relatorio(&rel_fix, &EstadoLocal::default());
    fixacao.perguntas[0].gabarito_revelado = true;
    fixacao.perguntas[0].estado = EstadoPergunta::Ativa;
    fixacao.perguntas[0].feedback =
        Some("Feedback **forte** com `snake_case` e 2 * 3.".to_string());
    let ctx_fix = egui::Context::default();
    ctx_fix.set_pixels_per_point(1.0);
    let _ = ctx_fix.run(entrada(1440.0, 900.0, Vec::new()), |ctx| {
        fixacao.mostrar(ctx)
    });
    let saida_fix = ctx_fix.run(entrada(1440.0, 900.0, Vec::new()), |ctx| {
        fixacao.mostrar(ctx)
    });
    assert_sem_markdown_cru(&textos_da_saida(&saida_fix), "Fixação");

    // Busca global.
    let ctx_busca = egui::Context::default();
    ctx_busca.set_pixels_per_point(1.0);
    let mut busca_global = BuscaGlobal {
        aberta: true,
        texto: "teste".to_string(),
        ultimo_campo: Some(Rect::from_min_size(
            Pos2::new(300.0, 12.0),
            egui::vec2(800.0, 28.0),
        )),
        ..Default::default()
    };
    busca_global.grupos = vec![GrupoBusca::novo(
        "Resultados",
        vec![
            ResultadoBusca::Capitulo {
                slug: "livro".to_string(),
                numero: 1,
                rotulo: "Cap. 1 — **Título** `snake_case` 2 * 3".to_string(),
            },
            ResultadoBusca::Conceito {
                slug: "livro".to_string(),
                livro_titulo: None,
                nome: "**Conceito** _forte_ snake_case 2 * 3".to_string(),
                pagina_pdf: Some(10),
                pagina_rotulo: "p. 10".to_string(),
            },
            ResultadoBusca::Trecho {
                slug: "livro".to_string(),
                capitulo: 1,
                pagina_pdf: 10,
                pagina_rotulo: "p. 10".to_string(),
                texto: "Trecho **forte** com `snake_case` e 2 * 3".to_string(),
                termo: "trecho".to_string(),
            },
        ],
    )];
    let _ = ctx_busca.run(entrada(1440.0, 900.0, Vec::new()), |ctx| {
        busca::mostrar_lista(
            ctx,
            &mut busca_global,
            Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0)),
        );
    });
    let saida_busca = ctx_busca.run(entrada(1440.0, 900.0, Vec::new()), |ctx| {
        busca::mostrar_lista(
            ctx,
            &mut busca_global,
            Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0)),
        );
    });
    assert_sem_markdown_cru(&textos_da_saida(&saida_busca), "Busca");
}

fn relatorio_tabela() -> RelatorioCapitulo {
    let md = r#"# Cap. 1 — Tabela de teste
> 🔴 **Essencial** · páginas 10–12 (PDF 24–26) · leitura do original: ~45 min · relatório: ~10 min
> **Como usar:** Leia o **relatório** e consulte as páginas.

## Ideia central

| **Critério** | Descrição | Páginas |
| --- | --- | --- |
| **Alfa** | Texto longo com **negrito** e `código` | p. 10 |
| **Beta** | Segunda célula com conteúdo suficiente para quebrar linha | p. 12 |
"#;
    parse_relatorio(md, Some(14))
}

#[test]
fn tabela_de_tres_colunas_fica_dentro_das_colunas_e_do_relatorio_em_varias_larguras() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    for largura in [960.0_f32, 1440.0, 1918.0] {
        for modo in [ModoLeitura::Texto, ModoLeitura::Hibrido] {
            let mut tela = TelaEstudio::de_relatorio("Livro tabela", &relatorio_tabela());
            tela.preferencias.modo = modo;
            let textos = aquecer_estudio(&mut tela, &ctx, largura, 900.0);
            let unido = juntar(&textos_logicos(&textos));
            let geo = tela.geometria();
            let relatorio = geo.relatorio.expect("relatório visível");
            let contexto = format!("{largura}px {modo:?}");

            for esperado in [
                "Critério",
                "Descrição",
                "Páginas",
                "Alfa",
                "Texto longo com negrito e código",
                "Beta",
                "Segunda célula com conteúdo suficiente para quebrar linha",
                "p. 10",
                "p. 12",
            ] {
                assert!(
                    unido.contains(esperado),
                    "{contexto}: texto ausente {esperado:?}: {unido}"
                );
            }

            let cabecalho_1 = textos
                .iter()
                .find(|(texto, _)| texto == "Critério")
                .expect("cabeçalho Critério")
                .1;
            let cabecalho_2 = textos
                .iter()
                .find(|(texto, _)| texto == "Descrição")
                .expect("cabeçalho Descrição")
                .1;
            let cabecalho_3 = textos
                .iter()
                .find(|(texto, _)| texto == "Páginas")
                .expect("cabeçalho Páginas")
                .1;
            assert!(
                cabecalho_1.left() < cabecalho_2.left() && cabecalho_2.left() < cabecalho_3.left(),
                "{contexto}: títulos fora de ordem"
            );

            for (texto, rect) in &textos {
                if [
                    "Critério",
                    "Descrição",
                    "Páginas",
                    "Alfa",
                    "Beta",
                    "p. 10",
                    "p. 12",
                ]
                .contains(&texto.as_str())
                {
                    assert!(
                        rect.left() >= relatorio.left() - 1.0
                            && rect.right() <= relatorio.right() + 1.0,
                        "{contexto}: {texto:?} vazou da coluna do relatório: {rect:?} vs {relatorio:?}"
                    );
                }
            }

            // As palavras da primeira célula ficam antes da segunda coluna;
            // as da segunda, antes da terceira; as citações, na terceira.
            let alfa = textos
                .iter()
                .find(|(texto, _)| texto == "Alfa")
                .expect("célula Alfa")
                .1;
            assert!(
                alfa.left() < cabecalho_2.left(),
                "{contexto}: Alfa invadiu descrição"
            );
            let texto_celula = textos
                .iter()
                .filter(|(texto, rect)| {
                    *texto == "Texto"
                        && rect.top() > cabecalho_1.bottom()
                        && rect.left() >= relatorio.left()
                })
                .map(|(_, rect)| *rect)
                .next()
                .expect("palavra Texto da descrição");
            assert!(
                texto_celula.left() >= cabecalho_2.left() - 2.0,
                "{contexto}: descrição começou antes da coluna 2"
            );
            let ultima_palavra = textos
                .iter()
                .find(|(texto, rect)| *texto == "código" && rect.top() > texto_celula.top() - 1.0)
                .map(|(_, rect)| *rect)
                .expect("palavra código");
            assert!(
                ultima_palavra.right() <= cabecalho_3.left() + 2.0,
                "{contexto}: descrição invadiu coluna de páginas: {ultima_palavra:?} vs {cabecalho_3:?}"
            );
            let pag10 = textos
                .iter()
                .find(|(texto, _)| texto == "p. 10")
                .expect("p. 10")
                .1;
            assert!(
                pag10.left() >= cabecalho_3.left() - 2.0,
                "{contexto}: citação saiu da coluna 3: {pag10:?} vs {cabecalho_3:?}"
            );
        }
    }
}

#[test]
fn tabela_em_coluna_estreita_vira_blocos_com_titulo_da_coluna() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::de_relatorio("Livro estreito", &relatorio_tabela());
    tela.preferencias.modo = ModoLeitura::Hibrido;
    let textos = aquecer_estudio(&mut tela, &ctx, 700.0, 900.0);
    let geo = tela.geometria();
    let relatorio = geo.relatorio.expect("relatório visível");
    let textos_relatorio: Vec<(String, Rect)> = textos
        .iter()
        .filter(|(_, rect)| {
            rect.center().x >= relatorio.left() && rect.center().x <= relatorio.right()
        })
        .cloned()
        .collect();
    let unido = juntar(&textos_logicos(&textos_relatorio));
    assert!(
        unido.contains("Alfa"),
        "primeira célula como título: {unido}"
    );
    assert!(
        unido.contains("Descrição: Texto longo com negrito e código")
            || (unido.contains("Descrição:") && unido.contains("Texto longo com negrito e código")),
        "coluna vira 'Título: valor': {unido}"
    );
    assert!(
        unido.contains("Páginas: p. 10") || unido.contains("Páginas:"),
        "coluna de páginas vira linha: {unido}"
    );
    let mut conferidos = 0usize;
    for (texto, rect) in &textos_relatorio {
        if texto.contains("Texto")
            || texto.contains("Descrição:")
            || texto.contains("Páginas:")
            || texto == "Alfa"
            || texto == "Beta"
        {
            conferidos += 1;
            assert!(
                rect.left() >= relatorio.left() - 1.0 && rect.right() <= relatorio.right() + 1.0,
                "bloco vazou do relatório: {texto:?} em {rect:?}"
            );
        }
    }
    assert!(
        conferidos > 0,
        "nenhum bloco da tabela desenhado no relatório"
    );
}

#[test]
fn cabecalho_do_relatorio_sem_aspas_sem_classe_repetida_e_com_chips() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio_tabela());
    tela.total_paginas = 100;
    let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let unido = juntar(&textos);
    assert!(unido.contains("Leitura do original: ~45 min"), "{unido}");
    assert!(unido.contains("Relatório: ~10 min"), "{unido}");
    assert!(
        !unido.contains('·'),
        "cabeçalho não deve usar separador ·: {unido}"
    );
    assert!(
        !unido.contains("Essencial"),
        "classe não pode ser repetida no cabeçalho: {unido}"
    );
    let cabecalho_texto = tela
        .secoes
        .first()
        .and_then(|secao| secao.itens.first())
        .map(|item| item.texto.as_str())
        .unwrap_or("");
    assert!(
        !cabecalho_texto.contains("páginas") && !cabecalho_texto.contains("PDF"),
        "linha de páginas deve virar só chip: {cabecalho_texto}"
    );
    assert!(
        !unido.contains('“') && !unido.contains('”'),
        "cabeçalho não é citação com aspas: {unido}"
    );
    assert!(
        unido.contains("Como usar"),
        "parágrafo Como usar ausente: {unido}"
    );
    assert!(
        unido.contains("Leia o relatório e consulte as páginas."),
        "{unido}"
    );

    let geo = tela.geometria();
    let indice = tela
        .citacoes
        .iter()
        .position(|c| c.pagina_impressa_inicio == Some(10))
        .expect("citação do cabeçalho");
    assert!(
        geo.chips[indice].is_positive(),
        "chip do cabeçalho clicável"
    );
    clicar_estudio(&mut tela, &ctx, 1440.0, 900.0, geo.chips[indice].center());
    assert_eq!(tela.pagina_atual, 24, "p. 10 + offset 14 = PDF 24");
}

#[test]
fn citacao_dentro_de_celula_clica_e_navega_para_pagina() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Cap. 1 — Citação na tabela
## Ideia central
| Conceito | Páginas |
| --- | --- |
| Alfa | p. 10 |
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    tela.total_paginas = 100;
    let _ = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let geo = tela.geometria();
    let indice = tela
        .citacoes
        .iter()
        .position(|c| c.pagina_impressa_inicio == Some(10))
        .expect("citação p. 10 da célula");
    assert!(geo.chips[indice].is_positive(), "chip da célula desenhado");
    clicar_estudio(&mut tela, &ctx, 1440.0, 900.0, geo.chips[indice].center());
    assert_eq!(tela.pagina_atual, 24);
    assert_eq!(tela.citacao_ativa, Some(indice));
}

fn executar_mapa_em(
    tela: &mut TelaMapa,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
) -> Vec<(String, Rect)> {
    let _ = ctx.run(entrada(largura, altura, Vec::new()), |ctx| {
        tela.mostrar(ctx)
    });
    let saida = ctx.run(entrada(largura, altura, Vec::new()), |ctx| {
        tela.mostrar(ctx)
    });
    textos_da_saida(&saida)
}

#[test]
fn mapa_responsivo_sem_sobreposicao_e_tese_dentro_da_coluna() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    for (largura, altura) in [(960.0_f32, 640.0_f32), (1100.0, 700.0), (1440.0, 900.0)] {
        let mut tela = TelaMapa::da_fixture();
        let textos = executar_mapa_em(&mut tela, &ctx, largura, altura);
        let geo = tela.geometria();
        let contexto = format!("{largura}x{altura}");

        let linhas_titulo: Vec<(&str, Rect)> = textos
            .iter()
            .filter(|(texto, rect)| {
                rect.center().x >= geo.conteudo.left()
                    && rect.top() >= geo.conteudo.top()
                    && rect.bottom() <= geo.cabecalho_tabela.top()
                    && (texto.contains("Fundamentals")
                        || texto.contains("Software")
                        || texto.contains("Architecture")
                        || texto.contains("2ª ed."))
            })
            .map(|(texto, rect)| (texto.as_str(), *rect))
            .collect();
        assert!(
            !linhas_titulo.is_empty(),
            "{contexto}: título não desenhado"
        );
        let titulo_junto = linhas_titulo
            .iter()
            .map(|(texto, _)| *texto)
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            titulo_junto.contains("Fundamentals")
                && titulo_junto.contains("Software")
                && titulo_junto.contains("Architecture"),
            "{contexto}: título incompleto: {titulo_junto}"
        );
        for (texto, rect) in &linhas_titulo {
            assert!(
                rect.left() >= geo.conteudo.left() - 1.0
                    && rect.right() <= geo.botao_abrir.left() - 1.0,
                "{contexto}: título invadiu/clipou no botão: {texto:?} {rect:?} vs botão {:?}",
                geo.botao_abrir
            );
        }

        let palavras_tese = [
            "Arquitetura",
            "estrutura",
            "características",
            "decisões",
            "princípios",
            "combinação",
            "escolha",
            "trade-offs",
            "qualidades",
            "estruturais",
            "mensuráveis",
        ];
        let mut linhas_tese = 0usize;
        for (texto, rect) in &textos {
            if rect.top() >= geo.conteudo.top() + 70.0
                && rect.bottom() <= geo.cabecalho_tabela.top()
                && palavras_tese.iter().any(|palavra| texto.contains(palavra))
            {
                linhas_tese += 1;
                assert!(
                    rect.left() >= geo.conteudo.left() - 1.0
                        && rect.right() <= geo.conteudo.right() + 1.0,
                    "{contexto}: linha da tese vazou da coluna: {texto:?} {rect:?} vs {:?}",
                    geo.conteudo
                );
            }
        }
        assert!(linhas_tese > 0, "{contexto}: tese não desenhada");

        // Nenhum par de textos dentro da área de conteúdo pode se sobrepor.
        let mut na_conteudo: Vec<(&str, Rect)> = textos
            .iter()
            .filter(|(_, rect)| {
                rect.center().x >= geo.conteudo.left()
                    && rect.center().x <= geo.conteudo.right()
                    && rect.center().y >= geo.conteudo.top()
                    && rect.center().y <= geo.tabela_viewport.bottom()
                    && rect.width() > 1.0
                    && rect.height() > 1.0
            })
            .map(|(texto, rect)| (texto.as_str(), *rect))
            .collect();
        na_conteudo.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        for (i, (texto_a, rect_a)) in na_conteudo.iter().enumerate() {
            for (texto_b, rect_b) in na_conteudo.iter().skip(i + 1) {
                let intersecao = rect_a.intersect(*rect_b);
                assert!(
                    intersecao.width() <= 1.0 || intersecao.height() <= 1.0,
                    "{contexto}: textos sobrepostos {texto_a:?} {rect_a:?} x {texto_b:?} {rect_b:?}"
                );
            }
        }
    }
}

#[test]
fn mapa_compacto_mostra_ponto_sem_nome_e_esconde_paginas_abaixo_do_limite() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaMapa::da_fixture();
    let textos = executar_mapa_em(&mut tela, &ctx, 960.0, 640.0);
    let unido = juntar(&textos);
    assert!(
        !unido.contains("Páginas"),
        "coluna Páginas deveria ser escondida em largura compacta: {unido}"
    );
    assert!(
        !unido.contains("Ler no original") || unido.matches("Ler no original").count() <= 1,
        "prioridade na tabela compacta deve ser só ponto: {unido}"
    );

    let mut tela_larga = TelaMapa::da_fixture();
    let textos_largos = executar_mapa_em(&mut tela_larga, &ctx, 1440.0, 900.0);
    let unido_largo = juntar(&textos_largos);
    assert!(unido_largo.contains("Páginas"));
    assert!(unido_largo.contains("Ler no original"));
    assert!(unido_largo.contains("pp. 47–64"));
}

#[test]
fn tabela_com_cabecalho_vazio_e_emojis_vetoriais_funciona_sem_glifos_crus() {
    let md = r#"# Cap. 1 — Emojis
| | A | B |
| --- | --- | --- |
| **Linha** | ✅ ok | ❌ não |

Texto com 🔴 ponto, 🟡 atenção e ⚪ neutro.
"#;
    let relatorio = parse_relatorio(md, None);
    let mut tela = TelaEstudio::de_relatorio("Livro Teste", &relatorio);
    tela.total_paginas = 100;
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let unido = juntar(&textos);
    for esperado in ["A", "B", "Linha", "ok", "não", "ponto", "atenção", "neutro"] {
        assert!(
            unido.contains(esperado),
            "texto ausente {esperado:?}: {unido}"
        );
    }
    for emoji in ['🔴', '🟡', '⚪', '✅', '❌'] {
        assert!(
            !unido.contains(emoji),
            "emoji {emoji} não deveria ser desenhado como texto: {unido}"
        );
    }
    for proibido in ["**", "__", "`"] {
        assert!(
            !unido.contains(proibido),
            "markdown cru {proibido:?}: {unido}"
        );
    }
}

#[test]
fn relatorio_real_renderiza_sem_markdown_cru_nem_glifos_de_emoji() {
    let md = include_str!(
        "../relatorios/fundamentals-of-software-architecture/02-architectural-thinking.md"
    );
    let relatorio = parse_relatorio(md, Some(24));
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    for modo in [ModoLeitura::Texto, ModoLeitura::Hibrido] {
        for (largura, altura) in [(960.0, 640.0), (1440.0, 900.0)] {
            let mut tela = TelaEstudio::de_relatorio("Fundamentals", &relatorio);
            tela.preferencias.modo = modo;
            tela.total_paginas = 100;
            let textos = aquecer_estudio(&mut tela, &ctx, largura, altura);
            let unido = juntar(&textos);
            for proibido in ["**", "__", "`", "](", "·"] {
                assert!(
                    !unido.contains(proibido),
                    "{modo:?} {largura}: markdown cru {proibido:?}: {unido}"
                );
            }
            for emoji in ['🔴', '🟡', '⚪', '✅', '❌'] {
                assert!(
                    !unido.contains(emoji),
                    "{modo:?} {largura}: emoji {emoji} desenhado como glifo"
                );
            }
        }
    }
}

#[test]
fn tabelas_dos_relatorios_preservam_parenteses_e_texto_das_celulas() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let relatorios = [
        (
            include_str!("../relatorios/fundamentals-of-software-architecture/01-introduction.md"),
            vec![
                "Características arquiteturais (\"-ilities\")",
                "Raramente a escolha é entre A e B. Ela é quanto de A e quanto de B. (Lei nova na 2ª edição.)",
            ],
        ),
        (
            include_str!("../relatorios/fundamentals-of-software-architecture/02-architectural-thinking.md"),
            vec![
                "Evitar, inclusive hábitos de baixo valor (ex.: fofoca de fórum)",
                "Difícil de desfazer (\"the stuff that's hard to change\", de Fowler)",
            ],
        ),
    ];
    let compactar = |texto: &str| -> String {
        texto
            .replace("**", "")
            .chars()
            .filter(|c| {
                !c.is_whitespace() && !matches!(c, '✅' | '❌' | '🔴' | '🟡' | '⚪' | '\u{FE0F}')
            })
            .collect()
    };
    for (indice, (md, esperados)) in relatorios.into_iter().enumerate() {
        let mut relatorio = parse_relatorio(md, Some(24));
        let mut celulas_esperadas = Vec::new();
        for bloco in &relatorio.blocos {
            if let BlocoRelatorio::Tabela {
                cabecalho, linhas, ..
            } = bloco
            {
                celulas_esperadas.extend(cabecalho.iter().cloned());
                for linha in linhas {
                    celulas_esperadas.extend(linha.iter().cloned());
                }
            }
        }
        relatorio
            .blocos
            .retain(|bloco| matches!(bloco, BlocoRelatorio::Tabela { .. }));
        let mut tela = TelaEstudio::de_relatorio(format!("Livro {indice}"), &relatorio);
        tela.preferencias.modo = ModoLeitura::Texto;
        let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 4000.0);
        let logico = juntar(&textos_logicos(&textos));
        for esperado in esperados {
            assert!(
                logico.contains(esperado),
                "relatório {indice}: texto da célula ausente {esperado:?}: {logico}"
            );
        }
        let compacto = compactar(&logico);
        for celula in celulas_esperadas {
            let esperada = compactar(&celula);
            if esperada.is_empty() {
                continue;
            }
            assert!(
                compacto.contains(&esperada),
                "relatório {indice}: célula {celula:?} não foi desenhada como no original"
            );
        }
    }
}

#[test]
fn citacao_no_meio_da_celula_fica_na_posicao_do_texto() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Cap. 1 — Citação no meio
## Ideia central
| Conceito | Páginas |
| --- | --- |
| Alfa | (veja a p. 341). |
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    tela.total_paginas = 400;
    let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let logico = juntar(&textos_logicos(&textos));
    assert!(
        logico.contains("(veja a"),
        "parêntese de abertura preservado: {logico}"
    );
    let veja = textos
        .iter()
        .find(|(texto, _)| texto.contains("veja"))
        .expect("token veja")
        .1;
    let fechamento = textos
        .iter()
        .find(|(texto, _)| texto == ").")
        .expect("pontuação depois da citação")
        .1;
    let geo = tela.geometria();
    let indice = tela
        .citacoes
        .iter()
        .position(|c| c.pagina_impressa_inicio == Some(341))
        .expect("citação p. 341");
    let chip = geo.chips[indice];
    assert!(chip.is_positive(), "chip p. 341 desenhado");
    assert!(
        veja.right() <= chip.left() + 0.5,
        "texto antes da citação: veja={veja:?} chip={chip:?}"
    );
    assert!(
        chip.right() <= fechamento.left() + 1.0,
        "pontuação depois da citação: chip={chip:?} fechamento={fechamento:?}"
    );
    clicar_estudio(&mut tela, &ctx, 1440.0, 900.0, chip.center());
    assert_eq!(tela.pagina_atual, 355, "p. 341 + offset 14 = PDF 355");
}

#[test]
fn enfase_de_tabela_so_no_trecho_em_negrito_com_um_pixel_fisico() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Cap. 1 — Ênfase na tabela
## Ideia central
| Pergunta | Exemplo |
| --- | --- |
| **1ª:** tudo é trade-off | Ok |
| Você acha uma **boa ideia?** | Ok |
| Você acha uma boa ideia? | Ok |
"#;
    let relatorio = parse_relatorio(md, None);
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let contar = |alvo: &str| textos.iter().filter(|(texto, _)| texto == alvo).count();
    assert_eq!(contar("tudo"), 1, "'tudo' não é negrito: {textos:?}");
    assert_eq!(contar("é"), 1, "'é' não é negrito");
    assert_eq!(contar("trade-off"), 1, "'trade-off' não é negrito");
    assert_eq!(contar("Você"), 2, "'Você' não é negrito nas duas linhas");
    assert_eq!(
        contar("boa"),
        3,
        "'boa' é negrito só no trecho markdown (2 passadas) e normal no resto"
    );
    assert_eq!(
        contar("ideia?"),
        3,
        "'ideia?' é negrito só no trecho markdown (2 passadas) e normal no resto"
    );
    let mut primeira = textos
        .iter()
        .filter(|(texto, _)| texto == "1ª:")
        .map(|(_, rect)| *rect)
        .collect::<Vec<_>>();
    primeira.sort_by(|a, b| a.left().total_cmp(&b.left()));
    assert_eq!(primeira.len(), 2, "'1ª:' desenhado em duas passadas");
    let deslocamento = primeira[1].left() - primeira[0].left();
    assert!(
        (deslocamento - 1.0).abs() < 0.01,
        "segunda passada deslocada 1 px físico: {deslocamento}"
    );
    for rect in &primeira {
        let px = rect.left();
        assert!(
            (px - px.round()).abs() < 0.01,
            "ênfase alinhada à grade de pixels: left={px}"
        );
    }
}

#[test]
fn tabela_respeita_palavra_mais_longa_e_vira_blocos_se_nao_couber() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Cap. 1 — Tabela larga
## Ideia central
| Dimensão | Responde | Exemplo |
| --- | --- | --- |
| **Estilo arquitetural** | Qual o ponto de partida estrutural mais fácil para os dois itens acima | Monolito modular, event-driven, microsserviços |
"#;
    let relatorio = parse_relatorio(md, None);
    for modo in [ModoLeitura::Hibrido, ModoLeitura::Texto] {
        let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio);
        tela.preferencias.modo = modo;
        let textos = aquecer_estudio(&mut tela, &ctx, 960.0, 900.0);
        let unido = juntar(&textos_logicos(&textos));
        assert!(
            unido.contains("microsserviços"),
            "{modo:?}: palavra não pode ser partida: {unido}"
        );
        assert!(
            !unido.contains("microsserviço s"),
            "{modo:?}: palavra partida no meio: {unido}"
        );
    }
    let md_largo = r#"# Cap. 1 — Tabela larga
## Ideia central
| Dimensão | Responde | Exemplo |
| --- | --- | --- |
| **Estilo arquitetural** | Qual o ponto de partida estrutural mais fácil para os dois itens acima | Monolito modular, event-driven, microsserviços |
| Outro | Texto | PalavraInquebrantavelMuitoLongaSemEspacosParaForcarBlocos |
"#;
    let relatorio_largo = parse_relatorio(md_largo, None);
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio_largo);
    tela.preferencias.modo = ModoLeitura::Hibrido;
    let textos = aquecer_estudio(&mut tela, &ctx, 960.0, 900.0);
    let unido = juntar(&textos_logicos(&textos));
    assert!(
        unido.contains("Responde:") && unido.contains("Exemplo:"),
        "quando as larguras mínimas não cabem, tabela vira blocos: {unido}"
    );
}

#[test]
fn aviso_emoji_vetorial_em_ambar_sem_seletor_de_variacao() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Cap. 1 — Aviso
## Ideia central
Aviso ⚠️ atenção agora.
| Alerta | Descrição |
| --- | --- |
| ⚠️ | Cuidado ⚠️ aqui |
"#;
    let relatorio = parse_relatorio(md, None);
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    let (textos, cores) = aquecer_estudio_com_cores(&mut tela, &ctx, 1440.0, 900.0);
    let unido = juntar(&textos);
    assert!(unido.contains("atenção"), "texto do aviso: {unido}");
    assert!(unido.contains("Cuidado"), "texto da célula: {unido}");
    assert!(
        !unido.contains('\u{FE0F}'),
        "seletor de variação não pode ser desenhado: {unido}"
    );
    assert!(
        !unido.contains('⚠'),
        "aviso deve ser vetor, não glifo: {unido}"
    );
    let tem_ambar = cores
        .iter()
        .any(|[r, g, b, _]| *r >= 180 && (90..=170).contains(g) && *b <= 60);
    assert!(
        tem_ambar,
        "aviso deveria ser desenhado em vetor âmbar: {cores:?}"
    );
}

#[test]
fn cabecalho_separa_itens_e_primeiro_chip_por_16px() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio_tabela());
    tela.total_paginas = 100;
    let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let mut mins = textos
        .iter()
        .filter(|(texto, _)| texto == "min")
        .map(|(_, rect)| *rect)
        .collect::<Vec<_>>();
    mins.sort_by(|a, b| a.left().total_cmp(&b.left()));
    assert!(mins.len() >= 2, "itens do cabeçalho desenhados: {textos:?}");
    let entre_itens = mins[1].left() - mins[0].right();
    assert!(
        entre_itens >= 15.5,
        "16 px entre os itens do cabeçalho, achou {entre_itens}: {:?} {:?}",
        mins[0],
        mins[1]
    );
    let geo = tela.geometria();
    let chip = geo
        .chips
        .iter()
        .copied()
        .filter(|rect| rect.is_positive() && (rect.center().y - mins[1].center().y).abs() <= 14.0)
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("primeiro chip do cabeçalho");
    let entre_item_chip = chip.left() - mins[1].right();
    assert!(
        entre_item_chip >= 15.5,
        "16 px entre o último item e o primeiro chip, achou {entre_item_chip}: min={:?} chip={chip:?}",
        mins[1]
    );
}

#[test]
fn listas_com_subitens_e_numeradas_tem_recuo_marcador_e_citacao_clicavel() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Cap. 1 — Listas
## Ideia central
1. Primeiro item com características.
    - Subitem com detalhe e citação p. 12
    - Outro subitem
2. Segundo item final.
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let mut tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    tela.total_paginas = 400;
    let textos = aquecer_estudio(&mut tela, &ctx, 1440.0, 900.0);
    let logico = juntar(&textos_logicos(&textos));
    assert!(
        !logico.contains("- Subitem") && !logico.contains("características. - "),
        "sublista não pode sair colada com hífen cru: {logico}"
    );
    let rect_de = |alvo: &str| {
        textos
            .iter()
            .find(|(texto, _)| texto == alvo)
            .unwrap_or_else(|| panic!("token {alvo:?} ausente: {textos:?}"))
            .1
    };
    let um = rect_de("1.");
    let dois = rect_de("2.");
    let primeiro = rect_de("Primeiro");
    let segundo = rect_de("Segundo");
    let subitem = rect_de("Subitem");
    let outro = rect_de("Outro");
    assert!(
        um.right() <= primeiro.left() + 0.5,
        "número antes do texto: {um:?} {primeiro:?}"
    );
    assert!(
        dois.right() <= segundo.left() + 0.5,
        "número alinhado: {dois:?} {segundo:?}"
    );
    assert!(
        (primeiro.left() - segundo.left()).abs() < 0.5,
        "texto dos itens numerados alinhado: {primeiro:?} {segundo:?}"
    );
    assert!(
        subitem.left() >= primeiro.left() + 15.5,
        "subitem recuado 16 px: primeiro={primeiro:?} subitem={subitem:?}"
    );
    assert!(
        subitem.top() > primeiro.top() && outro.top() > subitem.top(),
        "cada subitem em linha própria: {logico}"
    );
    assert!(
        (subitem.left() - outro.left()).abs() < 0.5,
        "subitens alinhados: {subitem:?} {outro:?}"
    );
    let geo = tela.geometria();
    let indice = tela
        .citacoes
        .iter()
        .position(|c| c.pagina_impressa_inicio == Some(12))
        .expect("citação p. 12 do subitem");
    let chip = geo.chips[indice];
    assert!(chip.is_positive(), "chip do subitem desenhado");
    assert!(
        chip.top() >= subitem.top() - 4.0,
        "chip na linha do subitem: chip={chip:?} subitem={subitem:?}"
    );
    clicar_estudio(&mut tela, &ctx, 1440.0, 900.0, chip.center());
    assert_eq!(tela.pagina_atual, 26, "p. 12 + offset 14 = PDF 26");
}

#[test]
fn rascunho_volta_quando_o_enunciado_tem_marcacao_literal() {
    let md = "# Cap. 1 — Ponteiros\n\n## Perguntas de fixação\n\n1. O que `*ptr*` devolve?\n";
    let relatorio = parse_relatorio(md, None);
    assert!(relatorio.perguntas[0].enunciado.contains("*ptr*"));
    let mut tela = TelaFixacao::de_relatorio(&relatorio, &EstadoLocal::default());
    tela.perguntas[0].resposta = "O valor apontado".to_string();
    tela.guardar_rascunhos();

    let reaberta = TelaFixacao::de_relatorio(&relatorio, &tela.estado_local);
    assert_eq!(reaberta.perguntas[0].resposta, "O valor apontado");
}

#[test]
fn negrito_depois_de_emoji_com_seletor_cobre_so_o_trecho() {
    let (texto, negritos) = sanitizar_markdown_com_negritos("\u{26A0}\u{FE0F} **forte** e fraco");
    let trechos: Vec<&str> = negritos.iter().map(|&(a, b)| &texto[a..b]).collect();
    assert_eq!(trechos, ["forte"]);
}

#[test]
fn citacao_curta_nao_corta_a_citacao_longa_de_mesmo_comeco() {
    let relatorio = parse_relatorio(
        "# Cap. 1 — Teste\n\n## Seção\n\n- Compare p. 35\n- Depois veja p. 3 e p. 30\n",
        Some(0),
    );
    let tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    let itens: Vec<_> = tela.secoes.iter().flat_map(|secao| &secao.itens).collect();
    assert_eq!(itens[0].texto, "Compare");
    assert_eq!(itens[1].texto, "Depois veja e");
    assert_eq!(itens[0].citacoes.len(), 1);
    assert_eq!(itens[1].citacoes.len(), 2);
    assert!(itens[1].posicoes_citacoes.iter().all(|p| *p != usize::MAX));

    let relatorio = parse_relatorio(
        "# Cap. 1 — Teste\n\n## Seção\n\nCompare p. 30 com p. 3 no texto\n",
        Some(0),
    );
    let tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    let item = &tela.secoes[0].itens[0];
    assert_eq!(item.texto, "Compare com no texto");
    assert!(item.posicoes_citacoes.iter().all(|p| *p != usize::MAX));
}

#[test]
fn bloco_de_codigo_mantem_o_que_parece_marcacao() {
    let relatorio = parse_relatorio(
        "# Cap. 1 — Teste\n\n## Seção\n\n```\n# instalar\nrode *tudo*\n```\n",
        None,
    );
    let tela = TelaEstudio::de_relatorio("Livro", &relatorio);
    assert_eq!(tela.secoes[0].itens[0].texto, "# instalar rode *tudo*");
}

#[test]
fn tese_so_quebra_em_lista_de_verdade() {
    assert_eq!(
        separar_lista_numerada("O livro tem capítulos até o 12. O resto é apêndice."),
        "O livro tem capítulos até o 12. O resto é apêndice."
    );
    assert_eq!(
        separar_lista_numerada("Três ideias: 1. uma 2. duas 3. três"),
        "Três ideias:\n1. uma\n2. duas\n3. três"
    );
    assert_eq!(sanitizar_markdown("-"), "-");
}
