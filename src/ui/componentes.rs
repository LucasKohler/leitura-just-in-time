use egui::{Color32, Rect, Sense, Stroke, StrokeKind};

use crate::modelos::Prioridade;
use crate::ui::tema::{
    ACENTO_FUNDO_SUAVE, ACENTO_HOVER, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO,
    ALTURA_BOTAO_PRIMARIO, DIAMETRO_PONTO_PRIORIDADE, DIVISORIA, FUNDO_FOLHA,
    FUNDO_PRINCIPAL, FUNDO_VIEWPORT_PDF, PRIORIDADE_ORIGINAL, PRIORIDADE_REFERENCIA,
    PRIORIDADE_RELATORIO, RAIO_BOTAO, TEXTO_PRIMARIO, TEXTO_SECUNDARIO,
};

pub fn cor_prioridade(prioridade: &Prioridade) -> Color32 {
    match prioridade {
        Prioridade::LerNoOriginal => PRIORIDADE_ORIGINAL,
        Prioridade::SoRelatorio => PRIORIDADE_RELATORIO,
        Prioridade::Referencia => PRIORIDADE_REFERENCIA,
    }
}

fn desenhar_anel_foco(ui: &egui::Ui, response: &egui::Response, rect: Rect) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            RAIO_BOTAO + 2.0,
            Stroke::new(2.0_f32, ACENTO_PRIMARIO),
            StrokeKind::Outside,
        );
    }
}

pub fn botao_primario(ui: &mut egui::Ui, rotulo: &str) -> egui::Response {
    let fonte = crate::ui::tema::fonte_ui(13.0);
    let galeria = ui
        .painter()
        .layout_no_wrap(rotulo.to_owned(), fonte, FUNDO_FOLHA);
    let tamanho = egui::vec2(
        galeria.size().x + 32.0,
        ALTURA_BOTAO_PRIMARIO,
    );
    let (rect, response) = ui.allocate_exact_size(tamanho, Sense::click());
    let fundo = if response.hovered() {
        ACENTO_HOVER
    } else {
        ACENTO_PRIMARIO
    };
    let painter = ui.painter();
    painter.rect_filled(rect, RAIO_BOTAO, fundo);
    let posicao = rect.center() - galeria.size() / 2.0;
    painter.galley(posicao, galeria, FUNDO_FOLHA);
    desenhar_anel_foco(ui, &response, rect);
    response
}

pub fn botao_secundario(ui: &mut egui::Ui, rotulo: &str) -> egui::Response {
    let fonte = crate::ui::tema::fonte_ui(13.0);
    let galeria = ui
        .painter()
        .layout_no_wrap(rotulo.to_owned(), fonte, TEXTO_PRIMARIO);
    let tamanho = egui::vec2(
        galeria.size().x + 32.0,
        ALTURA_BOTAO_PRIMARIO,
    );
    let (rect, response) = ui.allocate_exact_size(tamanho, Sense::click());
    let fundo = if response.hovered() {
        FUNDO_VIEWPORT_PDF
    } else {
        FUNDO_PRINCIPAL
    };
    let painter = ui.painter();
    painter.rect_filled(rect, RAIO_BOTAO, fundo);
    painter.rect_stroke(
        rect,
        RAIO_BOTAO,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    let posicao = rect.center() - galeria.size() / 2.0;
    painter.galley(posicao, galeria, TEXTO_PRIMARIO);
    desenhar_anel_foco(ui, &response, rect);
    response
}

pub fn ponto_prioridade(ui: &mut egui::Ui, prioridade: &Prioridade) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(DIAMETRO_PONTO_PRIORIDADE, DIAMETRO_PONTO_PRIORIDADE),
        Sense::hover(),
    );
    ui.painter().circle_filled(
        rect.center(),
        DIAMETRO_PONTO_PRIORIDADE / 2.0,
        cor_prioridade(prioridade),
    );
}

pub fn chip_citacao(ui: &mut egui::Ui, rotulo: &str, ativo: bool) -> egui::Response {
    let (fundo, texto) = if ativo {
        (ACENTO_FUNDO_SUAVE, ACENTO_TEXTO_ATIVO)
    } else {
        (FUNDO_VIEWPORT_PDF, TEXTO_SECUNDARIO)
    };
    let fonte = crate::ui::tema::fonte_mono(12.0);
    let galeria = ui
        .painter()
        .layout_no_wrap(rotulo.to_owned(), fonte, texto);
    let tamanho = egui::vec2(galeria.size().x + 12.0, galeria.size().y + 4.0);
    let (rect, response) = ui.allocate_exact_size(tamanho, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, fundo);
    let posicao = rect.center() - galeria.size() / 2.0;
    painter.galley(posicao, galeria, texto);
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            6.0,
            Stroke::new(2.0_f32, ACENTO_PRIMARIO),
            StrokeKind::Outside,
        );
    }
    response
}

pub fn barra_progresso(ui: &mut egui::Ui, largura: f32, progresso_pct: u8) {
    let largura = largura.max(0.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(largura, 4.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, FUNDO_VIEWPORT_PDF);
    let percentual = progresso_pct.min(100);
    if percentual > 0 && largura > 0.0 {
        let preenchida = largura * percentual as f32 / 100.0;
        let rect_preenchido = Rect::from_min_size(rect.min, egui::vec2(preenchida, 4.0));
        painter.rect_filled(rect_preenchido, 2.0, ACENTO_PRIMARIO);
    }
}
