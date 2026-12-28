use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::captura;
use leitura_just_in_time::estado::{self, EstadoLocal};
use leitura_just_in_time::modelos::{Prioridade, RelatorioCapitulo};
use leitura_just_in_time::parsers::relatorio::parse_relatorio;
use leitura_just_in_time::pdf::{
    MotorPdf, OcorrenciaBusca, PaginaRenderizada, RetanguloNormalizado,
};
use leitura_just_in_time::ui::componentes;
use leitura_just_in_time::ui::tema;
use leitura_just_in_time::ui::telas::fixacao::{
    self, AcaoFixacao, EstadoPergunta, TelaFixacao,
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
    tela: &mut TelaFixacao,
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

fn aquecer(tela: &mut TelaFixacao, ctx: &egui::Context) -> Vec<String> {
    let _ = executar(tela, ctx, Vec::new());
    executar(tela, ctx, Vec::new())
}

fn clicar(tela: &mut TelaFixacao, ctx: &egui::Context, pos: Pos2) {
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


#[derive(Default)]
struct MotorFake {
    chamadas: Mutex<Vec<usize>>,
    total: usize,
}

impl MotorFake {
    fn novo(total: usize) -> Self {
        Self {
            chamadas: Mutex::new(Vec::new()),
            total,
        }
    }
}

impl MotorPdf for MotorFake {
    fn total_paginas(&self) -> usize {
        self.total
    }

    fn modo_fallback(&self) -> bool {
        true
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        _termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        if let Ok(mut chamadas) = self.chamadas.lock() {
            chamadas.push(pagina_1based);
        }
        let largura = (200.0 * escala).round().max(1.0) as usize;
        let altura = (280.0 * escala).round().max(1.0) as usize;
        let mut rgba = vec![0u8; largura * altura * 4];
        for pixel in rgba.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[0xEC, 0xE8, 0xDF, 0xFF]);
        }
        Ok(PaginaRenderizada {
            largura,
            altura,
            rgba,
            texto_pagina: None,
            modo_fallback: true,
            destaques: vec![RetanguloNormalizado {
                x: 0.1,
                y: 0.2,
                w: 0.4,
                h: 0.1,
            }],
        })
    }

    fn buscar_texto(&self, _consulta: &str) -> Vec<OcorrenciaBusca> {
        Vec::new()
    }
}

#[test]
fn tokens_e_medidas_da_ficha_04_fixacao() {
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
    assert_eq!(rgb(tema::TEXTO_DISCRETO), (0x8C, 0x85, 0x7B));
    assert_eq!(
        rgb(componentes::cor_prioridade(&Prioridade::LerNoOriginal)),
        (0xC2, 0x41, 0x0C)
    );
    assert_eq!(
        rgb(componentes::cor_prioridade(&Prioridade::SoRelatorio)),
        (0xB4, 0x53, 0x09)
    );
    assert_eq!(
        rgb(componentes::cor_prioridade(&Prioridade::Referencia)),
        (0xA8, 0xA2, 0x9E)
    );

    assert_eq!(tema::ALTURA_CHROME, 40.0);
    assert_eq!(fixacao::LARGURA_SIDEBAR, 220.0);
    assert_eq!(fixacao::PROPORCAO_PAINEL_CENTRAL, 0.46);
    assert_eq!(fixacao::ALTURA_BARRA_PDF, 40.0);
    assert_eq!(fixacao::LARGURA_FOLHA_PDF, 500.0);
    assert_eq!(fixacao::ALTURA_BOTAO, 32.0);
    assert_eq!(fixacao::ALTURA_TEXTAREA, 88.0);

    let geo = fixacao::geometria_1440();
    assert_eq!(geo.chrome.width(), 1440.0);
    assert_eq!(geo.chrome.height(), 40.0);
    assert_eq!(geo.sidebar.width(), 220.0);
    assert_eq!(geo.sidebar.top(), 40.0);
    assert_eq!(geo.sidebar.bottom(), 900.0);
    assert_eq!(geo.central.left(), 220.0);
    assert!((geo.central.width() - 1440.0 * 0.46).abs() <= 0.5);
    assert!((geo.painel_pdf.left() - geo.central.right()).abs() <= 0.5);
    assert_eq!(geo.painel_pdf.right(), 1440.0);
    assert_eq!(geo.barra_pdf.height(), 40.0);
    assert_eq!(geo.barra_pdf.top(), 40.0);
    assert_eq!(geo.viewport_pdf.top(), 80.0);
    assert!((geo.folha_pdf.width() - 500.0).abs() <= 0.5);
    assert_eq!(geo.perguntas.len(), 3);

    let p2 = &geo.perguntas[1];
    assert_eq!(p2.textarea.expect("textarea da pergunta ativa").height(), 88.0);
    assert_eq!(p2.botao_revelar.expect("botão revelar").height(), 32.0);
    assert_eq!(p2.botao_verificar.expect("botão verificar").height(), 32.0);
    assert!(
        p2.botao_revelar.unwrap().right() < p2.botao_verificar.unwrap().left(),
        "Revelar gabarito deve ficar à esquerda de Verificar resposta"
    );
}

