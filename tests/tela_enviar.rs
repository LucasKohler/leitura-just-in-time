use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use egui::{Color32, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::PerfilCompressao;
use leitura_just_in_time::ui::fixtures;
use leitura_just_in_time::ui::telas::enviar::{self, CampoFormulario, FormatoEnvio, TelaEnviar};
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

fn executar_raw(
    tela: &mut TelaEnviar,
    ctx: &egui::Context,
    eventos: Vec<Event>,
    dropped_files: Vec<egui::DroppedFile>,
    tempo: f64,
) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(tela_input()),
        time: Some(tempo),
        events: eventos,
        dropped_files,
        ..Default::default()
    };
    let saida = ctx.run(entrada, |ctx| tela.mostrar(ctx));
    let mut textos = Vec::new();
    for clipped in &saida.shapes {
        coletar_shape(&clipped.shape, &mut textos);
    }
    textos
}

fn executar(tela: &mut TelaEnviar, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<String> {
    executar_raw(tela, ctx, eventos, Vec::new(), 0.0)
}

fn aquecer(tela: &mut TelaEnviar, ctx: &egui::Context) -> Vec<String> {
    let _ = executar(tela, ctx, Vec::new());
    executar(tela, ctx, Vec::new())
}

fn clicar(tela: &mut TelaEnviar, ctx: &egui::Context, pos: Pos2) {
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

fn criar_pdf(caminho: &Path, paginas: &[&str]) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let mut kids: Vec<Object> = Vec::new();
    for texto in paginas {
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 18.into()]),
                Operation::new("Td", vec![72.into(), 720.into()]),
                Operation::new("Tj", vec![Object::string_literal(*texto)]),
                Operation::new("ET", vec![]),
            ],
        };
        let bytes = content.encode().expect("codificar página de teste");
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
    fs::read(caminho).expect("ler PDF de teste")
}

fn criar_epub(caminho: &Path) {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do EPUB de teste");
    }
    let arquivo = fs::File::create(caminho).expect("criar arquivo EPUB de teste");
    let mut zip = zip::ZipWriter::new(arquivo);
    let opcoes = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);

    zip.start_file("mimetype", opcoes).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", opcoes).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/cap1.xhtml", opcoes).unwrap();
    zip.write_all(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>Capítulo Um</title></head>
<body><p>Conteúdo</p></body>
</html>"#
            .as_bytes(),
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", opcoes).unwrap();
    zip.write_all(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Livro EPUB Teste</dc:title></metadata>
  <manifest><item id="cap1" href="cap1.xhtml" media-type="application/xhtml+xml"/></manifest>
  <spine><itemref idref="cap1"/></spine>
</package>"#
            .as_bytes(),
    )
    .unwrap();
    zip.finish().unwrap();
}

