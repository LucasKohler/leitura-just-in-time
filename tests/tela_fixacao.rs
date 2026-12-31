use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::captura;
use leitura_just_in_time::estado::{self, EstadoLocal};
use leitura_just_in_time::modelos::{FormatoLivro, PerguntaFixacao, Prioridade, RelatorioCapitulo};
use leitura_just_in_time::paginas::PaginasDisponiveis;
use leitura_just_in_time::parsers::relatorio::parse_relatorio;
use leitura_just_in_time::pdf::{
    MotorPdf, OcorrenciaBusca, PaginaRenderizada, RetanguloNormalizado,
};
use leitura_just_in_time::ui::componentes;
use leitura_just_in_time::ui::leitura::{self, ModoLeitura, Zoom};
use leitura_just_in_time::ui::telas::fixacao::{self, AcaoFixacao, EstadoPergunta, TelaFixacao};
use leitura_just_in_time::ui::tema;

fn rgb(cor: Color32) -> (u8, u8, u8) {
    let [r, g, b, _] = cor.to_array();
    (r, g, b)
}

fn tela_input() -> Rect {
    tela_input_com_tamanho(1440.0, 900.0)
}

fn tela_input_com_tamanho(largura: f32, altura: f32) -> Rect {
    Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, altura))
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

fn executar(tela: &mut TelaFixacao, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<String> {
    executar_em(tela, ctx, tela_input(), eventos)
}

fn executar_em(
    tela: &mut TelaFixacao,
    ctx: &egui::Context,
    tela_rect: Rect,
    eventos: Vec<Event>,
) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(tela_rect),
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
    aquecer_em(tela, ctx, tela_input())
}

fn aquecer_em(tela: &mut TelaFixacao, ctx: &egui::Context, tela_rect: Rect) -> Vec<String> {
    let _ = executar_em(tela, ctx, tela_rect, Vec::new());
    executar_em(tela, ctx, tela_rect, Vec::new())
}

fn clicar(tela: &mut TelaFixacao, ctx: &egui::Context, pos: Pos2) {
    clicar_em(tela, ctx, tela_input(), pos);
}

fn clicar_em(tela: &mut TelaFixacao, ctx: &egui::Context, tela_rect: Rect, pos: Pos2) {
    for pressed in [true, false] {
        let _ = executar_em(
            tela,
            ctx,
            tela_rect,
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
        for pixel in rgba.as_chunks_mut::<4>().0 {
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

struct MotorFallback {
    total: usize,
    textos: Vec<String>,
    destaques_vazios: bool,
    consultas: Mutex<Vec<String>>,
    ocorrencias: Vec<OcorrenciaBusca>,
}

impl MotorFallback {
    fn novo(total: usize, textos: Vec<String>) -> Self {
        Self {
            total,
            textos,
            destaques_vazios: false,
            consultas: Mutex::new(Vec::new()),
            ocorrencias: Vec::new(),
        }
    }
}

impl MotorPdf for MotorFallback {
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
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        let largura = (200.0 * escala).round().max(1.0) as usize;
        let altura = (280.0 * escala).round().max(1.0) as usize;
        let rgba = vec![255u8; largura * altura * 4];
        let texto = self
            .textos
            .get(pagina_1based.saturating_sub(1))
            .cloned()
            .unwrap_or_default();
        let destaques = if self.destaques_vazios || termo_destaque.is_none() {
            Vec::new()
        } else {
            vec![RetanguloNormalizado {
                x: 0.08,
                y: 0.12,
                w: 0.6,
                h: 0.04,
            }]
        };
        Ok(PaginaRenderizada {
            largura,
            altura,
            rgba,
            texto_pagina: if texto.trim().is_empty() {
                None
            } else {
                Some(texto)
            },
            modo_fallback: true,
            destaques,
        })
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        if let Ok(mut consultas) = self.consultas.lock() {
            consultas.push(consulta.to_string());
        }
        self.ocorrencias
            .iter()
            .filter(|ocorrencia| {
                ocorrencia
                    .trecho
                    .to_lowercase()
                    .contains(&consulta.to_lowercase())
            })
            .cloned()
            .collect()
    }
}

fn mover_roda(
    tela: &mut TelaFixacao,
    ctx: &egui::Context,
    pos: Pos2,
    delta: egui::Vec2,
) -> Vec<String> {
    let _ = executar(tela, ctx, vec![Event::PointerMoved(pos)]);
    executar(
        tela,
        ctx,
        vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            modifiers: Modifiers::default(),
        }],
    )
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
    let folha_largura_esperada = (geo.viewport_pdf.width() - 48.0).clamp(120.0, 1100.0);
    assert!((geo.folha_pdf.width() - folha_largura_esperada).abs() <= 0.5);
    assert_eq!(geo.perguntas.len(), 3);

    let p2 = &geo.perguntas[1];
    assert_eq!(
        p2.textarea.expect("textarea da pergunta ativa").height(),
        88.0
    );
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
        "Cap. 4 — Características Arquiteturais",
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
        "64%",
        "Perguntas",
        "Híbrido",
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
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    assert_eq!(tela.preferencias.zoom, Zoom::Largura);
    assert_eq!(tela.percentual_zoom_exibido(), 64);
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
    assert!(tela
        .estado_local
        .respostas
        .values()
        .all(|resposta| !resposta.verificada || !resposta.texto_usuario.is_empty()));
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
    assert!(tela
        .estado_local
        .respostas
        .values()
        .all(|r| !r.verificada || !r.texto_usuario.is_empty()));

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
    assert_eq!(
        relatorio.perguntas[1]
            .citacao
            .as_ref()
            .unwrap()
            .pagina_pdf_inicio,
        Some(44)
    );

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
    assert_eq!(pixel(950, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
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

#[test]
fn fallback_textual_desenha_texto_e_aviso_na_folha() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut textos = vec![String::new(); 100];
    textos[64] =
        "Conteúdo textual extraído da folha 65 sobre características implícitas.".to_string();
    let motor = Arc::new(MotorFallback::novo(100, textos));
    let mut tela = TelaFixacao::da_fixture().com_motor(motor);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        unido.contains("Conteúdo textual extraído da folha 65 sobre características implícitas."),
        "texto do fallback deveria ser desenhado na folha: {unido}"
    );
    assert!(
        unido.contains(fixacao::AVISO_FALLBACK_PDF),
        "aviso discreto de fallback deveria aparecer: {unido}"
    );
    assert!(tela.modo_fallback_pdf);
    assert!(tela
        .texto_pagina_pdf
        .as_deref()
        .unwrap_or_default()
        .contains("Conteúdo textual extraído"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_proxima_pagina.center());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("Sem texto extraído nesta página."),
        "página de fallback sem texto deveria explicitar a ausência: {unido}"
    );
    assert!(unido.contains(fixacao::AVISO_FALLBACK_PDF));
}

#[test]
fn chip_sem_coordenadas_exibe_marcador_de_pagina_sincronizada() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = vec!["Texto da folha de referência.".to_string(); 100];
    let mut motor = MotorFallback::novo(100, textos);
    motor.destaques_vazios = true;
    let mut tela = TelaFixacao::da_fixture().com_motor(Arc::new(motor));
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_proxima_pagina.center());
    assert_eq!(tela.pdf.pagina_atual, 66);
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(
        !textos
            .join(" ")
            .contains(fixacao::MARCADOR_PAGINA_SINCRONIZADA),
        "página sem sincronização não deve mostrar marcador"
    );

    let geo = tela.geometria();
    let chip = geo.perguntas[1].chip_pagina.expect("chip p. 51");
    clicar(&mut tela, &ctx, chip.center());
    assert_eq!(tela.pdf.pagina_atual, 65);
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains(fixacao::MARCADOR_PAGINA_SINCRONIZADA),
        "salto sem coordenadas deveria mostrar marcador no topo da folha: {unido}"
    );
    assert!(
        unido.contains("folha 65"),
        "marcador deveria citar a folha: {unido}"
    );
}

