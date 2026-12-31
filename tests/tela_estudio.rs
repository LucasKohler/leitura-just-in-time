use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::FormatoLivro;
use leitura_just_in_time::paginas::PaginasDisponiveis;
use leitura_just_in_time::parsers::relatorio::parse_relatorio;
use leitura_just_in_time::pdf::{MotorPdf, OcorrenciaBusca, PaginaRenderizada};
use leitura_just_in_time::ui::leitura::{self, ModoLeitura, Zoom};
use leitura_just_in_time::ui::telas::estudio::{self, AbaEstudio, AcaoEstudio, TelaEstudio};
use leitura_just_in_time::ui::tema;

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

fn executar(tela: &mut TelaEstudio, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<String> {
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

fn aquecer(tela: &mut TelaEstudio, ctx: &egui::Context) -> Vec<String> {
    let _ = executar(tela, ctx, Vec::new());
    executar(tela, ctx, Vec::new())
}

fn clicar(tela: &mut TelaEstudio, ctx: &egui::Context, pos: Pos2) {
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

fn executar_com_tempo(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    eventos: Vec<Event>,
    tempo: f64,
) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(tela_input()),
        time: Some(tempo),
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

fn executar_em(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    eventos: Vec<Event>,
    largura: f32,
    altura: f32,
    tempo: f64,
) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, altura))),
        time: Some(tempo),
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

fn clicar_em(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    pos: Pos2,
    largura: f32,
    altura: f32,
    tempo_base: f64,
) {
    for (indice, pressed) in [true, false].into_iter().enumerate() {
        let _ = executar_em(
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
            largura,
            altura,
            tempo_base + indice as f64 * 0.016,
        );
    }
}

fn aquecer_em(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
) -> Vec<String> {
    let _ = executar_em(tela, ctx, Vec::new(), largura, altura, 0.0);
    executar_em(tela, ctx, Vec::new(), largura, altura, 0.016)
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

struct MotorMock {
    total: usize,
    fallback: bool,
    ocorrencias: Vec<OcorrenciaBusca>,
    texto_pagina: Option<&'static str>,
}

impl MotorPdf for MotorMock {
    fn total_paginas(&self) -> usize {
        self.total
    }

    fn modo_fallback(&self) -> bool {
        self.fallback
    }

    fn renderizar_pagina(
        &self,
        _pagina_1based: usize,
        _escala: f32,
        _termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        let (largura, altura) = if self.fallback { (1, 1) } else { (20, 28) };
        Ok(PaginaRenderizada {
            largura,
            altura,
            rgba: vec![255u8; largura * altura * 4],
            texto_pagina: self.texto_pagina.map(str::to_string),
            modo_fallback: self.fallback,
            destaques: Vec::new(),
        })
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        if consulta.trim().is_empty() {
            Vec::new()
        } else {
            self.ocorrencias.clone()
        }
    }
}

fn motor_mock(ocorrencias: Vec<OcorrenciaBusca>) -> Box<dyn MotorPdf> {
    Box::new(MotorMock {
        total: 422,
        fallback: false,
        ocorrencias,
        texto_pagina: None,
    })
}

struct MotorEscala {
    pedidos: Arc<Mutex<Vec<(usize, f32)>>>,
}

impl MotorPdf for MotorEscala {
    fn total_paginas(&self) -> usize {
        422
    }

    fn modo_fallback(&self) -> bool {
        false
    }

    fn tamanho_pagina_pontos(&self, _pagina_1based: usize) -> (f32, f32) {
        (595.0, 842.0)
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        _termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        self.pedidos
            .lock()
            .expect("trava de pedidos")
            .push((pagina_1based, escala));
        let largura = (595.0 * escala).round().max(1.0) as usize;
        let altura = (842.0 * escala).round().max(1.0) as usize;
        Ok(PaginaRenderizada {
            largura,
            altura,
            rgba: vec![255u8; largura * altura * 4],
            texto_pagina: None,
            modo_fallback: false,
            destaques: Vec::new(),
        })
    }

    fn buscar_texto(&self, _consulta: &str) -> Vec<OcorrenciaBusca> {
        Vec::new()
    }
}

fn executar_instante(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
    tempo: f64,
) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, altura))),
        time: Some(tempo),
        ..Default::default()
    };
    let _ = ctx.run(entrada, |ctx| tela.mostrar(ctx));
}

#[test]
fn tokens_e_medidas_da_ficha_03_estudio_pdf() {
    assert_eq!(rgb(tema::FUNDO_CHROME), (0xF4, 0xF1, 0xEA));
    assert_eq!(rgb(tema::FUNDO_PRINCIPAL), (0xFA, 0xF8, 0xF5));
    assert_eq!(rgb(tema::FUNDO_FOLHA), (0xFF, 0xFF, 0xFF));
    assert_eq!(rgb(tema::FUNDO_VIEWPORT_PDF), (0xEC, 0xE8, 0xDF));
    assert_eq!(rgb(tema::DIVISORIA), (0xE2, 0xDD, 0xD3));
    assert_eq!(rgb(tema::ACENTO_PRIMARIO), (0xB8, 0x4A, 0x27));
    assert_eq!(rgb(tema::ACENTO_FUNDO_SUAVE), (0xF7, 0xEA, 0xE5));
    assert_eq!(rgb(tema::ACENTO_TEXTO_ATIVO), (0x8C, 0x32, 0x15));
    assert_eq!(
        tema::DESTAQUE_PDF,
        Color32::from_rgba_unmultiplied(253, 230, 138, 115)
    );

    assert_eq!(estudio::LARGURA_SIDEBAR, 220.0);
    assert_eq!(estudio::ALTURA_CHROME, 40.0);
    assert_eq!(estudio::ALTURA_BARRA_PDF, 40.0);
    assert_eq!(estudio::ALTURA_RODAPE_RELATORIO, 56.0);
    assert_eq!(estudio::LARGURA_FOLHA_PDF, 520.0);
    assert_eq!(estudio::PASSO_ZOOM, 10);
    assert_eq!(estudio::ZOOM_MIN, 50);
    assert_eq!(estudio::ZOOM_MAX, 300);

    let geo = estudio::geometria_1440();
    assert_eq!(geo.chrome.width(), 1440.0);
    assert_eq!(geo.chrome.height(), 40.0);
    assert_eq!(geo.sidebar.width(), 220.0);
    assert_eq!(geo.sidebar.left(), 0.0);
    assert_eq!(geo.sidebar.top(), 40.0);
    let relatorio = geo.relatorio.expect("relatório visível fora do foco");
    assert_eq!(relatorio.left(), 220.0);
    assert_eq!(relatorio.width(), 640.0);
    assert_eq!(relatorio.right(), 860.0);
    assert_eq!(geo.leitor.left(), 860.0);
    assert_eq!(geo.leitor.width(), 580.0);
    assert_eq!(geo.barra_leitor.height(), 40.0);
    assert_eq!(geo.barra_leitor.top(), 40.0);
    assert_eq!(geo.abas.len(), 3);
    for aba in &geo.abas {
        assert_eq!(aba.height(), 26.0);
    }
    assert_eq!(geo.abas[0].width(), 66.0);
    assert_eq!(geo.capitulos.len(), 8);
}

