use std::fs;
use std::path::PathBuf;

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::biblioteca::{ResumoLivro, StatusLivro};
use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::{FormatoLivro, MapaLivro};
use leitura_just_in_time::parsers::mapa::parse_mapa;
use leitura_just_in_time::ui::tema;
use leitura_just_in_time::ui::telas::mapa::{self, AcaoMapa, TelaMapa};

fn rgb(cor: Color32) -> (u8, u8, u8) {
    let [r, g, b, _] = cor.to_array();
    (r, g, b)
}

fn tela_input() -> Rect {
    Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0))
}

fn coletar_shape(shape: &egui::Shape, textos: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(texto) => textos.push(texto.galley.text().to_string()),
        egui::Shape::Vec(formas) => {
            for forma in formas {
                coletar_shape(forma, textos);
            }
        }
        _ => {}
    }
}

fn executar(tela: &mut TelaMapa, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(tela_input()),
        time: Some(0.0),
        events: eventos,
        ..Default::default()
    };
    let saida = ctx.run(entrada, |ctx| tela.mostrar(ctx));
    let mut textos = Vec::new();
    for clipped in &saida.shapes {
        coletar_shape(&clipped.shape, &mut textos);
    }
    textos
}

fn aquecer(tela: &mut TelaMapa, ctx: &egui::Context) -> Vec<String> {
    let _ = executar(tela, ctx, Vec::new());
    executar(tela, ctx, Vec::new())
}

fn clicar(tela: &mut TelaMapa, ctx: &egui::Context, pos: Pos2) {
    for pressed in [true, false] {
        let _ = executar(
            tela,
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                },
            ],
        );
    }
}

