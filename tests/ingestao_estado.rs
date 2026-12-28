use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use leitura_just_in_time::biblioteca::{
    buscar_rapido, descobrir_livros, filtrar_livros, resolver_raiz_biblioteca, FiltroBiblioteca,
    ResultadoBuscaRapida, StatusLivro,
};
use leitura_just_in_time::estado::{
    carregar_estado, registrar_resposta, revelar_gabarito, salvar_estado, EstadoLocal,
    UltimaLeitura,
};
use leitura_just_in_time::ingestao::{gerar_slug, ingerir_livro, PedidoIngestao};
use leitura_just_in_time::modelos::{FormatoLivro, PerfilCompressao};
use leitura_just_in_time::parsers::mapa::parse_mapa;
use leitura_just_in_time::parsers::objetivo::parse_objetivo;
use leitura_just_in_time::parsers::relatorio::hash_enunciado;

use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use tempfile::TempDir;

fn escrever(caminho: &Path, conteudo: &str) {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do arquivo de teste");
    }
    fs::write(caminho, conteudo).expect("escrever arquivo de teste");
}

fn objetivo_md(titulo: &str, autores: &str, arquivo: &str, objetivo: &str) -> String {
    format!(
        "# {titulo}\n\n- **Autores:** {autores}\n- **Editora / ano:** Editora Teste, 2024\n- **Arquivo:** `{arquivo}`\n- **Tipo:** Arquitetura (compressão alvo ~50–60%)\n- **Status:** teste\n\n## Objetivo de aprendizado\n\n{objetivo}\n"
    )
}

fn mapa_md(titulo: &str, offset: i32, conceitos: &[(&str, &str, &str)]) -> String {
    let mut md = format!(
        "# Mapa do livro — {titulo}\n\nA página do PDF é a página impressa + {offset}.\n\n## 1. Tese central\n\nTese de teste.\n\n## 3. Classificação dos capítulos\n\n| Cap. | Título | Páginas | Classe | Por quê |\n|---|---|---|---|---|\n| 1 | Base | 1–10 | 🔴 | essencial |\n| 2 | Meio | 11–20 | 🟡 | resumo |\n| 3 | Fim | 21–30 | ⚪ | referência |\n\n## 5. Índice de conceitos\n\n| Conceito | Cap. | Páginas |\n|---|---|---|\n"
    );
    for (conceito, capitulo, paginas) in conceitos {
        md.push_str(&format!("| {conceito} | {capitulo} | {paginas} |\n"));
    }
    md
}

fn criar_pdf_com_outline(
    caminho: &Path,
    total_paginas: u32,
    capitulos: &[(&str, u32)],
    nomeado: bool,
) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let page_ids: Vec<lopdf::ObjectId> =
        (0..total_paginas).map(|_| doc.new_object_id()).collect();
    let mut kids: Vec<Object> = Vec::new();
    for page_id in &page_ids {
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 18.into()]),
                Operation::new("Td", vec![72.into(), 720.into()]),
                Operation::new("Tj", vec![Object::string_literal("Pagina")]),
                Operation::new("ET", vec![]),
            ],
        };
        let bytes = content.encode().expect("codificar página do outline");
        let content_id = doc.add_object(Stream::new(dictionary! {}, bytes));
        doc.objects.insert(
            *page_id,
            Object::Dictionary(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                "Resources" => dictionary! {
                    "Font" => dictionary! {
                        "F1" => font_id,
                    },
                },
                "Contents" => content_id,
            }),
        );
        kids.push((*page_id).into());
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => total_paginas as i64,
        }),
    );

    let outlines_id = doc.new_object_id();
    let item_ids: Vec<lopdf::ObjectId> =
        (0..capitulos.len()).map(|_| doc.new_object_id()).collect();
    let mut dests = lopdf::Dictionary::new();

    for (indice, (titulo, pagina_fisica)) in capitulos.iter().enumerate() {
        let page_index = (*pagina_fisica as usize)
            .saturating_sub(1)
            .min(page_ids.len().saturating_sub(1));
        let page_id = page_ids[page_index];
        let destino_array = Object::Array(vec![page_id.into(), Object::Name(b"Fit".to_vec())]);
        let destino = if nomeado {
            let nome = format!("cap{}", indice + 1);
            dests.set(nome.clone(), destino_array.clone());
            if indice % 2 == 0 {
                Object::string_literal(nome)
            } else {
                Object::Name(nome.into_bytes())
            }
        } else {
            destino_array
        };
        let mut item = dictionary! {
            "Title" => Object::string_literal(*titulo),
            "Parent" => outlines_id,
            "Dest" => destino,
        };
        if indice > 0 {
            item.set("Prev", item_ids[indice - 1]);
        }
        if indice + 1 < item_ids.len() {
            item.set("Next", item_ids[indice + 1]);
        }
        doc.objects.insert(item_ids[indice], Object::Dictionary(item));
    }
    doc.objects.insert(
        outlines_id,
        Object::Dictionary(dictionary! {
            "Type" => "Outlines",
            "First" => item_ids[0],
            "Last" => *item_ids.last().expect("outline com capítulos"),
            "Count" => item_ids.len() as i64,
        }),
    );

    let mut catalogo = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
        "Outlines" => outlines_id,
    };
    if nomeado {
        catalogo.set("Dests", dests);
    }
    let catalog_id = doc.add_object(catalogo);
    doc.trailer.set("Root", catalog_id);

    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do PDF com outline");
    }
    doc.save(caminho).expect("salvar PDF com outline");
    fs::read(caminho).expect("ler PDF com outline")
}