#[test]
fn tokens_e_medidas_da_ficha_05_envio() {
    assert_eq!(rgb(tema::FUNDO_CHROME), (0xF4, 0xF1, 0xEA));
    assert_eq!(rgb(tema::FUNDO_PRINCIPAL), (0xFA, 0xF8, 0xF5));
    assert_eq!(rgb(tema::FUNDO_FOLHA), (0xFF, 0xFF, 0xFF));
    assert_eq!(rgb(tema::FUNDO_VIEWPORT_PDF), (0xEC, 0xE8, 0xDF));
    assert_eq!(rgb(tema::DIVISORIA), (0xE2, 0xDD, 0xD3));
    assert_eq!(rgb(tema::ACENTO_PRIMARIO), (0xB8, 0x4A, 0x27));
    assert_eq!(rgb(tema::ACENTO_HOVER), (0x9E, 0x3C, 0x1D));
    assert_eq!(rgb(tema::ACENTO_FUNDO_SUAVE), (0xF7, 0xEA, 0xE5));
    assert_eq!(rgb(tema::ACENTO_TEXTO_ATIVO), (0x8C, 0x32, 0x15));
    assert_eq!(rgb(tema::TEXTO_PRIMARIO), (0x1C, 0x19, 0x17));
    assert_eq!(rgb(tema::TEXTO_SECUNDARIO), (0x57, 0x53, 0x4E));

    assert_eq!(enviar::LARGURA_FORMULARIO_MAX, 640.0);
    assert_eq!(enviar::PADDING_FORMULARIO, 32.0);
    assert_eq!(enviar::LARGURA_CAMPO_OFFSET, 96.0);
    assert_eq!(enviar::ALTURA_CAMPO_OFFSET, 32.0);
    assert_eq!(enviar::ALTURA_OPCAO_PERFIL, 44.0);
    assert_eq!(enviar::ALTURA_AREA_ARQUIVO, 66.0);
    assert_eq!(enviar::ALTURA_BOTAO_ACAO, 32.0);
    assert_eq!(enviar::GAP_SECOES, 24.0);
    assert_eq!(enviar::GAP_COLUNAS_PERFIL, 16.0);

    let tela = TelaEnviar::da_fixture();
    let geo = tela.geometria();
    assert_eq!(geo.chrome.height(), 40.0);
    assert_eq!(geo.sidebar.width(), 232.0);
    assert_eq!(geo.container.width(), 640.0);
    assert_eq!(geo.container.left(), 516.0);
    assert_eq!(geo.area_arquivo.width(), 640.0);
    assert_eq!(geo.area_arquivo.height(), enviar::ALTURA_AREA_ARQUIVO);
    assert_eq!(geo.textarea_objetivo.width(), 640.0);
    assert_eq!(geo.opcoes_perfil.len(), 2);
    assert_eq!(geo.opcoes_perfil[0].width(), 312.0);
    assert_eq!(geo.opcoes_perfil[1].width(), 312.0);
    assert_eq!(
        geo.opcoes_perfil[1].left() - geo.opcoes_perfil[0].right(),
        enviar::GAP_COLUNAS_PERFIL
    );
    assert_eq!(geo.opcoes_perfil[0].height(), enviar::ALTURA_OPCAO_PERFIL);
    assert_eq!(geo.campo_offset.width(), enviar::LARGURA_CAMPO_OFFSET);
    assert_eq!(geo.campo_offset.height(), enviar::ALTURA_CAMPO_OFFSET);
    assert_eq!(geo.campo_offset.right(), geo.container.right());
    assert_eq!(geo.botao_gerar.height(), enviar::ALTURA_BOTAO_ACAO);
    assert_eq!(geo.botao_cancelar.height(), enviar::ALTURA_BOTAO_ACAO);
    assert_eq!(geo.botao_gerar.right(), geo.container.right());

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::da_fixture();
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    for esperado in [
        "Voltar à biblioteca",
        "Adicionar livro",
        "Arquivo do livro (PDF ou EPUB)",
        fixtures::envio_livro().arquivo.nome,
        fixtures::envio_livro().arquivo.tamanho,
        fixtures::envio_livro().arquivo.paginas_label,
        fixtures::envio_livro().arquivo.botao_trocar,
        "Objetivo de leitura (objetivo.md)",
        fixtures::envio_livro().objetivo_valor,
        "Perfil de compressão",
        "Arquitetura e Engenharia (~55%)",
        "Produto e Negócios (~80%)",
        "Offset inicial do PDF (opcional)",
        "14",
        "Cancelar",
        "Gerar mapa",
    ] {
        assert!(unido.contains(esperado), "faltou {esperado:?}: {unido}");
    }
    assert_eq!(
        tela.arquivo.as_ref().unwrap().formato,
        Some(FormatoEnvio::Pdf)
    );
    assert_eq!(tela.objetivo, fixtures::envio_livro().objetivo_valor);
    assert_eq!(tela.offset, fixtures::envio_livro().offset_valor);
    assert_eq!(tela.perfil, PerfilCompressao::ArquiteturaEngenharia);
}