fn tecla(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn resumo_com_mapa(
    slug: &str,
    titulo: &str,
    autores: &[&str],
    mapa: Option<MapaLivro>,
) -> ResumoLivro {
    let com_mapa = mapa.is_some();
    ResumoLivro {
        slug: slug.to_string(),
        titulo: titulo.to_string(),
        autores: autores.iter().map(|autor| autor.to_string()).collect(),
        objetivo: "Objetivo de leitura de teste.".to_string(),
        formato: FormatoLivro::Pdf,
        status: if com_mapa {
            StatusLivro::ComMapa
        } else {
            StatusLivro::SemMapa
        },
        arquivo_origem: Some(PathBuf::from(format!("livros/{slug}.pdf"))),
        arquivo_presente: true,
        progresso_pct: 40,
        total_ler_original: 1,
        total_so_relatorio: 1,
        total_referencia: 1,
        mapa,
    }
}

fn mapa_de_teste(offset_pdf: Option<i32>) -> MapaLivro {
    let md = r#"# Mapa do livro — Arquitetura Limpa

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 24.

## 1. Tese central

Arquitetura é decisão.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Fundamentos | 1–13 | 🔴 | 01-fundamentos.md |
| 2 | Estilos | 17–36 | 🟡 | — |
| 3 | Referência | 37–54 | ⚪ | — |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Leis da arquitetura | 1, 3 | 6–8, 487–496 |
| Fitness Functions | 1 | 91 |
"#;
    let mut mapa = parse_mapa(md);
    mapa.offset_pdf = offset_pdf;
    if let Some(offset) = offset_pdf {
        for capitulo in &mut mapa.capitulos {
            // Recalcula as citações dos conceitos conforme o offset pedido.
            let _ = capitulo;
        }
        for conceito in &mut mapa.conceitos {
            for citacao in &mut conceito.citacoes {
                citacao.pagina_pdf_inicio =
                    citacao.pagina_impressa_inicio.map(|pagina| {
                        (pagina as i64 + offset as i64).max(1) as u32
                    });
                citacao.pagina_pdf_fim = citacao.pagina_impressa_fim.map(|pagina| {
                    (pagina as i64 + offset as i64).max(1) as u32
                });
            }
        }
    } else {
        for conceito in &mut mapa.conceitos {
            for citacao in &mut conceito.citacoes {
                citacao.pagina_pdf_inicio = None;
                citacao.pagina_pdf_fim = None;
            }
        }
    }
    mapa
}

#[test]
fn tokens_e_medidas_da_ficha_02_mapa_livro() {
    assert_eq!(rgb(tema::FUNDO_CHROME), (0xF4, 0xF1, 0xEA));
    assert_eq!(rgb(tema::FUNDO_PRINCIPAL), (0xFA, 0xF8, 0xF5));
    assert_eq!(rgb(tema::FUNDO_FOLHA), (0xFF, 0xFF, 0xFF));
    assert_eq!(rgb(tema::FUNDO_VIEWPORT_PDF), (0xEC, 0xE8, 0xDF));
    assert_eq!(rgb(tema::DIVISORIA), (0xE2, 0xDD, 0xD3));
    assert_eq!(rgb(tema::ACENTO_PRIMARIO), (0xB8, 0x4A, 0x27));
    assert_eq!(rgb(tema::ACENTO_FUNDO_SUAVE), (0xF7, 0xEA, 0xE5));
    assert_eq!(rgb(tema::ACENTO_TEXTO_ATIVO), (0x8C, 0x32, 0x15));
    assert_eq!(rgb(tema::TEXTO_PRIMARIO), (0x1C, 0x19, 0x17));
    assert_eq!(rgb(tema::TEXTO_SECUNDARIO), (0x57, 0x53, 0x4E));
    assert_eq!(rgb(tema::PRIORIDADE_ORIGINAL), (0xC2, 0x41, 0x0C));
    assert_eq!(rgb(tema::PRIORIDADE_RELATORIO), (0xB4, 0x53, 0x09));
    assert_eq!(rgb(tema::PRIORIDADE_REFERENCIA), (0xA8, 0xA2, 0x9E));

    assert_eq!(tema::ALTURA_CHROME, 40.0);
    assert_eq!(tema::LARGURA_SIDEBAR_PRINCIPAL, 232.0);
    assert_eq!(tema::ALTURA_BOTAO_PRIMARIO, 32.0);
    assert_eq!(tema::DIAMETRO_PONTO_PRIORIDADE, 8.0);

    assert_eq!(mapa::PADDING_CONTEUDO_X, 32.0);
    assert_eq!(mapa::PADDING_CONTEUDO_Y, 24.0);
    assert_eq!(mapa::ALTURA_LINHA_TABELA, 48.0);
    assert_eq!(mapa::ALTURA_ITEM_CONCEITO, 42.0);
    assert_eq!(mapa::ALTURA_BUSCA_CONCEITO, 32.0);
    assert_eq!(mapa::LARGURA_BUSCA_SUPERIOR, 288.0);

    let geo = mapa::geometria_1440();
    assert_eq!(geo.chrome.width(), 1440.0);
    assert_eq!(geo.chrome.height(), 40.0);
    assert_eq!(geo.sidebar.width(), 232.0);
    assert_eq!(geo.sidebar.top(), 40.0);
    assert_eq!(geo.painel_conceitos.left(), 1053.0);
    assert_eq!(geo.painel_conceitos.width(), 387.0);
    assert_eq!(geo.conteudo.left(), 264.0);
    assert_eq!(geo.conteudo.right(), 1021.0);
    assert_eq!(geo.cabecalho_tabela.top(), 270.0);
    assert_eq!(geo.cabecalho_tabela.bottom(), 302.0);
    assert_eq!(geo.linhas.len(), 8);
    assert_eq!(geo.linhas[0].top(), 303.0);
    assert_eq!(geo.linhas[0].height(), mapa::ALTURA_LINHA_TABELA);
    assert_eq!(geo.linhas[3].top(), 450.0);
    assert_eq!(geo.linhas[4].top() - geo.linhas[3].bottom(), 1.0);
    assert_eq!(geo.busca_conceito.left(), 1078.0);
    assert_eq!(geo.busca_conceito.top(), 96.0);
    assert_eq!(geo.busca_conceito.height(), mapa::ALTURA_BUSCA_CONCEITO);
    assert_eq!(geo.busca_conceito.right(), 1416.0);
    assert_eq!(geo.conceitos.len(), 7);
    assert_eq!(geo.conceitos[0].top(), 144.0);
    assert_eq!(geo.conceitos[0].height(), mapa::ALTURA_ITEM_CONCEITO);
    assert_eq!(geo.conceitos[1].top() - geo.conceitos[0].bottom(), 1.0);
}

#[test]
fn cabecalho_exibe_livro_tese_offset_prioridades_e_abrir_leitor() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaMapa::da_fixture();
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");

    assert!(unido.contains("Fundamentals of Software Architecture (2ª ed.)"));
    assert!(unido.contains("Mark Richards e Neal Ford"));
    assert!(unido.contains("Arquitetura de software é definida pela combinação entre estrutura"));
    assert!(unido.contains("trade-offs mensuráveis entre qualidades operacionais e estruturais."));
    assert!(unido.contains("Offset do PDF: página impressa + 14"));
    assert!(unido.contains("Abrir leitor"));
    assert!(unido.contains("00-mapa.md"));
    assert!(unido.contains("8 Ler no original"));
    assert!(unido.contains("11 Só relatório"));
    assert!(unido.contains("5 Referência"));
    assert!(unido.contains("Mapa do livro"));
    assert!(unido.contains("Estúdio de leitura"));
    assert!(unido.contains("Perguntas de fixação"));
    assert!(unido.contains("Voltar à biblioteca"));
    assert!(unido.contains("Índice de conceitos"));
    assert!(unido.contains("Buscar conceito"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_abrir.center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirLeitor(
            "fundamentals-of-software-architecture".to_string()
        ))
    );
}

