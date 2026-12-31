use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::app::{AppLeitor, TelaAtual};
use leitura_just_in_time::biblioteca::FiltroBiblioteca;
use leitura_just_in_time::estado;
use leitura_just_in_time::ui::leitura::{self, ModoLeitura, Zoom};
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
                Operation::new(
                    "Tj",
                    vec![Object::string_literal(format!("Pagina {numero}"))],
                ),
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
    let opcoes = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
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
        zip.start_file(nome, opcoes)
            .expect("iniciar arquivo do EPUB");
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
            &raiz.join("relatorios").join(slug).join("objetivo.md"),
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
            if retangulo.stroke.color == tema::ACENTO_PRIMARIO && retangulo.stroke.width >= 1.0 =>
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

fn avancar_um_quadro(app: &mut AppLeitor, ctx: &egui::Context, screen: Rect, tempo: &mut f64) {
    *tempo += 0.016;
    let _ = executar_app_em_tempo(app, ctx, screen, *tempo, Vec::new());
}

fn clicar_com_quadros(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    pos: Pos2,
    tempo: &mut f64,
) {
    *tempo += 0.016;
    let _ = executar_app_em_tempo(app, ctx, screen, *tempo, vec![Event::PointerMoved(pos)]);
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

fn avancar_quadros(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    tempo: &mut f64,
    quadros: usize,
) {
    for _ in 0..quadros {
        *tempo += 0.016;
        let _ = executar_app_em_tempo(app, ctx, screen, *tempo, Vec::new());
    }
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
        Pos2::new(
            card_destacado.right() - 36.0,
            card_destacado.bottom() - 24.0,
        )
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
    assert!(
        estudio.erro_pdf.is_none(),
        "motor PDF deveria abrir: {:?}",
        estudio.erro_pdf
    );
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
    assert!(salvo
        .respostas
        .values()
        .any(|resposta| resposta.gabarito_revelado));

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
    assert!(app
        .estudio
        .as_ref()
        .unwrap()
        .capitulo
        .contains("Capítulo 1 — Base"));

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
        Pos2::new(
            geo_bib.cabecalho.right() - 80.0,
            geo_bib.cabecalho.center().y,
        ),
    );
    assert_eq!(app.tela_atual, TelaAtual::Enviar);
    let enviar = app.enviar.as_ref().expect("tela Enviar aberta");
    assert!(enviar.arquivo.is_none());
}

#[test]
fn ctrl_k_global_abre_a_busca_global_em_qualquer_tela() {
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
        assert_eq!(app.tela_atual, tela, "Ctrl+K não deve sair da tela");
        assert!(app.busca.aberta, "Ctrl+K deveria abrir a busca global");
        executar_app(&mut app, &ctx, vec![Event::Text("Conceito".to_string())]);
        assert_eq!(app.busca.texto, "Conceito");
        assert!(
            !app.busca.grupos.is_empty(),
            "busca global deveria achar conceitos"
        );
        executar_app(
            &mut app,
            &ctx,
            vec![tecla(Key::Escape, Modifiers::default())],
        );
        assert!(!app.busca.aberta);
        assert!(app.busca.texto.is_empty());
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
            vec![Event::Text(
                "Trade-offs priorizam características.".to_string(),
            )],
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
    let ultima = salvo
        .ultima_leitura
        .clone()
        .expect("ultima_leitura persistida");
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
    assert_eq!(
        app2.estado.ultima_leitura.as_ref().map(|u| u.pagina_pdf),
        Some(16)
    );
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
    assert!(fixacao.perguntas[0]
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
        app.enviar.as_ref().unwrap().arquivo.as_ref().unwrap().nome,
        "novo-livro.pdf"
    );

    app.enviar.as_mut().unwrap().objetivo = "Dominar integração ponta a ponta".to_string();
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
    assert!(app
        .biblioteca
        .livros_visiveis()
        .iter()
        .any(|livro| livro.slug == "novo-livro"));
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
    assert!(
        estudio.erro_pdf.is_none(),
        "EPUB deveria abrir sem erro: {:?}",
        estudio.erro_pdf
    );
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
        salvo
            .ultima_leitura
            .as_ref()
            .map(|ultima| ultima.pagina_pdf),
        Some(50),
        "Fixação sem alteração local de última leitura deveria preservar a do disco"
    );
    assert_eq!(app.estado.progresso_livros.get("livro-teste"), Some(&70));
    assert!(app
        .estado
        .respostas
        .contains_key("outra-instancia::01::hash"));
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
    assert_eq!(
        salvo.respostas["outra-instancia::02::hash"].texto_usuario,
        "Resposta preservada"
    );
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

    assert!(app.abrir_estudio("livro-teste", Some(1), Some(24)));
    aquecer_app(&mut app, &ctx);
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 24);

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

    assert!(app.abrir_fixacao("livro-teste", Some(1), Some(24)));
    let fixacao = app.fixacao.as_ref().unwrap();
    assert_eq!(fixacao.pdf.pagina_atual, 24);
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
    assert_eq!(app.tela_atual, TelaAtual::Enviar);
    assert!(app.busca.aberta);
    assert!(!app.biblioteca.busca_focada);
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TelaTopoTeste {
    Biblioteca,
    Mapa,
    Estudio,
    Fixacao,
    Enviar,
}

fn preparar_app_tela(dir: &Path, tela: TelaTopoTeste) -> AppLeitor {
    let mut app = AppLeitor::nova(dir);
    match tela {
        TelaTopoTeste::Biblioteca => {}
        TelaTopoTeste::Mapa => assert!(app.abrir_mapa("alfa")),
        TelaTopoTeste::Estudio => assert!(app.abrir_estudio("alfa", Some(1), None)),
        TelaTopoTeste::Fixacao => assert!(app.abrir_fixacao("alfa", Some(1), None)),
        TelaTopoTeste::Enviar => app.abrir_enviar_novo(),
    }
    app
}

fn topo_da_tela(app: &AppLeitor) -> &leitura_just_in_time::ui::chrome::RespostaTopo {
    match app.tela_atual {
        TelaAtual::Biblioteca => &app.biblioteca.ultimo_topo,
        TelaAtual::Mapa => &app.mapa.as_ref().expect("mapa aberto").ultimo_topo,
        TelaAtual::Estudio => &app.estudio.as_ref().expect("estudio aberto").ultimo_topo,
        TelaAtual::Fixacao => &app.fixacao.as_ref().expect("fixacao aberta").ultimo_topo,
        TelaAtual::Enviar => &app.enviar.as_ref().expect("enviar aberta").ultimo_topo,
    }
}

fn lateral_da_tela(app: &AppLeitor) -> bool {
    match app.tela_atual {
        TelaAtual::Biblioteca => app.biblioteca.lateral_visivel,
        TelaAtual::Mapa => app.mapa.as_ref().expect("mapa aberto").lateral_visivel,
        TelaAtual::Estudio => {
            app.estudio
                .as_ref()
                .expect("estudio aberto")
                .lateral_visivel
        }
        TelaAtual::Fixacao => {
            app.fixacao
                .as_ref()
                .expect("fixacao aberta")
                .lateral_visivel
        }
        TelaAtual::Enviar => app.enviar.as_ref().expect("enviar aberta").lateral_visivel,
    }
}

fn largura_lateral_e_esquerda_conteudo(app: &AppLeitor) -> (f32, f32) {
    match app.tela_atual {
        TelaAtual::Biblioteca => {
            let geo = app.biblioteca.geometria();
            (geo.sidebar.width(), geo.principal.left())
        }
        TelaAtual::Mapa => {
            let geo = app.mapa.as_ref().expect("mapa aberto").geometria();
            (geo.sidebar.width(), geo.principal.left())
        }
        TelaAtual::Estudio => {
            let geo = app.estudio.as_ref().expect("estudio aberto").geometria();
            (
                geo.sidebar.width(),
                geo.relatorio
                    .or(geo.folha)
                    .map(|r| r.left())
                    .unwrap_or(geo.sidebar.right()),
            )
        }
        TelaAtual::Fixacao => {
            let geo = app.fixacao.as_ref().expect("fixacao aberta").geometria();
            (geo.sidebar.width(), geo.central.left())
        }
        TelaAtual::Enviar => {
            let geo = app.enviar.as_ref().expect("enviar aberta").geometria();
            (geo.sidebar.width(), geo.principal.left())
        }
    }
}

fn retangulo_seletor(app: &AppLeitor) -> Rect {
    match app.tela_atual {
        TelaAtual::Mapa => {
            app.mapa
                .as_ref()
                .expect("mapa aberto")
                .geometria()
                .seletor_livro
        }
        TelaAtual::Estudio => {
            app.estudio
                .as_ref()
                .expect("estudio aberto")
                .geometria()
                .seletor_livro
        }
        TelaAtual::Fixacao => {
            app.fixacao
                .as_ref()
                .expect("fixacao aberta")
                .geometria()
                .seletor_livro
        }
        _ => panic!("tela sem seletor de livro"),
    }
}

fn itens_seletor(app: &AppLeitor) -> Vec<Rect> {
    match app.tela_atual {
        TelaAtual::Mapa => {
            app.mapa
                .as_ref()
                .expect("mapa aberto")
                .geometria()
                .itens_livros
        }
        TelaAtual::Estudio => {
            app.estudio
                .as_ref()
                .expect("estudio aberto")
                .geometria()
                .itens_livros
        }
        TelaAtual::Fixacao => {
            app.fixacao
                .as_ref()
                .expect("fixacao aberta")
                .geometria()
                .itens_livros
        }
        _ => panic!("tela sem seletor de livro"),
    }
}

fn livros_da_tela(app: &AppLeitor) -> &[(String, String)] {
    match app.tela_atual {
        TelaAtual::Biblioteca => &[],
        TelaAtual::Mapa => &app.mapa.as_ref().expect("mapa aberto").livros,
        TelaAtual::Estudio => &app.estudio.as_ref().expect("estudio aberto").livros,
        TelaAtual::Fixacao => &app.fixacao.as_ref().expect("fixacao aberta").livros,
        TelaAtual::Enviar => &app.enviar.as_ref().expect("enviar aberta").livros,
    }
}

fn seletor_aberto_da_tela(app: &AppLeitor) -> bool {
    match app.tela_atual {
        TelaAtual::Mapa => app.mapa.as_ref().expect("mapa aberto").seletor_livro_aberto,
        TelaAtual::Estudio => {
            app.estudio
                .as_ref()
                .expect("estudio aberto")
                .seletor_livro_aberto
        }
        TelaAtual::Fixacao => {
            app.fixacao
                .as_ref()
                .expect("fixacao aberta")
                .seletor_livro_aberto
        }
        _ => false,
    }
}

fn slug_da_tela(app: &AppLeitor) -> &str {
    match app.tela_atual {
        TelaAtual::Mapa => &app.mapa.as_ref().expect("mapa aberto").slug,
        TelaAtual::Estudio => &app.estudio.as_ref().expect("estudio aberto").livro_slug,
        TelaAtual::Fixacao => &app.fixacao.as_ref().expect("fixacao aberta").livro_slug,
        _ => "",
    }
}