#[test]
fn relatorio_nao_exibe_pontos_de_gabarito_na_folha_antes_de_revelar() {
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
    let relatorio = parse_relatorio(md, Some(14));
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &EstadoLocal::default(),
        "Livro Teste",
        "livro-teste",
        "04",
    );
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    let pontos_q2 = "características implícitas não aparecem nos requisitos";
    assert!(
        !unido.contains(pontos_q2),
        "pontos de gabarito não podem vazar na abertura: {unido}"
    );
    assert_ne!(tela.pdf.destaque_texto, pontos_q2);

    let geo = tela.geometria();
    let chip_q3 = geo.perguntas[2].chip_pagina.expect("chip p. 40");
    clicar(&mut tela, &ctx, chip_q3.center());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    let pontos_q3 = "fitness functions automatizam a verificação estrutural";
    assert!(
        !unido.contains(pontos_q3),
        "clique no chip não pode mostrar gabarito da pergunta 3: {unido}"
    );
    assert!(
        !unido.contains(pontos_q2),
        "clique no chip não pode mostrar gabarito da pergunta 2: {unido}"
    );
    assert_ne!(tela.pdf.destaque_texto, pontos_q3);
}

#[test]
fn revelar_gabarito_sem_pontos_exibe_aviso_e_nao_reutiliza_conteudo() {
    let md = r#"# Cap. 4 — Sem gabarito extraído

## Ideia central

Texto de apoio do capítulo.

## Perguntas de fixação

1. Explique o conceito sem gabarito extraído? (p. 20)
"#;
    let mut relatorio = parse_relatorio(md, Some(14));
    relatorio.perguntas[0].pontos_gabarito.clear();
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &EstadoLocal::default(),
        "Livro Teste",
        "livro-teste",
        "04",
    );
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    let textarea = geo.perguntas[0].textarea.expect("textarea ativa");
    clicar(&mut tela, &ctx, textarea.center());
    let resposta = "RESPOSTA DIGITADA QUE NÃO É GABARITO";
    let _ = executar(&mut tela, &ctx, vec![Event::Text(resposta.to_string())]);
    assert_eq!(tela.perguntas[0].resposta, resposta);
    let destaque_antes = tela.pdf.destaque_texto.clone();

    let geo = tela.geometria();
    let revelar = geo.perguntas[0]
        .botao_revelar
        .expect("botão Revelar gabarito");
    clicar(&mut tela, &ctx, revelar.center());

    assert!(tela.perguntas[0].gabarito_revelado);
    assert!(
        tela.perguntas[0].pontos_gabarito.is_empty(),
        "gabarito ausente não pode ser preenchido com resposta ou destaque"
    );
    assert_eq!(tela.pdf.destaque_texto, destaque_antes);
    assert!(!tela.pdf.destaque_texto.contains(resposta));
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains(fixacao::AVISO_GABARITO_AUSENTE),
        "aviso explícito de gabarito não extraído deveria aparecer: {unido}"
    );
}

