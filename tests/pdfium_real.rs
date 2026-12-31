use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Barrier};
use std::time::Duration;

use leitura_just_in_time::app::AppLeitor;
use leitura_just_in_time::pdf::pdfium::NOME_BIBLIOTECA_PDFIUM;
use leitura_just_in_time::pdf::{abrir_pdf_com_candidatos, MotorPdf};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use tempfile::TempDir;

fn biblioteca_pdfium() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("pdfium")
        .join(NOME_BIBLIOTECA_PDFIUM)
}

fn biblioteca_pdfium_existe() -> bool {
    biblioteca_pdfium().is_file()
}

fn panic_para_texto(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(texto) = payload.downcast_ref::<&str>() {
        (*texto).to_string()
    } else if let Some(texto) = payload.downcast_ref::<String>() {
        texto.clone()
    } else {
        "panic sem mensagem".to_string()
    }
}

fn rodar_teste<F>(nome: &str, corpo: F)
where
    F: FnOnce() + Send + 'static,
{
    if !biblioteca_pdfium_existe() {
        println!("PDFium ausente: teste pulado");
        return;
    }
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(corpo));
        let mensagem = match resultado {
            Ok(()) => None,
            Err(payload) => Some(panic_para_texto(payload)),
        };
        let _ = tx.send(mensagem);
    });
    match rx.recv_timeout(Duration::from_secs(20)) {
        Ok(None) => {}
        Ok(Some(mensagem)) => panic!("{nome}: {mensagem}"),
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("{nome}: travou por mais de 20 s"),
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("{nome}: terminou sem resultado"),
    }
}

fn criar_pdf(caminho: &Path, largura: i64, altura: i64, paginas: u32, prefixo: &str) {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).expect("criar pasta do PDF de teste");
    }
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
                Operation::new("Td", vec![72.into(), (altura - 72).into()]),
                Operation::new(
                    "Tj",
                    vec![Object::string_literal(format!("{prefixo} pagina {numero}"))],
                ),
                Operation::new("ET", vec![]),
            ],
        };
        let bytes = content.encode().expect("codificar página do PDF de teste");
        let content_id = doc.add_object(Stream::new(dictionary! {}, bytes));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), largura.into(), altura.into()],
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
    doc.save(caminho).expect("salvar PDF de teste");
}

fn texto_da_pagina(motor: &dyn MotorPdf, pagina: usize) -> String {
    let render = motor
        .renderizar_pagina(pagina, 1.0, None)
        .expect("renderizar página do PDF de teste");
    render.texto_pagina.unwrap_or_default()
}

#[test]
fn dois_documentos_abertos_ao_mesmo_tempo_renderizam_alternadamente() {
    rodar_teste("dois_documentos", || {
        let dir = TempDir::new().unwrap();
        let pdf_a = dir.path().join("alfa.pdf");
        let pdf_b = dir.path().join("beta.pdf");
        criar_pdf(&pdf_a, 612, 792, 2, "Alfa");
        criar_pdf(&pdf_b, 400, 600, 3, "Beta");
        let dll = biblioteca_pdfium();

        let motor_a = abrir_pdf_com_candidatos(&pdf_a, None, std::slice::from_ref(&dll))
            .expect("abrir PDF Alfa com PDFium");
        let motor_b = abrir_pdf_com_candidatos(&pdf_b, None, std::slice::from_ref(&dll))
            .expect("abrir PDF Beta com PDFium");

        assert!(!motor_a.modo_fallback(), "Alfa deveria abrir com PDFium");
        assert!(!motor_b.modo_fallback(), "Beta deveria abrir com PDFium");
        assert_eq!(motor_a.total_paginas(), 2);
        assert_eq!(motor_b.total_paginas(), 3);

        for rodada in 0..2 {
            let a1 = motor_a.renderizar_pagina(1, 1.0, None).unwrap();
            let b1 = motor_b.renderizar_pagina(1, 1.0, None).unwrap();
            assert_eq!(
                (a1.largura, a1.altura),
                (612, 792),
                "rodada {rodada}: Alfa deveria ter as dimensões da página"
            );
            assert_eq!(
                (b1.largura, b1.altura),
                (400, 600),
                "rodada {rodada}: Beta deveria ter as dimensões da página"
            );
            assert!(a1
                .texto_pagina
                .as_deref()
                .unwrap_or_default()
                .contains("Alfa"));
            assert!(b1
                .texto_pagina
                .as_deref()
                .unwrap_or_default()
                .contains("Beta"));

            let a2 = motor_a.renderizar_pagina(2, 1.0, None).unwrap();
            let b2 = motor_b.renderizar_pagina(2, 1.0, None).unwrap();
            assert_eq!((a2.largura, a2.altura), (612, 792));
            assert_eq!((b2.largura, b2.altura), (400, 600));
            assert!(a2
                .texto_pagina
                .as_deref()
                .unwrap_or_default()
                .contains("Alfa"));
            assert!(a2
                .texto_pagina
                .as_deref()
                .unwrap_or_default()
                .contains("pagina 2"));
            assert!(b2
                .texto_pagina
                .as_deref()
                .unwrap_or_default()
                .contains("Beta"));
            assert!(b2
                .texto_pagina
                .as_deref()
                .unwrap_or_default()
                .contains("pagina 2"));
        }
    });
}

