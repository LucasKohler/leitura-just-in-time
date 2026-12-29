use egui::{Align2, Color32, Id, Key, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind};

use crate::ui::tema::{
    ACENTO_FUNDO_SUAVE, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO, ALTURA_CHROME, DIVISORIA,
    FUNDO_CHROME, FUNDO_FOLHA, FUNDO_PRINCIPAL, FUNDO_VIEWPORT_PDF, LARGURA_SIDEBAR_ESTUDIO,
    RAIO_BOTAO, TEXTO_DISCRETO, TEXTO_PRIMARIO, TEXTO_SECUNDARIO, fonte_mono, fonte_ui,
};

pub struct ConfigChrome<'a> {
    pub breadcrumb: &'a [&'a str],
    pub mostrar_busca: bool,
    pub texto_busca: &'a str,
    pub acao_direita: Option<&'a str>,
    pub largura_busca: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcaoTopo {
    Migalha(usize),
    AlternarLateral,
}

#[derive(Clone, Debug)]
pub struct RespostaTopo {
    pub acao: Option<AcaoTopo>,
    pub migalhas: Vec<Rect>,
    pub botao_menu: Rect,
    pub busca: Option<Rect>,
}

impl Default for RespostaTopo {
    fn default() -> Self {
        Self {
            acao: None,
            migalhas: Vec::new(),
            botao_menu: Rect::ZERO,
            busca: None,
        }
    }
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

fn desenhar_icone_busca(painter: &egui::Painter, centro: Pos2, cor: Color32) {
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
    desabilitado: bool,
    hover: bool,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    let painter = &painter;
    let fundo = if desabilitado {
        FUNDO_CHROME
    } else if hover {
        FUNDO_PRINCIPAL
    } else {
        FUNDO_VIEWPORT_PDF
    };
    painter.rect_filled(rect, 6.0, fundo);
    if desabilitado {
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0_f32, DIVISORIA),
            StrokeKind::Inside,
        );
    }
    let cor_conteudo = if desabilitado {
        TEXTO_DISCRETO
    } else if hover {
        TEXTO_PRIMARIO
    } else {
        TEXTO_SECUNDARIO
    };
    let centro_y = rect.center().y;
    desenhar_icone_busca(
        painter,
        Pos2::new(rect.left() + 16.0, centro_y),
        cor_conteudo,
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
        painter.rect_filled(kbd, 4.0, if desabilitado { FUNDO_CHROME } else { FUNDO_FOLHA });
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
            cor_conteudo,
        );
    }
}

fn truncar_texto(
    painter: &egui::Painter,
    texto: &str,
    fonte: egui::FontId,
    largura_max: f32,
) -> (String, f32) {
    let largura_completa = largura_texto(painter, texto, fonte.clone());
    if largura_completa <= largura_max {
        return (texto.to_owned(), largura_completa);
    }
    let reticencias = "…";
    let largura_reticencias = largura_texto(painter, reticencias, fonte.clone());
    if largura_max <= largura_reticencias {
        return (reticencias.to_owned(), largura_reticencias);
    }
    let mut melhor = (reticencias.to_owned(), largura_reticencias);
    let caracteres: Vec<char> = texto.chars().collect();
    for quantidade in 1..caracteres.len() {
        let mut candidato: String = caracteres[..quantidade].iter().collect();
        candidato.push('…');
        let largura = largura_texto(painter, &candidato, fonte.clone());
        if largura <= largura_max {
            melhor = (candidato, largura);
        } else {
            break;
        }
    }
    melhor
}

pub fn desenhar_barra_superior(
    ctx: &egui::Context,
    cfg: &ConfigChrome<'_>,
) -> RespostaTopo {
    desenhar_barra_superior_com_lateral(ctx, cfg, true)
}

pub fn desenhar_barra_superior_com_lateral(
    ctx: &egui::Context,
    cfg: &ConfigChrome<'_>,
    lateral_visivel: bool,
) -> RespostaTopo {
    desenhar_barra_superior_com_lateral_e_busca(ctx, cfg, lateral_visivel, false)
}