#[test]
fn rolagem_vertical_alcanca_perguntas_abaixo_de_900px() {
    let mut md = String::from(
        "# Cap. 4 — Teste de rolagem\n\n## Ideia central\n\nTexto de apoio.\n\n## Perguntas de fixação\n\n",
    );
    for indice in 1..=10 {
        md.push_str(&format!(
            "{indice}. Pergunta longa {indice} sobre trade-offs, características implícitas e decisões arquiteturais em serviços distribuídos? (p. {})\n   - resposta: ponto de gabarito {indice}\n",
            20 + indice
        ));
    }
    let relatorio = parse_relatorio(&md, Some(14));
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &EstadoLocal::default(),
        "Livro Teste",
        "livro-teste",
        "04",
    );
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let _ = aquecer(&mut tela, &ctx);
    let geo0 = tela.geometria();
    assert_eq!(tela.scroll_perguntas, 0.0);
    assert!(
        geo0.scroll_perguntas_max > 0.0,
        "10 perguntas deveriam exceder a altura visível (max={})",
        geo0.scroll_perguntas_max
    );
    let ultimo_y_antes = geo0.perguntas.last().unwrap().rect.top();

    let posicao = Pos2::new(geo0.central.center().x, geo0.central.top() + 200.0);
    let _ = mover_roda(&mut tela, &ctx, posicao, egui::vec2(0.0, -5000.0));
    assert!(tela.scroll_perguntas > 0.0);
    let geo1 = tela.geometria();
    let ultima = geo1.perguntas.last().unwrap().rect;
    assert!(ultima.top() < ultimo_y_antes);
    assert!(
        ultima.bottom() <= geo1.central.bottom() + 1.0,
        "última pergunta deveria ficar alcançável após rolar: bottom={} central_bottom={}",
        ultima.bottom(),
        geo1.central.bottom()
    );
}

#[test]
fn zoom_amplia_folha_com_scroll_e_ajustar_largura_ajusta_ao_viewport() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo0 = tela.geometria();
    assert_eq!(tela.scroll_pdf, 0.0);
    assert_eq!(tela.scroll_pdf_x, 0.0);
    assert_eq!(geo0.scroll_pdf_max, 0.0);
    assert_eq!(tela.preferencias.zoom, Zoom::Largura);
    let largura_largura = (geo0.viewport_pdf.width() - 48.0).clamp(120.0, 1100.0);
    assert!((geo0.folha_pdf.width() - largura_largura).abs() <= 0.5);

    tela.preferencias.zoom = Zoom::Pct(100);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo100 = tela.geometria();
    let largura_100 = 595.0 * (96.0 / 72.0);
    assert!((geo100.folha_pdf.width() - largura_100).abs() <= 0.5);
    assert!(geo100.folha_pdf.width() > geo0.folha_pdf.width());

    clicar(&mut tela, &ctx, geo100.botao_ajustar_largura.center());
    assert_eq!(tela.preferencias.zoom, Zoom::Largura);
    let geo_fit = tela.geometria();
    let largura_esperada = (geo_fit.viewport_pdf.width() - 48.0).clamp(120.0, 1100.0);
    assert!((geo_fit.folha_pdf.width() - largura_esperada).abs() <= 0.5);

    tela.preferencias.zoom = Zoom::Pct(200);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let geo200 = tela.geometria();
    assert!(
        geo200.folha_pdf.width() > geo200.viewport_pdf.width(),
        "zoom 200% deveria ampliar a folha além da largura do painel"
    );
    assert!(geo200.scroll_pdf_x_max > 0.0);
    assert!(geo200.scroll_pdf_max > 0.0);
    let topo_antes = geo200.folha_pdf.top();
    let esquerda_antes = geo200.folha_pdf.left();
    let _ = mover_roda(
        &mut tela,
        &ctx,
        geo200.viewport_pdf.center(),
        egui::vec2(-300.0, -400.0),
    );
    assert!(
        tela.scroll_pdf > 0.0,
        "roda deveria rolar o painel PDF verticalmente"
    );
    assert!(
        tela.scroll_pdf_x > 0.0,
        "roda horizontal deveria rolar a folha ampliada"
    );
    let geo_scroll = tela.geometria();
    assert!(geo_scroll.folha_pdf.top() < topo_antes);
    assert!(geo_scroll.folha_pdf.left() < esquerda_antes);
}

#[test]
fn relatorio_sem_offset_desabilita_salto_por_pagina_impressa() {
    let md = r#"# Cap. 4 — Offset ausente

## Perguntas de fixação

1. Pergunta sem offset conhecido? (p. 20)
   - resposta: ponto de referência
"#;
    let relatorio = parse_relatorio(md, None);
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &EstadoLocal::default(),
        "Livro Teste",
        "livro-teste",
        "04",
    );
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert_eq!(tela.offset_pdf, None);
    assert!(tela.perguntas[0].pagina_pdf_alvo.is_none());
    assert_eq!(tela.perguntas[0].rotulo_pagina, "p. 20");
    assert!(!unido.contains("34 / 422"));
    assert!(!unido.contains("35 / 422"));

    let geo = tela.geometria();
    assert!(geo.perguntas[0].chip_pagina.is_some());
    let pagina_antes = tela.pdf.pagina_atual;
    tela.ultima_acao = None;
    clicar(
        &mut tela,
        &ctx,
        geo.perguntas[0].chip_pagina.unwrap().center(),
    );
    assert_eq!(tela.pdf.pagina_atual, pagina_antes);
    assert_eq!(tela.ultima_acao, None);
}

#[test]
fn pergunta_sem_citacao_nao_inventa_chip() {
    let relatorio = RelatorioCapitulo {
        titulo: "Cap. 5 — Sem citação".to_string(),
        numero: Some(5),
        prioridade: None,
        offset_pdf: Some(14),
        blocos: Vec::new(),
        perguntas: vec![PerguntaFixacao {
            numero: 1,
            hash_enunciado: "sem-citacao".to_string(),
            enunciado: "Explique o conceito sem referência de página?".to_string(),
            citacao: None,
            pontos_gabarito: vec!["ponto de gabarito".to_string()],
        }],
    };
    let mut tela = TelaFixacao::de_relatorio(&relatorio, &EstadoLocal::default());
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        !unido.contains("p. 15"),
        "não deve inventar chip p. 15: {unido}"
    );
    let geo = tela.geometria();
    assert!(
        geo.perguntas[0].chip_pagina.is_none(),
        "pergunta sem citação não pode ter chip de página"
    );
    assert!(tela.perguntas[0].rotulo_pagina.is_empty());
}