#[test]
fn offset_pdf_presente_ausente_zero_e_negativo() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);

    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "arquitetura-limpa",
        "Arquitetura Limpa",
        &["Robert Martin"],
        Some(mapa_de_teste(Some(24))),
    ));
    let unido = aquecer(&mut tela, &ctx).join(" ");
    assert!(unido.contains("Offset do PDF: página impressa + 24"));

    let mut tela_zero = TelaMapa::de_resumo(&resumo_com_mapa(
        "arquitetura-limpa",
        "Arquitetura Limpa",
        &["Robert Martin"],
        Some(mapa_de_teste(Some(0))),
    ));
    let unido = aquecer(&mut tela_zero, &ctx).join(" ");
    assert!(unido.contains("Offset do PDF: deslocamento zero"));

    let mut tela_neg = TelaMapa::de_resumo(&resumo_com_mapa(
        "arquitetura-limpa",
        "Arquitetura Limpa",
        &["Robert Martin"],
        Some(mapa_de_teste(Some(-3))),
    ));
    let unido = aquecer(&mut tela_neg, &ctx).join(" ");
    assert!(unido.contains("Offset do PDF: página impressa - 3"));

    let mut sem_offset = TelaMapa::de_resumo(&resumo_com_mapa(
        "arquitetura-limpa",
        "Arquitetura Limpa",
        &["Robert Martin"],
        Some(mapa_de_teste(None)),
    ));
    let unido = aquecer(&mut sem_offset, &ctx).join(" ");
    assert!(
        unido.contains("Offset do PDF não encontrado"),
        "offset ausente deveria mostrar aviso discreto: {unido}"
    );
    let geo = sem_offset.geometria();
    clicar(&mut sem_offset, &ctx, geo.linhas[0].center());
    assert_eq!(
        sem_offset.ultima_acao,
        Some(AcaoMapa::AbrirCapitulo {
            numero: 1,
            pagina_pdf: None,
            relatorio_pronto: true,
        })
    );
}

