use egui::{
    Align2, Color32, Context, Id, Key, Painter, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Ui, Vec2,
};

use crate::ui::tema::{
    ACENTO_PRIMARIO, DIVISORIA, FUNDO_CHROME, FUNDO_FOLHA, FUNDO_VIEWPORT_PDF, RAIO_BOTAO,
    TEXTO_PRIMARIO, TEXTO_SECUNDARIO,
};

pub const LARGURA_TEXTO_MAX: f32 = 760.0;
pub const LARGURA_PAGINA_MAX: f32 = 1100.0;
pub const MARGEM_LEITURA_X: f32 = 24.0;
pub const ALTURA_CONTROLE_MODO: f32 = 28.0;
pub const LARGURA_CONTROLE_MODO: f32 = 216.0;
pub const LARGURA_CONTROLE_MODO_COMPACTO: f32 = 72.0;
pub const PX_POR_PONTO_100: f32 = 96.0 / 72.0;
pub const LIMITE_LADO_IMAGEM: f32 = 8000.0;
pub const ATRASO_RENDER_MS: u64 = 150;
pub const LIMITE_CONTROLE_MODO_COMPACTO: f32 = 1400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoLeitura {
    Texto,
    Hibrido,
    Pdf,
}

impl ModoLeitura {
    pub const TODOS: [ModoLeitura; 3] = [ModoLeitura::Texto, ModoLeitura::Hibrido, ModoLeitura::Pdf];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    Largura,
    Pct(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreferenciasLeitura {
    pub modo: ModoLeitura,
    pub zoom: Zoom,
}

impl Default for PreferenciasLeitura {
    fn default() -> Self {
        Self {
            modo: ModoLeitura::Hibrido,
            zoom: Zoom::Largura,
        }
    }
}

impl PreferenciasLeitura {
    pub fn largura_disponivel(largura_painel: f32) -> f32 {
        (largura_painel - 2.0 * MARGEM_LEITURA_X).max(120.0)
    }

    pub fn largura_folha(&self, largura_painel: f32, largura_pagina_pt: f32) -> f32 {
        let pontos = if largura_pagina_pt.is_finite() && largura_pagina_pt > 0.0 {
            largura_pagina_pt
        } else {
            595.0
        };
        match self.zoom {
            Zoom::Largura => Self::largura_disponivel(largura_painel).min(LARGURA_PAGINA_MAX),
            Zoom::Pct(pct) => {
                pontos * (pct.clamp(50, 300) as f32 / 100.0) * PX_POR_PONTO_100
            }
        }
    }

    pub fn percentual_exibido(&self, largura_painel: f32, largura_pagina_pt: f32) -> u16 {
        let pontos = if largura_pagina_pt.is_finite() && largura_pagina_pt > 0.0 {
            largura_pagina_pt
        } else {
            595.0
        };
        match self.zoom {
            Zoom::Pct(pct) => pct.clamp(50, 300),
            Zoom::Largura => {
                let largura = self.largura_folha(largura_painel, pontos);
                let largura_100 = pontos * PX_POR_PONTO_100;
                ((largura / largura_100.max(1.0) * 100.0).round() as i32).clamp(1, 9999) as u16
            }
        }
    }

    pub fn passo_zoom(&self, largura_painel: f32, largura_pagina_pt: f32, ampliar: bool) -> Zoom {
        let atual = self.percentual_exibido(largura_painel, largura_pagina_pt);
        if ampliar {
            if atual >= 300 {
                return self.zoom;
            }
            let proximo = (((atual / 10) + 1) * 10).clamp(50, 300);
            Zoom::Pct(proximo)
        } else {
            if atual <= 50 {
                return self.zoom;
            }
            let proximo = ((atual.saturating_sub(1) / 10) * 10).clamp(50, 300);
            Zoom::Pct(proximo)
        }
    }

    /// Escala do texto no fallback/EPUB: 1,0 equivale a 100% (96 px por polegada).
    pub fn escala_texto(&self, largura_folha: f32, largura_pagina_pt: f32) -> f32 {
        let pontos = if largura_pagina_pt.is_finite() && largura_pagina_pt > 0.0 {
            largura_pagina_pt
        } else {
            595.0
        };
        (largura_folha / (pontos * PX_POR_PONTO_100).max(1.0)).clamp(0.1, 12.0)
    }

    /// Escala pedida ao motor: o bitmap deve ter `largura_folha * ppp` pixels.
    pub fn escala_render(
        &self,
        largura_painel: f32,
        largura_pagina_pt: f32,
        pixels_per_point: f32,
    ) -> f32 {
        let pontos = if largura_pagina_pt.is_finite() && largura_pagina_pt > 0.0 {
            largura_pagina_pt
        } else {
            595.0
        };
        let ppp = if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
            pixels_per_point
        } else {
            1.0
        };
        self.largura_folha(largura_painel, pontos) * ppp / pontos
    }
}

/// Sobe a imagem para a GPU respeitando o limite de textura do contexto.
/// O tamanho pedido ao motor continua sendo o tamanho exibido × ppp.
pub fn carregar_textura_imagem(
    ctx: &Context,
    nome: String,
    largura: usize,
    altura: usize,
    rgba: &[u8],
) -> TextureHandle {
    let max_side = ctx.input(|entrada| entrada.max_texture_side).max(1);
    if largura > max_side || altura > max_side {
        let escala = max_side as f32 / largura.max(altura) as f32;
        let nova_largura = ((largura as f32 * escala).floor() as usize).max(1);
        let nova_altura = ((altura as f32 * escala).floor() as usize).max(1);
        if let Some(original) = image::RgbaImage::from_raw(
            largura as u32,
            altura as u32,
            rgba.to_vec(),
        ) {
            let reduzida = image::imageops::resize(
                &original,
                nova_largura as u32,
                nova_altura as u32,
                image::imageops::FilterType::Triangle,
            );
            let imagem = egui::ColorImage::from_rgba_unmultiplied(
                [nova_largura, nova_altura],
                reduzida.as_raw(),
            );
            return ctx.load_texture(nome, imagem, TextureOptions::LINEAR);
        }
    }
    let imagem = egui::ColorImage::from_rgba_unmultiplied([largura, altura], rgba);
    ctx.load_texture(nome, imagem, TextureOptions::LINEAR)
}

pub fn largura_controle(compacto: bool) -> f32 {
    if compacto {
        LARGURA_CONTROLE_MODO_COMPACTO
    } else {
        LARGURA_CONTROLE_MODO
    }
}

/// Retângulo do controle no canto superior direito da área de leitura.
pub fn rect_controle(tela: Rect, chrome_altura: f32, compacto: bool) -> Rect {
    let largura = largura_controle(compacto);
    let altura = ALTURA_CONTROLE_MODO;
    Rect::from_min_size(
        Pos2::new(
            tela.right() - 16.0 - largura,
            tela.top() + chrome_altura + 6.0,
        ),
        Vec2::new(largura, altura),
    )
}

pub fn segmentos_controle(rect: Rect) -> [Rect; 3] {
    let padding = 3.0;
    let largura = (rect.width() - padding * 2.0) / 3.0;
    let altura = rect.height() - padding * 2.0;
    [
        Rect::from_min_size(
            Pos2::new(rect.left() + padding, rect.top() + padding),
            Vec2::new(largura, altura),
        ),
        Rect::from_min_size(
            Pos2::new(rect.left() + padding + largura, rect.top() + padding),
            Vec2::new(largura, altura),
        ),
        Rect::from_min_size(
            Pos2::new(rect.left() + padding + largura * 2.0, rect.top() + padding),
            Vec2::new(largura, altura),
        ),
    ]
}

/// Interage e desenha de uma vez. Quem pinta painéis por cima depois usa
/// `interagir_controle_modo` no começo do quadro e `pintar_controle_modo` no fim.
pub fn desenhar_controle_modo(
    ui: &mut Ui,
    rect: Rect,
    modo: &mut ModoLeitura,
    rotulos: [&str; 3],
    compacto: bool,
) -> bool {
    let mudou = interagir_controle_modo(ui, rect, modo, rotulos);
    pintar_controle_modo(ui, rect, *modo, rotulos, compacto);
    mudou
}

fn id_segmento(indice: usize) -> Id {
    Id::new(("modo_leitura_segmento", indice))
}

pub fn interagir_controle_modo(
    ui: &mut Ui,
    rect: Rect,
    modo: &mut ModoLeitura,
    rotulos: [&str; 3],
) -> bool {
    let segmentos = segmentos_controle(rect);
    let mut mudou = false;
    for (indice, opcao) in ModoLeitura::TODOS.iter().copied().enumerate() {
        let resp = ui
            .interact(segmentos[indice], id_segmento(indice), Sense::click())
            .on_hover_text(rotulos[indice]);
        if resp.clicked() {
            resp.request_focus();
        }
        let ativar = resp.clicked() || (resp.has_focus() && tecla_ativacao(ui));
        if ativar && *modo != opcao {
            *modo = opcao;
            mudou = true;
        }
    }
    mudou
}

pub fn pintar_controle_modo(
    ui: &Ui,
    rect: Rect,
    modo: ModoLeitura,
    rotulos: [&str; 3],
    compacto: bool,
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
    painter.rect_stroke(
        rect,
        RAIO_BOTAO,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    let segmentos = segmentos_controle(rect);
    for (indice, opcao) in ModoLeitura::TODOS.iter().copied().enumerate() {
        let seg = segmentos[indice];
        let resp = ui.ctx().read_response(id_segmento(indice));
        let hovered = resp.as_ref().is_some_and(|resp| resp.hovered());
        let ativo = modo == opcao;
        if ativo {
            painter.rect_filled(seg, 4.0, FUNDO_FOLHA);
        } else if hovered {
            painter.rect_filled(seg, 4.0, FUNDO_CHROME);
        }
        let cor = if ativo || hovered {
            TEXTO_PRIMARIO
        } else {
            TEXTO_SECUNDARIO
        };
        if compacto {
            desenhar_icone_modo(&painter, seg.center(), indice, cor);
        } else {
            painter.text(
                seg.center(),
                Align2::CENTER_CENTER,
                rotulos[indice],
                crate::ui::tema::fonte_ui(12.0),
                cor,
            );
        }
        if resp.is_some_and(|resp| resp.has_focus()) {
            painter.rect_stroke(
                seg.expand(1.5),
                5.5,
                Stroke::new(2.0_f32, ACENTO_PRIMARIO),
                StrokeKind::Outside,
            );
        }
    }
}

fn tecla_ativacao(ui: &Ui) -> bool {
    ui.input(|entrada| {
        entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
    })
}

fn desenhar_icone_modo(painter: &Painter, centro: Pos2, indice: usize, cor: Color32) {
    let stroke = Stroke::new(1.4_f32, cor);
    match indice {
        0 => {
            for dy in [-4.5_f32, 0.0, 4.5] {
                painter.line_segment(
                    [
                        Pos2::new(centro.x - 6.0, centro.y + dy),
                        Pos2::new(centro.x + 6.0, centro.y + dy),
                    ],
                    stroke,
                );
            }
        }
        1 => {
            let rect = Rect::from_center_size(centro, Vec2::new(14.0, 12.0));
            painter.rect_stroke(rect, 1.0, stroke, StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(centro.x, rect.top()),
                    Pos2::new(centro.x, rect.bottom()),
                ],
                stroke,
            );
        }
        _ => {
            let rect = Rect::from_center_size(centro, Vec2::new(10.0, 13.0));
            painter.rect_stroke(rect, 1.0, stroke, StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(rect.left() + 2.0, rect.top() + 4.0),
                    Pos2::new(rect.right() - 2.0, rect.top() + 4.0),
                ],
                stroke,
            );
        }
    }
}