fn criar_epub_com_hrefs(
    caminho: &Path,
    capitulos: &[(&str, &str, &str, &str)],
) -> Vec<u8> {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do EPUB de hrefs");
    }
    let arquivo = fs::File::create(caminho).expect("criar EPUB de hrefs");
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
    <rootfile full-path="content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();

    let mut manifest = String::new();
    let mut spine = String::new();
    for (id, href, zip_path, titulo) in capitulos {
        manifest.push_str(&format!(
            r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="{id}"/>"#));
        let xhtml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>{titulo}</title></head>
<body><p>Conteúdo</p></body>
</html>"#
        );
        zip.start_file(*zip_path, opcoes).unwrap();
        zip.write_all(xhtml.as_bytes()).unwrap();
    }
    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Hrefs</dc:title></metadata>
  <manifest>{manifest}</manifest>
  <spine>{spine}</spine>
</package>"#
    );
    zip.start_file("content.opf", opcoes).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    zip.finish().unwrap();
    fs::read(caminho).expect("ler EPUB de hrefs")
}

fn criar_pdf(caminho: &Path, paginas: &[&str]) -> Vec<u8> {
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
        let bytes = content.encode().expect("codificar conteúdo da página");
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

fn criar_epub(caminho: &Path, capitulos: &[(&str, &str)]) -> Vec<u8> {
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

    let mut manifest = String::new();
    let mut spine = String::new();
    for (indice, (id, titulo)) in capitulos.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="{id}" href="{id}.xhtml" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="{id}"/>"#));
        let xhtml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>{titulo}</title></head>
<body><h1>{titulo}</h1><p>Conteúdo {indice}</p></body>
</html>"#
        );
        zip.start_file(format!("OEBPS/{id}.xhtml"), opcoes).unwrap();
        zip.write_all(xhtml.as_bytes()).unwrap();
    }

    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>Livro EPUB Teste</dc:title>
    <dc:creator>Autora Teste</dc:creator>
  </metadata>
  <manifest>{manifest}</manifest>
  <spine>{spine}</spine>
</package>"#
    );
    zip.start_file("OEBPS/content.opf", opcoes).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    zip.finish().unwrap();

    fs::read(caminho).expect("ler EPUB de teste")
}

fn pedido_padrao(arquivo_origem: PathBuf) -> PedidoIngestao {
    PedidoIngestao {
        arquivo_origem,
        slug_existente: None,
        titulo: None,
        objetivo_aprendizado: "Aprender com este livro.".to_string(),
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        offset_pdf: None,
    }
}

#[test]
fn raiz_biblioteca_resolve_na_ordem_e_usa_fallback() {
    let base = TempDir::new().expect("tempdir");
    let cli = base.path().join("cli");
    let env = base.path().join("env");
    let cwd = base.path().join("cwd");
    let cwd_vazio = base.path().join("cwd-vazio");
    let projeto = base.path().join("projeto");
    let exe_dir = projeto.join("target").join("debug");

    fs::create_dir_all(&cli).unwrap();
    fs::create_dir_all(&env).unwrap();
    fs::create_dir_all(cwd.join("livros")).unwrap();
    fs::create_dir_all(&cwd_vazio).unwrap();
    fs::create_dir_all(projeto.join("relatorios")).unwrap();
    fs::create_dir_all(&exe_dir).unwrap();

    let env_str = env.to_str().expect("caminho UTF-8");
    assert_eq!(
        resolver_raiz_biblioteca(Some(&cli), Some(env_str), &cwd, Some(&exe_dir)),
        cli
    );
    assert_eq!(
        resolver_raiz_biblioteca(None, Some(env_str), &cwd, Some(&exe_dir)),
        env
    );
    assert_eq!(
        resolver_raiz_biblioteca(None, None, &cwd, Some(&exe_dir)),
        cwd
    );
    assert_eq!(
        resolver_raiz_biblioteca(None, None, &cwd_vazio, Some(&exe_dir)),
        projeto
    );

    let solto = base.path().join("sem-estrutura");
    let exe_solto = solto.join("target").join("debug");
    fs::create_dir_all(&exe_solto).unwrap();
    assert_eq!(
        resolver_raiz_biblioteca(None, None, &cwd_vazio, Some(&exe_solto)),
        cwd_vazio
    );
}

