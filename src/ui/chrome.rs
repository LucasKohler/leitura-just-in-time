use egui::{Align2, Color32, Pos2, Rect, Stroke, StrokeKind};

use crate::ui::tema::{
    ACENTO_PRIMARIO, ALTURA_CHROME, DIVISORIA, FUNDO_CHROME, FUNDO_FOLHA,
    FUNDO_VIEWPORT_PDF, TEXTO_DISCRETO, TEXTO_PRIMARIO, TEXTO_SECUNDARIO, fonte_mono,
    fonte_ui,
};

pub struct ConfigChrome<'a> {
    pub breadcrumb: &'a [&'a str],
    pub mostrar_busca: bool,
    pub texto_busca: &'a str,
    pub acao_direita: Option<&'a str>,
}

fn largura_texto(painter: &egui::Painter, texto: &str, fonte: egui::FontId) -> f32 {
    painter
        .layout_no_wrap(texto.to_owned(), fonte, Color32::PLACEHOLDER)
        .size()
        .x
}

fn desenhar_icone_sidebar(painter: &egui::Painter, centro: Pos2, cor: Color32) {
    let icone = Rect::from_center_size(centro, egui::vec2(16.0, 16.0));
    painter.rect_stroke(
        icone,
        2.0,
        Stroke::new(1.5_f32, cor),
        StrokeKind::Inside,
    );
    painter.line_segment(
        [
            Pos2::new(icone.left() + 5.0, icone.top() + 1.0),
            Pos2::new(icone.left() + 5.0, icone.bottom() - 1.0),
        ],
        Stroke::new(1.5_f32, cor),
    );
}

fn desenhar_icone_ajustes(painter: &egui::Painter, centro: Pos2) {
    let cor = TEXTO_SECUNDARIO;
    let linhas = [-5.0_f32, 0.0, 5.0];
    let marcas = [-2.5_f32, 2.0, -1.0];
    for (indice, deslocamento) in linhas.iter().enumerate() {
        let y = centro.y + deslocamento;
        painter.line_segment(
            [Pos2::new(centro.x - 6.0, y), Pos2::new(centro.x + 6.0, y)],
            Stroke::new(1.5_f32, cor),
        );
        let x_marca = centro.x + marcas[indice];
        painter.line_segment(
            [
                Pos2::new(x_marca, y - 2.0),
                Pos2::new(x_marca, y + 2.0),
            ],
            Stroke::new(1.5_f32, cor),
        );
    }
}

fn desenhar_icone_busca(painter: &egui::Painter, centro: Pos2) {
    let cor = TEXTO_SECUNDARIO;
    painter.circle_stroke(
        Pos2::new(centro.x - 1.0, centro.y - 1.0),
        4.5,
        Stroke::new(1.5_f32, cor),
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 2.3, centro.y + 2.3),
            Pos2::new(centro.x + 5.0, centro.y + 5.0),
        ],
        Stroke::new(1.5_f32, cor),
    );
}

