use std::fs;
use std::path::Path;

use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::app::{AppLeitor, TelaAtual};
use leitura_just_in_time::biblioteca::ResultadoBuscaRapida;
use leitura_just_in_time::ui::leitura::ModoLeitura;
use leitura_just_in_time::ui::tema;
use tempfile::TempDir;

use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};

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
| Conceito Épico | 1 | 6 |
| Conceito Meio | 2 | 15 |
| Conceito Pendente | 3 | 25 |
| Conceito Fora | 1 | 40 |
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

fn criar_raiz_com_livro() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-teste.pdf"), 80);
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

fn screen_padrao() -> Rect {
    Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0))
}

fn executar(
    app: &mut AppLeitor,
    ctx: &egui::Context,
    screen: Rect,
    tempo: &mut f64,
    eventos: Vec<Event>,
) -> egui::FullOutput {
    *tempo += 0.016;
    let entrada = RawInput {
        screen_rect: Some(screen),
        time: Some(*tempo),
        events: eventos,
        ..Default::default()
    };
    ctx.run(entrada, |ctx| app.mostrar(ctx))
}

fn aquecer(app: &mut AppLeitor, ctx: &egui::Context, screen: Rect, tempo: &mut f64) {
    let _ = executar(app, ctx, screen, tempo, Vec::new());
    let _ = executar(app, ctx, screen, tempo, Vec::new());
}

fn clicar(app: &mut AppLeitor, ctx: &egui::Context, screen: Rect, pos: Pos2, tempo: &mut f64) {
    let _ = executar(app, ctx, screen, tempo, vec![Event::PointerMoved(pos)]);
    let _ = executar(app, ctx, screen, tempo, Vec::new());
    let _ = executar(app, ctx, screen, tempo, Vec::new());
    let _ = executar(
        app,
        ctx,
        screen,
        tempo,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::default(),
        }],
    );
    let _ = executar(app, ctx, screen, tempo, Vec::new());
    let _ = executar(app, ctx, screen, tempo, Vec::new());
    let _ = executar(
        app,
        ctx,
        screen,
        tempo,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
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

fn coletar_textos(shape: &egui::Shape, textos: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(texto) => textos.push(texto.galley.text().to_string()),
        egui::Shape::Vec(formas) => {
            for forma in formas {
                coletar_textos(forma, textos);
            }
        }
        _ => {}
    }
}

fn textos_da_saida(saida: &egui::FullOutput) -> Vec<String> {
    let mut textos = Vec::new();
    for clipped in &saida.shapes {
        coletar_textos(&clipped.shape, &mut textos);
    }
    textos
}

fn texto_da_saida(saida: &egui::FullOutput) -> String {
    textos_da_saida(saida).join(" ")
}

fn topo_de(app: &AppLeitor) -> &leitura_just_in_time::ui::chrome::RespostaTopo {
    match app.tela_atual {
        TelaAtual::Biblioteca => &app.biblioteca.ultimo_topo,
        TelaAtual::Mapa => &app.mapa.as_ref().expect("mapa").ultimo_topo,
        TelaAtual::Estudio => &app.estudio.as_ref().expect("estudio").ultimo_topo,
        TelaAtual::Fixacao => &app.fixacao.as_ref().expect("fixacao").ultimo_topo,
        TelaAtual::Enviar => &app.enviar.as_ref().expect("enviar").ultimo_topo,
    }
}

fn campo_busca(app: &AppLeitor) -> Rect {
    topo_de(app).busca.expect("campo de busca do topo")
}

fn posicao_texto(saida: &egui::FullOutput, alvo: &str) -> Option<Pos2> {
    fn procurar(shape: &egui::Shape, alvo: &str, achado: &mut Option<Pos2>) {
        match shape {
            egui::Shape::Text(texto) => {
                if texto.galley.text().trim() == alvo {
                    *achado = Some(texto.pos + texto.galley.size() / 2.0);
                }
            }
            egui::Shape::Vec(formas) => {
                for forma in formas {
                    procurar(forma, alvo, achado);
                }
            }
            _ => {}
        }
    }
    let mut achado = None;
    for clipped in &saida.shapes {
        procurar(&clipped.shape, alvo, &mut achado);
    }
    achado
}