#[test]
fn tela_da_fixture_exibe_textos_e_controles_do_prototipo() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");

    for esperado in [
        "Fundamentals of Software Architecture",
        "Cap. 4 — Características Arquiteturais",
        "Mapa",
        "Leitura",
        "Fixação",
        "Cap. 1 — Introdução",
        "Ler no original",
        "Ir para fixação",
        "Ideia central",
        "Argumentos e trade-offs",
        "Aplicação prática",
        "p. 47",
        "p. 49",
        "p. 52–55",
        "p. 58",
        "Sincronizado com folha 61 do PDF",
        "Praticar fixação",
        "61 / 422",
        "67%",
        "Relatório",
        "Híbrido",
        "Chapter 4 — Architectural Characteristics Defined",
        "Operational vs. Structural Characteristics",
        "Citação sincronizada [p. 52–55]",
        "Folha PDF 61",
    ] {
        assert!(
            unido.contains(esperado),
            "texto esperado ausente: {esperado}\n{unido}"
        );
    }
    assert!(!tela.modo_fallback);
    assert_eq!(tela.pagina_atual, 61);
    assert_eq!(tela.total_paginas, 422);
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    assert_eq!(tela.preferencias.zoom, Zoom::Largura);
    assert_eq!(tela.percentual_zoom_exibido(), 67);
    assert_eq!(tela.rodape_sincronia, "Sincronizado com folha 61 do PDF");
}

#[test]
fn sidebar_220_com_abas_mapa_leitura_fixacao_e_capitulos() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    assert_eq!(geo.sidebar.width(), 220.0);
    assert_eq!(tela.aba_ativa, AbaEstudio::Leitura);
    assert_eq!(geo.capitulos.len(), 8);
    assert_eq!(tela.capitulo_ativo, 3);

    clicar(&mut tela, &ctx, geo.abas[0].center());
    assert_eq!(tela.aba_ativa, AbaEstudio::Mapa);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoEstudio::TrocarAba(AbaEstudio::Mapa))
    );

    clicar(&mut tela, &ctx, geo.abas[2].center());
    assert_eq!(tela.aba_ativa, AbaEstudio::Fixacao);

    clicar(&mut tela, &ctx, geo.abas[1].center());
    assert_eq!(tela.aba_ativa, AbaEstudio::Leitura);

    clicar(&mut tela, &ctx, geo.capitulos[0].center());
    assert_eq!(tela.capitulo_ativo, 0);
}

#[test]
fn chip_citacao_sincroniza_pagina_pdf_com_offset_e_destaque() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    assert_eq!(geo.chips.len(), 4);
    assert_eq!(tela.citacoes[0].rotulo, "p. 47");
    assert_eq!(tela.citacoes[2].rotulo, "p. 52–55");
    assert!(tela.citacoes[2].ativa);
    assert!(tela.citacoes[2].sincronizada);

    clicar(&mut tela, &ctx, geo.chips[0].center());
    assert_eq!(tela.pagina_atual, 61, "47 + offset 14 deve resultar em 61");
    assert_eq!(tela.citacao_ativa, Some(0));
    let destaque = tela.destaque.as_ref().expect("destaque sincronizado");
    assert_eq!(destaque.pagina_pdf, 61);
    assert_eq!(destaque.rotulo, "p. 47");
    assert!(
        destaque.trecho.is_none(),
        "citação apenas de página usa marcador"
    );
    assert_eq!(tela.rodape_sincronia, "Sincronizado com folha 61 do PDF");

    clicar(&mut tela, &ctx, geo.chips[2].center());
    assert_eq!(tela.pagina_atual, 66, "52 + offset 14 deve resultar em 66");
    assert_eq!(tela.citacao_ativa, Some(2));
    let destaque = tela.destaque.as_ref().expect("destaque sincronizado");
    assert_eq!(destaque.pagina_pdf, 66);
    assert_eq!(destaque.rotulo, "p. 52–55");
    assert!(destaque.trecho.is_some(), "trecho localizado destacado");
    assert_eq!(tela.rodape_sincronia, "Sincronizado com folha 66 do PDF");
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("Folha PDF 66"));
    assert!(unido.contains("Sincronizado com folha 66 do PDF"));

    clicar(&mut tela, &ctx, geo.chips[3].center());
    assert_eq!(tela.pagina_atual, 72);
    assert_eq!(tela.rodape_sincronia, "Sincronizado com folha 72 do PDF");
}

#[test]
fn integracao_relatorio_capitulo_e_motor_pdf_sincroniza_citacoes() {
    let md = "# Cap. 7 — Teste\n\n## Ideia central\n\n\
        Características guiam decisões (p. 47) e continuam no PDF 120.\n";
    let relatorio = parse_relatorio(md, Some(14));
    let mut tela = TelaEstudio::de_relatorio("Livro de Teste", &relatorio);
    let motor = Box::new(MotorMock {
        total: 200,
        fallback: false,
        ocorrencias: Vec::new(),
        texto_pagina: None,
    });
    tela = tela.com_motor(motor);

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("Livro de Teste"));
    assert!(unido.contains("Cap. 7 — Teste"));
    assert!(unido.contains("Ideia central"));
    assert!(unido.contains("Características guiam decisões"));
    assert!(unido.contains("1 / 200"));
    assert_eq!(tela.total_paginas, 200);

    let geo = tela.geometria();
    assert!(
        tela.citacoes.len() >= 2,
        "citações extraídas: {:?}",
        tela.citacoes
    );
    let indice_p47 = tela
        .citacoes
        .iter()
        .position(|c| c.rotulo == "p. 47")
        .expect("chip p. 47");
    let indice_pdf120 = tela
        .citacoes
        .iter()
        .position(|c| c.rotulo.contains("PDF 120"))
        .expect("chip PDF 120");

    clicar(&mut tela, &ctx, geo.chips[indice_p47].center());
    assert_eq!(tela.pagina_atual, 61, "p. 47 + offset 14 = 61");
    let destaque = tela.destaque.as_ref().expect("marcador de página");
    assert_eq!(destaque.pagina_pdf, 61);

    clicar(&mut tela, &ctx, geo.chips[indice_pdf120].center());
    assert_eq!(tela.pagina_atual, 120, "PDF N é página direta sem offset");
    let destaque = tela.destaque.as_ref().expect("destaque PDF N");
    assert_eq!(destaque.pagina_pdf, 120);
}

