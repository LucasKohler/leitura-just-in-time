use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use leitura_just_in_time::captura;
use leitura_just_in_time::ui::telas::{
    TelaBiblioteca, TelaEnviar, TelaEstudio, TelaFixacao, TelaMapa,
};

fn validar_captura_1440x900(caminho: &Path) {
    let bytes = fs::read(caminho).expect("PNG de captura deveria existir");
    assert!(
        bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]),
        "arquivo deveria ter assinatura PNG: {}",
        caminho.display()
    );
    assert!(
        bytes.len() > 20_000,
        "PNG deveria ter conteúdo real: {} bytes",
        bytes.len()
    );
    let imagem = image::open(caminho)
        .expect("PNG de captura deveria abrir")
        .to_rgba8();
    assert_eq!(
        imagem.dimensions(),
        (1440, 900),
        "captura deveria ter exatamente 1440x900: {}",
        caminho.display()
    );
    let mut cores = HashSet::new();
    let mut pixels_nao_vazios = 0usize;
    for pixel in imagem.pixels() {
        let [r, g, b, a] = pixel.0;
        assert_eq!(a, 255, "captura deveria ser RGBA opaca: {}", caminho.display());
        if [r, g, b, a] != [0, 0, 0, 0] {
            pixels_nao_vazios += 1;
        }
        cores.insert([r, g, b, a]);
    }
    assert!(
        pixels_nao_vazios > 100_000,
        "captura não deveria ter pixels vazios: {}",
        caminho.display()
    );
    assert!(
        cores.len() > 20,
        "captura deveria ter conteúdo renderizado real (cores distintas: {})",
        cores.len()
    );
}

#[test]
fn capturas_das_cinco_telas_1440x900_sao_geradas_e_validas() {
    let dir = PathBuf::from(".capturas");
    fs::create_dir_all(&dir).expect("criar pasta de capturas");

    let mut biblioteca = TelaBiblioteca::da_fixture();
    let caminho = dir.join("01-biblioteca.png");
    let _ = fs::remove_file(&caminho);
    captura::capturar_1440x900(&caminho, |ctx| biblioteca.mostrar(ctx))
        .expect("captura 01-biblioteca");
    validar_captura_1440x900(&caminho);

    let mut mapa = TelaMapa::da_fixture();
    let caminho = dir.join("02-mapa-livro.png");
    let _ = fs::remove_file(&caminho);
    captura::capturar_1440x900(&caminho, |ctx| mapa.mostrar(ctx))
        .expect("captura 02-mapa-livro");
    validar_captura_1440x900(&caminho);

    let mut estudio = TelaEstudio::da_fixture();
    let caminho = dir.join("03-estudio-pdf.png");
    let _ = fs::remove_file(&caminho);
    captura::capturar_1440x900(&caminho, |ctx| estudio.mostrar(ctx))
        .expect("captura 03-estudio-pdf");
    validar_captura_1440x900(&caminho);

    let mut fixacao = TelaFixacao::da_fixture();
    let caminho = dir.join("04-fixacao-pdf.png");
    let _ = fs::remove_file(&caminho);
    captura::capturar_1440x900(&caminho, |ctx| fixacao.mostrar(ctx))
        .expect("captura 04-fixacao-pdf");
    validar_captura_1440x900(&caminho);

    let mut enviar = TelaEnviar::da_fixture();
    let caminho = dir.join("05-enviar-livro.png");
    let _ = fs::remove_file(&caminho);
    captura::capturar_1440x900(&caminho, |ctx| enviar.mostrar(ctx))
        .expect("captura 05-enviar-livro");
    validar_captura_1440x900(&caminho);
}

#[test]
fn fumaca_captura_1440x900_gera_png_valido() {
    let caminho = PathBuf::from(".capturas").join("fumaca.png");

    let fundo = egui::Color32::from_rgb(0xF4, 0xF1, 0xEA);
    let papel = egui::Color32::from_rgb(0xFA, 0xF8, 0xF5);
    let acento = egui::Color32::from_rgb(0xB8, 0x4A, 0x27);
    let tinta = egui::Color32::from_rgb(0x1C, 0x19, 0x17);
    let divisoria = egui::Color32::from_rgb(0xE2, 0xDD, 0xD3);

    captura::capturar_1440x900(&caminho, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let tela = ctx.screen_rect();
        painter.rect_filled(tela, 0.0, fundo);
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(232.0, 0.0), egui::vec2(1208.0, 900.0)),
            0.0,
            papel,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(231.0, 0.0), egui::vec2(1.0, 900.0)),
            0.0,
            divisoria,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(1090.0, 56.0), egui::vec2(160.0, 36.0)),
            0.0,
            acento,
        );
        painter.text(
            egui::pos2(280.0, 64.0),
            egui::Align2::LEFT_TOP,
            "Mapa do livro",
            egui::FontId::proportional(28.0),
            tinta,
        );
        painter.text(
            egui::pos2(1114.0, 66.0),
            egui::Align2::LEFT_TOP,
            "Abrir leitor",
            egui::FontId::proportional(14.0),
            egui::Color32::WHITE,
        );
    })
    .expect("captura de fumaça deveria salvar o PNG");

    let imagem = image::open(&caminho)
        .expect("PNG de fumaça deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let mut pixels_fundo = 0usize;
    let mut pixels_acento = 0usize;
    let mut pixels_nao_vazios = 0usize;

    for pixel in imagem.pixels() {
        let [r, g, b, a] = pixel.0;
        if r == 0xF4 && g == 0xF1 && b == 0xEA {
            pixels_fundo += 1;
        }
        if r == 0xB8 && g == 0x4A && b == 0x27 {
            pixels_acento += 1;
        }
        if r != 0xF4 || g != 0xF1 || b != 0xEA {
            pixels_nao_vazios += 1;
        }
        assert_eq!(a, 255);
    }

    assert!(pixels_fundo > 100_000, "fundo deveria aparecer no PNG");
    assert!(
        pixels_acento > 1_000,
        "botão de acento deveria aparecer no PNG"
    );
    assert!(
        pixels_nao_vazios > 50_000,
        "conteúdo da tela não deve estar vazio"
    );

    let metadados = std::fs::metadata(&caminho).expect("arquivo PNG deveria existir");
    assert!(metadados.len() > 1_000, "PNG deveria ter conteúdo real");
}