#[test]
fn selecao_e_drop_de_arquivo_pdf_e_epub() {
    let dir = tempfile::tempdir().expect("tempdir");
    let pdf = dir.path().join("manual.pdf");
    let epub = dir.path().join("guia.epub");
    criar_pdf(&pdf, &["Página única"]);
    fs::write(&epub, b"epub de teste").unwrap();

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::nova(dir.path());
    let textos = aquecer(&mut tela, &ctx);
    assert!(
        textos
            .join(" ")
            .contains(fixtures::envio_livro().arquivo.acao_selecionar),
        "estado vazio deveria mostrar o botão de selecionar arquivo"
    );

    let pdf_para_seletor = pdf.clone();
    tela.definir_seletor_arquivo(move || Some(pdf_para_seletor.clone()));
    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_arquivo.center());
    let arquivo = tela.arquivo.as_ref().expect("PDF selecionado pelo seletor");
    assert_eq!(arquivo.nome, "manual.pdf");
    assert_eq!(arquivo.formato, Some(FormatoEnvio::Pdf));
    assert!(arquivo.paginas_label.is_some());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("manual.pdf"), "{unido}");
    assert!(unido.contains(fixtures::envio_livro().arquivo.botao_trocar));
    assert!(unido.contains("1 página"), "{unido}");

    let textos = executar_raw(
        &mut tela,
        &ctx,
        Vec::new(),
        vec![egui::DroppedFile {
            path: Some(epub.clone()),
            ..Default::default()
        }],
        0.0,
    );
    let arquivo = tela.arquivo.as_ref().expect("EPUB recebido por drop");
    assert_eq!(arquivo.nome, "guia.epub");
    assert_eq!(arquivo.formato, Some(FormatoEnvio::Epub));
    let unido = textos.join(" ");
    assert!(unido.contains("guia.epub"), "{unido}");
}

#[test]
fn epub_desabilita_offset_e_mostra_aviso_claro() {
    let dir = tempfile::tempdir().expect("tempdir");
    let epub = dir.path().join("guia.epub");
    fs::write(&epub, b"epub de teste").unwrap();

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::nova(dir.path());
    tela.selecionar_arquivo(&epub);
    tela.objetivo = "Estudar capítulos.".to_string();
    tela.offset = "14".to_string();

    assert!(tela.offset_desabilitado());
    let geo = tela.geometria();
    let aviso = geo.aviso_offset.expect("aviso de EPUB deve ocupar espaço");
    assert_eq!(aviso.height(), 18.0);
    let textos = aquecer(&mut tela, &ctx);
    let unido = textos.join(" ");
    assert!(
        unido.contains(fixtures::envio_livro().aviso_epub),
        "aviso do EPUB deveria aparecer: {unido}"
    );

    clicar(&mut tela, &ctx, geo.campo_offset.center());
    assert_ne!(
        tela.campo_focado,
        Some(CampoFormulario::Offset),
        "campo de offset desabilitado não deve receber foco"
    );
    let _ = executar(&mut tela, &ctx, vec![Event::Text("99".to_string())]);
    assert_eq!(tela.offset, "14", "offset não deve mudar com EPUB selecionado");
}

#[test]
fn validacao_inline_para_arquivo_ausente_e_objetivo_vazio() {
    let dir = tempfile::tempdir().expect("tempdir");
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::nova(dir.path());
    let _ = aquecer(&mut tela, &ctx);
    let geo = tela.geometria();
    assert!(!tela.pode_gerar_mapa());
    clicar(&mut tela, &ctx, geo.botao_gerar.center());

    assert!(tela.tentou_submeter);
    assert!(tela.erro_arquivo.is_some());
    assert!(tela.erro_objetivo.is_some());
    assert!(tela.ultima_ingestao.is_none());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(
        unido.contains("Selecione um arquivo PDF ou EPUB"),
        "erro inline de arquivo ausente: {unido}"
    );
    assert!(
        unido.contains("Informe o objetivo de leitura"),
        "erro inline de objetivo vazio: {unido}"
    );
    assert!(!dir.path().join("livros").exists());
    assert!(!dir.path().join("relatorios").exists());

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.textarea_objetivo.center());
    assert_eq!(tela.campo_focado, Some(CampoFormulario::Objetivo));
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Text("Aprender arquitetura.".to_string())],
    );
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.objetivo, "Aprender arquitetura.");
    assert!(
        tela.erro_objetivo.is_none(),
        "erro de objetivo deveria sumir ao digitar"
    );
    assert!(tela.erro_arquivo.is_some());
}