fn sobrepoe(a: Rect, b: Rect) -> bool {
    let interseccao = a.intersect(b);
    interseccao.width() > 0.01 && interseccao.height() > 0.01
}

fn pressionar_tecla(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    tempo: &mut f64,
    key: Key,
) {
    *tempo += 0.016;
    let _ = executar_app_em_tempo(
        app,
        ctx,
        screen,
        *tempo,
        vec![tecla(key, Modifiers::default())],
    );
    *tempo += 0.016;
    let _ = executar_app_em_tempo(app, ctx, screen, *tempo, Vec::new());
}

#[test]
fn migalhas_do_topo_navegam_biblioteca_livro_e_capitulo_em_tres_tamanhos() {
    let tamanhos = [(960.0, 640.0), (1440.0, 900.0), (1918.0, 1064.0)];
    for (largura, altura) in tamanhos {
        let dir = criar_raiz_com_dois_livros();
        let screen = quadro_de_tamanho(largura, altura);

        for tela in [
            TelaTopoTeste::Mapa,
            TelaTopoTeste::Estudio,
            TelaTopoTeste::Fixacao,
            TelaTopoTeste::Enviar,
        ] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = preparar_app_tela(dir.path(), tela);
            aquecer_app_em(&mut app, &ctx, screen);
            let topo = topo_da_tela(&app).clone();
            assert!(
                !topo.migalhas.is_empty(),
                "{largura}x{altura} {tela:?}: migalhas deveriam ter retângulos reais"
            );
            let mut tempo = 0.5;
            clicar_com_quadros(
                &mut app,
                &ctx,
                screen,
                topo.migalhas[0].center(),
                &mut tempo,
            );
            assert_eq!(
                app.tela_atual,
                TelaAtual::Biblioteca,
                "{largura}x{altura} {tela:?}: clique em Biblioteca deveria voltar à Biblioteca"
            );
            assert!(
                app.biblioteca.breadcrumb == vec!["Biblioteca".to_string()],
                "{largura}x{altura} {tela:?}: Biblioteca deveria ter apenas a migalha Biblioteca"
            );
        }

        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = preparar_app_tela(dir.path(), TelaTopoTeste::Estudio);
        aquecer_app_em(&mut app, &ctx, screen);
        let topo = topo_da_tela(&app).clone();
        assert!(
            topo.migalhas.len() >= 2,
            "{largura}x{altura} Estúdio: deveria ter migalha do livro"
        );
        let mut tempo = 0.5;
        clicar_com_quadros(
            &mut app,
            &ctx,
            screen,
            topo.migalhas[1].center(),
            &mut tempo,
        );
        assert_eq!(
            app.tela_atual,
            TelaAtual::Mapa,
            "{largura}x{altura}: clique na migalha do livro no Estúdio deveria abrir o Mapa"
        );
        assert_eq!(
            slug_da_tela(&app),
            "alfa",
            "{largura}x{altura}: Mapa deveria ser do livro atual"
        );

        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = preparar_app_tela(dir.path(), TelaTopoTeste::Fixacao);
        aquecer_app_em(&mut app, &ctx, screen);
        let topo = topo_da_tela(&app).clone();
        assert!(
            topo.migalhas.len() >= 3,
            "{largura}x{altura} Fixação: deveria ter migalha do capítulo"
        );
        let mut tempo = 0.5;
        clicar_com_quadros(
            &mut app,
            &ctx,
            screen,
            topo.migalhas[1].center(),
            &mut tempo,
        );
        assert_eq!(
            app.tela_atual,
            TelaAtual::Mapa,
            "{largura}x{altura}: clique na migalha do livro na Fixação deveria abrir o Mapa"
        );
        assert_eq!(slug_da_tela(&app), "alfa");

        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = preparar_app_tela(dir.path(), TelaTopoTeste::Fixacao);
        aquecer_app_em(&mut app, &ctx, screen);
        let topo = topo_da_tela(&app).clone();
        let mut tempo = 0.5;
        clicar_com_quadros(
            &mut app,
            &ctx,
            screen,
            topo.migalhas[2].center(),
            &mut tempo,
        );
        assert_eq!(
            app.tela_atual,
            TelaAtual::Estudio,
            "{largura}x{altura}: clique na migalha do capítulo na Fixação deveria abrir o Estúdio"
        );
        assert_eq!(app.slug_estudio.as_deref(), Some("alfa"));
        assert_eq!(
            app.numero_estudio,
            Some(1),
            "{largura}x{altura}: Estúdio deveria abrir no mesmo capítulo"
        );
    }
}

#[test]
fn crumb_biblioteca_ignorado_enquanto_enviar_esta_carregando() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = preparar_app_tela(dir.path(), TelaTopoTeste::Enviar);
    app.enviar.as_mut().expect("enviar aberta").carregando = true;
    aquecer_app_em(&mut app, &ctx, screen);
    let crumb = topo_da_tela(&app).migalhas[0];
    let mut tempo = 0.5;
    clicar_com_quadros(&mut app, &ctx, screen, crumb.center(), &mut tempo);
    assert_eq!(
        app.tela_atual,
        TelaAtual::Enviar,
        "clique em Biblioteca durante o envio não deveria navegar"
    );
    assert!(app.enviar.as_ref().expect("enviar aberta").carregando);
}

#[test]
fn botao_de_menu_oculta_e_mostra_a_lateral_em_cada_tela_e_persiste_ao_navegar() {
    let tamanhos = [(960.0, 640.0), (1440.0, 900.0), (1918.0, 1064.0)];
    for (largura, altura) in tamanhos {
        let dir = criar_raiz_com_dois_livros();
        let screen = quadro_de_tamanho(largura, altura);

        for tela in [
            TelaTopoTeste::Biblioteca,
            TelaTopoTeste::Mapa,
            TelaTopoTeste::Estudio,
            TelaTopoTeste::Fixacao,
            TelaTopoTeste::Enviar,
        ] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = preparar_app_tela(dir.path(), tela);
            aquecer_app_em(&mut app, &ctx, screen);
            assert!(
                app.lateral_visivel,
                "{largura}x{altura} {tela:?}: lateral inicia visível"
            );
            assert!(lateral_da_tela(&app));
            let (largura_visivel, _) = largura_lateral_e_esquerda_conteudo(&app);
            assert!(
                largura_visivel > 0.0,
                "{largura}x{altura} {tela:?}: lateral deveria ocupar espaço"
            );
            let menu = topo_da_tela(&app).botao_menu;
            assert_eq!(menu.width(), 28.0);
            assert_eq!(menu.height(), 28.0);
            let mut tempo = 0.5;
            clicar_com_quadros(&mut app, &ctx, screen, menu.center(), &mut tempo);
            assert!(
                !app.lateral_visivel,
                "{largura}x{altura} {tela:?}: clique deveria ocultar lateral"
            );
            assert!(!lateral_da_tela(&app));
            avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
            let (largura_oculta, esquerda) = largura_lateral_e_esquerda_conteudo(&app);
            assert_eq!(
                largura_oculta, 0.0,
                "{largura}x{altura} {tela:?}: lateral oculta deveria ter largura zero"
            );
            assert_eq!(
                esquerda, 0.0,
                "{largura}x{altura} {tela:?}: conteúdo deveria começar em x=0 com lateral oculta"
            );
            let menu = topo_da_tela(&app).botao_menu;
            clicar_com_quadros(&mut app, &ctx, screen, menu.center(), &mut tempo);
            assert!(
                app.lateral_visivel,
                "{largura}x{altura} {tela:?}: segundo clique deveria mostrar lateral"
            );
            assert!(lateral_da_tela(&app));
            avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
            let (largura_mostrada, _) = largura_lateral_e_esquerda_conteudo(&app);
            assert!(largura_mostrada > 0.0);
        }

        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = preparar_app_tela(dir.path(), TelaTopoTeste::Biblioteca);
        aquecer_app_em(&mut app, &ctx, screen);
        let menu = topo_da_tela(&app).botao_menu;
        let mut tempo = 0.5;
        clicar_com_quadros(&mut app, &ctx, screen, menu.center(), &mut tempo);
        assert!(!app.lateral_visivel);
        assert!(app.abrir_mapa("alfa"));
        assert!(
            !app.lateral_visivel,
            "{largura}x{altura}: estado oculto deveria persistir ao abrir o Mapa"
        );
        avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
        assert!(!app.mapa.as_ref().expect("mapa aberto").lateral_visivel);
        let (largura_oculta, esquerda) = largura_lateral_e_esquerda_conteudo(&app);
        assert_eq!(largura_oculta, 0.0);
        assert_eq!(esquerda, 0.0);
        let menu = topo_da_tela(&app).botao_menu;
        clicar_com_quadros(&mut app, &ctx, screen, menu.center(), &mut tempo);
        assert!(app.lateral_visivel);
        assert!(app.abrir_estudio("alfa", Some(1), None));
        assert!(
            app.lateral_visivel,
            "{largura}x{altura}: estado visível deveria persistir ao abrir o Estúdio"
        );
        assert!(
            app.estudio
                .as_ref()
                .expect("estudio aberto")
                .lateral_visivel
        );
    }
}

