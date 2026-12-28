use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use egui::Color32;
use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::Prioridade;
use leitura_just_in_time::ui::{chrome, componentes, fixtures, tema};

fn rgb(cor: Color32) -> (u8, u8, u8) {
    let [r, g, b, _] = cor.to_array();
    (r, g, b)
}

fn intervalo_x_cor(
    imagem: &image::RgbaImage,
    y: u32,
    cor: (u8, u8, u8),
) -> Option<(u32, u32)> {
    let mut minimo = None;
    let mut maximo = None;
    for x in 0..imagem.width() {
        let [r, g, b, _] = imagem.get_pixel(x, y).0;
        if (r, g, b) == cor {
            minimo = Some(minimo.map_or(x, |valor: u32| valor.min(x)));
            maximo = Some(maximo.map_or(x, |valor: u32| valor.max(x)));
        }
    }
    minimo.zip(maximo)
}

#[test]
fn cores_exatas_do_design_system() {
    assert_eq!(rgb(tema::FUNDO_CHROME), (0xF4, 0xF1, 0xEA));
    assert_eq!(rgb(tema::FUNDO_PRINCIPAL), (0xFA, 0xF8, 0xF5));
    assert_eq!(rgb(tema::FUNDO_FOLHA), (0xFF, 0xFF, 0xFF));
    assert_eq!(rgb(tema::FUNDO_VIEWPORT_PDF), (0xEC, 0xE8, 0xDF));
    assert_eq!(rgb(tema::DIVISORIA), (0xE2, 0xDD, 0xD3));
    assert_eq!(rgb(tema::TEXTO_PRIMARIO), (0x1C, 0x19, 0x17));
    assert_eq!(rgb(tema::TEXTO_SECUNDARIO), (0x57, 0x53, 0x4E));
    assert_eq!(rgb(tema::TEXTO_DISCRETO), (0x8C, 0x85, 0x7B));
    assert_eq!(rgb(tema::ACENTO_PRIMARIO), (0xB8, 0x4A, 0x27));
    assert_eq!(rgb(tema::ACENTO_HOVER), (0x9E, 0x3C, 0x1D));
    assert_eq!(rgb(tema::ACENTO_FUNDO_SUAVE), (0xF7, 0xEA, 0xE5));
    assert_eq!(rgb(tema::ACENTO_TEXTO_ATIVO), (0x8C, 0x32, 0x15));
    assert_eq!(rgb(tema::PRIORIDADE_ORIGINAL), (0xC2, 0x41, 0x0C));
    assert_eq!(rgb(tema::PRIORIDADE_RELATORIO), (0xB4, 0x53, 0x09));
    assert_eq!(rgb(tema::PRIORIDADE_REFERENCIA), (0xA8, 0xA2, 0x9E));

    assert_eq!(
        tema::DESTAQUE_PDF,
        Color32::from_rgba_unmultiplied(253, 230, 138, 115)
    );
}

#[test]
fn dimensoes_exatas_dos_tokens() {
    assert_eq!(tema::ALTURA_CHROME, 40.0);
    assert_eq!(tema::LARGURA_SIDEBAR_PRINCIPAL, 232.0);
    assert_eq!(tema::LARGURA_SIDEBAR_ESTUDIO, 220.0);
    assert_eq!(tema::DIAMETRO_PONTO_PRIORIDADE, 8.0);
    assert_eq!(tema::ALTURA_BOTAO_PRIMARIO, 32.0);
    assert_eq!(tema::RAIO_BOTAO, 6.0);
    assert_eq!(tema::RAIO_CARD, 8.0);
}

