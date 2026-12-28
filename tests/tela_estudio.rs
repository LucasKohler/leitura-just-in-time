use std::fs;
use std::path::PathBuf;

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::captura;
use leitura_just_in_time::parsers::relatorio::parse_relatorio;
use leitura_just_in_time::pdf::{OcorrenciaBusca, MotorPdf, PaginaRenderizada};
use leitura_just_in_time::ui::tema;
use leitura_just_in_time::ui::telas::estudio::{
    self, AbaEstudio, AcaoEstudio, TelaEstudio,
};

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

fn executar(
    tela: &mut TelaEstudio,
    ctx: &egui::Context,
    eventos: Vec<Event>,
) -> Vec<String> {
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
        "110%",
        "Modo foco PDF",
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
    assert!(tela.modo_fallback == false);
    assert_eq!(tela.pagina_atual, 61);
    assert_eq!(tela.total_paginas, 422);
    assert_eq!(tela.zoom_pct, 110);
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
    assert_eq!(tela.ultima_acao, Some(AcaoEstudio::TrocarAba(AbaEstudio::Mapa)));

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
    assert!(destaque.trecho.is_none(), "citação apenas de página usa marcador");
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
    assert!(tela.citacoes.len() >= 2, "citações extraídas: {:?}", tela.citacoes);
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
    assert_eq!(tela.zoom_pct, 120);
    clicar(&mut tela, &ctx, geo.zoom_menos.center());
    assert_eq!(tela.zoom_pct, 110);

    for _ in 0..8 {
        clicar(&mut tela, &ctx, geo.zoom_menos.center());
    }
    assert_eq!(tela.zoom_pct, estudio::ZOOM_MIN);
    tela.zoom_pct = 290;
    let _ = aquecer(&mut tela, &ctx);
    clicar(&mut tela, &ctx, geo.zoom_mais.center());
    clicar(&mut tela, &ctx, geo.zoom_mais.center());
    assert_eq!(tela.zoom_pct, estudio::ZOOM_MAX);

    // Ajuste de largura alterna e expande a folha.
    tela.zoom_pct = 110;
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let folha_normal = geo.folha.expect("folha visível").width();
    assert_eq!(tela.ajuste_largura, false);
    clicar(&mut tela, &ctx, geo.botao_ajuste_largura.center());
    assert!(tela.ajuste_largura);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let folha_ajustada = tela.geometria().folha.expect("folha ajustada").width();
    assert!(
        folha_ajustada > folha_normal,
        "ajuste de largura deveria expandir a folha ({folha_ajustada} <= {folha_normal})"
    );
    clicar(&mut tela, &ctx, geo.botao_ajuste_largura.center());
    assert!(!tela.ajuste_largura);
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

    let _ = executar(&mut tela, &ctx, vec![Event::Text("arquitetura".to_string())]);
    assert_eq!(tela.busca_pdf, "arquitetura");
    let textos = executar(&mut tela, &ctx, vec![tecla(Key::Enter, Modifiers::default())]);
    let unido = textos.join(" ");
    assert_eq!(tela.resultados_busca.len(), 1);
    assert_eq!(tela.pagina_atual, 66);
    assert_eq!(tela.destaque.as_ref().map(|d| d.pagina_pdf), Some(66));
    assert!(
        unido.contains("arquitetura") || unido.contains("1 de 1"),
        "campo de busca deveria exibir a consulta e o resultado"
    );

    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Escape, Modifiers::default())]);
    assert!(!tela.busca_pdf_aberta);
}

#[test]
fn modo_foco_pdf_expande_leitor_e_restaura_divisao() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEstudio::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo_normal = tela.geometria();
    assert!(geo_normal.relatorio.is_some());
    assert_eq!(geo_normal.leitor.width(), 580.0);
    assert!(!tela.modo_foco_pdf);

    clicar(&mut tela, &ctx, geo_normal.botao_modo_foco.center());
    assert!(tela.modo_foco_pdf);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo_foco = tela.geometria();
    assert!(geo_foco.relatorio.is_none(), "relatório oculto em modo foco");
    assert_eq!(geo_foco.leitor.left(), 220.0);
    assert_eq!(geo_foco.leitor.right(), 1440.0);
    assert!(geo_foco.folha.is_some());
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(textos.join(" ").contains("Modo foco PDF"));

    clicar(&mut tela, &ctx, geo_foco.botao_modo_foco.center());
    assert!(!tela.modo_foco_pdf);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo_restaurada = tela.geometria();
    assert!(geo_restaurada.relatorio.is_some());
    assert_eq!(geo_restaurada.leitor.left(), 860.0);
    assert_eq!(geo_restaurada.leitor.width(), 580.0);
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
    assert!(unido.contains("Ideia central"), "relatório continua legível");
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
    let mut tela = TelaEstudio::da_fixture().com_erro_pdf(
        "PDF não encontrado em livros/fundamentals-of-software-architecture.pdf",
    );
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("PDF não encontrado em livros/fundamentals-of-software-architecture.pdf"));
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
    assert_eq!(pixel(500, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(600, 39), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(100, 500), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(219, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(600, 800), [0xFA, 0xF8, 0xF5, 0xFF]);
    assert_eq!(pixel(1000, 800), [0xEC, 0xE8, 0xDF, 0xFF]);
    assert_eq!(pixel(900, 60), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(1150, 79), [0xE2, 0xDD, 0xD3, 0xFF]);

    let geo = tela.geometria();
    let folha = geo.folha.expect("folha do PDF visível");
    let branco = imagem.get_pixel(
        (folha.left() + 12.0) as u32,
        (folha.top() + 12.0) as u32,
    );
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
            if r > 245 && g > 235 && b >= 185 && b < 230 {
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