fn desenhar_campo_busca(
    painter: &egui::Painter,
    rect: Rect,
    texto_busca: &str,
) {
    painter.rect_filled(rect, 6.0, FUNDO_VIEWPORT_PDF);
    let centro_y = rect.center().y;
    desenhar_icone_busca(
        painter,
        Pos2::new(rect.left() + 16.0, centro_y),
    );

    let fonte_texto = fonte_ui(13.0);
    let texto = if texto_busca.is_empty() {
        "Buscar"
    } else {
        texto_busca
    };
    painter.text(
        Pos2::new(rect.left() + 28.0, centro_y),
        Align2::LEFT_CENTER,
        texto,
        fonte_texto,
        TEXTO_SECUNDARIO,
    );

    let fonte_atalho = fonte_mono(12.0);
    let galeria = painter.layout_no_wrap(
        "Ctrl+K".to_owned(),
        fonte_atalho,
        TEXTO_DISCRETO,
    );
    let largura_kbd = galeria.size().x + 12.0;
    let altura_kbd = galeria.size().y + 4.0;
    let kbd = Rect::from_min_size(
        Pos2::new(
            rect.right() - 8.0 - largura_kbd,
            centro_y - altura_kbd / 2.0,
        ),
        egui::vec2(largura_kbd, altura_kbd),
    );
    painter.rect_filled(kbd, 4.0, FUNDO_FOLHA);
    painter.rect_stroke(
        kbd,
        4.0,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    let posicao = kbd.center() - galeria.size() / 2.0;
    painter.galley(posicao, galeria, TEXTO_DISCRETO);
}

pub fn desenhar_barra_superior(ctx: &egui::Context, cfg: &ConfigChrome<'_>) {
    egui::TopBottomPanel::top("editorial_barra_superior")
        .exact_height(ALTURA_CHROME)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(FUNDO_CHROME)
                .inner_margin(egui::Margin::same(0)),
        )
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter();
            let base_x = rect.left();
            let centro_y = rect.center().y;
            painter.rect_filled(rect, 0.0, FUNDO_CHROME);

            for indice in 0..3 {
                let centro_x = base_x + 21.0 + indice as f32 * 18.0;
                painter.circle_filled(
                    Pos2::new(centro_x, centro_y),
                    5.0,
                    DIVISORIA,
                );
            }

            desenhar_icone_sidebar(
                painter,
                Pos2::new(base_x + 90.0, centro_y),
                TEXTO_SECUNDARIO,
            );

            let direita_conteudo = base_x + rect.width() - 16.0;
            let rect_ajustes = Rect::from_min_size(
                Pos2::new(direita_conteudo - 28.0, centro_y - 14.0),
                egui::vec2(28.0, 28.0),
            );
            desenhar_icone_ajustes(painter, rect_ajustes.center());

            let mut limite_direito_controles = rect_ajustes.left() - 8.0;

            if let Some(rotulo_acao) = cfg.acao_direita {
                let fonte_acao = fonte_ui(13.0);
                let largura_acao =
                    largura_texto(painter, rotulo_acao, fonte_acao.clone()) + 32.0;
                let rect_acao = Rect::from_min_size(
                    Pos2::new(
                        limite_direito_controles - largura_acao,
                        centro_y - 16.0,
                    ),
                    egui::vec2(largura_acao, 32.0),
                );
                painter.rect_filled(rect_acao, 6.0, ACENTO_PRIMARIO);
                painter.text(
                    rect_acao.center(),
                    Align2::CENTER_CENTER,
                    rotulo_acao,
                    fonte_acao,
                    FUNDO_FOLHA,
                );
                limite_direito_controles = rect_acao.left() - 8.0;
            }

            if cfg.mostrar_busca {
                let rect_busca = Rect::from_min_size(
                    Pos2::new(
                        limite_direito_controles - 320.0,
                        centro_y - 14.0,
                    ),
                    egui::vec2(320.0, 28.0),
                );
                desenhar_campo_busca(painter, rect_busca, cfg.texto_busca);
                limite_direito_controles = rect_busca.left() - 8.0;
            }

            let fonte_nav = fonte_ui(13.0);
            let mut x = base_x + 118.0;
            let total = cfg.breadcrumb.len();
            for (indice, item) in cfg.breadcrumb.iter().enumerate() {
                let cor = if indice + 1 == total {
                    TEXTO_PRIMARIO
                } else {
                    TEXTO_SECUNDARIO
                };
                let galeria = painter.layout_no_wrap(
                    (*item).to_owned(),
                    fonte_nav.clone(),
                    cor,
                );
                let largura = galeria.size().x;
                if x + largura > limite_direito_controles - 8.0 {
                    break;
                }
                let posicao = Pos2::new(
                    x,
                    centro_y - galeria.size().y / 2.0,
                );
                painter.galley(posicao, galeria, cor);
                x += largura;
                if indice + 1 < total {
                    let seta_x = x + 10.0;
                    let cor_seta = TEXTO_DISCRETO;
                    painter.line_segment(
                        [
                            Pos2::new(seta_x - 2.0, centro_y - 4.0),
                            Pos2::new(seta_x + 2.0, centro_y),
                        ],
                        Stroke::new(1.25_f32, cor_seta),
                    );
                    painter.line_segment(
                        [
                            Pos2::new(seta_x + 2.0, centro_y),
                            Pos2::new(seta_x - 2.0, centro_y + 4.0),
                        ],
                        Stroke::new(1.25_f32, cor_seta),
                    );
                    x += 20.0;
                }
            }

            let borda = Rect::from_min_size(
                Pos2::new(base_x, rect.bottom() - 1.0),
                egui::vec2(rect.width(), 1.0),
            );
            painter.rect_filled(borda, 0.0, DIVISORIA);
        });
}

pub fn desenhar_sidebar_base(
    ctx: &egui::Context,
    largura: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    egui::SidePanel::left("editorial_sidebar_base")
        .exact_width(largura)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(FUNDO_CHROME)
                .inner_margin(egui::Margin::same(0)),
        )
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.painter().rect_filled(rect, 0.0, FUNDO_CHROME);

            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 16))
                .show(ui, |ui| {
                    ui.set_width((largura - 16.0).max(0.0));
                    add_contents(ui);
                });

            let borda = Rect::from_min_size(
                Pos2::new(rect.right() - 1.0, rect.top()),
                egui::vec2(1.0, rect.height()),
            );
            ui.painter().rect_filled(borda, 0.0, DIVISORIA);
        });
}