#[test]
fn aplicar_tema_carrega_as_tres_fontes() {
    let definicoes = tema::definicoes_fontes();
    for nome in ["Inter", "Newsreader", "JetBrainsMono"] {
        assert!(
            definicoes.font_data.contains_key(nome),
            "fonte {nome} deveria estar carregada"
        );
    }

    let familias = &definicoes.families;
    let proporcional = familias
        .get(&egui::FontFamily::Proportional)
        .expect("família proporcional deveria existir");
    assert_eq!(proporcional.first().map(String::as_str), Some("Inter"));

    let monoespacada = familias
        .get(&egui::FontFamily::Monospace)
        .expect("família monoespaçada deveria existir");
    assert_eq!(
        monoespacada.first().map(String::as_str),
        Some("JetBrainsMono")
    );

    let editorial = familias
        .get(&egui::FontFamily::Name("Newsreader".into()))
        .expect("família editorial deveria existir");
    assert_eq!(editorial.first().map(String::as_str), Some("Newsreader"));

    let ctx = egui::Context::default();
    tema::aplicar_tema(&ctx);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        ctx.fonts(|fontes| {
            let disponiveis = fontes.families();
            assert!(disponiveis.contains(&egui::FontFamily::Proportional));
            assert!(disponiveis.contains(&egui::FontFamily::Monospace));
            assert!(disponiveis.contains(&egui::FontFamily::Name("Newsreader".into())));

            for (texto, fonte) in [
                ("Editorial", tema::fonte_editorial(28.0)),
                ("Interface", tema::fonte_ui(14.0)),
                ("Ctrl+K", tema::fonte_mono(12.0)),
            ] {
                let galeria = fontes.layout_no_wrap(texto.to_owned(), fonte, Color32::BLACK);
                assert!(
                    galeria.size().x > 0.0,
                    "texto {texto} deveria renderizar com a fonte carregada"
                );
            }
        });
    });
}

#[test]
fn aplicar_tema_no_primeiro_passe_nao_quebra_e_usa_newsreader_depois() {
    let ctx = egui::Context::default();
    let mut pronta_primeiro = None;
    let mut familia_primeiro = None;
    let mut pronta_segundo = None;
    let mut familia_segundo = None;

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        tema::aplicar_tema(ctx);
        pronta_primeiro = Some(tema::familia_editorial_pronta(ctx));
        let fonte = tema::fonte_editorial_para(ctx, 28.0);
        familia_primeiro = Some(fonte.family.clone());
        ctx.fonts(|fontes| {
            let galeria = fontes.layout_no_wrap(
                "Editorial".to_owned(),
                fonte,
                Color32::BLACK,
            );
            assert!(galeria.size().x > 0.0);
        });
    });
    assert_eq!(pronta_primeiro, Some(false));
    assert_eq!(
        familia_primeiro,
        Some(egui::FontFamily::Proportional)
    );

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        pronta_segundo = Some(tema::familia_editorial_pronta(ctx));
        let fonte = tema::fonte_editorial_para(ctx, 28.0);
        familia_segundo = Some(fonte.family.clone());
        ctx.fonts(|fontes| {
            let galeria = fontes.layout_no_wrap(
                "Editorial".to_owned(),
                fonte,
                Color32::BLACK,
            );
            assert!(galeria.size().x > 0.0);
        });
    });
    assert_eq!(pronta_segundo, Some(true));
    assert_eq!(
        familia_segundo,
        Some(egui::FontFamily::Name("Newsreader".into()))
    );
}

#[test]
fn aplicar_tema_idempotente_preserva_ajuste_de_visuals() {
    let ctx = egui::Context::default();
    tema::aplicar_tema(&ctx);

    let cor_ajustada = Color32::from_rgb(12, 34, 56);
    let mut visuals = ctx.style().visuals.clone();
    visuals.panel_fill = cor_ajustada;
    ctx.set_visuals(visuals);

    tema::aplicar_tema(&ctx);
    assert_eq!(ctx.style().visuals.panel_fill, cor_ajustada);

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        tema::aplicar_tema(ctx);
    });
    assert_eq!(ctx.style().visuals.panel_fill, cor_ajustada);
}

