use egui::{Align2, Color32, Pos2, Rect, Stroke, StrokeKind};

use crate::ui::tema::{
    ACENTO_PRIMARIO, ALTURA_CHROME, DIVISORIA, FUNDO_CHROME, FUNDO_FOLHA,
    FUNDO_VIEWPORT_PDF, LARGURA_SIDEBAR_ESTUDIO, TEXTO_DISCRETO, TEXTO_PRIMARIO,
    TEXTO_SECUNDARIO, fonte_mono, fonte_ui,
};

pub struct ConfigChrome<'a> {
    pub breadcrumb: &'a [&'a str],
    pub mostrar_busca: bool,
    pub texto_busca: &'a str,
    pub acao_direita: Option<&'a str>,
    pub largura_busca: Option<f32>,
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
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    let painter = &painter;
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

    let fonte_atalho = fonte_mono(12.0);
    let galeria_atalho = painter.layout_no_wrap(
        "Ctrl+K".to_owned(),
        fonte_atalho,
        TEXTO_DISCRETO,
    );
    let largura_kbd = galeria_atalho.size().x + 12.0;
    let altura_kbd = galeria_atalho.size().y + 4.0;
    let kbd = if rect.width() >= 28.0 + 24.0 + largura_kbd + 8.0 {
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
        let posicao = kbd.center() - galeria_atalho.size() / 2.0;
        painter.galley(posicao, galeria_atalho, TEXTO_DISCRETO);
        Some(kbd)
    } else {
        None
    };

    let limite_texto = kbd
        .map(|retangulo| retangulo.left() - 4.0)
        .unwrap_or(rect.right() - 8.0);
    let rect_texto = Rect::from_min_max(
        Pos2::new(rect.left() + 28.0, rect.top()),
        Pos2::new(limite_texto.max(rect.left() + 28.0), rect.bottom()),
    );
    if rect_texto.width() > 0.0 {
        let painter_texto =
            painter.with_clip_rect(painter.clip_rect().intersect(rect_texto));
        painter_texto.text(
            Pos2::new(rect.left() + 28.0, centro_y),
            Align2::LEFT_CENTER,
            texto,
            fonte_texto,
            TEXTO_SECUNDARIO,
        );
    }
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

            let fonte_nav = fonte_ui(13.0);
            let total = cfg.breadcrumb.len();
            let x_breadcrumb = base_x + 118.0;
            let mut itens_breadcrumb = Vec::with_capacity(total);
            let mut largura_breadcrumb = 0.0_f32;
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
                largura_breadcrumb += galeria.size().x;
                if indice + 1 < total {
                    largura_breadcrumb += 20.0;
                }
                itens_breadcrumb.push((galeria, cor));
            }
            let fim_breadcrumb = x_breadcrumb + largura_breadcrumb;
            let x_min_busca = fim_breadcrumb.max(x_breadcrumb) + 8.0;

            let largura_busca_desejada =
                cfg.largura_busca.unwrap_or(320.0).max(0.0);
            let espaco_busca = (limite_direito_controles - x_min_busca).max(0.0);
            let largura_busca = largura_busca_desejada.min(espaco_busca);
            let rect_busca = if cfg.mostrar_busca && largura_busca > 0.0 {
                let rect = Rect::from_min_size(
                    Pos2::new(
                        limite_direito_controles - largura_busca,
                        centro_y - 14.0,
                    ),
                    egui::vec2(largura_busca, 28.0),
                );
                desenhar_campo_busca(painter, rect, cfg.texto_busca);
                Some(rect)
            } else {
                None
            };
            let limite_breadcrumb = rect_busca
                .map(|rect| rect.left() - 8.0)
                .unwrap_or(limite_direito_controles - 8.0);

            let mut x = x_breadcrumb;
            for (indice, (galeria, cor)) in itens_breadcrumb.into_iter().enumerate() {
                let largura = galeria.size().x;
                if x + largura > limite_breadcrumb {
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

            let padding_vertical: i8 = if largura <= LARGURA_SIDEBAR_ESTUDIO {
                12
            } else {
                16
            };
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, padding_vertical))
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
