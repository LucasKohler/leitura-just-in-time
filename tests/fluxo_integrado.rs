use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::app::{AppLeitor, TelaAtual};
use leitura_just_in_time::biblioteca::FiltroBiblioteca;
use leitura_just_in_time::estado;
use leitura_just_in_time::ui::telas::fixacao::EstadoPergunta;
use leitura_just_in_time::ui::tema;
use tempfile::TempDir;

use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use zip::write::SimpleFileOptions;

fn escrever(caminho: &Path, conteudo: &str) {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do arquivo de teste");
    }
    fs::write(caminho, conteudo).expect("escrever arquivo de teste");
}

fn criar_pdf(caminho: &Path, paginas: u32) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let mut kids: Vec<Object> = Vec::new();
    for numero in 1..=paginas {
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 18.into()]),
                Operation::new("Td", vec![72.into(), 720.into()]),
                Operation::new("Tj", vec![Object::string_literal(format!("Pagina {numero}"))]),
                Operation::new("ET", vec![]),
            ],
        };
        let bytes = content.encode().expect("codificar página do PDF de teste");
        let content_id = doc.add_object(Stream::new(dictionary! {}, bytes));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! {
                    "F1" => font_id,
                },
            },
            "Contents" => content_id,
        });
        kids.push(page_id.into());
    }
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => count,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do PDF de teste");
    }
    doc.save(caminho).expect("salvar PDF de teste");
}

fn objetivo_md(titulo: &str, arquivo: &str, objetivo: &str) -> String {
    format!(
        "# {titulo}\n\n- **Autores:** Autora Teste\n- **Editora / ano:** Editora Teste, 2024\n- **Arquivo:** `{arquivo}`\n- **Tipo:** Arquitetura\n- **Status:** teste\n\n## Objetivo de aprendizado\n\n{objetivo}\n"
    )
}

fn mapa_md() -> &'static str {
    r#"# Mapa do livro — Livro Teste

A página do PDF é a página impressa + 14.

## 1. Tese central

Aprender integração ponta a ponta.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Base | 1–10 | 🔴 | 01-base.md |
| 2 | Meio | 11–20 | 🟡 | 02-meio.md |
| 3 | Fim | 21–30 | ⚪ | — |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Conceito Base | 1 | 6 |
| Conceito Meio | 2 | 15 |
"#
}

fn relatorio_base_md() -> &'static str {
    r#"# Capítulo 1 — Base

## Ideia central

Arquitetura é sobre trade-offs entre características (p. 6).

## Perguntas de fixação

1. O que é trade-off arquitetural? (p. 6)
   - resposta: trade-offs escolhem qual característica priorizar
2. Como citar páginas? (p. 7)
   - resposta: pela página impressa mais o offset
3. Qual o papel do relatório? (p. 8)
   - resposta: guiar a leitura do original
"#
}

fn relatorio_meio_md() -> &'static str {
    r#"# Capítulo 2 — Meio

## Ideia central

Texto do capítulo dois (p. 15).

## Perguntas de fixação

1. Pergunta do capítulo dois? (p. 15)
   - resposta: resposta do capítulo dois
"#
}

fn criar_epub_minimo(caminho: &Path) {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do EPUB de teste");
    }
    let arquivo = fs::File::create(caminho).expect("criar arquivo EPUB de teste");
    let mut zip = zip::ZipWriter::new(arquivo);
    let opcoes = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);
    let arquivos: [(&str, &str); 4] = [
        (
            "META-INF/container.xml",
            r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
        ),
        (
            "OEBPS/content.opf",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata>
    <dc:title xmlns:dc="http://purl.org/dc/elements/1.1/">Livro Epub</dc:title>
  </metadata>
  <manifest>
    <item id="cap1" href="cap1.xhtml" media-type="application/xhtml+xml"/>
    <item id="cap2" href="cap2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="cap1"/>
    <itemref idref="cap2"/>
  </spine>
</package>"#,
        ),
        (
            "OEBPS/cap1.xhtml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
  <head><title>Capítulo Um</title></head>
  <body>
    <h1>Capítulo Um</h1>
    <p>A arquitetura de software exige trade-offs.</p>
  </body>
</html>"#,
        ),
        (
            "OEBPS/cap2.xhtml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
  <head><title>Capítulo Dois</title></head>
  <body>
    <h1>Capítulo Dois</h1>
    <p>Padrões e arquitetura evoluem.</p>
  </body>
</html>"#,
        ),
    ];
    for (nome, conteudo) in arquivos {
        zip.start_file(nome, opcoes).expect("iniciar arquivo do EPUB");
        zip.write_all(conteudo.as_bytes())
            .expect("escrever arquivo do EPUB");
    }
    zip.finish().expect("finalizar EPUB");
}

fn criar_raiz_com_livro() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros").join("livro-teste.pdf"), 80);
    escrever(
        &raiz.join("relatorios/livro-teste/objetivo.md"),
        &objetivo_md(
            "Livro Teste",
            "livros/livro-teste.pdf",
            "Aprender integração ponta a ponta",
        ),
    );
    escrever(&raiz.join("relatorios/livro-teste/00-mapa.md"), mapa_md());
    escrever(
        &raiz.join("relatorios/livro-teste/01-base.md"),
        relatorio_base_md(),
    );
    escrever(
        &raiz.join("relatorios/livro-teste/02-meio.md"),
        relatorio_meio_md(),
    );
    dir
}

fn criar_raiz_com_dois_livros() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    for (slug, titulo, objetivo) in [
        ("alfa", "Livro Alfa", "Aprender o livro alfa"),
        ("beta", "Livro Beta", "Aprender o livro beta"),
    ] {
        criar_pdf(&raiz.join("livros").join(format!("{slug}.pdf")), 80);
        escrever(
            &raiz
                .join("relatorios")
                .join(slug)
                .join("objetivo.md"),
            &objetivo_md(titulo, &format!("livros/{slug}.pdf"), objetivo),
        );
        escrever(
            &raiz.join("relatorios").join(slug).join("00-mapa.md"),
            mapa_md(),
        );
        escrever(
            &raiz.join("relatorios").join(slug).join("01-base.md"),
            relatorio_base_md(),
        );
        escrever(
            &raiz.join("relatorios").join(slug).join("02-meio.md"),
            relatorio_meio_md(),
        );
    }
    dir
}

