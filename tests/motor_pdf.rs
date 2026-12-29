use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use leitura_just_in_time::pdf::epub::LeitorEpub;
use leitura_just_in_time::pdf::fallback::FallbackTextoMotor;
use leitura_just_in_time::pdf::pdfium::candidatos_biblioteca_pdfium;
use leitura_just_in_time::pdf::{abrir_pdf_com_candidatos, clamp_escala, clamp_pagina, MotorPdf};
use lopdf::{dictionary, Document, Object};
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

fn biblioteca_plataforma() -> &'static str {
    if cfg!(target_os = "windows") {
        "pdfium.dll"
    } else if cfg!(target_os = "macos") {
        "libpdfium.dylib"
    } else {
        "libpdfium.so"
    }
}

fn criar_pdf_minimo(caminho: &Path, paginas: usize) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();
    for _ in 0..paginas {
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        });
        kids.push(Object::Reference(page_id));
    }
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => kids,
        "Count" => paginas as i64,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    let arquivo = File::create(caminho).expect("criar pdf temporário");
    doc.save_to(&mut BufWriter::new(arquivo))
        .expect("gravar pdf temporário");
}

fn criar_epub_com_arquivos(caminho: &Path, arquivos: &[(&str, &str)]) {
    let arquivo = File::create(caminho).expect("criar epub temporário");
    let mut zip = zip::ZipWriter::new(arquivo);
    let opcoes = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (nome, conteudo) in arquivos {
        zip.start_file(*nome, opcoes)
            .expect("iniciar arquivo do epub");
        zip.write_all(conteudo.as_bytes())
            .expect("escrever arquivo do epub");
    }
    zip.finish().expect("finalizar epub");
}

fn criar_epub_minimo(caminho: &Path) {
    let arquivos: [(&str, &str); 5] = [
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
    <dc:title xmlns:dc="http://purl.org/dc/elements/1.1/">Livro de Teste</dc:title>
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
    <p>A <strong>arquitetura</strong> de software exige trade-offs.</p>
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
        (
            "OEBPS/ignorado.txt",
            "Este arquivo não está no spine e não deve aparecer.",
        ),
    ];

    criar_epub_com_arquivos(caminho, &arquivos);
}

#[test]
fn candidatos_biblioteca_pdfium_ordem_deterministica() {
    let raiz = Path::new("/repo-books");
    let exe = Path::new("/instalacao/app");
    let lib = biblioteca_plataforma();

    let candidatos =
        candidatos_biblioteca_pdfium(Some("/custom/pdfium/lib"), Some(exe), Some(raiz));
    assert_eq!(
        candidatos,
        vec![
            PathBuf::from("/custom/pdfium/lib"),
            exe.join(lib),
            raiz.join("assets").join("pdfium").join(lib),
        ]
    );

    let sem_env = candidatos_biblioteca_pdfium(None, Some(exe), Some(raiz));
    assert_eq!(
        sem_env,
        vec![exe.join(lib), raiz.join("assets").join("pdfium").join(lib)]
    );

    let so_repo = candidatos_biblioteca_pdfium(None, None, Some(raiz));
    assert_eq!(so_repo, vec![raiz.join("assets").join("pdfium").join(lib)]);

    let vazio = candidatos_biblioteca_pdfium(Some(""), None, None);
    assert!(vazio.is_empty());

    let repetido = candidatos_biblioteca_pdfium(Some("/custom/pdfium/lib"), Some(exe), Some(raiz));
    assert_eq!(candidatos, repetido, "ordem deve ser determinística");
}

#[test]
fn abrir_pdf_sem_pdfium_cai_em_fallback_e_renderiza() {
    let dir = TempDir::new().unwrap();
    let caminho = dir.path().join("minimo.pdf");
    criar_pdf_minimo(&caminho, 3);

    let motor = abrir_pdf_com_candidatos(&caminho, None, &[]).expect("abrir pdf mínimo sem pdfium");
    assert!(motor.modo_fallback());
    assert_eq!(motor.total_paginas(), 3);

    let pagina = motor
        .renderizar_pagina(2, 1.0, None)
        .expect("renderizar página");
    assert!(pagina.largura > 0);
    assert!(pagina.altura > 0);
    assert_eq!(pagina.rgba.len(), pagina.largura * pagina.altura * 4);
    assert!(pagina.modo_fallback);
    assert!(pagina.destaques.is_empty());
    assert_eq!(pagina.rgba[0..4], [255, 255, 255, 255]);

    let ampliada = motor
        .renderizar_pagina(2, 2.0, None)
        .expect("renderizar página ampliada");
    assert!(ampliada.largura > pagina.largura);
    assert!(ampliada.altura > pagina.altura);
    assert_eq!(ampliada.rgba.len(), ampliada.largura * ampliada.altura * 4);

    let reduzida = motor
        .renderizar_pagina(2, 0.5, None)
        .expect("renderizar página reduzida");
    assert!(reduzida.largura < pagina.largura);
    assert!(reduzida.altura < pagina.altura);
    assert_eq!(reduzida.rgba.len(), reduzida.largura * reduzida.altura * 4);
}