#[test]
fn fixture_exibe_cabecalho_contador_perguntas_e_leitor_pdf() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");

    for esperado in [
        "Fundamentals of Software Architecture",
        "Cap. 4 — Fixação",
        "Mapa",
        "Leitura",
        "Fixação",
        "Fixação – Cap. 4: Características Arquiteturais",
        "1 de 3 respondidas",
        "Respondida",
        "Sua resposta",
        "Acerto central:",
        "Aprofundar conceito →",
        "p. 53",
        "p. 51 ⇄",
        "Revelar gabarito",
        "Verificar resposta",
        "p. 59",
        "65 / 422",
        "110%",
        "Modo foco PDF",
        "Referência da Pergunta 2 [p. 51]",
        "Folha PDF 65",
        "Implicit vs. Explicit Characteristics",
    ] {
        assert!(
            unido.contains(esperado),
            "texto esperado `{esperado}` não apareceu na tela: {unido}"
        );
    }

    assert_eq!(tela.perguntas.len(), 3);
    assert_eq!(tela.perguntas[0].estado, EstadoPergunta::Respondida);
    assert_eq!(tela.perguntas[1].estado, EstadoPergunta::Ativa);
    assert_eq!(tela.perguntas[2].estado, EstadoPergunta::Pendente);
    assert_eq!(tela.respondidas(), 1);
    assert_eq!(tela.total_perguntas(), 3);
    assert_eq!(tela.progresso_label(), "1 de 3 respondidas");
    assert_eq!(tela.pdf.pagina_atual, 65);
    assert_eq!(tela.pdf.total_paginas, 422);
}

#[test]
fn pergunta_respondida_mostra_feedback_e_aprofundar_sincroniza_pdf() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);

    let pergunta = &tela.perguntas[0];
    assert_eq!(pergunta.estado, EstadoPergunta::Respondida);
    assert!(pergunta
        .feedback
        .as_deref()
        .unwrap_or_default()
        .contains("Acerto central:"));
    assert_eq!(
        pergunta.link_aprofundar.as_deref(),
        Some("Aprofundar conceito →")
    );
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(textos.join(" ").contains("Aprofundar conceito →"));

    let geo = tela.geometria();
    let link = geo.perguntas[0]
        .link_aprofundar
        .expect("link Aprofundar conceito visível");
    tela.ultima_acao = None;
    clicar(&mut tela, &ctx, link.center());

    assert_eq!(tela.pdf.pagina_atual, 67);
    assert_eq!(tela.pdf.pagina_impressa, 53);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoFixacao::AprofundarConceito {
            pergunta: 0,
            pagina_pdf: 67,
        })
    );
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(textos
        .join(" ")
        .contains("Referência da Pergunta 1 [p. 53]"));
}