fn criar_raiz_com_epub() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_epub_minimo(&raiz.join("livros/epub-teste.epub"));
    escrever(
        &raiz.join("relatorios/epub-teste/objetivo.md"),
        &objetivo_md(
            "Livro Epub",
            "livros/epub-teste.epub",
            "Ler o texto editorial do EPUB",
        ),
    );
    escrever(
        &raiz.join("relatorios/epub-teste/00-mapa.md"),
        r#"# Mapa do livro — Livro Epub

## 1. Tese central

Ler o texto editorial do EPUB.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Um | 1–1 | 🔴 | 01-um.md |
| 2 | Dois | 2–2 | 🟡 | 02-dois.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Trade-offs | 1 | 1 |
"#,
    );
    escrever(
        &raiz.join("relatorios/epub-teste/01-um.md"),
        r#"# Capítulo 1 — Um

## Ideia central

A arquitetura de software exige trade-offs (p. 1).

## Perguntas de fixação

1. O que a arquitetura exige? (p. 1)
   - resposta: trade-offs entre características
"#,
    );
    escrever(
        &raiz.join("relatorios/epub-teste/02-dois.md"),
        r#"# Capítulo 2 — Dois

## Ideia central

Padrões evoluem (p. 2).

## Perguntas de fixação

1. Como os padrões evoluem? (p. 2)
   - resposta: com trade-offs
"#,
    );
    dir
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

fn executar_app_em_tempo(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    time: f64,
    eventos: Vec<Event>,
) -> egui::FullOutput {
    let entrada = RawInput {
        screen_rect: Some(screen),
        time: Some(time),
        events: eventos,
        ..Default::default()
    };
    ctx.run(entrada, |ctx| app.mostrar(ctx))
}

fn textos_lista_da_saida(saida: &egui::FullOutput) -> Vec<String> {
    let mut textos = Vec::new();
    for clipped in &saida.shapes {
        coletar_shape(&clipped.shape, &mut textos);
    }
    textos
}

fn textos_da_saida(saida: &egui::FullOutput) -> String {
    textos_lista_da_saida(saida).join(" ")
}

fn executar_app_em(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    eventos: Vec<Event>,
) -> egui::FullOutput {
    executar_app_em_tempo(app, ctx, screen, 0.0, eventos)
}

fn executar_app(app: &mut AppLeitor, ctx: &egui::Context, eventos: Vec<Event>) -> String {
    let saida = executar_app_em(app, ctx, tela_input(), eventos);
    textos_da_saida(&saida)
}

fn aquecer_app(app: &mut AppLeitor, ctx: &egui::Context) {
    executar_app(app, ctx, Vec::new());
    executar_app(app, ctx, Vec::new());
}

fn aquecer_app_em(app: &mut AppLeitor, ctx: &egui::Context, screen: Rect) {
    let _ = executar_app_em_tempo(app, ctx, screen, 0.0, Vec::new());
    let _ = executar_app_em_tempo(app, ctx, screen, 0.016, Vec::new());
}

fn coletar_bordas_acento(shape: &egui::Shape, bordas: &mut Vec<Rect>) {
    match shape {
        egui::Shape::Rect(retangulo)
            if retangulo.stroke.color == tema::ACENTO_PRIMARIO
                && retangulo.stroke.width >= 1.0 =>
        {
            bordas.push(retangulo.rect);
        }
        egui::Shape::Vec(formas) => {
            for forma in formas {
                coletar_bordas_acento(forma, bordas);
            }
        }
        _ => {}
    }
}

fn bordas_acento_da_saida(saida: &egui::FullOutput) -> Vec<Rect> {
    let mut bordas = Vec::new();
    for clipped in &saida.shapes {
        coletar_bordas_acento(&clipped.shape, &mut bordas);
    }
    bordas
}

fn card_da_borda(borda: Rect, cards: &[Rect]) -> Option<usize> {
    cards
        .iter()
        .position(|card| card.expand(2.0).contains(borda.center()))
}

fn quadro_de_tamanho(largura: f32, altura: f32) -> Rect {
    Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, altura))
}

fn clicar_com_quadros(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    pos: Pos2,
    tempo: &mut f64,
) {
    *tempo += 0.016;
    let _ = executar_app_em_tempo(
        app,
        ctx,
        screen,
        *tempo,
        vec![Event::PointerMoved(pos)],
    );
    for _ in 0..2 {
        *tempo += 0.016;
        let _ = executar_app_em_tempo(app, ctx, screen, *tempo, Vec::new());
    }
    *tempo += 0.016;
    let _ = executar_app_em_tempo(
        app,
        ctx,
        screen,
        *tempo,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::default(),
        }],
    );
    for _ in 0..2 {
        *tempo += 0.016;
        let _ = executar_app_em_tempo(app, ctx, screen, *tempo, Vec::new());
    }
    *tempo += 0.016;
    let _ = executar_app_em_tempo(
        app,
        ctx,
        screen,
        *tempo,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
    );
}