#[test]
fn tabela_de_capitulos_prioridades_paginas_estado_e_clique() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaMapa::da_fixture();
    let unido = aquecer(&mut tela, &ctx).join(" ");

    for rotulo in [
        "Cap. 1 — Introdução",
        "Cap. 2 — Pensamento Arquitetural",
        "Cap. 3 — Modularidade",
        "Cap. 4 — Características Arquiteturais",
        "Cap. 5 — Identificando Características Arquiteturais",
        "Cap. 6 — Medindo e Governando Características",
        "Cap. 7 — Escopo das Características Arquiteturais",
        "Cap. 8 — Pensamento Baseado em Componentes",
        "pp. 3–18",
        "pp. 47–64",
        "pp. 111–128",
        "Só relatório",
        "Ler no original",
        "Referência",
        "Relatório pronto",
        "Pendente",
    ] {
        assert!(unido.contains(rotulo), "tabela deveria exibir {rotulo}: {unido}");
    }
    assert_eq!(unido.matches("Relatório pronto").count(), 4);
    assert_eq!(unido.matches("Pendente").count(), 4);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.linhas[4].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirCapitulo {
            numero: 5,
            pagina_pdf: Some(79),
            relatorio_pronto: false,
        })
    );
    assert_eq!(tela.capitulo_selecionado, Some(5));

    clicar(&mut tela, &ctx, geo.linhas[0].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirCapitulo {
            numero: 1,
            pagina_pdf: Some(17),
            relatorio_pronto: true,
        })
    );
    assert_eq!(tela.capitulo_selecionado, Some(1));
}

#[test]
fn busca_ao_vivo_no_indice_de_conceitos_filtra_e_mostra_vazio() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaMapa::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    assert_eq!(geo.conceitos.len(), 7);

    clicar(&mut tela, &ctx, geo.busca_conceito.center());
    assert!(tela.busca_conceito_focada);
    let textos = executar(&mut tela, &ctx, vec![Event::Text("conway".to_string())]);
    assert_eq!(tela.busca_conceito, "conway");
    let unido = textos.join(" ");
    assert!(unido.contains("Conway's Law"));
    assert!(unido.contains("p. 43"));
    assert!(!unido.contains("Fitness Functions"));
    assert_eq!(tela.geometria().conceitos.len(), 1);

    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Escape, Modifiers::default())]);
    assert!(!tela.busca_conceito_focada);
    assert!(tela.busca_conceito.is_empty());
    assert_eq!(tela.geometria().conceitos.len(), 7);

    let busca_pos = tela.geometria().busca_conceito.center();
    clicar(&mut tela, &ctx, busca_pos);
    let textos = executar(&mut tela, &ctx, vec![Event::Text("zzz".to_string())]);
    let unido = textos.join(" ");
    assert!(unido.contains("Nenhum conceito encontrado"));
    assert_eq!(tela.geometria().conceitos.len(), 0);

    // Busca ao vivo sem acento encontra conceito acentuado.
    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Escape, Modifiers::default())]);
    let busca_pos = tela.geometria().busca_conceito.center();
    clicar(&mut tela, &ctx, busca_pos);
    let textos = executar(
        &mut tela,
        &ctx,
        vec![Event::Text("caracteristicas".to_string())],
    );
    let unido = textos.join(" ");
    assert!(unido.contains("Características Operacionais"));
    assert!(unido.contains("Características Estruturais"));
    assert!(!unido.contains("Fitness Functions"));
}