#[test]
fn verificar_resposta_vazia_mostra_validacao_e_nao_registra() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let verificar = geo.perguntas[1]
        .botao_verificar
        .expect("botão Verificar resposta");
    tela.ultima_acao = None;
    clicar(&mut tela, &ctx, verificar.center());

    assert_eq!(tela.perguntas[1].estado, EstadoPergunta::Ativa);
    assert_eq!(tela.respondidas(), 1);
    assert_eq!(tela.progresso_label(), "1 de 3 respondidas");
    assert!(
        tela.estado_local
            .respostas
            .values()
            .all(|resposta| !resposta.verificada
                || resposta.texto_usuario != "")
    );
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("Escreva sua resposta antes de verificar"),
        "validação discreta deveria aparecer: {unido}"
    );
}

#[test]
fn revelar_gabarito_exibe_conteudo_sem_marcar_como_respondida() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let revelar = geo.perguntas[1]
        .botao_revelar
        .expect("botão Revelar gabarito");
    clicar(&mut tela, &ctx, revelar.center());

    assert!(tela.perguntas[1].gabarito_revelado);
    assert_eq!(tela.perguntas[1].estado, EstadoPergunta::Ativa);
    assert_eq!(tela.respondidas(), 1);
    assert_eq!(tela.progresso_label(), "1 de 3 respondidas");
    assert!(
        tela.estado_local
            .respostas
            .values()
            .any(|resposta| resposta.gabarito_revelado && !resposta.verificada),
        "gabarito revelado deveria ser persistido sem verificar a resposta"
    );

    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("Gabarito"),
        "bloco de gabarito deveria aparecer: {unido}"
    );
    assert!(
        unido.contains("Implicit architectural characteristics are rarely specified"),
        "texto de referência do gabarito deveria aparecer: {unido}"
    );
    assert!(
        !unido.contains("2 de 3 respondidas"),
        "revelar gabarito não pode incrementar respondidas"
    );
}

#[test]
fn verificar_resposta_valida_atualiza_progresso_e_estado() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let textarea = geo.perguntas[1].textarea.expect("textarea ativa");
    clicar(&mut tela, &ctx, textarea.center());

    let resposta = "Características implícitas não aparecem nos requisitos, mas são vitais para disponibilidade e segurança.";
    let _ = executar(&mut tela, &ctx, vec![Event::Text(resposta.to_string())]);
    assert_eq!(tela.perguntas[1].resposta, resposta);

    let geo = tela.geometria();
    let verificar = geo.perguntas[1]
        .botao_verificar
        .expect("botão Verificar resposta");
    clicar(&mut tela, &ctx, verificar.center());

    assert_eq!(tela.perguntas[1].estado, EstadoPergunta::Respondida);
    assert_eq!(tela.perguntas[1].resposta, resposta);
    assert_eq!(tela.respondidas(), 2);
    assert_eq!(tela.progresso_label(), "2 de 3 respondidas");
    assert!(tela.perguntas[1]
        .feedback
        .as_deref()
        .unwrap_or_default()
        .contains("Acerto central:"));
    let ativas: Vec<usize> = tela
        .perguntas
        .iter()
        .enumerate()
        .filter(|(_, pergunta)| pergunta.estado == EstadoPergunta::Ativa)
        .map(|(indice, _)| indice)
        .collect();
    assert_eq!(ativas, vec![2], "próxima pergunta pendente deve assumir");
    let chave = format!(
        "{}::{}::{}",
        tela.livro_slug, tela.capitulo_id, tela.perguntas[1].hash_enunciado
    );
    let salva = tela
        .estado_local
        .respostas
        .get(&chave)
        .expect("resposta persistida no estado local");
    assert!(salva.verificada);
    assert_eq!(salva.texto_usuario, resposta);

    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("2 de 3 respondidas"));
    assert!(unido.contains("Características implícitas não aparecem nos requisitos"));
}