#[test]
fn descoberta_local_mapeia_livros_com_mapa_ausentes_e_soltos() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();

    escrever(
        &raiz
            .join("relatorios")
            .join("completo")
            .join("objetivo.md"),
        &objetivo_md(
            "Livro Completo",
            "Ana Silva, Bruno Costa",
            "livros/completo.pdf",
            "Entender o livro completo.",
        ),
    );
    escrever(
        &raiz.join("relatorios").join("completo").join("00-mapa.md"),
        &mapa_md(
            "Livro Completo",
            24,
            &[("Fitness functions", "1", "6–8")],
        ),
    );
    escrever(&raiz.join("livros").join("completo.pdf"), "pdf fictício");

    escrever(
        &raiz
            .join("relatorios")
            .join("ausente")
            .join("objetivo.md"),
        &objetivo_md(
            "Livro Ausente",
            "Autora Ausente",
            "livros/ausente.pdf",
            "Testar PDF ausente.",
        ),
    );
    escrever(
        &raiz.join("relatorios").join("ausente").join("00-mapa.md"),
        &mapa_md("Livro Ausente", 5, &[]),
    );

    escrever(&raiz.join("livros").join("manual-solto.pdf"), "pdf solto");
    escrever(&raiz.join("livros").join("guia-solto.epub"), "epub solto");

    let mut estado = EstadoLocal::default();
    estado.progresso_livros.insert("completo".to_string(), 42);

    let livros = descobrir_livros(raiz, &estado);
    assert_eq!(livros.len(), 4);

    let completo = livros
        .iter()
        .find(|l| l.slug == "completo")
        .expect("livro completo");
    assert_eq!(completo.titulo, "Livro Completo");
    assert_eq!(completo.autores, vec!["Ana Silva", "Bruno Costa"]);
    assert_eq!(completo.objetivo, "Entender o livro completo.");
    assert_eq!(completo.formato, FormatoLivro::Pdf);
    assert_eq!(completo.status, StatusLivro::ComMapa);
    assert_eq!(
        completo.arquivo_origem.as_deref(),
        Some(raiz.join("livros").join("completo.pdf").as_path())
    );
    assert!(completo.arquivo_presente);
    assert_eq!(completo.progresso_pct, 42);
    assert_eq!(completo.total_ler_original, 1);
    assert_eq!(completo.total_so_relatorio, 1);
    assert_eq!(completo.total_referencia, 1);
    let mapa = completo.mapa.as_ref().expect("mapa do completo");
    assert_eq!(mapa.offset_pdf, Some(24));
    assert_eq!(mapa.capitulos.len(), 3);
    assert_eq!(mapa.conceitos.len(), 1);

    let ausente = livros
        .iter()
        .find(|l| l.slug == "ausente")
        .expect("livro ausente");
    assert_eq!(ausente.status, StatusLivro::ComMapa);
    assert!(!ausente.arquivo_presente);
    assert_eq!(
        ausente.arquivo_origem.as_deref(),
        Some(raiz.join("livros").join("ausente.pdf").as_path())
    );

    let manual = livros
        .iter()
        .find(|l| l.slug == "manual-solto")
        .expect("pdf solto");
    assert_eq!(manual.status, StatusLivro::SemMapa);
    assert_eq!(manual.formato, FormatoLivro::Pdf);
    assert!(manual.arquivo_presente);
    assert!(manual.mapa.is_none());
    assert_eq!(manual.progresso_pct, 0);
    assert_eq!(manual.total_ler_original, 0);

    let guia = livros
        .iter()
        .find(|l| l.slug == "guia-solto")
        .expect("epub solto");
    assert_eq!(guia.status, StatusLivro::SemMapa);
    assert_eq!(guia.formato, FormatoLivro::Epub);
    assert!(guia.arquivo_presente);
    assert!(guia.mapa.is_none());
}

#[test]
fn descoberta_nao_esconde_solto_quando_relatorio_aponta_arquivo_ausente() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();

    escrever(
        &raiz
            .join("relatorios")
            .join("mesmo-slug")
            .join("objetivo.md"),
        &objetivo_md(
            "Livro com mapa órfão",
            "Autora",
            "livros/outro-caminho.pdf",
            "Testar arquivo declarado ausente.",
        ),
    );
    escrever(
        &raiz
            .join("relatorios")
            .join("mesmo-slug")
            .join("00-mapa.md"),
        &mapa_md("Livro com mapa órfão", 10, &[]),
    );
    escrever(
        &raiz.join("livros").join("mesmo-slug.pdf"),
        "pdf avulso presente",
    );

    let livros = descobrir_livros(raiz, &EstadoLocal::default());
    assert_eq!(livros.len(), 2);

    let orfao = livros
        .iter()
        .find(|l| l.slug == "mesmo-slug" && l.status == StatusLivro::ComMapa)
        .expect("relatório com arquivo declarado ausente");
    assert!(!orfao.arquivo_presente);
    assert_eq!(
        orfao.arquivo_origem.as_deref(),
        Some(raiz.join("livros").join("outro-caminho.pdf").as_path())
    );

    let solto = livros
        .iter()
        .find(|l| l.slug == "mesmo-slug" && l.arquivo_presente)
        .expect("arquivo avulso não pode ser escondido pelo relatório órfão");
    assert_eq!(solto.status, StatusLivro::SemMapa);
    assert_eq!(
        solto.arquivo_origem.as_deref(),
        Some(raiz.join("livros").join("mesmo-slug.pdf").as_path())
    );
}

#[test]
fn descoberta_livro_real_fundamentals() {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let livros = descobrir_livros(&raiz, &EstadoLocal::default());
    let livro = livros
        .iter()
        .find(|l| l.slug == "fundamentals-of-software-architecture")
        .expect("livro real Fundamentals");

    assert_eq!(livro.status, StatusLivro::ComMapa);
    assert_eq!(livro.formato, FormatoLivro::Pdf);
    assert_eq!(livro.titulo, "Fundamentals of Software Architecture (2ª ed.)");
    assert_eq!(
        livro.autores,
        vec!["Mark Richards".to_string(), "Neal Ford".to_string()]
    );
    assert!(livro.objetivo.contains("arquiteto de software"));

    let mapa = livro.mapa.as_ref().expect("mapa real");
    assert_eq!(mapa.offset_pdf, Some(24));
    assert_eq!(mapa.capitulos.len(), 27);

    let esperado = raiz
        .join("livros")
        .join("fundamentals-of-software-architecture-2e.pdf");
    assert_eq!(livro.arquivo_origem.as_deref(), Some(esperado.as_path()));
    assert_eq!(livro.arquivo_presente, esperado.is_file());
    assert!(livro.total_ler_original > 0);
}