#[test]
fn clamping_de_pagina_e_escala() {
    assert_eq!(clamp_pagina(0, 5), 1);
    assert_eq!(clamp_pagina(3, 5), 3);
    assert_eq!(clamp_pagina(5, 5), 5);
    assert_eq!(clamp_pagina(5 + 10, 5), 5);
    assert_eq!(clamp_pagina(1, 1), 1);

    assert_eq!(clamp_escala(0.01), 0.5);
    assert_eq!(clamp_escala(0.5), 0.5);
    assert_eq!(clamp_escala(1.75), 1.75);
    assert_eq!(clamp_escala(3.0), 3.0);
    assert_eq!(clamp_escala(10.0), 6.0);

    let dir = TempDir::new().unwrap();
    let pdf = dir.path().join("clamp.pdf");
    criar_pdf_minimo(&pdf, 3);
    let txt = dir.path().join("clamp.txt");
    std::fs::write(&txt, "Primeira página\x0CSegunda página\x0CTerceira página").unwrap();

    let motor = FallbackTextoMotor::abrir(&pdf, Some(&txt)).unwrap();
    let primeira = motor.renderizar_pagina(0, 1.0, None).unwrap();
    assert!(primeira
        .texto_pagina
        .as_deref()
        .unwrap()
        .contains("Primeira"));
    let ultima = motor.renderizar_pagina(3 + 10, 1.0, None).unwrap();
    assert!(ultima.texto_pagina.as_deref().unwrap().contains("Terceira"));

    let escala_min = motor.renderizar_pagina(1, 0.01, None).unwrap();
    let escala_05 = motor.renderizar_pagina(1, 0.5, None).unwrap();
    assert_eq!(
        (escala_min.largura, escala_min.altura),
        (escala_05.largura, escala_05.altura)
    );
    let escala_max = motor.renderizar_pagina(1, 99.0, None).unwrap();
    let escala_60 = motor.renderizar_pagina(1, 6.0, None).unwrap();
    assert_eq!(
        (escala_max.largura, escala_max.altura),
        (escala_60.largura, escala_60.altura)
    );
}

#[test]
fn fallback_txt_extrai_busca_e_destaca_so_quando_encontra() {
    let dir = TempDir::new().unwrap();
    let pdf = dir.path().join("livro.pdf");
    criar_pdf_minimo(&pdf, 2);
    let txt = dir.path().join("livro.txt");
    std::fs::write(
        &txt,
        "Capítulo inicial\nA Arquitetura é um exercício de trade-offs.\x0CCapítulo final\nOutro trecho sobre arquitetura e padrões.",
    )
    .unwrap();

    let motor = FallbackTextoMotor::abrir(&pdf, Some(&txt)).expect("abrir com txt");
    assert!(motor.modo_fallback());
    assert_eq!(motor.total_paginas(), 2);

    let p1 = motor.renderizar_pagina(1, 1.0, None).unwrap();
    let p2 = motor.renderizar_pagina(2, 1.0, None).unwrap();
    let t1 = p1.texto_pagina.as_deref().unwrap();
    let t2 = p2.texto_pagina.as_deref().unwrap();
    assert!(t1.contains("A Arquitetura é um exercício de trade-offs."));
    assert!(!t1.contains("Capítulo final"));
    assert!(t2.contains("Outro trecho sobre arquitetura e padrões."));

    assert!(p1.destaques.is_empty(), "sem termo, sem destaque");
    assert!(
        motor
            .renderizar_pagina(1, 1.0, Some("inexistente"))
            .unwrap()
            .destaques
            .is_empty(),
        "termo ausente na página não pode fabricar destaque"
    );
    assert!(
        motor
            .renderizar_pagina(1, 1.0, Some("Outro trecho"))
            .unwrap()
            .destaques
            .is_empty(),
        "termo de outra página não pode destacar nesta"
    );

    let destacada = motor
        .renderizar_pagina(1, 1.0, Some("arquitetura"))
        .unwrap();
    assert!(!destacada.destaques.is_empty());
    for ret in &destacada.destaques {
        assert!((0.0..=1.0).contains(&ret.x));
        assert!((0.0..=1.0).contains(&ret.y));
        assert!(ret.w > 0.0 && ret.w <= 1.0);
        assert!(ret.h > 0.0 && ret.h <= 1.0);
        assert!(ret.x + ret.w <= 1.0001);
        assert!(ret.y + ret.h <= 1.0001);
    }

    let ocorrencias = motor.buscar_texto("ARQUITETURA");
    assert_eq!(ocorrencias.len(), 2);
    assert_eq!(ocorrencias[0].pagina_1based, 1);
    assert!(ocorrencias[0].trecho.to_lowercase().contains("arquitetura"));
    assert_eq!(ocorrencias[1].pagina_1based, 2);
    assert!(ocorrencias[1].trecho.to_lowercase().contains("arquitetura"));
    assert!(motor.buscar_texto("inexistente").is_empty());
    assert!(motor.buscar_texto("").is_empty());
}

