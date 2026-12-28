use egui::{Color32, FontFamily, FontId, Stroke, Visuals};

pub const FUNDO_CHROME: Color32 = Color32::from_rgb(0xF4, 0xF1, 0xEA);
pub const FUNDO_PRINCIPAL: Color32 = Color32::from_rgb(0xFA, 0xF8, 0xF5);
pub const FUNDO_FOLHA: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const FUNDO_VIEWPORT_PDF: Color32 = Color32::from_rgb(0xEC, 0xE8, 0xDF);
pub const DIVISORIA: Color32 = Color32::from_rgb(0xE2, 0xDD, 0xD3);
pub const TEXTO_PRIMARIO: Color32 = Color32::from_rgb(0x1C, 0x19, 0x17);
pub const TEXTO_SECUNDARIO: Color32 = Color32::from_rgb(0x57, 0x53, 0x4E);
pub const TEXTO_DISCRETO: Color32 = Color32::from_rgb(0x8C, 0x85, 0x7B);
pub const ACENTO_PRIMARIO: Color32 = Color32::from_rgb(0xB8, 0x4A, 0x27);
pub const ACENTO_HOVER: Color32 = Color32::from_rgb(0x9E, 0x3C, 0x1D);
pub const ACENTO_FUNDO_SUAVE: Color32 = Color32::from_rgb(0xF7, 0xEA, 0xE5);
pub const ACENTO_TEXTO_ATIVO: Color32 = Color32::from_rgb(0x8C, 0x32, 0x15);
pub const PRIORIDADE_ORIGINAL: Color32 = Color32::from_rgb(0xC2, 0x41, 0x0C);
pub const PRIORIDADE_RELATORIO: Color32 = Color32::from_rgb(0xB4, 0x53, 0x09);
pub const PRIORIDADE_REFERENCIA: Color32 = Color32::from_rgb(0xA8, 0xA2, 0x9E);
// Mesmo valor de Color32::from_rgba_unmultiplied(253, 230, 138, 115), escrito
// em bytes para permanecer em contexto const no egui 0.31.
pub const DESTAQUE_PDF: Color32 = Color32::from_rgba_premultiplied(178, 161, 95, 115);

pub const ALTURA_CHROME: f32 = 40.0;
pub const LARGURA_SIDEBAR_PRINCIPAL: f32 = 232.0;
pub const LARGURA_SIDEBAR_ESTUDIO: f32 = 220.0;
pub const DIAMETRO_PONTO_PRIORIDADE: f32 = 8.0;
pub const ALTURA_BOTAO_PRIMARIO: f32 = 32.0;
pub const RAIO_BOTAO: f32 = 6.0;
pub const RAIO_CARD: f32 = 8.0;

pub const FAMILIA_EDITORIAL: &str = "Newsreader";
pub const FAMILIA_UI: &str = "Inter";
pub const FAMILIA_MONO: &str = "JetBrainsMono";

const INTER_TTF: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
const NEWSREADER_TTF: &[u8] = include_bytes!("../../assets/fonts/Newsreader-Regular.ttf");
const JETBRAINS_MONO_TTF: &[u8] =
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf");

pub fn definicoes_fontes() -> egui::FontDefinitions {
    let mut fontes = egui::FontDefinitions::default();

    fontes.font_data.insert(
        FAMILIA_UI.to_owned(),
        egui::FontData::from_static(INTER_TTF).into(),
    );
    fontes.font_data.insert(
        FAMILIA_EDITORIAL.to_owned(),
        egui::FontData::from_static(NEWSREADER_TTF).into(),
    );
    fontes.font_data.insert(
        FAMILIA_MONO.to_owned(),
        egui::FontData::from_static(JETBRAINS_MONO_TTF).into(),
    );

    fontes
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, FAMILIA_UI.to_owned());
    fontes
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, FAMILIA_MONO.to_owned());
    fontes.families.insert(
        FontFamily::Name(FAMILIA_EDITORIAL.into()),
        vec![FAMILIA_EDITORIAL.to_owned(), FAMILIA_UI.to_owned()],
    );

    fontes
}