#[test]
fn controles_do_leitor_anterior_proxima_zoom_clamping_e_ajuste_largura() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.anterior.center());
    assert_eq!(tela.pagina_atual, 60);
    clicar(&mut tela, &ctx, geo.proxima.center());
    assert_eq!(tela.pagina_atual, 61);

    tela.pagina_atual = 1;
    let _ = aquecer(&mut tela, &ctx);
    clicar(&mut tela, &ctx, geo.anterior.center());
    assert_eq!(tela.pagina_atual, 1, "página anterior clampa em 1");

    tela.pagina_atual = 422;
    let _ = aquecer(&mut tela, &ctx);
    clicar(&mut tela, &ctx, geo.proxima.center());
    assert_eq!(tela.pagina_atual, 422, "próxima página clampa no total");

    tela.pagina_atual = 61;
    let _ = aquecer(&mut tela, &ctx);
    clicar(&mut tela, &ctx, geo.zoom_mais.center());
    assert_eq!(tela.preferencias.zoom, Zoom::Pct(70));
    clicar(&mut tela, &ctx, geo.zoom_menos.center());
    assert_eq!(tela.preferencias.zoom, Zoom::Pct(60));

    for _ in 0..8 {
        clicar(&mut tela, &ctx, geo.zoom_menos.center());
    }
    assert_eq!(tela.preferencias.zoom, Zoom::Pct(estudio::ZOOM_MIN));
    tela.preferencias.zoom = Zoom::Pct(290);
    let _ = aquecer(&mut tela, &ctx);
    clicar(&mut tela, &ctx, geo.zoom_mais.center());
    clicar(&mut tela, &ctx, geo.zoom_mais.center());
    assert_eq!(tela.preferencias.zoom, Zoom::Pct(estudio::ZOOM_MAX));

    // Ajustar à largura ativa Zoom::Largura e limita a folha ao painel.
    tela.preferencias.zoom = Zoom::Pct(200);
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let folha_zoom = geo.folha.expect("folha visível").width();
    clicar(&mut tela, &ctx, geo.botao_ajuste_largura.center());
    assert_eq!(tela.preferencias.zoom, Zoom::Largura);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo_fit = tela.geometria();
    let folha_ajustada = geo_fit.folha.expect("folha ajustada").width();
    let esperada = (geo_fit.leitor.width() - 48.0).max(120.0);
    assert!((folha_ajustada - esperada).abs() <= 0.5);
    assert!(folha_ajustada < folha_zoom);
    clicar(&mut tela, &ctx, geo_fit.botao_ajuste_largura.center());
    assert_eq!(tela.preferencias.zoom, Zoom::Largura);
}

#[test]
fn busca_interna_no_pdf_encontra_e_navega_para_ocorrencia() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture().com_motor(motor_mock(vec![OcorrenciaBusca {
        pagina_1based: 66,
        trecho: "arquitetura de software com trade-offs".to_string(),
    }]));
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    assert!(!tela.busca_pdf_aberta);

    clicar(&mut tela, &ctx, geo.botao_busca_pdf.center());
    assert!(tela.busca_pdf_aberta);
    assert!(tela.busca_pdf_focada);

    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Text("arquitetura".to_string())],
    );
    assert_eq!(tela.busca_pdf, "arquitetura");
    let textos = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    let unido = textos.join(" ");
    assert_eq!(tela.resultados_busca.len(), 1);
    assert_eq!(tela.pagina_atual, 66);
    assert_eq!(tela.destaque.as_ref().map(|d| d.pagina_pdf), Some(66));
    assert!(
        unido.contains("arquitetura") || unido.contains("1 de 1"),
        "campo de busca deveria exibir a consulta e o resultado"
    );

    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Escape, Modifiers::default())],
    );
    assert!(!tela.busca_pdf_aberta);
}

#[test]
fn controle_de_modo_alterna_texto_hibrido_e_pdf() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo_normal = tela.geometria();
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    assert!(geo_normal.relatorio.is_some());
    assert_eq!(geo_normal.leitor.width(), 580.0);

    clicar(&mut tela, &ctx, geo_normal.segmentos_modo[0].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo_texto = tela.geometria();
    assert!(geo_texto.relatorio.is_some());
    assert!(geo_texto.folha.is_none());
    assert_eq!(geo_texto.leitor.left(), 220.0);
    assert_eq!(geo_texto.leitor.right(), 1440.0);

    clicar(&mut tela, &ctx, geo_texto.segmentos_modo[2].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Pdf);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo_pdf = tela.geometria();
    assert!(geo_pdf.relatorio.is_none());
    assert!(geo_pdf.folha.is_some());
    assert_eq!(geo_pdf.leitor.left(), 220.0);
    assert_eq!(geo_pdf.leitor.right(), 1440.0);

    clicar(&mut tela, &ctx, geo_pdf.segmentos_modo[1].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo_restaurada = tela.geometria();
    assert!(geo_restaurada.relatorio.is_some());
    assert_eq!(geo_restaurada.leitor.left(), 860.0);
    assert_eq!(geo_restaurada.leitor.width(), 580.0);
    assert!(!executar(&mut tela, &ctx, Vec::new())
        .join(" ")
        .contains("Modo foco PDF"));
}

#[test]
fn aviso_discreto_em_modo_fallback_textual() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let motor = Box::new(MotorMock {
        total: 422,
        fallback: true,
        ocorrencias: Vec::new(),
        texto_pagina: Some("TEXTO_EXTRAIDO_DO_PDF_NA_PAGINA"),
    });
    let mut tela = TelaEstudio::da_fixture().com_motor(motor);
    assert!(tela.modo_fallback);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        unido.contains("Modo fallback textual"),
        "aviso de fallback deveria aparecer: {unido}"
    );
    assert!(
        unido.contains("TEXTO_EXTRAIDO_DO_PDF_NA_PAGINA"),
        "fallback textual deveria exibir o texto extraído: {unido}"
    );
    assert!(
        unido.contains("Ideia central"),
        "relatório continua legível"
    );
    let geo = tela.geometria();
    let aviso = geo.aviso_fallback.expect("retângulo do aviso de fallback");
    assert!(aviso.height() <= 28.0, "aviso deve ser discreto");
}

#[test]
fn botao_praticar_fixacao_e_link_ir_para_fixacao_emitem_acao() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let botao = geo.botao_praticar.expect("botão Praticar fixação");
    assert_eq!(botao.height(), 32.0);
    clicar(&mut tela, &ctx, botao.center());
    assert_eq!(tela.ultima_acao, Some(AcaoEstudio::PraticarFixacao));

    tela.ultima_acao = None;
    let link = geo.link_fixacao.expect("link Ir para fixação");
    clicar(&mut tela, &ctx, link.center());
    assert_eq!(tela.ultima_acao, Some(AcaoEstudio::IrParaFixacao));
}