#[test]
fn fechar_o_primeiro_nao_afeta_o_segundo_e_abrir_de_novo_funciona() {
    rodar_teste("fechar_primeiro", || {
        let dir = TempDir::new().unwrap();
        let pdf_a = dir.path().join("alfa.pdf");
        let pdf_b = dir.path().join("beta.pdf");
        criar_pdf(&pdf_a, 612, 792, 2, "Alfa");
        criar_pdf(&pdf_b, 400, 600, 3, "Beta");
        let dll = biblioteca_pdfium();

        let motor_a = abrir_pdf_com_candidatos(&pdf_a, None, std::slice::from_ref(&dll))
            .expect("abrir PDF Alfa com PDFium");
        let motor_b = abrir_pdf_com_candidatos(&pdf_b, None, std::slice::from_ref(&dll))
            .expect("abrir PDF Beta com PDFium");
        assert!(!motor_b.modo_fallback());
        assert_eq!(motor_b.total_paginas(), 3);
        let antes = motor_b.renderizar_pagina(1, 1.0, None).unwrap();
        assert_eq!((antes.largura, antes.altura), (400, 600));

        drop(motor_a);

        let depois = motor_b
            .renderizar_pagina(2, 1.0, None)
            .expect("Beta deveria continuar renderizando depois de fechar Alfa");
        assert_eq!((depois.largura, depois.altura), (400, 600));
        assert!(depois
            .texto_pagina
            .as_deref()
            .unwrap_or_default()
            .contains("Beta"));
        assert!(depois
            .texto_pagina
            .as_deref()
            .unwrap_or_default()
            .contains("pagina 2"));
        assert_eq!(motor_b.total_paginas(), 3);

        let motor_a2 = abrir_pdf_com_candidatos(&pdf_a, None, std::slice::from_ref(&dll))
            .expect("reabrir PDF Alfa com PDFium");
        assert!(!motor_a2.modo_fallback());
        assert_eq!(motor_a2.total_paginas(), 2);
        let reaberta = motor_a2.renderizar_pagina(2, 1.0, None).unwrap();
        assert_eq!((reaberta.largura, reaberta.altura), (612, 792));
        assert!(reaberta
            .texto_pagina
            .as_deref()
            .unwrap_or_default()
            .contains("Alfa"));
        assert!(reaberta
            .texto_pagina
            .as_deref()
            .unwrap_or_default()
            .contains("pagina 2"));
    });
}