#[test]
fn seletor_de_livro_troca_fecha_com_esc_e_clique_fora_sem_acionar_atras_em_tres_tamanhos() {
    let tamanhos = [(960.0, 640.0), (1440.0, 900.0), (1918.0, 1064.0)];
    for (largura, altura) in tamanhos {
        let dir = criar_raiz_com_dois_livros();
        let screen = quadro_de_tamanho(largura, altura);

        for tela in [
            TelaTopoTeste::Mapa,
            TelaTopoTeste::Estudio,
            TelaTopoTeste::Fixacao,
        ] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = preparar_app_tela(dir.path(), tela);
            aquecer_app_em(&mut app, &ctx, screen);
            let livros = livros_da_tela(&app).to_vec();
            assert_eq!(
                livros.len(),
                2,
                "{largura}x{altura} {tela:?}: dois livros no seletor"
            );
            assert!(livros.iter().any(|(slug, _)| slug == "alfa"));
            assert!(livros.iter().any(|(slug, _)| slug == "beta"));
            let seletor = retangulo_seletor(&app);
            let mut tempo = 0.5;
            clicar_com_quadros(&mut app, &ctx, screen, seletor.center(), &mut tempo);
            assert!(
                seletor_aberto_da_tela(&app),
                "{largura}x{altura} {tela:?}: clique abre a lista"
            );
            avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
            let itens = itens_seletor(&app);
            assert_eq!(
                itens.len(),
                2,
                "{largura}x{altura} {tela:?}: lista deveria mostrar os dois livros"
            );
            let indice_beta = livros
                .iter()
                .position(|(slug, _)| slug == "beta")
                .expect("beta na lista");
            clicar_com_quadros(
                &mut app,
                &ctx,
                screen,
                itens[indice_beta].center(),
                &mut tempo,
            );
            assert_eq!(
                app.tela_atual,
                match tela {
                    TelaTopoTeste::Mapa => TelaAtual::Mapa,
                    TelaTopoTeste::Estudio => TelaAtual::Estudio,
                    TelaTopoTeste::Fixacao => TelaAtual::Fixacao,
                    _ => unreachable!(),
                },
                "{largura}x{altura} {tela:?}: escolher livro mantém a mesma tela"
            );
            assert_eq!(
                slug_da_tela(&app),
                "beta",
                "{largura}x{altura} {tela:?}: livro trocado"
            );
            assert!(!seletor_aberto_da_tela(&app));

            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = preparar_app_tela(dir.path(), tela);
            aquecer_app_em(&mut app, &ctx, screen);
            let seletor = retangulo_seletor(&app);
            let mut tempo = 0.5;
            clicar_com_quadros(&mut app, &ctx, screen, seletor.center(), &mut tempo);
            assert!(seletor_aberto_da_tela(&app));
            avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
            pressionar_tecla(&mut app, &ctx, screen, &mut tempo, Key::Escape);
            assert!(
                !seletor_aberto_da_tela(&app),
                "{largura}x{altura} {tela:?}: Esc fecha a lista"
            );
            assert_eq!(
                slug_da_tela(&app),
                "alfa",
                "{largura}x{altura} {tela:?}: Esc não troca o livro"
            );
            assert_eq!(
                app.tela_atual,
                match tela {
                    TelaTopoTeste::Mapa => TelaAtual::Mapa,
                    TelaTopoTeste::Estudio => TelaAtual::Estudio,
                    TelaTopoTeste::Fixacao => TelaAtual::Fixacao,
                    _ => unreachable!(),
                }
            );

            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = preparar_app_tela(dir.path(), tela);
            aquecer_app_em(&mut app, &ctx, screen);
            let alvo_atras = match tela {
                TelaTopoTeste::Mapa => app
                    .mapa
                    .as_ref()
                    .expect("mapa aberto")
                    .geometria()
                    .botao_abrir
                    .center(),
                TelaTopoTeste::Estudio => app
                    .estudio
                    .as_ref()
                    .expect("estudio aberto")
                    .geometria()
                    .proxima
                    .center(),
                TelaTopoTeste::Fixacao => app
                    .fixacao
                    .as_ref()
                    .expect("fixacao aberta")
                    .geometria()
                    .botao_proxima_pagina
                    .center(),
                _ => unreachable!(),
            };
            let pagina_antes = match tela {
                TelaTopoTeste::Estudio => {
                    app.estudio.as_ref().expect("estudio aberto").pagina_atual as u32
                }
                TelaTopoTeste::Fixacao => {
                    app.fixacao
                        .as_ref()
                        .expect("fixacao aberta")
                        .pdf
                        .pagina_atual
                }
                _ => 0,
            };
            let seletor = retangulo_seletor(&app);
            let mut tempo = 0.5;
            clicar_com_quadros(&mut app, &ctx, screen, seletor.center(), &mut tempo);
            assert!(seletor_aberto_da_tela(&app));
            avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
            clicar_com_quadros(&mut app, &ctx, screen, alvo_atras, &mut tempo);
            assert!(
                !seletor_aberto_da_tela(&app),
                "{largura}x{altura} {tela:?}: clique fora fecha a lista"
            );
            assert_eq!(
                slug_da_tela(&app),
                "alfa",
                "{largura}x{altura} {tela:?}: clique fora não troca o livro"
            );
            match tela {
                TelaTopoTeste::Mapa => {
                    assert_eq!(app.tela_atual, TelaAtual::Mapa);
                    assert!(
                        app.estudio.is_none(),
                        "{largura}x{altura}: clique atrás não abre Estúdio"
                    );
                }
                TelaTopoTeste::Estudio => {
                    assert_eq!(app.tela_atual, TelaAtual::Estudio);
                    assert_eq!(
                        app.estudio.as_ref().unwrap().pagina_atual as u32,
                        pagina_antes
                    );
                }
                TelaTopoTeste::Fixacao => {
                    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
                    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, pagina_antes);
                }
                _ => unreachable!(),
            }

            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = preparar_app_tela(dir.path(), tela);
            aquecer_app_em(&mut app, &ctx, screen);
            let seletor = retangulo_seletor(&app);
            let mut tempo = 0.5;
            clicar_com_quadros(&mut app, &ctx, screen, seletor.center(), &mut tempo);
            avancar_quadros(&mut app, &ctx, screen, &mut tempo, 2);
            let livros = livros_da_tela(&app).to_vec();
            let indice_alfa = livros
                .iter()
                .position(|(slug, _)| slug == "alfa")
                .expect("alfa na lista");
            let itens = itens_seletor(&app);
            clicar_com_quadros(
                &mut app,
                &ctx,
                screen,
                itens[indice_alfa].center(),
                &mut tempo,
            );
            assert!(
                !seletor_aberto_da_tela(&app),
                "clicar no livro atual fecha a lista"
            );
            assert_eq!(slug_da_tela(&app), "alfa");
        }
    }
}

#[test]
fn titulo_de_livro_com_120_caracteres_nao_sobrepoe_migalhas_menu_nem_busca() {
    let titulo_longo: String =
        "Arquitetura de Sistemas Distribuídos e Padrões de Escalabilidade em Nuvem "
            .repeat(2)
            .chars()
            .take(120)
            .collect();
    assert_eq!(titulo_longo.chars().count(), 120);
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/longo.pdf"), 80);
    escrever(
        &raiz.join("relatorios/longo/objetivo.md"),
        &objetivo_md(&titulo_longo, "livros/longo.pdf", "Testar título longo"),
    );
    escrever(&raiz.join("relatorios/longo/00-mapa.md"), mapa_md());
    escrever(
        &raiz.join("relatorios/longo/01-base.md"),
        relatorio_base_md(),
    );
    escrever(
        &raiz.join("relatorios/longo/02-meio.md"),
        relatorio_meio_md(),
    );

    let tamanhos = [(960.0, 640.0), (1440.0, 900.0), (1918.0, 1064.0)];
    for (largura, altura) in tamanhos {
        let screen = quadro_de_tamanho(largura, altura);
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        for tela in [
            TelaTopoTeste::Biblioteca,
            TelaTopoTeste::Mapa,
            TelaTopoTeste::Estudio,
            TelaTopoTeste::Fixacao,
            TelaTopoTeste::Enviar,
        ] {
            let mut app = AppLeitor::nova(raiz);
            match tela {
                TelaTopoTeste::Biblioteca => {}
                TelaTopoTeste::Mapa => assert!(app.abrir_mapa("longo")),
                TelaTopoTeste::Estudio => assert!(app.abrir_estudio("longo", Some(1), None)),
                TelaTopoTeste::Fixacao => assert!(app.abrir_fixacao("longo", Some(1), None)),
                TelaTopoTeste::Enviar => app.abrir_enviar_novo(),
            }
            aquecer_app_em(&mut app, &ctx, screen);
            let mut tempo = 0.5;
            tempo += 0.016;
            let saida = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
            let topo = topo_da_tela(&app).clone();
            let busca = topo.busca.expect("campo de busca deveria existir");
            let menu = topo.botao_menu;
            let chrome = Rect::from_min_size(Pos2::ZERO, egui::vec2(largura, tema::ALTURA_CHROME));
            assert!(
                chrome.contains_rect(menu)
                    && chrome.contains_rect(busca)
                    && topo.migalhas.iter().all(|m| chrome.contains_rect(*m)),
                "{largura}x{altura} {tela:?}: menu, busca e migalhas deveriam ficar dentro do chrome"
            );
            assert!(
                !topo.migalhas.is_empty(),
                "{largura}x{altura} {tela:?}: deveria haver migalhas"
            );
            assert!(
                topo.migalhas
                    .iter()
                    .all(|m| m.width() > 1.0 && m.height() > 1.0),
                "{largura}x{altura} {tela:?}: nenhuma migalha visível deveria sumir"
            );
            for par in topo.migalhas.windows(2) {
                assert!(
                    par[0].right() <= par[1].left() + 0.01,
                    "{largura}x{altura} {tela:?}: migalhas deveriam ficar em ordem sem sobreposição"
                );
            }
            for migalha in &topo.migalhas {
                assert!(
                    !sobrepoe(*migalha, menu),
                    "{largura}x{altura} {tela:?}: migalha sobrepõe menu"
                );
                assert!(
                    !sobrepoe(*migalha, busca),
                    "{largura}x{altura} {tela:?}: migalha invade a busca"
                );
            }
            assert!(
                !sobrepoe(menu, busca),
                "{largura}x{altura} {tela:?}: menu sobrepõe busca"
            );
            assert_eq!(menu.width(), 28.0);
            assert_eq!(menu.height(), 28.0);
            assert!(menu.right() <= topo.migalhas[0].left() + 0.01);
            assert!(topo.migalhas.last().unwrap().right() <= busca.left() + 0.01);
            assert!(busca.width() > 0.0);
            let textos = textos_lista_da_saida(&saida);
            assert!(
                textos.iter().any(|t| t == "Biblioteca"),
                "{largura}x{altura} {tela:?}: primeira migalha Biblioteca deveria aparecer"
            );
            if matches!(
                tela,
                TelaTopoTeste::Mapa | TelaTopoTeste::Estudio | TelaTopoTeste::Fixacao
            ) {
                assert!(
                    textos.iter().any(|t| t.contains('…')),
                    "{largura}x{altura} {tela:?}: última migalha deveria truncar com reticências"
                );
            }
        }
    }
}

#[test]
fn trocar_de_livro_nao_leva_o_capitulo_do_livro_anterior() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    for tela in [TelaTopoTeste::Estudio, TelaTopoTeste::Fixacao] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        match tela {
            TelaTopoTeste::Fixacao => assert!(app.abrir_fixacao("alfa", Some(2), None)),
            _ => assert!(app.abrir_estudio("alfa", Some(2), None)),
        }
        aquecer_app_em(&mut app, &ctx, screen);
        let mut tempo = 0.5;
        let seletor = retangulo_seletor(&app).center();
        clicar_com_quadros(&mut app, &ctx, screen, seletor, &mut tempo);
        let indice = livros_da_tela(&app)
            .iter()
            .position(|(slug, _)| slug == "beta")
            .expect("beta na lista");
        let item = itens_seletor(&app)[indice].center();
        clicar_com_quadros(&mut app, &ctx, screen, item, &mut tempo);
        assert_eq!(slug_da_tela(&app), "beta");
        let numero = match tela {
            TelaTopoTeste::Fixacao => app.fixacao.as_ref().and_then(|f| f.capitulo_selecionado),
            _ => app.numero_estudio,
        };
        assert_eq!(
            numero,
            Some(1),
            "{tela:?}: deveria abrir o primeiro capítulo do livro novo"
        );
    }
}