#[test]
fn erro_de_pdf_ausente_mantem_relatorio_legivel() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture()
        .com_erro_pdf("PDF não encontrado em livros/fundamentals-of-software-architecture.pdf");
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        unido.contains("PDF não encontrado em livros/fundamentals-of-software-architecture.pdf")
    );
    assert!(unido.contains("Ideia central"));
    assert!(unido.contains("Praticar fixação"));
    assert!(tela.geometria().folha.is_none());
}

#[test]
fn captura_03_estudio_pdf_1440x900_com_dados_da_fixture() {
    let caminho = PathBuf::from(".capturas").join("03-estudio-pdf.png");
    let _ = fs::remove_file(&caminho);
    let mut tela = TelaEstudio::da_fixture();
    captura::capturar_1440x900(&caminho, |ctx| tela.mostrar(ctx))
        .expect("captura 03-estudio-pdf deveria salvar o PNG");

    let metadados = fs::metadata(&caminho).expect("PNG deveria existir");
    assert!(metadados.len() > 20_000, "PNG deveria ter conteúdo real");

    let imagem = image::open(&caminho)
        .expect("PNG 03-estudio-pdf deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let pixel = |x: u32, y: u32| imagem.get_pixel(x, y).0;
    assert_eq!(pixel(950, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(600, 39), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(100, 500), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(219, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(600, 800), [0xFA, 0xF8, 0xF5, 0xFF]);
    assert_eq!(pixel(1000, 800), [0xEC, 0xE8, 0xDF, 0xFF]);
    assert_eq!(pixel(900, 60), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(1150, 79), [0xE2, 0xDD, 0xD3, 0xFF]);

    let geo = tela.geometria();
    let folha = geo.folha.expect("folha do PDF visível");
    let branco = imagem.get_pixel((folha.left() + 12.0) as u32, (folha.top() + 12.0) as u32);
    assert_eq!(branco.0, [0xFF, 0xFF, 0xFF, 0xFF]);

    let mut pixels_acento = 0usize;
    let mut pixels_destaque_amarelo = 0usize;
    let mut pixels_sublinhado = 0usize;
    for y in (folha.top() as u32)..(folha.bottom() as u32) {
        for x in (folha.left() as u32)..(folha.right() as u32) {
            let [r, g, b, _] = imagem.get_pixel(x, y).0;
            if (r, g, b) == (0xB8, 0x4A, 0x27) {
                pixels_acento += 1;
                pixels_sublinhado += 1;
            }
            if r > 245 && g > 235 && (185..230).contains(&b) {
                pixels_destaque_amarelo += 1;
            }
        }
    }
    assert!(
        pixels_destaque_amarelo > 500,
        "trecho sincronizado deveria ter fundo amarelo no PNG ({pixels_destaque_amarelo})"
    );
    assert!(
        pixels_sublinhado > 10,
        "sublinhado terracota do trecho deveria aparecer ({pixels_sublinhado})"
    );

    let mut pixels_botao = 0usize;
    for y in 820..900u32 {
        for x in 600..860u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_botao += 1;
            }
        }
    }
    assert!(
        pixels_botao > 500,
        "botão Praticar fixação em #B84A27 deveria aparecer ({pixels_botao})"
    );
    assert!(
        pixels_acento > 200,
        "citação ativa / botão deveriam usar laranja terracota ({pixels_acento})"
    );
}

#[test]
fn offset_desconhecido_desabilita_chips_impressos_e_mantem_pdf_explicito() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = "# Capítulo 5 — Offset desconhecido\n\n## Ideia central\n\nTexto com citação impressa (p. 47) e citação direta PDF 120.\n";
    let relatorio = parse_relatorio(md, None);
    let mut tela =
        TelaEstudio::de_relatorio("Livro sem offset", &relatorio).com_motor(motor_mock(Vec::new()));
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(tela.offset_pdf.is_none());
    assert!(
        unido.contains("Correspondência desconhecida"),
        "aviso de correspondência desconhecida deveria aparecer: {unido}"
    );

    let indice_impresso = tela
        .citacoes
        .iter()
        .position(|c| c.rotulo == "p. 47")
        .expect("chip impresso p. 47");
    let indice_pdf = tela
        .citacoes
        .iter()
        .position(|c| c.rotulo == "PDF 120")
        .expect("chip explícito PDF 120");
    assert!(!tela.citacoes[indice_impresso].navegavel);
    assert_eq!(tela.citacoes[indice_impresso].pagina_pdf_inicio, 0);
    assert!(tela.citacoes[indice_pdf].navegavel);
    assert_eq!(tela.citacoes[indice_pdf].pagina_pdf_inicio, 120);

    let geo = tela.geometria();
    assert!(geo.chips[indice_impresso].is_positive());
    assert!(geo.chips[indice_pdf].is_positive());
    clicar(&mut tela, &ctx, geo.chips[indice_impresso].center());
    assert_eq!(
        tela.pagina_atual, 1,
        "chip impresso desabilitado não navega"
    );
    assert!(tela.destaque.is_none());
    assert!(tela.ultima_acao.is_none());

    clicar(&mut tela, &ctx, geo.chips[indice_pdf].center());
    assert_eq!(
        tela.pagina_atual, 120,
        "PDF explícito ignora offset ausente"
    );
    assert_eq!(tela.destaque.as_ref().map(|d| d.pagina_pdf), Some(120));
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoEstudio::SincronizarCitacao {
            indice: indice_pdf,
            pagina_pdf: 120,
        })
    );
}

#[test]
fn relatorio_longo_rola_com_roda_do_mouse() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut md = String::from("# Capítulo 9 — Relatório longo\n\n## Ideia central\n\n");
    for indice in 0..45 {
        md.push_str(&format!(
            "Parágrafo {indice} com citação sincronizada (p. 47).\n\n"
        ));
    }
    let relatorio = parse_relatorio(&md, Some(14));
    let mut tela =
        TelaEstudio::de_relatorio("Livro longo", &relatorio).com_motor(motor_mock(Vec::new()));
    aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let relatorio_rect = geo.relatorio.expect("relatório visível");
    assert!(tela.citacoes.len() >= 45);
    let indice_alvo = 30.min(tela.citacoes.len() - 1);
    let topo_inicial = geo.chips[indice_alvo].top();

    let _ = executar_com_tempo(
        &mut tela,
        &ctx,
        vec![
            Event::PointerMoved(Pos2::new(relatorio_rect.center().x, 420.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -2000.0),
                modifiers: Modifiers::default(),
            },
        ],
        0.1,
    );
    for passo in 2..=10 {
        let _ = executar_com_tempo(&mut tela, &ctx, Vec::new(), 0.1 * passo as f64);
    }
    let topo_depois = tela.geometria().chips[indice_alvo].top();
    assert!(
        topo_depois < topo_inicial - 100.0,
        "conteúdo do relatório deveria rolar para cima ({topo_inicial} -> {topo_depois})"
    );
}