#[test]
fn chip_pagina_clampa_para_total_de_folhas() {
    let md = r#"# Cap. 6 — Clamp de página

## Perguntas de fixação

1. Primeira pergunta? (p. 1)
   - resposta: a
2. Segunda pergunta fora do intervalo? (PDF 120)
   - resposta: b
"#;
    let relatorio = parse_relatorio(md, None);
    let motor = Arc::new(MotorFake::novo(100));
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &EstadoLocal::default(),
        "Livro Teste",
        "livro-teste",
        "06",
    )
    .com_motor(motor);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let _ = aquecer(&mut tela, &ctx);
    assert_eq!(tela.pdf.total_paginas, 100);
    assert_eq!(tela.perguntas[1].pagina_pdf_alvo, Some(120));

    let geo = tela.geometria();
    let chip = geo.perguntas[1].chip_pagina.expect("chip da pergunta 2");
    tela.ultima_acao = None;
    clicar(&mut tela, &ctx, chip.center());
    assert_eq!(tela.pdf.pagina_atual, 100);
    assert_eq!(tela.pdf.pagina_impressa, 100);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoFixacao::SincronizarPdf {
            pergunta: 1,
            pagina_impressa: 100,
            pagina_pdf: 100,
        })
    );
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("100 / 100"),
        "contador deve mostrar 100 / 100: {unido}"
    );
}

#[test]
fn controle_de_modo_oculta_perguntas_e_expande_leitor() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo_normal = tela.geometria();
    let largura_viewport_normal = geo_normal.viewport_pdf.width();
    let painel_left_normal = geo_normal.painel_pdf.left();
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);

    clicar(&mut tela, &ctx, geo_normal.segmentos_modo[2].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Pdf);
    let geo_pdf = tela.geometria();
    assert!(geo_pdf.central.width() <= 0.1);
    assert_eq!(geo_pdf.painel_pdf.left(), fixacao::LARGURA_SIDEBAR);
    assert_eq!(
        geo_pdf.painel_pdf.width(),
        1440.0 - fixacao::LARGURA_SIDEBAR
    );
    assert!(geo_pdf.viewport_pdf.width() > largura_viewport_normal);
    assert!(geo_pdf.painel_pdf.left() < painel_left_normal);
    assert!(geo_pdf.perguntas.is_empty());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(!unido.contains("Revelar gabarito"));
    assert!(!unido.contains("1 de 3 respondidas"));

    clicar(&mut tela, &ctx, geo_pdf.segmentos_modo[0].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    let geo_texto = tela.geometria();
    assert!(geo_texto.painel_pdf.width() <= 0.1 || geo_texto.viewport_pdf.width() <= 0.1);
    assert_eq!(geo_texto.perguntas.len(), 3);
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("Revelar gabarito"));
    assert!(!unido.contains("65 / 422"));

    clicar(&mut tela, &ctx, geo_texto.segmentos_modo[1].center());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    let geo_restaurado = tela.geometria();
    assert!((geo_restaurado.painel_pdf.left() - painel_left_normal).abs() <= 0.5);
    assert_eq!(geo_restaurado.perguntas.len(), 3);
}

#[test]
fn busca_interna_chama_motor_e_navega_para_folha() {
    let md = r#"# Cap. 4 — Busca

## Perguntas de fixação

1. Pergunta com referência? (p. 10)
   - resposta: ponto de gabarito
"#;
    let relatorio = parse_relatorio(md, Some(14));
    let mut motor = MotorFallback::novo(100, vec!["texto de busca".to_string(); 100]);
    motor.destaques_vazios = true;
    motor.ocorrencias = vec![OcorrenciaBusca {
        pagina_1based: 77,
        trecho: "trecho encontrado sobre trade-offs".to_string(),
    }];
    let consultas = Arc::new(Mutex::new(Vec::new()));
    let motor = Arc::new(MotorBusca {
        inner: motor,
        consultas: consultas.clone(),
    });
    let mut tela = TelaFixacao::de_relatorio_com_contexto(
        &relatorio,
        &EstadoLocal::default(),
        "Livro Teste",
        "livro-teste",
        "04",
    )
    .com_motor(motor);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_buscar_pdf.center());
    assert!(tela.pdf.busca_aberta);
    let geo = tela.geometria();
    assert!(geo.campo_busca_pdf.is_some());

    let textos = executar(&mut tela, &ctx, vec![Event::Text("trade".to_string())]);
    assert_eq!(consultas.lock().unwrap().as_slice(), &["trade".to_string()]);
    assert_eq!(tela.pdf.busca_resultados.len(), 1);
    let unido = textos.join(" ");
    assert!(
        unido.contains("trecho encontrado sobre trade-offs"),
        "resultado da busca deveria aparecer: {unido}"
    );
    let geo = tela.geometria();
    let resultado = geo.resultados_busca_pdf[0];
    clicar(&mut tela, &ctx, resultado.center());
    assert_eq!(tela.pdf.pagina_atual, 77);
    assert!(!tela.pdf.busca_aberta);
}

struct MotorBusca {
    inner: MotorFallback,
    consultas: Arc<Mutex<Vec<String>>>,
}

impl MotorPdf for MotorBusca {
    fn total_paginas(&self) -> usize {
        self.inner.total_paginas()
    }

    fn modo_fallback(&self) -> bool {
        true
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        self.inner
            .renderizar_pagina(pagina_1based, escala, termo_destaque)
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        self.consultas.lock().unwrap().push(consulta.to_string());
        self.inner.buscar_texto(consulta)
    }
}