#[test]
fn validacao_inline_rejeita_extensao_invalida_arquivo_ausente_e_offset_nao_numerico() {
    let dir = tempfile::tempdir().expect("tempdir");
    let txt = dir.path().join("nota.txt");
    let pdf = dir.path().join("livro.pdf");
    fs::write(&txt, b"texto").unwrap();
    criar_pdf(&pdf, &["Página um"]);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::nova(dir.path());

    tela.selecionar_arquivo(&txt);
    tela.objetivo = "Ler algo.".to_string();
    let erro = tela.submeter().expect_err("extensão inválida deve falhar");
    assert!(erro.contains("Formato não suportado"), "{erro}");
    assert!(tela
        .erro_arquivo
        .as_deref()
        .unwrap_or_default()
        .contains("Formato não suportado"));
    assert!(tela.erro_offset.is_none());
    assert!(!dir.path().join("livros").exists());
    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(textos.join(" ").contains("Formato não suportado"));

    tela.selecionar_arquivo(&pdf);
    tela.offset = "quatorze".to_string();
    assert!(!tela.pode_gerar_mapa());
    let erro = tela.submeter().expect_err("offset inválido deve falhar");
    assert!(erro.contains("número inteiro"), "{erro}");
    assert!(tela.erro_arquivo.is_none());
    assert!(tela.erro_offset.is_some());
    let textos = executar(&mut tela, &ctx, Vec::new());
    let unido = textos.join(" ");
    assert!(unido.contains("número inteiro"), "{unido}");
    assert!(!dir.path().join("livros").exists());
    assert!(!dir.path().join("relatorios").exists());

    tela.offset.clear();
    tela.selecionar_arquivo(dir.path().join("fantasma.pdf"));
    let erro = tela.submeter().expect_err("arquivo inexistente deve falhar");
    assert!(erro.contains("não encontrado"), "{erro}");
    assert!(tela
        .erro_arquivo
        .as_deref()
        .unwrap_or_default()
        .contains("não encontrado"));
    assert!(!dir.path().join("relatorios").exists());
}

#[test]
fn livro_preexistente_em_livros_sem_mapa_preserva_original_e_gera_relatorios() {
    let dir = tempfile::tempdir().expect("tempdir");
    let caminho = dir.path().join("livros").join("guia-existente.pdf");
    let bytes_originais = criar_pdf(&caminho, &["Conteúdo original do guia"]);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);

    let mut tela = TelaEnviar::nova(dir.path());
    tela.selecionar_arquivo(&caminho);
    let arquivo = tela.arquivo.as_ref().expect("livro existente selecionado");
    assert_eq!(arquivo.slug_existente.as_deref(), Some("guia-existente"));
    tela.objetivo = "Dominar o guia existente.".to_string();

    let textos = aquecer(&mut tela, &ctx);
    assert!(
        textos.join(" ").contains("preservado"),
        "modo pré-existente deveria explicar que o arquivo será preservado"
    );

    let resultado = tela
        .submeter()
        .expect("ingestão sobre livro pré-existente sem mapa");
    assert_eq!(resultado.slug, "guia-existente");
    assert_eq!(resultado.caminho_livro, caminho);
    assert_eq!(
        fs::read(&caminho).unwrap(),
        bytes_originais,
        "arquivo original em livros/ não pode ser sobrescrito"
    );
    assert_eq!(
        resultado.caminho_objetivo,
        dir.path()
            .join("relatorios")
            .join("guia-existente")
            .join("objetivo.md")
    );
    assert_eq!(
        resultado.caminho_mapa,
        dir.path()
            .join("relatorios")
            .join("guia-existente")
            .join("00-mapa.md")
    );
    assert!(resultado.caminho_objetivo.is_file());
    assert!(resultado.caminho_mapa.is_file());
    let md_objetivo = fs::read_to_string(&resultado.caminho_objetivo).unwrap();
    assert!(md_objetivo.contains("Dominar o guia existente."));
    let md_mapa = fs::read_to_string(&resultado.caminho_mapa).unwrap();
    assert!(md_mapa.contains("Rascunho inicial"));
}