fn clicar_app(app: &mut AppLeitor, ctx: &egui::Context, pos: Pos2) {
    for pressed in [true, false] {
        executar_app(
            app,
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

fn clicar_acao_card(app: &mut AppLeitor, ctx: &egui::Context, indice: usize, mapa: bool) {
    aquecer_app(app, ctx);
    let card = app
        .biblioteca
        .geometria()
        .cards
        .get(indice)
        .copied()
        .expect("card da biblioteca deveria existir");
    executar_app(app, ctx, vec![Event::PointerMoved(card.center())]);
    let card_destacado = card.translate(egui::vec2(0.0, -4.0));
    let pos = if mapa {
        Pos2::new(card_destacado.right() - 36.0, card_destacado.bottom() - 24.0)
    } else {
        Pos2::new(card_destacado.left() + 40.0, card_destacado.bottom() - 24.0)
    };
    clicar_app(app, ctx, pos);
}

#[test]
fn navegacao_completa_biblioteca_mapa_estudio_fixacao_mapa_enviar() {
    let dir = criar_raiz_com_livro();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    aquecer_app(&mut app, &ctx);

    assert_eq!(app.tela_atual, TelaAtual::Biblioteca);
    assert_eq!(app.resumos.len(), 1);
    assert_eq!(app.resumos[0].slug, "livro-teste");

    // Biblioteca -> Mapa pelo botão "Mapa" do card.
    clicar_acao_card(&mut app, &ctx, 0, true);
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    let mapa = app.mapa.as_ref().expect("tela Mapa aberta");
    assert_eq!(mapa.slug, "livro-teste");
    assert_eq!(mapa.capitulos.len(), 3);
    assert!(mapa.capitulos[0].relatorio_pronto);
    assert!(mapa.capitulos[1].relatorio_pronto);
    assert!(!mapa.capitulos[2].relatorio_pronto);

    // Mapa -> Estúdio pelo capítulo 1, na página 15 (1 impressa + offset 14).
    aquecer_app(&mut app, &ctx);
    let geo_mapa = app.mapa.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo_mapa.linhas[0].center());
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.slug_estudio.as_deref(), Some("livro-teste"));
    assert_eq!(app.numero_estudio, Some(1));
    let estudio = app.estudio.as_ref().expect("tela Estúdio aberta");
    assert_eq!(estudio.pagina_atual, 15);
    assert_eq!(estudio.total_paginas, 80);
    assert!(estudio.erro_pdf.is_none(), "motor PDF deveria abrir: {:?}", estudio.erro_pdf);
    assert!(estudio.capitulo.contains("Capítulo 1 — Base"));
    assert_eq!(estudio.capitulos.len(), 3);

    // Avança uma página do PDF no Estúdio e verifica persistência imediata.
    aquecer_app(&mut app, &ctx);
    let geo_estudio = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo_estudio.proxima.center());
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 16);
    let estado_salvo = estado::carregar_estado(dir.path());
    let ultima = estado_salvo.ultima_leitura.expect("ultima_leitura salva");
    assert_eq!(ultima.livro_slug, "livro-teste");
    assert_eq!(ultima.capitulo_id, "01");
    assert_eq!(ultima.pagina_pdf, 16);

    // Estúdio -> Fixação pela aba Fixação.
    aquecer_app(&mut app, &ctx);
    let geo_estudio = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo_estudio.abas[2].center());
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    let fixacao = app.fixacao.as_ref().expect("tela Fixação aberta");
    assert_eq!(fixacao.livro, "Livro Teste");
    assert_eq!(fixacao.livro_slug, "livro-teste");
    assert_eq!(fixacao.capitulo_selecionado, Some(1));
    assert_eq!(fixacao.perguntas.len(), 3);

    // Revela o gabarito da primeira pergunta e verifica persistência.
    aquecer_app(&mut app, &ctx);
    let geo_fix = app.fixacao.as_ref().unwrap().geometria();
    let pergunta0 = &geo_fix.perguntas[0];
    clicar_app(
        &mut app,
        &ctx,
        pergunta0
            .botao_revelar
            .expect("botão revelar disponível")
            .center(),
    );
    assert!(app
        .fixacao
        .as_ref()
        .unwrap()
        .estado_local
        .respostas
        .values()
        .any(|resposta| resposta.gabarito_revelado));
    let salvo = estado::carregar_estado(dir.path());
    assert!(salvo.respostas.values().any(|resposta| resposta.gabarito_revelado));

    // Responde à primeira pergunta pelo textarea e verifica pelo botão.
    aquecer_app(&mut app, &ctx);
    let geo_fix = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(
        &mut app,
        &ctx,
        geo_fix.perguntas[0]
            .textarea
            .expect("textarea da pergunta ativa")
            .center(),
    );
    executar_app(
        &mut app,
        &ctx,
        vec![Event::Text(
            "Trade-offs escolhem qual característica priorizar.".to_string(),
        )],
    );
    let geo_fix = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(
        &mut app,
        &ctx,
        geo_fix.perguntas[0]
            .botao_verificar
            .expect("botão verificar disponível")
            .center(),
    );
    let fixacao = app.fixacao.as_ref().unwrap();
    assert!(fixacao.respondidas() >= 1);
    assert_eq!(fixacao.perguntas[0].estado, EstadoPergunta::Respondida);
    let salvo = estado::carregar_estado(dir.path());
    assert!(salvo
        .respostas
        .values()
        .any(|resposta| resposta.verificada && !resposta.texto_usuario.trim().is_empty()));

    // Fixação -> Estúdio pela aba Leitura.
    aquecer_app(&mut app, &ctx);
    let geo_fix = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo_fix.abas[1].center());
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert!(app.estudio.as_ref().unwrap().capitulo.contains("Capítulo 1 — Base"));

    // Estúdio -> Mapa pela aba Mapa.
    aquecer_app(&mut app, &ctx);
    let geo_estudio = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo_estudio.abas[0].center());
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    assert_eq!(app.mapa.as_ref().unwrap().slug, "livro-teste");

    // Mapa -> Biblioteca e Biblioteca -> Enviar pelo botão "+ Adicionar livro".
    app.abrir_biblioteca();
    aquecer_app(&mut app, &ctx);
    let geo_bib = app.biblioteca.geometria();
    clicar_app(
        &mut app,
        &ctx,
        Pos2::new(geo_bib.cabecalho.right() - 80.0, geo_bib.cabecalho.center().y),
    );
    assert_eq!(app.tela_atual, TelaAtual::Enviar);
    let enviar = app.enviar.as_ref().expect("tela Enviar aberta");
    assert!(enviar.arquivo.is_none());
}