#[test]
fn filtros_e_busca_rapida_por_titulo_autor_e_conceito() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();

    for (slug, pct) in [
        ("zero", 0u8),
        ("inicio", 1),
        ("meio", 50),
        ("quase", 99),
        ("fim", 100),
    ] {
        escrever(
            &raiz
                .join("relatorios")
                .join(slug)
                .join("objetivo.md"),
            &objetivo_md(
                &format!("Livro {slug}"),
                "Autora Comum",
                &format!("livros/{slug}.pdf"),
                "Objetivo de teste.",
            ),
        );
        let _ = pct;
    }

    escrever(
        &raiz
            .join("relatorios")
            .join("procura")
            .join("objetivo.md"),
        &objetivo_md(
            "Arquitetura Sustentável",
            "Mark Richards, Neal Ford",
            "livros/procura.pdf",
            "Estudar arquitetura.",
        ),
    );
    escrever(
        &raiz.join("relatorios").join("procura").join("00-mapa.md"),
        &mapa_md(
            "Arquitetura Sustentável",
            24,
            &[
                ("Fitness functions", "1", "86–94"),
                ("Acoplamento", "2", "11–20"),
            ],
        ),
    );

    let mut estado = EstadoLocal::default();
    for (slug, pct) in [
        ("zero", 0u8),
        ("inicio", 1),
        ("meio", 50),
        ("quase", 99),
        ("fim", 100),
    ] {
        estado.progresso_livros.insert(slug.to_string(), pct);
    }

    let livros = descobrir_livros(raiz, &estado);
    assert_eq!(livros.len(), 6);

    let todos = filtrar_livros(&livros, FiltroBiblioteca::Todos);
    assert_eq!(todos.len(), 6);

    let em_leitura: Vec<&str> = filtrar_livros(&livros, FiltroBiblioteca::EmLeitura)
        .into_iter()
        .map(|l| l.slug.as_str())
        .collect();
    assert_eq!(em_leitura.len(), 3);
    assert!(em_leitura.contains(&"inicio"));
    assert!(em_leitura.contains(&"meio"));
    assert!(em_leitura.contains(&"quase"));
    assert!(!em_leitura.contains(&"zero"));
    assert!(!em_leitura.contains(&"fim"));

    let concluidos: Vec<&str> = filtrar_livros(&livros, FiltroBiblioteca::Concluidos)
        .into_iter()
        .map(|l| l.slug.as_str())
        .collect();
    assert_eq!(concluidos, vec!["fim"]);

    let por_titulo = buscar_rapido(&livros, "sustentavel");
    assert!(por_titulo.iter().any(|r| matches!(
        r,
        ResultadoBuscaRapida::Livro { slug, titulo, autores }
            if slug == "procura"
                && titulo == "Arquitetura Sustentável"
                && autores.iter().any(|a| a == "Mark Richards")
    )));

    let por_autor = buscar_rapido(&livros, "RICHARDS");
    assert!(por_autor.iter().any(|r| matches!(
        r,
        ResultadoBuscaRapida::Livro { slug, .. } if slug == "procura"
    )));

    let por_conceito = buscar_rapido(&livros, "fitness");
    let conceito = por_conceito
        .iter()
        .find_map(|r| match r {
            ResultadoBuscaRapida::Conceito {
                slug_livro,
                titulo_livro,
                conceito,
                paginas,
                pagina_pdf,
            } if conceito == "Fitness functions" => {
                Some((slug_livro, titulo_livro, paginas, pagina_pdf))
            }
            _ => None,
        })
        .expect("conceito Fitness functions encontrado");
    assert_eq!(conceito.0, "procura");
    assert_eq!(conceito.1, "Arquitetura Sustentável");
    assert_eq!(conceito.2, "86–94");
    assert_eq!(*conceito.3, Some(110));

    assert!(buscar_rapido(&livros, "   ").is_empty());
}