#[test]
fn clique_em_conceito_simples_e_em_destinos_multiplos_emite_pagina_correta() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);

    // Fixture: "p. 91" impressa + offset 14 = página 105 do PDF.
    let mut fixture = TelaMapa::da_fixture();
    let _ = aquecer(&mut fixture, &ctx);
    let geo = fixture.geometria();
    clicar(&mut fixture, &ctx, geo.conceitos[0].center());
    assert_eq!(
        fixture.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Fitness Functions".to_string(),
            pagina_pdf: Some(105),
        })
    );

    // Dados reais: conceito com dois destinos ("6–8, 487–496") e offset 24.
    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "arquitetura-limpa",
        "Arquitetura Limpa",
        &["Robert Martin"],
        Some(mapa_de_teste(Some(24))),
    ));
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("Leis da arquitetura"));
    assert!(unido.contains("p. 6–8"));
    assert!(unido.contains("p. 487–496"));
    assert!(unido.contains("Fitness Functions"));

    let geo = tela.geometria();
    let indice = tela
        .conceitos_visiveis()
        .iter()
        .position(|conceito| conceito.conceito == "Leis da arquitetura")
        .expect("conceito Leis da arquitetura deveria estar visível");
    let destinos = &geo.destinos[indice];
    assert_eq!(destinos.len(), 2, "dois chips de destino clicáveis");

    clicar(&mut tela, &ctx, destinos[1].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Leis da arquitetura".to_string(),
            pagina_pdf: Some(511),
        })
    );
    clicar(&mut tela, &ctx, destinos[0].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Leis da arquitetura".to_string(),
            pagina_pdf: Some(30),
        })
    );
}

#[test]
fn livro_sem_mapa_mostra_aviso_com_voltar_e_gerar_mapa() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "sem-mapa",
        "Livro Sem Mapa",
        &["Ana Silva"],
        None,
    ));
    let unido = aquecer(&mut tela, &ctx).join(" ");
    assert!(unido.contains("Mapa do livro ainda não gerado"));
    assert!(unido.contains("Gerar mapa"));
    assert!(unido.contains("Voltar à biblioteca"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_abrir.center());
    assert_eq!(tela.ultima_acao, Some(AcaoMapa::GerarMapa));
}

#[test]
fn captura_02_mapa_livro_1440x900_com_dados_da_fixture() {
    let caminho = PathBuf::from(".capturas").join("02-mapa-livro.png");
    let _ = fs::remove_file(&caminho);
    let mut tela = TelaMapa::da_fixture();
    captura::capturar_1440x900(&caminho, |ctx| tela.mostrar(ctx))
        .expect("captura 02-mapa-livro deveria salvar o PNG");

    let metadados = fs::metadata(&caminho).expect("PNG deveria existir");
    assert!(metadados.len() > 20_000, "PNG deveria ter conteúdo real");

    let imagem = image::open(&caminho)
        .expect("PNG 02-mapa-livro deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let pixel = |x: u32, y: u32| imagem.get_pixel(x, y).0;
    assert_eq!(pixel(500, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(600, 39), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(100, 500), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(231, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(600, 800), [0xFA, 0xF8, 0xF5, 0xFF]);
    assert_eq!(pixel(1053, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(1200, 500), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(500, 466), [0xF7, 0xEA, 0xE5, 0xFF]);
    assert_eq!(pixel(1300, 112), [0xEC, 0xE8, 0xDF, 0xFF]);
    assert_eq!(pixel(1200, 186), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(500, 302), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(500, 351), [0xE2, 0xDD, 0xD3, 0xFF]);

    let mut pixels_acento = 0usize;
    for y in 60..100u32 {
        for x in 900..1022u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_acento += 1;
            }
        }
    }
    assert!(
        pixels_acento > 500,
        "botão primário Abrir leitor deveria aparecer ({pixels_acento})"
    );

    let mut prioridade_original = 0usize;
    let mut prioridade_relatorio = 0usize;
    let mut prioridade_referencia = 0usize;
    for y in 303..694u32 {
        for x in 264..1021u32 {
            match pixel(x, y) {
                [0xC2, 0x41, 0x0C, 0xFF] => prioridade_original += 1,
                [0xB4, 0x53, 0x09, 0xFF] => prioridade_relatorio += 1,
                [0xA8, 0xA2, 0x9E, 0xFF] => prioridade_referencia += 1,
                _ => {}
            }
        }
    }
    assert!(prioridade_original > 20, "pontos 🔴 deveriam aparecer na tabela");
    assert!(prioridade_relatorio > 20, "pontos 🟡 deveriam aparecer na tabela");
    assert!(prioridade_referencia > 20, "pontos ⚪ deveriam aparecer na tabela");
}