#[test]
fn ctrl_k_global_volta_para_biblioteca_e_foca_busca_em_qualquer_tela() {
    let dir = criar_raiz_com_livro();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    aquecer_app(&mut app, &ctx);

    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };

    for tela in [
        TelaAtual::Mapa,
        TelaAtual::Estudio,
        TelaAtual::Fixacao,
        TelaAtual::Enviar,
    ] {
        match tela {
            TelaAtual::Mapa => {
                assert!(app.abrir_mapa("livro-teste"));
            }
            TelaAtual::Estudio => {
                assert!(app.abrir_estudio("livro-teste", Some(1), Some(15)));
            }
            TelaAtual::Fixacao => {
                assert!(app.abrir_fixacao("livro-teste", Some(1), None));
            }
            TelaAtual::Enviar => {
                app.abrir_enviar_novo();
            }
            TelaAtual::Biblioteca => {}
        }
        aquecer_app(&mut app, &ctx);
        assert_eq!(app.tela_atual, tela);
        executar_app(&mut app, &ctx, vec![tecla(Key::K, ctrl)]);
        assert_eq!(app.tela_atual, TelaAtual::Biblioteca);
        assert!(app.biblioteca.busca_focada, "Ctrl+K deveria focar a busca");
        executar_app(&mut app, &ctx, vec![Event::Text("Livro".to_string())]);
        assert_eq!(app.biblioteca.busca, "Livro");
        assert_eq!(app.biblioteca.livros_visiveis().len(), 1);
        executar_app(
            &mut app,
            &ctx,
            vec![tecla(Key::Escape, Modifiers::default())],
        );
        assert!(app.biblioteca.busca.is_empty());
    }
}

#[test]
fn estado_persiste_entre_duas_instancias_e_retomar_leitura_abre_pagina() {
    let dir = criar_raiz_com_livro();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);

    {
        let mut app = AppLeitor::nova(dir.path());
        assert!(app.abrir_estudio("livro-teste", Some(1), Some(15)));
        aquecer_app(&mut app, &ctx);
        let geo = app.estudio.as_ref().unwrap().geometria();
        clicar_app(&mut app, &ctx, geo.proxima.center());
        assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 16);

        assert!(app.abrir_fixacao("livro-teste", Some(1), Some(16)));
        aquecer_app(&mut app, &ctx);
        let geo = app.fixacao.as_ref().unwrap().geometria();
        clicar_app(
            &mut app,
            &ctx,
            geo.perguntas[0]
                .botao_revelar
                .expect("botão revelar")
                .center(),
        );
        aquecer_app(&mut app, &ctx);
        let geo = app.fixacao.as_ref().unwrap().geometria();
        clicar_app(
            &mut app,
            &ctx,
            geo.perguntas[0].textarea.expect("textarea").center(),
        );
        executar_app(
            &mut app,
            &ctx,
            vec![Event::Text("Trade-offs priorizam características.".to_string())],
        );
        let geo = app.fixacao.as_ref().unwrap().geometria();
        clicar_app(
            &mut app,
            &ctx,
            geo.perguntas[0]
                .botao_verificar
                .expect("botão verificar")
                .center(),
        );
        assert_eq!(
            app.fixacao.as_ref().unwrap().perguntas[0].estado,
            EstadoPergunta::Respondida
        );
    }

    let salvo = estado::carregar_estado(dir.path());
    let ultima = salvo.ultima_leitura.clone().expect("ultima_leitura persistida");
    assert_eq!(ultima.livro_slug, "livro-teste");
    assert_eq!(ultima.capitulo_id, "01");
    assert_eq!(ultima.pagina_pdf, 16);
    assert!(salvo
        .respostas
        .values()
        .any(|resposta| resposta.verificada && resposta.gabarito_revelado));

    let ctx2 = egui::Context::default();
    ctx2.set_pixels_per_point(1.0);
    let mut app2 = AppLeitor::nova(dir.path());
    aquecer_app(&mut app2, &ctx2);
    assert_eq!(app2.estado.ultima_leitura.as_ref().map(|u| u.pagina_pdf), Some(16));
    let retomar = app2
        .biblioteca
        .retomar
        .as_ref()
        .expect("faixa Retomar leitura preenchida");
    assert_eq!(retomar.slug, "livro-teste");
    assert_eq!(retomar.pill_pagina, "p. 16 no PDF");

    let geo = app2.biblioteca.geometria();
    let retomar_rect = geo.retomar.expect("faixa Retomar visível");
    clicar_app(
        &mut app2,
        &ctx2,
        Pos2::new(retomar_rect.right() - 80.0, retomar_rect.center().y),
    );
    assert_eq!(app2.tela_atual, TelaAtual::Estudio);
    assert_eq!(app2.slug_estudio.as_deref(), Some("livro-teste"));
    assert_eq!(app2.numero_estudio, Some(1));
    assert_eq!(app2.estudio.as_ref().unwrap().pagina_atual, 16);

    assert!(app2.abrir_fixacao("livro-teste", Some(1), None));
    aquecer_app(&mut app2, &ctx2);
    let fixacao = app2.fixacao.as_ref().unwrap();
    assert_eq!(fixacao.perguntas[0].estado, EstadoPergunta::Respondida);
    assert!(fixacao.perguntas[0].gabarito_revelado);
    assert!(fixacao
        .perguntas[0]
        .resposta
        .contains("Trade-offs priorizam"));
}

#[test]
fn card_sem_mapa_abre_enviar_precarregado_com_arquivo_existente() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/sem-mapa.pdf"), 5);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    aquecer_app(&mut app, &ctx);
    assert_eq!(app.resumos.len(), 1);
    assert_eq!(app.resumos[0].slug, "sem-mapa");
    assert!(app.resumos[0].mapa.is_none());

    clicar_acao_card(&mut app, &ctx, 0, true);
    assert_eq!(app.tela_atual, TelaAtual::Enviar);
    let enviar = app.enviar.as_ref().expect("tela Enviar aberta");
    let arquivo = enviar.arquivo.as_ref().expect("arquivo pré-carregado");
    assert_eq!(arquivo.nome, "sem-mapa.pdf");
    assert_eq!(
        arquivo.caminho.as_deref(),
        Some(raiz.join("livros/sem-mapa.pdf").as_path())
    );
    assert!(enviar.modo_preexistente());
}