#[test]
fn fixtures_tem_os_quatro_livros_da_biblioteca() {
    let livros = fixtures::livros_biblioteca();
    assert_eq!(livros.len(), 4);

    let esperados = [
        ("Fundamentals of Software Architecture (2ª ed.)", 64u8),
        ("The Mom Test", 100),
        ("Designing Data-Intensive Applications", 22),
        ("Building Microservices (2ª ed.)", 0),
    ];
    for (esperado, livro) in esperados.iter().zip(livros) {
        assert_eq!(livro.titulo, esperado.0);
        assert_eq!(livro.progresso_pct, esperado.1);
    }

    assert_eq!(
        fixtures::RETOMAR_LEITURA.titulo,
        "Fundamentals of Software Architecture (2ª ed.)"
    );
    assert_eq!(
        fixtures::RETOMAR_LEITURA.capitulo,
        "Cap. 4 — Características Arquiteturais"
    );
    assert_eq!(fixtures::RETOMAR_LEITURA.pill_pagina, "p. 61 no PDF");
    assert_eq!(fixtures::RETOMAR_LEITURA.pagina_pdf, 61);
}

#[test]
fn fixtures_dos_cinco_prototipos_estao_preenchidos() {
    let mapa = &fixtures::MAPA_LIVRO;
    assert_eq!(mapa.offset_pdf, 14);
    assert_eq!(
        mapa.offset_texto,
        "Offset do PDF: página impressa + 14"
    );
    assert_eq!(mapa.capitulos.len(), 8);
    assert_eq!(mapa.capitulos[3].numero, 4);
    assert_eq!(
        mapa.capitulos[3].titulo,
        "Características Arquiteturais"
    );
    assert!(mapa.capitulos[3].selecionado);
    assert_eq!(mapa.conceitos.len(), 7);
    let paginas_conceitos: Vec<&str> = mapa
        .conceitos
        .iter()
        .map(|conceito| conceito.pagina_label)
        .collect();
    assert_eq!(
        paginas_conceitos,
        vec!["p. 91", "p. 43", "p. 39", "p. 52", "p. 55", "p. 102", "p. 15"]
    );

    let estudio = &fixtures::ESTUDIO_PDF;
    assert_eq!(estudio.aba_ativa, "Leitura");
    assert_eq!(estudio.capitulo, "Cap. 4 — Características Arquiteturais");
    assert_eq!(estudio.secoes.len(), 3);
    assert_eq!(estudio.pdf.pagina_atual, 61);
    assert_eq!(estudio.pdf.total_paginas, 422);
    assert_eq!(estudio.pdf.zoom_pct, 110);
    assert_eq!(estudio.rodape_sincronia, "Sincronizado com folha 61 do PDF");
    assert_eq!(estudio.acao_primaria, "Praticar fixação");

    let fixacao = &fixtures::FIXACAO;
    assert_eq!(fixacao.aba_ativa, "Fixação");
    assert_eq!(fixacao.progresso_label, "1 de 3 respondidas");
    assert_eq!(fixacao.perguntas.len(), 3);
    assert_eq!(fixacao.perguntas[0].citacao, "p. 53");
    assert_eq!(fixacao.perguntas[1].citacao, "p. 51");
    assert_eq!(fixacao.perguntas[2].citacao, "p. 59");
    assert_eq!(fixacao.pdf.pagina_atual, 65);
    assert_eq!(fixacao.pdf.total_paginas, 422);

    let envio = &fixtures::ENVIO_LIVRO;
    assert_eq!(envio.arquivo.nome, "system-design-interview-v2.pdf");
    assert_eq!(envio.arquivo.tamanho, "18,4 MB");
    assert_eq!(envio.arquivo.paginas_label, "432 páginas");
    assert_eq!(
        envio.objetivo_valor,
        "Dominar padrões de alta escala e desenho de sistemas distribuídos para arquitetura sênior"
    );
    assert_eq!(envio.perfis[0].rotulo, "Arquitetura e Engenharia (~55%)");
    assert!(envio.perfis[0].selecionado);
    assert_eq!(envio.offset_valor, "14");
    assert_eq!(envio.acao_secundaria, "Cancelar");
    assert_eq!(envio.acao_primaria, "Gerar mapa");
}