#[test]
fn aberturas_simultaneas_em_quatro_threads_terminam() {
    rodar_teste("quatro_threads", || {
        let dir = TempDir::new().unwrap();
        let dll = biblioteca_pdfium();
        let barreira = Arc::new(Barrier::new(4));
        let mut handles = Vec::new();
        for indice in 0..4 {
            let pdf = dir.path().join(format!("livro-{indice}.pdf"));
            criar_pdf(
                &pdf,
                420 + indice as i64 * 10,
                600,
                2,
                &format!("Livro{indice}"),
            );
            let dll = dll.clone();
            let barreira = Arc::clone(&barreira);
            handles.push(std::thread::spawn(move || {
                barreira.wait();
                let motor = abrir_pdf_com_candidatos(&pdf, None, &[dll])
                    .expect("abrir PDF em thread simultânea");
                assert!(
                    !motor.modo_fallback(),
                    "thread {indice} deveria usar PDFium"
                );
                let texto = texto_da_pagina(motor.as_ref(), 1);
                assert!(
                    texto.contains(&format!("Livro{indice}")),
                    "thread {indice}: texto inesperado: {texto:?}"
                );
                assert_eq!(motor.total_paginas(), 2);
            }));
        }
        for (indice, handle) in handles.into_iter().enumerate() {
            handle
                .join()
                .unwrap_or_else(|_| panic!("thread {indice} falhou"));
        }
    });
}

#[test]
fn candidatos_inexistentes_devolvem_fallback_depois_de_carregar_biblioteca() {
    rodar_teste("candidatos_inexistentes", || {
        let dir = TempDir::new().unwrap();
        let pdf = dir.path().join("livro.pdf");
        criar_pdf(&pdf, 612, 792, 2, "Candidato");
        let dll = biblioteca_pdfium();

        let motor = abrir_pdf_com_candidatos(&pdf, None, std::slice::from_ref(&dll))
            .expect("abrir PDF com biblioteca real");
        assert!(!motor.modo_fallback(), "primeiro PDF deveria usar PDFium");

        let inexistente = dir.path().join("sem-pdfium").join(NOME_BIBLIOTECA_PDFIUM);
        let fallback = abrir_pdf_com_candidatos(&pdf, None, &[inexistente])
            .expect("candidato inexistente deveria cair no fallback");
        assert!(
            fallback.modo_fallback(),
            "candidato inexistente deveria usar fallback mesmo com biblioteca carregada"
        );
        assert_eq!(fallback.total_paginas(), 2);

        let falsa = dir.path().join(NOME_BIBLIOTECA_PDFIUM);
        fs::write(&falsa, b"nao e uma biblioteca").unwrap();
        let com_falsa = abrir_pdf_com_candidatos(&pdf, None, &[falsa])
            .expect("biblioteca inválida deveria cair no fallback");
        assert!(
            com_falsa.modo_fallback(),
            "biblioteca de outro caminho não pode ser trocada pela já carregada"
        );

        let vazio = abrir_pdf_com_candidatos(&pdf, None, &[])
            .expect("candidatos vazios deveriam cair no fallback");
        assert!(
            vazio.modo_fallback(),
            "candidatos vazios deveriam usar fallback"
        );
        assert_eq!(vazio.total_paginas(), 2);

        let render = fallback.renderizar_pagina(1, 1.0, None).unwrap();
        assert!(render.modo_fallback);
    });
}

#[test]
fn pdf_invalido_nao_derruba_worker_e_pdf_valido_abre_depois() {
    rodar_teste("pdf_invalido", || {
        let dir = TempDir::new().unwrap();
        let invalido = dir.path().join("invalido.pdf");
        fs::write(&invalido, b"isto nao e um PDF valido").unwrap();
        let dll = biblioteca_pdfium();

        if let Ok(motor) = abrir_pdf_com_candidatos(&invalido, None, std::slice::from_ref(&dll)) {
            assert!(
                motor.modo_fallback(),
                "PDF inválido só pode abrir em fallback"
            )
        }

        let valido = dir.path().join("valido.pdf");
        criar_pdf(&valido, 612, 792, 2, "DepoisDoErro");
        let motor = abrir_pdf_com_candidatos(&valido, None, std::slice::from_ref(&dll))
            .expect("PDF válido deveria abrir após PDF inválido");
        assert!(
            !motor.modo_fallback(),
            "PDF válido deveria abrir com PDFium após erro"
        );
        assert_eq!(motor.total_paginas(), 2);
        let render = motor.renderizar_pagina(1, 1.0, None).unwrap();
        assert_eq!((render.largura, render.altura), (612, 792));
        assert!(render
            .texto_pagina
            .as_deref()
            .unwrap_or_default()
            .contains("DepoisDoErro"));
    });
}