#[test]
fn ingestao_pela_tela_enviar_recarrega_biblioteca_e_abre_mapa_do_livro_criado() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    let origem = raiz.join("entrada/novo-livro.pdf");
    criar_pdf(&origem, 6);

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    aquecer_app(&mut app, &ctx);
    app.abrir_enviar_novo();
    aquecer_app(&mut app, &ctx);

    // Usa o seletor injetado pela tela Enviar, como o diálogo nativo faria.
    {
        let caminho = origem.clone();
        let enviar = app.enviar.as_mut().expect("tela Enviar");
        enviar.definir_seletor_arquivo(move || Some(caminho.clone()));
    }
    let geo = app.enviar.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.botao_arquivo.center());
    assert!(app.enviar.as_ref().unwrap().arquivo.is_some());
    assert_eq!(
        app.enviar
            .as_ref()
            .unwrap()
            .arquivo
            .as_ref()
            .unwrap()
            .nome,
        "novo-livro.pdf"
    );

    app.enviar.as_mut().unwrap().objetivo =
        "Dominar integração ponta a ponta".to_string();
    aquecer_app(&mut app, &ctx);
    let geo = app.enviar.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.botao_gerar.center());

    let inicio = Instant::now();
    while app.tela_atual == TelaAtual::Enviar && inicio.elapsed() < Duration::from_secs(15) {
        executar_app(&mut app, &ctx, Vec::new());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        app.tela_atual,
        TelaAtual::Mapa,
        "após ingestão o app deveria abrir o mapa do livro criado"
    );
    assert!(raiz.join("livros/novo-livro.pdf").is_file());
    assert!(raiz.join("relatorios/novo-livro/00-mapa.md").is_file());
    assert!(raiz.join("relatorios/novo-livro/objetivo.md").is_file());
    assert!(app.resumos.iter().any(|resumo| resumo.slug == "novo-livro"));
    assert!(app.biblioteca.livros_visiveis().iter().any(|livro| livro.slug == "novo-livro"));
    let mapa = app.mapa.as_ref().expect("tela Mapa do livro criado");
    assert_eq!(mapa.slug, "novo-livro");
    assert!(app.estado.ultima_leitura.is_none());
}

#[test]
fn epub_no_estudio_e_na_fixacao_usa_modo_fallback_textual() {
    let dir = criar_raiz_com_epub();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    aquecer_app(&mut app, &ctx);

    assert!(app.abrir_estudio("epub-teste", Some(1), Some(1)));
    aquecer_app(&mut app, &ctx);
    let estudio = app.estudio.as_ref().expect("Estúdio aberto para EPUB");
    assert_eq!(estudio.total_paginas, 2);
    assert!(
        estudio.modo_fallback,
        "EPUB deveria usar modo fallback textual no Estúdio"
    );
    assert!(estudio.erro_pdf.is_none(), "EPUB deveria abrir sem erro: {:?}", estudio.erro_pdf);
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        textos.contains("trade-offs"),
        "texto editorial do EPUB deveria aparecer no Estúdio: {textos}"
    );

    assert!(app.abrir_fixacao("epub-teste", Some(1), None));
    aquecer_app(&mut app, &ctx);
    let fixacao = app.fixacao.as_ref().expect("Fixação aberta para EPUB");
    assert_eq!(fixacao.pdf.total_paginas, 2);
    assert!(
        fixacao.modo_fallback_pdf,
        "EPUB deveria usar modo fallback textual na Fixação"
    );
    let texto_pagina = fixacao.texto_pagina_pdf.as_deref().unwrap_or("");
    assert!(
        texto_pagina.contains("trade-offs"),
        "texto do capítulo EPUB deveria estar disponível na Fixação: {texto_pagina}"
    );
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        textos.contains("trade-offs"),
        "texto editorial do EPUB deveria aparecer na Fixação: {textos}"
    );
}

#[test]
fn merge_na_fixacao_preserva_respostas_e_progresso_de_outra_instancia() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    assert!(app.abrir_fixacao("livro-teste", Some(1), None));

    // Outra instância gravou respostas, progresso e última leitura depois que
    // esta instância carregou o estado do disco.
    let mut disco = estado::carregar_estado(raiz);
    disco.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "livro-teste".to_string(),
        capitulo_id: "01".to_string(),
        capitulo_titulo: "Capítulo 1 — Base".to_string(),
        pagina_pdf: 50,
    });
    disco.progresso_livros.insert("livro-teste".to_string(), 70);
    disco.progresso_livros.insert("outro-livro".to_string(), 40);
    disco
        .progresso_capitulos
        .entry("livro-teste".to_string())
        .or_default()
        .insert("01".to_string(), 80);
    disco.respostas.insert(
        "outra-instancia::01::hash".to_string(),
        estado::RespostaSalva {
            texto_usuario: "Resposta de outra instância".to_string(),
            verificada: true,
            gabarito_revelado: true,
        },
    );
    estado::salvar_estado(raiz, &disco).expect("gravar estado da outra instância");

    // Esta instância só altera localmente a própria resposta e um progresso menor.
    let fixacao = app.fixacao.as_mut().expect("Fixação aberta");
    fixacao
        .estado_local
        .progresso_livros
        .insert("livro-teste".to_string(), 30);
    fixacao
        .estado_local
        .progresso_livros
        .insert("novo-livro".to_string(), 10);
    fixacao
        .estado_local
        .progresso_capitulos
        .entry("livro-teste".to_string())
        .or_default()
        .insert("01".to_string(), 20);
    fixacao.estado_local.respostas.insert(
        "esta-instancia::01::hash".to_string(),
        estado::RespostaSalva {
            texto_usuario: "Resposta desta instância".to_string(),
            verificada: true,
            gabarito_revelado: false,
        },
    );

    aquecer_app(&mut app, &ctx);
    // Um frame extra garante que o estado mesclado não é regravado como se
    // tivesse removido as chaves da outra instância.
    executar_app(&mut app, &ctx, Vec::new());

    let salvo = estado::carregar_estado(raiz);
    assert_eq!(salvo.progresso_livros.get("livro-teste"), Some(&70));
    assert_eq!(salvo.progresso_livros.get("outro-livro"), Some(&40));
    assert_eq!(salvo.progresso_livros.get("novo-livro"), Some(&10));
    assert_eq!(
        salvo
            .progresso_capitulos
            .get("livro-teste")
            .and_then(|capitulos| capitulos.get("01")),
        Some(&80)
    );
    assert!(salvo.respostas.contains_key("outra-instancia::01::hash"));
    assert!(salvo.respostas.contains_key("esta-instancia::01::hash"));
    assert_eq!(
        salvo.ultima_leitura.as_ref().map(|ultima| ultima.pagina_pdf),
        Some(50),
        "Fixação sem alteração local de última leitura deveria preservar a do disco"
    );
    assert_eq!(app.estado.progresso_livros.get("livro-teste"), Some(&70));
    assert!(app.estado.respostas.contains_key("outra-instancia::01::hash"));
}

