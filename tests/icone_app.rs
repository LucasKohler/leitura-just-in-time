const PNG: &[u8] = include_bytes!("../assets/icone/icone.png");
#[cfg(all(windows, target_env = "msvc"))]
const RES: &[u8] = include_bytes!("../assets/icone/icone.res");

#[test]
fn icone_da_janela_tem_256_pixels_e_cantos_transparentes() {
    let icone = eframe::icon_data::from_png_bytes(PNG).expect("PNG válido");
    assert_eq!((icone.width, icone.height), (256, 256));
    assert_eq!(icone.rgba[3], 0, "canto deveria ser transparente");
    let centro = (128 * 256 + 128) * 4;
    assert_eq!(icone.rgba[centro..centro + 4], [0xB8, 0x4A, 0x27, 0xFF]);
}

/// O grupo de ícones é o último recurso do .res: 6 bytes de cabeçalho e 14 por tamanho.
#[cfg(all(windows, target_env = "msvc"))]
#[test]
fn executavel_traz_o_icone_em_todos_os_tamanhos() {
    let inicio = RES
        .windows(6)
        .rposition(|bytes| bytes == [0, 0, 1, 0, 7, 0])
        .expect("grupo com sete tamanhos no .res");
    let grupo = &RES[inicio..inicio + 6 + 7 * 14];
    let tamanhos: Vec<u8> = grupo[6..].chunks(14).map(|entrada| entrada[0]).collect();
    assert_eq!(tamanhos, [16, 24, 32, 48, 64, 128, 0], "0 quer dizer 256");

    let executavel = std::fs::read(env!("CARGO_BIN_EXE_leitura_just_in_time")).unwrap();
    assert!(
        executavel.windows(grupo.len()).any(|bytes| bytes == grupo),
        "o executável deveria trazer o grupo de ícones"
    );
}