const MAPA_MD: &str = r#"# Mapa do livro — Livro Teste

A página do PDF é a página impressa + 14.

## 1. Tese central

Aprender integração ponta a ponta.

## 3. Classificação dos capítulos

| Cap. | Título | Páginas | Classe | Arquivo |
|---|---|---|---|---|
| 1 | Base | 1–10 | 🔴 | 01-base.md |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Conceito Base | 1 | 6 |
"#;

const RELATORIO_BASE_MD: &str = r#"# Capítulo 1 — Base

## Ideia central

Arquitetura é sobre trade-offs entre características (p. 6).

## Perguntas de fixação

1. O que é trade-off arquitetural? (p. 6)
   - resposta: trade-offs escolhem qual característica priorizar
"#;

fn criar_raiz_com_dois_livros() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    for (slug, titulo) in [("alfa", "Livro Alfa"), ("beta", "Livro Beta")] {
        criar_pdf(
            &raiz.join("livros").join(format!("{slug}.pdf")),
            612,
            792,
            80,
            &titulo.replace(' ', ""),
        );
        let pasta = raiz.join("relatorios").join(slug);
        fs::create_dir_all(&pasta).expect("criar pasta de relatório");
        let objetivo = format!(
            "# {titulo}\n\n- **Autores:** Autora Teste\n- **Editora / ano:** Editora Teste, 2024\n- **Arquivo:** `livros/{slug}.pdf`\n- **Tipo:** Arquitetura\n- **Status:** teste\n\n## Objetivo de aprendizado\n\nAprender o livro {slug}\n"
        );
        fs::write(pasta.join("objetivo.md"), objetivo).expect("escrever objetivo");
        fs::write(pasta.join("00-mapa.md"), MAPA_MD).expect("escrever mapa");
        fs::write(pasta.join("01-base.md"), RELATORIO_BASE_MD).expect("escrever relatório");
    }
    dir
}

#[test]
fn app_leitor_alterna_dois_livros_estudio_e_fixacao_sem_fallback() {
    rodar_teste("app_leitor", || {
        let dir = criar_raiz_com_dois_livros();
        let mut app = AppLeitor::nova(dir.path());

        assert!(app.abrir_estudio("alfa", Some(1), Some(15)));
        let estudio_a = app.estudio.as_ref().expect("estúdio de Alfa");
        assert!(
            estudio_a.erro_pdf.is_none(),
            "erro ao abrir Alfa: {:?}",
            estudio_a.erro_pdf
        );
        assert!(
            !estudio_a.modo_fallback,
            "estúdio de Alfa deveria usar PDFium"
        );

        assert!(app.abrir_estudio("beta", Some(1), Some(15)));
        let estudio_b = app.estudio.as_ref().expect("estúdio de Beta");
        assert!(
            estudio_b.erro_pdf.is_none(),
            "erro ao abrir Beta: {:?}",
            estudio_b.erro_pdf
        );
        assert!(
            !estudio_b.modo_fallback,
            "estúdio de Beta deveria usar PDFium"
        );

        assert!(app.abrir_fixacao("beta", Some(1), None));
        let fixacao_b = app.fixacao.as_ref().expect("fixação de Beta");
        let motor_fixacao = fixacao_b
            .motor_pdf
            .as_ref()
            .expect("motor PDF da fixação de Beta");
        assert!(
            !motor_fixacao.modo_fallback(),
            "fixação de Beta deveria usar PDFium"
        );

        assert!(app.abrir_estudio("alfa", Some(1), Some(15)));
        let estudio_a = app.estudio.as_ref().expect("estúdio de Alfa reaberto");
        assert!(
            estudio_a.erro_pdf.is_none(),
            "erro ao reabrir Alfa: {:?}",
            estudio_a.erro_pdf
        );
        assert!(
            !estudio_a.modo_fallback,
            "estúdio de Alfa reaberto deveria terminar sem fallback"
        );
    });
}