fn preparar_tela(app: &mut AppLeitor, tela: TelaAtual) {
    match tela {
        TelaAtual::Mapa => assert!(app.abrir_mapa("livro-teste")),
        TelaAtual::Estudio => assert!(app.abrir_estudio("livro-teste", Some(1), Some(15))),
        TelaAtual::Fixacao => assert!(app.abrir_fixacao("livro-teste", Some(1), None)),
        TelaAtual::Enviar => app.abrir_enviar_novo(),
        TelaAtual::Biblioteca => app.abrir_biblioteca(),
    }
}

#[test]
fn abre_por_clique_e_ctrl_k_em_cada_tela_sem_sair_dela() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctrl = Modifiers::CTRL;
    for tela in [
        TelaAtual::Mapa,
        TelaAtual::Estudio,
        TelaAtual::Fixacao,
        TelaAtual::Enviar,
    ] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = AppLeitor::nova(dir.path());
        preparar_tela(&mut app, tela);
        let mut tempo = 0.0;
        aquecer(&mut app, &ctx, screen, &mut tempo);
        assert_eq!(app.tela_atual, tela);

        let campo = campo_busca(&app);
        clicar(&mut app, &ctx, screen, campo.center(), &mut tempo);
        assert_eq!(
            app.tela_atual, tela,
            "clique no campo não deve sair da tela"
        );
        let saida = executar(
            &mut app,
            &ctx,
            screen,
            &mut tempo,
            vec![Event::Text("Conceito".to_string())],
        );
        let texto = texto_da_saida(&saida);
        assert!(
            texto.contains("Conceito Base"),
            "{tela:?}: busca por clique deveria mostrar Conceito Base: {texto}"
        );
        if tela == TelaAtual::Enviar {
            assert!(texto.contains("Conceitos"));
            assert!(texto.contains("Livro Teste"));
        }
        let _ = executar(
            &mut app,
            &ctx,
            screen,
            &mut tempo,
            vec![tecla(Key::Escape, Modifiers::NONE)],
        );
        assert_eq!(app.tela_atual, tela);

        let _ = executar(
            &mut app,
            &ctx,
            screen,
            &mut tempo,
            vec![tecla(Key::K, ctrl)],
        );
        assert_eq!(app.tela_atual, tela, "Ctrl+K não deve sair da tela");
        let saida = executar(
            &mut app,
            &ctx,
            screen,
            &mut tempo,
            vec![Event::Text("Meio".to_string())],
        );
        let texto = texto_da_saida(&saida);
        assert!(
            texto.contains("Meio"),
            "{tela:?}: Ctrl+K deveria mostrar resultado com Meio: {texto}"
        );
        let _ = executar(
            &mut app,
            &ctx,
            screen,
            &mut tempo,
            vec![tecla(Key::Escape, Modifiers::NONE)],
        );
    }
}

#[test]
fn esc_e_clique_fora_fecham_e_texto_setas_nao_vazam_para_fixacao() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("livro-teste", Some(1), Some(16)));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    app.fixacao.as_mut().unwrap().perguntas[0].resposta = "Resposta original".to_string();
    let pagina_antes = app.fixacao.as_ref().unwrap().pdf.pagina_atual;

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito".to_string())],
    );
    assert!(texto_da_saida(&saida).contains("Conceito Base"));
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::ArrowRight, Modifiers::NONE)],
    );
    assert!(texto_da_saida(&saida).contains("Conceito Base"));
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::ArrowDown, Modifiers::NONE)],
    );
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        "Resposta original",
        "texto da busca não pode entrar na resposta"
    );
    assert_eq!(
        app.fixacao.as_ref().unwrap().pdf.pagina_atual,
        pagina_antes,
        "setas da busca não podem trocar a página"
    );

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    );
    let saida = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    assert!(!texto_da_saida(&saida).contains("Nada encontrado"));

    // Reabre, pesquisa e fecha clicando fora.
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito".to_string())],
    );
    clicar(&mut app, &ctx, screen, Pos2::new(60.0, 500.0), &mut tempo);
    let saida = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    assert!(!texto_da_saida(&saida).contains("Conceito Base"));
    assert_eq!(app.tela_atual, TelaAtual::Fixacao);
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        "Resposta original"
    );
}