#[test]
fn ingestao_pdf_gera_arquivos_e_mapas_parseaveis() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let origem = raiz.join("entrada").join("arquitetura-moderna.PDF");
    let bytes_pdf = criar_pdf(&origem, &["Primeira pagina do livro", "Segunda pagina do livro"]);

    let pedido = PedidoIngestao {
        arquivo_origem: origem,
        slug_existente: None,
        titulo: Some("Arquitetura Moderna".to_string()),
        objetivo_aprendizado: "Aprender arquitetura moderna e trade-offs.".to_string(),
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        offset_pdf: Some(14),
    };

    let resultado = ingerir_livro(raiz, &pedido).expect("ingestão de PDF válido");
    assert_eq!(resultado.slug, "arquitetura-moderna");
    assert_eq!(
        resultado.caminho_livro,
        raiz.join("livros").join("arquitetura-moderna.pdf")
    );
    assert!(resultado.caminho_livro.is_file());
    assert_eq!(fs::read(&resultado.caminho_livro).unwrap(), bytes_pdf);

    let caminho_txt = resultado.caminho_txt.as_ref().expect("txt extraído do PDF");
    assert_eq!(
        caminho_txt,
        &raiz.join("livros").join("arquitetura-moderna.txt")
    );
    let txt = fs::read_to_string(caminho_txt).expect("ler txt extraído");
    assert!(txt.contains("Primeira pagina"), "txt: {txt:?}");
    assert!(txt.contains("Segunda pagina"), "txt: {txt:?}");
    assert!(
        txt.contains('\u{0C}'),
        "páginas deveriam ser separadas por form feed"
    );

    let md_objetivo = fs::read_to_string(&resultado.caminho_objetivo).expect("ler objetivo");
    let objetivo = parse_objetivo(&md_objetivo);
    assert_eq!(objetivo.titulo, "Arquitetura Moderna");
    assert_eq!(
        objetivo.arquivo_pdf.as_deref(),
        Some("livros/arquitetura-moderna.pdf")
    );
    assert!(objetivo
        .objetivo_aprendizado
        .contains("Aprender arquitetura moderna"));
    assert!(objetivo
        .tipo
        .as_deref()
        .unwrap_or_default()
        .contains("Arquitetura"));
    assert!(objetivo
        .status
        .as_deref()
        .unwrap_or_default()
        .contains("Rascunho inicial"));

    let md_mapa = fs::read_to_string(&resultado.caminho_mapa).expect("ler mapa");
    assert!(md_mapa.contains("Rascunho inicial"));
    assert!(md_mapa.contains("página impressa + 14"));
    let mapa = parse_mapa(&md_mapa);
    assert_eq!(mapa.titulo, "Mapa do livro — Arquitetura Moderna");
    assert_eq!(mapa.offset_pdf, Some(14));
    assert!(!mapa.capitulos.is_empty());
    assert!(!mapa.tese_central.is_empty());

    let descobertos = descobrir_livros(raiz, &EstadoLocal::default());
    let livro = descobertos
        .iter()
        .find(|l| l.slug == "arquitetura-moderna")
        .expect("livro descoberto após ingestão");
    assert_eq!(livro.status, StatusLivro::ComMapa);
    assert!(livro.arquivo_presente);
}

#[test]
fn ingestao_epub_gera_mapas_com_titulos_do_spine() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let origem = raiz.join("entrada").join("livro-epub.epub");
    let bytes_epub = criar_epub(
        &origem,
        &[
            ("cap1", "Capítulo Um"),
            ("cap2", "Capítulo Dois"),
        ],
    );

    let pedido = PedidoIngestao {
        arquivo_origem: origem,
        slug_existente: None,
        titulo: Some("Livro EPUB".to_string()),
        objetivo_aprendizado: "Estudar capítulos de EPUB.".to_string(),
        perfil: PerfilCompressao::ProdutoNegocios,
        offset_pdf: Some(14),
    };

    let resultado = ingerir_livro(raiz, &pedido).expect("ingestão de EPUB válido");
    assert_eq!(resultado.slug, "livro-epub");
    assert_eq!(
        resultado.caminho_livro,
        raiz.join("livros").join("livro-epub.epub")
    );
    assert!(resultado.caminho_livro.is_file());
    assert_eq!(fs::read(&resultado.caminho_livro).unwrap(), bytes_epub);
    assert!(resultado.caminho_txt.is_none());

    let md_objetivo = fs::read_to_string(&resultado.caminho_objetivo).expect("ler objetivo");
    let objetivo = parse_objetivo(&md_objetivo);
    assert_eq!(objetivo.titulo, "Livro EPUB");
    assert_eq!(
        objetivo.arquivo_pdf.as_deref(),
        Some("livros/livro-epub.epub")
    );
    assert!(objetivo
        .tipo
        .as_deref()
        .unwrap_or_default()
        .contains("Produto"));

    let md_mapa = fs::read_to_string(&resultado.caminho_mapa).expect("ler mapa");
    assert!(md_mapa.contains("Rascunho inicial"));
    assert!(md_mapa.contains("Capítulo Um"));
    assert!(md_mapa.contains("Capítulo Dois"));
    assert!(!md_mapa.contains("página impressa + 14"));
    assert!(md_mapa.to_lowercase().contains("epub"));
    let mapa = parse_mapa(&md_mapa);
    assert_eq!(mapa.offset_pdf, None);
    let titulos: Vec<&str> = mapa
        .capitulos
        .iter()
        .map(|c| c.titulo.as_str())
        .collect();
    assert_eq!(titulos, vec!["Capítulo Um", "Capítulo Dois"]);
}

#[test]
fn ingestao_livro_preexistente_sem_mapa_preserva_original() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let caminho_existente = raiz.join("livros").join("guia-existente.pdf");
    let bytes_originais = criar_pdf(&caminho_existente, &["Conteúdo original do guia"]);

    let pedido = PedidoIngestao {
        arquivo_origem: caminho_existente.clone(),
        slug_existente: Some("guia-existente".to_string()),
        titulo: Some("Guia Existente".to_string()),
        objetivo_aprendizado: "Dominar o guia existente.".to_string(),
        perfil: PerfilCompressao::ProdutoNegocios,
        offset_pdf: None,
    };

    let resultado = ingerir_livro(raiz, &pedido).expect("ingestão sobre livro pré-existente");
    assert_eq!(resultado.slug, "guia-existente");
    assert_eq!(resultado.caminho_livro, caminho_existente);
    assert_eq!(fs::read(&caminho_existente).unwrap(), bytes_originais);

    assert!(resultado.caminho_objetivo.is_file());
    assert!(resultado.caminho_mapa.is_file());
    let objetivo = parse_objetivo(
        &fs::read_to_string(&resultado.caminho_objetivo).expect("ler objetivo"),
    );
    assert_eq!(objetivo.titulo, "Guia Existente");
    assert_eq!(
        objetivo.arquivo_pdf.as_deref(),
        Some("livros/guia-existente.pdf")
    );
    let mapa =
        parse_mapa(&fs::read_to_string(&resultado.caminho_mapa).expect("ler mapa"));
    assert!(!mapa.capitulos.is_empty());
}

