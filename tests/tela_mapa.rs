use std::fs;
use std::path::PathBuf;

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::biblioteca::{ResumoLivro, StatusLivro};
use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::{FormatoLivro, MapaLivro};
use leitura_just_in_time::paginas::PaginasDisponiveis;
use leitura_just_in_time::parsers::mapa::parse_mapa;
use leitura_just_in_time::parsers::relatorio::parse_relatorio;
use leitura_just_in_time::ui::telas::mapa::{self, AcaoMapa, TelaMapa};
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

fn rolar_roda(tela: &mut TelaMapa, ctx: &egui::Context, pos: Pos2, delta_y: f32) {
    let _ = executar(
        tela,
        ctx,
        vec![
            Event::PointerMoved(pos),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, delta_y),
                modifiers: Modifiers::default(),
            },
        ],
    );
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
                citacao.pagina_pdf_inicio = citacao
                    .pagina_impressa_inicio
                    .map(|pagina| (pagina as i64 + offset as i64).max(1) as u32);
                citacao.pagina_pdf_fim = citacao
                    .pagina_impressa_fim
                    .map(|pagina| (pagina as i64 + offset as i64).max(1) as u32);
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
        assert!(
            unido.contains(rotulo),
            "tabela deveria exibir {rotulo}: {unido}"
        );
    }
    assert_eq!(unido.matches("Relatório pronto").count(), 4);
    assert_eq!(unido.matches("Pendente").count(), 4);

    let geo = tela.geometria();
    let selecionado_antes = tela.capitulo_selecionado;
    clicar(&mut tela, &ctx, geo.linhas[4].center());
    assert_eq!(tela.ultima_acao, None);
    assert_eq!(tela.capitulo_selecionado, selecionado_antes);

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

    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Escape, Modifiers::default())],
    );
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
    let _ = executar(
        &mut tela,
        &ctx,
        vec![tecla(Key::Escape, Modifiers::default())],
    );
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
fn rolagem_navega_tabela_com_muitos_capitulos_e_indice_com_muitos_conceitos() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);

    let mut md = String::from(
        "# Mapa do livro — Livro Longo\n\n**Como achar as páginas no PDF:** a página do PDF é a página impressa + 24.\n\n## 1. Tese central\n\nTese curta.\n\n## 3. Classificação dos capítulos\n\n| Cap. | Título | Páginas | Classe | Arquivo |\n|---|---|---|---|---|\n",
    );
    for numero in 1..=18u32 {
        let inicio = 1 + (numero - 1) * 10;
        let fim = inicio + 9;
        md.push_str(&format!(
            "| {numero} | Capítulo {numero} | {inicio}–{fim} | 🔴 | — |\n"
        ));
    }
    md.push_str("\n## 5. Índice de conceitos\n\n| Conceito | Cap. | Páginas |\n|---|---|---|\n");
    for numero in 1..=24u32 {
        md.push_str(&format!("| Conceito {numero} | 1 | {numero} |\n"));
    }
    let mapa = parse_mapa(&md);
    assert_eq!(mapa.capitulos.len(), 18);
    assert_eq!(mapa.conceitos.len(), 24);
    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "livro-longo",
        "Livro Longo",
        &["Autora Teste"],
        Some(mapa),
    ));
    let _ = aquecer(&mut tela, &ctx);
    let inicial = tela.geometria();
    assert_eq!(inicial.linhas.len(), 18);
    assert_eq!(inicial.conceitos.len(), 24);
    assert_eq!(tela.scroll_capitulos, 0.0);
    assert_eq!(tela.scroll_conceitos, 0.0);
    assert_eq!(
        inicial.linhas[0].top(),
        inicial.cabecalho_tabela.bottom() + 1.0
    );
    assert_eq!(inicial.conceitos[0].top(), 144.0);
    assert!(inicial.max_scroll_capitulos > 0.0);
    assert!(inicial.max_scroll_conceitos > 0.0);
    assert!(inicial.linhas[17].bottom() > inicial.tabela_viewport.bottom());
    assert!(inicial.conceitos[23].bottom() > inicial.conceitos_viewport.bottom());

    // Roda para baixo sobre a tabela: só a tabela rola, e o capítulo 18 fica navegável.
    rolar_roda(&mut tela, &ctx, inicial.tabela_viewport.center(), -600.0);
    let rolada = tela.geometria();
    assert!(tela.scroll_capitulos > 0.0, "roda deveria rolar a tabela");
    assert_eq!(tela.scroll_conceitos, 0.0);
    assert!(rolada.linhas[17].top() >= rolada.tabela_viewport.top() - 0.5);
    assert!(rolada.linhas[17].bottom() <= rolada.tabela_viewport.bottom() + 0.5);
    let centro_ultimo_capitulo = rolada.linhas[17].center();
    clicar(&mut tela, &ctx, centro_ultimo_capitulo);
    assert_eq!(tela.ultima_acao, None);

    // Roda de volta para cima: volta ao topo e não passa do limite.
    rolar_roda(&mut tela, &ctx, inicial.tabela_viewport.center(), 2000.0);
    assert_eq!(tela.scroll_capitulos, 0.0);
    assert_eq!(tela.geometria().linhas[0].top(), inicial.linhas[0].top());

    // Roda para baixo sobre o índice de conceitos: só o índice rola.
    let indice_inicial = tela.geometria();
    rolar_roda(
        &mut tela,
        &ctx,
        indice_inicial.conceitos_viewport.center(),
        -600.0,
    );
    let indice_rolado = tela.geometria();
    assert!(tela.scroll_conceitos > 0.0, "roda deveria rolar o índice");
    assert_eq!(tela.scroll_capitulos, 0.0);
    assert!(indice_rolado.conceitos[23].top() >= indice_rolado.conceitos_viewport.top() - 0.5);
    assert!(
        indice_rolado.conceitos[23].bottom() <= indice_rolado.conceitos_viewport.bottom() + 0.5
    );
    let centro_ultimo_conceito = indice_rolado.conceitos[23].center();
    clicar(&mut tela, &ctx, centro_ultimo_conceito);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Conceito 24".to_string(),
            pagina_pdf: Some(24 + 24),
        })
    );
}