#[test]
fn rascunho_da_fixacao_continua_ao_sair_pelo_topo_e_ao_trocar_de_livro() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("alfa", Some(1), None));
    aquecer_app_em(&mut app, &ctx, screen);
    let mut tempo = 0.5;

    app.fixacao.as_mut().unwrap().perguntas[0].resposta = "Meu rascunho".to_string();
    let seletor = retangulo_seletor(&app).center();
    clicar_com_quadros(&mut app, &ctx, screen, seletor, &mut tempo);
    let indice = livros_da_tela(&app)
        .iter()
        .position(|(slug, _)| slug == "beta")
        .expect("beta na lista");
    let item = itens_seletor(&app)[indice].center();
    clicar_com_quadros(&mut app, &ctx, screen, item, &mut tempo);
    assert_eq!(slug_da_tela(&app), "beta");
    assert!(app.abrir_fixacao("alfa", Some(1), None));
    let pergunta = &app.fixacao.as_ref().unwrap().perguntas[0];
    assert_eq!(pergunta.resposta, "Meu rascunho");
    assert!(pergunta.resposta_verificada.is_none());

    app.fixacao.as_mut().unwrap().perguntas[0].resposta.clear();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tempo = 0.5;
    aquecer_app_em(&mut app, &ctx, screen);
    let biblioteca = topo_da_tela(&app).migalhas[0].center();
    clicar_com_quadros(&mut app, &ctx, screen, biblioteca, &mut tempo);
    assert_eq!(app.tela_atual, TelaAtual::Biblioteca);
    let mut outra = AppLeitor::nova(dir.path());
    assert!(outra.abrir_fixacao("alfa", Some(1), None));
    assert_eq!(outra.fixacao.as_ref().unwrap().perguntas[0].resposta, "");
}

#[test]
fn migalha_do_capitulo_na_fixacao_volta_a_pagina_em_que_a_leitura_parou() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("alfa", Some(1), None));
    let pagina = app.estudio.as_ref().unwrap().pagina_atual + 3;
    app.estudio.as_mut().unwrap().pagina_atual = pagina;
    aquecer_app_em(&mut app, &ctx, screen);
    assert!(app.abrir_fixacao("alfa", Some(1), None));
    aquecer_app_em(&mut app, &ctx, screen);
    let mut tempo = 0.5;
    let capitulo = topo_da_tela(&app).migalhas[2].center();
    clicar_com_quadros(&mut app, &ctx, screen, capitulo, &mut tempo);
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, pagina);
}

#[test]
fn roda_do_mouse_nao_move_o_mapa_com_a_lista_de_livros_aberta() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(960.0, 400.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("alfa"));
    aquecer_app_em(&mut app, &ctx, screen);
    let geometria = app.mapa.as_ref().unwrap().geometria();
    assert!(
        geometria.max_scroll_capitulos > 0.0,
        "a tabela precisa rolar neste tamanho"
    );
    let ponto = geometria.tabela_viewport.center();
    let roda = || {
        vec![
            Event::PointerMoved(ponto),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -40.0),
                modifiers: Modifiers::NONE,
            },
        ]
    };
    app.mapa.as_mut().unwrap().seletor_livro_aberto = true;
    executar_app_em(&mut app, &ctx, screen, roda());
    assert_eq!(app.mapa.as_ref().unwrap().scroll_capitulos, 0.0);
    app.mapa.as_mut().unwrap().seletor_livro_aberto = false;
    executar_app_em(&mut app, &ctx, screen, roda());
    assert!(app.mapa.as_ref().unwrap().scroll_capitulos > 0.0);
}

#[test]
fn rascunho_nao_substitui_resposta_verificada_em_outra_janela() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("alfa", Some(1), None));
    aquecer_app_em(&mut app, &ctx, screen);

    let enunciado = app.fixacao.as_ref().unwrap().perguntas[0].enunciado.clone();
    let mut disco = estado::carregar_estado(dir.path());
    estado::registrar_resposta(&mut disco, "alfa", "01", &enunciado, "Resposta verificada")
        .expect("registrar na outra janela");
    estado::salvar_estado(dir.path(), &disco).expect("salvar pela outra janela");

    app.fixacao.as_mut().unwrap().perguntas[0].resposta = "Rascunho".to_string();
    let mut tempo = 0.5;
    let biblioteca = topo_da_tela(&app).migalhas[0].center();
    clicar_com_quadros(&mut app, &ctx, screen, biblioteca, &mut tempo);
    assert_eq!(app.tela_atual, TelaAtual::Biblioteca);

    assert!(app.abrir_fixacao("alfa", Some(1), None));
    let pergunta = &app.fixacao.as_ref().unwrap().perguntas[0];
    assert_eq!(pergunta.resposta, "Resposta verificada");
    assert!(pergunta.resposta_verificada.is_some());
}

#[test]
fn ctrl_k_na_fixacao_guarda_o_rascunho() {
    let dir = criar_raiz_com_dois_livros();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("alfa", Some(1), None));
    aquecer_app(&mut app, &ctx);
    app.fixacao.as_mut().unwrap().perguntas[0].resposta = "Meu rascunho".to_string();
    executar_app(&mut app, &ctx, vec![tecla(Key::K, Modifiers::CTRL)]);
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    assert!(app.busca.aberta);
    assert!(app.abrir_fixacao("alfa", Some(1), None));
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        "Meu rascunho"
    );
}

fn mapa_paginas_md() -> &'static str {
    r#"# Mapa do livro — Livro Páginas

A página do PDF é a página impressa + 14.

## 1. Tese central

Ler apenas as páginas disponíveis do capítulo.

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
| Conceito Citado Fora | 1 | 40 |
| Conceito Meio | 2 | 15 |
| Conceito Pendente | 3 | 25 |
"#
}

fn relatorio_paginas_base_md() -> String {
    let mut md = String::from(
        r#"# Capítulo 1 — Base

> 🔴 **Essencial** · páginas 1–10 (PDF 15–24) · leitura do original: ~20 min

## Ideia central

A ideia central aparece na página citada (p. 6) e há uma citação longe da faixa (p. 40).

"#,
    );
    for indice in 0..30 {
        md.push_str(&format!(
            "Parágrafo {indice} do relatório longo com referência (p. 6).\n\n"
        ));
    }
    md.push_str(
        r#"## Perguntas de fixação

1. O que é a ideia central? (p. 6)
   - resposta: ponto central do capítulo
"#,
    );
    md
}

fn relatorio_paginas_meio_md() -> String {
    let mut md = String::from(
        r#"# Capítulo 2 — Meio

> 🟡 **Só relatório** · páginas 11–20 (PDF 25–34)

## Ideia central

Texto do capítulo dois (p. 15).

"#,
    );
    for indice in 0..30 {
        md.push_str(&format!(
            "Parágrafo {indice} do capítulo dois com referência (p. 15).\n\n"
        ));
    }
    md
}

fn criar_raiz_com_paginas() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-paginas.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-paginas/objetivo.md"),
        &objetivo_md(
            "Livro Páginas",
            "livros/livro-paginas.pdf",
            "Testar páginas disponíveis",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-paginas/00-mapa.md"),
        mapa_paginas_md(),
    );
    escrever(
        &raiz.join("relatorios/livro-paginas/01-base.md"),
        &relatorio_paginas_base_md(),
    );
    escrever(
        &raiz.join("relatorios/livro-paginas/02-meio.md"),
        &relatorio_paginas_meio_md(),
    );
    dir
}

fn rolar_roda_app(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    pos: Pos2,
    delta: egui::Vec2,
    tempo: &mut f64,
) {
    let screen = tela_input();
    *tempo += 0.016;
    let _ = executar_app_em_tempo(app, ctx, screen, *tempo, vec![Event::PointerMoved(pos)]);
    *tempo += 0.016;
    let _ = executar_app_em_tempo(
        app,
        ctx,
        screen,
        *tempo,
        vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            modifiers: Modifiers::default(),
        }],
    );
    for _ in 0..10 {
        *tempo += 0.016;
        let _ = executar_app_em_tempo(app, ctx, screen, *tempo, Vec::new());
    }
}

#[test]
fn estudio_navega_pela_lista_usa_contador_impresso_e_filtra_busca_pdf() {
    let dir = criar_raiz_com_paginas();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(24)));
    aquecer_app(&mut app, &ctx);

    let estudio = app.estudio.as_ref().unwrap();
    assert_eq!(estudio.pagina_atual, 24);
    assert_eq!(estudio.rodape_sincronia, "Página 10");
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        textos.contains("10 / 10"),
        "contador deveria usar número impresso: {textos}"
    );

    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.proxima.center());
    assert_eq!(
        app.estudio.as_ref().unwrap().pagina_atual,
        54,
        "próxima depois da faixa deveria ir para a página citada no relatório"
    );
    assert_eq!(app.estudio.as_ref().unwrap().rodape_sincronia, "Página 40");

    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.proxima.center());
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 54);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::ArrowLeft, Modifiers::default())],
    );
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 24);

    // Campo de página recebe número impresso e normaliza pedido fora da lista.
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.rotulo_pagina.center());
    executar_app(&mut app, &ctx, vec![Event::Text("5".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 19);

    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.rotulo_pagina.center());
    executar_app(&mut app, &ctx, vec![Event::Text("30".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(
        app.estudio.as_ref().unwrap().pagina_atual,
        15,
        "página fora da lista deveria cair no início do capítulo"
    );

    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::ArrowRight, Modifiers::default())],
    );
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 16);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::ArrowLeft, Modifiers::default())],
    );
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::ArrowLeft, Modifiers::default())],
    );
    assert_eq!(
        app.estudio.as_ref().unwrap().pagina_atual,
        15,
        "seta anterior no início da lista não deveria sair da lista"
    );

    // Busca no PDF só entrega páginas disponíveis.
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.botao_busca_pdf.center());
    executar_app(&mut app, &ctx, vec![Event::Text("Pagina 55".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    let estudio = app.estudio.as_ref().unwrap();
    assert!(
        estudio.resultados_busca.is_empty(),
        "resultado fora da lista não deveria aparecer"
    );
    assert_eq!(estudio.pagina_atual, 15);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Escape, Modifiers::default())],
    );

    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.botao_busca_pdf.center());
    executar_app(&mut app, &ctx, vec![Event::Text("Pagina 20".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    let estudio = app.estudio.as_ref().unwrap();
    assert_eq!(estudio.resultados_busca.len(), 1);
    assert_eq!(estudio.resultados_busca[0].pagina_1based, 20);
    assert_eq!(estudio.pagina_atual, 20);
}

#[test]
fn fixacao_abre_na_pergunta_ativa_setas_respeitam_foco_e_capitulo_pendente_nao_abre() {
    let dir = criar_raiz_com_paginas();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("livro-paginas", Some(1), None));
    aquecer_app(&mut app, &ctx);
    let fixacao = app.fixacao.as_ref().unwrap();
    assert_eq!(fixacao.pdf.pagina_atual, 20);
    assert!(fixacao.pdf.mostrar_destaque);

    let geo = fixacao.geometria();
    clicar_app(&mut app, &ctx, geo.botao_proxima_pagina.center());
    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, 21);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::ArrowRight, Modifiers::default())],
    );
    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, 22);

    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.rotulo_pagina.center());
    executar_app(&mut app, &ctx, vec![Event::Text("5".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, 19);
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        textos.contains("5 / 10"),
        "contador da Fixação deveria usar número impresso: {textos}"
    );

    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(
        &mut app,
        &ctx,
        geo.perguntas[0].textarea.expect("textarea").center(),
    );
    executar_app(&mut app, &ctx, vec![Event::Text("resposta".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::ArrowRight, Modifiers::default())],
    );
    assert_eq!(
        app.fixacao.as_ref().unwrap().pdf.pagina_atual,
        19,
        "seta com textarea focado não deveria trocar página"
    );

    assert!(!app.abrir_fixacao("livro-paginas", Some(3), None));
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    assert_eq!(app.fixacao.as_ref().unwrap().capitulo_selecionado, Some(1));

    assert!(app.abrir_fixacao("livro-paginas", Some(2), None));
    let fixacao = app.fixacao.as_ref().unwrap();
    assert_eq!(
        fixacao.pdf.pagina_atual, 25,
        "sem pergunta ativa com citação, Fixação abre no início do capítulo"
    );
}