#[test]
fn chip_pagina_sincroniza_pdf_sem_revelar_gabarito() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_proxima_pagina.center());
    assert_eq!(tela.pdf.pagina_atual, 66);

    let geo = tela.geometria();
    let chip = geo.perguntas[1].chip_pagina.expect("chip p. 51 ⇄");
    tela.ultima_acao = None;
    clicar(&mut tela, &ctx, chip.center());

    assert_eq!(tela.pdf.pagina_atual, 65);
    assert_eq!(tela.pdf.pagina_impressa, 51);
    assert!(tela.pdf.mostrar_destaque);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoFixacao::SincronizarPdf {
            pergunta: 1,
            pagina_impressa: 51,
            pagina_pdf: 65,
        })
    );
    assert!(!tela.perguntas[1].gabarito_revelado);
    assert_eq!(tela.perguntas[1].estado, EstadoPergunta::Ativa);
    assert_eq!(tela.progresso_label(), "1 de 3 respondidas");
    assert!(tela.estado_local.respostas.values().all(|r| !r.verificada || r.texto_usuario != ""));

    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("65 / 422"));
    assert!(unido.contains("Referência da Pergunta 2 [p. 51]"));
    assert!(!unido.contains("Gabarito"));
}

#[test]
fn dados_reais_de_relatorio_estado_e_motor_pdf() {
    let md = r#"# Cap. 4 — Características Arquiteturais

## Ideia central

Arquitetura é sobre trade-offs entre características.

## Perguntas de fixação

1. Pergunta um sobre trade-offs? (p. 20)
   - resposta: trade-offs escolhem qual característica priorizar
2. Pergunta dois sobre características implícitas? (p. 30)
   - resposta: características implícitas não aparecem nos requisitos
3. Pergunta três sobre fitness functions? (p. 40)
   - resposta: fitness functions automatizam a verificação estrutural
"#;
    let relatorio: RelatorioCapitulo = parse_relatorio(md, Some(14));
    assert_eq!(relatorio.perguntas.len(), 3);
    assert_eq!(relatorio.perguntas[1].citacao.as_ref().unwrap().pagina_pdf_inicio, Some(44));

    let mut estado = EstadoLocal::default();
    estado::registrar_resposta(
        &mut estado,
        "livro-teste",
        "04",
        &relatorio.perguntas[0].enunciado,
        "Trade-offs escolhem qual característica priorizar em cada decisão.",
    )
    .expect("registrar resposta da pergunta 1");

    let motor = Arc::new(MotorFake::novo(100));
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &estado,
        "Livro Teste",
        "livro-teste",
        "04",
    )
    .com_motor(motor.clone());

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("Livro Teste"));
    assert!(unido.contains("1 de 3 respondidas"));
    assert!(unido.contains("Pergunta um sobre trade-offs?"));
    assert!(unido.contains("Pergunta dois sobre características implícitas?"));
    assert_eq!(tela.perguntas[0].estado, EstadoPergunta::Respondida);
    assert!(tela.perguntas[0]
        .feedback
        .as_deref()
        .unwrap_or_default()
        .contains("Acerto central:"));
    assert_eq!(tela.perguntas[1].estado, EstadoPergunta::Ativa);
    assert_eq!(tela.pdf.total_paginas, 100);
    assert_eq!(tela.pdf.pagina_atual, 44);
    assert!(
        motor.chamadas.lock().unwrap().contains(&44),
        "motor deveria renderizar a folha sincronizada da pergunta ativa"
    );

    let geo = tela.geometria();
    let chip_q3 = geo.perguntas[2].chip_pagina.expect("chip p. 40");
    clicar(&mut tela, &ctx, chip_q3.center());
    assert_eq!(tela.pdf.pagina_atual, 54);
    assert!(
        motor.chamadas.lock().unwrap().contains(&54),
        "clique no chip deveria pedir ao motor a folha correspondente"
    );

    let geo = tela.geometria();
    let revelar_q2 = geo.perguntas[1].botao_revelar.expect("revelar gabarito");
    clicar(&mut tela, &ctx, revelar_q2.center());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("características implícitas não aparecem nos requisitos"),
        "pontos de gabarito reais deveriam aparecer: {unido}"
    );
    assert_eq!(tela.progresso_label(), "1 de 3 respondidas");
}