#[test]
fn de_resumo_considera_relatorios_realmente_existentes_no_livro() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let resumo = resumo_com_mapa(
        "arquitetura-limpa",
        "Arquitetura Limpa",
        &["Robert Martin"],
        Some(mapa_de_teste(Some(24))),
    );
    // O mapa cita `01-fundamentos.md` (que não existe) e omite 02/03.
    // A lista real do diretório deve ser a fonte de verdade.
    let relatorios = [
        "02-estilos.md",
        "relatorios/arquitetura-limpa/03-referencia.md",
    ];
    let mut tela = TelaMapa::de_resumo_com_relatorios(&resumo, &relatorios);
    let unido = aquecer(&mut tela, &ctx).join(" ");
    assert_eq!(unido.matches("Relatório pronto").count(), 2);
    assert_eq!(unido.matches("Pendente").count(), 1);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.linhas[0].center());
    assert_eq!(tela.ultima_acao, None);
    clicar(&mut tela, &ctx, geo.linhas[1].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirCapitulo {
            numero: 2,
            pagina_pdf: Some(41),
            relatorio_pronto: true,
        })
    );
    clicar(&mut tela, &ctx, geo.linhas[2].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirCapitulo {
            numero: 3,
            pagina_pdf: Some(61),
            relatorio_pronto: true,
        })
    );
}

#[test]
fn capitulo_com_pagina_pdf_explicita_nao_soma_offset() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Mapa do livro — Livro Sintético

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 24.

## 1. Tese central

Tese curta.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Fundamentos | 1–13 | 🔴 | — |
| 2 | Trade-offs | PDF 54–57 | 🟡 | — |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Alfa | 1 | 6–8 |
"#;
    let mapa = parse_mapa(md);
    assert_eq!(mapa.offset_pdf, Some(24));
    let capitulo_pdf = mapa
        .capitulos
        .iter()
        .find(|capitulo| capitulo.numero == 2)
        .expect("capítulo 2 deveria existir");
    assert_eq!(capitulo_pdf.paginas_inicio, 0);
    assert_eq!(capitulo_pdf.pagina_pdf_inicio, Some(54));
    assert_eq!(capitulo_pdf.pagina_pdf_fim, Some(57));

    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "livro-sintetico",
        "Livro Sintético",
        &["Autora Teste"],
        Some(mapa),
    ));
    let unido = aquecer(&mut tela, &ctx).join(" ");
    assert!(
        unido.contains("PDF 54–57"),
        "capítulo com intervalo PDF explícito deveria exibir PDF 54–57: {unido}"
    );

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.linhas[1].center());
    assert_eq!(tela.ultima_acao, None);
    clicar(&mut tela, &ctx, geo.linhas[0].center());
    assert_eq!(tela.ultima_acao, None);
}