#[test]
fn chip_citacao_distingue_ativo_e_inativo() {
    let caminho = PathBuf::from(".capturas").join("chips-regressao.png");
    let _ = fs::remove_file(&caminho);
    let mut retangulos = Vec::new();

    captura::capturar_para_png(&caminho, 240, 80, |ctx| {
        let tela = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background())
            .rect_filled(tela, 0.0, tema::TEXTO_PRIMARIO);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(tema::TEXTO_PRIMARIO)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| {
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    let ativo = componentes::chip_citacao(ui, "p. 47", true);
                    ui.add_space(12.0);
                    let inativo = componentes::chip_citacao(ui, "p. 52", false);
                    retangulos.push((ativo.rect, inativo.rect));
                });
            });
    })
    .expect("captura dos chips deveria gerar o PNG");

    let imagem = image::open(&caminho)
        .expect("PNG dos chips deveria abrir")
        .to_rgba8();
    let (ativo, inativo) = retangulos
        .last()
        .copied()
        .expect("chips deveriam ter sido desenhados");

    let pixel_ativo = imagem
        .get_pixel(ativo.left() as u32 + 4, ativo.center().y as u32)
        .0;
    assert_eq!(
        pixel_ativo,
        [0xB8, 0x4A, 0x27, 0xFF],
        "chip ativo deve ter fundo ACENTO_PRIMARIO"
    );
    let pixel_inativo = imagem
        .get_pixel(inativo.left() as u32 + 4, inativo.center().y as u32)
        .0;
    assert_eq!(
        pixel_inativo,
        [0xF7, 0xEA, 0xE5, 0xFF],
        "chip inativo deve ter fundo ACENTO_FUNDO_SUAVE"
    );

    let faixa_x = (ativo.left() + 4.0) as u32..(inativo.right() - 4.0) as u32;
    let faixa_y = (ativo.top() + 4.0) as u32..(ativo.bottom() - 4.0) as u32;
    let mut texto_branco_visivel = false;
    let mut texto_terracota_visivel = false;
    for y in faixa_y.clone() {
        for x in faixa_x.clone() {
            let [r, g, b, _] = imagem.get_pixel(x, y).0;
            if x <= ativo.right() as u32
                && b > 80
                && r > 190
                && g > 100
            {
                texto_branco_visivel = true;
            }
            if x >= inativo.left() as u32
                && g < 200
                && r < 240
            {
                texto_terracota_visivel = true;
            }
        }
    }
    assert!(
        texto_branco_visivel,
        "texto do chip ativo deve aparecer claro sobre ACENTO_PRIMARIO"
    );
    assert!(
        texto_terracota_visivel,
        "texto do chip inativo deve aparecer escuro sobre ACENTO_FUNDO_SUAVE"
    );

    let _ = fs::remove_file(&caminho);
}