#[test]
fn zoom_alto_amplia_folha_e_permite_rolagem_vertical_e_horizontal() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    tela.preferencias.zoom = Zoom::Pct(estudio::ZOOM_MAX);
    aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let folha = geo.folha.expect("folha do PDF visível");
    assert!(
        folha.width() > geo.leitor.width(),
        "zoom máximo deveria exceder a largura do painel ({} <= {})",
        folha.width(),
        geo.leitor.width()
    );
    assert!(
        folha.height() > geo.leitor.height(),
        "zoom máximo deveria exceder a altura do painel ({} <= {})",
        folha.height(),
        geo.leitor.height()
    );
    let largura_inicial = folha.width();
    assert!(
        largura_inicial > 532.0 + 100.0,
        "zoom não deveria saturar no antigo limite de 532px ({largura_inicial})"
    );

    let _ = executar_com_tempo(
        &mut tela,
        &ctx,
        vec![
            Event::PointerMoved(Pos2::new(1100.0, 450.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(-900.0, -1400.0),
                modifiers: Modifiers::default(),
            },
        ],
        0.1,
    );
    for passo in 2..=12 {
        let _ = executar_com_tempo(&mut tela, &ctx, Vec::new(), 0.1 * passo as f64);
    }
    let deslocada = tela.geometria().folha.expect("folha após rolagem");
    assert!(
        deslocada.left() < folha.left() - 40.0,
        "viewport do PDF deveria rolar horizontalmente ({} -> {})",
        folha.left(),
        deslocada.left()
    );
    assert!(
        deslocada.top() < folha.top() - 40.0,
        "viewport do PDF deveria rolar verticalmente ({} -> {})",
        folha.top(),
        deslocada.top()
    );
}

#[test]
fn erro_de_renderizacao_do_motor_aparece_no_painel_sem_folha_generica() {
    struct MotorFalha;
    impl MotorPdf for MotorFalha {
        fn total_paginas(&self) -> usize {
            422
        }
        fn modo_fallback(&self) -> bool {
            false
        }
        fn renderizar_pagina(
            &self,
            _pagina_1based: usize,
            _escala: f32,
            _termo_destaque: Option<&str>,
        ) -> Result<PaginaRenderizada, String> {
            Err("falha sintética de renderização".to_string())
        }
        fn buscar_texto(&self, _consulta: &str) -> Vec<OcorrenciaBusca> {
            Vec::new()
        }
    }

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture().com_motor(Box::new(MotorFalha));
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("falha sintética de renderização"));
    assert!(unido.contains("Falha ao renderizar a página do PDF"));
    assert!(
        tela.erro_renderizacao_pdf
            .as_deref()
            .map(|erro| erro.contains("falha sintética"))
            .unwrap_or(false),
        "erro do motor deveria ficar registrado no estado"
    );
    assert!(tela.erro_pdf.is_none());
    assert!(tela.geometria().folha.is_none());
    assert!(!unido.contains("Operational vs. Structural Characteristics"));
    assert!(!unido.contains("Conteúdo da página do PDF"));
    assert!(
        unido.contains("Ideia central"),
        "relatório continua legível"
    );
}

#[test]
fn tabela_markdown_preserva_rotulos_e_chips_em_cada_linha() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = "# Capítulo 3 — Tabela\n\n## Ideia central\n\n| Conceito | Páginas |\n| --- | --- |\n| Primeiro | 30–33 |\n| Segundo | 6–8, 487–496 |\n| Terceiro | p. 47 |\n";
    let relatorio = parse_relatorio(md, Some(14));
    let mut tela =
        TelaEstudio::de_relatorio("Livro tabela", &relatorio).com_motor(motor_mock(Vec::new()));
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        tela.citacoes.len() == 4,
        "citações da tabela: {:?}",
        tela.citacoes
    );

    let itens: Vec<&estudio::ItemRelatorio> = tela
        .secoes
        .iter()
        .flat_map(|secao| secao.itens.iter())
        .collect();
    let primeiro = itens
        .iter()
        .find(|item| item.texto.contains("Primeiro"))
        .expect("linha Primeiro");
    let segundo = itens
        .iter()
        .find(|item| item.texto.contains("Segundo"))
        .expect("linha Segundo");
    let terceiro = itens
        .iter()
        .find(|item| item.texto.contains("Terceiro"))
        .expect("linha Terceiro");
    assert!(
        primeiro.texto.contains("30–33"),
        "rótulo da célula preservado"
    );
    assert!(segundo.texto.contains("6–8"));
    assert!(segundo.texto.contains("487–496"));
    assert!(terceiro.texto.contains("p. 47"));
    assert_eq!(primeiro.citacoes.len(), 1);
    assert_eq!(segundo.citacoes.len(), 2);
    assert_eq!(terceiro.citacoes.len(), 1);

    let geo = tela.geometria();
    assert!(geo.chips[0].is_positive());
    assert!(geo.chips[1].is_positive());
    assert!(geo.chips[2].is_positive());
    assert!(geo.chips[3].is_positive());
    assert!(
        geo.chips[0].top() < geo.chips[1].top() && geo.chips[2].top() < geo.chips[3].top(),
        "chips deveriam ficar em linhas distintas: {:?}",
        geo.chips
    );
    assert!(unido.contains("30–33"));
    assert!(unido.contains("487–496"));
}

#[test]
fn busca_sem_pdf_nao_usa_texto_do_relatorio_ou_fixture() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela =
        TelaEstudio::da_fixture().com_erro_pdf("PDF não encontrado em livros/fundamentals.pdf");
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_busca_pdf.center());
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Text("Operational".to_string())],
    );
    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert!(tela.resultados_busca.is_empty());
    assert!(tela.destaque.is_none());
    assert!(!tela.busca_pdf.is_empty());
}

#[test]
fn busca_sem_resultado_limpa_destaque_e_termo_anterior() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let textos_iniciais = aquecer(&mut tela, &ctx);
    assert!(
        textos_iniciais.join(" ").contains("Citação sincronizada"),
        "destaque inicial da fixture deveria existir"
    );
    assert!(tela.destaque.is_some());
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_busca_pdf.center());
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Text("termo inexistente".to_string())],
    );
    let textos = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    let unido = textos.join(" ");
    assert!(tela.resultados_busca.is_empty());
    assert!(tela.destaque.is_none());
    assert!(unido.contains("Nenhum resultado"));
    assert!(!unido.contains("Citação sincronizada"));
    let geo = tela.geometria();
    assert!(
        geo.folha.is_some(),
        "folha continua visível, apenas sem destaque antigo"
    );
}

