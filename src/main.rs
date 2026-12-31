use std::path::PathBuf;

use leitura_just_in_time::app::{
    resolver_raiz_aplicativo, AppLeitor, ALTURA_JANELA, LARGURA_JANELA, TITULO_JANELA,
};
use leitura_just_in_time::ui::tema;

const ICONE_PNG: &[u8] = include_bytes!("../assets/icone/icone.png");

fn raiz_cli() -> Option<PathBuf> {
    let mut argumentos = std::env::args().skip(1);
    while let Some(argumento) = argumentos.next() {
        if argumento == "--raiz" {
            return argumentos
                .next()
                .map(|valor| valor.trim().to_string())
                .filter(|valor| !valor.is_empty())
                .map(PathBuf::from);
        }
        if let Some(valor) = argumento.strip_prefix("--raiz=") {
            let valor = valor.trim();
            if !valor.is_empty() {
                return Some(PathBuf::from(valor));
            }
        }
    }
    None
}

fn main() -> eframe::Result<()> {
    let icone =
        eframe::icon_data::from_png_bytes(ICONE_PNG).expect("ícone embutido é um PNG válido");
    let cli = raiz_cli();
    let raiz = resolver_raiz_aplicativo(cli.as_deref());
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITULO_JANELA)
            .with_icon(icone)
            .with_inner_size([LARGURA_JANELA, ALTURA_JANELA])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        TITULO_JANELA,
        opcoes,
        Box::new(move |cc| {
            tema::aplicar_tema(&cc.egui_ctx);
            Ok(Box::new(AppLeitor::nova(raiz)))
        }),
    )
}