#[test]
fn capitulo_pendente_nao_clica_e_mapa_so_linka_pagina_disponivel() {
    let dir = criar_raiz_com_paginas();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-paginas"));
    aquecer_app(&mut app, &ctx);

    let geo = app.mapa.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.linhas[2].center());
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    assert_eq!(app.mapa.as_ref().unwrap().capitulo_selecionado, None);
    assert!(app.mapa.as_ref().unwrap().ultima_acao.is_none());

    assert!(!app.abrir_estudio("livro-paginas", Some(3), None));
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    assert!(!app.abrir_fixacao("livro-paginas", Some(3), None));
    assert_eq!(app.tela_atual, TelaAtual::Mapa);

    // Conceito cuja página PDF 54 só existe como citação do capítulo 1.
    let indice_fora = app
        .mapa
        .as_ref()
        .unwrap()
        .conceitos_visiveis()
        .iter()
        .position(|conceito| conceito.conceito == "Conceito Citado Fora")
        .unwrap();
    let geo = app.mapa.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.conceitos[indice_fora].center());
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.numero_estudio, Some(1));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 54);

    // Conceito do capítulo pendente não clica.
    assert!(app.abrir_mapa("livro-paginas"));
    aquecer_app(&mut app, &ctx);
    let indice_pendente = app
        .mapa
        .as_ref()
        .unwrap()
        .conceitos_visiveis()
        .iter()
        .position(|conceito| conceito.conceito == "Conceito Pendente")
        .unwrap();
    let geo = app.mapa.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.conceitos[indice_pendente].center());
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    assert!(app.mapa.as_ref().unwrap().ultima_acao.is_none());

    // Capítulo pendente fica apagado e não clica na lateral do Estúdio e da Fixação.
    assert!(app.abrir_estudio("livro-paginas", Some(1), None));
    aquecer_app(&mut app, &ctx);
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        !textos.contains("Pendente"),
        "lateral do Estúdio não deve escrever Pendente: {textos}"
    );
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.capitulos[2].center());
    assert_eq!(app.numero_estudio, Some(1));
    assert_eq!(app.tela_atual, TelaAtual::Estudio);

    assert!(app.abrir_fixacao("livro-paginas", Some(1), None));
    aquecer_app(&mut app, &ctx);
    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.capitulos[2].center());
    assert_eq!(app.fixacao.as_ref().unwrap().capitulo_selecionado, Some(1));
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
}

#[test]
fn ultima_leitura_fora_da_lista_cai_no_inicio_do_capitulo() {
    let dir = criar_raiz_com_paginas();
    let raiz = dir.path();
    let mut salvo = estado::carregar_estado(raiz);
    salvo.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "livro-paginas".to_string(),
        capitulo_id: "01".to_string(),
        capitulo_titulo: "Capítulo 1 — Base".to_string(),
        pagina_pdf: 100,
    });
    estado::salvar_estado(raiz, &salvo).expect("gravar última leitura");

    let mut app = AppLeitor::nova(raiz);
    assert!(app.abrir_estudio("livro-paginas", None, None));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 15);
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(100)));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 15);
}

#[test]
fn livro_com_mapa_sem_relatorios_abre_mapa_em_retomar_e_abrir_leitor() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-paginas.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-paginas/objetivo.md"),
        &objetivo_md(
            "Livro Páginas",
            "livros/livro-paginas.pdf",
            "Sem relatórios",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-paginas/00-mapa.md"),
        mapa_paginas_md(),
    );
    let mut salvo = estado::carregar_estado(raiz);
    salvo.ultima_leitura = Some(estado::UltimaLeitura {
        livro_slug: "livro-paginas".to_string(),
        capitulo_id: "01".to_string(),
        capitulo_titulo: "Capítulo 1 — Base".to_string(),
        pagina_pdf: 20,
    });
    estado::salvar_estado(raiz, &salvo).expect("gravar última leitura");

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    aquecer_app(&mut app, &ctx);
    let retomar = app
        .biblioteca
        .geometria()
        .retomar
        .expect("faixa Retomar visível");
    clicar_app(
        &mut app,
        &ctx,
        Pos2::new(retomar.right() - 80.0, retomar.center().y),
    );
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    assert_eq!(app.mapa.as_ref().unwrap().slug, "livro-paginas");
    assert!(app.estudio.is_none());

    app.abrir_biblioteca();
    clicar_acao_card(&mut app, &ctx, 0, false);
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    assert!(app.estudio.is_none());
}

#[test]
fn trocar_pagina_e_capitulo_volta_rolagem_ao_topo() {
    let dir = criar_raiz_com_paginas();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(15)));
    aquecer_app(&mut app, &ctx);

    let geo = app.estudio.as_ref().unwrap().geometria();
    let relatorio_rect = geo.relatorio.expect("relatório visível");
    let topo_chip_inicial = geo.chips[0].top();
    let mut tempo = 0.5;
    rolar_roda_app(
        &mut app,
        &ctx,
        Pos2::new(relatorio_rect.center().x, relatorio_rect.center().y),
        egui::vec2(0.0, -1800.0),
        &mut tempo,
    );
    let topo_chip_rolado = app.estudio.as_ref().unwrap().geometria().chips[0].top();
    assert!(
        topo_chip_rolado < topo_chip_inicial - 50.0,
        "relatório deveria rolar ({topo_chip_inicial} -> {topo_chip_rolado})"
    );

    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.capitulos[1].center());
    assert_eq!(app.numero_estudio, Some(2));
    aquecer_app(&mut app, &ctx);
    let geo_nova = app.estudio.as_ref().unwrap().geometria();
    let relatorio_novo = geo_nova.relatorio.expect("relatório do capítulo 2");
    assert!(
        geo_nova.chips[0].top() >= relatorio_novo.top(),
        "trocar de capítulo deveria voltar o relatório ao topo"
    );

    // Rolagem do PDF volta ao topo ao trocar de página.
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(15)));
    app.estudio.as_mut().unwrap().preferencias.zoom = Zoom::Pct(200);
    aquecer_app(&mut app, &ctx);
    let geo = app.estudio.as_ref().unwrap().geometria();
    let leitor = geo.leitor;
    let folha_topo_inicial = geo.folha.expect("folha visível").top();
    let mut tempo = 0.5;
    rolar_roda_app(
        &mut app,
        &ctx,
        Pos2::new(leitor.center().x, leitor.center().y),
        egui::vec2(0.0, -1200.0),
        &mut tempo,
    );
    let folha_rolada = app
        .estudio
        .as_ref()
        .unwrap()
        .geometria()
        .folha
        .unwrap()
        .top();
    assert!(
        folha_rolada < folha_topo_inicial - 30.0,
        "PDF ampliado deveria rolar ({folha_topo_inicial} -> {folha_rolada})"
    );
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.proxima.center());
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 16);
    aquecer_app(&mut app, &ctx);
    let folha_nova = app
        .estudio
        .as_ref()
        .unwrap()
        .geometria()
        .folha
        .unwrap()
        .top();
    assert!(
        (folha_nova - folha_topo_inicial).abs() < 2.0,
        "trocar de página deveria voltar a rolagem do PDF ao topo ({folha_topo_inicial} -> {folha_nova})"
    );
}

#[test]
fn controle_de_modo_ocupa_mesmo_retangulo_e_alterna_visibilidade_nas_duas_telas() {
    let dir = criar_raiz_com_paginas();
    for (largura, altura) in [(960.0_f32, 640.0_f32), (1440.0, 900.0), (1918.0, 1064.0)] {
        let screen = quadro_de_tamanho(largura, altura);
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        let mut tempo = 0.1;

        // Estúdio: mesmo controle sempre no canto superior direito da leitura.
        assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
        aquecer_app_em(&mut app, &ctx, screen);
        let geo = app.estudio.as_ref().unwrap().geometria();
        let esperado = leitura::rect_controle(screen, tema::ALTURA_CHROME, largura < 1200.0);
        assert_eq!(
            geo.controle_modo, esperado,
            "controle do Estúdio em {largura}x{altura}"
        );
        assert!(screen.contains_rect(geo.controle_modo));
        assert!(geo.relatorio.is_some());
        assert!(geo.folha.is_some());
        let control_estudio = geo.controle_modo;

        // Texto: só relatório.
        let alvo_texto = app.estudio.as_ref().unwrap().geometria().segmentos_modo[0].center();
        clicar_com_quadros(&mut app, &ctx, screen, alvo_texto, &mut tempo);
        assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Texto);
        tempo += 0.016;
        let textos = textos_da_saida(&executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            tempo,
            Vec::new(),
        ));
        let geo = app.estudio.as_ref().unwrap().geometria();
        assert_eq!(geo.controle_modo, control_estudio);
        assert!(geo.relatorio.is_some());
        assert!(geo.folha.is_none());
        assert!(textos.contains("Ideia central"));

        // PDF: só página.
        let alvo_pdf = app.estudio.as_ref().unwrap().geometria().segmentos_modo[2].center();
        clicar_com_quadros(&mut app, &ctx, screen, alvo_pdf, &mut tempo);
        assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Pdf);
        tempo += 0.016;
        let textos = textos_da_saida(&executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            tempo,
            Vec::new(),
        ));
        let geo = app.estudio.as_ref().unwrap().geometria();
        assert_eq!(geo.controle_modo, control_estudio);
        assert!(geo.relatorio.is_none());
        assert!(geo.folha.is_some());
        assert!(!textos.contains("Ideia central"));

        // Volta ao híbrido: os dois aparecem.
        let alvo_hibrido = app.estudio.as_ref().unwrap().geometria().segmentos_modo[1].center();
        clicar_com_quadros(&mut app, &ctx, screen, alvo_hibrido, &mut tempo);
        assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Hibrido);
        tempo += 0.016;
        let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
        let geo = app.estudio.as_ref().unwrap().geometria();
        assert!(geo.relatorio.is_some());
        assert!(geo.folha.is_some());
        let control_estudio_final = geo.controle_modo;

        // Fixação: mesmo retângulo e mesmos três modos.
        assert!(app.abrir_fixacao("livro-paginas", Some(1), Some(20)));
        tempo += 0.016;
        let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
        tempo += 0.016;
        let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
        let geo = app.fixacao.as_ref().unwrap().geometria();
        assert_eq!(
            geo.controle_modo, control_estudio_final,
            "controle da Fixação deveria ficar no mesmo lugar do Estúdio em {largura}x{altura}"
        );
        let control_fix = geo.controle_modo;
        assert!(geo.painel_pdf.width() > 0.0);
        assert!(!geo.perguntas.is_empty());
        assert!(
            geo.perguntas[0].rect.width() <= leitura::LARGURA_TEXTO_MAX + 0.5,
            "perguntas no híbrido deveriam respeitar largura máxima"
        );

        let alvo_texto = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[0].center();
        clicar_com_quadros(&mut app, &ctx, screen, alvo_texto, &mut tempo);
        assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Texto);
        tempo += 0.016;
        let textos = textos_da_saida(&executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            tempo,
            Vec::new(),
        ));
        let geo = app.fixacao.as_ref().unwrap().geometria();
        assert_eq!(geo.controle_modo, control_fix);
        assert_eq!(geo.painel_pdf.width(), 0.0);
        assert!(!geo.perguntas.is_empty());
        assert!(
            geo.perguntas[0].rect.width() <= leitura::LARGURA_TEXTO_MAX + 0.5,
            "perguntas no modo Texto deveriam ter no máximo 760px ({largura}x{altura})"
        );
        let centro_coluna = geo.perguntas[0].rect.center().x;
        let centro_esperado = geo.sidebar.right() + (largura - geo.sidebar.right()) / 2.0;
        assert!(
            (centro_coluna - centro_esperado).abs() < 1.0,
            "perguntas no modo Texto deveriam ficar centralizadas ({centro_coluna} != {centro_esperado})"
        );
        assert!(textos.contains("O que é a ideia central?"));

        let alvo_pdf = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[2].center();
        clicar_com_quadros(&mut app, &ctx, screen, alvo_pdf, &mut tempo);
        assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Pdf);
        tempo += 0.016;
        let textos = textos_da_saida(&executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            tempo,
            Vec::new(),
        ));
        let geo = app.fixacao.as_ref().unwrap().geometria();
        assert_eq!(geo.controle_modo, control_fix);
        assert_eq!(geo.central.width(), 0.0);
        assert!(geo.perguntas.is_empty());
        assert!(geo.painel_pdf.width() > 0.0);
        assert!(!textos.contains("O que é a ideia central?"));

        let alvo_hibrido = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[1].center();
        clicar_com_quadros(&mut app, &ctx, screen, alvo_hibrido, &mut tempo);
        assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Hibrido);
    }
}