#[test]
fn merge_no_estudio_preserva_respostas_e_progresso_do_disco() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    app.estado
        .progresso_livros
        .insert("livro-teste".to_string(), 20);

    let mut disco = estado::carregar_estado(raiz);
    disco.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "livro-teste".to_string(),
        capitulo_id: "02".to_string(),
        capitulo_titulo: "Capítulo 2 — Meio".to_string(),
        pagina_pdf: 50,
    });
    disco.progresso_livros.insert("livro-teste".to_string(), 70);
    disco.progresso_livros.insert("outro-livro".to_string(), 40);
    disco.respostas.insert(
        "outra-instancia::02::hash".to_string(),
        estado::RespostaSalva {
            texto_usuario: "Resposta preservada".to_string(),
            verificada: true,
            gabarito_revelado: true,
        },
    );
    estado::salvar_estado(raiz, &disco).expect("gravar estado do disco");

    assert!(app.abrir_estudio("livro-teste", Some(1), Some(16)));
    aquecer_app(&mut app, &ctx);

    let salvo = estado::carregar_estado(raiz);
    assert_eq!(salvo.progresso_livros.get("livro-teste"), Some(&70));
    assert_eq!(salvo.progresso_livros.get("outro-livro"), Some(&40));
    assert!(salvo.respostas.contains_key("outra-instancia::02::hash"));
    assert_eq!(salvo.respostas["outra-instancia::02::hash"].texto_usuario, "Resposta preservada");
    let ultima = salvo.ultima_leitura.expect("última leitura atualizada");
    assert_eq!(ultima.livro_slug, "livro-teste");
    assert_eq!(ultima.pagina_pdf, 16);
}

#[test]
fn fixacao_com_pdf_ausente_mostra_estado_de_arquivo_ausente() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    fs::remove_file(raiz.join("livros/livro-teste.pdf")).expect("remover PDF do livro");
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);

    assert!(app.abrir_fixacao("livro-teste", Some(1), None));
    let fixacao = app.fixacao.as_ref().expect("Fixação aberta sem PDF");
    assert_eq!(fixacao.pdf.total_paginas, 0);
    assert_eq!(fixacao.pdf.pagina_atual, 0);
    assert!(!fixacao.pdf.mostrar_destaque);
    assert_eq!(fixacao.pdf.pagina_destaque_pdf, None);
    assert_eq!(fixacao.pdf.titulo_pagina, "Arquivo do livro ausente");
    assert_eq!(fixacao.pdf.folha_rodape, "PDF indisponivel");
    assert_eq!(fixacao.pdf.paragrafos.len(), 1);
    assert!(
        fixacao.pdf.paragrafos[0].contains("Arquivo do livro não encontrado"),
        "mensagem de erro do motor deveria aparecer: {:?}",
        fixacao.pdf.paragrafos
    );
    assert!(fixacao.pdf.paragrafos_secundarios.is_empty());

    aquecer_app(&mut app, &ctx);
    let fixacao = app.fixacao.as_ref().expect("Fixação continua aberta");
    assert_eq!(fixacao.pdf.total_paginas, 0);
    assert_eq!(fixacao.pdf.pagina_atual, 0);
    assert_eq!(fixacao.pdf.titulo_pagina, "Arquivo do livro ausente");
}

#[test]
fn fixacao_abre_na_pagina_da_pergunta_ativa_e_limpa_destaque_para_pagina_explicita() {
    let dir = criar_raiz_com_livro();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());

    assert!(app.abrir_estudio("livro-teste", Some(1), Some(40)));
    aquecer_app(&mut app, &ctx);
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 40);

    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.abas[2].center());
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    let fixacao = app.fixacao.as_ref().expect("Fixação aberta");
    assert_eq!(
        fixacao.pdf.pagina_atual, 20,
        "Fixação deveria abrir na página da pergunta ativa (6 + offset 14)"
    );
    assert!(fixacao.pdf.mostrar_destaque);
    assert_eq!(fixacao.pdf.pagina_destaque_pdf, Some(20));

    assert!(app.abrir_fixacao("livro-teste", Some(1), Some(30)));
    let fixacao = app.fixacao.as_ref().unwrap();
    assert_eq!(fixacao.pdf.pagina_atual, 30);
    assert!(
        !fixacao.pdf.mostrar_destaque,
        "página explícita diferente deveria limpar o destaque herdado"
    );
    assert_eq!(fixacao.pdf.pagina_destaque_pdf, None);

    assert!(app.abrir_fixacao("livro-teste", Some(1), Some(20)));
    let fixacao = app.fixacao.as_ref().unwrap();
    assert_eq!(fixacao.pdf.pagina_atual, 20);
    assert!(fixacao.pdf.mostrar_destaque);
    assert_eq!(fixacao.pdf.pagina_destaque_pdf, Some(20));
}