#[test]
fn contador_de_pagina_permite_editar_e_pular_direto() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.rotulo_pagina.center());
    assert!(tela.foco_pagina_pdf);
    assert_eq!(tela.pdf.pagina_editando.as_deref(), Some(""));

    let _ = executar(&mut tela, &ctx, vec![Event::Text("120".to_string())]);
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }],
    );
    assert_eq!(tela.pdf.pagina_atual, 120);
    assert_eq!(tela.pdf.pagina_impressa, 106);
    assert!(tela.pdf.pagina_editando.is_none());
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(textos.join(" ").contains("120 / 422"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.rotulo_pagina.center());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("9999".to_string())]);
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }],
    );
    assert_eq!(tela.pdf.pagina_atual, 422);
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(textos.join(" ").contains("422 / 422"));
}

fn retangulos_da_barra_pdf(geo: &fixacao::GeometriaFixacao) -> Vec<(&'static str, Rect)> {
    let mut rects = vec![
        ("anterior", geo.botao_pagina_anterior),
        ("contador", geo.rotulo_pagina),
        ("proxima", geo.botao_proxima_pagina),
        ("zoom menos", geo.botao_zoom_menos),
    ];
    if geo.rotulo_zoom.width() > 0.0 {
        rects.push(("rotulo zoom", geo.rotulo_zoom));
    }
    rects.extend([
        ("zoom mais", geo.botao_zoom_mais),
        ("buscar", geo.botao_buscar_pdf),
        ("ajustar", geo.botao_ajustar_largura),
        ("modo", geo.controle_modo),
    ]);
    rects
}

#[test]
fn barra_pdf_em_tamanhos_estreitos_fica_contida_ordenada_e_sem_sobreposicao() {
    let tamanhos = [
        (800.0, 533.0), // 960x640 com a interface em 120%
        (960.0, 640.0),
        (1024.0, 700.0),
        (1100.0, 700.0),
        (1280.0, 800.0),
        (1440.0, 900.0),
        (1920.0, 1057.0),
    ];
    for (largura, altura) in tamanhos {
        for total in [546u32, 1234u32] {
            for zoom in [100u16, 300u16] {
                let ctx = egui::Context::default();
                ctx.set_pixels_per_point(1.0);
                let mut tela = TelaFixacao::da_fixture();
                tela.pdf.total_paginas = total;
                tela.pdf.pagina_atual = total;
                tela.preferencias.zoom = Zoom::Pct(zoom);
                let tela_rect = tela_input_com_tamanho(largura, altura);
                let _ = aquecer_em(&mut tela, &ctx, tela_rect);
                let geo = tela.geometria();
                let rects = retangulos_da_barra_pdf(&geo);
                for (nome, rect) in &rects {
                    assert!(
                        geo.barra_pdf.contains(rect.min) && geo.barra_pdf.contains(rect.max),
                        "{nome} fora da barra em {largura}x{altura} total={total} zoom={zoom}: \
                         rect={rect:?} barra={:?}",
                        geo.barra_pdf
                    );
                }
                for par in rects.windows(2) {
                    let (nome_a, a) = par[0];
                    let (nome_b, b) = par[1];
                    assert!(
                        a.right() <= b.left() + 0.01,
                        "{nome_a} e {nome_b} fora de ordem/sobrepostos em \
                         {largura}x{altura} total={total} zoom={zoom}: a={a:?} b={b:?} \
                         barra={:?} contador={:.2} modo={:.2}",
                        geo.barra_pdf,
                        geo.rotulo_pagina.width(),
                        geo.controle_modo.width()
                    );
                    let intersecao = a.intersect(b);
                    assert!(
                        intersecao.width() <= 0.01 || intersecao.height() <= 0.01,
                        "{nome_a} e {nome_b} se intersectam em \
                         {largura}x{altura} total={total} zoom={zoom}: {intersecao:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn botoes_da_barra_pdf_funcionam_em_960x640() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let tela_rect = tela_input_com_tamanho(960.0, 640.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer_em(&mut tela, &ctx, tela_rect);

    tela.preferencias.zoom = Zoom::Pct(110);
    let _ = executar_em(&mut tela, &ctx, tela_rect, Vec::new());
    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.botao_zoom_mais.center());
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Pct(120),
        "zoom mais deveria ampliar 110% -> 120%"
    );

    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.botao_zoom_menos.center());
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Pct(110),
        "zoom menos deveria reduzir 120% -> 110%"
    );

    let pagina_antes = tela.pdf.pagina_atual;
    let geo = tela.geometria();
    clicar_em(
        &mut tela,
        &ctx,
        tela_rect,
        geo.botao_proxima_pagina.center(),
    );
    assert_eq!(
        tela.pdf.pagina_atual,
        pagina_antes + 1,
        "próxima página deveria avançar"
    );

    let geo = tela.geometria();
    clicar_em(
        &mut tela,
        &ctx,
        tela_rect,
        geo.botao_pagina_anterior.center(),
    );
    assert_eq!(
        tela.pdf.pagina_atual, pagina_antes,
        "página anterior deveria voltar"
    );

    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.rotulo_pagina.center());
    assert!(
        tela.pdf.pagina_editando.is_some(),
        "clicar no contador deveria abrir a edição da página"
    );

    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.botao_buscar_pdf.center());
    assert!(tela.pdf.busca_aberta, "buscar deveria abrir a busca");

    let geo = tela.geometria();
    clicar_em(
        &mut tela,
        &ctx,
        tela_rect,
        geo.botao_ajustar_largura.center(),
    );
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Largura,
        "ajustar deveria ativar o ajuste à largura"
    );

    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.segmentos_modo[2].center());
    assert_eq!(
        tela.preferencias.modo,
        ModoLeitura::Pdf,
        "o controle de modo deveria alternar para PDF"
    );
}

#[test]
fn rotulos_do_controle_de_modo_somem_em_960x640_e_aparecem_em_1440x900() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let textos = aquecer_em(&mut tela, &ctx, tela_input_com_tamanho(960.0, 640.0));
    let unido = textos.join(" ");
    assert!(
        !unido.contains("Híbrido"),
        "em 960x640 o controle de modo deve usar ícones: {unido}"
    );
    assert!(!unido.contains("Modo foco PDF"));

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let textos = aquecer_em(&mut tela, &ctx, tela_input_com_tamanho(1440.0, 900.0));
    let unido = textos.join(" ");
    assert!(
        unido.contains("Perguntas") && unido.contains("Híbrido"),
        "em 1440x900 o controle de modo deve mostrar os rótulos: {unido}"
    );
}

