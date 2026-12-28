use std::fs;
use std::path::PathBuf;

use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::biblioteca::{FiltroBiblioteca, ResumoLivro, StatusLivro};
use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::{
    ConceitoIndice, FormatoLivro, MapaLivro, Prioridade,
};
use leitura_just_in_time::ui::componentes;
use leitura_just_in_time::ui::tema;
use leitura_just_in_time::ui::telas::biblioteca::{
    self, AcaoBiblioteca, TelaBiblioteca,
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
    tela: &mut TelaBiblioteca,
    ctx: &egui::Context,
    eventos: Vec<Event>,
) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(tela_input()),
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

fn aquecer(tela: &mut TelaBiblioteca, ctx: &egui::Context) -> Vec<String> {
    let _ = executar(tela, ctx, Vec::new());
    executar(tela, ctx, Vec::new())
}

fn clicar(tela: &mut TelaBiblioteca, ctx: &egui::Context, pos: Pos2) {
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

fn resumo(
    slug: &str,
    titulo: &str,
    autores: &[&str],
    progresso_pct: u8,
    arquivo_presente: bool,
    com_mapa: bool,
) -> ResumoLivro {
    let mapa = if com_mapa {
        Some(MapaLivro {
            titulo: titulo.to_string(),
            tese_central: "Tese de teste.".to_string(),
            offset_pdf: Some(14),
            capitulos: Vec::new(),
            conceitos: vec![ConceitoIndice {
                conceito: "Fitness Functions".to_string(),
                capitulos: vec!["1".to_string()],
                onde: None,
                paginas: "p. 91".to_string(),
                citacoes: Vec::new(),
            }],
            proximo_passo: None,
        })
    } else {
        None
    };
    ResumoLivro {
        slug: slug.to_string(),
        titulo: titulo.to_string(),
        autores: autores.iter().map(|autor| autor.to_string()).collect(),
        objetivo: "Objetivo de leitura de teste".to_string(),
        formato: FormatoLivro::Pdf,
        status: if com_mapa {
            StatusLivro::ComMapa
        } else {
            StatusLivro::SemMapa
        },
        arquivo_origem: Some(PathBuf::from(format!("livros/{slug}.pdf"))),
        arquivo_presente,
        progresso_pct,
        total_ler_original: 2,
        total_so_relatorio: 1,
        total_referencia: 3,
        mapa,
    }
}

#[test]
fn tokens_e_medidas_da_ficha_01_biblioteca() {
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

    assert_eq!(tema::ALTURA_CHROME, 40.0);
    assert_eq!(tema::LARGURA_SIDEBAR_PRINCIPAL, 232.0);
    assert_eq!(tema::ALTURA_BOTAO_PRIMARIO, 32.0);
    assert_eq!(tema::RAIO_CARD, 8.0);
    assert_eq!(tema::DIAMETRO_PONTO_PRIORIDADE, 8.0);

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

    assert_eq!(biblioteca::COLUNAS_GRADE, 4);
    assert_eq!(biblioteca::GAP_GRADE, 16.0);
    assert_eq!(biblioteca::ALTURA_CARD, 410.0);

    let geo = biblioteca::geometria_1440();
    assert_eq!(geo.chrome.width(), 1440.0);
    assert_eq!(geo.chrome.height(), 40.0);
    assert_eq!(geo.sidebar.width(), 232.0);
    assert_eq!(geo.sidebar.top(), 40.0);
    assert_eq!(geo.sidebar.bottom(), 900.0);
    assert_eq!(geo.cards.len(), 4);
    assert_eq!(geo.grade.left(), 292.0);
    assert_eq!(geo.grade.right(), 1380.0);
    assert_eq!(geo.cards[0].top(), 254.0);
    for card in &geo.cards {
        assert_eq!(card.width(), 260.0);
        assert_eq!(card.height(), biblioteca::ALTURA_CARD);
    }
    for par in geo.cards.windows(2) {
        assert_eq!(par[1].left() - par[0].right(), 16.0);
    }
}

#[test]
fn filtros_da_sidebar_alternam_entre_biblioteca_em_leitura_e_concluidos() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::da_fixture();
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert_eq!(tela.filtro, FiltroBiblioteca::Todos);
    assert_eq!(tela.livros_visiveis().len(), 4);
    for autor in [
        "Mark Richards e Neal Ford",
        "Rob Fitzpatrick",
        "Martin Kleppmann",
        "Sam Newman",
    ] {
        assert!(unido.contains(autor), "autor {autor} deveria aparecer");
    }

    clicar(&mut tela, &ctx, Pos2::new(100.0, 150.0));
    assert_eq!(tela.filtro, FiltroBiblioteca::EmLeitura);
    assert_eq!(tela.livros_visiveis().len(), 2);
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("Mark Richards e Neal Ford"));
    assert!(unido.contains("Martin Kleppmann"));
    assert!(!unido.contains("Rob Fitzpatrick"));
    assert!(!unido.contains("Sam Newman"));

    clicar(&mut tela, &ctx, Pos2::new(100.0, 186.0));
    assert_eq!(tela.filtro, FiltroBiblioteca::Concluidos);
    assert_eq!(tela.livros_visiveis().len(), 1);
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("Rob Fitzpatrick"));
    assert!(!unido.contains("Mark Richards e Neal Ford"));
    assert!(!unido.contains("Martin Kleppmann"));
    assert!(!unido.contains("Sam Newman"));

    clicar(&mut tela, &ctx, Pos2::new(100.0, 114.0));
    assert_eq!(tela.filtro, FiltroBiblioteca::Todos);
    assert_eq!(tela.livros_visiveis().len(), 4);
}