#[test]
fn clique_em_resultado_abre_destino_sem_acionar_o_mapa_atras() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito Meio".to_string())],
    );
    let pos = posicao_texto(&saida, "Conceito Meio").expect("linha Conceito Meio");
    clicar(&mut app, &ctx, screen, pos, &mut tempo);
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.slug_estudio.as_deref(), Some("livro-teste"));
    assert_eq!(app.numero_estudio, Some(2));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 29);
    assert!(
        app.mapa.as_ref().unwrap().ultima_acao.is_none(),
        "clique na lista não pode acionar o conceito do mapa atrás"
    );
}

#[test]
fn enter_abre_primeiro_resultado_e_trecho_abre_pagina_com_termo() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("livro-teste", Some(1), None));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Pagina 20".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(texto.contains("Trechos do livro"), "{texto}");
    assert!(texto.contains("p. 6"), "página impressa do trecho: {texto}");
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    let estudio = app.estudio.as_ref().unwrap();
    assert_eq!(estudio.pagina_atual, 20);
    assert_eq!(estudio.termo_busca_ativo(), Some("Pagina 20"));

    // Capítulo pendente e conceito sem destino disponível não aparecem.
    assert!(app.abrir_mapa("livro-teste"));
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Fim".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(texto.contains("Cap. 3 — Fim") || texto.contains("Nada encontrado"));
    assert!(
        app.busca.grupos.is_empty(),
        "capítulo pendente não entra: {:?}",
        app.busca.grupos
    );
    assert!(texto.contains("Nada encontrado para “Fim”"), "{texto}");
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    );

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Pendente".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(texto.contains("Conceito Pendente") || texto.contains("Nada encontrado"));
    assert!(
        app.busca
            .grupos
            .iter()
            .all(|grupo| grupo.itens.iter().all(|item| !matches!(item, leitura_just_in_time::ui::busca::ResultadoBusca::Conceito { nome, .. } if nome == "Conceito Pendente"))),
        "conceito pendente não entra: {:?}",
        app.busca.grupos
    );
    assert!(texto.contains("Nada encontrado para “Pendente”"), "{texto}");
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    );

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Pagina 40".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(
        texto.contains("Nada encontrado para “Pagina 40”"),
        "{texto}"
    );
    assert!(
        app.busca.grupos.is_empty(),
        "trecho de página indisponível não entra: {:?}",
        app.busca.grupos
    );
}

#[test]
fn conceito_sem_destino_nao_entra_e_sem_motor_nao_ha_trechos() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Fora".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(app.busca.grupos.is_empty(), "conceito fora não entra");
    assert!(texto.contains("Nada encontrado para “Fora”"), "{texto}");
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    );

    fs::remove_file(dir.path().join("livros/livro-teste.pdf")).expect("remover PDF");
    let mut app_sem_motor = AppLeitor::nova(dir.path());
    assert!(app_sem_motor.abrir_mapa("livro-teste"));
    let mut tempo_sem_motor = 0.0;
    aquecer(&mut app_sem_motor, &ctx, screen, &mut tempo_sem_motor);
    let _ = executar(
        &mut app_sem_motor,
        &ctx,
        screen,
        &mut tempo_sem_motor,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app_sem_motor,
        &ctx,
        screen,
        &mut tempo_sem_motor,
        vec![Event::Text("Pagina 20".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(!texto.contains("Trechos do livro"), "{texto}");
    assert!(
        app_sem_motor.busca.grupos.is_empty(),
        "sem motor não deveria haver trechos"
    );
}

#[test]
fn busca_sem_acento_acha_conceito_com_acento() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Epico".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(texto.contains("Conceito Épico"), "{texto}");
}

#[test]
fn enter_abre_capitulo_e_resultado_conceito_sai_do_modo_relatorio() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Meio".to_string())],
    );
    assert_eq!(app.tela_atual, TelaAtual::Mapa);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.numero_estudio, Some(2));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 25);

    assert!(app.abrir_estudio("livro-teste", Some(1), Some(15)));
    app.estudio.as_mut().unwrap().preferencias.modo = ModoLeitura::Texto;
    app.preferencias_leitura.modo = ModoLeitura::Texto;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito Meio".to_string())],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.numero_estudio, Some(2));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 29);
    assert_eq!(
        app.estudio.as_ref().unwrap().preferencias.modo,
        ModoLeitura::Hibrido
    );
}