#[test]
fn busca_enter_avanca_entre_ocorrencias_e_cicla() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let motor = motor_mock(vec![
        OcorrenciaBusca {
            pagina_1based: 66,
            trecho: "primeira ocorrência".to_string(),
        },
        OcorrenciaBusca {
            pagina_1based: 68,
            trecho: "segunda ocorrência".to_string(),
        },
    ]);
    let mut tela = TelaEstudio::da_fixture().com_motor(motor);
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_busca_pdf.center());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("ocorrência".to_string())]);

    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(tela.resultados_busca.len(), 2);
    assert_eq!(tela.indice_busca, 0);
    assert_eq!(tela.pagina_atual, 66);
    assert!(tela
        .destaque
        .as_ref()
        .unwrap()
        .titulo
        .contains("primeira ocorrência"));

    let segundo = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(tela.indice_busca, 1);
    assert_eq!(tela.pagina_atual, 68);
    assert!(tela
        .destaque
        .as_ref()
        .unwrap()
        .titulo
        .contains("segunda ocorrência"));
    assert!(segundo.join(" ").contains("2 de 2"));

    let terceiro = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(tela.indice_busca, 0);
    assert_eq!(tela.pagina_atual, 66);
    assert!(terceiro.join(" ").contains("1 de 2"));
}

#[test]
fn barra_do_pdf_compacta_sem_sobreposicao_em_900px_com_controle_de_modo() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer_em(&mut tela, &ctx, 900.0, 700.0);
    let geo = tela.geometria();
    assert!(geo.leitor.width() < 480.0);
    assert_eq!(geo.controle_modo.width(), 72.0);
    let barra = geo.barra_leitor;
    let rects = [
        geo.anterior,
        geo.proxima,
        geo.zoom_menos,
        geo.zoom_mais,
        geo.botao_busca_pdf,
        geo.botao_ajuste_largura,
        geo.controle_modo,
    ];
    for rect in rects {
        assert!(
            rect.left() >= barra.left() - 0.5
                && rect.right() <= barra.right() + 0.5
                && rect.top() >= barra.top() - 0.5
                && rect.bottom() <= barra.bottom() + 0.5,
            "controle fora da barra: {rect:?} em {barra:?}"
        );
    }
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            let intersecao = rects[i].intersect(rects[j]);
            assert!(
                intersecao.width() <= 0.0 || intersecao.height() <= 0.0,
                "controles sobrepostos: {:?} x {:?}",
                rects[i],
                rects[j]
            );
        }
    }

    clicar_em(&mut tela, &ctx, geo.zoom_mais.center(), 900.0, 700.0, 0.5);
    assert_eq!(tela.preferencias.zoom, Zoom::Pct(50));
    clicar_em(
        &mut tela,
        &ctx,
        geo.botao_busca_pdf.center(),
        900.0,
        700.0,
        0.7,
    );
    assert!(tela.busca_pdf_aberta);
}

#[test]
fn render_usa_tamanho_exibido_vezes_ppp_e_aguarda_resize_estabilizar() {
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let motor = Box::new(MotorEscala {
        pedidos: pedidos.clone(),
    });
    let mut tela = TelaEstudio::da_fixture().com_motor(motor);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    executar_instante(&mut tela, &ctx, 1440.0, 900.0, 0.0);
    let quantidade_inicial = pedidos.lock().unwrap().len();
    assert_eq!(
        quantidade_inicial, 1,
        "primeiro quadro deveria renderizar uma vez"
    );
    let folha = tela.geometria().folha.expect("folha visível");
    let escala_1 = pedidos.lock().unwrap().last().unwrap().1;
    let largura_1 = (595.0 * escala_1).round();
    assert!(
        (largura_1 - folha.width()).abs() <= 1.0,
        "bitmap em ppp 1.0 deveria ter a largura exibida: {largura_1} vs {}",
        folha.width()
    );

    // Trocar ppp não estica uma textura nova imediatamente: espera 150 ms.
    ctx.set_pixels_per_point(1.5);
    executar_instante(&mut tela, &ctx, 1440.0, 900.0, 0.2);
    assert_eq!(
        ctx.pixels_per_point(),
        1.5,
        "ppp deveria persistir no contexto"
    );
    assert_eq!(
        pedidos.lock().unwrap().len(),
        quantidade_inicial,
        "quadro de resize deveria reutilizar/esticar a textura existente"
    );
    executar_instante(&mut tela, &ctx, 1440.0, 900.0, 0.4);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        quantidade_inicial,
        "mudança de geometria ainda em estabilização não deveria regenerar"
    );
    executar_instante(&mut tela, &ctx, 1440.0, 900.0, 0.7);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        quantidade_inicial + 1,
        "depois de 150 ms estável o bitmap deveria ser regenerado uma vez"
    );
    let folha_15 = tela.geometria().folha.expect("folha no ppp 1.5");
    let escala_15 = pedidos.lock().unwrap().last().unwrap().1;
    let largura_15 = (595.0 * escala_15).round();
    let esperado_15 = folha_15.width() * 1.5;
    assert!(
        (largura_15 - esperado_15).abs() <= 1.5,
        "bitmap em ppp 1.5 deveria ter largura exibida * 1.5: {largura_15} vs {esperado_15}"
    );

    // Dez quadros consecutivos de resize criam no máximo uma imagem (depois de estabilizar).
    let base = pedidos.lock().unwrap().len();
    for indice in 1..=10 {
        let largura = 1440.0 - indice as f32;
        executar_instante(&mut tela, &ctx, largura, 900.0, 0.8 + indice as f64 * 0.016);
    }
    assert!(
        pedidos.lock().unwrap().len() <= base + 1,
        "dez quadros de resize não podem criar mais de uma imagem"
    );
    let largura_final = 1430.0;
    executar_instante(&mut tela, &ctx, largura_final, 900.0, 1.3);
    assert!(
        pedidos.lock().unwrap().len() <= base + 1,
        "após estabilizar ainda deve haver no máximo uma nova imagem"
    );
}

#[test]
fn controle_de_modo_tem_foco_de_teclado_e_ativa_com_espaco() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let segmentos = tela.geometria().segmentos_modo;
    clicar(&mut tela, &ctx, segmentos[0].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Tab, Modifiers::default())]);
    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Space, Modifiers::default())],
    );
    assert_eq!(
        tela.preferencias.modo,
        ModoLeitura::Hibrido,
        "Tab + Espaço deveriam ativar o próximo segmento focado"
    );
    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Tab, Modifiers::default())]);
    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(tela.preferencias.modo, ModoLeitura::Pdf);
}