#[test]
fn chips_de_destinos_multiplos_ficam_dentro_do_painel_e_nao_bloqueiam_tabela() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = r#"# Mapa do livro — Muitos Destinos

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 24.

## 1. Tese central

Tese curta.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Fundamentos | 1–13 | 🔴 | 01-fundamentos.md |
| 2 | Estilos | 17–36 | 🟡 | — |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Alfa | 1 | 1 |
| Beta | 1 | 2 |
| Gama | 1 | 3 |
| Muitos destinos | 1 | 1–2, 10–12, 100–120, 200–220, 300–320, 400–420 |
| Outro | 1 | 60 |
"#;
    let mapa = parse_mapa(md);
    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "muitos-destinos",
        "Muitos Destinos",
        &["Autora Teste"],
        Some(mapa),
    ));
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    let indice = tela
        .conceitos_visiveis()
        .iter()
        .position(|conceito| conceito.conceito == "Muitos destinos")
        .expect("conceito com múltiplos destinos deveria existir");
    assert_eq!(geo.destinos[indice].len(), 6);
    let linha = geo.conceitos[indice];
    assert!(
        linha.height() > mapa::ALTURA_ITEM_CONCEITO,
        "chips que não cabem em uma linha deveriam empilhar sob o nome"
    );
    let chips = &geo.destinos[indice];
    for chip in chips {
        assert!(
            chip.left() >= geo.painel_conteudo.left() - 0.5,
            "chip invadiu a margem esquerda do painel: {chip:?}"
        );
        assert!(
            chip.right() <= geo.painel_conteudo.right() + 0.5,
            "chip invadiu a margem direita do painel: {chip:?}"
        );
        assert!(chip.left() >= geo.painel_conceitos.left());
        assert!(
            chip.left() > geo.conteudo.right(),
            "chip invadiu a área central"
        );
        assert!(chip.top() >= linha.top() - 0.5);
        assert!(chip.bottom() <= linha.bottom() + 0.5);
    }
    for (i, a) in chips.iter().enumerate() {
        for b in chips.iter().skip(i + 1) {
            assert!(
                !a.intersects(*b),
                "chips não deveriam se sobrepor: {a:?} x {b:?}"
            );
        }
    }
    let primeira_linha_y = chips[0].top();
    assert!(
        chips
            .iter()
            .any(|chip| (chip.top() - primeira_linha_y).abs() > 1.0),
        "chips longos deveriam quebrar em mais de uma linha"
    );

    // Ponto que antes ficava sob os chips vazados e dentro da linha 1 da tabela:
    // agora precisa acionar o capítulo, não o chip.
    let intersecao = geo.linhas[0].intersect(linha);
    assert!(intersecao.height() > 1.0);
    let ponto_tabela = Pos2::new(geo.linhas[0].right() - 4.0, intersecao.center().y);
    clicar(&mut tela, &ctx, ponto_tabela);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirCapitulo {
            numero: 1,
            pagina_pdf: Some(25),
            relatorio_pronto: true,
        })
    );

    let chip_inicial = chips[0].center();
    clicar(&mut tela, &ctx, chip_inicial);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Muitos destinos".to_string(),
            pagina_pdf: Some(25),
        })
    );
    let chip_final = chips[5].center();
    clicar(&mut tela, &ctx, chip_final);
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Muitos destinos".to_string(),
            pagina_pdf: Some(424),
        })
    );
}

#[test]
fn foco_da_busca_sincroniza_com_egui_ao_pressionar_tab() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaMapa::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    let busca_pos = tela.geometria().busca_conceito.center();
    clicar(&mut tela, &ctx, busca_pos);
    assert!(tela.busca_conceito_focada);

    let _ = executar(&mut tela, &ctx, vec![Event::Text("conway".to_string())]);
    assert_eq!(tela.busca_conceito, "conway");
    let _ = executar(&mut tela, &ctx, vec![Event::Text(" ".to_string())]);
    assert_eq!(tela.busca_conceito, "conway ");

    // Tab tira o foco da busca no sistema do egui; texto seguinte não pode entrar.
    let id_busca = egui::Id::new("mapa_busca_conceito");
    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Tab, Modifiers::default())]);
    assert!(
        !tela.busca_conceito_focada,
        "Tab deveria retirar o foco da busca"
    );
    let foco_apos_tab = ctx.memory(|memoria| memoria.focused());
    assert_ne!(foco_apos_tab, Some(id_busca));
    assert!(
        foco_apos_tab.is_some(),
        "Tab deveria mover o foco do egui para outro widget"
    );
    let textos = executar(&mut tela, &ctx, vec![Event::Text("zzz".to_string())]);
    assert_eq!(
        tela.busca_conceito, "conway ",
        "texto após Tab não deveria ser aceito pela busca"
    );
    let unido = textos.join(" ");
    assert!(unido.contains("Conway's Law"));
    assert!(!unido.contains("Nenhum conceito encontrado"));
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
    assert!(
        prioridade_original > 20,
        "pontos 🔴 deveriam aparecer na tabela"
    );
    assert!(
        prioridade_relatorio > 20,
        "pontos 🟡 deveriam aparecer na tabela"
    );
    assert!(
        prioridade_referencia > 20,
        "pontos ⚪ deveriam aparecer na tabela"
    );
}