#[test]
fn enviar_mostra_conceito_com_livro_e_abre_pagina_do_conceito() {
    let dir = criar_raiz_com_dois_livros();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    app.abrir_enviar_novo();
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito Base".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(texto.contains("Conceitos"), "{texto}");
    assert!(texto.contains("Conceito Base"), "{texto}");
    assert!(texto.contains("Livro Alfa"), "{texto}");
    assert!(texto.contains("Livro Beta"), "{texto}");
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.slug_estudio.as_deref(), Some("alfa"));
    assert_eq!(app.numero_estudio, Some(1));
    assert_eq!(app.estudio.as_ref().unwrap().pagina_atual, 20);
}

#[test]
fn busca_nao_refaz_quando_o_texto_nao_muda() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito".to_string())],
    );
    let atualizacoes = app.busca.atualizacoes;
    for _ in 0..3 {
        let _ = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    }
    assert_eq!(app.busca.atualizacoes, atualizacoes);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text(" ".to_string())],
    );
    assert_eq!(app.busca.atualizacoes, atualizacoes);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Base".to_string())],
    );
    assert_eq!(app.busca.atualizacoes, atualizacoes + 1);
}

#[test]
fn ctrl_k_com_busca_aberta_seleciona_tudo() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito".to_string())],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Meio".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert_eq!(app.busca.texto, "Meio");
    assert!(texto.contains("Conceito Meio"), "{texto}");
    assert!(app.busca.grupos.iter().all(|grupo| {
        grupo.itens.iter().all(|item| match item {
            leitura_just_in_time::ui::busca::ResultadoBusca::Conceito { nome, .. } => {
                nome != "Conceito Base"
            }
            _ => true,
        })
    }));
}

#[test]
fn resposta_da_fixacao_persiste_ao_abrir_fechar_e_abrir_resultado() {
    let dir = criar_raiz_com_livro();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_fixacao("livro-teste", Some(1), None));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);

    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar(
        &mut app,
        &ctx,
        screen,
        geo.perguntas[0]
            .botao_revelar
            .expect("botão revelar")
            .center(),
        &mut tempo,
    );
    let _ = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    let geo = app.fixacao.as_ref().unwrap().geometria();
    clicar(
        &mut app,
        &ctx,
        screen,
        geo.perguntas[0].textarea.expect("textarea").center(),
        &mut tempo,
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Minha resposta".to_string())],
    );
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        "Minha resposta"
    );

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    );
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        "Minha resposta"
    );

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito Meio".to_string())],
    );
    let pos = posicao_texto(&saida, "Conceito Meio").expect("linha Conceito Meio");
    clicar(&mut app, &ctx, screen, pos, &mut tempo);
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert!(app.abrir_fixacao("livro-teste", Some(1), None));
    assert_eq!(
        app.fixacao.as_ref().unwrap().perguntas[0].resposta,
        "Minha resposta"
    );
}

#[test]
fn enviar_mostra_livros_e_conceitos_e_abre_livro() {
    let dir = criar_raiz_com_dois_livros();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    app.abrir_enviar_novo();
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Beta".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(texto.contains("Livros"), "{texto}");
    assert!(texto.contains("Livro Beta"), "{texto}");
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(app.slug_estudio.as_deref(), Some("beta"));
}