#[test]
fn faixa_retomar_escondida_quando_slug_da_ultima_leitura_nao_existe() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut estado_salvo = estado::carregar_estado(raiz);
    estado_salvo.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "livro-excluido".to_string(),
        capitulo_id: "01".to_string(),
        capitulo_titulo: "Capítulo 1 — Excluído".to_string(),
        pagina_pdf: 12,
    });
    estado::salvar_estado(raiz, &estado_salvo).expect("gravar última leitura inválida");

    let mut app = AppLeitor::nova(raiz);
    assert!(
        app.biblioteca.retomar.is_none(),
        "faixa Retomar não deveria existir para slug fora de resumos"
    );
    aquecer_app(&mut app, &ctx);
    assert_eq!(app.tela_atual, TelaAtual::Biblioteca);
    assert!(app.biblioteca.retomar.is_none());

    // Também não deve reaparecer após recarregar a biblioteca.
    estado_salvo.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "outro-excluido".to_string(),
        capitulo_id: "02".to_string(),
        capitulo_titulo: "Capítulo 2 — Outro".to_string(),
        pagina_pdf: 30,
    });
    estado::salvar_estado(raiz, &estado_salvo).expect("gravar outra última leitura inválida");
    app.recarregar_biblioteca();
    assert!(app.biblioteca.retomar.is_none());

    // Com um slug existente a faixa volta a aparecer.
    estado_salvo.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "livro-teste".to_string(),
        capitulo_id: "01".to_string(),
        capitulo_titulo: "Capítulo 1 — Base".to_string(),
        pagina_pdf: 15,
    });
    estado::salvar_estado(raiz, &estado_salvo).expect("gravar última leitura válida");
    app.recarregar_biblioteca();
    assert!(app.biblioteca.retomar.is_some());
}

#[test]
fn progresso_livros_atualiza_no_estudio_e_aparece_em_leitura() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);

    assert!(app.abrir_estudio("livro-teste", Some(1), Some(15)));
    let salvo = estado::carregar_estado(raiz);
    assert_eq!(
        salvo.progresso_livros.get("livro-teste"),
        Some(&18),
        "15 de 80 páginas deveria gravar 18%"
    );

    aquecer_app(&mut app, &ctx);
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.proxima.center());
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 16);
    let salvo = estado::carregar_estado(raiz);
    assert_eq!(
        salvo.progresso_livros.get("livro-teste"),
        Some(&20),
        "16 de 80 páginas deveria gravar 20%"
    );

    app.abrir_biblioteca();
    assert_eq!(app.resumos.len(), 1);
    assert_eq!(app.resumos[0].progresso_pct, 20);
    app.biblioteca.filtro = FiltroBiblioteca::EmLeitura;
    let visiveis = app.biblioteca.livros_visiveis();
    assert_eq!(visiveis.len(), 1);
    assert_eq!(visiveis[0].slug, "livro-teste");
}

#[test]
fn ctrl_k_e_ignorado_enquanto_enviar_esta_carregando() {
    let dir = criar_raiz_com_livro();
    let raiz = dir.path();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    app.abrir_enviar_novo();
    app.enviar.as_mut().expect("tela Enviar").carregando = true;
    aquecer_app(&mut app, &ctx);
    assert_eq!(app.tela_atual, TelaAtual::Enviar);
    assert!(app.enviar.as_ref().unwrap().carregando);

    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    executar_app(&mut app, &ctx, vec![tecla(Key::K, ctrl)]);
    assert_eq!(
        app.tela_atual,
        TelaAtual::Enviar,
        "Ctrl+K não deveria abandonar a ingestão em andamento"
    );
    assert!(app.enviar.as_ref().unwrap().carregando);
    assert!(!app.biblioteca.busca_focada);

    app.enviar.as_mut().unwrap().carregando = false;
    executar_app(&mut app, &ctx, vec![tecla(Key::K, ctrl)]);
    assert_eq!(app.tela_atual, TelaAtual::Biblioteca);
    assert!(app.biblioteca.busca_focada);
}

#[test]
fn destaque_por_ponteiro_fica_so_no_card_sob_ponteiro_em_tres_tamanhos() {
    let tamanhos = [(1440.0, 900.0), (1920.0, 1057.0), (960.0, 640.0)];
    let dir = criar_raiz_com_dois_livros();
    for (largura, altura) in tamanhos {
        let screen = quadro_de_tamanho(largura, altura);
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        aquecer_app_em(&mut app, &ctx, screen);
        let cards = app.biblioteca.geometria().cards;
        assert_eq!(
            cards.len(),
            2,
            "{largura}x{altura} deveria ter dois cards na biblioteca"
        );
        let mut tempo = 0.032;
        for (indice, card) in cards.iter().enumerate() {
            for fracao in [0.1_f32, 0.5, 0.9] {
                let pos = Pos2::new(card.left() + card.width() * fracao, card.center().y);
                tempo += 0.016;
                let saida = executar_app_em_tempo(
                    &mut app,
                    &ctx,
                    screen,
                    tempo,
                    vec![Event::PointerMoved(pos)],
                );
                let bordas = bordas_acento_da_saida(&saida);
                assert_eq!(
                    bordas.len(),
                    1,
                    "{largura}x{altura} card {indice} em {:.0}%: só um card deveria ficar destacado, bordas={bordas:?}",
                    fracao * 100.0
                );
                assert_eq!(
                    card_da_borda(bordas[0], &cards),
                    Some(indice),
                    "{largura}x{altura} card {indice} em {:.0}%: borda {bordas:?} apontou para outro card",
                    fracao * 100.0
                );
            }
        }
    }
}