#[test]
fn zoom_largura_teto_100_por_cento_e_mais_proximo_multiplo_dez() {
    let dir = criar_raiz_com_paginas();
    let screen = quadro_de_tamanho(1918.0, 1064.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    aquecer_app_em(&mut app, &ctx, screen);
    let mut tempo = 0.1;
    let alvo_pdf = app.estudio.as_ref().unwrap().geometria().segmentos_modo[2].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_pdf, &mut tempo);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let geo = app.estudio.as_ref().unwrap().geometria();
    let folha = geo.folha.expect("folha no modo PDF");
    assert!(
        folha.width() <= 1100.0 + 0.5,
        "largura em Largura deveria ser limitada a 1100px: {}",
        folha.width()
    );
    assert!(
        (folha.width() - 1100.0).abs() <= 0.5,
        "em 1918px deveria atingir o teto"
    );
    assert_eq!(
        app.estudio.as_ref().unwrap().preferencias.zoom,
        Zoom::Largura
    );
    let esperado_exibido = app.estudio.as_ref().unwrap().percentual_zoom_exibido();
    let textos = textos_da_saida(&executar_app_em_tempo(
        &mut app,
        &ctx,
        screen,
        tempo + 0.016,
        Vec::new(),
    ));
    tempo += 0.016;
    assert!(
        textos.contains(&format!("{esperado_exibido}%")),
        "rótulo deveria mostrar a porcentagem ativa real ({esperado_exibido}%): {textos}"
    );

    // 100% = 595 pt * 96/72 px logicos.
    app.estudio.as_mut().unwrap().preferencias.zoom = Zoom::Pct(100);
    tempo += 0.016;
    let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
    let geo = app.estudio.as_ref().unwrap().geometria();
    let pontos = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor do PDF real")
        .tamanho_pagina_pontos(20)
        .0;
    let esperado_100 = pontos * 96.0 / 72.0;
    assert!(
        (geo.folha.unwrap().width() - esperado_100).abs() <= 0.5,
        "100% deveria ser {pontos} * 96/72 = {esperado_100}"
    );

    // + a partir de Largura vai para o próximo múltiplo de 10 da porcentagem exibida.
    app.estudio.as_mut().unwrap().preferencias.zoom = Zoom::Largura;
    tempo += 0.016;
    let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
    let exibido = app.estudio.as_ref().unwrap().percentual_zoom_exibido();
    let mais = app.estudio.as_ref().unwrap().geometria().zoom_mais;
    tempo += 0.1;
    clicar_com_quadros(&mut app, &ctx, screen, mais.center(), &mut tempo);
    let esperado = ((exibido / 10) + 1) * 10;
    assert_eq!(
        app.estudio.as_ref().unwrap().preferencias.zoom,
        Zoom::Pct(esperado.min(300)),
        "+ deveria partir de {exibido}% para o próximo múltiplo de 10"
    );
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let geo = app.estudio.as_ref().unwrap().geometria();
    let antes_largura = geo.folha.unwrap().width();
    clicar_com_quadros(
        &mut app,
        &ctx,
        screen,
        geo.botao_ajuste_largura.center(),
        &mut tempo,
    );
    assert_eq!(
        app.estudio.as_ref().unwrap().preferencias.zoom,
        Zoom::Largura
    );
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let geo = app.estudio.as_ref().unwrap().geometria();
    // Sem PDFium a página tem 595 pt e 140% fica a só 11 px do teto: compara com o teto.
    assert_ne!(geo.folha.unwrap().width(), antes_largura);
    assert!((geo.folha.unwrap().width() - 1100.0).abs() <= 0.5);
    // Fixação também respeita o teto de 1100px em Largura no modo PDF.
    assert!(app.abrir_fixacao("livro-paginas", Some(1), Some(20)));
    app.fixacao.as_mut().unwrap().preferencias.modo = ModoLeitura::Pdf;
    app.fixacao.as_mut().unwrap().preferencias.zoom = Zoom::Largura;
    tempo += 0.1;
    let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
    let geo = app.fixacao.as_ref().unwrap().geometria();
    assert!(
        geo.folha_pdf.width() <= 1100.0 + 0.5,
        "folha da Fixação deveria ser limitada a 1100px"
    );
    app.fixacao.as_mut().unwrap().preferencias.zoom = Zoom::Pct(100);
    tempo += 0.1;
    let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
    let geo = app.fixacao.as_ref().unwrap().geometria();
    assert!((geo.folha_pdf.width() - esperado_100).abs() <= 0.5);
}

#[test]
fn preferencias_persistem_entre_capitulos_livros_abas_e_telas() {
    let dir = criar_raiz_com_dois_livros();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("alfa", Some(1), None));
    aquecer_app_em(&mut app, &ctx, screen);
    let mut tempo = 0.1;
    let mais = app.estudio.as_ref().unwrap().geometria().zoom_mais;
    clicar_com_quadros(&mut app, &ctx, screen, mais.center(), &mut tempo);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let alvo_texto = app.estudio.as_ref().unwrap().geometria().segmentos_modo[0].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_texto, &mut tempo);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let prefs = app.preferencias_leitura;
    assert_eq!(prefs.modo, ModoLeitura::Texto);
    assert!(matches!(prefs.zoom, Zoom::Pct(_)));

    // Troca de capítulo dentro do Estúdio reconstrói a tela e mantém preferências.
    let capitulo2 = app.estudio.as_ref().unwrap().geometria().capitulos[1].center();
    clicar_com_quadros(&mut app, &ctx, screen, capitulo2, &mut tempo);
    assert_eq!(app.estudio.as_ref().unwrap().capitulo_ativo, 1);
    assert_eq!(app.preferencias_leitura, prefs);
    assert_eq!(app.estudio.as_ref().unwrap().preferencias, prefs);

    // Troca de aba para Fixação herda o mesmo estado.
    let aba_fixacao = app.estudio.as_ref().unwrap().geometria().abas[2].center();
    clicar_com_quadros(&mut app, &ctx, screen, aba_fixacao, &mut tempo);
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    assert_eq!(app.fixacao.as_ref().unwrap().preferencias, prefs);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);

    // Muda modo na Fixação e troca de livro; preferência global acompanha.
    let pdf = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[2].center();
    clicar_com_quadros(&mut app, &ctx, screen, pdf, &mut tempo);
    let prefs_fix = app.fixacao.as_ref().unwrap().preferencias;
    assert_eq!(prefs_fix.modo, ModoLeitura::Pdf);
    assert_eq!(app.preferencias_leitura, prefs_fix);
    assert!(app.abrir_estudio("beta", Some(1), None));
    assert_eq!(app.estudio.as_ref().unwrap().preferencias, prefs_fix);
    assert!(app.abrir_fixacao("beta", Some(1), None));
    assert_eq!(app.fixacao.as_ref().unwrap().preferencias, prefs_fix);

    // Passar pelo Mapa preserva tudo e voltar à leitura continua com o mesmo estado.
    assert!(app.abrir_mapa("alfa"));
    assert_eq!(app.preferencias_leitura, prefs_fix);
    assert!(app.abrir_estudio("alfa", Some(2), None));
    assert_eq!(app.estudio.as_ref().unwrap().preferencias, prefs_fix);
}

#[test]
fn citacao_no_modo_texto_volta_para_hibrido_e_texto_digitado_sobrevive() {
    let dir = criar_raiz_com_paginas();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    let mut tempo = 0.1;

    // Estúdio: clicar citação no modo Texto volta para Híbrido e navega.
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    aquecer_app_em(&mut app, &ctx, screen);
    let alvo_texto = app.estudio.as_ref().unwrap().geometria().segmentos_modo[0].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_texto, &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Texto);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let estudio = app.estudio.as_ref().unwrap();
    let indice_citacao = estudio
        .citacoes
        .iter()
        .position(|citacao| citacao.pagina_pdf_inicio == 54 && citacao.navegavel)
        .expect("citação da página 54");
    let chip = estudio.geometria().chips[indice_citacao];
    clicar_com_quadros(&mut app, &ctx, screen, chip.center(), &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Hibrido);
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 54);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    assert!(app.estudio.as_ref().unwrap().geometria().folha.is_some());

    // Fixação: digita resposta, alterna modos e o texto continua lá.
    assert!(app.abrir_fixacao("livro-paginas", Some(1), Some(20)));
    tempo += 0.016;
    let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
    tempo += 0.016;
    let _ = executar_app_em_tempo(&mut app, &ctx, screen, tempo, Vec::new());
    let alvo_texto = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[0].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_texto, &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Texto);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let (textarea, chip_pergunta) = {
        let geo = app.fixacao.as_ref().unwrap().geometria();
        (
            geo.perguntas[0]
                .textarea
                .expect("textarea da pergunta ativa"),
            geo.perguntas[0].chip_pagina.expect("chip da pergunta"),
        )
    };
    clicar_com_quadros(&mut app, &ctx, screen, textarea.center(), &mut tempo);
    let _ = executar_app_em_tempo(
        &mut app,
        &ctx,
        screen,
        tempo,
        vec![Event::Text("minha anotação".to_string())],
    );
    let digitado = app.fixacao.as_ref().unwrap().perguntas[0].resposta.clone();
    assert!(
        digitado.contains("minha anotação"),
        "resposta digitada: {digitado}"
    );

    let alvo_pdf = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[2].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_pdf, &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Pdf);
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        digitado
    );
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    let alvo_hibrido = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[1].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_hibrido, &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Hibrido);
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        digitado
    );
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);

    // Chip de página no modo Texto da Fixação também volta ao Híbrido.
    let alvo_texto = app.fixacao.as_ref().unwrap().geometria().segmentos_modo[0].center();
    clicar_com_quadros(&mut app, &ctx, screen, alvo_texto, &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Texto);
    avancar_um_quadro(&mut app, &ctx, screen, &mut tempo);
    app.fixacao.as_mut().unwrap().pdf.pagina_atual = 15;
    let chip = app.fixacao.as_ref().unwrap().geometria().perguntas[0]
        .chip_pagina
        .expect("chip da pergunta");
    clicar_com_quadros(&mut app, &ctx, screen, chip.center(), &mut tempo);
    assert_eq!(app.preferencias_leitura.modo, ModoLeitura::Hibrido);
    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, 20);
    let _ = chip_pergunta;
}