#[test]
fn lista_cabe_na_janela_e_fica_por_cima_em_960x640() {
    let dir = criar_raiz_com_livro();
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(960.0, 640.0));
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-teste"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let campo = campo_busca(&app);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("a".to_string())],
    );

    fn coletar_retangulos(
        shape: &egui::Shape,
        retangulos: &mut Vec<(usize, egui::epaint::RectShape)>,
        indice: &mut usize,
    ) {
        match shape {
            egui::Shape::Rect(retangulo) => {
                retangulos.push((*indice, retangulo.clone()));
                *indice += 1;
            }
            egui::Shape::Vec(formas) => {
                for forma in formas {
                    coletar_retangulos(forma, retangulos, indice);
                }
            }
            _ => {
                *indice += 1;
            }
        }
    }
    let mut retangulos = Vec::new();
    let mut indice = 0;
    for clipped in &saida.shapes {
        coletar_retangulos(&clipped.shape, &mut retangulos, &mut indice);
    }
    let painel = retangulos
        .iter()
        .find(|(_, r)| {
            r.fill == tema::FUNDO_FOLHA
                && r.rect.top() >= campo.bottom()
                && r.rect.width() >= 419.0
                && r.rect.right() <= screen.right() + 0.5
                && r.rect.left() >= -0.5
                && r.rect.bottom() <= screen.bottom() + 0.5
                && r.rect.height() > 40.0
        })
        .expect("painel da lista dentro da janela");
    assert!(
        (painel.1.rect.right() - campo.right()).abs() <= 1.0,
        "lista alinhada ao campo: {:?} vs {:?}",
        painel.1.rect,
        campo
    );
    let centro = painel.1.rect.center();
    let ultimo_opaco = retangulos
        .iter()
        .rev()
        .find(|(_, r)| r.rect.contains(centro) && r.fill.a() > 200)
        .expect("forma opaca no centro da lista");
    assert!(
        [
            tema::FUNDO_FOLHA,
            tema::ACENTO_FUNDO_SUAVE,
            tema::FUNDO_VIEWPORT_PDF,
        ]
        .contains(&ultimo_opaco.1.fill),
        "lista deveria estar por cima; cor final {:?}",
        ultimo_opaco.1.fill
    );
    assert!(painel.0 > 0);
}

#[test]
fn trecho_nao_comeca_nem_termina_no_meio_da_palavra() {
    use leitura_just_in_time::ui::busca::aparar_trecho;
    assert_eq!(
        aparar_trecho(
            "verything in software is a trade-off, sometimes with incom",
            "TRADE"
        ),
        "…in software is a trade-off, sometimes with…"
    );
    assert_eq!(aparar_trecho("decisão única", "decisao"), "decisão…");
    assert_eq!(aparar_trecho("arquitetura", "arquit"), "arquitetura");
}

#[test]
fn trecho_com_acento_e_achado_sem_acento_e_destacado_como_esta_no_livro() {
    let dir = criar_raiz_com_livro();
    // Sem PDFium o texto vem do .txt: a página 20 ganha uma palavra acentuada.
    let paginas: Vec<String> = (1..=30)
        .map(|numero| {
            if numero == 20 {
                "uma decisão difícil".into()
            } else {
                format!("folha {numero}")
            }
        })
        .collect();
    escrever(
        &dir.path().join("livros/livro-teste.txt"),
        &paginas.join("\u{c}"),
    );
    let motor = leitura_just_in_time::pdf::fallback::FallbackTextoMotor::abrir(
        &dir.path().join("livros/livro-teste.pdf"),
        Some(&dir.path().join("livros/livro-teste.txt")),
    )
    .expect("abrir texto auxiliar");
    let achados = leitura_just_in_time::pdf::MotorPdf::buscar_texto(&motor, "DECISAO");
    assert_eq!(achados.len(), 1);
    assert_eq!(achados[0].pagina_1based, 20);
    assert_eq!(
        leitura_just_in_time::ui::busca::termo_no_trecho(&achados[0].trecho, "DECISAO"),
        "decisão"
    );
}