#[test]
fn estado_vazio_global_mostra_mensagem_em_portugues_e_adicionar_livro() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::de_resumos(Vec::new());
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("Nenhum livro enviado ainda"));
    assert!(unido.contains("Adicionar livro"));
}

#[test]
fn filtro_sem_itens_mostra_estado_vazio_contextual() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::de_resumos(vec![resumo(
        "building-microservices",
        "Building Microservices (2ª ed.)",
        &["Sam Newman"],
        0,
        true,
        true,
    )]);
    let textos = aquecer(&mut tela, &ctx);
    assert!(textos.join(" ").contains("Sam Newman"));

    clicar(&mut tela, &ctx, Pos2::new(100.0, 150.0));
    assert_eq!(tela.filtro, FiltroBiblioteca::EmLeitura);
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("Nenhum livro em leitura"),
        "filtro Em leitura sem itens deve mostrar mensagem contextual: {unido}"
    );
    assert!(!unido.contains("Sam Newman"));

    clicar(&mut tela, &ctx, Pos2::new(100.0, 186.0));
    assert_eq!(tela.filtro, FiltroBiblioteca::Concluidos);
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("Nenhum livro concluído"),
        "filtro Concluídos sem itens deve mostrar mensagem contextual: {unido}"
    );
}

#[test]
fn faixa_de_erro_discreta_nao_esconde_livros_validos() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::da_fixture();
    tela.erro = Some("Não foi possível ler a pasta livros".to_string());
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(unido.contains("Não foi possível ler a pasta livros"));
    assert!(unido.contains("Mark Richards e Neal Ford"));
    assert!(unido.contains("Rob Fitzpatrick"));
    assert_eq!(tela.livros_visiveis().len(), 4);
    let geo = tela.geometria();
    assert!(geo.faixa_erro.is_some(), "faixa de erro deveria ocupar espaço acima da grade");
}

#[test]
fn ctrl_k_foca_busca_e_filtra_livros_e_conceitos() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::da_fixture();
    let _ = aquecer(&mut tela, &ctx);
    assert!(!tela.busca_focada);

    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    let _ = executar(&mut tela, &ctx, vec![tecla(Key::K, ctrl)]);
    assert!(tela.busca_focada, "Ctrl+K deve focar a busca rápida");

    let textos = executar(&mut tela, &ctx, vec![Event::Text("mom".to_string())]);
    assert_eq!(tela.busca, "mom");
    let unido = textos.join(" ");
    assert!(unido.contains("Rob Fitzpatrick"));
    assert!(!unido.contains("Mark Richards e Neal Ford"));
    assert!(!unido.contains("Sam Newman"));

    let _ = executar(&mut tela, &ctx, vec![tecla(Key::Escape, Modifiers::default())]);
    assert!(!tela.busca_focada);

    // Conceito do mapa também encontra o livro pela busca rápida.
    let mut tela_conceito =
        TelaBiblioteca::de_resumos(vec![resumo("algo", "Livro Alfa", &["Ana Silva"], 40, true, true)]);
    let _ = aquecer(&mut tela_conceito, &ctx);
    tela_conceito.busca = "fitness functions".to_string();
    let textos = executar(&mut tela_conceito, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("Ana Silva"));
}

#[test]
fn pdf_ausente_e_livro_sem_mapa_continuam_legiveis() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::de_resumos(vec![resumo(
        "sem-mapa",
        "Livro Sem Mapa",
        &["Ana Silva"],
        35,
        false,
        false,
    )]);
    tela.destaque = Some(0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        unido.contains("PDF ausente"),
        "PDF ausente deveria aparecer de forma discreta: {unido}"
    );
    assert!(
        unido.contains("Criar mapa"),
        "livro sem mapa deveria oferecer Criar mapa: {unido}"
    );
    assert!(unido.contains("Abrir leitor"));

    let geo = tela.geometria();
    let card = geo.cards[0].translate(egui::vec2(0.0, -4.0));
    clicar(
        &mut tela,
        &ctx,
        Pos2::new(card.left() + 40.0, card.bottom() - 24.0),
    );
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoBiblioteca::AbrirLeitor("sem-mapa".to_string()))
    );

    clicar(
        &mut tela,
        &ctx,
        Pos2::new(card.right() - 36.0, card.bottom() - 24.0),
    );
    assert_eq!(
        tela.ultima_acao,
        Some(AcaoBiblioteca::CriarMapa("sem-mapa".to_string()))
    );
}