pub fn visuals_editorial() -> Visuals {
    let mut visuals = Visuals::light();
    let linha = Stroke::new(1.0_f32, DIVISORIA);
    let raio_botao = egui::CornerRadius::same(RAIO_BOTAO as u8);
    let raio_card = egui::CornerRadius::same(RAIO_CARD as u8);

    visuals.override_text_color = Some(TEXTO_PRIMARIO);
    visuals.panel_fill = FUNDO_PRINCIPAL;
    visuals.window_fill = FUNDO_FOLHA;
    visuals.faint_bg_color = FUNDO_CHROME;
    visuals.extreme_bg_color = FUNDO_VIEWPORT_PDF;
    visuals.code_bg_color = FUNDO_CHROME;
    visuals.hyperlink_color = ACENTO_PRIMARIO;
    visuals.selection.bg_fill = ACENTO_FUNDO_SUAVE;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACENTO_TEXTO_ATIVO);
    visuals.window_stroke = linha;
    visuals.window_corner_radius = raio_card;
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = FUNDO_FOLHA;
    visuals.widgets.noninteractive.weak_bg_fill = FUNDO_PRINCIPAL;
    visuals.widgets.noninteractive.bg_stroke = linha;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXTO_PRIMARIO);
    visuals.widgets.noninteractive.corner_radius = raio_card;

    visuals.widgets.inactive.bg_fill = FUNDO_PRINCIPAL;
    visuals.widgets.inactive.weak_bg_fill = FUNDO_PRINCIPAL;
    visuals.widgets.inactive.bg_stroke = linha;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXTO_PRIMARIO);
    visuals.widgets.inactive.corner_radius = raio_botao;

    visuals.widgets.hovered.bg_fill = FUNDO_VIEWPORT_PDF;
    visuals.widgets.hovered.weak_bg_fill = FUNDO_VIEWPORT_PDF;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACENTO_PRIMARIO);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXTO_PRIMARIO);
    visuals.widgets.hovered.corner_radius = raio_botao;

    visuals.widgets.active.bg_fill = ACENTO_FUNDO_SUAVE;
    visuals.widgets.active.weak_bg_fill = ACENTO_FUNDO_SUAVE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACENTO_PRIMARIO);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACENTO_TEXTO_ATIVO);
    visuals.widgets.active.corner_radius = raio_botao;

    visuals.widgets.open.bg_fill = FUNDO_CHROME;
    visuals.widgets.open.weak_bg_fill = FUNDO_CHROME;
    visuals.widgets.open.bg_stroke = linha;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXTO_PRIMARIO);
    visuals.widgets.open.corner_radius = raio_botao;

    visuals
}

pub fn aplicar_tema(ctx: &egui::Context) {
    let chave = egui::Id::new("editorial_tema_aplicado");
    let ja_aplicado = ctx.data_mut(|dados| dados.get_temp::<bool>(chave).unwrap_or(false));
    if ja_aplicado {
        return;
    }

    ctx.set_fonts(definicoes_fontes());
    ctx.set_visuals(visuals_editorial());
    ctx.data_mut(|dados| dados.insert_temp(chave, true));
}

pub fn familia_editorial_pronta(ctx: &egui::Context) -> bool {
    ctx.fonts(|fontes| {
        fontes
            .families()
            .contains(&FontFamily::Name(FAMILIA_EDITORIAL.into()))
    })
}

pub fn fonte_editorial(px: f32) -> FontId {
    FontId::new(px, FontFamily::Name(FAMILIA_EDITORIAL.into()))
}

/// Devolve a fonte editorial apenas quando a família já está registrada no
/// egui; no primeiro passe, em que `set_fonts` ainda não teve efeito, usa a
/// fonte de UI e pede outro frame para não quebrar a renderização.
pub fn fonte_editorial_para(ctx: &egui::Context, px: f32) -> FontId {
    if familia_editorial_pronta(ctx) {
        fonte_editorial(px)
    } else {
        ctx.request_repaint();
        fonte_ui(px)
    }
}

pub fn fonte_ui(px: f32) -> FontId {
    FontId::new(px, FontFamily::Proportional)
}

pub fn fonte_mono(px: f32) -> FontId {
    FontId::new(px, FontFamily::Monospace)
}