#[test]
fn leitor_epub_extrai_capitulos_navega_e_busca() {
    let dir = TempDir::new().unwrap();
    let caminho = dir.path().join("livro.epub");
    criar_epub_minimo(&caminho);

    let leitor = LeitorEpub::abrir(&caminho).expect("abrir epub mínimo");
    assert_eq!(leitor.total_capitulos(), 2);

    let cap1 = leitor.capitulo(1).expect("capítulo 1");
    assert_eq!(cap1.indice, 1);
    assert_eq!(cap1.titulo, "Capítulo Um");
    assert!(cap1
        .texto
        .contains("A arquitetura de software exige trade-offs."));
    assert!(!cap1.texto.contains('<'));
    assert!(!cap1.texto.contains("strong"));
    assert!(!cap1.texto.contains("ignorado"));

    let cap2 = leitor.capitulo(2).expect("capítulo 2");
    assert_eq!(cap2.indice, 2);
    assert_eq!(cap2.titulo, "Capítulo Dois");
    assert!(cap2.texto.contains("Padrões e arquitetura evoluem."));
    assert!(!cap2.texto.contains("<p>"));

    let clamp_baixo = leitor.capitulo(0).expect("clamping para primeiro");
    assert_eq!(clamp_baixo.indice, 1);
    let clamp_alto = leitor.capitulo(2 + 10).expect("clamping para último");
    assert_eq!(clamp_alto.indice, 2);

    let ocorrencias = leitor.buscar_texto("ArQuItEtUrA");
    assert_eq!(ocorrencias.len(), 2);
    assert_eq!(ocorrencias[0].pagina_1based, 1);
    assert!(ocorrencias[0].trecho.to_lowercase().contains("arquitetura"));
    assert_eq!(ocorrencias[1].pagina_1based, 2);
    assert!(ocorrencias[1].trecho.to_lowercase().contains("arquitetura"));

    let trade = leitor.buscar_texto("TRADE-OFFS");
    assert_eq!(trade.len(), 1);
    assert_eq!(trade[0].pagina_1based, 1);
    assert!(leitor.buscar_texto("inexistente").is_empty());

    let motor: &dyn MotorPdf = &leitor;
    assert!(!motor.modo_fallback());
    assert_eq!(motor.total_paginas(), 2);
    let render = motor.renderizar_pagina(99, 1.0, Some("padrões")).unwrap();
    assert!(!render.modo_fallback);
    assert!(render.texto_pagina.as_deref().unwrap().contains("Padrões"));
    assert!(!render.destaques.is_empty());
    assert_eq!(render.rgba.len(), render.largura * render.altura * 4);
    let sem_termo = motor.renderizar_pagina(1, 1.0, None).unwrap();
    assert!(sem_termo.destaques.is_empty());
}

const CONTAINER_XML_VALIDO: &str = r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;

fn xhtml_simples(titulo: &str, corpo: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
  <head><title>{titulo}</title></head>
  <body><h1>{titulo}</h1><p>{corpo}</p></body>
</html>"#
    )
}