pub fn desenhar_barra_superior_com_lateral_e_busca(
    ctx: &egui::Context,
    cfg: &ConfigChrome<'_>,
    lateral_visivel: bool,
    busca_desabilitada: bool,
) -> RespostaTopo {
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
            let base_x = rect.left();
            let centro_y = rect.center().y;
            let painter = ui.painter().clone();
            painter.rect_filled(rect, 0.0, FUNDO_CHROME);

            let mut acao: Option<AcaoTopo> = None;

            let rect_menu = Rect::from_min_size(
                Pos2::new(base_x + 16.0, centro_y - 14.0),
                egui::vec2(28.0, 28.0),
            );
            let resposta_menu = ui.interact(
                rect_menu,
                Id::new("chrome_botao_menu_lateral"),
                Sense::click(),
            );
            if resposta_menu.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resposta_menu.hovered() {
                let texto_tooltip = if lateral_visivel {
                    "Ocultar lista"
                } else {
                    "Mostrar lista"
                };
                let fonte_tooltip = fonte_ui(12.0);
                let camada = egui::LayerId::new(
                    egui::Order::Tooltip,
                    Id::new("chrome_tooltip_menu_lateral"),
                );
                let painter_tooltip = ctx.layer_painter(camada);
                let galeria = painter_tooltip.layout_no_wrap(
                    texto_tooltip.to_owned(),
                    fonte_tooltip,
                    TEXTO_PRIMARIO,
                );
                let rect_tooltip = Rect::from_min_size(
                    Pos2::new(rect_menu.left(), rect_menu.bottom() + 6.0),
                    galeria.size() + egui::vec2(16.0, 8.0),
                );
                painter_tooltip.rect_filled(rect_tooltip, 4.0, FUNDO_FOLHA);
                painter_tooltip.rect_stroke(
                    rect_tooltip,
                    4.0,
                    Stroke::new(1.0_f32, DIVISORIA),
                    StrokeKind::Inside,
                );
                let posicao = rect_tooltip.min + egui::vec2(8.0, 4.0);
                painter_tooltip.galley(posicao, galeria, TEXTO_PRIMARIO);
            }
            let teclado_menu = resposta_menu.has_focus()
                && ui.input(|entrada| {
                    entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                });
            if resposta_menu.clicked() || teclado_menu {
                resposta_menu.request_focus();
                acao = Some(AcaoTopo::AlternarLateral);
            }
            if resposta_menu.hovered() || resposta_menu.has_focus() {
                painter.rect_filled(rect_menu, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
            }
            desenhar_icone_sidebar(
                &painter,
                rect_menu.center(),
                if resposta_menu.hovered() || resposta_menu.has_focus() {
                    TEXTO_PRIMARIO
                } else {
                    TEXTO_SECUNDARIO
                },
            );
            if resposta_menu.has_focus() {
                painter.rect_stroke(
                    rect_menu.expand(2.0),
                    RAIO_BOTAO + 2.0,
                    Stroke::new(2.0_f32, ACENTO_PRIMARIO),
                    StrokeKind::Outside,
                );
            }

            let mut limite_direito_controles = base_x + rect.width() - 16.0;

            if let Some(rotulo_acao) = cfg.acao_direita {
                let fonte_acao = fonte_ui(13.0);
                let largura_acao =
                    largura_texto(&painter, rotulo_acao, fonte_acao.clone()) + 32.0;
                let rect_acao = Rect::from_min_size(
                    Pos2::new(
                        limite_direito_controles - largura_acao,
                        centro_y - 16.0,
                    ),
                    egui::vec2(largura_acao, 32.0),
                );
                painter.rect_filled(rect_acao, RAIO_BOTAO, ACENTO_PRIMARIO);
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
            let x_breadcrumb = rect_menu.right() + 12.0;
            let separador = 16.0_f32;
            let largura_reticencias = largura_texto(&painter, "…", fonte_nav.clone());
            let larguras_desejadas: Vec<f32> = cfg
                .breadcrumb
                .iter()
                .map(|item| largura_texto(&painter, item, fonte_nav.clone()))
                .collect();
            let separadores = if total > 1 {
                (total - 1) as f32 * separador
            } else {
                0.0
            };
            let reserva_minima = if total == 0 {
                0.0
            } else if total == 1 {
                larguras_desejadas[0]
            } else {
                larguras_desejadas[0]
                    + separadores
                    + (total - 1) as f32 * largura_reticencias.max(4.0)
            };
            let largura_busca_desejada = cfg.largura_busca.unwrap_or(320.0).max(0.0);
            let espaco_busca = (limite_direito_controles
                - x_breadcrumb
                - reserva_minima
                - 8.0)
                .max(0.0);
            let largura_busca = largura_busca_desejada.min(espaco_busca);
            let rect_busca = if cfg.mostrar_busca && largura_busca > 0.5 {
                let rect = Rect::from_min_size(
                    Pos2::new(
                        limite_direito_controles - largura_busca,
                        centro_y - 14.0,
                    ),
                    egui::vec2(largura_busca, 28.0),
                );
                let resposta = ui.interact(
                    rect,
                    Id::new("chrome_campo_busca"),
                    if busca_desabilitada {
                        Sense::hover()
                    } else {
                        Sense::click()
                    },
                );
                let hover = resposta.hovered();
                if hover && !busca_desabilitada {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                desenhar_campo_busca(
                    &painter,
                    rect,
                    cfg.texto_busca,
                    busca_desabilitada,
                    hover && !busca_desabilitada,
                );
                if hover && busca_desabilitada {
                    let texto_tooltip = "Disponível quando a geração terminar";
                    let fonte_tooltip = fonte_ui(12.0);
                    let camada = egui::LayerId::new(
                        egui::Order::Tooltip,
                        Id::new("chrome_tooltip_busca_desabilitada"),
                    );
                    let painter_tooltip = ctx.layer_painter(camada);
                    let galeria = painter_tooltip.layout_no_wrap(
                        texto_tooltip.to_owned(),
                        fonte_tooltip,
                        TEXTO_PRIMARIO,
                    );
                    let tamanho = galeria.size() + egui::vec2(16.0, 8.0);
                    let x = (rect.right() - tamanho.x).max(base_x + 8.0);
                    let rect_tooltip = Rect::from_min_size(
                        Pos2::new(x, rect.bottom() + 6.0),
                        tamanho,
                    );
                    painter_tooltip.rect_filled(rect_tooltip, 4.0, FUNDO_FOLHA);
                    painter_tooltip.rect_stroke(
                        rect_tooltip,
                        4.0,
                        Stroke::new(1.0_f32, DIVISORIA),
                        StrokeKind::Inside,
                    );
                    let posicao = rect_tooltip.min + egui::vec2(8.0, 4.0);
                    painter_tooltip.galley(posicao, galeria, TEXTO_PRIMARIO);
                }
                Some(rect)
            } else {
                None
            };
            let limite_breadcrumb = rect_busca
                .map(|retangulo| retangulo.left() - 8.0)
                .unwrap_or(limite_direito_controles - 8.0);
            let disponivel_breadcrumb = (limite_breadcrumb - x_breadcrumb).max(0.0);

            let mut textos_breadcrumb: Vec<String> = cfg
                .breadcrumb
                .iter()
                .map(|item| (*item).to_owned())
                .collect();
            let mut larguras_breadcrumb = larguras_desejadas.clone();
            let largura_total_desejada: f32 =
                larguras_desejadas.iter().sum::<f32>() + separadores;
            if total > 0 && largura_total_desejada > disponivel_breadcrumb {
                if total == 1 {
                    let (texto, largura) = truncar_texto(
                        &painter,
                        &cfg.breadcrumb[0],
                        fonte_nav.clone(),
                        disponivel_breadcrumb,
                    );
                    textos_breadcrumb[0] = texto;
                    larguras_breadcrumb[0] = largura;
                } else {
                    let min_reticencias = largura_reticencias.max(4.0);
                    let quantidade_meio = total - 2;
                    let sobra_para_fim = (disponivel_breadcrumb
                        - larguras_breadcrumb[0]
                        - separadores)
                        .max(0.0);
                    let total_meio_desejado: f32 = if quantidade_meio > 0 {
                        larguras_breadcrumb[1..total - 1].iter().sum()
                    } else {
                        0.0
                    };
                    let minimo_meio = if quantidade_meio > 0 {
                        quantidade_meio as f32 * min_reticencias
                    } else {
                        0.0
                    };
                    let ultimo_desejado = larguras_breadcrumb[total - 1];
                    let ultimo_largura = if quantidade_meio > 0 {
                        let espaco_ultimo = sobra_para_fim - minimo_meio;
                        if espaco_ultimo >= ultimo_desejado {
                            ultimo_desejado
                        } else if espaco_ultimo >= min_reticencias {
                            ultimo_desejado.min(espaco_ultimo)
                        } else {
                            ultimo_desejado.min(sobra_para_fim.max(min_reticencias))
                        }
                    } else {
                        ultimo_desejado.min(sobra_para_fim)
                    };
                    let ultimo_largura = ultimo_largura.max(
                        min_reticencias.min(larguras_breadcrumb[total - 1]),
                    );
                    if larguras_breadcrumb[total - 1] > ultimo_largura {
                        let (texto, largura) = truncar_texto(
                            &painter,
                            &cfg.breadcrumb[total - 1],
                            fonte_nav.clone(),
                            ultimo_largura,
                        );
                        textos_breadcrumb[total - 1] = texto;
                        larguras_breadcrumb[total - 1] = largura;
                    }
                    if quantidade_meio > 0 {
                        let orcamento_meio =
                            (sobra_para_fim - larguras_breadcrumb[total - 1]).max(0.0);
                        if total_meio_desejado > orcamento_meio {
                            let min_total = quantidade_meio as f32 * min_reticencias;
                            let base = min_reticencias.min(orcamento_meio / quantidade_meio as f32);
                            let extra = (orcamento_meio - base * quantidade_meio as f32)
                                .max(0.0);
                            for indice in 1..total - 1 {
                                let desejada = larguras_breadcrumb[indice];
                                let alocada = if total_meio_desejado > 0.0 {
                                    base + extra * (desejada / total_meio_desejado)
                                } else {
                                    base
                                };
                                let alocada = if min_total > orcamento_meio {
                                    orcamento_meio / quantidade_meio as f32
                                } else {
                                    alocada
                                };
                                let (texto, largura) = truncar_texto(
                                    &painter,
                                    &cfg.breadcrumb[indice],
                                    fonte_nav.clone(),
                                    alocada.max(0.0),
                                );
                                textos_breadcrumb[indice] = texto;
                                larguras_breadcrumb[indice] = largura;
                            }
                        }
                    }
                }
            }

            let mut migalhas = Vec::with_capacity(total);
            let mut x = x_breadcrumb;
            for indice in 0..total {
                let ultima = indice + 1 == total;
                let clicavel = !ultima;
                let cor_normal = if ultima {
                    TEXTO_PRIMARIO
                } else {
                    TEXTO_SECUNDARIO
                };
                let rect_texto = Rect::from_min_size(
                    Pos2::new(x, centro_y - 10.0),
                    egui::vec2(larguras_breadcrumb[indice], 20.0),
                );
                let mut cor_texto = cor_normal;
                if clicavel {
                    let resposta = ui.interact(
                        rect_texto.expand2(egui::vec2(2.0, 2.0)),
                        Id::new(("chrome_migalha", indice)),
                        Sense::click(),
                    );
                    if resposta.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        cor_texto = TEXTO_PRIMARIO;
                    }
                    let teclado = resposta.has_focus()
                        && ui.input(|entrada| {
                            entrada.key_pressed(Key::Enter)
                                || entrada.key_pressed(Key::Space)
                        });
                    if resposta.clicked() || teclado {
                        resposta.request_focus();
                        acao = Some(AcaoTopo::Migalha(indice));
                    }
                    if resposta.has_focus() {
                        painter.rect_stroke(
                            rect_texto.expand(2.0),
                            RAIO_BOTAO,
                            Stroke::new(2.0_f32, ACENTO_PRIMARIO),
                            StrokeKind::Outside,
                        );
                    }
                }
                let galeria = painter.layout_no_wrap(
                    textos_breadcrumb[indice].clone(),
                    fonte_nav.clone(),
                    cor_texto,
                );
                let posicao = Pos2::new(x, centro_y - galeria.size().y / 2.0);
                let largura_real = galeria.size().x;
                painter.galley(posicao, galeria, cor_texto);
                let rect_migalha = Rect::from_min_size(
                    Pos2::new(x, centro_y - 10.0),
                    egui::vec2(largura_real, 20.0),
                );
                migalhas.push(rect_migalha);
                x += largura_real;
                if !ultima {
                    let seta_x = x + separador / 2.0;
                    painter.line_segment(
                        [
                            Pos2::new(seta_x - 2.0, centro_y - 4.0),
                            Pos2::new(seta_x + 2.0, centro_y),
                        ],
                        Stroke::new(1.25_f32, TEXTO_DISCRETO),
                    );
                    painter.line_segment(
                        [
                            Pos2::new(seta_x + 2.0, centro_y),
                            Pos2::new(seta_x - 2.0, centro_y + 4.0),
                        ],
                        Stroke::new(1.25_f32, TEXTO_DISCRETO),
                    );
                    x += separador;
                }
            }

            let borda = Rect::from_min_size(
                Pos2::new(base_x, rect.bottom() - 1.0),
                egui::vec2(rect.width(), 1.0),
            );
            painter.rect_filled(borda, 0.0, DIVISORIA);

            RespostaTopo {
                acao,
                migalhas,
                botao_menu: rect_menu,
                busca: rect_busca,
            }
        })
        .inner
}