#[test]
fn ingestao_valida_e_faz_rollback_em_erro_de_escrita() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();

    let inexistente = pedido_padrao(raiz.join("entrada").join("nao-existe.pdf"));
    assert!(ingerir_livro(raiz, &inexistente).is_err());
    assert!(!raiz.join("livros").join("nao-existe.pdf").exists());

    let txt = raiz.join("entrada").join("nota.txt");
    escrever(&txt, "não é livro");
    let extensao_invalida = pedido_padrao(txt);
    assert!(ingerir_livro(raiz, &extensao_invalida).is_err());
    assert!(!raiz.join("livros").join("nota.pdf").exists());
    assert!(!raiz.join("livros").join("nota.txt").exists());

    let fonte_vazio = raiz.join("entrada").join("vazio.pdf");
    criar_pdf(&fonte_vazio, &["texto qualquer"]);
    let mut objetivo_vazio = pedido_padrao(fonte_vazio);
    objetivo_vazio.objetivo_aprendizado = "   ".to_string();
    assert!(ingerir_livro(raiz, &objetivo_vazio).is_err());
    assert!(!raiz.join("livros").join("vazio.pdf").exists());
    assert!(!raiz.join("relatorios").join("vazio").exists());

    let marcador = raiz
        .join("relatorios")
        .join("duplicado")
        .join("marcador.txt");
    escrever(&marcador, "original");
    let fonte_duplicada = raiz.join("entrada").join("duplicado.pdf");
    criar_pdf(&fonte_duplicada, &["texto duplicado"]);
    let duplicado = pedido_padrao(fonte_duplicada);
    assert!(ingerir_livro(raiz, &duplicado).is_err());
    assert_eq!(fs::read_to_string(&marcador).unwrap(), "original");
    assert!(!raiz.join("livros").join("duplicado.pdf").exists());

    let dir_rollback = TempDir::new().expect("tempdir rollback");
    let raiz_rollback = dir_rollback.path();
    escrever(&raiz_rollback.join("relatorios"), "bloqueio como arquivo");
    let fonte_rollback = raiz_rollback.join("entrada").join("rollback.pdf");
    criar_pdf(&fonte_rollback, &["texto que não deve ficar"]);
    let pedido_rollback = pedido_padrao(fonte_rollback);
    assert!(ingerir_livro(raiz_rollback, &pedido_rollback).is_err());

    assert!(!raiz_rollback.join("livros").join("rollback.pdf").exists());
    assert!(!raiz_rollback.join("livros").join("rollback.txt").exists());
    let livros_rollback = raiz_rollback.join("livros");
    if livros_rollback.exists() {
        let restantes: Vec<PathBuf> = fs::read_dir(&livros_rollback)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        assert!(
            restantes.is_empty(),
            "rollback deixou arquivos parciais: {restantes:?}"
        );
    }
    assert!(raiz_rollback.join("relatorios").is_file());
    assert_eq!(
        fs::read_to_string(raiz_rollback.join("relatorios")).unwrap(),
        "bloqueio como arquivo"
    );
}

#[test]
fn slug_normaliza_para_minusculas_com_hifens() {
    assert_eq!(gerar_slug("Meu Livro Incrível (2ª ed.)"), "meu-livro-incrivel-2e");
    assert_eq!(gerar_slug("  Ação & Reação!  "), "acao-reacao");
    assert_eq!(gerar_slug("guidelines"), "guidelines");
}

#[test]
fn estado_persiste_leitura_respostas_e_gabarito() {
    let dir = TempDir::new().expect("tempdir");
    let vazio = carregar_estado(dir.path());
    assert_eq!(vazio, EstadoLocal::default());

    let mut estado = EstadoLocal::default();
    estado.ultima_leitura = Some(UltimaLeitura {
        livro_slug: "livro-a".to_string(),
        capitulo_id: "02".to_string(),
        capitulo_titulo: "Cap. 2 — Teste".to_string(),
        pagina_pdf: 44,
    });
    estado.progresso_livros.insert("livro-a".to_string(), 64);
    registrar_resposta(&mut estado, "livro-a", "02", "Pergunta A?", "Resposta A")
        .expect("registrar resposta A");
    registrar_resposta(&mut estado, "livro-a", "02", "Pergunta B?", "Resposta B")
        .expect("registrar resposta B");
    salvar_estado(dir.path(), &estado).expect("salvar estado");

    let arquivo_estado = dir.path().join(".leitura-estado.json");
    assert!(arquivo_estado.is_file());
    let arquivos: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(arquivos, vec![".leitura-estado.json".to_string()]);

    let carregado = carregar_estado(dir.path());
    assert_eq!(carregado, estado);
    let ultima = carregado
        .ultima_leitura
        .as_ref()
        .expect("última leitura persistida");
    assert_eq!(ultima.livro_slug, "livro-a");
    assert_eq!(ultima.pagina_pdf, 44);
    assert_eq!(carregado.progresso_livros.get("livro-a"), Some(&64));

    for (pergunta, esperado) in [
        ("Pergunta B?", "Resposta B"),
        ("Pergunta A?", "Resposta A"),
    ] {
        let chave = format!("livro-a::02::{}", hash_enunciado(pergunta));
        let salva = carregado
            .respostas
            .get(&chave)
            .unwrap_or_else(|| panic!("resposta para {pergunta} não encontrada"));
        assert_eq!(salva.texto_usuario, esperado);
        assert!(salva.verificada);
        assert!(!salva.gabarito_revelado);
    }

    let mut atual = carregado;
    let antes = atual.clone();
    let erro = registrar_resposta(&mut atual, "livro-a", "02", "Pergunta A?", "   ")
        .expect_err("resposta vazia deve ser rejeitada");
    assert!(!erro.is_empty());
    assert_eq!(atual, antes, "resposta inválida não pode alterar o estado");

    revelar_gabarito(&mut atual, "livro-a", "02", "Pergunta A?");
    let chave_a = format!("livro-a::02::{}", hash_enunciado("Pergunta A?"));
    let resp_a = &atual.respostas[&chave_a];
    assert!(resp_a.gabarito_revelado);
    assert!(resp_a.verificada);
    assert_eq!(resp_a.texto_usuario, "Resposta A");

    revelar_gabarito(&mut atual, "livro-a", "02", "Pergunta Nova?");
    let chave_nova = format!("livro-a::02::{}", hash_enunciado("Pergunta Nova?"));
    let resp_nova = &atual.respostas[&chave_nova];
    assert!(resp_nova.gabarito_revelado);
    assert!(!resp_nova.verificada);
    assert!(resp_nova.texto_usuario.is_empty());

    salvar_estado(dir.path(), &atual).expect("salvar estado atualizado");
    let recarregado = carregar_estado(dir.path());
    assert!(recarregado.respostas[&chave_a].gabarito_revelado);
    assert!(recarregado.respostas[&chave_a].verificada);
    assert!(recarregado.respostas[&chave_nova].gabarito_revelado);
    assert!(!recarregado.respostas[&chave_nova].verificada);

    fs::write(&arquivo_estado, "{ isso não é json").unwrap();
    assert_eq!(carregar_estado(dir.path()), EstadoLocal::default());
}