#[test]
fn conceito_usa_offset_do_capitulo_declarado_fora_da_faixa_impressa() {
    let mapa_md = r#"# Mapa do livro — Teste

**Como achar as páginas no PDF:** a página do PDF é a página impressa + 20.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Fundamentos | 1–10 | 🔴 | 01-fundamentos.md |
| 2 | Estilos | 17–36 | 🟡 | 02-estilos.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Conceito fora da faixa | 2 | 39 |
"#;
    let mapa = parse_mapa(mapa_md);
    assert_eq!(mapa.offset_pdf, Some(20));
    assert_eq!(
        mapa.conceitos[0].capitulos.as_slice(),
        &["2".to_string()],
        "coluna Cap. deve declarar o capítulo 2"
    );

    let relatorio_md = r#"# Cap. 2 — Estilos

> 🟡 **Só relatório** · páginas 17–36 (PDF 41–60)

## Ideia central

Texto (p. 39).
"#;
    let relatorio = parse_relatorio(relatorio_md, Some(24));
    let paginas_cap2 =
        PaginasDisponiveis::calcular(Some(&relatorio), Some(&mapa), 2, 100, FormatoLivro::Pdf);
    assert_eq!(paginas_cap2.offset_pdf(), Some(24));

    let mut tela = TelaMapa::de_resumo(&resumo_com_mapa(
        "teste",
        "Livro Teste",
        &["Autor"],
        Some(mapa.clone()),
    ));
    tela.aplicar_paginas_por_capitulo(&[(2, paginas_cap2)], Some(&mapa));
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let _ = aquecer(&mut tela, &ctx);

    assert_eq!(
        tela.conceitos[0].destinos[0].pagina_pdf,
        Some(63),
        "capítulo declarado (offset +24) deve prevalecer sobre o mapa (+20)"
    );
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.conceitos[0].center());
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoMapa::AbrirConceito {
            conceito: "Conceito fora da faixa".to_string(),
            pagina_pdf: Some(63),
        })
    );
}

fn coletar_textos_rect(shape: &egui::Shape, textos: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(texto) => {
            let rect = Rect::from_min_size(texto.pos, texto.galley.size());
            textos.push((texto.galley.text().to_string(), rect));
        }
        egui::Shape::Vec(formas) => {
            for forma in formas {
                coletar_textos_rect(forma, textos);
            }
        }
        _ => {}
    }
}

fn executar_mapa_textos(tela: &mut TelaMapa, ctx: &egui::Context) -> Vec<(String, Rect)> {
    let saida = executar_saida(tela, ctx, Vec::new());
    let mut textos = Vec::new();
    for clipped in &saida.shapes {
        coletar_textos_rect(&clipped.shape, &mut textos);
    }
    textos
}

fn executar_saida(
    tela: &mut TelaMapa,
    ctx: &egui::Context,
    eventos: Vec<Event>,
) -> egui::FullOutput {
    ctx.run(
        RawInput {
            screen_rect: Some(tela_input()),
            time: Some(0.0),
            events: eventos,
            ..Default::default()
        },
        |ctx| tela.mostrar(ctx),
    )
}