#[test]
fn submissao_pela_ui_aciona_ingestao_atomica_e_cria_objetivo_e_mapa() {
    let dir = tempfile::tempdir().expect("tempdir");
    let origem = dir.path().join("entrada").join("arquitetura-moderna.pdf");
    criar_pdf(&origem, &["Primeira pagina", "Segunda pagina"]);
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::nova(dir.path());
    tela.selecionar_arquivo(&origem);
    let _ = aquecer(&mut tela, &ctx);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.textarea_objetivo.center());
    assert_eq!(tela.campo_focado, Some(CampoFormulario::Objetivo));
    let _ = executar(
        &mut tela,
        &ctx,
        vec![Event::Text("Aprender arquitetura moderna.".to_string())],
    );
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.objetivo, "Aprender arquitetura moderna.");

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.opcoes_perfil[1].center());
    assert_eq!(tela.perfil, PerfilCompressao::ProdutoNegocios);

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.campo_offset.center());
    assert_eq!(tela.campo_focado, Some(CampoFormulario::Offset));
    let _ = executar(&mut tela, &ctx, vec![Event::Text("7".to_string())]);
    let _ = executar(&mut tela, &ctx, Vec::new());
    assert_eq!(tela.offset, "7");

    let geo = tela.geometria();
    clicar(&mut tela, &ctx, geo.botao_gerar.center());

    let objetivo = dir
        .path()
        .join("relatorios")
        .join("arquitetura-moderna")
        .join("objetivo.md");
    let mapa = dir
        .path()
        .join("relatorios")
        .join("arquitetura-moderna")
        .join("00-mapa.md");
    assert!(objetivo.is_file(), "objetivo.md deveria ser criado");
    assert!(mapa.is_file(), "00-mapa.md deveria ser criado");
    assert!(dir
        .path()
        .join("livros")
        .join("arquitetura-moderna.pdf")
        .is_file());

    let md_objetivo = fs::read_to_string(&objetivo).unwrap();
    assert!(md_objetivo.contains("Aprender arquitetura moderna."));
    assert!(md_objetivo.contains("Produto"));
    let md_mapa = fs::read_to_string(&mapa).unwrap();
    assert!(md_mapa.contains("página impressa + 7"));
    let resultado = tela
        .ultima_ingestao
        .as_ref()
        .expect("resultado da ingestão registrado");
    assert_eq!(resultado.slug, "arquitetura-moderna");
    assert!(resultado.caminho_objetivo.is_file());
    assert!(resultado.caminho_mapa.is_file());
}

#[test]
fn submissao_de_epub_ignora_offset_desabilitado() {
    let dir = tempfile::tempdir().expect("tempdir");
    let origem = dir.path().join("entrada").join("guia-epub.epub");
    criar_epub(&origem);
    let mut tela = TelaEnviar::nova(dir.path());
    tela.selecionar_arquivo(&origem);
    tela.objetivo = "Estudar capítulos do EPUB.".to_string();
    tela.offset = "999".to_string();
    assert!(tela.offset_desabilitado());

    let resultado = tela.submeter().expect("ingestão de EPUB");
    assert_eq!(resultado.slug, "guia-epub");
    assert!(resultado.caminho_mapa.is_file());
    let md_mapa = fs::read_to_string(&resultado.caminho_mapa).unwrap();
    assert!(
        !md_mapa.contains("página impressa + 999"),
        "offset não deve ser aplicado a EPUB"
    );
    assert!(md_mapa.to_lowercase().contains("epub"));
    let md_objetivo = fs::read_to_string(&resultado.caminho_objetivo).unwrap();
    assert!(md_objetivo.contains("Estudar capítulos do EPUB."));
}

#[test]
fn falha_de_ingestao_exibe_erro_inline_e_preserva_arquivos_existentes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let origem = dir.path().join("entrada").join("duplicado.pdf");
    criar_pdf(&origem, &["texto duplicado"]);
    let marcador = dir
        .path()
        .join("relatorios")
        .join("duplicado")
        .join("marcador.txt");
    fs::create_dir_all(marcador.parent().unwrap()).unwrap();
    fs::write(&marcador, "original").unwrap();

    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaEnviar::nova(dir.path());
    tela.selecionar_arquivo(&origem);
    tela.objetivo = "Tentar duplicar.".to_string();
    let erro = tela.submeter().expect_err("slug duplicado deve falhar");
    assert!(erro.contains("já existe um livro com o slug"), "{erro}");
    assert!(tela.erro_ingestao.is_some());
    assert!(!tela.tentou_submeter || tela.erro_ingestao.is_some());

    let textos = executar(&mut tela, &ctx, Vec::new());
    assert!(
        textos.join(" ").contains("já existe um livro com o slug"),
        "erro da ingestão deveria aparecer inline"
    );
    assert_eq!(fs::read_to_string(&marcador).unwrap(), "original");
    assert!(!dir.path().join("livros").join("duplicado.pdf").exists());
    assert!(tela.ultima_ingestao.is_none());
}