#[test]
fn slug_existente_rejeita_traversal_e_caracteres_invalidos() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let fonte = raiz.join("entrada").join("origem.pdf");
    criar_pdf(&fonte, &["texto"]);

    for invalido in [
        "../escapar",
        "pasta/slug",
        "pasta\\slug",
        "",
        "Com Maiúscula",
        "slug..duplo",
        "slug.com.ponto",
    ] {
        let pedido = PedidoIngestao {
            arquivo_origem: fonte.clone(),
            slug_existente: Some(invalido.to_string()),
            titulo: Some("Inválido".to_string()),
            objetivo_aprendizado: "Objetivo válido.".to_string(),
            perfil: PerfilCompressao::ArquiteturaEngenharia,
            offset_pdf: None,
        };
        assert!(
            ingerir_livro(raiz, &pedido).is_err(),
            "slug_existente {invalido:?} deveria ser rejeitado"
        );
    }

    let pedido_valido = PedidoIngestao {
        arquivo_origem: fonte,
        slug_existente: Some("livro_v2-final".to_string()),
        titulo: Some("Válido".to_string()),
        objetivo_aprendizado: "Objetivo válido.".to_string(),
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        offset_pdf: None,
    };
    let resultado = ingerir_livro(raiz, &pedido_valido).expect("slug permitido");
    assert_eq!(resultado.slug, "livro_v2-final");
    assert!(raiz
        .join("relatorios")
        .join("livro_v2-final")
        .join("objetivo.md")
        .is_file());
}

#[test]
fn ingestao_rejeita_colisao_com_arquivo_externo_sem_sobrescrever() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let existente = raiz.join("livros").join("colisao.pdf");
    let bytes_existentes = criar_pdf(&existente, &["Original existente"]);
    let externo = raiz.join("entrada").join("externo.pdf");
    let bytes_externos = criar_pdf(&externo, &["Outro arquivo externo"]);
    assert_ne!(bytes_existentes, bytes_externos);

    let pedido = PedidoIngestao {
        arquivo_origem: externo,
        slug_existente: Some("colisao".to_string()),
        titulo: Some("Colisão".to_string()),
        objetivo_aprendizado: "Testar colisão.".to_string(),
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        offset_pdf: None,
    };

    assert!(
        ingerir_livro(raiz, &pedido).is_err(),
        "arquivo externo não pode sobrescrever livro existente"
    );
    assert_eq!(fs::read(&existente).unwrap(), bytes_existentes);
    assert!(!raiz.join("relatorios").join("colisao").exists());
}

#[test]
fn rollback_pdf_somente_leitura_nao_deixa_arquivos_parciais() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let fonte = raiz.join("entrada").join("rollback-ro.pdf");
    criar_pdf(&fonte, &["texto"]);
    let mut permissoes = fs::metadata(&fonte).unwrap().permissions();
    permissoes.set_readonly(true);
    fs::set_permissions(&fonte, permissoes).unwrap();

    escrever(&raiz.join("relatorios"), "bloqueio como arquivo");
    let pedido = pedido_padrao(fonte.clone());
    assert!(ingerir_livro(raiz, &pedido).is_err());
    assert!(!raiz.join("livros").join("rollback-ro.pdf").exists());
    assert!(!raiz.join("livros").join("rollback-ro.txt").exists());
    if raiz.join("livros").exists() {
        let restantes: Vec<PathBuf> = fs::read_dir(raiz.join("livros"))
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        assert!(
            restantes.is_empty(),
            "rollback deixou arquivos parciais: {restantes:?}"
        );
    }

    let mut permissoes = fs::metadata(&fonte).unwrap().permissions();
    permissoes.set_readonly(false);
    let _ = fs::set_permissions(&fonte, permissoes);
}

