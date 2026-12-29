use egui::{
    Align2, Color32, FontId, Id, Key, Modifiers, Order, Pos2, Rect, Sense, Stroke, StrokeKind,
    Vec2,
};

use crate::parsers::sanitizar_markdown;
use crate::pdf::remover_acento;
use crate::ui::tema;

fn limpar_texto_busca(texto: &str) -> String {
    sanitizar_markdown(texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const ID_OVERLAY: &str = "busca_global_overlay";
const ID_CAMPO: &str = "busca_global_campo_edit";
const CHAVE_ABERTA: &str = "busca_global_aberta";

const LARGURA_MINIMA_LISTA: f32 = 420.0;
const ALTURA_CABECALHO_GRUPO: f32 = 24.0;
const ALTURA_LINHA: f32 = 36.0;
const ALTURA_LINHA_TRECHO: f32 = 46.0;
const PADDING_LISTA: f32 = 6.0;
const ALTURA_SEM_RESULTADO: f32 = 42.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultadoBusca {
    Livro {
        slug: String,
        titulo: String,
    },
    Capitulo {
        slug: String,
        numero: u32,
        rotulo: String,
    },
    Conceito {
        slug: String,
        livro_titulo: Option<String>,
        nome: String,
        pagina_pdf: Option<u32>,
        pagina_rotulo: String,
    },
    Trecho {
        slug: String,
        capitulo: u32,
        pagina_pdf: u32,
        pagina_rotulo: String,
        texto: String,
        termo: String,
    },
}

impl ResultadoBusca {
    pub fn eh_capitulo(&self) -> bool {
        matches!(self, ResultadoBusca::Capitulo { .. })
    }

    pub fn eh_conceito(&self) -> bool {
        matches!(self, ResultadoBusca::Conceito { .. })
    }

    pub fn eh_trecho(&self) -> bool {
        matches!(self, ResultadoBusca::Trecho { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrupoBusca {
    pub titulo: &'static str,
    pub itens: Vec<ResultadoBusca>,
}

impl GrupoBusca {
    pub fn novo(titulo: &'static str, itens: Vec<ResultadoBusca>) -> Self {
        Self { titulo, itens }
    }
}

#[derive(Clone, Debug)]
pub struct BuscaGlobal {
    pub aberta: bool,
    pub texto: String,
    pub selecao: usize,
    pub grupos: Vec<GrupoBusca>,
    pub ultima_consulta: Option<String>,
    pub atualizacoes: u64,
    pub ultimo_campo: Option<Rect>,
    pub ultima_lista: Option<Rect>,
    pub acao: Option<ResultadoBusca>,
    pub foco_pendente: bool,
    pub selecionar_tudo: bool,
    pub enter_pendente: bool,
    pub navegacao_pendente: i32,
    pub scroll_lista: f32,
}

impl Default for BuscaGlobal {
    fn default() -> Self {
        Self {
            aberta: false,
            texto: String::new(),
            selecao: 0,
            grupos: Vec::new(),
            ultima_consulta: None,
            atualizacoes: 0,
            ultimo_campo: None,
            ultima_lista: None,
            acao: None,
            foco_pendente: false,
            selecionar_tudo: false,
            enter_pendente: false,
            navegacao_pendente: 0,
            scroll_lista: 0.0,
        }
    }
}

impl BuscaGlobal {
    pub fn abrir(&mut self) {
        self.aberta = true;
        self.texto.clear();
        self.selecao = 0;
        self.grupos.clear();
        self.ultima_consulta = None;
        self.ultimo_campo = None;
        self.ultima_lista = None;
        self.acao = None;
        self.foco_pendente = true;
        self.selecionar_tudo = false;
        self.enter_pendente = false;
        self.navegacao_pendente = 0;
        self.scroll_lista = 0.0;
    }

    pub fn fechar(&mut self) {
        self.aberta = false;
        self.texto.clear();
        self.selecao = 0;
        self.grupos.clear();
        self.ultima_consulta = None;
        self.ultimo_campo = None;
        self.ultima_lista = None;
        self.acao = None;
        self.foco_pendente = false;
        self.selecionar_tudo = false;
        self.enter_pendente = false;
        self.navegacao_pendente = 0;
        self.scroll_lista = 0.0;
    }

    pub fn selecionar_tudo(&mut self) {
        self.selecionar_tudo = true;
        self.foco_pendente = true;
    }

    pub fn total_itens(&self) -> usize {
        self.grupos.iter().map(|grupo| grupo.itens.len()).sum()
    }

    pub fn item(&self, indice_flat: usize) -> Option<&ResultadoBusca> {
        let mut restante = indice_flat;
        for grupo in &self.grupos {
            if restante < grupo.itens.len() {
                return grupo.itens.get(restante);
            }
            restante -= grupo.itens.len();
        }
        None
    }

    pub fn selecionar_indice(&mut self, indice: usize) {
        self.selecao = indice;
    }
}

pub fn publicar_aberta(ctx: &egui::Context, aberta: bool) {
    ctx.data_mut(|dados| dados.insert_temp(Id::new(CHAVE_ABERTA), aberta));
}

pub fn entrada_bloqueada(ctx: &egui::Context) -> bool {
    ctx.data(|dados| dados.get_temp::<bool>(Id::new(CHAVE_ABERTA)).unwrap_or(false))
}

pub fn bloquear_fundo(ctx: &egui::Context, tela: Rect) {
    egui::Area::new(Id::new("busca_global_bloqueio"))
        .fixed_pos(Pos2::ZERO)
        .order(Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(tela.size());
            let rect = Rect::from_min_size(Pos2::ZERO, tela.size());
            let _ = ui.allocate_rect(rect, Sense::click_and_drag());
        });
}

pub fn mostrar_campo(ctx: &egui::Context, busca: &mut BuscaGlobal, tela: Rect) {
    if !busca.aberta {
        return;
    }
    let Some(campo) = busca.ultimo_campo else {
        return;
    };

    let escape = ctx.input_mut(|entrada| entrada.consume_key(Modifiers::NONE, Key::Escape));
    if escape {
        busca.fechar();
        publicar_aberta(ctx, false);
        return;
    }

    let clique_fora = ctx.input(|entrada| {
        if !entrada.pointer.button_clicked(egui::PointerButton::Primary) {
            return false;
        }
        let Some(pos) = entrada.pointer.interact_pos() else {
            return false;
        };
        if campo.contains(pos) {
            return false;
        }
        if busca.ultima_lista.map_or(false, |lista| lista.contains(pos)) {
            return false;
        }
        true
    });
    if clique_fora {
        busca.fechar();
        publicar_aberta(ctx, false);
        return;
    }

    if ctx.input_mut(|entrada| entrada.consume_key(Modifiers::NONE, Key::ArrowDown)) {
        busca.navegacao_pendente += 1;
    }
    if ctx.input_mut(|entrada| entrada.consume_key(Modifiers::NONE, Key::ArrowUp)) {
        busca.navegacao_pendente -= 1;
    }
    if ctx.input_mut(|entrada| entrada.consume_key(Modifiers::NONE, Key::Enter)) {
        busca.enter_pendente = true;
    }

    let id_area = Id::new(ID_OVERLAY);
    let id_campo = Id::new(ID_CAMPO);
    if busca.foco_pendente {
        ctx.memory_mut(|memoria| memoria.request_focus(id_campo));
        busca.foco_pendente = false;
    }

    let mut pedir_foco = false;
    egui::Area::new(id_area)
        .fixed_pos(Pos2::ZERO)
        .order(Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(tela.size());
            let painter = ui.painter().clone();
            painter.rect_filled(campo, tema::RAIO_BOTAO, tema::FUNDO_VIEWPORT_PDF);
            painter.rect_stroke(
                campo,
                tema::RAIO_BOTAO,
                Stroke::new(1.0_f32, tema::ACENTO_PRIMARIO),
                StrokeKind::Inside,
            );
            let rect_edit = Rect::from_min_max(
                Pos2::new(campo.left() + 8.0, campo.top() + 2.0),
                Pos2::new(campo.right() - 8.0, campo.bottom() - 2.0),
            );
            let resposta = ui.put(
                rect_edit,
                egui::TextEdit::singleline(&mut busca.texto)
                    .id(id_campo)
                    .frame(false)
                    .margin(egui::Margin::symmetric(4, 4))
                    .font(tema::fonte_ui(13.0))
                    .text_color(tema::TEXTO_PRIMARIO)
                    .hint_text(
                        egui::RichText::new("Buscar").color(tema::TEXTO_DISCRETO),
                    )
                    .desired_width(rect_edit.width()),
            );
            if !resposta.has_focus() {
                pedir_foco = true;
            }
            if resposta.changed() {
                busca.scroll_lista = 0.0;
            }
            if busca.selecionar_tudo {
                aplicar_selecao_total(ctx, id_campo, busca.texto.chars().count());
                busca.selecionar_tudo = false;
            }
            if resposta.has_focus() {
                ctx.memory_mut(|memoria| memoria.set_focus_lock_filter(
                    id_campo,
                    egui::EventFilter {
                        tab: false,
                        horizontal_arrows: true,
                        vertical_arrows: false,
                        escape: true,
                    },
                ));
            }
        });
    if pedir_foco {
        ctx.memory_mut(|memoria| memoria.request_focus(id_campo));
    }
}

fn aplicar_selecao_total(ctx: &egui::Context, id: Id, total: usize) {
    if let Some(mut estado) = egui::text_edit::TextEditState::load(ctx, id) {
        let range = egui::text_selection::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(total),
        );
        estado.cursor.set_char_range(Some(range));
        estado.store(ctx, id);
    }
}

#[derive(Clone)]
struct GeometriaLista {
    panel: Rect,
    scroll_max: f32,
    linhas: Vec<LinhaLista>,
}

#[derive(Clone)]
struct LinhaLista {
    rect: Rect,
    grupo: usize,
    item: Option<usize>,
    indice_flat: Option<usize>,
    tipo: TipoLinha,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TipoLinha {
    Cabecalho,
    Resultado,
    SemResultado,
}

fn altura_item(item: &ResultadoBusca) -> f32 {
    match item {
        ResultadoBusca::Trecho { .. } => ALTURA_LINHA_TRECHO,
        _ => ALTURA_LINHA,
    }
}

fn montar_geometria(
    busca: &BuscaGlobal,
    campo: Rect,
    tela: Rect,
    consulta: &str,
) -> GeometriaLista {
    let topo = campo.bottom() + 4.0;
    let disponivel_altura = (tela.bottom() - 8.0 - topo).max(0.0);
    let largura = campo.width().max(LARGURA_MINIMA_LISTA);
    let direita = campo.right().min(tela.right() - 8.0);
    let esquerda = (direita - largura).max(8.0);
    let largura_efetiva = (direita - esquerda).max(1.0);
    let sem_resultado = !consulta.is_empty() && busca.total_itens() == 0;
    let mut altura_conteudo = PADDING_LISTA * 2.0;
    if sem_resultado {
        altura_conteudo += ALTURA_SEM_RESULTADO;
    } else {
        for grupo in &busca.grupos {
            altura_conteudo += ALTURA_CABECALHO_GRUPO;
            for item in &grupo.itens {
                altura_conteudo += altura_item(item);
            }
        }
    }
    let altura = altura_conteudo.min(disponivel_altura).max(0.0);
    let panel = Rect::from_min_size(
        Pos2::new(esquerda, topo),
        Vec2::new(largura_efetiva, altura),
    );
    let scroll_max = (altura_conteudo - altura).max(0.0);
    let scroll = busca.scroll_lista.clamp(0.0, scroll_max);
    let mut linhas = Vec::new();
    let mut y = panel.top() + PADDING_LISTA - scroll;
    if sem_resultado {
        linhas.push(LinhaLista {
            rect: Rect::from_min_size(
                Pos2::new(panel.left() + 4.0, y),
                Vec2::new((panel.width() - 8.0).max(0.0), ALTURA_SEM_RESULTADO),
            ),
            grupo: 0,
            item: None,
            indice_flat: None,
            tipo: TipoLinha::SemResultado,
        });
    } else {
        let mut indice_flat = 0usize;
        for (grupo_indice, grupo) in busca.grupos.iter().enumerate() {
            linhas.push(LinhaLista {
                rect: Rect::from_min_size(
                    Pos2::new(panel.left() + 4.0, y),
                    Vec2::new((panel.width() - 8.0).max(0.0), ALTURA_CABECALHO_GRUPO),
                ),
                grupo: grupo_indice,
                item: None,
                indice_flat: None,
                tipo: TipoLinha::Cabecalho,
            });
            y += ALTURA_CABECALHO_GRUPO;
            for (item_indice, item) in grupo.itens.iter().enumerate() {
                let altura = altura_item(item);
                linhas.push(LinhaLista {
                    rect: Rect::from_min_size(
                        Pos2::new(panel.left() + 4.0, y),
                        Vec2::new((panel.width() - 8.0).max(0.0), altura),
                    ),
                    grupo: grupo_indice,
                    item: Some(item_indice),
                    indice_flat: Some(indice_flat),
                    tipo: TipoLinha::Resultado,
                });
                y += altura;
                indice_flat += 1;
            }
        }
    }
    GeometriaLista {
        panel,
        scroll_max,
        linhas,
    }
}

fn truncar(
    painter: &egui::Painter,
    texto: &str,
    fonte: FontId,
    largura_max: f32,
) -> String {
    if largura_max <= 0.0 {
        return String::new();
    }
    let medir = |conteudo: &str| -> f32 {
        painter
            .layout_no_wrap(conteudo.to_owned(), fonte.clone(), Color32::WHITE)
            .size()
            .x
    };
    if medir(texto) <= largura_max {
        return texto.to_owned();
    }
    let reticencias = "…";
    if medir(reticencias) > largura_max {
        return reticencias.to_owned();
    }
    let caracteres: Vec<char> = texto.chars().collect();
    let mut melhor = reticencias.to_owned();
    for quantidade in 1..caracteres.len() {
        let mut candidato: String = caracteres[..quantidade].iter().collect();
        candidato.push('…');
        if medir(&candidato) <= largura_max {
            melhor = candidato;
        } else {
            break;
        }
    }
    melhor
}

fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(remover_acento)
        .collect::<Vec<_>>()
        .into_iter()
        .collect()
}

/// O motor corta o trecho num número fixo de letras. Tira os pedaços de palavra das
/// pontas, sem tocar no termo buscado, e marca o corte com reticências.
pub fn aparar_trecho(texto: &str, termo: &str) -> String {
    let texto = texto.trim();
    let (inicio_termo, fim_termo) = faixa_destaque(texto, termo).unwrap_or((0, texto.len()));
    let inicio = texto[..inicio_termo]
        .find(char::is_whitespace)
        .map_or(0, |posicao| posicao + 1);
    let fim = texto[fim_termo..]
        .rfind(char::is_whitespace)
        .map_or(texto.len(), |posicao| fim_termo + posicao);
    let antes = if inicio > 0 { "…" } else { "" };
    let depois = if fim < texto.len() { "…" } else { "" };
    format!("{antes}{}{depois}", texto[inicio..fim].trim())
}

/// O termo como está escrito no trecho ("decisão" para a busca "decisao"), para o
/// destaque na página encontrar a mesma palavra.
pub fn termo_no_trecho(texto: &str, termo: &str) -> String {
    faixa_destaque(texto, termo)
        .map(|(inicio, fim)| texto[inicio..fim].to_string())
        .unwrap_or_else(|| termo.to_string())
}

fn faixa_destaque(texto: &str, termo: &str) -> Option<(usize, usize)> {
    let termo_norm = normalizar(termo.trim());
    if termo_norm.is_empty() {
        return None;
    }
    let mut texto_norm = String::new();
    let mut origem: Vec<(usize, usize)> = Vec::new();
    for (inicio, caractere) in texto.char_indices() {
        let fim = inicio + caractere.len_utf8();
        for normalizado in caractere.to_lowercase().map(remover_acento) {
            let pos_inicio = texto_norm.len();
            texto_norm.push(normalizado);
            origem.push((pos_inicio, inicio));
            let _ = fim;
        }
    }
    let pos = texto_norm.find(&termo_norm)?;
    let pos_fim = pos + termo_norm.len();
    let inicio_original = origem
        .iter()
        .find(|(posicao, _)| *posicao == pos)
        .map(|(_, original)| *original)?;
    let fim_original = origem
        .iter()
        .find(|(pos, _)| *pos >= pos_fim)
        .map(|(_, original)| *original)
        .unwrap_or(texto.len());
    Some((inicio_original, fim_original.max(inicio_original)))
}

fn desenhar_trecho(
    painter: &egui::Painter,
    rect: Rect,
    texto: &str,
    termo: &str,
    cor: Color32,
) {
    let fonte = tema::fonte_ui(13.0);
    let mut job = egui::text::LayoutJob::default();
    let formato_base = egui::TextFormat {
        font_id: fonte.clone(),
        color: cor,
        ..Default::default()
    };
    let formato_destaque = egui::TextFormat {
        font_id: fonte,
        color: tema::ACENTO_TEXTO_ATIVO,
        background: tema::ACENTO_FUNDO_SUAVE,
        ..Default::default()
    };
    match faixa_destaque(texto, termo) {
        Some((inicio, fim)) if inicio < fim && texto.is_char_boundary(inicio) && texto.is_char_boundary(fim) => {
            if inicio > 0 {
                job.append(&texto[..inicio], 0.0, formato_base.clone());
            }
            job.append(&texto[inicio..fim], 0.0, formato_destaque);
            if fim < texto.len() {
                job.append(&texto[fim..], 0.0, formato_base);
            }
        }
        _ => job.append(texto, 0.0, formato_base),
    }
    job.wrap.max_width = rect.width();
    let galeria = painter.layout_job(job);
    let pos = Pos2::new(rect.left(), rect.top() + 4.0);
    painter.with_clip_rect(painter.clip_rect().intersect(rect)).galley(
        pos,
        galeria,
        cor,
    );
}

pub fn mostrar_lista(ctx: &egui::Context, busca: &mut BuscaGlobal, tela: Rect) {
    if !busca.aberta {
        return;
    }
    let Some(campo) = busca.ultimo_campo else {
        return;
    };
    let consulta = busca.texto.trim().to_string();
    if consulta.is_empty() {
        busca.ultima_lista = None;
        busca.grupos.clear();
        busca.enter_pendente = false;
        busca.navegacao_pendente = 0;
        return;
    }

    let mut geometria = montar_geometria(busca, campo, tela, &consulta);
    if busca.scroll_lista > geometria.scroll_max {
        busca.scroll_lista = geometria.scroll_max;
    }
    if busca.navegacao_pendente != 0 {
        let total = busca.total_itens();
        if total > 0 {
            let atual = busca.selecao.min(total - 1) as i32;
            let novo = (atual + busca.navegacao_pendente).clamp(0, total as i32 - 1);
            busca.selecao = novo as usize;
            // Garante que a linha selecionada fique visível.
            if let Some(linha) = geometria
                .linhas
                .iter()
                .find(|linha| linha.indice_flat == Some(busca.selecao))
            {
                if linha.rect.top() < geometria.panel.top() + PADDING_LISTA {
                    let delta = geometria.panel.top() + PADDING_LISTA - linha.rect.top();
                    busca.scroll_lista = (busca.scroll_lista - delta).max(0.0);
                } else if linha.rect.bottom() > geometria.panel.bottom() - PADDING_LISTA {
                    let delta = linha.rect.bottom() - (geometria.panel.bottom() - PADDING_LISTA);
                    busca.scroll_lista =
                        (busca.scroll_lista + delta).min(geometria.scroll_max);
                }
                geometria = montar_geometria(busca, campo, tela, &consulta);
            }
        }
        busca.navegacao_pendente = 0;
    }
    if let Some(ponteiro) = ctx.pointer_hover_pos() {
        if geometria.panel.contains(ponteiro) {
            let delta = ctx.input(|entrada| entrada.raw_scroll_delta.y);
            if delta != 0.0 {
                busca.scroll_lista =
                    (busca.scroll_lista - delta).clamp(0.0, geometria.scroll_max);
                geometria = montar_geometria(busca, campo, tela, &consulta);
            }
        }
    }
    if busca.selecao >= busca.total_itens() {
        busca.selecao = busca.total_itens().saturating_sub(1);
    }

    if busca.enter_pendente {
        busca.enter_pendente = false;
        if let Some(item) = busca.item(busca.selecao).cloned() {
            busca.acao = Some(item);
        }
    }
    let ponteiro_clique = ctx.input(|entrada| {
        if entrada.pointer.button_clicked(egui::PointerButton::Primary) {
            entrada.pointer.interact_pos()
        } else {
            None
        }
    });
    let hover_pos = ctx.pointer_hover_pos();

    let id_camada = egui::LayerId::new(Order::Foreground, Id::new(ID_OVERLAY));
    let painter = ctx.layer_painter(id_camada);
    let panel = geometria.panel;
    busca.ultima_lista = Some(panel);
    painter.rect_filled(panel, tema::RAIO_CARD, tema::FUNDO_FOLHA);
    painter.rect_stroke(
        panel,
        tema::RAIO_CARD,
        Stroke::new(1.0_f32, tema::DIVISORIA),
        StrokeKind::Inside,
    );
    let painter_lista = painter.with_clip_rect(panel);

    for linha in &geometria.linhas {
        let visivel = linha.rect.intersect(panel);
        if visivel.height() <= 0.0 {
            continue;
        }
        match linha.tipo {
            TipoLinha::Cabecalho => {
                let titulo = limpar_texto_busca(busca.grupos[linha.grupo].titulo);
                painter_lista.text(
                    Pos2::new(linha.rect.left() + 8.0, linha.rect.center().y),
                    Align2::LEFT_CENTER,
                    titulo,
                    tema::fonte_ui(12.0),
                    tema::TEXTO_DISCRETO,
                );
            }
            TipoLinha::SemResultado => {
                painter_lista.text(
                    Pos2::new(linha.rect.left() + 8.0, linha.rect.center().y),
                    Align2::LEFT_CENTER,
                    format!("Nada encontrado para “{consulta}”"),
                    tema::fonte_ui(13.0),
                    tema::TEXTO_SECUNDARIO,
                );
            }
            TipoLinha::Resultado => {
                let item_indice = linha.item.unwrap_or(0);
                let item = &busca.grupos[linha.grupo].itens[item_indice];
                let selecionado = linha.indice_flat == Some(busca.selecao);
                let hover = hover_pos.map_or(false, |pos| linha.rect.contains(pos));
                if selecionado {
                    painter_lista.rect_filled(
                        linha.rect,
                        tema::RAIO_BOTAO,
                        tema::ACENTO_FUNDO_SUAVE,
                    );
                } else if hover {
                    painter_lista.rect_filled(
                        linha.rect,
                        tema::RAIO_BOTAO,
                        tema::FUNDO_VIEWPORT_PDF,
                    );
                }
                if hover {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let cor = if selecionado {
                    tema::ACENTO_TEXTO_ATIVO
                } else {
                    tema::TEXTO_PRIMARIO
                };
                let fonte = tema::fonte_ui(13.0);
                let largura_linha = linha.rect.width();
                let direita_largura = match item {
                    ResultadoBusca::Conceito { livro_titulo: Some(_), .. } => {
                        (largura_linha * 0.38).max(80.0)
                    }
                    ResultadoBusca::Conceito { .. }
                    | ResultadoBusca::Trecho { .. } => 60.0,
                    ResultadoBusca::Livro { .. } => 0.0,
                    ResultadoBusca::Capitulo { .. } => 0.0,
                };
                let esquerda_largura =
                    (largura_linha - 24.0 - direita_largura - 8.0).max(0.0);
                match item {
                    ResultadoBusca::Livro { titulo, .. } => {
                        let titulo_limpo = limpar_texto_busca(titulo);
                        let texto =
                            truncar(&painter_lista, &titulo_limpo, fonte, esquerda_largura);
                        painter_lista.text(
                            Pos2::new(linha.rect.left() + 12.0, linha.rect.center().y),
                            Align2::LEFT_CENTER,
                            texto,
                            tema::fonte_ui(13.0),
                            cor,
                        );
                    }
                    ResultadoBusca::Capitulo { rotulo, .. } => {
                        let rotulo_limpo = limpar_texto_busca(rotulo);
                        let texto =
                            truncar(&painter_lista, &rotulo_limpo, fonte, esquerda_largura);
                        painter_lista.text(
                            Pos2::new(linha.rect.left() + 12.0, linha.rect.center().y),
                            Align2::LEFT_CENTER,
                            texto,
                            tema::fonte_ui(13.0),
                            cor,
                        );
                    }
                    ResultadoBusca::Conceito {
                        nome,
                        livro_titulo,
                        pagina_rotulo,
                        ..
                    } => {
                        let nome_limpo = limpar_texto_busca(nome);
                        let texto =
                            truncar(&painter_lista, &nome_limpo, fonte.clone(), esquerda_largura);
                        painter_lista.text(
                            Pos2::new(linha.rect.left() + 12.0, linha.rect.center().y),
                            Align2::LEFT_CENTER,
                            texto,
                            fonte.clone(),
                            cor,
                        );
                        let direita = if let Some(livro) = livro_titulo {
                            let livro_limpo = limpar_texto_busca(livro);
                            truncar(&painter_lista, &livro_limpo, fonte, direita_largura - 8.0)
                        } else {
                            limpar_texto_busca(pagina_rotulo)
                        };
                        painter_lista.text(
                            Pos2::new(linha.rect.right() - 12.0, linha.rect.center().y),
                            Align2::RIGHT_CENTER,
                            direita,
                            tema::fonte_ui(12.0),
                            tema::TEXTO_DISCRETO,
                        );
                    }
                    ResultadoBusca::Trecho {
                        texto,
                        termo,
                        pagina_rotulo,
                        ..
                    } => {
                        let texto_limpo = limpar_texto_busca(texto);
                        let termo_limpo = limpar_texto_busca(termo);
                        let pagina_limpa = limpar_texto_busca(pagina_rotulo);
                        let rect_texto = Rect::from_min_max(
                            Pos2::new(linha.rect.left() + 12.0, linha.rect.top() + 2.0),
                            Pos2::new(
                                linha.rect.left() + 12.0 + esquerda_largura,
                                linha.rect.bottom() - 2.0,
                            ),
                        );
                        desenhar_trecho(
                            &painter_lista,
                            rect_texto,
                            &texto_limpo,
                            &termo_limpo,
                            cor,
                        );
                        painter_lista.text(
                            Pos2::new(linha.rect.right() - 12.0, linha.rect.top() + 14.0),
                            Align2::RIGHT_CENTER,
                            &pagina_limpa,
                            tema::fonte_ui(12.0),
                            tema::TEXTO_DISCRETO,
                        );
                    }
                }
                if let Some(pos) = ponteiro_clique {
                    if visivel.contains(pos) && linha.rect.contains(pos) {
                        busca.selecao = linha.indice_flat.unwrap_or(0);
                        busca.acao = Some(item.clone());
                    }
                }
            }
        }
    }
}