#[test]
fn barra_do_leitor_sem_sobreposicao_e_contida_nas_larguras_com_contador_longo() {
    for (largura, esperado) in [
        (
            leitura::LIMITE_CONTROLE_MODO_COMPACTO - 1.0,
            leitura::LARGURA_CONTROLE_MODO_COMPACTO,
        ),
        (
            leitura::LIMITE_CONTROLE_MODO_COMPACTO,
            leitura::LARGURA_CONTROLE_MODO,
        ),
    ] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut tela = TelaEstudio::da_fixture();
        let _ = aquecer_em(&mut tela, &ctx, largura, 800.0);
        assert_eq!(
            tela.geometria().controle_modo.width(),
            esperado,
            "controle de modo deveria mudar de compacto para completo no limite compartilhado em {largura}px"
        );
    }

    for modo in [ModoLeitura::Hibrido, ModoLeitura::Pdf] {
        for lateral in [true, false] {
            for largura in (960..=1920).step_by(20) {
                let ctx = egui::Context::default();
                ctx.set_pixels_per_point(1.0);
                let mut tela = TelaEstudio::da_fixture();
                tela.preferencias.modo = modo;
                tela.lateral_visivel = lateral;
                tela.total_paginas = 1360;
                tela.pagina_atual = 117;
                let _ = aquecer_em(&mut tela, &ctx, largura as f32, 800.0);
                let geo = tela.geometria();
                let barra = geo.barra_leitor;
                let rects = [
                    ("anterior", geo.anterior),
                    ("rotulo", geo.rotulo_pagina),
                    ("proxima", geo.proxima),
                    ("zoom menos", geo.zoom_menos),
                    ("zoom mais", geo.zoom_mais),
                    ("buscar", geo.botao_busca_pdf),
                    ("ajustar", geo.botao_ajuste_largura),
                    ("modo", geo.controle_modo),
                ];
                for (nome, rect) in rects {
                    assert!(
                        rect.min.x >= barra.min.x - 0.01
                            && rect.max.x <= barra.max.x + 0.01
                            && rect.min.y >= barra.min.y - 0.01
                            && rect.max.y <= barra.max.y + 0.01,
                        "{nome} fora da barra em modo={modo:?} lateral={lateral} largura={largura}: rect={rect:?} barra={barra:?}"
                    );
                }
                for i in 0..rects.len() {
                    for j in (i + 1)..rects.len() {
                        let (nome_a, a) = rects[i];
                        let (nome_b, b) = rects[j];
                        let intersecao = a.intersect(b);
                        assert!(
                            intersecao.width() <= 0.01 || intersecao.height() <= 0.01,
                            "{nome_a} e {nome_b} se sobrepõem em modo={modo:?} lateral={lateral} largura={largura}: a={a:?} b={b:?} intersecao={intersecao:?} barra={barra:?}"
                        );
                    }
                }
            }
        }
    }
}

struct MotorPaginaEstreita;

impl MotorPdf for MotorPaginaEstreita {
    fn total_paginas(&self) -> usize {
        20
    }

    fn modo_fallback(&self) -> bool {
        true
    }

    fn tamanho_pagina_pontos(&self, _pagina_1based: usize) -> (f32, f32) {
        (150.0, 212.0)
    }

    fn renderizar_pagina(
        &self,
        _pagina_1based: usize,
        _escala: f32,
        _termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        Ok(PaginaRenderizada {
            largura: 1,
            altura: 1,
            rgba: vec![255, 255, 255, 255],
            texto_pagina: Some("x".to_string()),
            modo_fallback: true,
            destaques: Vec::new(),
        })
    }

    fn buscar_texto(&self, _consulta: &str) -> Vec<OcorrenciaBusca> {
        Vec::new()
    }
}

#[test]
fn zoom_menos_nao_amplia_ajuste_abaixo_de_50_e_mais_nao_reduz_acima_de_300() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer_em(&mut tela, &ctx, 900.0, 700.0);
    assert!(
        tela.percentual_zoom_exibido() < 50,
        "leitor estreito deveria ajustar abaixo de 50%: {}",
        tela.percentual_zoom_exibido()
    );
    let largura_antes = tela.geometria().folha.expect("folha visível").width();
    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, geo.zoom_menos.center(), 900.0, 700.0, 0.1);
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Largura,
        "menos com ajuste abaixo de 50% não deveria virar 50% (ampliar)"
    );
    let _ = executar_em(&mut tela, &ctx, Vec::new(), 900.0, 700.0, 0.2);
    assert!(
        tela.geometria().folha.expect("folha visível").width() <= largura_antes + 0.5,
        "menos não deveria aumentar a folha: {} -> {}",
        largura_antes,
        tela.geometria().folha.expect("folha visível").width()
    );

    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, geo.zoom_mais.center(), 900.0, 700.0, 0.3);
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Pct(50),
        "mais abaixo de 50% deveria ir para o próximo múltiplo mínimo de 10, 50%"
    );

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture().com_motor(Box::new(MotorPaginaEstreita));
    tela.preferencias.modo = ModoLeitura::Pdf;
    let _ = aquecer_em(&mut tela, &ctx, 1440.0, 900.0);
    assert!(
        tela.percentual_zoom_exibido() > 300,
        "página pequena em PDF deveria ajustar acima de 300%: {}",
        tela.percentual_zoom_exibido()
    );
    let largura_antes = tela.geometria().folha.expect("folha visível").width();
    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, geo.zoom_mais.center(), 1440.0, 900.0, 0.1);
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Largura,
        "mais acima de 300% não deveria reduzir o zoom para 300%"
    );
    let _ = executar_em(&mut tela, &ctx, Vec::new(), 1440.0, 900.0, 0.2);
    assert!(
        tela.geometria().folha.expect("folha visível").width() >= largura_antes - 0.5,
        "mais não deveria encolher a folha acima de 300%: {} -> {}",
        largura_antes,
        tela.geometria().folha.expect("folha visível").width()
    );
}

#[test]
fn trocar_modo_zoom_e_ajustar_largura_preservam_numero_editado_no_contador() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.rotulo_pagina.center());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("12".to_string())]);
    assert_eq!(tela.pagina_editando.as_deref(), Some("12"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.zoom_mais.center());
    assert_eq!(
        tela.pagina_editando.as_deref(),
        Some("12"),
        "mudar o zoom não deveria apagar o número em edição no contador"
    );
    assert!(tela.foco_pagina, "foco do contador deveria continuar ativo");

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[2].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Pdf);
    assert_eq!(
        tela.pagina_editando.as_deref(),
        Some("12"),
        "trocar o modo não deveria apagar o número em edição no contador"
    );
    assert!(tela.foco_pagina, "foco do contador deveria continuar ativo");

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_ajuste_largura.center());
    assert_eq!(
        tela.pagina_editando.as_deref(),
        Some("12"),
        "ajustar à largura não deveria apagar o número em edição no contador"
    );
    assert!(tela.foco_pagina, "foco do contador deveria continuar ativo");
}