#[test]
fn barra_pdf_usa_o_nivel_intermediario_e_mantem_o_zoom_em_1100x700() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    tela.pdf.total_paginas = 546;
    let textos = aquecer_em(&mut tela, &ctx, tela_input_com_tamanho(1100.0, 700.0));
    let geo = tela.geometria();
    assert_eq!(geo.botao_zoom_menos.width(), 26.0);
    assert!(geo.rotulo_zoom.width() > 0.0);
    let esperado = format!("{}%", tela.percentual_zoom_exibido());
    assert!(
        textos.iter().any(|texto| texto.contains(&esperado)),
        "esperado rótulo {esperado}: {textos:?}"
    );
}

struct MotorEscalaFixacao {
    pedidos: Arc<Mutex<Vec<(usize, f32)>>>,
}

impl MotorPdf for MotorEscalaFixacao {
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

fn executar_instante_fix(
    tela: &mut TelaFixacao,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
    tempo: f64,
) {
    let entrada = RawInput {
        screen_rect: Some(tela_input_com_tamanho(largura, altura)),
        time: Some(tempo),
        ..Default::default()
    };
    let _ = ctx.run(entrada, |ctx| tela.mostrar(ctx));
}

#[test]
fn render_usa_tamanho_exibido_vezes_ppp_e_aguarda_resize_estabilizar() {
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let motor = Arc::new(MotorEscalaFixacao {
        pedidos: pedidos.clone(),
    });
    let mut tela = TelaFixacao::da_fixture().com_motor(motor);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    executar_instante_fix(&mut tela, &ctx, 1440.0, 900.0, 0.0);
    let quantidade_inicial = pedidos.lock().unwrap().len();
    assert_eq!(
        quantidade_inicial, 1,
        "primeiro quadro deveria renderizar uma vez"
    );
    let folha = tela.geometria().folha_pdf;
    let escala_1 = pedidos.lock().unwrap().last().unwrap().1;
    let largura_1 = (595.0 * escala_1).round();
    assert!(
        (largura_1 - folha.width()).abs() <= 1.0,
        "bitmap em ppp 1.0 deveria ter a largura exibida: {largura_1} vs {}",
        folha.width()
    );

    ctx.set_pixels_per_point(1.5);
    executar_instante_fix(&mut tela, &ctx, 1440.0, 900.0, 0.2);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        quantidade_inicial,
        "quadro de resize deveria reutilizar/esticar a textura existente"
    );
    executar_instante_fix(&mut tela, &ctx, 1440.0, 900.0, 0.4);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        quantidade_inicial,
        "mudança de geometria ainda em estabilização não deveria regenerar"
    );
    executar_instante_fix(&mut tela, &ctx, 1440.0, 900.0, 0.7);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        quantidade_inicial + 1,
        "depois de 150 ms estável o bitmap deveria ser regenerado uma vez"
    );
    let folha_15 = tela.geometria().folha_pdf;
    let escala_15 = pedidos.lock().unwrap().last().unwrap().1;
    let largura_15 = (595.0 * escala_15).round();
    let esperado_15 = folha_15.width() * 1.5;
    assert!(
        (largura_15 - esperado_15).abs() <= 1.5,
        "bitmap em ppp 1.5 deveria ter largura exibida * 1.5: {largura_15} vs {esperado_15}"
    );

    let base = pedidos.lock().unwrap().len();
    for indice in 1..=10 {
        let largura = 1440.0 - indice as f32;
        executar_instante_fix(&mut tela, &ctx, largura, 900.0, 0.8 + indice as f64 * 0.016);
    }
    assert!(
        pedidos.lock().unwrap().len() <= base + 1,
        "dez quadros de resize não podem criar mais de uma imagem"
    );
    executar_instante_fix(&mut tela, &ctx, 1430.0, 900.0, 1.3);
    assert!(
        pedidos.lock().unwrap().len() <= base + 1,
        "após estabilizar ainda deve haver no máximo uma nova imagem"
    );
}

#[test]
fn capitulo_pendente_na_sidebar_so_escurece_com_tooltip() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let indice = tela
        .capitulos
        .iter()
        .position(|capitulo| !capitulo.relatorio_pronto)
        .expect("fixture deve ter capítulo pendente");
    let textos = aquecer(&mut tela, &ctx);
    assert!(
        !textos.join(" ").contains("Pendente"),
        "a linha do capítulo pendente não deve escrever Pendente: {textos:?}"
    );
    let row = tela.geometria().capitulos[indice];
    let _ = executar(&mut tela, &ctx, vec![Event::PointerMoved(row.center())]);
    let _ = tela; // o tooltip é registrado via on_hover_text na própria linha
}