#[test]
fn outline_pdf_com_offset_converte_pagina_impressa() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let origem = raiz.join("entrada").join("outline.pdf");
    criar_pdf_com_outline(
        &origem,
        16,
        &[("Capítulo Um", 15), ("Capítulo Dois", 16)],
        false,
    );

    let pedido = PedidoIngestao {
        arquivo_origem: origem,
        slug_existente: None,
        titulo: Some("Livro Outline".to_string()),
        objetivo_aprendizado: "Testar outline com offset.".to_string(),
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        offset_pdf: Some(14),
    };

    let resultado = ingerir_livro(raiz, &pedido).expect("ingestão com outline");
    let md = fs::read_to_string(&resultado.caminho_mapa).expect("ler mapa");
    assert!(md.contains("página impressa + 14"));
    let mapa = parse_mapa(&md);
    assert_eq!(mapa.offset_pdf, Some(14));
    assert_eq!(mapa.capitulos.len(), 2);
    assert_eq!(mapa.capitulos[0].titulo, "Capítulo Um");
    assert_eq!(
        (mapa.capitulos[0].paginas_inicio, mapa.capitulos[0].paginas_fim),
        (1, 1)
    );
    assert_eq!(mapa.capitulos[1].titulo, "Capítulo Dois");
    assert_eq!(
        (mapa.capitulos[1].paginas_inicio, mapa.capitulos[1].paginas_fim),
        (2, 2)
    );
}

#[test]
fn outline_pdf_resolve_destinos_nomeados() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let origem = raiz.join("entrada").join("outline-nomeado.pdf");
    criar_pdf_com_outline(
        &origem,
        16,
        &[("Capítulo Um", 15), ("Capítulo Dois", 16)],
        true,
    );

    let pedido = PedidoIngestao {
        arquivo_origem: origem,
        slug_existente: None,
        titulo: Some("Livro Outline Nomeado".to_string()),
        objetivo_aprendizado: "Testar destinos nomeados.".to_string(),
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        offset_pdf: Some(14),
    };

    let resultado = ingerir_livro(raiz, &pedido).expect("ingestão com destinos nomeados");
    let mapa = parse_mapa(&fs::read_to_string(&resultado.caminho_mapa).expect("ler mapa"));
    assert_eq!(mapa.capitulos.len(), 2);
    assert_eq!(mapa.capitulos[0].titulo, "Capítulo Um");
    assert_eq!(mapa.capitulos[0].paginas_inicio, 1);
    assert_eq!(mapa.capitulos[1].titulo, "Capítulo Dois");
    assert_eq!(mapa.capitulos[1].paginas_inicio, 2);
}

#[test]
fn epub_decodifica_hrefs_percentuais_e_ignora_escape() {
    let dir = TempDir::new().expect("tempdir");
    let raiz = dir.path();
    let origem = raiz.join("entrada").join("hrefs.epub");
    criar_epub_com_hrefs(
        &origem,
        &[
            (
                "cap1",
                "cap%201.xhtml",
                "cap 1.xhtml",
                "Capítulo Um",
            ),
            (
                "cap2",
                "cap%202.xhtml",
                "cap%202.xhtml",
                "Capítulo Dois",
            ),
            ("cap3", "../fora.xhtml", "fora.xhtml", "Fora"),
        ],
    );

    let pedido = PedidoIngestao {
        arquivo_origem: origem,
        slug_existente: None,
        titulo: Some("Livro Hrefs".to_string()),
        objetivo_aprendizado: "Testar hrefs do EPUB.".to_string(),
        perfil: PerfilCompressao::ProdutoNegocios,
        offset_pdf: None,
    };

    let resultado = ingerir_livro(raiz, &pedido).expect("ingestão de EPUB com hrefs");
    let md = fs::read_to_string(&resultado.caminho_mapa).expect("ler mapa");
    assert!(md.contains("Capítulo Um"));
    assert!(md.contains("Capítulo Dois"));
    assert!(!md.contains("Fora"));
    let titulos: Vec<String> = parse_mapa(&md)
        .capitulos
        .into_iter()
        .map(|capitulo| capitulo.titulo)
        .collect();
    assert_eq!(titulos, vec!["Capítulo Um", "Capítulo Dois"]);
}

#[test]
fn estado_persiste_progresso_capitulos() {
    let dir = TempDir::new().expect("tempdir");
    let mut estado = EstadoLocal::default();
    let mut livro_a = BTreeMap::new();
    livro_a.insert("01-intro".to_string(), 100u8);
    livro_a.insert("02-arquitetura".to_string(), 40u8);
    estado
        .progresso_capitulos
        .insert("livro-a".to_string(), livro_a);
    estado
        .progresso_capitulos
        .insert("livro-b".to_string(), BTreeMap::new());

    salvar_estado(dir.path(), &estado).expect("salvar progresso por capítulo");
    let carregado = carregar_estado(dir.path());
    assert_eq!(carregado, estado);
    assert_eq!(
        carregado
            .progresso_capitulos
            .get("livro-a")
            .and_then(|mapa| mapa.get("01-intro")),
        Some(&100)
    );
    assert_eq!(
        carregado
            .progresso_capitulos
            .get("livro-a")
            .and_then(|mapa| mapa.get("02-arquitetura")),
        Some(&40)
    );
    assert!(carregado
        .progresso_capitulos
        .get("livro-b")
        .map(|mapa| mapa.is_empty())
        .unwrap_or(false));
}