pub fn tratar_escape_seletor(ctx: &egui::Context, aberto: &mut bool) -> bool {
    if *aberto
        && !crate::ui::busca::entrada_bloqueada(ctx)
        && ctx.input_mut(|entrada| {
            entrada.consume_key(Modifiers::NONE, Key::Escape)
        })
    {
        *aberto = false;
        true
    } else {
        false
    }
}

pub struct RetornoSeletor {
    pub alternar: bool,
    pub response: egui::Response,
}

pub fn botao_seletor_livro(
    ui: &mut egui::Ui,
    id: Id,
    rect: Rect,
    titulo: &str,
    subtitulo: Option<&str>,
    pode_abrir: bool,
    aberto: bool,
) -> RetornoSeletor {
    let painter = ui.painter().clone();
    let response = ui.interact(
        rect,
        id,
        if pode_abrir {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if pode_abrir && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let fundo = if aberto {
        ACENTO_FUNDO_SUAVE
    } else if pode_abrir && response.hovered() {
        FUNDO_VIEWPORT_PDF
    } else {
        FUNDO_PRINCIPAL
    };
    painter.rect_filled(rect, RAIO_BOTAO, fundo);
    painter.rect_stroke(
        rect,
        RAIO_BOTAO,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    let margem_direita = if pode_abrir { 28.0 } else { 8.0 };
    let largura_texto_disponivel = (rect.width() - 16.0 - margem_direita).max(0.0);
    let fonte_titulo = fonte_ui(13.0);
    let (titulo_exibido, _) = truncar_texto(
        &painter,
        titulo,
        fonte_titulo.clone(),
        largura_texto_disponivel,
    );
    if let Some(edicao) = subtitulo {
        let fonte_sub = fonte_mono(12.0);
        let (edicao_exibida, _) = truncar_texto(
            &painter,
            edicao,
            fonte_sub.clone(),
            largura_texto_disponivel,
        );
        let altura_linha_titulo = 15.0;
        let altura_linha_sub = 14.0;
        let gap = 2.0;
        let bloco = altura_linha_titulo + gap + altura_linha_sub;
        let topo = rect.center().y - bloco / 2.0;
        painter.text(
            Pos2::new(rect.left() + 8.0, topo + altura_linha_titulo / 2.0),
            Align2::LEFT_CENTER,
            titulo_exibido,
            fonte_titulo,
            TEXTO_PRIMARIO,
        );
        painter.text(
            Pos2::new(
                rect.left() + 8.0,
                topo + altura_linha_titulo + gap + altura_linha_sub / 2.0,
            ),
            Align2::LEFT_CENTER,
            edicao_exibida,
            fonte_sub,
            TEXTO_SECUNDARIO,
        );
    } else {
        painter.text(
            Pos2::new(rect.left() + 8.0, rect.center().y),
            Align2::LEFT_CENTER,
            titulo_exibido,
            fonte_titulo,
            TEXTO_PRIMARIO,
        );
    }
    if pode_abrir {
        let centro_seta = Pos2::new(rect.right() - 16.0, rect.center().y);
        let cor_seta = if aberto {
            ACENTO_TEXTO_ATIVO
        } else {
            TEXTO_SECUNDARIO
        };
        if aberto {
            painter.line_segment(
                [
                    Pos2::new(centro_seta.x - 4.0, centro_seta.y + 2.0),
                    Pos2::new(centro_seta.x, centro_seta.y - 2.0),
                ],
                Stroke::new(1.5_f32, cor_seta),
            );
            painter.line_segment(
                [
                    Pos2::new(centro_seta.x, centro_seta.y - 2.0),
                    Pos2::new(centro_seta.x + 4.0, centro_seta.y + 2.0),
                ],
                Stroke::new(1.5_f32, cor_seta),
            );
        } else {
            painter.line_segment(
                [
                    Pos2::new(centro_seta.x - 4.0, centro_seta.y - 2.0),
                    Pos2::new(centro_seta.x, centro_seta.y + 2.0),
                ],
                Stroke::new(1.5_f32, cor_seta),
            );
            painter.line_segment(
                [
                    Pos2::new(centro_seta.x, centro_seta.y + 2.0),
                    Pos2::new(centro_seta.x + 4.0, centro_seta.y - 2.0),
                ],
                Stroke::new(1.5_f32, cor_seta),
            );
        }
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            RAIO_BOTAO + 2.0,
            Stroke::new(2.0_f32, ACENTO_PRIMARIO),
            StrokeKind::Outside,
        );
    }
    let teclado = pode_abrir
        && response.has_focus()
        && ui.input(|entrada| {
            entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
        });
    let alternar = pode_abrir && (response.clicked() || teclado);
    if alternar {
        response.request_focus();
    }
    RetornoSeletor {
        alternar,
        response,
    }
}

#[derive(Clone, Debug)]
pub struct LayoutListaLivros {
    pub lista: Rect,
    pub itens: Vec<Rect>,
    pub scroll_max: f32,
}

impl Default for LayoutListaLivros {
    fn default() -> Self {
        Self {
            lista: Rect::ZERO,
            itens: Vec::new(),
            scroll_max: 0.0,
        }
    }
}

pub fn layout_lista_livros(
    seletor: Rect,
    tela: Rect,
    quantidade: usize,
    scroll: f32,
) -> LayoutListaLivros {
    let padding = 4.0_f32;
    let altura_item = 36.0_f32;
    let topo = seletor.bottom() + 4.0;
    let disponivel_altura = (tela.bottom() - 8.0 - topo).max(0.0);
    let altura_conteudo = padding * 2.0 + quantidade as f32 * altura_item;
    let altura_maxima = disponivel_altura.min(320.0);
    let altura = altura_conteudo.min(altura_maxima);
    let lista = Rect::from_min_size(
        Pos2::new(seletor.left(), topo),
        egui::vec2(seletor.width(), altura),
    );
    let scroll_max = (altura_conteudo - altura).max(0.0);
    let scroll = scroll.clamp(0.0, scroll_max);
    let mut itens = Vec::with_capacity(quantidade);
    for indice in 0..quantidade {
        let y = lista.top() + padding + indice as f32 * altura_item - scroll;
        itens.push(Rect::from_min_size(
            Pos2::new(lista.left() + padding, y),
            egui::vec2((lista.width() - padding * 2.0).max(0.0), altura_item),
        ));
    }
    LayoutListaLivros {
        lista,
        itens,
        scroll_max,
    }
}

pub fn mostrar_lista_livros(
    ctx: &egui::Context,
    tela: Rect,
    seletor: Rect,
    livros: &[(String, String)],
    atual: &str,
    aberto: &mut bool,
    scroll: &mut f32,
    fechar_fora: bool,
) -> Option<String> {
    if !*aberto || livros.len() <= 1 || crate::ui::busca::entrada_bloqueada(ctx) {
        return None;
    }
    let layout_inicial = layout_lista_livros(seletor, tela, livros.len(), *scroll);
    if let Some(ponteiro) = ctx.pointer_hover_pos() {
        if layout_inicial.lista.contains(ponteiro) {
            let delta = ctx.input(|entrada| entrada.raw_scroll_delta.y);
            if delta != 0.0 {
                *scroll = (*scroll - delta)
                    .clamp(0.0, layout_inicial.scroll_max);
            }
        }
    }
    let layout = layout_lista_livros(seletor, tela, livros.len(), *scroll);
    let mut escolhido: Option<String> = None;
    let id_area = Id::new("chrome_popup_lista_livros");
    egui::Area::new(id_area)
        .fixed_pos(Pos2::ZERO)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(tela.size());
            let _fora = ui.interact(tela, id_area.with("fora"), Sense::click());
            let painter = ui.painter().clone();
            painter.rect_filled(layout.lista, RAIO_BOTAO, FUNDO_FOLHA);
            painter.rect_stroke(
                layout.lista,
                RAIO_BOTAO,
                Stroke::new(1.0_f32, DIVISORIA),
                StrokeKind::Inside,
            );
            let painter_lista = painter.with_clip_rect(layout.lista);
            for (indice, (slug, titulo)) in livros.iter().enumerate() {
                let rect = layout.itens[indice];
                let visivel = rect.intersect(layout.lista);
                if visivel.height() <= 0.0 {
                    continue;
                }
                let selecionado = slug == atual;
                let resposta = ui.interact(
                    visivel,
                    id_area.with(("item", indice)),
                    Sense::click(),
                );
                if resposta.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let fundo = if selecionado {
                    ACENTO_FUNDO_SUAVE
                } else if resposta.hovered() {
                    FUNDO_VIEWPORT_PDF
                } else {
                    FUNDO_FOLHA
                };
                painter_lista.rect_filled(rect, 4.0, fundo);
                let cor = if selecionado {
                    ACENTO_TEXTO_ATIVO
                } else if resposta.hovered() {
                    TEXTO_PRIMARIO
                } else {
                    TEXTO_SECUNDARIO
                };
                let fonte = fonte_ui(13.0);
                let (texto_exibido, _) = truncar_texto(
                    &painter_lista,
                    titulo,
                    fonte.clone(),
                    (rect.width() - 16.0).max(0.0),
                );
                painter_lista.text(
                    Pos2::new(rect.left() + 8.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    texto_exibido,
                    fonte,
                    cor,
                );
                if resposta.clicked() {
                    if !selecionado {
                        escolhido = Some(slug.clone());
                    }
                    *aberto = false;
                }
            }
            if layout.scroll_max > 0.0 {
                let altura_trilho = layout.lista.height() - 8.0;
                let altura_thumb = (altura_trilho
                    * (layout.lista.height() / (layout.lista.height() + layout.scroll_max)))
                    .max(20.0)
                    .min(altura_trilho);
                let topo_thumb = layout.lista.top()
                    + 4.0
                    + (altura_trilho - altura_thumb)
                        * (*scroll / layout.scroll_max);
                let thumb = Rect::from_min_size(
                    Pos2::new(layout.lista.right() - 6.0, topo_thumb),
                    egui::vec2(3.0, altura_thumb),
                );
                painter.rect_filled(thumb, 1.5, DIVISORIA);
            }
        });
    if fechar_fora && *aberto && ctx.input(|entrada| entrada.pointer.any_click()) {
        let ponteiro = ctx.pointer_interact_pos();
        if let Some(pos) = ponteiro {
            if !layout.lista.contains(pos) {
                *aberto = false;
            }
        }
    }
    escolhido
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