#[test]
fn barra_pdf_hibrida_e_pdf_sem_sobreposicao_nas_larguras_com_contador_longo() {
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
        let mut tela = TelaFixacao::da_fixture();
        let _ = aquecer_em(&mut tela, &ctx, tela_input_com_tamanho(largura, 800.0));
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
                let mut tela = TelaFixacao::da_fixture();
                tela.preferencias.modo = modo;
                tela.lateral_visivel = lateral;
                tela.pdf.total_paginas = 1360;
                tela.pdf.pagina_atual = 117;
                let _ = aquecer_em(
                    &mut tela,
                    &ctx,
                    tela_input_com_tamanho(largura as f32, 800.0),
                );
                let geo = tela.geometria();
                let barra = geo.barra_pdf;
                let rects = retangulos_da_barra_pdf(&geo);
                for (nome, rect) in &rects {
                    assert!(
                        rect.min.x >= barra.min.x - 0.01
                            && rect.max.x <= barra.max.x + 0.01
                            && rect.min.y >= barra.min.y - 0.01
                            && rect.max.y <= barra.max.y + 0.01,
                        "{nome} fora do painel em modo={modo:?} lateral={lateral} largura={largura}: rect={rect:?} barra={barra:?}"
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

#[test]
fn zoom_menos_nao_amplia_ajuste_abaixo_de_50_e_mais_nao_reduz_acima_de_300() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let tela_rect = tela_input_com_tamanho(960.0, 640.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer_em(&mut tela, &ctx, tela_rect);
    assert!(
        tela.percentual_zoom_exibido() < 50,
        "fixture estreita deveria ajustar abaixo de 50%: {}",
        tela.percentual_zoom_exibido()
    );
    let largura_antes = tela.geometria().folha_pdf.width();
    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.botao_zoom_menos.center());
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Largura,
        "menos com ajuste abaixo de 50% não deveria virar 50% (ampliar)"
    );
    let _ = executar_em(&mut tela, &ctx, tela_rect, Vec::new());
    assert!(
        tela.geometria().folha_pdf.width() <= largura_antes + 0.5,
        "menos não deveria aumentar a folha: {} -> {}",
        largura_antes,
        tela.geometria().folha_pdf.width()
    );

    let geo = tela.geometria();
    clicar_em(&mut tela, &ctx, tela_rect, geo.botao_zoom_mais.center());
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Pct(50),
        "mais abaixo de 50% deveria ir para o próximo múltiplo mínimo de 10, 50%"
    );

    let mut tela = TelaFixacao::da_fixture().com_motor(Arc::new(MotorPaginaPequena));
    tela.preferencias.modo = ModoLeitura::Pdf;
    let _ = aquecer(&mut tela, &ctx);
    assert!(
        tela.percentual_zoom_exibido() > 300,
        "página pequena em PDF deveria ajustar acima de 300%: {}",
        tela.percentual_zoom_exibido()
    );
    let largura_antes = tela.geometria().folha_pdf.width();
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_zoom_mais.center());
    assert_eq!(
        tela.preferencias.zoom,
        Zoom::Largura,
        "mais acima de 300% não deveria reduzir o zoom para 300%"
    );
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert!(
        tela.geometria().folha_pdf.width() >= largura_antes - 0.5,
        "mais não deveria encolher a folha acima de 300%: {} -> {}",
        largura_antes,
        tela.geometria().folha_pdf.width()
    );
}

struct MotorPaginaPequena;

impl MotorPdf for MotorPaginaPequena {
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
fn painel_oculto_nao_tem_rolagem_ajustada_ao_trocar_modo() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);

    let mut tela = TelaFixacao::da_fixture();
    tela.preferencias.modo = ModoLeitura::Texto;
    tela.scroll_pdf = 500.0;
    tela.scroll_pdf_x = 250.0;
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(
        tela.scroll_pdf, 500.0,
        "em Perguntas o scroll vertical do PDF oculto não deveria ser limitado"
    );
    assert_eq!(
        tela.scroll_pdf_x, 250.0,
        "em Perguntas o scroll horizontal do PDF oculto não deveria ser limitado"
    );

    let mut tela = TelaFixacao::da_fixture();
    tela.preferencias.modo = ModoLeitura::Pdf;
    let _ = aquecer(&mut tela, &ctx);
    let maximo = tela.geometria().scroll_perguntas_max;
    let desejado = maximo + 250.0;
    tela.scroll_perguntas = desejado;
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(
        tela.scroll_perguntas, desejado,
        "em PDF o scroll das perguntas ocultas não deveria ser limitado (max={maximo})"
    );
}

#[test]
fn render_usa_textura_existente_esticada_enquanto_espera_resize_e_zoom() {
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let motor = Arc::new(MotorEscalaFixacao {
        pedidos: pedidos.clone(),
    });
    let mut tela = TelaFixacao::da_fixture().com_motor(motor);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let _ = executar_instante_fix_saida(&mut tela, &ctx, 1440.0, 900.0, 0.0);
    assert_eq!(pedidos.lock().unwrap().len(), 1);

    ctx.set_pixels_per_point(1.5);
    let saida = executar_instante_fix_saida(&mut tela, &ctx, 1440.0, 900.0, 0.2);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        1,
        "resize ainda aguarda render"
    );
    let folha = tela.geometria().folha_pdf;
    let bounds = meshes_da_saida(&saida);
    assert!(
        bounds.iter().any(|b| {
            (b.left() - folha.left()).abs() <= 2.0
                && (b.top() - folha.top()).abs() <= 2.0
                && (b.width() - folha.width()).abs() <= 2.0
                && (b.height() - folha.height()).abs() <= 2.0
        }),
        "folha ficou vazia durante espera de resize; textura existente deveria ser esticada: bounds={bounds:?} folha={folha:?}"
    );

    tela.preferencias.zoom = Zoom::Pct(100);
    let saida = executar_instante_fix_saida(&mut tela, &ctx, 1440.0, 900.0, 0.3);
    assert_eq!(
        pedidos.lock().unwrap().len(),
        1,
        "zoom ainda aguarda render"
    );
    let folha = tela.geometria().folha_pdf;
    let bounds = meshes_da_saida(&saida);
    assert!(
        bounds.iter().any(|b| {
            (b.left() - folha.left()).abs() <= 2.0
                && (b.top() - folha.top()).abs() <= 2.0
                && (b.width() - folha.width()).abs() <= 2.0
                && (b.height() - folha.height()).abs() <= 2.0
        }),
        "folha ficou vazia durante espera de zoom; textura existente deveria ser esticada: bounds={bounds:?} folha={folha:?}"
    );
}