#[test]
fn teclas_nao_mexem_no_pdf_com_o_painel_oculto() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture().com_motor(motor_mock(Vec::new()));
    let _ = aquecer(&mut tela, &ctx);
    let pagina_inicial = tela.pagina_atual;
    let teclas = || {
        [Key::Backspace, Key::Enter, Key::Escape, Key::ArrowRight]
            .into_iter()
            .map(|key| Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::default(),
            })
            .chain([Event::Text("3".to_string())])
            .collect::<Vec<_>>()
    };

    let alvo = tela.geometria().rotulo_pagina.center();
    clicar(&mut tela, &ctx, alvo);
    let _ = executar(&mut tela, &ctx, vec![Event::Text("12".to_string())]);
    let alvo = tela.geometria().segmentos_modo[0].center();
    clicar(&mut tela, &ctx, alvo);
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    for evento in teclas() {
        let _ = executar(&mut tela, &ctx, vec![evento]);
        assert_eq!(
            tela.pagina_editando.as_deref(),
            Some("12"),
            "contador oculto"
        );
        assert_eq!(
            tela.pagina_atual, pagina_inicial,
            "página não muda às escondidas"
        );
    }

    // De volta ao Híbrido, o número digitado continua lá e o Enter volta a valer.
    let alvo = tela.geometria().segmentos_modo[1].center();
    clicar(&mut tela, &ctx, alvo);
    let _ = executar(
        &mut tela,
        &ctx,
        teclas().into_iter().skip(1).take(1).collect(),
    );
    assert_eq!(tela.pagina_atual, 12);

    let alvo = tela.geometria().botao_busca_pdf.center();
    clicar(&mut tela, &ctx, alvo);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("ar".to_string())]);
    assert_eq!(tela.busca_pdf, "ar");
    let alvo = tela.geometria().segmentos_modo[0].center();
    clicar(&mut tela, &ctx, alvo);
    for evento in teclas() {
        let _ = executar(&mut tela, &ctx, vec![evento]);
        assert_eq!(tela.busca_pdf, "ar", "busca do PDF oculta");
        assert_eq!(tela.pagina_atual, 12);
    }
}

#[test]
fn rolagem_do_leitor_sobrevive_ao_modo_texto_em_que_fica_oculto() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    tela.preferencias.zoom = Zoom::Pct(300);
    let _ = aquecer(&mut tela, &ctx);
    let folha_inicial = tela.geometria().folha.expect("folha visível");
    let _ = executar_com_tempo(
        &mut tela,
        &ctx,
        vec![
            Event::PointerMoved(Pos2::new(1100.0, 450.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(-900.0, -1400.0),
                modifiers: Modifiers::default(),
            },
        ],
        0.1,
    );
    for passo in 2..=10 {
        let _ = executar_com_tempo(&mut tela, &ctx, Vec::new(), 0.1 * passo as f64);
    }
    let folha_rolada = tela.geometria().folha.expect("folha rolada");
    assert!(
        folha_rolada.top() < folha_inicial.top() - 20.0,
        "leitor deveria rolar antes de ocultar: inicial={folha_inicial:?} rolada={folha_rolada:?} zoom={:?} pct={}",
        tela.preferencias.zoom,
        tela.percentual_zoom_exibido()
    );

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[0].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    let _ = executar_com_tempo(&mut tela, &ctx, Vec::new(), 1.0);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[1].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    let _ = executar_com_tempo(&mut tela, &ctx, Vec::new(), 1.2);
    let folha_restaurada = tela.geometria().folha.expect("folha restaurada");
    assert!(
        (folha_restaurada.top() - folha_rolada.top()).abs() <= 2.0,
        "rolagem do PDF oculto não deveria mudar no modo Texto: {} -> {}",
        folha_rolada.top(),
        folha_restaurada.top()
    );
}

#[test]
fn folha_antes_da_numeracao_mostra_pdf_e_digitacao_abre_25() {
    let md = r#"# Cap. 1 — Antes da numeração

## Ideia central

Texto sem citação no corpo.

## Perguntas de fixação

1. Primeira? (PDF 5)
   - resposta: pontos
2. Segunda? (p. 1)
   - resposta: pontos
"#;
    let mut relatorio = parse_relatorio(md, Some(24));
    relatorio.blocos.clear();
    let paginas = PaginasDisponiveis::calcular(Some(&relatorio), None, 1, 100, FormatoLivro::Pdf);
    let mut tela =
        TelaEstudio::de_relatorio("Livro Teste", &relatorio).com_motor(motor_mock(Vec::new()));
    tela.definir_paginas(paginas);
    tela.ir_para_pagina(5);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    assert!(
        textos.join(" ").contains("PDF 5"),
        "folha 5 deveria mostrar PDF 5: {textos:?}"
    );

    tela.ir_para_pagina(25);
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(
        textos.join(" ").contains("p. 1"),
        "folha 25 deveria mostrar p. 1: {textos:?}"
    );

    tela.ir_para_pagina(5);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.rotulo_pagina.center());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("1".to_string())]);
    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(tela.pagina_atual, 25, "digitar 1 deveria abrir a folha 25");
}

#[test]
fn trocar_modo_tira_foco_da_busca_e_seta_passa_pagina() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_busca_pdf.center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("ar".to_string())]);
    assert_eq!(tela.busca_pdf, "ar");
    assert!(tela.busca_pdf_aberta);
    assert!(tela.busca_pdf_focada);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[0].center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    assert_eq!(tela.busca_pdf, "ar", "texto da busca deve continuar");
    assert!(tela.busca_pdf_aberta, "busca deve continuar aberta");
    assert!(
        !tela.busca_pdf_focada,
        "trocar de modo tira o foco da busca"
    );

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[1].center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    assert_eq!(tela.busca_pdf, "ar");
    assert!(tela.busca_pdf_aberta);
    assert!(!tela.busca_pdf_focada);

    let pagina_antes = tela.pagina_atual;
    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::ArrowRight, Modifiers::default())],
    );
    assert_eq!(
        tela.pagina_atual,
        pagina_antes + 1,
        "com a busca aberta sem foco, seta direita deve passar página"
    );

    let geo = tela.geometria();
    let campo = geo.campo_busca_pdf.expect("campo de busca visível");
    clicar(&mut tela, &ctx, campo.center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert!(
        tela.busca_pdf_focada,
        "clicar no campo deve devolver o foco"
    );
}