#[test]
fn captura_05_enviar_livro_1440x900_com_dados_da_fixture() {
    let caminho = PathBuf::from(".capturas").join("05-enviar-livro.png");
    let _ = fs::remove_file(&caminho);
    let mut tela = TelaEnviar::da_fixture();
    let geo = tela.geometria();
    captura::capturar_1440x900(&caminho, |ctx| tela.mostrar(ctx))
        .expect("captura 05-enviar-livro deveria salvar o PNG");

    let metadados = fs::metadata(&caminho).expect("PNG deveria existir");
    assert!(metadados.len() > 20_000, "PNG deveria ter conteúdo real");
    let imagem = image::open(&caminho)
        .expect("PNG 05-enviar-livro deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let pixel = |x: u32, y: u32| imagem.get_pixel(x, y).0;
    assert_eq!(pixel(500, 20), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(600, 39), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(100, 500), [0xF4, 0xF1, 0xEA, 0xFF]);
    assert_eq!(pixel(231, 500), [0xE2, 0xDD, 0xD3, 0xFF]);
    assert_eq!(pixel(600, 800), [0xFA, 0xF8, 0xF5, 0xFF]);

    let area = geo.area_arquivo;
    assert_eq!(
        pixel((area.left() + 10.0) as u32, (area.top() + 10.0) as u32),
        [0xF4, 0xF1, 0xEA, 0xFF],
        "área de arquivo deveria ter fundo #F4F1EA"
    );
    let textarea = geo.textarea_objetivo;
    assert_eq!(
        pixel(
            (textarea.right() - 12.0) as u32,
            (textarea.bottom() - 12.0) as u32
        ),
        [0xFF, 0xFF, 0xFF, 0xFF],
        "textarea deveria ser branca"
    );
    let ativo = geo.opcoes_perfil[0];
    assert_eq!(
        pixel((ativo.left() + 8.0) as u32, ativo.center().y as u32),
        [0xF7, 0xEA, 0xE5, 0xFF],
        "perfil ativo deveria usar fundo #F7EAE5"
    );
    let inativo = geo.opcoes_perfil[1];
    assert_eq!(
        pixel((inativo.left() + 8.0) as u32, inativo.center().y as u32),
        [0xFA, 0xF8, 0xF5, 0xFF],
        "perfil inativo deveria usar fundo #FAF8F5"
    );
    let offset = geo.campo_offset;
    assert_eq!(
        pixel((offset.left() + 8.0) as u32, offset.center().y as u32),
        [0xFF, 0xFF, 0xFF, 0xFF],
        "campo de offset deveria ser branco"
    );

    let mut pixels_acento = 0usize;
    for y in geo.botao_gerar.top() as u32..geo.botao_gerar.bottom() as u32 {
        for x in geo.botao_gerar.left() as u32..geo.botao_gerar.right() as u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_acento += 1;
            }
        }
    }
    assert!(
        pixels_acento > 500,
        "botão primário #B84A27 deveria aparecer ({pixels_acento})"
    );

    let mut pixels_borda_ativa = 0usize;
    for y in ativo.top() as u32..ativo.bottom() as u32 {
        for x in ativo.left() as u32..ativo.right() as u32 {
            if pixel(x, y) == [0xB8, 0x4A, 0x27, 0xFF] {
                pixels_borda_ativa += 1;
            }
        }
    }
    assert!(
        pixels_borda_ativa > 100,
        "borda do perfil ativo deveria usar #B84A27 ({pixels_borda_ativa})"
    );
}