fn criar_raiz_conceito_offset_conflitante() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-conceito.pdf"), 120);
    escrever(
        &raiz.join("relatorios/livro-conceito/objetivo.md"),
        &objetivo_md(
            "Livro Conceito",
            "livros/livro-conceito.pdf",
            "Buscar conceitos com offset correto",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-conceito/00-mapa.md"),
        r#"# Mapa do livro — Livro Conceito

A página do PDF é a página impressa + 20.

## 1. Tese central

Conceitos devem abrir a página certa.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 2 | Alvo | 17–36 | 🔴 | 02-alvo.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Conceito Alvo | 2 | 39 |
| Conceito Fora | 2 | 90 |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-conceito/02-alvo.md"),
        r#"# Capítulo 2 — Alvo

> 🔴 **Essencial** · páginas 17–36 (PDF 41–60)

## Ideia central

Texto na página fora da faixa (p. 39).
"#,
    );
    dir
}

fn criar_raiz_conceito_folha() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    criar_pdf(&raiz.join("livros/livro-folha.pdf"), 80);
    escrever(
        &raiz.join("relatorios/livro-folha/objetivo.md"),
        &objetivo_md(
            "Livro Folha",
            "livros/livro-folha.pdf",
            "Testar rótulos de folhas iniciais",
        ),
    );
    escrever(
        &raiz.join("relatorios/livro-folha/00-mapa.md"),
        r#"# Mapa do livro — Livro Folha

A página do PDF é a página impressa + 20.

## 1. Tese central

Folhas anteriores à numeração impressa aparecem como PDF.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Início | 1–20 | 🟡 | 01-inicio.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Conceito Folha | 1 | PDF 2 |
"#,
    );
    escrever(
        &raiz.join("relatorios/livro-folha/01-inicio.md"),
        r#"# Capítulo 1 — Início

> 🟡 **Só relatório** · páginas 1–20 (PDF 21–40)

## Ideia central

A folha inicial existe (PDF 2).
"#,
    );
    dir
}

fn executar_busca_conceito_in_book(raiz: &Path, consulta: &str) -> Option<usize> {
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    assert!(app.abrir_mapa("livro-conceito"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text(consulta.to_string())],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    let _ = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    (app.tela_atual == TelaAtual::Estudio)
        .then(|| app.estudio.as_ref().map(|estudio| estudio.pagina_atual))
        .flatten()
}

fn executar_busca_conceito_enviar(raiz: &Path, consulta: &str) -> Option<usize> {
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    app.abrir_enviar_novo();
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text(consulta.to_string())],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Enter, Modifiers::NONE)],
    );
    let _ = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    (app.tela_atual == TelaAtual::Estudio)
        .then(|| app.estudio.as_ref().map(|estudio| estudio.pagina_atual))
        .flatten()
}

fn executar_busca_conceito_biblioteca(raiz: &Path, consulta: &str) -> Option<usize> {
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(raiz);
    app.abrir_biblioteca();
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text(consulta.to_string())],
    );
    let _ = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    let rect = app.biblioteca.geometria().conceitos.first().copied();
    let rect = rect?;
    clicar(&mut app, &ctx, screen, rect.center(), &mut tempo);
    let _ = executar(&mut app, &ctx, screen, &mut tempo, Vec::new());
    (app.tela_atual == TelaAtual::Estudio)
        .then(|| app.estudio.as_ref().map(|estudio| estudio.pagina_atual))
        .flatten()
}

#[test]
fn busca_de_conceito_usa_o_mesmo_offset_do_capitulo_nos_tres_modos() {
    let dir = criar_raiz_conceito_offset_conflitante();
    let in_book = executar_busca_conceito_in_book(dir.path(), "Conceito Alvo");
    let enviar = executar_busca_conceito_enviar(dir.path(), "Conceito Alvo");
    let biblioteca = executar_busca_conceito_biblioteca(dir.path(), "Conceito Alvo");
    assert_eq!(
        [in_book, enviar, biblioteca],
        [Some(63), Some(63), Some(63)],
        "conceito do cap. 2 p. 39 com relatório PDF 41–60 deve abrir a página 63 nos três modos"
    );
}

#[test]
fn busca_da_biblioteca_nao_mostra_conceito_fora_das_paginas_do_relatorio() {
    let dir = criar_raiz_conceito_offset_conflitante();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    app.abrir_biblioteca();
    app.biblioteca.busca = "Conceito Fora".to_string();
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    assert!(
        app.biblioteca.conceitos_encontrados().is_empty(),
        "conceito fora das páginas cobertas pelo relatório não pode aparecer na Biblioteca"
    );
}

