use std::path::PathBuf;

use leitura_just_in_time::captura;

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