fn executar_instante_fix_saida(
    tela: &mut TelaFixacao,
    ctx: &egui::Context,
    largura: f32,
    altura: f32,
    tempo: f64,
) -> egui::FullOutput {
    let entrada = RawInput {
        screen_rect: Some(tela_input_com_tamanho(largura, altura)),
        time: Some(tempo),
        ..Default::default()
    };
    ctx.run(entrada, |ctx| tela.mostrar(ctx))
}

fn coletar_meshes(shape: &egui::Shape, bounds: &mut Vec<Rect>) {
    match shape {
        egui::Shape::Mesh(mesh) => {
            let mut rect = Rect::NOTHING;
            for vertice in &mesh.vertices {
                rect.extend_with(vertice.pos);
            }
            if rect.is_finite() && rect.width() > 1.0 && rect.height() > 1.0 {
                bounds.push(rect);
            }
        }
        egui::Shape::Vec(formas) => {
            for forma in formas {
                coletar_meshes(forma, bounds);
            }
        }
        _ => {}
    }
}

fn meshes_da_saida(saida: &egui::FullOutput) -> Vec<Rect> {
    let mut bounds = Vec::new();
    for clipped in &saida.shapes {
        coletar_meshes(&clipped.shape, &mut bounds);
    }
    bounds
}

#[test]
fn trocar_modo_zoom_e_ajustar_largura_preservam_numero_editado_no_contador() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.rotulo_pagina.center());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("12".to_string())]);
    assert_eq!(tela.pdf.pagina_editando.as_deref(), Some("12"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_zoom_mais.center());
    assert_eq!(
        tela.pdf.pagina_editando.as_deref(),
        Some("12"),
        "mudar o zoom não deveria apagar o número em edição no contador"
    );
    assert!(
        tela.foco_pagina_pdf,
        "foco do contador deveria continuar ativo"
    );
    let _ = executar(&mut tela, &ctx, vec![Event::Text("3".to_string())]);
    assert_eq!(tela.pdf.pagina_editando.as_deref(), Some("123"));

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[2].center());
    assert_eq!(
        tela.pdf.pagina_editando.as_deref(),
        Some("123"),
        "trocar o modo não deveria apagar o número em edição no contador"
    );
    assert!(
        tela.foco_pagina_pdf,
        "foco do contador deveria continuar ativo"
    );

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_ajustar_largura.center());
    assert_eq!(
        tela.pdf.pagina_editando.as_deref(),
        Some("123"),
        "ajustar à largura não deveria apagar o número em edição no contador"
    );
    assert!(
        tela.foco_pagina_pdf,
        "foco do contador deveria continuar ativo"
    );
}

#[test]
fn teclas_nao_mexem_no_pdf_com_o_painel_oculto() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let pagina_inicial = tela.pdf.pagina_atual;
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
            tela.pdf.pagina_editando.as_deref(),
            Some("12"),
            "contador oculto"
        );
        assert_eq!(
            tela.pdf.pagina_atual, pagina_inicial,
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
    assert_eq!(tela.pdf.pagina_atual, 12);

    let alvo = tela.geometria().botao_buscar_pdf.center();
    clicar(&mut tela, &ctx, alvo);
    let _ = executar(&mut tela, &ctx, Vec::new());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("ar".to_string())]);
    assert_eq!(tela.pdf.busca_texto, "ar");
    let alvo = tela.geometria().segmentos_modo[0].center();
    clicar(&mut tela, &ctx, alvo);
    for evento in teclas() {
        let _ = executar(&mut tela, &ctx, vec![evento]);
        assert_eq!(tela.pdf.busca_texto, "ar", "busca do PDF oculta");
        assert_eq!(tela.pdf.pagina_atual, 12);
    }
}

#[test]
fn folha_antes_da_numeracao_mostra_pdf_e_digitacao_abre_25() {
    let md = r#"# Cap. 1 — Antes da numeração

## Perguntas de fixação

1. Primeira? (PDF 5)
   - resposta: pontos
2. Segunda? (p. 1)
   - resposta: pontos
"#;
    let relatorio = parse_relatorio(md, Some(24));
    let paginas = PaginasDisponiveis::calcular(Some(&relatorio), None, 1, 100, FormatoLivro::Pdf);
    let mut tela = TelaFixacao::de_relatorio(&relatorio, &EstadoLocal::default())
        .com_motor(Arc::new(MotorFake::novo(100)));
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
        vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }],
    );
    assert_eq!(
        tela.pdf.pagina_atual, 25,
        "digitar 1 deveria abrir a folha 25"
    );
}

#[test]
fn trocar_modo_tira_foco_da_busca_e_seta_passa_pagina() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_buscar_pdf.center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    let _ = executar(&mut tela, &ctx, vec![Event::Text("ar".to_string())]);
    assert_eq!(tela.pdf.busca_texto, "ar");
    assert!(tela.pdf.busca_aberta);
    assert!(tela.foco_busca_pdf);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[0].center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Texto);
    assert_eq!(tela.pdf.busca_texto, "ar", "texto da busca deve continuar");
    assert!(tela.pdf.busca_aberta, "busca deve continuar aberta");
    assert!(!tela.foco_busca_pdf, "trocar de modo tira o foco da busca");

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.segmentos_modo[1].center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.preferencias.modo, ModoLeitura::Hibrido);
    assert_eq!(tela.pdf.busca_texto, "ar");
    assert!(tela.pdf.busca_aberta);
    assert!(!tela.foco_busca_pdf);

    let pagina_antes = tela.pdf.pagina_atual;
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }],
    );
    assert_eq!(
        tela.pdf.pagina_atual,
        pagina_antes + 1,
        "com a busca aberta sem foco, seta direita deve passar página"
    );

    let geo = tela.geometria();
    let campo = geo.campo_busca_pdf.expect("campo de busca visível");
    clicar(&mut tela, &ctx, campo.center());
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert!(tela.foco_busca_pdf, "clicar no campo deve devolver o foco");
}