#[test]
fn tese_cortada_termina_com_reticencia_unica_e_mostrar_mais_revela_tudo() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let md = include_str!("../relatorios/fundamentals-of-software-architecture/00-mapa.md");
    let resumo = resumo_com_mapa(
        "fundamentals",
        "Fundamentals of Software Architecture",
        &["Mark Richards", "Neal Ford"],
        Some(parse_mapa(md)),
    );
    let mut tela = TelaMapa::de_resumo(&resumo);
    let _ = executar_mapa_textos(&mut tela, &ctx);
    let textos = executar_mapa_textos(&mut tela, &ctx);
    let geo = tela.geometria();
    let linhas_tese: Vec<(&str, Rect)> = textos
        .iter()
        .filter(|(texto, rect)| {
            rect.center().x >= geo.conteudo.left()
                && rect.center().x <= geo.conteudo.right()
                && rect.top() >= geo.conteudo.top() + 70.0
                && rect.bottom() <= geo.cabecalho_tabela.top()
                && texto.contains('…')
        })
        .map(|(texto, rect)| (texto.as_str(), *rect))
        .collect();
    assert!(
        !linhas_tese.is_empty(),
        "tese cortada com reticência ausente"
    );
    let (ultima_tese, rect_ultima_tese) = linhas_tese
        .iter()
        .max_by(|a, b| a.1.top().total_cmp(&b.1.top()))
        .copied()
        .unwrap();
    assert!(
        !ultima_tese.ends_with(".…") && !ultima_tese.ends_with("..…"),
        "reticência única sem ponto antes: {ultima_tese:?}"
    );
    assert_eq!(
        ultima_tese.matches('…').count(),
        1,
        "uma única reticência no corte: {ultima_tese:?}"
    );

    let botao_mais = textos
        .iter()
        .find(|(texto, _)| texto == "Mostrar mais")
        .unwrap_or_else(|| {
            panic!(
                "botão Mostrar mais ausente: {:?}",
                textos.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>()
            )
        })
        .1;
    assert!(
        botao_mais.top() >= rect_ultima_tese.bottom() - 1.0,
        "Mostrar mais logo abaixo da tese: tese={rect_ultima_tese:?} botao={botao_mais:?}"
    );
    assert!(
        botao_mais.bottom() <= geo.cabecalho_tabela.top() + 1.0,
        "botão antes da tabela: botao={botao_mais:?} cabecalho={:?}",
        geo.cabecalho_tabela
    );

    let cabecalho_antes = geo.cabecalho_tabela.top();
    let primeira_linha_antes = geo.linhas.first().map(|linha| linha.top()).unwrap_or(0.0);
    clicar(&mut tela, &ctx, botao_mais.center());
    let textos_depois = executar_mapa_textos(&mut tela, &ctx);
    let unido = textos_depois
        .iter()
        .map(|(texto, _)| texto.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        unido.contains("Mostrar menos"),
        "botão vira Mostrar menos: {unido}"
    );
    assert!(
        !unido.contains("Mostrar mais"),
        "Mostrar mais some ao expandir"
    );
    for trecho in ["governa", "degrade", "fitness functions"] {
        assert!(
            unido.contains(trecho),
            "tese inteira legível, faltou {trecho:?}: {unido}"
        );
    }
    let geo_depois = tela.geometria();
    assert!(
        geo_depois.cabecalho_tabela.top() > cabecalho_antes + 20.0,
        "tabela desce junto com a tese: antes={cabecalho_antes} depois={}",
        geo_depois.cabecalho_tabela.top()
    );
    let primeira_linha_depois = geo_depois
        .linhas
        .first()
        .map(|linha| linha.top())
        .unwrap_or(0.0);
    assert!(
        primeira_linha_depois > primeira_linha_antes + 20.0,
        "linhas da tabela descem: antes={primeira_linha_antes} depois={primeira_linha_depois}"
    );
    assert!(
        geo_depois.max_scroll_capitulos > 0.0,
        "rolagem da tabela continua disponível"
    );
    rolar_roda(&mut tela, &ctx, geo_depois.tabela_viewport.center(), -120.0);
    let _ = executar_mapa_textos(&mut tela, &ctx);
    assert!(
        tela.scroll_capitulos > 0.0,
        "roda rola a tabela depois de expandir a tese: {}",
        tela.scroll_capitulos
    );

    let botao_menos = textos_depois
        .iter()
        .find(|(texto, _)| texto == "Mostrar menos")
        .expect("botão Mostrar menos depois de expandir")
        .1;
    clicar(&mut tela, &ctx, botao_menos.center());
    let textos_recolhidos = executar_mapa_textos(&mut tela, &ctx);
    assert!(
        textos_recolhidos
            .iter()
            .any(|(texto, _)| texto == "Mostrar mais"),
        "clicar de novo recolhe a tese"
    );
}