#[test]
fn busca_no_livro_rotula_folha_inicial_como_pdf() {
    let dir = criar_raiz_conceito_folha();
    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    assert!(app.abrir_mapa("livro-folha"));
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Conceito Folha".to_string())],
    );
    let textos = textos_da_saida(&saida);
    let texto = textos.join(" ");
    assert!(
        texto.contains("PDF 2"),
        "conceito na folha anterior à numeração deve mostrar PDF 2: {texto}"
    );
    assert!(
        !textos.iter().any(|rotulo| rotulo.trim() == "p. 1"),
        "folha anterior à numeração não pode aparecer como p. 1: {texto}"
    );
    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::Escape, Modifiers::NONE)],
    );

    let _ = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![tecla(Key::K, Modifiers::CTRL)],
    );
    let saida = executar(
        &mut app,
        &ctx,
        screen,
        &mut tempo,
        vec![Event::Text("Pagina 2".to_string())],
    );
    let texto = texto_da_saida(&saida);
    assert!(
        texto.contains("PDF 2"),
        "trecho na folha anterior à numeração deve mostrar PDF 2: {texto}"
    );
}

#[test]
fn conceito_com_o_mesmo_nome_abre_a_pagina_da_sua_linha() {
    let dir = criar_raiz_conceito_offset_conflitante();
    let mapa = dir.path().join("relatorios/livro-conceito/00-mapa.md");
    let texto = fs::read_to_string(&mapa).unwrap().replace(
        "| Conceito Alvo | 2 | 39 |",
        "| Conceito Alvo | 2 | 18 |\n| Conceito Alvo | 2 | 39 |",
    );
    fs::write(&mapa, texto).unwrap();

    let screen = screen_padrao();
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut app = AppLeitor::nova(dir.path());
    app.biblioteca.busca = "Conceito Alvo".to_string();
    let paginas: Vec<Option<u32>> = app
        .biblioteca
        .conceitos_encontrados()
        .into_iter()
        .map(|resultado| match resultado {
            ResultadoBuscaRapida::Conceito { pagina_pdf, .. } => pagina_pdf,
            ResultadoBuscaRapida::Livro { .. } => None,
        })
        .collect();
    assert_eq!(paginas, [Some(42), Some(63)], "Biblioteca");

    app.abrir_enviar_novo();
    let mut tempo = 0.0;
    aquecer(&mut app, &ctx, screen, &mut tempo);
    for evento in [
        tecla(Key::K, Modifiers::CTRL),
        Event::Text("Conceito Alvo".to_string()),
        tecla(Key::ArrowDown, Modifiers::NONE),
        tecla(Key::Enter, Modifiers::NONE),
    ] {
        let _ = executar(&mut app, &ctx, screen, &mut tempo, vec![evento]);
    }
    assert_eq!(app.tela_atual, TelaAtual::Estudio);
    assert_eq!(
        app.estudio.as_ref().map(|estudio| estudio.pagina_atual),
        Some(63),
        "Enviar: o segundo resultado abre a página da segunda linha"
    );
}

#[test]
fn nova_busca_na_biblioteca_ve_o_relatorio_alterado() {
    let dir = criar_raiz_conceito_offset_conflitante();
    let mut app = AppLeitor::nova(dir.path());
    app.biblioteca.busca = "Conceito Alvo".to_string();
    assert_eq!(app.biblioteca.conceitos_encontrados().len(), 1);

    escrever(
        &dir.path().join("relatorios/livro-conceito/02-alvo.md"),
        "# Capítulo 2 — Alvo\n\n> 🔴 **Essencial** · páginas 17–36 (PDF 41–60)\n\n## Ideia central\n\nSem citação.\n",
    );
    app.biblioteca.busca = "Conceito".to_string();
    assert!(
        app.biblioteca.conceitos_encontrados().is_empty(),
        "a p. 39 deixou de ser coberta: a nova busca não pode oferecê-la"
    );
}