#[test]
fn leitor_epub_href_percent_encoded_e_fallback_literal() {
    let dir = TempDir::new().unwrap();
    let caminho = dir.path().join("percent.epub");
    let opf = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <manifest>
    <item id="cap1" href="Cap%201.xhtml" media-type="application/xhtml+xml"/>
    <item id="cap2" href="Cap%C3%ADtulo%202.xhtml" media-type="application/xhtml+xml"/>
    <item id="cap3" href="Cap%20Literal.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="cap1"/>
    <itemref idref="cap2"/>
    <itemref idref="cap3"/>
  </spine>
</package>"#;
    let cap1 = xhtml_simples("Capítulo Espaço", "Conteúdo com espaço.");
    let cap2 = xhtml_simples("Capítulo Acento", "Conteúdo com acento.");
    let cap3 = xhtml_simples("Capítulo Literal", "Conteúdo literal.");
    let arquivos: Vec<(&str, &str)> = vec![
        ("META-INF/container.xml", CONTAINER_XML_VALIDO),
        ("OEBPS/content.opf", opf),
        ("OEBPS/Cap 1.xhtml", &cap1),
        ("OEBPS/Capítulo 2.xhtml", &cap2),
        ("OEBPS/Cap%20Literal.xhtml", &cap3),
    ];
    criar_epub_com_arquivos(&caminho, &arquivos);

    let leitor = LeitorEpub::abrir(&caminho).expect("abrir epub com href percent-encoded");
    assert_eq!(leitor.total_capitulos(), 3);
    assert!(leitor
        .capitulo(1)
        .unwrap()
        .texto
        .contains("Conteúdo com espaço."));
    assert!(leitor
        .capitulo(2)
        .unwrap()
        .texto
        .contains("Conteúdo com acento."));
    assert!(leitor
        .capitulo(3)
        .unwrap()
        .texto
        .contains("Conteúdo literal."));
}

#[test]
fn leitor_epub_rejeita_container_xml_malformado_depois_do_rootfile() {
    let dir = TempDir::new().unwrap();
    let caminho = dir.path().join("malformado.epub");
    let container_malformado = r#"<?xml version="1.0"?>
<container>
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf"/>
  </rootfiles>
</errado>"#;
    let opf = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <manifest><item id="cap1" href="cap1.xhtml" media-type="application/xhtml+xml"/></manifest>
  <spine><itemref idref="cap1"/></spine>
</package>"#;
    let cap1 = xhtml_simples("Capítulo", "Texto.");
    let arquivos: Vec<(&str, &str)> = vec![
        ("META-INF/container.xml", container_malformado),
        ("OEBPS/content.opf", opf),
        ("OEBPS/cap1.xhtml", &cap1),
    ];
    criar_epub_com_arquivos(&caminho, &arquivos);

    let erro = LeitorEpub::abrir(&caminho).expect_err("container.xml malformado deve falhar");
    assert!(erro.contains("container.xml"), "erro inesperado: {erro}");
}

#[test]
fn fallback_txt_trunca_secoes_alem_do_total_do_pdf() {
    let dir = TempDir::new().unwrap();
    let pdf = dir.path().join("dois.pdf");
    criar_pdf_minimo(&pdf, 2);
    let txt = dir.path().join("dois.txt");
    std::fs::write(
        &txt,
        "Página 1\x0CPágina 2\x0CPágina 3 inventada\x0CPágina 4 inventada",
    )
    .unwrap();

    let motor = FallbackTextoMotor::abrir(&pdf, Some(&txt)).expect("abrir com txt extra");
    assert_eq!(motor.total_paginas(), 2);
    let ultima = motor.renderizar_pagina(99, 1.0, None).unwrap();
    let texto = ultima.texto_pagina.as_deref().unwrap();
    assert!(texto.contains("Página 2"));
    assert!(!texto.contains("inventada"));
    assert!(motor.buscar_texto("inventada").is_empty());
}

#[test]
fn busca_com_muitas_ocorrencias_e_sigma_final() {
    let dir = TempDir::new().unwrap();
    let pdf = dir.path().join("muitas.pdf");
    criar_pdf_minimo(&pdf, 1);
    let txt = dir.path().join("muitas.txt");
    let mut conteudo = String::new();
    for indice in 0..5000 {
        if indice > 0 {
            conteudo.push(' ');
        }
        conteudo.push_str("arquitetura");
    }
    conteudo.push_str("\nTexto grego: ΟΣ δοκιμή.");
    std::fs::write(&txt, conteudo).unwrap();

    let motor = FallbackTextoMotor::abrir(&pdf, Some(&txt)).expect("abrir com muitas ocorrências");
    let ocorrencias = motor.buscar_texto("ArQuItEtUrA");
    assert_eq!(ocorrencias.len(), 5000);
    assert_eq!(ocorrencias.first().unwrap().pagina_1based, 1);
    assert!(ocorrencias
        .last()
        .unwrap()
        .trecho
        .to_lowercase()
        .contains("arquitetura"));
    assert!(ocorrencias.iter().all(|o| !o.trecho.is_empty()));

    let gregas = motor.buscar_texto("ΟΣ");
    assert_eq!(
        gregas.len(),
        1,
        "sigma final deve casar com a mesma conversão"
    );
    assert!(gregas[0].trecho.contains("ΟΣ"));
}