#[test]
fn chrome_aplica_largura_de_busca_e_nao_sobrepoe_controles() {
    let caminho_288 = PathBuf::from(".capturas").join("chrome-288.png");
    let _ = fs::remove_file(&caminho_288);
    captura::capturar_para_png(&caminho_288, 1440, 48, |ctx| {
        chrome::desenhar_barra_superior(
            ctx,
            &chrome::ConfigChrome {
                breadcrumb: &["Leitura Just-in-Time", "Biblioteca"],
                mostrar_busca: true,
                texto_busca: "Buscar livros ou conceitos",
                acao_direita: None,
                largura_busca: Some(288.0),
            },
        );
    })
    .expect("captura do chrome com busca de 288px deveria gerar o PNG");
    let imagem_288 = image::open(&caminho_288)
        .expect("PNG do chrome 288 deveria abrir")
        .to_rgba8();
    let (min_288, max_288) = intervalo_x_cor(&imagem_288, 20, (0xEC, 0xE8, 0xDF))
        .expect("campo de busca de 288px deveria aparecer");
    let largura_288 = max_288 - min_288 + 1;
    assert!(
        (largura_288 as i32 - 288).abs() <= 1,
        "largura do campo de busca deveria ser 288px, medido {largura_288}"
    );
    let _ = fs::remove_file(&caminho_288);

    let caminho_estreito = PathBuf::from(".capturas").join("chrome-estreito.png");
    let _ = fs::remove_file(&caminho_estreito);
    captura::capturar_para_png(&caminho_estreito, 400, 48, |ctx| {
        chrome::desenhar_barra_superior(
            ctx,
            &chrome::ConfigChrome {
                breadcrumb: &["Biblioteca"],
                mostrar_busca: true,
                texto_busca: "Buscar livros ou conceitos",
                acao_direita: None,
                largura_busca: Some(320.0),
            },
        );
    })
    .expect("captura do chrome estreito deveria gerar o PNG");
    let imagem_estreita = image::open(&caminho_estreito)
        .expect("PNG do chrome estreito deveria abrir")
        .to_rgba8();
    let (min_estreito, max_estreito) =
        intervalo_x_cor(&imagem_estreita, 20, (0xEC, 0xE8, 0xDF))
            .expect("campo de busca clampado deveria aparecer");
    let largura_estreita = max_estreito - min_estreito + 1;
    assert!(
        min_estreito >= 118,
        "campo de busca não pode invadir os controles à esquerda (x mínimo {min_estreito})"
    );
    assert!(
        max_estreito <= 400 - 16 - 28 - 8,
        "campo de busca deve terminar antes do botão de ajustes (x máximo {max_estreito})"
    );
    assert!(
        largura_estreita < 320,
        "largura do campo deve ser clampada em janela estreita ({largura_estreita}px)"
    );
    let _ = fs::remove_file(&caminho_estreito);
}

#[test]
fn sidebar_estudio_usa_padding_vertical_menor() {
    fn topo_conteudo(largura: f32) -> f32 {
        let ctx = egui::Context::default();
        let topo = Rc::new(Cell::new(-1.0_f32));
        let topo_clone = Rc::clone(&topo);
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(raw_input, |ctx| {
            chrome::desenhar_sidebar_base(ctx, largura, |ui| {
                topo_clone.set(ui.cursor().top());
            });
        });
        topo.get()
    }

    assert_eq!(topo_conteudo(tema::LARGURA_SIDEBAR_ESTUDIO), 12.0);
    assert_eq!(topo_conteudo(tema::LARGURA_SIDEBAR_PRINCIPAL), 16.0);
}