#[test]
fn motor_pdf_e_reutilizado_enquanto_identidade_do_arquivo_nao_muda() {
    let dir = criar_raiz_com_paginas();
    let caminho = dir.path().join("livros/livro-paginas.pdf");
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-paginas"));
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_estudio = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor no Estúdio");
    assert!(app.abrir_fixacao("livro-paginas", Some(1), Some(20)));
    let motor_fixacao = app
        .fixacao
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor na Fixação");
    assert!(
        Arc::ptr_eq(&motor_estudio, &motor_fixacao),
        "Fixação deveria reutilizar o mesmo motor do Estúdio"
    );
    assert!(app.abrir_mapa("livro-paginas"));
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_reaberto = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor reaberto");
    assert!(
        Arc::ptr_eq(&motor_estudio, &motor_reaberto),
        "Mapa + Estúdio deveriam reutilizar o motor em cache"
    );

    // Mudar o arquivo invalida a identidade (tamanho/modificação) e reabre.
    std::thread::sleep(Duration::from_millis(20));
    let mut bytes = fs::read(&caminho).expect("ler PDF");
    bytes.push(b'\n');
    fs::write(&caminho, &bytes).expect("alterar PDF");
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_novo = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor após alteração");
    assert!(!Arc::ptr_eq(&motor_estudio, &motor_novo));

    // Erro de abertura não é cacheado: recriar o arquivo volta a abrir.
    fs::remove_file(&caminho).expect("remover PDF");
    let _ = ctx;
    // Remove também pela API pública sem depender do motor antigo.
    assert!(
        !app.abrir_estudio("livro-paginas", Some(1), Some(20))
            || app.estudio.as_ref().unwrap().erro_pdf.is_some()
    );
    criar_pdf(&caminho, 120);
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    assert!(
        app.estudio
            .as_ref()
            .unwrap()
            .motor_compartilhado()
            .is_some(),
        "erro não cacheado deveria permitir abrir depois que o arquivo volta"
    );
}

fn formas_planas(saida: &egui::FullOutput) -> Vec<egui::Shape> {
    fn abrir(forma: &egui::Shape, lista: &mut Vec<egui::Shape>) {
        match forma {
            egui::Shape::Vec(formas) => formas.iter().for_each(|forma| abrir(forma, lista)),
            outra => lista.push(outra.clone()),
        }
    }
    let mut lista = Vec::new();
    for clipped in &saida.shapes {
        abrir(&clipped.shape, &mut lista);
    }
    lista
}

#[test]
fn controle_de_modo_nao_fica_coberto_por_nenhum_painel() {
    let dir = criar_raiz_com_paginas();
    let screen = quadro_de_tamanho(1440.0, 900.0);
    for modo in ModoLeitura::TODOS {
        for fixacao in [false, true] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(1.0);
            let mut app = AppLeitor::nova(dir.path());
            app.preferencias_leitura.modo = modo;
            let (primeiro, segmentos) = if fixacao {
                assert!(app.abrir_fixacao("livro-paginas", Some(1), Some(20)));
                aquecer_app_em(&mut app, &ctx, screen);
                (
                    "Perguntas",
                    app.fixacao.as_ref().unwrap().geometria().segmentos_modo,
                )
            } else {
                assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
                aquecer_app_em(&mut app, &ctx, screen);
                (
                    "Relatório",
                    app.estudio.as_ref().unwrap().geometria().segmentos_modo,
                )
            };
            let formas = formas_planas(&executar_app_em_tempo(
                &mut app,
                &ctx,
                screen,
                1.0,
                Vec::new(),
            ));
            for (rotulo, segmento) in [primeiro, "Híbrido", "PDF"].into_iter().zip(segmentos) {
                let posicao = formas
                    .iter()
                    .rposition(|forma| {
                        matches!(forma, egui::Shape::Text(texto)
                        if texto.galley.text() == rotulo && segmento.contains(texto.pos))
                    })
                    .unwrap_or_else(|| panic!("{rotulo} não foi desenhado ({modo:?})"));
                let coberto = formas[posicao + 1..].iter().any(|forma| {
                    matches!(forma, egui::Shape::Rect(rect)
                        if rect.fill.a() == 255 && rect.rect.contains(segmento.center()))
                });
                assert!(
                    !coberto,
                    "{rotulo} coberto em {modo:?} (fixação: {fixacao})"
                );
            }
        }
    }
}

#[test]
fn titulo_do_relatorio_cabe_na_coluna_em_janela_estreita() {
    let dir = criar_raiz_com_paginas();
    let screen = quadro_de_tamanho(960.0, 640.0);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    app.estudio.as_mut().unwrap().capitulo =
        "Cap. 1 — Um título de capítulo bem mais longo que a coluna".to_string();
    aquecer_app_em(&mut app, &ctx, screen);
    let saida = executar_app_em_tempo(&mut app, &ctx, screen, 1.0, Vec::new());
    let coluna = app.estudio.as_ref().unwrap().geometria().relatorio.unwrap();
    let mut linhas = 0;
    for forma in formas_planas(&saida) {
        if let egui::Shape::Text(texto) = forma {
            let rect = texto.galley.rect.translate(texto.pos.to_vec2());
            if coluna.contains(texto.pos) && rect.height() > 26.0 {
                linhas += 1;
                assert!(
                    rect.right() <= coluna.right() - 30.0,
                    "título cortado: {rect:?}"
                );
            }
        }
    }
    assert!(linhas >= 2, "título deveria ocupar mais de uma linha");
}

#[test]
fn pergunta_longa_aparece_inteira_e_nao_passa_sob_o_controle_de_modo() {
    let dir = criar_raiz_com_paginas();
    let screen = quadro_de_tamanho(960.0, 640.0);
    for modo in [ModoLeitura::Texto, ModoLeitura::Hibrido] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        app.preferencias_leitura.modo = modo;
        assert!(app.abrir_fixacao("livro-paginas", Some(1), Some(20)));
        app.fixacao.as_mut().unwrap().perguntas[0].enunciado =
            format!("{}ultimapalavra", "palavras da pergunta ".repeat(30));
        aquecer_app_em(&mut app, &ctx, screen);
        let textos = textos_da_saida(&executar_app_em_tempo(
            &mut app,
            &ctx,
            screen,
            1.0,
            Vec::new(),
        ));
        assert!(
            textos.contains("ultimapalavra"),
            "pergunta cortada em {modo:?}"
        );
        let geo = app.fixacao.as_ref().unwrap().geometria();
        if modo == ModoLeitura::Texto {
            assert!(
                !geo.central.intersects(geo.controle_modo),
                "texto passa sob o controle"
            );
        }
    }
}

#[test]
fn abrir_capitulo_usa_inicio_do_capitulo_do_relatorio_em_vez_do_mapa() {
    let dir = criar_raiz_com_paginas();
    let raiz = dir.path();
    escrever(
        &raiz.join("relatorios/livro-paginas/00-mapa.md"),
        r#"# Mapa do livro — Livro Páginas

A página do PDF é a página impressa + 14.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Base | 3–10 | 🔴 | 01-base.md |
| 2 | Meio | 13–20 | 🟡 | 02-meio.md |
| 3 | Fim | 21–30 | ⚪ | — |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-paginas/01-base.md"),
        r#"# Capítulo 1 — Base

> 🔴 **Essencial** · páginas 2–10 (PDF 16–24)

## Ideia central

Texto do capítulo (p. 6).

## Perguntas de fixação

1. Pergunta do capítulo? (p. 6)
   - resposta: resposta.
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-paginas/02-meio.md"),
        r#"# Capítulo 2 — Meio

> 🟡 **Só relatório** · páginas 12–20 (PDF 26–34)

## Ideia central

Texto do capítulo dois (p. 15).
"#,
    );
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);

    // Clique no Mapa abre capítulo no início do relatório (PDF 16), não no início do mapa (15).
    assert!(app.abrir_mapa("livro-paginas"));
    aquecer_app(&mut app, &ctx);
    let geo = app.mapa.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.linhas[0].center());
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 16);

    // Sidebar do Estúdio também usa o início do capítulo do relatório (PDF 26), não 25.
    assert!(app.abrir_estudio("livro-paginas", Some(1), None));
    aquecer_app(&mut app, &ctx);
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.capitulos[1].center());
    assert_eq!(app.numero_estudio, Some(2));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 26);

    // Página pedida explicitamente (conceito/citação) continua vencendo.
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 20);

    // Sidebar da Fixação também usa o início do capítulo do relatório.
    assert!(app.abrir_fixacao("livro-paginas", Some(1), None));
    aquecer_app(&mut app, &ctx);
    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.capitulos[1].center());
    assert_eq!(app.fixacao.as_ref().unwrap().capitulo_selecionado, Some(2));
    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, 26);
}

#[test]
fn offset_do_cabecalho_resolve_citacao_impressa_sem_offset_no_mapa() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-offset.pdf"), 80);
    escrever(
        &raiz.join("relatorios/livro-offset/objetivo.md"),
        &objetivo_md(
            "Livro Offset",
            "livros/livro-offset.pdf",
            "Testar offset derivado do cabeçalho",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-offset/00-mapa.md"),
        r#"# Mapa do livro — Livro Offset

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Pensamento | 17–36 | 🔴 | 02-pensamento.md |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-offset/02-pensamento.md"),
        r#"# Cap. 2 — Pensamento

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60)

## Ideia central

A citação impressa aparece na página 39 (p. 39).
"#,
    );
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    assert!(app.abrir_estudio("livro-offset", Some(2), None));
    aquecer_app(&mut app, &ctx);
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 41);
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        textos.contains("17 / 36"),
        "contador deveria usar o offset derivado: {textos}"
    );
    let (indice, navegavel, pdf_inicio, chip) = {
        let estudio = app.estudio.as_ref().unwrap();
        let indice = estudio
            .citacoes
            .iter()
            .position(|citacao| citacao.rotulo.contains("p. 39"))
            .expect("citação p. 39");
        (
            indice,
            estudio.citacoes[indice].navegavel,
            estudio.citacoes[indice].pagina_pdf_inicio,
            estudio.geometria().chips[indice],
        )
    };
    assert!(
        navegavel,
        "citação impressa p. 39 deveria ser navegável com offset derivado"
    );
    assert_eq!(pdf_inicio, 63);
    clicar_app(&mut app, &ctx, chip.center());
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 63);
    let _ = indice;
}