#[test]
fn rotulos_abrir_leitor_e_mapa_ficam_visiveis_sobre_botao_por_oito_quadros() {
    let tamanhos = [(1440.0, 900.0), (1920.0, 1057.0), (960.0, 640.0)];
    let dir = criar_raiz_com_dois_livros();
    for (largura, altura) in tamanhos {
        for alvo in ["Abrir leitor", "Mapa"] {
            let screen = quadro_de_tamanho(largura, altura);
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = AppLeitor::nova(dir.path());
            aquecer_app_em(&mut app, &ctx, screen);
            let cards = app.biblioteca.geometria().cards;
            assert_eq!(cards.len(), 2);
            let card = cards[0];
            let pos = if alvo == "Abrir leitor" {
                Pos2::new(card.left() + 40.0, card.bottom() - 24.0)
            } else {
                Pos2::new(card.right() - 36.0, card.bottom() - 24.0)
            };
            let mut tempo = 0.032;
            tempo += 0.016;
            let _ = executar_app_em_tempo(
                &mut app,
                &ctx,
                screen,
                tempo,
                vec![Event::PointerMoved(pos)],
            );
            for quadro in 0..8 {
                tempo += 0.016;
                let saida = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
                let textos = textos_lista_da_saida(&saida);
                let abrir = textos
                    .iter()
                    .filter(|texto| texto.as_str() == "Abrir leitor")
                    .count();
                let mapa = textos
                    .iter()
                    .filter(|texto| texto.as_str() == "Mapa")
                    .count();
                assert_eq!(
                    abrir,
                    cards.len(),
                    "{largura}x{altura} alvo {alvo} quadro {quadro}: Abrir leitor deveria aparecer em todos os cards: {textos:?}"
                );
                assert_eq!(
                    mapa,
                    cards.len(),
                    "{largura}x{altura} alvo {alvo} quadro {quadro}: Mapa deveria aparecer em todos os cards: {textos:?}"
                );
            }
        }
    }
}

#[test]
fn cliques_no_card_e_nos_botoes_abrem_tela_do_livro_certo_em_tres_tamanhos() {
    let tamanhos = [(1440.0, 900.0), (1920.0, 1057.0), (960.0, 640.0)];
    for (largura, altura) in tamanhos {
        for alvo in ["Abrir leitor", "Mapa", "corpo"] {
            let dir = criar_raiz_com_dois_livros();
            let screen = quadro_de_tamanho(largura, altura);
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = AppLeitor::nova(dir.path());
            aquecer_app_em(&mut app, &ctx, screen);
            let cards = app.biblioteca.geometria().cards;
            assert_eq!(cards.len(), 2);
            let slug_esperado = app.resumos[1].slug.clone();
            assert_ne!(app.resumos[0].slug, slug_esperado);
            let card = cards[1];
            let pos = match alvo {
                "Abrir leitor" => Pos2::new(card.left() + 40.0, card.bottom() - 24.0),
                "Mapa" => Pos2::new(card.right() - 36.0, card.bottom() - 24.0),
                _ => card.center(),
            };
            let mut tempo = 0.032;
            clicar_com_quadros(&mut app, &ctx, screen, pos, &mut tempo);
            match alvo {
                "Mapa" => {
                    assert_eq!(
                        app.tela_atual,
                        TelaAtual::Mapa,
                        "{largura}x{altura}: clique em Mapa deveria abrir o Mapa"
                    );
                    let mapa = app.mapa.as_ref().expect("tela Mapa aberta");
                    assert_eq!(
                        mapa.slug, slug_esperado,
                        "{largura}x{altura}: Mapa deveria ser do livro clicado"
                    );
                    assert!(
                        app.estudio.is_none(),
                        "{largura}x{altura}: clique em Mapa não deveria abrir o Estúdio"
                    );
                }
                _ => {
                    assert_eq!(
                        app.tela_atual,
                        TelaAtual::Estudio,
                        "{largura}x{altura}: clique em {alvo} deveria abrir o Estúdio"
                    );
                    assert_eq!(
                        app.slug_estudio.as_deref(),
                        Some(slug_esperado.as_str()),
                        "{largura}x{altura}: Estúdio deveria ser do livro clicado"
                    );
                    assert!(app.estudio.is_some());
                }
            }
        }
    }
}

#[test]
fn clique_no_topo_do_icone_mapa_do_card_destacado_abre_mapa_em_tres_tamanhos() {
    let tamanhos = [(1440.0, 900.0), (1920.0, 1057.0), (960.0, 640.0)];
    for (largura, altura) in tamanhos {
        let dir = criar_raiz_com_dois_livros();
        let screen = quadro_de_tamanho(largura, altura);
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        aquecer_app_em(&mut app, &ctx, screen);
        let cards = app.biblioteca.geometria().cards;
        assert_eq!(
            cards.len(),
            2,
            "{largura}x{altura}: deveria ter dois cards na biblioteca"
        );
        let slug_esperado = app.resumos[1].slug.clone();
        assert_ne!(app.resumos[0].slug, slug_esperado);
        let card = cards[1];
        let pos = Pos2::new(card.right() - 36.0, card.bottom() - 35.0);
        let mut tempo = 0.032;
        clicar_com_quadros(&mut app, &ctx, screen, pos, &mut tempo);
        assert_eq!(
            app.tela_atual,
            TelaAtual::Mapa,
            "{largura}x{altura}: clique no topo do ícone de Mapa do card destacado deveria abrir o Mapa"
        );
        let mapa = app.mapa.as_ref().expect("tela Mapa aberta");
        assert_eq!(
            mapa.slug, slug_esperado,
            "{largura}x{altura}: Mapa deveria ser do livro clicado"
        );
        assert!(
            app.estudio.is_none(),
            "{largura}x{altura}: clique no ícone de Mapa não deveria abrir o Estúdio"
        );
    }
}

#[test]
fn ponteiro_fora_dos_cards_nao_destaca_nenhum_em_tres_tamanhos() {
    let tamanhos = [(1440.0, 900.0), (1920.0, 1057.0), (960.0, 640.0)];
    let dir = criar_raiz_com_dois_livros();
    for (largura, altura) in tamanhos {
        let screen = quadro_de_tamanho(largura, altura);
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        aquecer_app_em(&mut app, &ctx, screen);
        let cards = app.biblioteca.geometria().cards;
        assert_eq!(cards.len(), 2);
        let mut tempo = 0.032;
        tempo += 0.016;
        let _ = executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            tempo,
            vec![Event::PointerMoved(cards[0].center())],
        );
        tempo += 0.016;
        let _ = executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            tempo,
            vec![Event::PointerMoved(Pos2::new(100.0, 300.0))],
        );
        tempo += 0.016;
        let saida = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
        let bordas = bordas_acento_da_saida(&saida);
        assert!(
            bordas.is_empty(),
            "{largura}x{altura}: ponteiro fora dos cards não deveria destacar nenhum: {bordas:?}"
        );
    }
}