#[test]
fn relatorio_sem_perguntas_mostra_estado_vazio_e_volta_para_leitura() {
    let relatorio = RelatorioCapitulo {
        titulo: "Cap. 9 — Sem perguntas".to_string(),
        numero: Some(9),
        prioridade: None,
        offset_pdf: None,
        blocos: Vec::new(),
        perguntas: Vec::new(),
    };
    let mut tela = TelaFixacao::de_relatorio(&relatorio, &EstadoLocal::default());

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        unido.contains("Este capítulo ainda não tem perguntas de fixação"),
        "estado vazio deveria explicar a ausência: {unido}"
    );
    assert!(unido.contains("Voltar à Leitura"));

    let geo = tela.geometria();
    let link = geo
        .link_voltar_leitura
        .expect("link para voltar à aba Leitura");
    tela.ultima_acao = None;
    clicar(&mut tela, &ctx, link.center());
    assert_eq!(tela.ultima_acao, Some(AcaoFixacao::VoltarParaLeitura));
}

#[test]
fn captura_04_fixacao_pdf_1440x900_com_dados_da_fixture() {
    let caminho = PathBuf::from(".capturas").join("04-fixacao-pdf.png");
    let _ = fs::remove_file(&caminho);
    let mut tela = TelaFixacao::da_fixture();
    captura::capturar_1440x900(&caminho, |ctx| tela.mostrar(ctx))
        .expect("captura 04-fixacao-pdf deveria salvar o PNG");

    let metadados = fs::metadata(&caminho).expect("PNG deveria existir");
    assert!(metadados.len() > 20_000, "PNG deveria ter conteúdo real");

    let imagem = image::open(&caminho)
        .expect("PNG 04-fixacao-pdf deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let pixel = |x: u32, y: u32| imagem.get_pixel(x, y).0;
    assert_eq!(pixel(500, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(100, 860), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(219, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(500, 880), [0xFA, 0xF8, 0xF5, 0xFF]);
    assert_eq!(pixel(900, 860), [0xEC, 0xE8, 0xDF, 0xFF]);
    assert_eq!(pixel(600, 39), [0xE2, 0xDD, 0xD3, 0xFF]);

    let geo = tela.geometria();
    let folha = geo.folha_pdf;
    assert_eq!(
        pixel((folha.left() + 12.0) as u32, (folha.center().y) as u32),
        [0xFF, 0xFF, 0xFF, 0xFF],
        "folha do PDF deveria ser branca"
    );

    let mut pixels_acento_verificar = 0usize;
    let verificar = geo.perguntas[1].botao_verificar.unwrap();
    for y in verificar.top() as u32..verificar.bottom() as u32 {
        for x in verificar.left() as u32..verificar.right() as u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_acento_verificar += 1;
            }
        }
    }
    assert!(
        pixels_acento_verificar > 500,
        "botão primário Verificar resposta deveria ser #B84A27 ({pixels_acento_verificar})"
    );

    let mut pixels_chip_ativo = 0usize;
    let chip = geo.perguntas[1].chip_pagina.unwrap();
    for y in chip.top() as u32..chip.bottom() as u32 {
        for x in chip.left() as u32..chip.right() as u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_chip_ativo += 1;
            }
        }
    }
    assert!(
        pixels_chip_ativo > 100,
        "chip ativo p. 51 ⇄ deveria usar #B84A27 ({pixels_chip_ativo})"
    );

    let mut pixels_destaque = 0usize;
    for y in folha.top() as u32..folha.bottom() as u32 {
        for x in folha.left() as u32..folha.right() as u32 {
            let [r, g, b, _] = pixel(x, y);
            if r > 235 && g > 220 && b < 210 && r > b + 20 {
                pixels_destaque += 1;
            }
        }
    }
    assert!(
        pixels_destaque > 500,
        "trecho destacado no PDF deveria aparecer ({pixels_destaque})"
    );
}