fn criar_raiz_offset_conflitante() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-conflito.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-conflito/objetivo.md"),
        &objetivo_md(
            "Livro Conflito",
            "livros/livro-conflito.pdf",
            "Testar prioridade de offset",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-conflito/00-mapa.md"),
        r#"# Mapa do livro — Livro Conflito

A página do PDF é a página impressa + 20.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Pensamento | 17–36 | 🔴 | 02-pensamento.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Espectro | 2 | 19 |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-conflito/02-pensamento.md"),
        r#"# Cap. 2 — Pensamento

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60)

## Ideia central

Texto fora da faixa (p. 39).
"#,
    );
    dir
}

#[test]
fn conceito_do_mapa_usa_a_numeracao_do_cabecalho_do_capitulo() {
    let dir = criar_raiz_offset_conflitante();
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-conflito"));
    let conceitos = app.mapa.as_ref().unwrap().conceitos_visiveis();
    assert_eq!(conceitos[0].conceito, "Espectro");
    assert_eq!(conceitos[0].destinos[0].pagina_pdf, Some(43));
    assert!(conceitos[0].destinos[0].disponivel);
}

#[test]
fn cabecalho_tem_prioridade_sobre_mapa_no_offset_e_na_navegacao() {
    let dir = criar_raiz_offset_conflitante();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("livro-conflito", Some(2), Some(41)));
    aquecer_app(&mut app, &ctx);
    {
        let estudio = app.estudio.as_ref().unwrap();
        let paginas = estudio.paginas.as_ref().expect("páginas disponíveis");
        assert_eq!(paginas.offset_pdf(), Some(24));
        assert_eq!(paginas.faixa(), Some((41, 60)));
        assert_eq!(estudio.pagina_atual, 41);
        assert_eq!(paginas.pagina_pdf_de_impressa(39), 63);
    }
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        textos.contains("17 / 36"),
        "contador deveria usar o offset do cabeçalho: {textos}"
    );
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.rotulo_pagina.center());
    executar_app(&mut app, &ctx, vec![Event::Text("39".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(
        app.estudio.as_ref().unwrap().pagina_atual,
        63,
        "p. 39 deveria levar à folha 63 com o offset do cabeçalho"
    );
}

fn criar_raiz_pergunta_fora_da_faixa() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-fora.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-fora/objetivo.md"),
        &objetivo_md(
            "Livro Fora",
            "livros/livro-fora.pdf",
            "Testar pergunta fora da faixa",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-fora/00-mapa.md"),
        r#"# Mapa do livro — Livro Fora

A página do PDF é a página impressa + 14.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Base | 1–10 | 🔴 | 01-base.md |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-fora/01-base.md"),
        r#"# Capítulo 1 — Base

> 🔴 **Essencial** · páginas 1–10 (PDF 15–24)

## Ideia central

Texto do capítulo (p. 6).

## Perguntas de fixação

1. Por que a página 40? (p. 40)
   - resposta: citação fora da faixa
"#,
    );
    dir
}

#[test]
fn fixacao_sem_pagina_so_usa_pergunta_ativa_dentro_da_faixa_e_chip_vai_para_fora() {
    let dir = criar_raiz_pergunta_fora_da_faixa();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_estudio("livro-fora", Some(1), Some(15)));
    aquecer_app(&mut app, &ctx);
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.abas[2].center());
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    assert_eq!(
        app.fixacao.as_ref().unwrap().pdf.pagina_atual,
        15,
        "sem página pedida, Fixação deveria abrir no início do capítulo quando a pergunta aponta para fora da faixa"
    );

    aquecer_app(&mut app, &ctx);
    let chip = app.fixacao.as_ref().unwrap().geometria().perguntas[0]
        .chip_pagina
        .expect("chip da pergunta ativa");
    clicar_app(&mut app, &ctx, chip.center());
    assert_eq!(
        app.fixacao.as_ref().unwrap().pdf.pagina_atual,
        54,
        "clicar no chip da pergunta deveria ir para a página citada mesmo fora da faixa"
    );
}

fn criar_raiz_mapa_sem_offset_global() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-conceitos.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-conceitos/objetivo.md"),
        &objetivo_md(
            "Livro Conceitos",
            "livros/livro-conceitos.pdf",
            "Testar conceitos com offset por capítulo",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-conceitos/00-mapa.md"),
        r#"# Mapa do livro — Livro Conceitos

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Base | 1–10 | 🔴 | 01-base.md |
| 2 | Meio | 11–20 | 🟡 | 02-meio.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Conceito Base | 1 | 6 |
| Conceito Meio | 2 | 15 |
| Conceito Fora | 1 | 40 |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-conceitos/01-base.md"),
        r#"# Capítulo 1 — Base

> 🔴 **Essencial** · páginas 1–10 (PDF 25–34)

## Ideia central

Texto (p. 6).
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-conceitos/02-meio.md"),
        r#"# Capítulo 2 — Meio

> 🟡 **Complementar** · páginas 11–20 (PDF 35–44)

## Ideia central

Texto (p. 15).
"#,
    );
    dir
}

#[test]
fn mapa_sem_offset_global_converte_conceito_com_offset_do_capitulo_e_abre() {
    let dir = criar_raiz_mapa_sem_offset_global();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-conceitos"));
    aquecer_app(&mut app, &ctx);

    let conceitos = app.mapa.as_ref().unwrap().conceitos_visiveis();
    let base = conceitos
        .iter()
        .find(|conceito| conceito.conceito == "Conceito Base")
        .expect("Conceito Base");
    assert_eq!(
        base.destinos[0].pagina_pdf,
        Some(30),
        "página impressa 6 + offset 24 do capítulo 1"
    );
    assert!(base.destinos[0].disponivel);
    let fora = conceitos
        .iter()
        .find(|conceito| conceito.conceito == "Conceito Fora")
        .expect("Conceito Fora");
    assert_eq!(
        fora.destinos[0].pagina_pdf,
        Some(64),
        "página 40 + offset 24 do capítulo 1 declarado na coluna Cap."
    );
    assert!(!fora.destinos[0].disponivel);

    let indice = app
        .mapa
        .as_ref()
        .unwrap()
        .conceitos_visiveis()
        .iter()
        .position(|conceito| conceito.conceito == "Conceito Base")
        .unwrap();
    let geo = app.mapa.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.conceitos[indice].center());
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.numero_estudio, Some(1));
    assert_eq!(
        app.estudio.as_ref().unwrap().pagina_atual,
        30,
        "conceito convertido deveria abrir na página disponível"
    );
}

fn criar_raiz_sem_faixa_com_citacoes() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-citacoes.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-citacoes/objetivo.md"),
        &objetivo_md(
            "Livro Citações",
            "livros/livro-citacoes.pdf",
            "Testar citações sem faixa",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-citacoes/00-mapa.md"),
        r#"# Mapa do livro — Livro Citações

A página do PDF é a página impressa + 24.

## 1. Tese central

Ler apenas as páginas citadas.
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-citacoes/01-base.md"),
        r#"# Capítulo 1 — Base

## Ideia central

Texto (p. 19) e (p. 39).
"#,
    );
    dir
}

#[test]
fn sem_faixa_contador_mostra_impresso_e_digitar_39_abre_63_nas_duas_telas() {
    let dir = criar_raiz_sem_faixa_com_citacoes();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());

    assert!(app.abrir_estudio("livro-citacoes", Some(1), Some(43)));
    aquecer_app(&mut app, &ctx);
    {
        let estudio = app.estudio.as_ref().unwrap();
        let paginas = estudio.paginas.as_ref().expect("páginas disponíveis");
        assert_eq!(paginas.faixa(), None);
        assert_eq!(paginas.offset_pdf(), Some(24));
    }
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        !textos.contains("43 / 120"),
        "contador do Estúdio não deveria mostrar o número do PDF: {textos}"
    );
    assert!(
        textos.contains("p. 19"),
        "contador do Estúdio deveria mostrar p. 19 sem faixa: {textos}"
    );
    let geo = app.estudio.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.rotulo_pagina.center());
    executar_app(&mut app, &ctx, vec![Event::Text("39".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 63);

    assert!(app.abrir_fixacao("livro-citacoes", Some(1), Some(43)));
    aquecer_app(&mut app, &ctx);
    {
        let fixacao = app.fixacao.as_ref().unwrap();
        let paginas = fixacao.paginas.as_ref().expect("páginas disponíveis");
        assert_eq!(paginas.faixa(), None);
        assert_eq!(paginas.offset_pdf(), Some(24));
    }
    let textos = executar_app(&mut app, &ctx, Vec::new());
    assert!(
        !textos.contains("43 / 120"),
        "contador da Fixação não deveria mostrar o número do PDF: {textos}"
    );
    assert!(
        textos.contains("p. 19"),
        "contador da Fixação deveria mostrar p. 19 sem faixa: {textos}"
    );
    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar_app(&mut app, &ctx, geo.rotulo_pagina.center());
    executar_app(&mut app, &ctx, vec![Event::Text("39".to_string())]);
    executar_app(
        &mut app,
        &ctx,
        vec![tecla(Key::Enter, Modifiers::default())],
    );
    assert_eq!(app.fixacao.as_ref().unwrap().pdf.pagina_atual, 63);
}

#[test]
fn motor_pdf_reabre_quando_txt_auxiliar_aparece_muda_ou_some() {
    let dir = criar_raiz_com_paginas();
    let txt = dir.path().join("livros/livro-paginas.txt");
    let mut app = AppLeitor::nova(dir.path());

    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_inicial = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor inicial");

    // TXT auxiliar aparece.
    escrever(&txt, "texto auxiliar");
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_com_txt = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor com TXT");
    assert!(
        !Arc::ptr_eq(&motor_inicial, &motor_com_txt),
        "motor deveria reabrir quando o TXT auxiliar aparece"
    );

    // TXT auxiliar muda.
    escrever(&txt, "texto auxiliar alterado e maior");
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_txt_alterado = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor com TXT alterado");
    assert!(
        !Arc::ptr_eq(&motor_com_txt, &motor_txt_alterado),
        "motor deveria reabrir quando o TXT auxiliar muda"
    );

    // TXT auxiliar desaparece.
    fs::remove_file(&txt).expect("remover TXT auxiliar");
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_sem_txt = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor sem TXT");
    assert!(
        !Arc::ptr_eq(&motor_txt_alterado, &motor_sem_txt),
        "motor deveria reabrir quando o TXT auxiliar desaparece"
    );

    // Ausência estável continua reutilizando o motor.
    assert!(app.abrir_estudio("livro-paginas", Some(1), Some(20)));
    let motor_estavel = app
        .estudio
        .as_ref()
        .unwrap()
        .motor_compartilhado()
        .expect("motor estável");
    assert!(Arc::ptr_eq(&motor_sem_txt, &motor_estavel));
}