#[test]
fn carregando_exibe_um_unico_skeleton_na_grade() {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaBiblioteca::da_fixture();
    tela.carregando = true;
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(!unido.contains("Mark Richards e Neal Ford"));
    assert!(!unido.contains("Rob Fitzpatrick"));
    let geo = tela.geometria();
    assert_eq!(geo.cards.len(), 1, "skeleton único na grade");

    let dir = tempfile::tempdir().expect("tempdir");
    let png = dir.path().join("carregando.png");
    captura::capturar_1440x900(&png, |ctx| tela.mostrar(ctx))
        .expect("captura de carregamento");
    let imagem = image::open(&png).expect("abrir captura").to_rgba8();
    let card = geo.cards[0];
    let skeleton = imagem.get_pixel(
        (card.left() + 16.0 + 40.0) as u32,
        (card.top() + 16.0 + 40.0) as u32,
    );
    assert_eq!(
        skeleton.0,
        [0xEC, 0xE8, 0xDF, 0xFF],
        "skeleton deveria usar bloco neutro no primeiro card"
    );
    let segunda_coluna_x = card.right() + biblioteca::GAP_GRADE + 40.0;
    let fundo = imagem.get_pixel(segunda_coluna_x as u32, (card.top() + 40.0) as u32);
    assert_eq!(
        fundo.0,
        [0xFA, 0xF8, 0xF5, 0xFF],
        "não deve haver skeleton encadeado na segunda coluna"
    );
}

#[test]
fn captura_01_biblioteca_1440x900_com_dados_da_fixture() {
    let caminho = PathBuf::from(".capturas").join("01-biblioteca.png");
    let _ = fs::remove_file(&caminho);
    let mut tela = TelaBiblioteca::da_fixture();
    captura::capturar_1440x900(&caminho, |ctx| tela.mostrar(ctx))
        .expect("captura 01-biblioteca deveria salvar o PNG");

    let metadados = fs::metadata(&caminho).expect("PNG deveria existir");
    assert!(metadados.len() > 20_000, "PNG deveria ter conteúdo real");

    let imagem = image::open(&caminho)
        .expect("PNG 01-biblioteca deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let pixel = |x: u32, y: u32| imagem.get_pixel(x, y).0;
    assert_eq!(pixel(500, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(600, 39), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(100, 500), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(231, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(600, 800), [0xFA, 0xF8, 0xF5, 0xFF]);

    let geo = biblioteca::geometria_1440();
    // Quatro cards presentes: colunas brancas nas posições esperadas.
    for card in &geo.cards {
        let branco = pixel(
            (card.right() - 8.0) as u32,
            (card.top() + 60.0) as u32,
        );
        assert_eq!(
            branco,
            [0xFF, 0xFF, 0xFF, 0xFF],
            "card em x={} deveria estar visível",
            card.left()
        );
    }

    let mut pixels_acento = 0usize;
    let mut pixels_prioridade_original = 0usize;
    let mut pixels_prioridade_relatorio = 0usize;
    let mut pixels_prioridade_referencia = 0usize;
    let mut pixels_borda_ativa = 0usize;

    for y in 64..98u32 {
        for x in 1180..1382u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_acento += 1;
            }
        }
    }
    assert!(
        pixels_acento > 500,
        "botão primário #B84A27 deveria aparecer no cabeçalho ({pixels_acento})"
    );

    let card_prioridades = geo.cards[0].translate(egui::vec2(0.0, -4.0));
    let y_prioridades = (card_prioridades.bottom() - 16.0 - 20.0 - 8.0 - 8.0) as u32;
    for y in y_prioridades..(y_prioridades + 16) {
        for x in (geo.cards[0].left() + 16.0) as u32
            ..(geo.cards[0].right() - 16.0) as u32
        {
            match pixel(x, y) {
                [0xC2, 0x41, 0x0C, 0xFF] => pixels_prioridade_original += 1,
                [0xB4, 0x53, 0x09, 0xFF] => pixels_prioridade_relatorio += 1,
                [0xA8, 0xA2, 0x9E, 0xFF] => pixels_prioridade_referencia += 1,
                _ => {}
            }
        }
    }
    assert!(pixels_prioridade_original > 5);
    assert!(pixels_prioridade_relatorio > 5);
    assert!(pixels_prioridade_referencia > 5);

    let card1 = geo.cards[0].translate(egui::vec2(0.0, -4.0));
    for y in (card1.top() - 2.0) as u32..(card1.bottom() + 2.0) as u32 {
        for x in (card1.left() - 2.0) as u32..(card1.right() + 2.0) as u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_borda_ativa += 1;
            }
        }
    }
    assert!(
        pixels_borda_ativa > 50,
        "primeiro card deveria ter borda destacada #B84A27 ({pixels_borda_ativa})"
    );
}