#[test]
fn captura_base_visual_1440x900_com_cores_do_tema() {
    let caminho = PathBuf::from(".capturas").join("base-visual.png");
    let _ = fs::remove_file(&caminho);

    captura::capturar_1440x900(&caminho, |ctx| {
        let chave_pronta = egui::Id::new("base_visual_pronta");
        let pronta = ctx.data_mut(|dados| {
            dados.get_temp::<bool>(chave_pronta).unwrap_or(false)
        });
        tema::aplicar_tema(ctx);
        if !pronta {
            ctx.data_mut(|dados| dados.insert_temp(chave_pronta, true));
            return;
        }
        let tela = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background())
            .rect_filled(tela, 0.0, tema::FUNDO_PRINCIPAL);

        chrome::desenhar_barra_superior(
            ctx,
            &chrome::ConfigChrome {
                breadcrumb: &["Leitura Just-in-Time", "Biblioteca"],
                mostrar_busca: true,
                texto_busca: "Buscar livros ou conceitos",
                acao_direita: None,
                largura_busca: None,
            },
        );

        chrome::desenhar_sidebar_base(ctx, tema::LARGURA_SIDEBAR_PRINCIPAL, |ui| {
            ui.label(
                egui::RichText::new("Leitura Just-in-Time")
                    .font(tema::fonte_ui(14.0))
                    .color(tema::TEXTO_PRIMARIO),
            );
            ui.add_space(16.0);
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 32.0),
                egui::Sense::hover(),
            );
            ui.painter()
                .rect_filled(rect, 6.0, tema::ACENTO_FUNDO_SUAVE);
            ui.painter().text(
                egui::pos2(rect.left() + 8.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                "Biblioteca",
                tema::fonte_ui(14.0),
                tema::ACENTO_TEXTO_ATIVO,
            );
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new("4 livros locais")
                    .font(tema::fonte_mono(12.0))
                    .color(tema::TEXTO_SECUNDARIO),
            );
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(tema::FUNDO_PRINCIPAL))
            .show(ctx, |ui| {
                ui.add_space(24.0);
                ui.label(
                    egui::RichText::new("Biblioteca")
                        .font(tema::fonte_editorial(28.0))
                        .color(tema::TEXTO_PRIMARIO),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let _ = componentes::botao_primario(ui, "Adicionar livro");
                    let _ = componentes::botao_secundario(ui, "Abrir leitor");
                });
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    componentes::ponto_prioridade(ui, &Prioridade::LerNoOriginal);
                    ui.label(
                        egui::RichText::new("Ler no original")
                            .font(tema::fonte_ui(13.0))
                            .color(tema::TEXTO_SECUNDARIO),
                    );
                    componentes::ponto_prioridade(ui, &Prioridade::SoRelatorio);
                    ui.label(
                        egui::RichText::new("Só relatório")
                            .font(tema::fonte_ui(13.0))
                            .color(tema::TEXTO_SECUNDARIO),
                    );
                    componentes::ponto_prioridade(ui, &Prioridade::Referencia);
                    ui.label(
                        egui::RichText::new("Referência")
                            .font(tema::fonte_ui(13.0))
                            .color(tema::TEXTO_SECUNDARIO),
                    );
                });
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    let _ = componentes::chip_citacao(ui, "p. 47", true);
                    let _ = componentes::chip_citacao(ui, "p. 52–55", false);
                });
                ui.add_space(20.0);
                componentes::barra_progresso(ui, 280.0, 64);
            });
    })
    .expect("captura da base visual deveria gerar o PNG");

    assert!(caminho.exists(), "PNG da base visual deveria existir");
    let imagem = image::open(&caminho)
        .expect("PNG da base visual deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let (min_busca, max_busca) = intervalo_x_cor(&imagem, 20, (0xEC, 0xE8, 0xDF))
        .expect("campo de busca padrão deveria aparecer no chrome");
    let largura_padrao = max_busca - min_busca + 1;
    assert!(
        (largura_padrao as i32 - 320).abs() <= 1,
        "largura padrão do campo de busca deveria ser 320px, medido {largura_padrao}"
    );

    let mut pixels_chrome = 0usize;
    let mut pixels_papel = 0usize;
    let mut pixels_acento = 0usize;
    for pixel in imagem.pixels() {
        let [r, g, b, a] = pixel.0;
        assert_eq!(a, 255);
        if (r, g, b) == (0xF4, 0xF1, 0xEA) {
            pixels_chrome += 1;
        }
        if (r, g, b) == (0xFA, 0xF8, 0xF5) {
            pixels_papel += 1;
        }
        if (r, g, b) == (0xB8, 0x4A, 0x27) {
            pixels_acento += 1;
        }
    }

    assert!(
        pixels_chrome > 1_000,
        "chrome #F4F1EA deveria aparecer no PNG ({pixels_chrome} pixels)"
    );
    assert!(
        pixels_papel > 1_000,
        "papel #FAF8F5 deveria aparecer no PNG ({pixels_papel} pixels)"
    );
    assert!(
        pixels_acento > 100,
        "acento #B84A27 deveria aparecer no PNG ({pixels_acento} pixels)"
    );
}
