use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use egui::{
    Align2, Color32, Context, FontId, Id, Key, Painter, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};

use crate::modelos::{BlocoRelatorio, CitacaoPagina, Prioridade, RelatorioCapitulo};
use crate::paginas::PaginasDisponiveis;
use crate::parsers::{sanitizar_markdown, sanitizar_markdown_com_negritos};
use crate::pdf::{self, MotorPdf, OcorrenciaBusca, PaginaRenderizada, RetanguloNormalizado};
use crate::ui::chrome::{self, ConfigChrome};
use crate::ui::componentes;
use crate::ui::fixtures;
use crate::ui::leitura::{
    self, ModoLeitura, PreferenciasLeitura, Zoom, LARGURA_TEXTO_MAX,
};
use crate::ui::tema::{
    self, ACENTO_FUNDO_SUAVE, ACENTO_HOVER, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO, DIVISORIA,
    FUNDO_CHROME, FUNDO_FOLHA, FUNDO_PRINCIPAL, FUNDO_VIEWPORT_PDF, PRIORIDADE_RELATORIO,
    RAIO_BOTAO, TEXTO_DISCRETO, TEXTO_PRIMARIO, TEXTO_SECUNDARIO,
};

// Equivalente pré-multiplicado de rgba(253, 230, 138, 0.45), a cor do
// trecho sincronizado do protótipo sobre a folha branca.
const DESTAQUE_FOLHA: Color32 = Color32::from_rgba_premultiplied(114, 104, 62, 115);

pub const LARGURA_SIDEBAR: f32 = tema::LARGURA_SIDEBAR_ESTUDIO;
pub const ALTURA_CHROME: f32 = tema::ALTURA_CHROME;
pub const ALTURA_BARRA_PDF: f32 = 40.0;
pub const ALTURA_RODAPE_RELATORIO: f32 = 56.0;
pub const LARGURA_RELATORIO_1440: f32 = 640.0;
pub const LARGURA_FOLHA_PDF: f32 = 520.0;
pub const PASSO_ZOOM: u16 = 10;
pub const ZOOM_MIN: u16 = 50;
pub const ZOOM_MAX: u16 = 300;
pub const GAP_SECOES: f32 = 24.0;

const LINHA_CORPO: f32 = 22.0;
const LINHA_TITULO_SECAO: f32 = 24.0;
const LINHA_TITULO_FOLHA: f32 = 28.0;
const PADDING_RELATORIO_X: f32 = 32.0;
const PADDING_RELATORIO_Y: f32 = 24.0;
const PADDING_FOLHA_X: f32 = 40.0;
const PADDING_FOLHA_Y: f32 = 44.0;
const LARGURA_BUSCA_CHROME: f32 = 288.0;

const ABAS_ESTUDIO: [&str; 3] = ["Mapa", "Leitura", "Fixação"];
const TOOLTIP_FORA_DA_FAIXA: &str = "Página citada fora do capítulo";
static GERACAO_SCROLL_ESTUDIO: AtomicU64 = AtomicU64::new(1);

fn proxima_geracao_scroll() -> u64 {
    GERACAO_SCROLL_ESTUDIO.fetch_add(1, Ordering::Relaxed)
}

const FOLHA_TITULO: &str = "Operational vs. Structural Characteristics";
const FOLHA_PARAGRAFO_1: &str = "Architectural characteristics define the operational and structural capabilities that a system must exhibit to succeed outside its domain logic. While domain requirements express what the software does, architectural characteristics specify how well it performs, scales, and endures change over time.";
const FOLHA_PARAGRAFO_3: &str = "Consequently, architects rarely design for the maximum possible score on any single characteristic. Instead, they establish explicit trade-offs that balance availability, fault tolerance, and structural clarity against delivery constraints.";
const FOLHA_EDITORA: &str = "O'Reilly Media";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbaEstudio {
    Mapa,
    Leitura,
    Fixacao,
}

impl AbaEstudio {
    pub fn rotulo(self) -> &'static str {
        match self {
            AbaEstudio::Mapa => "Mapa",
            AbaEstudio::Leitura => "Leitura",
            AbaEstudio::Fixacao => "Fixação",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoEstudio {
    PraticarFixacao,
    IrParaFixacao,
    TrocarAba(AbaEstudio),
    SelecionarCapitulo(usize),
    SincronizarCitacao { indice: usize, pagina_pdf: u32 },
    BuscarNoPdf(String),
    AbrirLeitor,
    TrocarLivro(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestaquePdf {
    pub pagina_pdf: u32,
    pub rotulo: String,
    pub titulo: String,
    pub trecho: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitacaoEstudio {
    pub rotulo: String,
    pub pagina_impressa_inicio: Option<u32>,
    pub pagina_impressa_fim: Option<u32>,
    pub pagina_pdf_inicio: u32,
    pub pagina_pdf_fim: u32,
    pub explicita_pdf: bool,
    pub navegavel: bool,
    pub ativa: bool,
    pub sincronizada: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CelulaTabela {
    pub texto: String,
    pub citacoes: Vec<usize>,
    pub posicoes_citacoes: Vec<usize>,
    pub negritos: Vec<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabelaRelatorio {
    pub cabecalho: Vec<String>,
    pub linhas: Vec<Vec<CelulaTabela>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemRelatorio {
    pub texto: String,
    pub marcador: bool,
    pub citacoes: Vec<usize>,
    pub posicoes_citacoes: Vec<usize>,
    pub enfase_inicial: bool,
    pub mono_inicial: bool,
    pub tabela: Option<TabelaRelatorio>,
    pub tabela_inicio: bool,
    pub segmentos_cabecalho: Vec<String>,
    pub rotulo_marcador: Option<String>,
    pub recuo: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SecaoRelatorio {
    pub titulo: String,
    pub itens: Vec<ItemRelatorio>,
    pub citacoes_titulo: Vec<usize>,
    pub gap_titulo: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapituloEstudio {
    pub numero: u32,
    pub rotulo: String,
    pub prioridade: Prioridade,
    pub ativo: bool,
    pub relatorio_pronto: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeometriaEstudio {
    pub tela: Rect,
    pub chrome: Rect,
    pub sidebar: Rect,
    pub relatorio: Option<Rect>,
    pub leitor: Rect,
    pub barra_leitor: Rect,
    pub folha: Option<Rect>,
    pub abas: [Rect; 3],
    pub capitulos: Vec<Rect>,
    pub chips: Vec<Rect>,
    pub anterior: Rect,
    pub rotulo_pagina: Rect,
    pub proxima: Rect,
    pub zoom_menos: Rect,
    pub zoom_mais: Rect,
    pub botao_busca_pdf: Rect,
    pub botao_ajuste_largura: Rect,
    pub controle_modo: Rect,
    pub segmentos_modo: [Rect; 3],
    pub campo_busca_pdf: Option<Rect>,
    pub aviso_fallback: Option<Rect>,
    pub botao_praticar: Option<Rect>,
    pub link_fixacao: Option<Rect>,
    pub botao_abrir_pdf: Option<Rect>,
    pub seletor_livro: Rect,
    pub lista_livros: Option<Rect>,
    pub itens_livros: Vec<Rect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pendente {
    Sincronizar(usize),
    Anterior,
    Proxima,
    ZoomMenos,
    ZoomMais,
    AjustarLargura,
    MudarModo(ModoLeitura),
    AbrirBuscaPdf,
    FocarBuscaPdf,
    PraticarFixacao,
    IrParaFixacao,
    TrocarAba(AbaEstudio),
    SelecionarCapitulo(usize),
    AbrirLeitor,
    FocarPagina,
}

type ChaveRender = (usize, u32, u32, Option<String>);

struct CacheRender {
    chave: ChaveRender,
    pagina: PaginaRenderizada,
    textura: Option<TextureHandle>,
}

pub struct TelaEstudio {
    pub livro: String,
    pub livro_slug: String,
    pub breadcrumb: Vec<String>,
    pub texto_busca: String,
    pub abas: [&'static str; 3],
    pub aba_ativa: AbaEstudio,
    pub capitulos: Vec<CapituloEstudio>,
    pub capitulo_ativo: usize,
    pub capitulo: String,
    pub prioridade: Prioridade,
    pub prioridade_rotulo: String,
    pub secoes: Vec<SecaoRelatorio>,
    pub citacoes: Vec<CitacaoEstudio>,
    pub rodape_sincronia: String,
    pub acao_primaria: String,
    pub preferencias: PreferenciasLeitura,
    pub pagina_atual: usize,
    pub total_paginas: usize,
    pub offset_pdf: Option<i32>,
    pub busca_pdf: String,
    pub busca_pdf_aberta: bool,
    pub busca_pdf_focada: bool,
    pub resultados_busca: Vec<OcorrenciaBusca>,
    pub indice_busca: usize,
    pub modo_fallback: bool,
    pub erro_pdf: Option<String>,
    pub erro_renderizacao_pdf: Option<String>,
    pub destaque: Option<DestaquePdf>,
    pub citacao_ativa: Option<usize>,
    pub paginas: Option<PaginasDisponiveis>,
    pub pagina_editando: Option<String>,
    pub foco_pagina: bool,
    pub ultima_acao: Option<AcaoEstudio>,
    pub lateral_visivel: bool,
    pub livros: Vec<(String, String)>,
    pub seletor_livro_aberto: bool,
    pub scroll_lista_livros: f32,
    pub ultimo_topo: chrome::RespostaTopo,
    origem_fixture: bool,
    cabecalho_pagina: String,
    folha_destaque_texto: String,
    termo_busca_ativo: Option<String>,
    consulta_busca_executada: Option<String>,
    motor: Option<Arc<dyn MotorPdf>>,
    render_cache: Option<CacheRender>,
    chave_erro_renderizacao: Option<ChaveRender>,
    pendente_resize: Option<(ChaveRender, f64)>,
    largura_leitura_atual: f32,
    ultima_geometria: GeometriaEstudio,
    scroll_relatorio_geracao: u64,
    scroll_pdf_geracao: u64,
}

impl std::fmt::Debug for TelaEstudio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelaEstudio")
            .field("livro", &self.livro)
            .field("capitulo", &self.capitulo)
            .field("aba_ativa", &self.aba_ativa)
            .field("pagina_atual", &self.pagina_atual)
            .field("total_paginas", &self.total_paginas)
            .field("preferencias", &self.preferencias)
            .field("modo_fallback", &self.modo_fallback)
            .finish()
    }
}

fn rect_vazio() -> Rect {
    Rect::from_min_size(Pos2::ZERO, Vec2::ZERO)
}

fn rotulo_prioridade(prioridade: &Prioridade) -> &'static str {
    match prioridade {
        Prioridade::LerNoOriginal => "Ler no original",
        Prioridade::SoRelatorio => "Só relatório",
        Prioridade::Referencia => "Referência",
    }
}

fn numeros_no_texto(texto: &str) -> Vec<u32> {
    let mut numeros = Vec::new();
    let mut atual = String::new();
    for caractere in texto.chars() {
        if caractere.is_ascii_digit() {
            atual.push(caractere);
        } else if !atual.is_empty() {
            if let Ok(numero) = atual.parse::<u32>() {
                numeros.push(numero);
            }
            atual.clear();
        }
    }
    if !atual.is_empty() {
        if let Ok(numero) = atual.parse::<u32>() {
            numeros.push(numero);
        }
    }
    numeros
}

fn interpretar_rotulo(
    rotulo: &str,
    offset: i32,
) -> (Option<u32>, Option<u32>, u32, u32, bool) {
    let numeros = numeros_no_texto(rotulo);
    let inicio = *numeros.first().unwrap_or(&1);
    let fim = *numeros.get(1).unwrap_or(&inicio);
    let explicita_pdf = rotulo.to_lowercase().contains("pdf");
    if explicita_pdf {
        let pdf_inicio = inicio.max(1);
        let pdf_fim = fim.max(pdf_inicio);
        (None, None, pdf_inicio, pdf_fim, true)
    } else {
        let pdf_inicio = (inicio as i64 + offset as i64).max(1) as u32;
        let pdf_fim = (fim as i64 + offset as i64).max(pdf_inicio as i64) as u32;
        (Some(inicio), Some(fim), pdf_inicio, pdf_fim, false)
    }
}

fn citacao_de_modelo(citacao: &CitacaoPagina, offset: Option<i32>) -> CitacaoEstudio {
    let rotulo = if citacao.texto_original.trim().is_empty() {
        if citacao.explicita_pdf {
            match (citacao.pagina_pdf_inicio, citacao.pagina_pdf_fim) {
                (Some(inicio), Some(fim)) if inicio != fim => format!("PDF {inicio}–{fim}"),
                (Some(inicio), _) => format!("PDF {inicio}"),
                _ => "PDF ?".to_string(),
            }
        } else if let Some(impressa) = citacao.pagina_impressa_inicio {
            let fim = citacao.pagina_impressa_fim.unwrap_or(impressa);
            if impressa == fim {
                format!("p. {impressa}")
            } else {
                format!("p. {impressa}–{fim}")
            }
        } else {
            "p. ?".to_string()
        }
    } else {
        citacao.texto_original.trim().to_string()
    };

    if citacao.explicita_pdf {
        let pdf_inicio = citacao.pagina_pdf_inicio.filter(|pagina| *pagina > 0);
        let pdf_fim = citacao
            .pagina_pdf_fim
            .filter(|pagina| *pagina > 0)
            .or(pdf_inicio);
        let navegavel = pdf_inicio.is_some();
        return CitacaoEstudio {
            rotulo,
            pagina_impressa_inicio: citacao.pagina_impressa_inicio,
            pagina_impressa_fim: citacao.pagina_impressa_fim,
            pagina_pdf_inicio: pdf_inicio.unwrap_or(0),
            pagina_pdf_fim: pdf_fim.unwrap_or(0),
            explicita_pdf: true,
            navegavel,
            ativa: false,
            sincronizada: false,
        };
    }

    // Sem offset conhecido, nenhuma citação de página impressa é navegável.
    if offset.is_none() {
        return CitacaoEstudio {
            rotulo,
            pagina_impressa_inicio: citacao.pagina_impressa_inicio,
            pagina_impressa_fim: citacao.pagina_impressa_fim,
            pagina_pdf_inicio: 0,
            pagina_pdf_fim: 0,
            explicita_pdf: false,
            navegavel: false,
            ativa: false,
            sincronizada: false,
        };
    }

    // Citações com página PDF já resolvida pelo parser usam-na diretamente.
    if let Some(pdf_inicio) = citacao.pagina_pdf_inicio.filter(|pagina| *pagina > 0) {
        let pdf_fim = citacao
            .pagina_pdf_fim
            .filter(|pagina| *pagina >= pdf_inicio)
            .unwrap_or(pdf_inicio);
        return CitacaoEstudio {
            rotulo,
            pagina_impressa_inicio: citacao.pagina_impressa_inicio,
            pagina_impressa_fim: citacao.pagina_impressa_fim,
            pagina_pdf_inicio: pdf_inicio,
            pagina_pdf_fim: pdf_fim,
            explicita_pdf: false,
            navegavel: true,
            ativa: false,
            sincronizada: false,
        };
    }

    if let (Some(impressa), Some(offset)) = (citacao.pagina_impressa_inicio, offset) {
        let impressa_fim = citacao.pagina_impressa_fim.unwrap_or(impressa);
        let pdf_inicio = (impressa as i64 + offset as i64).max(1) as u32;
        let pdf_fim = (impressa_fim as i64 + offset as i64).max(pdf_inicio as i64) as u32;
        return CitacaoEstudio {
            rotulo,
            pagina_impressa_inicio: citacao.pagina_impressa_inicio,
            pagina_impressa_fim: citacao.pagina_impressa_fim,
            pagina_pdf_inicio: pdf_inicio,
            pagina_pdf_fim: pdf_fim,
            explicita_pdf: false,
            navegavel: true,
            ativa: false,
            sincronizada: false,
        };
    }

    // Offset desconhecido: mantém o rótulo impresso visível, mas sem destino.
    CitacaoEstudio {
        rotulo,
        pagina_impressa_inicio: citacao.pagina_impressa_inicio,
        pagina_impressa_fim: citacao.pagina_impressa_fim,
        pagina_pdf_inicio: 0,
        pagina_pdf_fim: 0,
        explicita_pdf: false,
        navegavel: false,
        ativa: false,
        sincronizada: false,
    }
}

fn limpar_inline_relatorio(texto: &str) -> String {
    sanitizar_markdown(texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const MARCA_CITACAO_INLINE: char = '\u{FFFC}';

#[derive(Clone, Default)]
struct TextoInline {
    texto: String,
    posicoes: Vec<(usize, usize)>,
    negritos: Vec<(usize, usize)>,
}

fn candidatas_das_citacoes(
    citacoes: &[CitacaoEstudio],
    indices: &[usize],
) -> Vec<(String, usize)> {
    indices
        .iter()
        .filter_map(|&indice| {
            citacoes
                .get(indice)
                .map(|citacao| (citacao.rotulo.clone(), indice))
        })
        .collect()
}

fn inserir_marcadores_citacoes(
    texto: &str,
    candidatas: &[(String, usize)],
    consumidas: &mut [bool],
) -> (String, Vec<usize>) {
    struct Achada {
        inicio: usize,
        fim: usize,
        candidata: usize,
    }

    let mut achadas: Vec<Achada> = Vec::new();
    for (indice, (rotulo, _)) in candidatas.iter().enumerate() {
        if consumidas.get(indice).copied().unwrap_or(false) {
            continue;
        }
        let rotulo = rotulo.trim();
        if rotulo.is_empty() {
            continue;
        }
        if let Some(inicio) = texto.find(rotulo) {
            achadas.push(Achada {
                inicio,
                fim: inicio + rotulo.len(),
                candidata: indice,
            });
        }
    }
    achadas.sort_by(|a, b| {
        a.inicio
            .cmp(&b.inicio)
            .then_with(|| (b.fim - b.inicio).cmp(&(a.fim - a.inicio)))
    });

    let bytes = texto.as_bytes();
    let mut bruto = String::with_capacity(texto.len());
    let mut marcadores = Vec::new();
    let mut cursor = 0usize;
    for achada in achadas {
        if achada.inicio < cursor || consumidas.get(achada.candidata).copied().unwrap_or(true) {
            continue;
        }
        let mut esquerda = achada.inicio;
        while esquerda > 0 && bytes[esquerda - 1].is_ascii_whitespace() {
            esquerda -= 1;
        }
        let mut direita = achada.fim;
        while direita < bytes.len() && bytes[direita].is_ascii_whitespace() {
            direita += 1;
        }
        let entre_parenteses = esquerda > 0
            && bytes[esquerda - 1] == b'('
            && direita < bytes.len()
            && bytes[direita] == b')';
        let corte_inicio = if entre_parenteses {
            esquerda - 1
        } else {
            achada.inicio
        };
        let corte_fim = if entre_parenteses {
            direita + 1
        } else {
            achada.fim
        };
        if corte_inicio < cursor {
            continue;
        }
        bruto.push_str(&texto[cursor..corte_inicio]);
        bruto.push(MARCA_CITACAO_INLINE);
        marcadores.push(candidatas[achada.candidata].1);
        consumidas[achada.candidata] = true;
        cursor = corte_fim;
    }
    bruto.push_str(&texto[cursor..]);
    (bruto, marcadores)
}

fn eh_pontuacao_fechamento(caractere: char) -> bool {
    matches!(caractere, ',' | '.' | ';' | ':' | '?' | '!' | ')' | ']' | '}' | '…')
}

fn finalizar_texto_inline(
    bruto: &str,
    negritos_bruto: &[(usize, usize)],
    marcadores: &[usize],
) -> TextoInline {
    let mut mapa = vec![0usize; bruto.len() + 1];
    let mut texto = String::with_capacity(bruto.len());
    let mut posicoes = Vec::new();
    let mut pendente_espaco = false;
    let mut indice_marcador = 0usize;
    for (indice_byte, caractere) in bruto.char_indices() {
        mapa[indice_byte] = texto.len();
        if caractere == MARCA_CITACAO_INLINE {
            if let Some(&indice_citacao) = marcadores.get(indice_marcador) {
                posicoes.push((texto.len(), indice_citacao));
            }
            indice_marcador += 1;
            pendente_espaco = false;
            continue;
        }
        if caractere.is_whitespace() {
            pendente_espaco = !texto.is_empty();
            continue;
        }
        if pendente_espaco && !texto.is_empty() && !eh_pontuacao_fechamento(caractere) {
            texto.push(' ');
        }
        pendente_espaco = false;
        texto.push(caractere);
    }
    mapa[bruto.len()] = texto.len();

    let mut negritos = Vec::new();
    for &(inicio, fim) in negritos_bruto {
        let inicio = inicio.min(bruto.len());
        let fim = fim.min(bruto.len());
        let inicio_final = *mapa.get(inicio).unwrap_or(&texto.len());
        let fim_final = *mapa.get(fim).unwrap_or(&texto.len());
        if fim_final > inicio_final {
            negritos.push((inicio_final, fim_final));
        }
    }
    TextoInline {
        texto,
        posicoes,
        negritos,
    }
}

fn montar_texto_inline(
    texto_original: &str,
    candidatas: &[(String, usize)],
    consumidas: &mut [bool],
) -> TextoInline {
    let (bruto, marcadores) = inserir_marcadores_citacoes(texto_original, candidatas, consumidas);
    let (sanitizado, negritos_bruto) = sanitizar_markdown_com_negritos(&bruto);
    finalizar_texto_inline(&sanitizado, &negritos_bruto, &marcadores)
}

fn ajustar_celula_inline(mut inline: TextoInline) -> TextoInline {
    let texto = inline.texto.as_str();
    let inicio = texto
        .char_indices()
        .find(|(_, c)| !matches!(c, ',' | ';' | ':' | '-' | '–' | '—'))
        .map(|(i, _)| i)
        .unwrap_or(texto.len());
    let fim = texto
        .char_indices()
        .rev()
        .find(|(_, c)| !matches!(c, ',' | ';' | ':' | '-' | '–' | '—'))
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(inicio)
        .max(inicio);
    if inicio == 0 && fim == texto.len() {
        return inline;
    }
    let novo_texto = texto[inicio..fim].to_string();
    let comprimento = novo_texto.len();
    let ajustar = |posicao: usize| posicao.saturating_sub(inicio).min(comprimento);
    inline.posicoes = inline
        .posicoes
        .into_iter()
        .map(|(posicao, indice)| (ajustar(posicao), indice))
        .collect();
    inline.negritos = inline
        .negritos
        .into_iter()
        .filter_map(|(a, b)| {
            let a = ajustar(a);
            let b = ajustar(b);
            (b > a).then_some((a, b))
        })
        .collect();
    inline.texto = novo_texto;
    inline
}

fn capitalizar_primeira(texto: &str) -> String {
    let mut caracteres = texto.chars();
    match caracteres.next() {
        Some(primeiro) => {
            let mut saida = primeiro.to_uppercase().collect::<String>();
            saida.push_str(caracteres.as_str());
            saida
        }
        None => String::new(),
    }
}

fn separar_cabecalho_relatorio(texto: &str) -> (Vec<String>, Option<String>) {
    let posicao_como = texto
        .find("Como usar")
        .or_else(|| texto.find("como usar"));
    let (meta_bruta, como_usar) = match posicao_como {
        Some(posicao) => (&texto[..posicao], Some(texto[posicao..].trim().to_string())),
        None => (texto, None),
    };

    let mut itens = Vec::new();
    for segmento in meta_bruta.split('·') {
        let segmento = segmento.trim();
        if segmento.is_empty() {
            continue;
        }
        let minusculo = segmento.to_lowercase();
        if segmento.contains('🔴')
            || segmento.contains('🟡')
            || segmento.contains('⚪')
            || segmento.contains('✅')
            || segmento.contains('❌')
        {
            continue;
        }
        if minusculo.starts_with("essencial")
            || minusculo.starts_with("só relatório")
            || minusculo.starts_with("so relatorio")
            || minusculo.starts_with("somente relatório")
            || minusculo.starts_with("referência")
            || minusculo.starts_with("referencia")
            || minusculo.starts_with("ler no original")
            || minusculo == "relatório"
            || minusculo == "relatorio"
        {
            continue;
        }
        if minusculo.contains("página")
            || minusculo.contains("pagina")
            || minusculo.contains("pdf")
            || minusculo.starts_with("p.")
            || minusculo.starts_with("pp.")
            || minusculo.starts_with("pág")
            || minusculo.starts_with("pag")
        {
            continue;
        }
        let normalizado = if let Some(dois_pontos) = segmento.find(':') {
            let rotulo = minusculo[..dois_pontos].trim();
            let valor = segmento[dois_pontos..].trim();
            if rotulo.contains("leitura do original") {
                format!("Leitura do original{valor}")
            } else if rotulo.contains("relatório") || rotulo.contains("relatorio") {
                format!("Relatório{valor}")
            } else {
                capitalizar_primeira(segmento)
            }
        } else {
            capitalizar_primeira(segmento)
        };
        itens.push(normalizado);
    }
    (itens, como_usar)
}

fn geometria_base(
    tela: Rect,
    preferencias: PreferenciasLeitura,
    quantidade_capitulos: usize,
    lateral_visivel: bool,
) -> GeometriaEstudio {
    let chrome = Rect::from_min_size(Pos2::new(tela.left(), tela.top()), Vec2::new(tela.width(), ALTURA_CHROME));
    let largura_sidebar = if lateral_visivel { LARGURA_SIDEBAR } else { 0.0 };
    let sidebar = Rect::from_min_max(
        Pos2::new(tela.left(), chrome.bottom()),
        Pos2::new(tela.left() + largura_sidebar, tela.bottom()),
    );
    let area_leitura = Rect::from_min_max(
        Pos2::new(sidebar.right(), chrome.bottom()),
        Pos2::new(tela.right(), tela.bottom()),
    );

    let largura_relatorio = match preferencias.modo {
        ModoLeitura::Texto => area_leitura.width(),
        ModoLeitura::Pdf => 0.0,
        ModoLeitura::Hibrido => {
            let minimo_leitor = 380.0_f32.min(area_leitura.width() * 0.5);
            LARGURA_RELATORIO_1440
                .min((area_leitura.width() - minimo_leitor).max(280.0))
        }
    };
    let relatorio = if matches!(preferencias.modo, ModoLeitura::Pdf) {
        None
    } else {
        Some(Rect::from_min_max(
            area_leitura.min,
            Pos2::new(area_leitura.left() + largura_relatorio, area_leitura.bottom()),
        ))
    };
    let leitor = if matches!(preferencias.modo, ModoLeitura::Hibrido) {
        Rect::from_min_max(
            Pos2::new(
                relatorio.map(|rect| rect.right()).unwrap_or(sidebar.right()),
                chrome.bottom(),
            ),
            tela.max,
        )
    } else {
        area_leitura
    };
    let barra_leitor = Rect::from_min_size(
        Pos2::new(leitor.left(), leitor.top()),
        Vec2::new(leitor.width(), ALTURA_BARRA_PDF),
    );

    // Sidebar: seletor, abas segmentadas e lista de capítulos.
    let inner_x = sidebar.left() + 8.0;
    let inner_top = sidebar.top() + 12.0;
    let inner_width = LARGURA_SIDEBAR - 16.0;
    let (selector, abas, capitulos) = if lateral_visivel {
        let selector = Rect::from_min_size(Pos2::new(inner_x, inner_top), Vec2::new(inner_width, 28.0));
        let tabs_track = Rect::from_min_size(
            Pos2::new(inner_x, selector.bottom() + 16.0),
            Vec2::new(inner_width, 32.0),
        );
        let padding_abas = 3.0;
        let largura_aba = (tabs_track.width() - padding_abas * 2.0) / 3.0;
        let abas = [
            Rect::from_min_size(
                Pos2::new(tabs_track.left() + padding_abas, tabs_track.top() + padding_abas),
                Vec2::new(largura_aba, 26.0),
            ),
            Rect::from_min_size(
                Pos2::new(
                    tabs_track.left() + padding_abas + largura_aba,
                    tabs_track.top() + padding_abas,
                ),
                Vec2::new(largura_aba, 26.0),
            ),
            Rect::from_min_size(
                Pos2::new(
                    tabs_track.left() + padding_abas + largura_aba * 2.0,
                    tabs_track.top() + padding_abas,
                ),
                Vec2::new(largura_aba, 26.0),
            ),
        ];
        let mut capitulos = Vec::with_capacity(quantidade_capitulos);
        for indice in 0..quantidade_capitulos {
            capitulos.push(Rect::from_min_size(
                Pos2::new(
                    inner_x,
                    tabs_track.bottom() + 16.0 + indice as f32 * 32.0,
                ),
                Vec2::new(inner_width, 30.0),
            ));
        }
        (selector, abas, capitulos)
    } else {
        (
            Rect::ZERO,
            [Rect::ZERO; 3],
            (0..quantidade_capitulos).map(|_| Rect::ZERO).collect(),
        )
    };

    let compacto = tela.width() < leitura::LIMITE_CONTROLE_MODO_COMPACTO;
    let controle_modo = leitura::rect_controle(tela, ALTURA_CHROME, compacto);
    let segmentos_modo = leitura::segmentos_controle(controle_modo);
    let folha_largura = preferencias.largura_folha(leitor.width(), 595.0);
    let folha_altura = folha_largura * 842.0 / 595.0;
    let folha_esquerda = if folha_largura + 48.0 > leitor.width() {
        leitor.left() + 24.0
    } else {
        leitor.center().x - folha_largura / 2.0
    };
    let folha_top = barra_leitor.bottom() + 24.0;
    let folha = if matches!(preferencias.modo, ModoLeitura::Texto) {
        None
    } else {
        Some(Rect::from_min_size(
            Pos2::new(folha_esquerda, folha_top),
            Vec2::new(folha_largura, folha_altura),
        ))
    };

    // Aproximação dos controles da barra do leitor; o desenho refina com
    // larguras reais das fontes.
    let barra_y = barra_leitor.top() + 6.0;
    let anterior = Rect::from_min_size(Pos2::new(leitor.left() + 16.0, barra_y), Vec2::splat(28.0));
    let proxima = Rect::from_min_size(Pos2::new(anterior.right() + 68.0, barra_y), Vec2::splat(28.0));
    let botao_ajuste_largura =
        Rect::from_min_size(Pos2::new(controle_modo.left() - 8.0 - 28.0, barra_y), Vec2::splat(28.0));
    let botao_busca_pdf = Rect::from_min_size(
        Pos2::new(botao_ajuste_largura.left() - 4.0 - 28.0, barra_y),
        Vec2::splat(28.0),
    );
    let centro_zona = (proxima.right() + botao_busca_pdf.left()) / 2.0;
    let largura_zoom = 98.0;
    let zoom_menos = Rect::from_min_size(
        Pos2::new(centro_zona - largura_zoom / 2.0, barra_y),
        Vec2::splat(28.0),
    );
    let zoom_mais = Rect::from_min_size(
        Pos2::new(zoom_menos.right() + 42.0, barra_y),
        Vec2::splat(28.0),
    );

    GeometriaEstudio {
        tela,
        chrome,
        sidebar,
        relatorio,
        leitor,
        barra_leitor,
        folha,
        abas,
        capitulos,
        chips: Vec::new(),
        anterior,
        rotulo_pagina: rect_vazio(),
        proxima,
        zoom_menos,
        zoom_mais,
        botao_busca_pdf,
        botao_ajuste_largura,
        controle_modo,
        segmentos_modo,
        campo_busca_pdf: None,
        aviso_fallback: None,
        botao_praticar: None,
        link_fixacao: None,
        botao_abrir_pdf: None,
        seletor_livro: selector,
        lista_livros: None,
        itens_livros: Vec::new(),
    }
}

pub fn geometria_1440() -> GeometriaEstudio {
    let tela = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0));
    geometria_base(tela, PreferenciasLeitura::default(), 8, true)
}

impl TelaEstudio {
    pub fn geometria_1440() -> GeometriaEstudio {
        crate::ui::telas::estudio::geometria_1440()
    }

    pub fn da_fixture() -> Self {
        let fixture = fixtures::estudio_pdf();
        let mapa = fixtures::mapa_livro();
        let offset_pdf = mapa.offset_pdf;

        let citacoes: Vec<CitacaoEstudio> = fixture
            .citacoes
            .iter()
            .map(|citacao| {
                let (pagina_impressa_inicio, pagina_impressa_fim, pdf_inicio, pdf_fim, explicita_pdf) =
                    interpretar_rotulo(citacao.rotulo, offset_pdf);
                CitacaoEstudio {
                    rotulo: citacao.rotulo.to_string(),
                    pagina_impressa_inicio,
                    pagina_impressa_fim,
                    pagina_pdf_inicio: pdf_inicio,
                    pagina_pdf_fim: pdf_fim,
                    explicita_pdf,
                    navegavel: true,
                    ativa: citacao.ativa,
                    sincronizada: citacao.sincronizada,
                }
            })
            .collect();

        let secoes: Vec<SecaoRelatorio> = fixture
            .secoes
            .iter()
            .enumerate()
            .map(|(indice_secao, secao)| {
                let quantidade_itens = secao.itens.len();
                let itens = secao
                    .itens
                    .iter()
                    .enumerate()
                    .map(|(indice_item, texto)| {
                        let citacoes_item = if indice_item + 1 == quantidade_itens {
                            fixture
                                .citacoes
                                .iter()
                                .enumerate()
                                .filter(|(_, citacao)| secao.citacoes.contains(&citacao.rotulo))
                                .map(|(indice, _)| indice)
                                .collect()
                        } else {
                            Vec::new()
                        };
                        ItemRelatorio {
                            texto: texto.to_string(),
                            marcador: indice_secao > 0,
                            posicoes_citacoes: vec![usize::MAX; citacoes_item.len()],
                            citacoes: citacoes_item,
                            enfase_inicial: indice_secao == 1 && indice_item < 2,
                            mono_inicial: indice_secao == 2,
                            tabela: None,
                            tabela_inicio: false,
                            segmentos_cabecalho: Vec::new(),
                            rotulo_marcador: None,
                            recuo: 0.0,
                        }
                    })
                    .collect();
                SecaoRelatorio {
                    titulo: secao.titulo.to_string(),
                    itens,
                    citacoes_titulo: Vec::new(),
                    gap_titulo: if indice_secao == 0 { 4.0 } else { 8.0 },
                }
            })
            .collect();

        let capitulos: Vec<CapituloEstudio> = mapa
            .capitulos
            .iter()
            .map(|capitulo| CapituloEstudio {
                numero: capitulo.numero,
                rotulo: capitulo.rotulo.to_string(),
                prioridade: capitulo.prioridade.clone(),
                ativo: capitulo.selecionado,
                relatorio_pronto: capitulo.estado == "Relatório pronto",
            })
            .collect();
        let capitulo_ativo = mapa
            .capitulos
            .iter()
            .position(|capitulo| capitulo.selecionado)
            .unwrap_or(3);

        let citacao_ativa = citacoes.iter().position(|citacao| citacao.ativa);
        let destaque = citacao_ativa.and_then(|indice| citacoes.get(indice)).map(|citacao| DestaquePdf {
            pagina_pdf: fixture.pdf.pagina_atual,
            rotulo: citacao.rotulo.clone(),
            titulo: fixture.pdf.destaque_titulo.to_string(),
            trecho: Some(fixture.pdf.destaque_texto.to_string()),
        });

        let tela = Self {
            livro: fixture.livro.to_string(),
            livro_slug: "fundamentals-of-software-architecture".to_string(),
            breadcrumb: fixture
                .breadcrumb
                .iter()
                .map(|item| item.to_string())
                .collect(),
            texto_busca: fixture.texto_busca.to_string(),
            abas: ABAS_ESTUDIO,
            aba_ativa: AbaEstudio::Leitura,
            capitulos,
            capitulo_ativo,
            capitulo: fixture.capitulo.to_string(),
            prioridade: fixture.prioridade.clone(),
            prioridade_rotulo: fixture.prioridade_rotulo.to_string(),
            secoes,
            citacoes,
            rodape_sincronia: fixture.rodape_sincronia.to_string(),
            acao_primaria: fixture.acao_primaria.to_string(),
            preferencias: PreferenciasLeitura::default(),
            pagina_atual: fixture.pdf.pagina_atual as usize,
            total_paginas: fixture.pdf.total_paginas as usize,
            offset_pdf: Some(offset_pdf),
            busca_pdf: String::new(),
            busca_pdf_aberta: false,
            busca_pdf_focada: false,
            resultados_busca: Vec::new(),
            indice_busca: 0,
            modo_fallback: false,
            erro_pdf: None,
            erro_renderizacao_pdf: None,
            destaque,
            citacao_ativa,
            paginas: None,
            pagina_editando: None,
            foco_pagina: false,
            ultima_acao: None,
            lateral_visivel: true,
            livros: Vec::new(),
            seletor_livro_aberto: false,
            scroll_lista_livros: 0.0,
            ultimo_topo: chrome::RespostaTopo::default(),
            origem_fixture: true,
            cabecalho_pagina: fixture.pdf.cabecalho_pagina.to_string(),
            folha_destaque_texto: fixture.pdf.destaque_texto.to_string(),
            termo_busca_ativo: None,
            consulta_busca_executada: None,
            motor: None,
            render_cache: None,
            chave_erro_renderizacao: None,
            pendente_resize: None,
            largura_leitura_atual: 580.0,
            ultima_geometria: geometria_base(
                Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0)),
                PreferenciasLeitura::default(),
                mapa.capitulos.len(),
                true,
            ),
            scroll_relatorio_geracao: proxima_geracao_scroll(),
            scroll_pdf_geracao: proxima_geracao_scroll(),
        };
        let mut tela = tela;
        tela.ultima_geometria.capitulos = geometria_base(
            Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0)),
            PreferenciasLeitura::default(),
            tela.capitulos.len(),
            true,
        )
        .capitulos;
        tela
    }

    pub fn de_relatorio(livro: impl Into<String>, relatorio: &RelatorioCapitulo) -> Self {
        let livro = sanitizar_markdown(&livro.into())
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let titulo = if relatorio.titulo.trim().is_empty() {
            "Capítulo sem título".to_string()
        } else {
            sanitizar_markdown(relatorio.titulo.trim())
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let prioridade = relatorio
            .prioridade
            .clone()
            .unwrap_or(Prioridade::LerNoOriginal);
        let offset_pdf = relatorio.offset_pdf;

        let mut citacoes: Vec<CitacaoEstudio> = Vec::new();
        let mut secoes: Vec<SecaoRelatorio> = Vec::new();
        let mut secao_atual: Option<SecaoRelatorio> = None;

        fn converter_citacoes(
            origem: &[CitacaoPagina],
            offset: Option<i32>,
            destino: &mut Vec<CitacaoEstudio>,
        ) -> Vec<String> {
            let mut rotulos = Vec::new();
            for citacao in origem {
                let convertida = citacao_de_modelo(citacao, offset);
                rotulos.push(convertida.rotulo.clone());
                destino.push(convertida);
            }
            rotulos
        }

        let mut primeiro_bloco = true;
        for bloco in &relatorio.blocos {
            match bloco {
                BlocoRelatorio::Heading {
                    nivel,
                    texto,
                    citacoes: cits,
                } => {
                    if *nivel <= 1 {
                        continue;
                    }
                    primeiro_bloco = false;
                    if let Some(secao) = secao_atual.take() {
                        if !secao.titulo.is_empty() || !secao.itens.is_empty() {
                            secoes.push(secao);
                        }
                    }
                    let inicio = citacoes.len();
                    let _rotulos = converter_citacoes(cits, offset_pdf, &mut citacoes);
                    let indices: Vec<usize> = (inicio..citacoes.len()).collect();
                    let candidatas = candidatas_das_citacoes(&citacoes, &indices);
                    let mut consumidas = vec![false; candidatas.len()];
                    let inline = montar_texto_inline(texto, &candidatas, &mut consumidas);
                    secao_atual = Some(SecaoRelatorio {
                        titulo: inline.texto,
                        itens: Vec::new(),
                        citacoes_titulo: indices,
                        gap_titulo: 8.0,
                    });
                }
                BlocoRelatorio::Paragrafo {
                    texto,
                    citacoes: cits,
                } => {
                    primeiro_bloco = false;
                    let inicio = citacoes.len();
                    let _rotulos = converter_citacoes(cits, offset_pdf, &mut citacoes);
                    let indices: Vec<usize> = (inicio..citacoes.len()).collect();
                    let candidatas = candidatas_das_citacoes(&citacoes, &indices);
                    let mut consumidas = vec![false; candidatas.len()];
                    let inline = montar_texto_inline(texto, &candidatas, &mut consumidas);
                    let mut citacoes_item: Vec<usize> = inline
                        .posicoes
                        .iter()
                        .map(|(_, indice)| *indice)
                        .collect();
                    let mut posicoes_item: Vec<usize> = inline
                        .posicoes
                        .iter()
                        .map(|(posicao, _)| *posicao)
                        .collect();
                    for indice in indices {
                        if !citacoes_item.contains(&indice) {
                            citacoes_item.push(indice);
                            posicoes_item.push(usize::MAX);
                        }
                    }
                    let secao = secao_atual.get_or_insert_with(|| SecaoRelatorio {
                        titulo: String::new(),
                        itens: Vec::new(),
                        citacoes_titulo: Vec::new(),
                        gap_titulo: 8.0,
                    });
                    secao.itens.push(ItemRelatorio {
                        texto: inline.texto,
                        marcador: false,
                        citacoes: citacoes_item,
                        posicoes_citacoes: posicoes_item,
                        enfase_inicial: false,
                        mono_inicial: false,
                        tabela: None,
                        tabela_inicio: false,
                        segmentos_cabecalho: Vec::new(),
                        rotulo_marcador: None,
                        recuo: 0.0,
                    });
                }
                BlocoRelatorio::Lista {
                    ordenada,
                    itens,
                    citacoes: cits,
                } => {
                    primeiro_bloco = false;
                    let inicio = citacoes.len();
                    let _rotulos = converter_citacoes(cits, offset_pdf, &mut citacoes);
                    let indices: Vec<usize> = (inicio..citacoes.len()).collect();
                    let candidatas = candidatas_das_citacoes(&citacoes, &indices);
                    let mut consumidas = vec![false; candidatas.len()];
                    let secao = secao_atual.get_or_insert_with(|| SecaoRelatorio {
                        titulo: String::new(),
                        itens: Vec::new(),
                        citacoes_titulo: Vec::new(),
                        gap_titulo: 8.0,
                    });
                    let inicio_itens = secao.itens.len();
                    let mut numero_item = 1usize;
                    for item in itens {
                        let mut partes: Vec<(String, bool)> = Vec::new();
                        let mut principal = String::new();
                        for linha in item.lines() {
                            let limpa = linha.trim_start();
                            if let Some(resto) = limpa
                                .strip_prefix("- ")
                                .or_else(|| limpa.strip_prefix("• "))
                            {
                                if !principal.trim().is_empty() {
                                    partes.push((std::mem::take(&mut principal), false));
                                }
                                partes.push((resto.trim().to_string(), true));
                            } else if principal.trim().is_empty() {
                                principal.push_str(linha.trim());
                            } else {
                                principal.push(' ');
                                principal.push_str(linha.trim());
                            }
                        }
                        if !principal.trim().is_empty() {
                            partes.push((principal, false));
                        }
                        if partes.is_empty() {
                            partes.push((String::new(), false));
                        }
                        for (texto_parte, subitem) in partes {
                            let inline = montar_texto_inline(
                                &texto_parte,
                                &candidatas,
                                &mut consumidas,
                            );
                            if inline.texto.trim().is_empty() && inline.posicoes.is_empty()
                            {
                                continue;
                            }
                            let rotulo_marcador = if *ordenada && !subitem {
                                let rotulo = format!("{numero_item}.");
                                numero_item += 1;
                                Some(rotulo)
                            } else {
                                None
                            };
                            let citacoes_item: Vec<usize> = inline
                                .posicoes
                                .iter()
                                .map(|(_, indice)| *indice)
                                .collect();
                            let posicoes_item: Vec<usize> = inline
                                .posicoes
                                .iter()
                                .map(|(posicao, _)| *posicao)
                                .collect();
                            secao.itens.push(ItemRelatorio {
                                texto: inline.texto,
                                marcador: true,
                                citacoes: citacoes_item,
                                posicoes_citacoes: posicoes_item,
                                enfase_inicial: false,
                                mono_inicial: false,
                                tabela: None,
                                tabela_inicio: false,
                                segmentos_cabecalho: Vec::new(),
                                rotulo_marcador,
                                recuo: if subitem { 16.0 } else { 0.0 },
                            });
                        }
                    }
                    if secao.itens.len() > inicio_itens {
                        let ultimo = secao.itens.last_mut().expect("item de lista");
                        for (indice_candidata, (_, indice_global)) in
                            candidatas.iter().enumerate()
                        {
                            if !consumidas[indice_candidata]
                                && !ultimo.citacoes.contains(indice_global)
                            {
                                ultimo.citacoes.push(*indice_global);
                                ultimo.posicoes_citacoes.push(usize::MAX);
                            }
                        }
                    }
                }
                BlocoRelatorio::Citacao {
                    texto,
                    citacoes: cits,
                } => {
                    let era_primeiro = primeiro_bloco;
                    primeiro_bloco = false;
                    let inicio = citacoes.len();
                    let _rotulos = converter_citacoes(cits, offset_pdf, &mut citacoes);
                    let indices: Vec<usize> = (inicio..citacoes.len()).collect();
                    if era_primeiro && secao_atual.is_none() {
                        let sanitizado = sanitizar_markdown(texto);
                        let (segmentos, como_usar) =
                            separar_cabecalho_relatorio(&sanitizado);
                        let segmentos_limpos: Vec<String> = segmentos
                            .into_iter()
                            .map(|segmento| {
                                sanitizar_markdown(&segmento)
                                    .split_whitespace()
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            })
                            .filter(|segmento| !segmento.is_empty())
                            .collect();
                        let meta = segmentos_limpos.join(" ");
                        let mut itens = Vec::new();
                        if !meta.is_empty() || !indices.is_empty() {
                            itens.push(ItemRelatorio {
                                texto: meta,
                                marcador: false,
                                citacoes: indices.clone(),
                                posicoes_citacoes: vec![usize::MAX; indices.len()],
                                enfase_inicial: false,
                                mono_inicial: false,
                                tabela: None,
                                tabela_inicio: false,
                                segmentos_cabecalho: segmentos_limpos,
                                rotulo_marcador: None,
                                recuo: 0.0,
                            });
                        }
                        if let Some(como) = como_usar {
                            let candidatas =
                                candidatas_das_citacoes(&citacoes, &indices);
                            let mut consumidas = vec![false; candidatas.len()];
                            let inline = montar_texto_inline(
                                &como,
                                &candidatas,
                                &mut consumidas,
                            );
                            if !inline.texto.is_empty() {
                                itens.push(ItemRelatorio {
                                    texto: inline.texto,
                                    marcador: false,
                                    citacoes: Vec::new(),
                                    posicoes_citacoes: Vec::new(),
                                    enfase_inicial: true,
                                    mono_inicial: false,
                                    tabela: None,
                                    tabela_inicio: false,
                                    segmentos_cabecalho: Vec::new(),
                                    rotulo_marcador: None,
                                    recuo: 0.0,
                                });
                            }
                        }
                        secao_atual = Some(SecaoRelatorio {
                            titulo: String::new(),
                            itens,
                            citacoes_titulo: Vec::new(),
                            gap_titulo: 0.0,
                        });
                    } else {
                        let candidatas = candidatas_das_citacoes(&citacoes, &indices);
                        let mut consumidas = vec![false; candidatas.len()];
                        let texto_citacao = format!("“{texto}”");
                        let inline = montar_texto_inline(
                            &texto_citacao,
                            &candidatas,
                            &mut consumidas,
                        );
                        let mut citacoes_item: Vec<usize> = inline
                            .posicoes
                            .iter()
                            .map(|(_, indice)| *indice)
                            .collect();
                        let mut posicoes_item: Vec<usize> = inline
                            .posicoes
                            .iter()
                            .map(|(posicao, _)| *posicao)
                            .collect();
                        for indice in indices {
                            if !citacoes_item.contains(&indice) {
                                citacoes_item.push(indice);
                                posicoes_item.push(usize::MAX);
                            }
                        }
                        let secao = secao_atual.get_or_insert_with(|| SecaoRelatorio {
                            titulo: String::new(),
                            itens: Vec::new(),
                            citacoes_titulo: Vec::new(),
                            gap_titulo: 8.0,
                        });
                        secao.itens.push(ItemRelatorio {
                            texto: inline.texto,
                            marcador: false,
                            citacoes: citacoes_item,
                            posicoes_citacoes: posicoes_item,
                            enfase_inicial: false,
                            mono_inicial: false,
                            tabela: None,
                            tabela_inicio: false,
                            segmentos_cabecalho: Vec::new(),
                            rotulo_marcador: None,
                            recuo: 0.0,
                        });
                    }
                }
                BlocoRelatorio::Tabela {
                    cabecalho,
                    linhas,
                    citacoes: cits,
                } => {
                    primeiro_bloco = false;
                    let inicio = citacoes.len();
                    let _rotulos = converter_citacoes(cits, offset_pdf, &mut citacoes);
                    let indices: Vec<usize> = (inicio..citacoes.len()).collect();
                    let secao = secao_atual.get_or_insert_with(|| SecaoRelatorio {
                        titulo: String::new(),
                        itens: Vec::new(),
                        citacoes_titulo: Vec::new(),
                        gap_titulo: 8.0,
                    });
                    let cabecalho_limpo: Vec<String> = cabecalho
                        .iter()
                        .map(|celula| limpar_inline_relatorio(celula))
                        .collect();
                    let candidatas = candidatas_das_citacoes(&citacoes, &indices);
                    let mut consumidas = vec![false; candidatas.len()];
                    let mut linhas_celulas: Vec<Vec<CelulaTabela>> =
                        Vec::with_capacity(linhas.len());
                    for linha in linhas {
                        let mut celulas = Vec::with_capacity(linha.len());
                        for celula in linha {
                            let inline = ajustar_celula_inline(montar_texto_inline(
                                celula,
                                &candidatas,
                                &mut consumidas,
                            ));
                            let citacoes_celula: Vec<usize> = inline
                                .posicoes
                                .iter()
                                .map(|(_, indice)| *indice)
                                .collect();
                            let posicoes_celula: Vec<usize> = inline
                                .posicoes
                                .iter()
                                .map(|(posicao, _)| *posicao)
                                .collect();
                            celulas.push(CelulaTabela {
                                texto: inline.texto,
                                citacoes: citacoes_celula,
                                posicoes_citacoes: posicoes_celula,
                                negritos: inline.negritos,
                            });
                        }
                        linhas_celulas.push(celulas);
                    }
                    let tabela = TabelaRelatorio {
                        cabecalho: cabecalho_limpo,
                        linhas: linhas_celulas,
                    };
                    if linhas.is_empty() {
                        secao.itens.push(ItemRelatorio {
                            texto: String::new(),
                            marcador: false,
                            citacoes: Vec::new(),
                            posicoes_citacoes: Vec::new(),
                            enfase_inicial: false,
                            mono_inicial: false,
                            tabela: Some(tabela),
                            tabela_inicio: true,
                            segmentos_cabecalho: Vec::new(),
                            rotulo_marcador: None,
                            recuo: 0.0,
                        });
                    } else {
                        let quantidade = linhas.len();
                        for (indice, linha) in linhas.iter().enumerate() {
                            let texto = sanitizar_markdown(&linha.join(" — "));
                            let citacoes_linha: Vec<usize> = tabela
                                .linhas
                                .get(indice)
                                .map(|celulas| {
                                    celulas
                                        .iter()
                                        .flat_map(|celula| celula.citacoes.iter().copied())
                                        .collect()
                                })
                                .unwrap_or_default();
                            secao.itens.push(ItemRelatorio {
                                texto,
                                marcador: false,
                                citacoes: citacoes_linha.clone(),
                                posicoes_citacoes: vec![usize::MAX; citacoes_linha.len()],
                                enfase_inicial: false,
                                mono_inicial: false,
                                tabela: Some(tabela.clone()),
                                tabela_inicio: indice == 0,
                                segmentos_cabecalho: Vec::new(),
                                rotulo_marcador: None,
                                recuo: 0.0,
                            });
                            let _ = (indice, quantidade);
                        }
                    }
                }
                BlocoRelatorio::Codigo { conteudo, .. } => {
                    primeiro_bloco = false;
                    let texto = sanitizar_markdown(conteudo)
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    if !texto.is_empty() {
                        let secao = secao_atual.get_or_insert_with(|| SecaoRelatorio {
                            titulo: String::new(),
                            itens: Vec::new(),
                            citacoes_titulo: Vec::new(),
                            gap_titulo: 8.0,
                        });
                        secao.itens.push(ItemRelatorio {
                            texto,
                            marcador: false,
                            citacoes: Vec::new(),
                            posicoes_citacoes: Vec::new(),
                            enfase_inicial: false,
                            mono_inicial: true,
                            tabela: None,
                            tabela_inicio: false,
                            segmentos_cabecalho: Vec::new(),
                            rotulo_marcador: None,
                            recuo: 0.0,
                        });
                    }
                }
            }
        }
        if let Some(secao) = secao_atual.take() {
            if !secao.titulo.is_empty() || !secao.itens.is_empty() {
                secoes.push(secao);
            }
        }

        let mut tela = Self {
            livro,
            livro_slug: String::new(),
            breadcrumb: vec!["Biblioteca".to_string(), String::new(), titulo.clone()],
            texto_busca: "Buscar no livro".to_string(),
            abas: ABAS_ESTUDIO,
            aba_ativa: AbaEstudio::Leitura,
            capitulos: vec![CapituloEstudio {
                numero: relatorio.numero.unwrap_or(1),
                rotulo: titulo.clone(),
                prioridade: prioridade.clone(),
                ativo: true,
                relatorio_pronto: true,
            }],
            capitulo_ativo: 0,
            capitulo: titulo.clone(),
            prioridade,
            prioridade_rotulo: rotulo_prioridade(
                relatorio
                    .prioridade
                    .as_ref()
                    .unwrap_or(&Prioridade::LerNoOriginal),
            )
            .to_string(),
            secoes,
            citacoes,
            rodape_sincronia: "Sincronizado com folha 1 do PDF".to_string(),
            acao_primaria: "Praticar fixação".to_string(),
            preferencias: PreferenciasLeitura::default(),
            pagina_atual: 1,
            total_paginas: 1,
            offset_pdf,
            busca_pdf: String::new(),
            busca_pdf_aberta: false,
            busca_pdf_focada: false,
            resultados_busca: Vec::new(),
            indice_busca: 0,
            modo_fallback: false,
            erro_pdf: None,
            erro_renderizacao_pdf: None,
            destaque: None,
            citacao_ativa: None,
            paginas: None,
            pagina_editando: None,
            foco_pagina: false,
            ultima_acao: None,
            lateral_visivel: true,
            livros: Vec::new(),
            seletor_livro_aberto: false,
            scroll_lista_livros: 0.0,
            ultimo_topo: chrome::RespostaTopo::default(),
            origem_fixture: false,
            cabecalho_pagina: titulo.clone(),
            folha_destaque_texto: String::new(),
            termo_busca_ativo: None,
            consulta_busca_executada: None,
            motor: None,
            render_cache: None,
            chave_erro_renderizacao: None,
            pendente_resize: None,
            largura_leitura_atual: 1140.0,
            ultima_geometria: geometria_base(
                Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 900.0)),
                PreferenciasLeitura::default(),
                1,
                true,
            ),
            scroll_relatorio_geracao: proxima_geracao_scroll(),
            scroll_pdf_geracao: proxima_geracao_scroll(),
        };
        tela.breadcrumb = vec![
            "Biblioteca".to_string(),
            tela.livro.clone(),
            tela.capitulo.clone(),
        ];
        tela
    }

    pub fn com_motor(self, motor: Box<dyn MotorPdf>) -> Self {
        self.com_motor_arc(Arc::from(motor))
    }

    pub fn com_motor_arc(mut self, motor: Arc<dyn MotorPdf>) -> Self {
        let total = motor.total_paginas().max(1);
        self.total_paginas = total;
        self.modo_fallback = motor.modo_fallback();
        self.motor = Some(motor);
        self.render_cache = None;
        self.erro_renderizacao_pdf = None;
        self.chave_erro_renderizacao = None;
        self.pendente_resize = None;
        if self.pagina_atual == 0 {
            self.pagina_atual = 1;
        }
        if self.pagina_atual > total {
            self.pagina_atual = total;
        }
        self.atualizar_rodape_sincronia();
        self
    }

    pub fn motor_compartilhado(&self) -> Option<Arc<dyn MotorPdf>> {
        self.motor.clone()
    }

    pub fn definir_paginas(&mut self, paginas: PaginasDisponiveis) {
        let pagina = if self.total_paginas > 0 {
            paginas.normalizar(self.pagina_atual as u32, self.total_paginas)
        } else {
            self.pagina_atual as u32
        };
        for citacao in &mut self.citacoes {
            citacao.navegavel = citacao.pagina_pdf_inicio > 0
                && paginas.contem(citacao.pagina_pdf_inicio);
        }
        self.paginas = Some(paginas);
        if self.total_paginas > 0 {
            self.pagina_atual = pagina as usize;
        }
        self.atualizar_rodape_sincronia();
        self.scroll_pdf_geracao = proxima_geracao_scroll();
    }

    pub fn termo_busca_ativo(&self) -> Option<&str> {
        self.termo_busca_ativo.as_deref()
    }

    pub fn definir_termo_busca_ativo(&mut self, termo: Option<String>) {
        self.termo_busca_ativo = termo;
        self.render_cache = None;
    }

    pub fn ir_para_pagina(&mut self, pagina: u32) {
        self.definir_pagina_manual(pagina as usize);
    }

    fn atualizar_rodape_sincronia(&mut self) {
        if let Some(paginas) = &self.paginas {
            if let Some(rodape) = paginas.rodape_sincronia(self.pagina_atual as u32) {
                self.rodape_sincronia = rodape;
                return;
            }
            if paginas.ilimitada() {
                self.rodape_sincronia = format!("Página {}", self.pagina_atual);
                return;
            }
        }
        self.rodape_sincronia = format!("Sincronizado com folha {} do PDF", self.pagina_atual);
    }

    fn rotulo_contador_pagina(&self) -> String {
        if let Some(paginas) = &self.paginas {
            paginas.rotulo_contador(self.pagina_atual as u32, self.total_paginas)
        } else {
            format!("{} / {}", self.pagina_atual, self.total_paginas)
        }
    }

    fn pagina_disponivel(&self, pagina: u32) -> bool {
        self.paginas
            .as_ref()
            .map(|paginas| paginas.contem(pagina))
            .unwrap_or(true)
    }

    fn citacao_fora_da_faixa(&self, pagina: u32) -> bool {
        self.paginas
            .as_ref()
            .map(|paginas| paginas.citacao_fora_da_faixa(pagina))
            .unwrap_or(false)
    }

    fn focar_campo_pagina(&mut self) {
        self.pagina_editando = Some(String::new());
        self.foco_pagina = true;
        self.busca_pdf_focada = false;
    }

    fn confirmar_pagina_editada(&mut self) {
        let texto = self.pagina_editando.take().unwrap_or_default();
        self.foco_pagina = false;
        if let Ok(numero) = texto.trim().parse::<u32>() {
            if numero > 0 {
                let pagina_pdf = if let Some(paginas) = &self.paginas {
                    if !paginas.ilimitada() && paginas.offset_pdf().is_some() {
                        paginas.pagina_pdf_de_impressa(numero)
                    } else {
                        numero
                    }
                } else {
                    numero
                };
                self.definir_pagina_manual(pagina_pdf as usize);
            }
        }
    }

    fn processar_entrada_pagina(&mut self, ctx: &Context) {
        if !self.foco_pagina || crate::ui::busca::entrada_bloqueada(ctx) {
            return;
        }
        let eventos = ctx.input(|entrada| entrada.events.clone());
        let mut confirmar = false;
        let mut cancelar = false;
        for evento in eventos {
            match evento {
                egui::Event::Text(texto) => {
                    if let Some(valor) = &mut self.pagina_editando {
                        let digitos: String = texto
                            .chars()
                            .filter(|caractere| caractere.is_ascii_digit())
                            .collect();
                        if !digitos.is_empty() && valor.len() < 6 {
                            valor.push_str(&digitos);
                        }
                    }
                }
                egui::Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    if let Some(valor) = &mut self.pagina_editando {
                        valor.pop();
                    }
                }
                egui::Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => confirmar = true,
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => cancelar = true,
                _ => {}
            }
        }
        if cancelar {
            self.foco_pagina = false;
            self.pagina_editando = None;
        } else if confirmar {
            self.confirmar_pagina_editada();
        }
    }

    fn processar_teclas_navegacao(&mut self, ctx: &Context) {
        if crate::ui::busca::entrada_bloqueada(ctx)
            || self.seletor_livro_aberto
            || self.foco_pagina
            || self.busca_pdf_focada
        {
            return;
        }
        let eventos = ctx.input(|entrada| entrada.events.clone());
        for evento in eventos {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = evento
            {
                if modifiers.ctrl || modifiers.alt || modifiers.shift || modifiers.command {
                    continue;
                }
                match key {
                    Key::ArrowLeft => self.pagina_anterior(),
                    Key::ArrowRight => self.proxima_pagina(),
                    _ => {}
                }
            }
        }
    }

    pub fn com_erro_pdf(mut self, mensagem: impl Into<String>) -> Self {
        self.erro_pdf = Some(mensagem.into());
        self.erro_renderizacao_pdf = None;
        self.chave_erro_renderizacao = None;
        self.render_cache = None;
        self.folha_destaque_texto.clear();
        self
    }

    pub fn geometria(&self) -> GeometriaEstudio {
        self.ultima_geometria.clone()
    }

    pub fn selecionar_citacao(&mut self, indice: usize) {
        let Some(citacao) = self.citacoes.get(indice).cloned() else {
            return;
        };
        if !citacao.navegavel || citacao.pagina_pdf_inicio == 0 {
            return;
        }
        if !self.pagina_disponivel(citacao.pagina_pdf_inicio) {
            return;
        }
        if self.preferencias.modo == ModoLeitura::Texto {
            self.preferencias.modo = ModoLeitura::Hibrido;
        }
        let pagina = pdf::clamp_pagina(citacao.pagina_pdf_inicio as usize, self.total_paginas);
        self.pagina_atual = pagina;
        self.scroll_pdf_geracao = proxima_geracao_scroll();
        self.citacao_ativa = Some(indice);
        for (posicao, item) in self.citacoes.iter_mut().enumerate() {
            item.ativa = posicao == indice;
            item.sincronizada = posicao == indice;
        }
        let trecho = if self.origem_fixture && citacao.rotulo == "p. 52–55" {
            Some(self.folha_destaque_texto.clone())
        } else {
            None
        };
        self.destaque = Some(DestaquePdf {
            pagina_pdf: pagina as u32,
            rotulo: citacao.rotulo.clone(),
            titulo: format!("Citação sincronizada [{}]", citacao.rotulo),
            trecho,
        });
        self.atualizar_rodape_sincronia();
        self.termo_busca_ativo = None;
        self.ultima_acao = Some(AcaoEstudio::SincronizarCitacao {
            indice,
            pagina_pdf: pagina as u32,
        });
    }

    fn definir_pagina_manual(&mut self, pagina: usize) {
        let mut pagina = pdf::clamp_pagina(pagina, self.total_paginas);
        if let Some(paginas) = &self.paginas {
            pagina = paginas.normalizar(pagina as u32, self.total_paginas) as usize;
        }
        self.pagina_atual = pagina;
        self.scroll_pdf_geracao = proxima_geracao_scroll();
        self.atualizar_rodape_sincronia();
        self.citacao_ativa = None;
        for citacao in &mut self.citacoes {
            citacao.ativa = false;
            citacao.sincronizada = false;
        }
        self.destaque = None;
        self.termo_busca_ativo = None;
    }

    fn pagina_anterior(&mut self) {
        let atual = self.pagina_atual as u32;
        let alvo = if let Some(paginas) = &self.paginas {
            paginas.anterior(atual)
        } else if atual > 1 {
            Some(atual - 1)
        } else {
            None
        };
        if let Some(pagina) = alvo {
            self.definir_pagina_manual(pagina as usize);
        }
    }

    fn proxima_pagina(&mut self) {
        let atual = self.pagina_atual as u32;
        let alvo = if let Some(paginas) = &self.paginas {
            paginas.proxima(atual)
        } else if (atual as usize) < self.total_paginas {
            Some(atual + 1)
        } else {
            None
        };
        if let Some(pagina) = alvo {
            self.definir_pagina_manual(pagina as usize);
        }
    }

    pub fn largura_pagina_pontos(&self) -> f32 {
        self.motor
            .as_ref()
            .map(|motor| motor.tamanho_pagina_pontos(self.pagina_atual).0)
            .unwrap_or(595.0)
    }

    pub fn altura_pagina_pontos(&self) -> f32 {
        self.motor
            .as_ref()
            .map(|motor| motor.tamanho_pagina_pontos(self.pagina_atual).1)
            .unwrap_or(842.0)
    }

    pub fn percentual_zoom_exibido(&self) -> u16 {
        self.preferencias
            .percentual_exibido(self.largura_leitura_atual, self.largura_pagina_pontos())
    }

    pub fn aumentar_zoom(&mut self) {
        self.preferencias.zoom = self.preferencias.passo_zoom(
            self.largura_leitura_atual,
            self.largura_pagina_pontos(),
            true,
        );
    }

    pub fn diminuir_zoom(&mut self) {
        self.preferencias.zoom = self.preferencias.passo_zoom(
            self.largura_leitura_atual,
            self.largura_pagina_pontos(),
            false,
        );
    }

    fn ajustar_largura(&mut self) {
        self.preferencias.zoom = Zoom::Largura;
    }

    fn abrir_busca_pdf(&mut self) {
        self.busca_pdf_aberta = true;
        self.busca_pdf_focada = true;
    }

    fn fechar_busca_pdf(&mut self) {
        self.busca_pdf_aberta = false;
        self.busca_pdf_focada = false;
        self.busca_pdf.clear();
        self.resultados_busca.clear();
        self.indice_busca = 0;
        self.consulta_busca_executada = None;
    }

    fn limpar_destaque_e_termo_busca(&mut self) {
        self.destaque = None;
        self.termo_busca_ativo = None;
    }

    fn executar_busca_pdf(&mut self) {
        let consulta = self.busca_pdf.trim().to_string();
        if consulta.is_empty() {
            self.resultados_busca.clear();
            self.indice_busca = 0;
            self.consulta_busca_executada = None;
            self.limpar_destaque_e_termo_busca();
            return;
        }

        if self.erro_pdf.is_some() {
            self.resultados_busca.clear();
            self.indice_busca = 0;
            self.consulta_busca_executada = Some(consulta);
            self.limpar_destaque_e_termo_busca();
            return;
        }

        let mesma_consulta = self.consulta_busca_executada.as_deref() == Some(consulta.as_str());
        let resultados = if mesma_consulta && !self.resultados_busca.is_empty() {
            self.resultados_busca.clone()
        } else if let Some(motor) = &self.motor {
            motor.buscar_texto(&consulta)
        } else {
            let mut textos = vec![
                FOLHA_TITULO.to_string(),
                FOLHA_PARAGRAFO_1.to_string(),
                FOLHA_PARAGRAFO_3.to_string(),
                self.folha_destaque_texto.clone(),
            ];
            for secao in &self.secoes {
                textos.push(secao.titulo.clone());
                for item in &secao.itens {
                    textos.push(item.texto.clone());
                }
            }
            let minusculo = consulta.to_lowercase();
            if textos
                .iter()
                .any(|texto| texto.to_lowercase().contains(&minusculo))
            {
                vec![OcorrenciaBusca {
                    pagina_1based: self.pagina_atual,
                    trecho: consulta.clone(),
                }]
            } else {
                Vec::new()
            }
        };
        let resultados: Vec<OcorrenciaBusca> = if let Some(paginas) = &self.paginas {
            resultados
                .into_iter()
                .filter(|ocorrencia| paginas.contem(ocorrencia.pagina_1based as u32))
                .collect()
        } else {
            resultados
        };
        self.resultados_busca = resultados;
        self.consulta_busca_executada = Some(consulta.clone());
        if self.resultados_busca.is_empty() {
            self.indice_busca = 0;
            self.limpar_destaque_e_termo_busca();
            return;
        }
        if mesma_consulta {
            self.indice_busca = (self.indice_busca + 1) % self.resultados_busca.len();
        } else {
            self.indice_busca = 0;
        }
        if let Some(ocorrencia) = self.resultados_busca.get(self.indice_busca).cloned() {
            let pagina = pdf::clamp_pagina(ocorrencia.pagina_1based, self.total_paginas);
            self.pagina_atual = pagina;
            self.scroll_pdf_geracao = proxima_geracao_scroll();
            self.citacao_ativa = None;
            for citacao in &mut self.citacoes {
                citacao.ativa = false;
                citacao.sincronizada = false;
            }
            self.destaque = Some(DestaquePdf {
                pagina_pdf: pagina as u32,
                rotulo: format!("busca: {consulta}"),
                titulo: format!("Ocorrência encontrada [{}]", ocorrencia.trecho),
                trecho: Some(ocorrencia.trecho.clone()),
            });
            self.atualizar_rodape_sincronia();
            self.termo_busca_ativo = Some(consulta.clone());
            self.ultima_acao = Some(AcaoEstudio::BuscarNoPdf(consulta));
        }
    }

    fn processar_entrada_busca_pdf(&mut self, ctx: &Context) {
        if crate::ui::busca::entrada_bloqueada(ctx) {
            return;
        }
        if !self.busca_pdf_aberta || !self.busca_pdf_focada {
            return;
        }
        let eventos = ctx.input(|entrada| entrada.events.clone());
        let mut executar = false;
        for evento in eventos {
            match evento {
                egui::Event::Text(texto) => self.busca_pdf.push_str(&texto),
                egui::Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    self.busca_pdf.pop();
                }
                egui::Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => {
                    executar = true;
                }
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    self.fechar_busca_pdf();
                    return;
                }
                _ => {}
            }
        }
        if executar {
            self.executar_busca_pdf();
        }
    }

    fn aplicar_pendente(&mut self, pendente: Pendente) {
        match pendente {
            Pendente::Sincronizar(indice) => self.selecionar_citacao(indice),
            Pendente::Anterior => self.pagina_anterior(),
            Pendente::Proxima => self.proxima_pagina(),
            Pendente::ZoomMenos => self.diminuir_zoom(),
            Pendente::ZoomMais => self.aumentar_zoom(),
            Pendente::MudarModo(modo) => {
                let modo_anterior = self.preferencias.modo;
                self.preferencias.modo = modo;
                if modo != modo_anterior {
                    self.busca_pdf_focada = false;
                }
            }
            Pendente::AjustarLargura => self.ajustar_largura(),
            Pendente::AbrirBuscaPdf => self.abrir_busca_pdf(),
            Pendente::FocarBuscaPdf => self.busca_pdf_focada = true,
            Pendente::PraticarFixacao => {
                self.ultima_acao = Some(AcaoEstudio::PraticarFixacao);
            }
            Pendente::IrParaFixacao => {
                self.ultima_acao = Some(AcaoEstudio::IrParaFixacao);
            }
            Pendente::TrocarAba(aba) => {
                self.aba_ativa = aba;
                self.ultima_acao = Some(AcaoEstudio::TrocarAba(aba));
            }
            Pendente::SelecionarCapitulo(indice) => {
                if indice < self.capitulos.len() {
                    self.capitulo_ativo = indice;
                    for (posicao, capitulo) in self.capitulos.iter_mut().enumerate() {
                        capitulo.ativo = posicao == indice;
                    }
                    self.scroll_relatorio_geracao = proxima_geracao_scroll();
                    self.scroll_pdf_geracao = proxima_geracao_scroll();
                    self.ultima_acao = Some(AcaoEstudio::SelecionarCapitulo(indice));
                }
            }
            Pendente::AbrirLeitor => {
                self.ultima_acao = Some(AcaoEstudio::AbrirLeitor);
            }
            Pendente::FocarPagina => self.focar_campo_pagina(),
        }
    }

    fn garantir_renderizacao_motor(&mut self, ctx: &Context, largura_folha_logica: f32) {
        if self.erro_pdf.is_some() || self.motor.is_none() {
            self.render_cache = None;
            self.erro_renderizacao_pdf = None;
            self.chave_erro_renderizacao = None;
            return;
        }
        let ppp = ctx.pixels_per_point();
        let largura_pt = self.largura_pagina_pontos();
        let altura_pt = self.altura_pagina_pontos();
        let largura_px = (largura_folha_logica * ppp).round().max(1.0) as u32;
        let altura_px = (largura_folha_logica * altura_pt / largura_pt * ppp).round().max(1.0) as u32;
        let termo = self.termo_busca_ativo.clone();
        let chave: ChaveRender = (self.pagina_atual, largura_px, altura_px, termo);
        if self
            .render_cache
            .as_ref()
            .map(|cache| cache.chave == chave)
            .unwrap_or(false)
        {
            self.pendente_resize = None;
            return;
        }
        if self.chave_erro_renderizacao.as_ref() == Some(&chave) {
            return;
        }
        let agora = ctx.input(|entrada| entrada.time);
        let mesma_pagina = self
            .render_cache
            .as_ref()
            .map(|cache| cache.chave.0 == chave.0 && cache.chave.3 == chave.3)
            .unwrap_or(false);
        if mesma_pagina {
            match &self.pendente_resize {
                Some((pendente, inicio)) if pendente == &chave => {
                    if agora - *inicio < leitura::ATRASO_RENDER_MS as f64 / 1000.0 {
                        ctx.request_repaint_after(Duration::from_millis(leitura::ATRASO_RENDER_MS));
                        return;
                    }
                }
                _ => {
                    self.pendente_resize = Some((chave.clone(), agora));
                    ctx.request_repaint_after(Duration::from_millis(leitura::ATRASO_RENDER_MS));
                    return;
                }
            }
        }
        self.pendente_resize = None;
        let pagina_atual = self.pagina_atual;
        let escala = largura_folha_logica * ppp / largura_pt.max(1.0);
        let termo = self.termo_busca_ativo.clone();
        let resultado = {
            let motor = self.motor.as_ref().expect("motor presente");
            motor.renderizar_pagina(pagina_atual, escala, termo.as_deref())
        };
        match resultado {
            Ok(pagina) => {
                let textura = if !pagina.modo_fallback
                    && pagina.largura > 0
                    && pagina.altura > 0
                    && pagina.rgba.len() >= pagina.largura * pagina.altura * 4
                {
                    Some(leitura::carregar_textura_imagem(
                        ctx,
                        format!("estudio_pdf_{}_{}_{}", pagina_atual, largura_px, altura_px),
                        pagina.largura,
                        pagina.altura,
                        &pagina.rgba,
                    ))
                } else {
                    None
                };
                self.render_cache = Some(CacheRender {
                    chave,
                    pagina,
                    textura,
                });
                self.erro_renderizacao_pdf = None;
                self.chave_erro_renderizacao = None;
            }
            Err(erro) => {
                self.render_cache = None;
                self.erro_renderizacao_pdf = Some(erro);
                self.chave_erro_renderizacao = Some(chave);
            }
        }
    }

    pub fn mostrar(&mut self, ctx: &Context) {
        tema::aplicar_tema(ctx);
        chrome::tratar_escape_seletor(ctx, &mut self.seletor_livro_aberto);
        let seletor_estava_aberto = self.seletor_livro_aberto;
        // Com o painel do PDF oculto, as teclas não mexem nele às escondidas.
        let pdf_visivel = self.preferencias.modo != ModoLeitura::Texto;
        if pdf_visivel && !seletor_estava_aberto && !self.seletor_livro_aberto {
            self.processar_entrada_busca_pdf(ctx);
            self.processar_entrada_pagina(ctx);
            self.processar_teclas_navegacao(ctx);
        }

        let tela_rect = ctx.screen_rect();
        let breadcrumb_owned: Vec<String> = if self.breadcrumb.is_empty() {
            vec![
                "Biblioteca".to_string(),
                self.livro.clone(),
                self.capitulo.clone(),
            ]
        } else {
            self.breadcrumb.clone()
        };
        let breadcrumb: Vec<&str> = breadcrumb_owned.iter().map(String::as_str).collect();
        let texto_busca = if self.texto_busca.trim().is_empty() {
            "Buscar no livro"
        } else {
            self.texto_busca.as_str()
        };
        let resposta = chrome::desenhar_barra_superior_com_lateral(
            ctx,
            &ConfigChrome {
                breadcrumb: &breadcrumb,
                mostrar_busca: true,
                texto_busca,
                acao_direita: None,
                largura_busca: Some(LARGURA_BUSCA_CHROME),
            },
            self.lateral_visivel,
        );
        if resposta.acao == Some(chrome::AcaoTopo::AlternarLateral) {
            self.lateral_visivel = !self.lateral_visivel;
            if !self.lateral_visivel {
                self.seletor_livro_aberto = false;
            }
        }
        self.ultimo_topo = resposta;

        let mut geo = geometria_base(
            tela_rect,
            self.preferencias,
            self.capitulos.len(),
            self.lateral_visivel,
        );
        self.largura_leitura_atual = geo.leitor.width().max(1.0);
        if self.preferencias.modo != ModoLeitura::Texto {
            let largura_folha = self.preferencias.largura_folha(
                geo.leitor.width(),
                self.largura_pagina_pontos(),
            );
            self.garantir_renderizacao_motor(ctx, largura_folha);
        }
        geo.chips.resize(self.citacoes.len(), rect_vazio());
        let mut pendente: Option<Pendente> = None;

        if self.lateral_visivel {
            chrome::desenhar_sidebar_base(ctx, LARGURA_SIDEBAR, |ui| {
                self.desenhar_sidebar(ui, &mut geo, &mut pendente);
            });
        }

        {
            let tela_ref: &TelaEstudio = self;
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(FUNDO_PRINCIPAL)
                        .inner_margin(egui::Margin::same(0)),
                )
                .show(ctx, |ui| {
                    tela_ref.desenhar_area_principal(ui, &mut geo, &mut pendente);
                });
        }

        if self.lateral_visivel && self.seletor_livro_aberto && self.livros.len() > 1 {
            if let Some(slug) = chrome::mostrar_lista_livros(
                ctx,
                tela_rect,
                geo.seletor_livro,
                &self.livros,
                &self.livro_slug,
                &mut self.seletor_livro_aberto,
                &mut self.scroll_lista_livros,
                seletor_estava_aberto,
            ) {
                self.ultima_acao = Some(AcaoEstudio::TrocarLivro(slug));
            }
        }
        if self.lateral_visivel && self.seletor_livro_aberto && self.livros.len() > 1 {
            let layout = chrome::layout_lista_livros(
                geo.seletor_livro,
                tela_rect,
                self.livros.len(),
                self.scroll_lista_livros,
            );
            geo.lista_livros = Some(layout.lista);
            geo.itens_livros = layout.itens;
        } else {
            geo.lista_livros = None;
            geo.itens_livros.clear();
        }
        self.ultima_geometria = geo;
        if !seletor_estava_aberto && !self.seletor_livro_aberto {
            if let Some(pendente) = pendente {
                self.aplicar_pendente(pendente);
            }
        }
    }

    fn desenhar_sidebar(
        &mut self,
        ui: &mut Ui,
        geo: &mut GeometriaEstudio,
        pendente: &mut Option<Pendente>,
    ) {
        let painter = ui.painter().clone();
        let area = ui.max_rect();
        painter.rect_filled(area, 0.0, FUNDO_CHROME);

        // Seletor compacto do livro.
        let seletor = geo.seletor_livro;
        if self.livros.len() <= 1 {
            self.seletor_livro_aberto = false;
        }
        let retorno_seletor = chrome::botao_seletor_livro(
            ui,
            Id::new("estudio_seletor_livro"),
            seletor,
            &self.livro,
            None,
            self.livros.len() > 1,
            self.seletor_livro_aberto,
        );
        if retorno_seletor.alternar {
            self.seletor_livro_aberto = !self.seletor_livro_aberto;
            self.scroll_lista_livros = 0.0;
        }

        // Seletor segmentado Mapa / Leitura / Fixação.
        let trilho = Rect::from_min_size(
            Pos2::new(seletor.left(), seletor.bottom() + 16.0),
            Vec2::new(seletor.width(), 32.0),
        );
        painter.rect_filled(trilho, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        let abas = geo.abas;
        let opcoes = [
            (AbaEstudio::Mapa, 0usize),
            (AbaEstudio::Leitura, 1usize),
            (AbaEstudio::Fixacao, 2usize),
        ];
        for (aba, indice) in opcoes {
            let rect = abas[indice];
            let resp = ui.interact(rect, Id::new(("estudio_aba", indice)), Sense::click());
            let ativa = self.aba_ativa == aba;
            if ativa {
                painter.rect_filled(rect, 4.0, FUNDO_FOLHA);
            } else if resp.hovered() {
                painter.rect_filled(rect, 4.0, FUNDO_PRINCIPAL);
            }
            let cor = if ativa {
                TEXTO_PRIMARIO
            } else if resp.hovered() {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                aba.rotulo(),
                tema::fonte_ui(12.0),
                cor,
            );
            if resp.clicked() {
                *pendente = Some(Pendente::TrocarAba(aba));
            }
            if resp.has_focus() {
                desenhar_anel_foco(&painter, rect, 4.0);
            }
        }

        // Lista de capítulos com ponto de prioridade.
        for (indice, rect) in geo.capitulos.iter().copied().enumerate() {
            let Some(capitulo) = self.capitulos.get(indice) else {
                continue;
            };
            let pronto = capitulo.relatorio_pronto;
            let resp = ui.interact(
                rect,
                Id::new(("estudio_capitulo", indice)),
                if pronto { Sense::click() } else { Sense::hover() },
            );
            let ativo = pronto && indice == self.capitulo_ativo;
            if ativo {
                painter.rect_filled(rect, RAIO_BOTAO, ACENTO_FUNDO_SUAVE);
            } else if pronto && resp.hovered() {
                painter.rect_filled(rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
            }
            let cor_ponto = if pronto {
                componentes::cor_prioridade(&capitulo.prioridade)
            } else {
                TEXTO_DISCRETO
            };
            painter.circle_filled(Pos2::new(rect.left() + 8.0 + 4.0, rect.center().y), 4.0, cor_ponto);
            let cor_texto = if !pronto {
                TEXTO_DISCRETO
            } else if ativo {
                ACENTO_TEXTO_ATIVO
            } else if resp.hovered() {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            };
            let fonte = tema::fonte_ui(13.0);
            let texto_x = rect.left() + 8.0 + 8.0 + 8.0;
            let largura_texto_disponivel = (rect.right() - 8.0 - texto_x).max(0.0);
            let texto = truncar_texto(
                &painter,
                &capitulo.rotulo,
                &fonte,
                largura_texto_disponivel,
            );
            painter.text(
                Pos2::new(texto_x, rect.center().y),
                Align2::LEFT_CENTER,
                &texto,
                fonte.clone(),
                cor_texto,
            );
            if ativo {
                painter.text(
                    Pos2::new(texto_x + 0.35, rect.center().y),
                    Align2::LEFT_CENTER,
                    texto,
                    fonte,
                    cor_texto,
                );
            }
            let resp = if !pronto {
                resp.on_hover_text("Pendente")
            } else {
                resp
            };
            if pronto && resp.clicked() {
                *pendente = Some(Pendente::SelecionarCapitulo(indice));
            }
            if pronto && resp.has_focus() {
                desenhar_anel_foco(&painter, rect, RAIO_BOTAO);
            }
        }
    }

    fn desenhar_area_principal(
        &self,
        ui: &mut Ui,
        geo: &mut GeometriaEstudio,
        pendente: &mut Option<Pendente>,
    ) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().clone();
        if let Some(relatorio) = geo.relatorio {
            self.desenhar_relatorio(ui, &ctx, &painter, relatorio, geo, pendente);
        }
        if self.preferencias.modo != ModoLeitura::Texto {
            self.desenhar_leitor(ui, &ctx, &painter, geo, pendente);
        }
        let mut modo = self.preferencias.modo;
        let compacto =
            geo.controle_modo.width() < leitura::LARGURA_CONTROLE_MODO - 0.5;
        if leitura::desenhar_controle_modo(
            ui,
            geo.controle_modo,
            &mut modo,
            ["Relatório", "Híbrido", "PDF"],
            compacto,
        ) {
            *pendente = Some(Pendente::MudarModo(modo));
        }
    }

    fn desenhar_relatorio(
        &self,
        ui: &mut Ui,
        ctx: &Context,
        painter_base: &Painter,
        relatorio: Rect,
        geo: &mut GeometriaEstudio,
        pendente: &mut Option<Pendente>,
    ) {
        let painter = painter_base.with_clip_rect(painter_base.clip_rect().intersect(relatorio));
        painter.rect_filled(relatorio, 0.0, FUNDO_PRINCIPAL);
        if self.preferencias.modo == ModoLeitura::Hibrido {
            let borda = Rect::from_min_size(
                Pos2::new(relatorio.right() - 1.0, relatorio.top()),
                Vec2::new(1.0, relatorio.height()),
            );
            painter.rect_filled(borda, 0.0, DIVISORIA);
        }

        let largura_coluna = (relatorio.width() - PADDING_RELATORIO_X * 2.0)
            .min(LARGURA_TEXTO_MAX)
            .max(120.0);
        let content_x = relatorio.center().x - largura_coluna / 2.0;
        let content_right = content_x + largura_coluna;
        let content_width = (content_right - content_x).max(0.0);
        let extra_topo = if self.preferencias.modo == ModoLeitura::Texto {
            28.0
        } else {
            0.0
        };
        let y = relatorio.top() + PADDING_RELATORIO_Y + extra_topo;

        // Cabeçalho editorial.
        let cor_prioridade = componentes::cor_prioridade(&self.prioridade);
        painter.circle_filled(Pos2::new(content_x + 4.0, y + 9.0), 4.0, cor_prioridade);
        painter.text(
            Pos2::new(content_x + 8.0 + 8.0, y + 9.0),
            Align2::LEFT_CENTER,
            &self.prioridade_rotulo,
            tema::fonte_ui(12.0),
            TEXTO_SECUNDARIO,
        );

        let fonte_link = tema::fonte_ui(12.0);
        let texto_link = "Ir para fixação";
        let largura_link = largura_texto(&painter, texto_link, fonte_link.clone()) + 4.0 + 15.0;
        let link_rect = Rect::from_min_size(
            Pos2::new(content_right - largura_link, y),
            Vec2::new(largura_link, 18.0),
        );
        let resp_link = ui.interact(link_rect, Id::new("estudio_ir_fixacao"), Sense::click());
        let cor_link = if resp_link.hovered() {
            TEXTO_PRIMARIO
        } else {
            TEXTO_SECUNDARIO
        };
        painter.text(
            Pos2::new(link_rect.left(), link_rect.center().y),
            Align2::LEFT_CENTER,
            texto_link,
            fonte_link,
            cor_link,
        );
        desenhar_icone_arrow_forward(
            &painter,
            Pos2::new(link_rect.right() - 7.5, link_rect.center().y),
            cor_link,
        );
        geo.link_fixacao = Some(link_rect);
        if resp_link.clicked() {
            *pendente = Some(Pendente::IrParaFixacao);
        }
        if resp_link.has_focus() {
            desenhar_anel_foco(&painter, link_rect, 4.0);
        }

        let titulo_top = y + 18.0 + 8.0;
        let fonte_titulo = tema::fonte_editorial_para(ctx, 28.0);
        // Folga para o espaçamento entre letras, que a medida da fonte não inclui.
        let largura_titulo = (content_right - content_x) * 0.96;
        let linhas_titulo = quebrar_texto(&painter, &self.capitulo, &fonte_titulo, largura_titulo);
        for (indice, linha) in linhas_titulo.iter().enumerate() {
            desenhar_titulo_editorial(
                &painter,
                Pos2::new(content_x, titulo_top + 17.0 + indice as f32 * 34.0),
                linha,
                fonte_titulo.clone(),
                TEXTO_PRIMARIO,
                0.45,
            );
        }
        let linha_cabecalho = titulo_top + linhas_titulo.len().max(1) as f32 * 34.0 + 16.0;
        painter.line_segment(
            [
                Pos2::new(content_x, linha_cabecalho),
                Pos2::new(content_right, linha_cabecalho),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );

        let aviso_offset = self.offset_pdf.is_none();
        let espaco_aviso = if aviso_offset { 28.0 } else { 0.0 };
        if aviso_offset {
            let y_aviso = linha_cabecalho + 15.0;
            painter.circle_filled(
                Pos2::new(content_x + 3.0, y_aviso),
                3.0,
                TEXTO_DISCRETO,
            );
            painter.text(
                Pos2::new(content_x + 12.0, y_aviso),
                Align2::LEFT_CENTER,
                "Correspondência desconhecida: chips p. N desabilitados",
                tema::fonte_ui(12.0),
                TEXTO_SECUNDARIO,
            );
        }

        // Rodapé fixo (desenhado antes para clipar o conteúdo acima dele).
        let rodape_top = relatorio.bottom() - PADDING_RELATORIO_Y - ALTURA_RODAPE_RELATORIO;
        painter.line_segment(
            [
                Pos2::new(content_x, rodape_top),
                Pos2::new(content_right, rodape_top),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        let rodape_centro_y = rodape_top + 24.0 + 16.0;
        painter.text(
            Pos2::new(content_x, rodape_centro_y),
            Align2::LEFT_CENTER,
            &self.rodape_sincronia,
            tema::fonte_mono(12.0),
            TEXTO_SECUNDARIO,
        );

        let fonte_botao = tema::fonte_ui(13.0);
        let largura_botao =
            largura_texto(&painter, &self.acao_primaria, fonte_botao.clone()) + 32.0;
        let botao_rect = Rect::from_min_size(
            Pos2::new(content_right - largura_botao, rodape_centro_y - 16.0),
            Vec2::new(largura_botao, 32.0),
        );
        let resp_botao = ui.interact(botao_rect, Id::new("estudio_praticar_fixacao"), Sense::click());
        let fundo_botao = if resp_botao.hovered() {
            ACENTO_HOVER
        } else {
            ACENTO_PRIMARIO
        };
        painter.rect_filled(botao_rect, RAIO_BOTAO, fundo_botao);
        painter.text(
            botao_rect.center(),
            Align2::CENTER_CENTER,
            &self.acao_primaria,
            fonte_botao,
            FUNDO_FOLHA,
        );
        geo.botao_praticar = Some(botao_rect);
        if resp_botao.clicked() {
            *pendente = Some(Pendente::PraticarFixacao);
        }
        if resp_botao.has_focus() {
            desenhar_anel_foco(&painter, botao_rect, RAIO_BOTAO);
        }

        // Conteúdo com clip acima do rodapé.
        let area_conteudo = Rect::from_min_max(
            Pos2::new(content_x, linha_cabecalho + 1.0 + espaco_aviso),
            Pos2::new(content_right, rodape_top - 1.0),
        );
        let painter = painter.with_clip_rect(painter.clip_rect().intersect(area_conteudo));

        if self.secoes.is_empty() {
            let y_vazio = area_conteudo.top() + (GAP_SECOES - 1.0);
            painter.text(
                Pos2::new(content_x, y_vazio + 11.0),
                Align2::LEFT_CENTER,
                "Sem relatório para este capítulo",
                tema::fonte_ui(14.0),
                TEXTO_SECUNDARIO,
            );
            let fonte = tema::fonte_ui(13.0);
            let rotulo = "Abrir apenas o PDF";
            let largura = largura_texto(&painter, rotulo, fonte.clone()) + 32.0;
            let rect = Rect::from_min_size(
                Pos2::new(content_x, y_vazio + 36.0),
                Vec2::new(largura, 32.0),
            );
            let resp = ui.interact(rect, Id::new("estudio_abrir_apenas_pdf"), Sense::click());
            painter.rect_filled(rect, RAIO_BOTAO, FUNDO_PRINCIPAL);
            painter.rect_stroke(
                rect,
                RAIO_BOTAO,
                Stroke::new(1.0_f32, DIVISORIA),
                StrokeKind::Inside,
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                rotulo,
                fonte,
                TEXTO_PRIMARIO,
            );
            geo.botao_abrir_pdf = Some(rect);
            if resp.clicked() {
                *pendente = Some(Pendente::AbrirLeitor);
            }
            return;
        }

        let citacoes = self.citacoes.clone();
        let espaco_topo = GAP_SECOES - 1.0;
        let altura_secoes =
            altura_conteudo_relatorio(&painter, &self.secoes, &citacoes, content_width);
        let tamanho_conteudo = Vec2::new(
            area_conteudo.width().max(1.0),
            (espaco_topo + altura_secoes + 16.0).max(1.0),
        );

        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(area_conteudo)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("estudio_relatorio_scroll", self.scroll_relatorio_geracao))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_size(tamanho_conteudo);
                        let (_, conteudo_rect) = ui.allocate_space(tamanho_conteudo);
                        let x_origem = conteudo_rect.left();
                        let mut y = conteudo_rect.top() + espaco_topo;
                        let painter_rolagem = ui.painter().clone();

                        for (indice_secao, secao) in self.secoes.iter().enumerate() {
                            if !secao.titulo.is_empty() {
                                let fonte_secao = tema::fonte_editorial_para(ctx, 18.0);
                                desenhar_titulo_editorial(
                                    &painter_rolagem,
                                    Pos2::new(x_origem, y + LINHA_TITULO_SECAO / 2.0),
                                    &secao.titulo,
                                    fonte_secao,
                                    TEXTO_PRIMARIO,
                                    0.3,
                                );
                                y += LINHA_TITULO_SECAO;
                                if !secao.citacoes_titulo.is_empty() {
                                    let mut tokens = Vec::new();
                                    for &indice in &secao.citacoes_titulo {
                                        if let Some(citacao) = citacoes.get(indice) {
                                            tokens.push(TokenInline::chip(
                                                indice,
                                                largura_chip(&painter_rolagem, citacao),
                                            ));
                                        }
                                    }
                                    let altura = desenhar_tokens_inline(
                                        ui,
                                        &painter_rolagem,
                                        &tokens,
                                        &citacoes,
                                        x_origem,
                                        y,
                                        content_width,
                                        geo,
                                        pendente,
                                        self.paginas.as_ref(),
                                    );
                                    y += altura;
                                }
                                y += secao.gap_titulo;
                            }

                            for (indice_item, item) in secao.itens.iter().enumerate() {
                                let proxima_continuacao = secao
                                    .itens
                                    .get(indice_item + 1)
                                    .map(|proximo| {
                                        proximo.tabela.is_some() && !proximo.tabela_inicio
                                    })
                                    .unwrap_or(false);
                                if let Some(tabela) = &item.tabela {
                                    if item.tabela_inicio {
                                        let layout = montar_layout_tabela(
                                            &painter_rolagem,
                                            tabela,
                                            &citacoes,
                                            content_width,
                                        );
                                        let altura = desenhar_layout_tabela(
                                            ui,
                                            &painter_rolagem,
                                            &layout,
                                            x_origem,
                                            y,
                                            &citacoes,
                                            geo,
                                            pendente,
                                            self.paginas.as_ref(),
                                        );
                                        y += altura;
                                    }
                                    if indice_item + 1 < secao.itens.len()
                                        && !proxima_continuacao
                                    {
                                        y += 8.0;
                                    }
                                    continue;
                                }
                                let recuo = if item.marcador { 16.0 + item.recuo } else { 0.0 };
                                let texto_x = x_origem + recuo;
                                let largura_item = (x_origem + content_width - texto_x).max(0.0);
                                if item.marcador {
                                    let ativa = item.citacoes.iter().any(|indice| {
                                        citacoes
                                            .get(*indice)
                                            .map(|c| c.ativa)
                                            .unwrap_or(false)
                                    });
                                    let cor = if ativa {
                                        ACENTO_PRIMARIO
                                    } else {
                                        TEXTO_SECUNDARIO
                                    };
                                    let marcador_x = x_origem + item.recuo;
                                    if let Some(rotulo) = &item.rotulo_marcador {
                                        painter_rolagem.text(
                                            Pos2::new(marcador_x + 13.0, y + LINHA_CORPO / 2.0),
                                            Align2::RIGHT_CENTER,
                                            rotulo,
                                            tema::fonte_ui(14.0),
                                            cor,
                                        );
                                    } else {
                                        painter_rolagem.circle_filled(
                                            Pos2::new(marcador_x + 4.0, y + LINHA_CORPO / 2.0),
                                            3.0,
                                            cor,
                                        );
                                    }
                                }
                                let tokens = tokens_do_item(&painter_rolagem, item, &citacoes);
                                let altura = desenhar_tokens_inline(
                                    ui,
                                    &painter_rolagem,
                                    &tokens,
                                    &citacoes,
                                    texto_x,
                                    y,
                                    largura_item,
                                    geo,
                                    pendente,
                                    self.paginas.as_ref(),
                                );
                                y += altura.max(LINHA_CORPO);
                                if indice_item + 1 < secao.itens.len()
                                    && !proxima_continuacao
                                {
                                    y += 8.0;
                                }
                            }
                            if indice_secao + 1 < self.secoes.len() {
                                y += GAP_SECOES;
                            }
                        }
                    });
            },
        );
    }

    fn desenhar_leitor(
        &self,
        ui: &mut Ui,
        ctx: &Context,
        painter_base: &Painter,
        geo: &mut GeometriaEstudio,
        pendente: &mut Option<Pendente>,
    ) {
        let leitor = geo.leitor;
        let painter = painter_base.with_clip_rect(painter_base.clip_rect().intersect(leitor));
        painter.rect_filled(leitor, 0.0, FUNDO_VIEWPORT_PDF);
        if geo.relatorio.is_some() {
            let borda = Rect::from_min_size(
                Pos2::new(leitor.left() - 1.0, leitor.top()),
                Vec2::new(1.0, leitor.height()),
            );
            painter.rect_filled(borda, 0.0, DIVISORIA);
        }

        // Barra de ferramentas do leitor PDF.
        let barra = geo.barra_leitor;
        painter.rect_filled(barra, 0.0, FUNDO_CHROME);
        let borda_barra = Rect::from_min_size(
            Pos2::new(barra.left(), barra.bottom() - 1.0),
            Vec2::new(barra.width(), 1.0),
        );
        painter.rect_filled(borda_barra, 0.0, DIVISORIA);

        let barra_y = barra.center().y;
        // Em larguras estreitas os grupos compactam e o rótulo do foco vira
        // apenas ícone para não haver sobreposição entre os controles.
        let largura_barra = barra.width();
        let compacta = largura_barra < 520.0;
        let estreita = largura_barra < 330.0;
        let margem_barra = if estreita {
            4.0
        } else if compacta {
            8.0
        } else {
            16.0
        };
        let espaco_barra = if estreita {
            1.0
        } else if compacta {
            2.0
        } else {
            4.0
        };
        let botao = if estreita {
            22.0
        } else if compacta {
            26.0
        } else {
            28.0
        };
        let mostrar_rotulo_zoom = !estreita;
        let metade_botao = botao / 2.0;

        // Navegação de páginas.
        let pagina_atual_u32 = self.pagina_atual as u32;
        let desabilitado_anterior = if let Some(paginas) = &self.paginas {
            paginas.anterior(pagina_atual_u32).is_none()
        } else {
            self.pagina_atual <= 1
        };
        let desabilitado_proxima = if let Some(paginas) = &self.paginas {
            paginas.proxima(pagina_atual_u32).is_none()
        } else {
            self.pagina_atual >= self.total_paginas
        };
        let anterior_rect = Rect::from_min_size(
            Pos2::new(barra.left() + margem_barra, barra_y - metade_botao),
            Vec2::splat(botao),
        );
        let resp_anterior = ui.interact(anterior_rect, Id::new("estudio_pag_anterior"), Sense::click());
        if resp_anterior.hovered() && !desabilitado_anterior {
            painter.rect_filled(anterior_rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        let cor_anterior = if desabilitado_anterior {
            TEXTO_DISCRETO
        } else {
            TEXTO_SECUNDARIO
        };
        desenhar_icone_chevron(&painter, anterior_rect.center(), cor_anterior, true);
        if resp_anterior.clicked() {
            *pendente = Some(Pendente::Anterior);
        }
        if resp_anterior.has_focus() {
            desenhar_anel_foco(&painter, anterior_rect, RAIO_BOTAO);
        }
        geo.anterior = anterior_rect;

        let rotulo_pagina = self.rotulo_contador_pagina();
        let fonte_pagina = tema::fonte_mono(if estreita { 11.0 } else { 12.0 });
        let largura_pagina = largura_texto(&painter, &rotulo_pagina, fonte_pagina.clone());
        let gap_label_pagina = if compacta { espaco_barra } else { 8.0 };
        let pagina_label_x = anterior_rect.right() + gap_label_pagina;
        let rotulo_pagina_rect = Rect::from_min_size(
            Pos2::new(pagina_label_x, barra_y - 10.0),
            Vec2::new(largura_pagina.max(24.0), 20.0),
        );
        let resp_rotulo_pagina = ui.interact(
            rotulo_pagina_rect,
            Id::new("estudio_pagina_rotulo"),
            Sense::click(),
        );
        if self.foco_pagina {
            painter.rect_filled(rotulo_pagina_rect, 4.0, FUNDO_FOLHA);
            painter.rect_stroke(
                rotulo_pagina_rect,
                4.0,
                Stroke::new(1.5_f32, ACENTO_PRIMARIO),
                StrokeKind::Inside,
            );
            let editado = self.pagina_editando.as_deref().unwrap_or("");
            let visivel = if editado.is_empty() {
                self.paginas
                    .as_ref()
                    .map(|paginas| paginas.numero_impresso(pagina_atual_u32))
                    .unwrap_or(pagina_atual_u32)
                    .to_string()
            } else {
                editado.to_string()
            };
            let label = format!("{visivel} / {}", self.paginas.as_ref().and_then(|p| p.faixa().map(|(_, fim)| p.numero_impresso(fim))).unwrap_or(self.total_paginas as u32));
            painter.text(
                rotulo_pagina_rect.center(),
                Align2::CENTER_CENTER,
                label,
                fonte_pagina,
                TEXTO_PRIMARIO,
            );
        } else {
            painter.text(
                Pos2::new(pagina_label_x, barra_y),
                Align2::LEFT_CENTER,
                rotulo_pagina,
                fonte_pagina,
                TEXTO_PRIMARIO,
            );
        }
        let resp_rotulo_pagina = if self.citacao_fora_da_faixa(pagina_atual_u32) {
            resp_rotulo_pagina.on_hover_text(TOOLTIP_FORA_DA_FAIXA)
        } else {
            resp_rotulo_pagina
        };
        if resp_rotulo_pagina.clicked() {
            *pendente = Some(Pendente::FocarPagina);
        }
        geo.rotulo_pagina = rotulo_pagina_rect;
        let proxima_rect = Rect::from_min_size(
            Pos2::new(
                pagina_label_x + largura_pagina + espaco_barra,
                barra_y - metade_botao,
            ),
            Vec2::splat(botao),
        );
        let resp_proxima = ui.interact(proxima_rect, Id::new("estudio_pag_proxima"), Sense::click());
        if resp_proxima.hovered() && !desabilitado_proxima {
            painter.rect_filled(proxima_rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        let cor_proxima = if desabilitado_proxima {
            TEXTO_DISCRETO
        } else {
            TEXTO_SECUNDARIO
        };
        desenhar_icone_chevron(&painter, proxima_rect.center(), cor_proxima, false);
        if resp_proxima.clicked() {
            *pendente = Some(Pendente::Proxima);
        }
        if resp_proxima.has_focus() {
            desenhar_anel_foco(&painter, proxima_rect, RAIO_BOTAO);
        }
        geo.proxima = proxima_rect;

        // Grupo direito: busca e ajustar à largura, antes do controle de modo.
        let ajuste_rect = Rect::from_min_size(
            Pos2::new(
                geo.controle_modo.left() - 8.0 - botao,
                barra_y - metade_botao,
            ),
            Vec2::splat(botao),
        );
        let resp_ajuste =
            ui.interact(ajuste_rect, Id::new("estudio_ajuste_largura"), Sense::click());
        let ajuste_ativo = matches!(self.preferencias.zoom, Zoom::Largura);
        if ajuste_ativo || resp_ajuste.hovered() {
            painter.rect_filled(ajuste_rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        let cor_ajuste = if ajuste_ativo || resp_ajuste.hovered() {
            TEXTO_PRIMARIO
        } else {
            TEXTO_SECUNDARIO
        };
        desenhar_icone_fit_width(&painter, ajuste_rect.center(), cor_ajuste);
        geo.botao_ajuste_largura = ajuste_rect;
        if resp_ajuste.clicked() {
            *pendente = Some(Pendente::AjustarLargura);
        }
        if resp_ajuste.has_focus() {
            desenhar_anel_foco(&painter, ajuste_rect, RAIO_BOTAO);
        }

        let busca_rect = Rect::from_min_size(
            Pos2::new(
                ajuste_rect.left() - espaco_barra - botao,
                barra_y - metade_botao,
            ),
            Vec2::splat(botao),
        );
        let resp_busca = ui.interact(busca_rect, Id::new("estudio_abrir_busca"), Sense::click());
        if self.busca_pdf_aberta || resp_busca.hovered() {
            painter.rect_filled(busca_rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        let cor_busca = if self.busca_pdf_aberta || resp_busca.hovered() {
            TEXTO_PRIMARIO
        } else {
            TEXTO_SECUNDARIO
        };
        desenhar_icone_busca(&painter, busca_rect.center(), cor_busca);
        geo.botao_busca_pdf = busca_rect;
        if resp_busca.clicked() {
            *pendente = Some(Pendente::AbrirBuscaPdf);
        }
        if resp_busca.has_focus() {
            desenhar_anel_foco(&painter, busca_rect, RAIO_BOTAO);
        }

        // Grupo central: zoom.
        let rotulo_zoom = format!("{}%", self.percentual_zoom_exibido());
        let fonte_zoom = tema::fonte_mono(if estreita { 11.0 } else { 12.0 });
        let largura_zoom_label_prev = if mostrar_rotulo_zoom {
            largura_texto(&painter, &rotulo_zoom, fonte_zoom.clone()).max(30.0) + 8.0
        } else {
            0.0
        };
        let espaco_zoom_disponivel = (busca_rect.left() - espaco_barra)
            - (proxima_rect.right() + espaco_barra);
        let mostrar_rotulo_zoom = mostrar_rotulo_zoom
            && espaco_zoom_disponivel
                >= botao * 2.0 + espaco_barra + largura_zoom_label_prev;
        let largura_zoom_label = if mostrar_rotulo_zoom {
            largura_zoom_label_prev
        } else {
            0.0
        };
        let intervalo_zoom = if mostrar_rotulo_zoom {
            0.0
        } else {
            espaco_barra
        };
        let largura_grupo_zoom = botao + largura_zoom_label + intervalo_zoom + botao;
        let area_zoom_inicio = proxima_rect.right() + espaco_barra;
        let area_zoom_fim = busca_rect.left() - espaco_barra;
        let centro_zoom = (proxima_rect.right() + busca_rect.left()) / 2.0;
        let mut zoom_inicio = centro_zoom - largura_grupo_zoom / 2.0;
        if area_zoom_fim - largura_grupo_zoom >= area_zoom_inicio {
            zoom_inicio = zoom_inicio.clamp(
                area_zoom_inicio,
                area_zoom_fim - largura_grupo_zoom,
            );
        } else {
            zoom_inicio = area_zoom_inicio;
        }
        let zoom_menos_rect = Rect::from_min_size(
            Pos2::new(zoom_inicio, barra_y - metade_botao),
            Vec2::splat(botao),
        );
        let zoom_mais_rect = Rect::from_min_size(
            Pos2::new(
                zoom_inicio + botao + largura_zoom_label + intervalo_zoom,
                barra_y - metade_botao,
            ),
            Vec2::splat(botao),
        );
        let resp_menos = ui.interact(zoom_menos_rect, Id::new("estudio_zoom_menos"), Sense::click());
        if resp_menos.hovered() {
            painter.rect_filled(zoom_menos_rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        desenhar_icone_menos(
            &painter,
            zoom_menos_rect.center(),
            if resp_menos.hovered() {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            },
        );
        if resp_menos.clicked() {
            *pendente = Some(Pendente::ZoomMenos);
        }
        if mostrar_rotulo_zoom {
            painter.text(
                Pos2::new(
                    zoom_menos_rect.right() + 4.0 + (largura_zoom_label - 8.0) / 2.0,
                    barra_y,
                ),
                Align2::CENTER_CENTER,
                rotulo_zoom,
                fonte_zoom,
                TEXTO_SECUNDARIO,
            );
        }
        let resp_mais = ui.interact(zoom_mais_rect, Id::new("estudio_zoom_mais"), Sense::click());
        if resp_mais.hovered() {
            painter.rect_filled(zoom_mais_rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        desenhar_icone_mais(
            &painter,
            zoom_mais_rect.center(),
            if resp_mais.hovered() {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            },
        );
        if resp_mais.clicked() {
            *pendente = Some(Pendente::ZoomMais);
        }
        geo.zoom_menos = zoom_menos_rect;
        geo.zoom_mais = zoom_mais_rect;

        // Viewport da folha.
        let viewport = Rect::from_min_max(
            Pos2::new(leitor.left(), barra.bottom()),
            Pos2::new(leitor.right(), leitor.bottom()),
        );
        let painter_viewport = painter.with_clip_rect(painter.clip_rect().intersect(viewport));

        let erro_painel = self
            .erro_pdf
            .as_ref()
            .map(|erro| (erro.clone(), false))
            .or_else(|| {
                self.erro_renderizacao_pdf
                    .as_ref()
                    .map(|erro| (erro.clone(), true))
            });
        if let Some((erro, erro_renderizacao)) = erro_painel {
            geo.folha = None;
            let mensagem = if erro_renderizacao {
                format!("Falha ao renderizar a página do PDF: {erro}")
            } else {
                erro
            };
            let linhas = quebrar_texto(
                &painter_viewport,
                &mensagem,
                &tema::fonte_ui(13.0),
                (leitor.width() - 96.0).max(120.0),
            );
            let altura = linhas.len() as f32 * 20.0;
            let mut y = viewport.center().y - altura / 2.0;
            for linha in linhas {
                painter_viewport.text(
                    Pos2::new(leitor.center().x, y + 10.0),
                    Align2::CENTER_CENTER,
                    linha,
                    tema::fonte_ui(13.0),
                    TEXTO_SECUNDARIO,
                );
                y += 20.0;
            }
            return;
        }

        let fallback = self.modo_fallback
            || self
                .render_cache
                .as_ref()
                .map(|cache| cache.pagina.modo_fallback)
                .unwrap_or(false);
        let folha_topo_rel = if fallback { 44.0 } else { 24.0 };
        let pontos_pagina = self.largura_pagina_pontos();
        let largura_folha = self
            .preferencias
            .largura_folha(leitor.width(), pontos_pagina);
        let escala_folha = self
            .preferencias
            .escala_texto(largura_folha, pontos_pagina);

        let imagem_renderizada = self.render_cache.as_ref().and_then(|cache| {
            if fallback {
                None
            } else {
                cache
                    .textura
                    .as_ref()
                    .map(|textura| (textura.id(), &cache.pagina, &cache.pagina.destaques))
            }
        });

        let altura_folha = if let Some((_, pagina, _)) = imagem_renderizada {
            if pagina.largura > 0 {
                largura_folha * pagina.altura as f32 / pagina.largura as f32
            } else {
                largura_folha * 1.414
            }
        } else if fallback {
            let altura_pagina = largura_folha * self.altura_pagina_pontos() / pontos_pagina.max(1.0);
            let texto = self
                .render_cache
                .as_ref()
                .and_then(|cache| cache.pagina.texto_pagina.as_deref())
                .unwrap_or("");
            // Texto mais longo que a página estica a folha, para nada ficar cortado.
            altura_pagina.max(self.altura_folha_texto_extraido(
                &painter_viewport,
                ctx,
                largura_folha,
                escala_folha,
                texto,
            ))
        } else if self.origem_fixture {
            self.altura_folha_fixture(&painter_viewport, ctx, largura_folha, escala_folha)
        } else {
            self.altura_folha_generica(&painter_viewport, ctx, largura_folha, escala_folha)
        };

        let largura_conteudo = (largura_folha + 48.0).max(viewport.width());
        let altura_conteudo =
            (folha_topo_rel + altura_folha + 24.0).max(viewport.height());
        let folha_esq_rel = if largura_folha + 48.0 > viewport.width() {
            24.0
        } else {
            ((viewport.width() - largura_folha) / 2.0).max(0.0)
        };

        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(viewport)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                egui::ScrollArea::both()
                    .id_salt(("estudio_pdf_scroll", self.scroll_pdf_geracao))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let tamanho = Vec2::new(largura_conteudo, altura_conteudo);
                        ui.set_min_size(tamanho);
                        let (_, conteudo_rect) = ui.allocate_space(tamanho);
                        let delta = conteudo_rect.min - viewport.min;
                        let origem = viewport.min + delta;
                        let folha = Rect::from_min_size(
                            Pos2::new(origem.x + folha_esq_rel, origem.y + folha_topo_rel),
                            Vec2::new(largura_folha, altura_folha),
                        );
                        geo.folha = Some(folha);
                        let painter_folha = ui.painter().clone();
                        desenhar_sombra_folha(&painter_folha, folha);
                        painter_folha.rect_filled(folha, 2.0, FUNDO_FOLHA);

                        if let Some((textura_id, _pagina, destaques)) = imagem_renderizada {
                            painter_folha.image(
                                textura_id,
                                folha,
                                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                            for destaque in destaques {
                                desenhar_retangulo_destaque(&painter_folha, folha, destaque);
                            }
                            if destaques.is_empty() {
                                if let Some(destaque) = &self.destaque {
                                    if destaque.trecho.is_none() {
                                        let texto = format!(
                                            "Página sincronizada [{}]",
                                            destaque.rotulo
                                        );
                                        painter_folha.text(
                                            Pos2::new(folha.left(), folha.top() - 12.0),
                                            Align2::LEFT_CENTER,
                                            texto,
                                            tema::fonte_mono(12.0),
                                            ACENTO_TEXTO_ATIVO,
                                        );
                                    }
                                }
                            }
                        } else if fallback {
                            if let Some(cache) = &self.render_cache {
                                let texto = cache.pagina.texto_pagina.as_deref().unwrap_or("");
                                self.desenhar_folha_texto_extraido(
                                    &painter_folha,
                                    ctx,
                                    folha,
                                    escala_folha,
                                    texto,
                                    &cache.pagina.destaques,
                                );
                            } else {
                                self.desenhar_folha_generica(
                                    &painter_folha,
                                    ctx,
                                    folha,
                                    escala_folha,
                                );
                            }
                        } else if self.origem_fixture {
                            self.desenhar_folha_fixture(
                                &painter_folha,
                                ctx,
                                folha,
                                escala_folha,
                            );
                        } else {
                            self.desenhar_folha_generica(
                                &painter_folha,
                                ctx,
                                folha,
                                escala_folha,
                            );
                        }
                    });
            },
        );

        // Aviso discreto de modo fallback textual.
        if fallback {
            let texto_aviso = "Modo fallback textual ativo";
            let fonte_aviso = tema::fonte_ui(12.0);
            let largura_texto_aviso = largura_texto(&painter, texto_aviso, fonte_aviso.clone());
            let largura_aviso = 12.0 + 6.0 + 6.0 + largura_texto_aviso + 12.0;
            let aviso_rect = Rect::from_min_size(
                Pos2::new(leitor.right() - 16.0 - largura_aviso, barra.bottom() + 8.0),
                Vec2::new(largura_aviso, 24.0),
            );
            painter.rect_filled(aviso_rect, 4.0, FUNDO_CHROME);
            painter.rect_stroke(
                aviso_rect,
                4.0,
                Stroke::new(1.0_f32, DIVISORIA),
                StrokeKind::Inside,
            );
            painter.circle_filled(
                Pos2::new(aviso_rect.left() + 12.0 + 3.0, aviso_rect.center().y),
                3.0,
                PRIORIDADE_RELATORIO,
            );
            painter.text(
                Pos2::new(aviso_rect.left() + 12.0 + 6.0 + 6.0, aviso_rect.center().y),
                Align2::LEFT_CENTER,
                texto_aviso,
                fonte_aviso,
                TEXTO_SECUNDARIO,
            );
            geo.aviso_fallback = Some(aviso_rect);
        } else {
            geo.aviso_fallback = None;
        }

        // Campo de busca interna (sobreposto ao topo do viewport).
        if self.busca_pdf_aberta {
            let largura_campo = 260.0_f32.min((leitor.width() - 48.0).max(120.0));
            let campo_rect = Rect::from_min_size(
                Pos2::new(leitor.left() + 24.0, barra.bottom() + 8.0),
                Vec2::new(largura_campo, 32.0),
            );
            let painter_campo =
                painter.with_clip_rect(painter.clip_rect().intersect(campo_rect.expand(2.0)));
            painter_campo.rect_filled(campo_rect, RAIO_BOTAO, FUNDO_FOLHA);
            painter_campo.rect_stroke(
                campo_rect,
                RAIO_BOTAO,
                Stroke::new(
                    if self.busca_pdf_focada { 1.5_f32 } else { 1.0_f32 },
                    if self.busca_pdf_focada {
                        ACENTO_PRIMARIO
                    } else {
                        DIVISORIA
                    },
                ),
                StrokeKind::Inside,
            );
            desenhar_icone_busca(
                &painter_campo,
                Pos2::new(campo_rect.left() + 14.0, campo_rect.center().y),
                TEXTO_SECUNDARIO,
            );
            let fonte_campo = tema::fonte_ui(13.0);
            let texto_contagem = if self.busca_pdf.trim().is_empty() {
                String::new()
            } else if self.resultados_busca.is_empty() {
                "Nenhum resultado".to_string()
            } else {
                format!(
                    "{} de {}",
                    self.indice_busca.min(self.resultados_busca.len() - 1) + 1,
                    self.resultados_busca.len()
                )
            };
            let largura_contagem = if texto_contagem.is_empty() {
                0.0
            } else {
                largura_texto(&painter_campo, &texto_contagem, tema::fonte_ui(12.0)) + 12.0
            };
            let limite_texto = campo_rect.right() - 10.0 - largura_contagem;
            let (texto_exibido, cor_exibida) = if self.busca_pdf.is_empty() {
                ("Buscar no PDF".to_string(), TEXTO_DISCRETO)
            } else {
                (
                    truncar_texto(
                        &painter_campo,
                        &self.busca_pdf,
                        &fonte_campo,
                        (limite_texto - (campo_rect.left() + 28.0)).max(0.0),
                    ),
                    TEXTO_PRIMARIO,
                )
            };
            painter_campo.text(
                Pos2::new(campo_rect.left() + 28.0, campo_rect.center().y),
                Align2::LEFT_CENTER,
                texto_exibido,
                fonte_campo,
                cor_exibida,
            );
            if !texto_contagem.is_empty() {
                painter_campo.text(
                    Pos2::new(campo_rect.right() - 10.0, campo_rect.center().y),
                    Align2::RIGHT_CENTER,
                    texto_contagem,
                    tema::fonte_ui(12.0),
                    TEXTO_SECUNDARIO,
                );
            }
            let resp_campo = ui.interact(campo_rect, Id::new("estudio_campo_busca"), Sense::click());
            if resp_campo.clicked() {
                *pendente = Some(Pendente::FocarBuscaPdf);
            }
            geo.campo_busca_pdf = Some(campo_rect);
        } else {
            geo.campo_busca_pdf = None;
        }
    }

    fn altura_folha_fixture(
        &self,
        painter: &Painter,
        ctx: &Context,
        largura_folha: f32,
        escala: f32,
    ) -> f32 {
        let e = escala;
        let inner_width = (largura_folha - PADDING_FOLHA_X * e * 2.0).max(40.0 * e);
        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0 * e);
        let fonte_corpo = tema::fonte_ui(14.0 * e);
        let linha_titulo = LINHA_TITULO_FOLHA * e;
        let linha_corpo = LINHA_CORPO * e;
        let linhas_titulo = quebrar_texto(painter, FOLHA_TITULO, &fonte_titulo, inner_width);
        let linhas_p1 = quebrar_texto(painter, FOLHA_PARAGRAFO_1, &fonte_corpo, inner_width);
        let linhas_p2 = quebrar_texto(
            painter,
            &self.folha_destaque_texto,
            &fonte_corpo,
            inner_width,
        );
        let linhas_p3 = quebrar_texto(painter, FOLHA_PARAGRAFO_3, &fonte_corpo, inner_width);
        let destaque = self.destaque.as_ref();
        let tem_trecho = destaque.and_then(|d| d.trecho.as_ref()).is_some();
        let tem_marcador = destaque.is_some() && !tem_trecho;
        let altura_titulo = linhas_titulo.len() as f32 * linha_titulo;
        let altura_p1 = linhas_p1.len() as f32 * linha_corpo;
        let altura_bloco2 = if tem_trecho {
            20.0 * e + linhas_p2.len() as f32 * linha_corpo
        } else {
            linhas_p2.len() as f32 * linha_corpo
        };
        let altura_p3 = linhas_p3.len() as f32 * linha_corpo;
        let content_h =
            altura_titulo + altura_p1 + altura_bloco2 + altura_p3 + 3.0 * 16.0 * e;
        let gap_cabecalho = if tem_marcador { 30.0 } else { 20.0 } * e;
        PADDING_FOLHA_Y * e
            + 25.0 * e
            + gap_cabecalho
            + content_h
            + 36.0 * e
            + 41.0 * e
            + PADDING_FOLHA_Y * e
    }

    fn desenhar_folha_fixture(
        &self,
        painter: &Painter,
        ctx: &Context,
        folha: Rect,
        escala: f32,
    ) {
        let e = escala;
        let inner_width = (folha.width() - PADDING_FOLHA_X * e * 2.0).max(40.0 * e);
        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0 * e);
        let fonte_corpo = tema::fonte_ui(14.0 * e);
        let fonte_mono = tema::fonte_mono(12.0 * e);
        let linha_titulo = LINHA_TITULO_FOLHA * e;
        let linha_corpo = LINHA_CORPO * e;
        let linhas_titulo = quebrar_texto(painter, FOLHA_TITULO, &fonte_titulo, inner_width);
        let linhas_p1 = quebrar_texto(painter, FOLHA_PARAGRAFO_1, &fonte_corpo, inner_width);
        let linhas_p2 = quebrar_texto(
            painter,
            &self.folha_destaque_texto,
            &fonte_corpo,
            inner_width,
        );
        let linhas_p3 = quebrar_texto(painter, FOLHA_PARAGRAFO_3, &fonte_corpo, inner_width);
        let destaque = self.destaque.as_ref();
        let tem_trecho = destaque.and_then(|d| d.trecho.as_ref()).is_some();
        let tem_marcador = destaque.is_some() && !tem_trecho;
        let gap_cabecalho = if tem_marcador { 30.0 } else { 20.0 } * e;

        let esquerda = folha.left() + PADDING_FOLHA_X * e;
        let direita = folha.right() - PADDING_FOLHA_X * e;
        let mut y = folha.top() + PADDING_FOLHA_Y * e;

        // Cabeçalho impresso da página.
        let pagina_impressa =
            (self.pagina_atual as i32 - self.offset_pdf.unwrap_or(0)).max(1);
        painter.text(
            Pos2::new(esquerda, y + 8.0 * e),
            Align2::LEFT_CENTER,
            &self.cabecalho_pagina,
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.text(
            Pos2::new(direita, y + 8.0 * e),
            Align2::RIGHT_CENTER,
            pagina_impressa.to_string(),
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        let linha_cabecalho = y + 24.0 * e;
        painter.line_segment(
            [
                Pos2::new(esquerda, linha_cabecalho),
                Pos2::new(direita, linha_cabecalho),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        y += 25.0 * e;

        if tem_marcador {
            let destaque = destaque.expect("marcador tem destaque");
            let texto = format!("Página sincronizada [{}]", destaque.rotulo);
            let y_marcador = y + (6.0 + 8.0) * e;
            painter.circle_filled(
                Pos2::new(esquerda + 4.0 * e, y_marcador),
                4.0 * e,
                ACENTO_PRIMARIO,
            );
            painter.text(
                Pos2::new(esquerda + (8.0 + 4.0) * e, y_marcador),
                Align2::LEFT_CENTER,
                texto,
                fonte_mono.clone(),
                ACENTO_TEXTO_ATIVO,
            );
        }
        y += gap_cabecalho;

        // Título e primeiro parágrafo.
        for linha in &linhas_titulo {
            desenhar_titulo_editorial(
                painter,
                Pos2::new(esquerda, y + linha_titulo / 2.0),
                linha,
                fonte_titulo.clone(),
                TEXTO_PRIMARIO,
                0.4 * e,
            );
            y += linha_titulo;
        }
        y += 16.0 * e;
        for linha in &linhas_p1 {
            painter.text(
                Pos2::new(esquerda, y + linha_corpo / 2.0),
                Align2::LEFT_CENTER,
                linha,
                fonte_corpo.clone(),
                TEXTO_PRIMARIO,
            );
            y += linha_corpo;
        }
        y += 16.0 * e;

        // Bloco de citação sincronizada / segundo parágrafo.
        if tem_trecho {
            let destaque = destaque.expect("destaque com trecho");
            let rotulo = format!("Citação sincronizada [{}]", destaque.rotulo);
            let y_label = y + 7.0 * e;
            painter.circle_filled(
                Pos2::new(esquerda + 4.0 * e, y_label),
                4.0 * e,
                ACENTO_PRIMARIO,
            );
            painter.text(
                Pos2::new(esquerda + (8.0 + 4.0) * e, y_label),
                Align2::LEFT_CENTER,
                rotulo,
                fonte_mono.clone(),
                ACENTO_PRIMARIO,
            );
            y += 20.0 * e;
            for linha in &linhas_p2 {
                let largura_linha = largura_texto(painter, linha, fonte_corpo.clone());
                let destaque_rect = Rect::from_min_size(
                    Pos2::new(esquerda, y + 1.0 * e),
                    Vec2::new(largura_linha, 19.0 * e),
                );
                painter.rect_filled(destaque_rect, 0.0, DESTAQUE_FOLHA);
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(esquerda, y + 20.0 * e),
                        Vec2::new(largura_linha, 2.0 * e),
                    ),
                    0.0,
                    ACENTO_PRIMARIO,
                );
                painter.text(
                    Pos2::new(esquerda, y + linha_corpo / 2.0),
                    Align2::LEFT_CENTER,
                    linha,
                    fonte_corpo.clone(),
                    TEXTO_PRIMARIO,
                );
                y += linha_corpo;
            }
        } else {
            for linha in &linhas_p2 {
                painter.text(
                    Pos2::new(esquerda, y + linha_corpo / 2.0),
                    Align2::LEFT_CENTER,
                    linha,
                    fonte_corpo.clone(),
                    TEXTO_PRIMARIO,
                );
                y += linha_corpo;
            }
        }
        y += 16.0 * e;

        for linha in &linhas_p3 {
            painter.text(
                Pos2::new(esquerda, y + linha_corpo / 2.0),
                Align2::LEFT_CENTER,
                linha,
                fonte_corpo.clone(),
                TEXTO_SECUNDARIO,
            );
            y += linha_corpo;
        }

        // Rodapé discreto da folha.
        let linha_rodape = y + 36.0 * e;
        painter.line_segment(
            [
                Pos2::new(esquerda, linha_rodape),
                Pos2::new(direita, linha_rodape),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        let rodape_y = linha_rodape + (1.0 + 24.0 + 8.0) * e;
        painter.text(
            Pos2::new(esquerda, rodape_y),
            Align2::LEFT_CENTER,
            FOLHA_EDITORA,
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.text(
            Pos2::new(direita, rodape_y),
            Align2::RIGHT_CENTER,
            format!("Folha PDF {}", self.pagina_atual),
            fonte_mono,
            TEXTO_SECUNDARIO,
        );
    }

    fn gap_cabecalho_texto_extraido(&self, escala: f32) -> f32 {
        if let Some(destaque) = &self.destaque {
            if destaque.trecho.is_none() {
                30.0 * escala
            } else {
                20.0 * escala
            }
        } else {
            20.0 * escala
        }
    }

    fn altura_folha_texto_extraido(
        &self,
        painter: &Painter,
        _ctx: &Context,
        largura_folha: f32,
        escala: f32,
        texto: &str,
    ) -> f32 {
        let e = escala;
        let inner_width = (largura_folha - PADDING_FOLHA_X * e * 2.0).max(40.0 * e);
        let fonte_corpo = tema::fonte_ui(14.0 * e);
        let texto_exibido = if texto.trim().is_empty() {
            "Página sem texto extraído"
        } else {
            texto
        };
        let linhas = quebrar_texto(painter, texto_exibido, &fonte_corpo, inner_width);
        let altura_corpo = linhas.len().max(1) as f32 * LINHA_CORPO * e;
        let gap_cabecalho = self.gap_cabecalho_texto_extraido(e);
        PADDING_FOLHA_Y * e
            + 25.0 * e
            + gap_cabecalho
            + altura_corpo
            + 36.0 * e
            + 41.0 * e
            + PADDING_FOLHA_Y * e
    }

    fn desenhar_folha_texto_extraido(
        &self,
        painter: &Painter,
        _ctx: &Context,
        folha: Rect,
        escala: f32,
        texto: &str,
        destaques: &[RetanguloNormalizado],
    ) {
        let e = escala;
        let inner_width = (folha.width() - PADDING_FOLHA_X * e * 2.0).max(40.0 * e);
        let fonte_corpo = tema::fonte_ui(14.0 * e);
        let fonte_mono = tema::fonte_mono(12.0 * e);
        let linha_corpo = LINHA_CORPO * e;
        let texto_exibido = if texto.trim().is_empty() {
            "Página sem texto extraído"
        } else {
            texto
        };
        let linhas = quebrar_texto(painter, texto_exibido, &fonte_corpo, inner_width);
        let altura_corpo = linhas.len().max(1) as f32 * linha_corpo;
        let gap_cabecalho = self.gap_cabecalho_texto_extraido(e);

        let esquerda = folha.left() + PADDING_FOLHA_X * e;
        let direita = folha.right() - PADDING_FOLHA_X * e;
        let mut y = folha.top() + PADDING_FOLHA_Y * e;
        painter.text(
            Pos2::new(esquerda, y + 8.0 * e),
            Align2::LEFT_CENTER,
            &self.cabecalho_pagina,
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.text(
            Pos2::new(direita, y + 8.0 * e),
            Align2::RIGHT_CENTER,
            self.pagina_atual.to_string(),
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.line_segment(
            [
                Pos2::new(esquerda, y + 24.0 * e),
                Pos2::new(direita, y + 24.0 * e),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        y += 25.0 * e;

        let mostrar_marcador = self
            .destaque
            .as_ref()
            .map(|destaque| destaque.trecho.is_none())
            .unwrap_or(false);
        if mostrar_marcador {
            if let Some(destaque) = &self.destaque {
                let texto_marcador = format!("Página sincronizada [{}]", destaque.rotulo);
                painter.circle_filled(
                    Pos2::new(esquerda + 4.0 * e, y + 14.0 * e),
                    4.0 * e,
                    ACENTO_PRIMARIO,
                );
                painter.text(
                    Pos2::new(esquerda + 12.0 * e, y + 14.0 * e),
                    Align2::LEFT_CENTER,
                    texto_marcador,
                    fonte_mono.clone(),
                    ACENTO_TEXTO_ATIVO,
                );
            }
        }
        y += gap_cabecalho;

        let corpo_rect = Rect::from_min_size(
            Pos2::new(esquerda, y),
            Vec2::new(inner_width, altura_corpo),
        );
        for retangulo in destaques {
            let rect = Rect::from_min_size(
                Pos2::new(
                    corpo_rect.left() + retangulo.x * corpo_rect.width(),
                    corpo_rect.top() + retangulo.y * corpo_rect.height(),
                ),
                Vec2::new(
                    retangulo.w * corpo_rect.width(),
                    retangulo.h.max(0.02) * corpo_rect.height(),
                ),
            );
            painter.rect_filled(rect, 0.0, DESTAQUE_FOLHA);
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.left(), rect.bottom() - 2.0 * e),
                    Vec2::new(rect.width(), 2.0 * e),
                ),
                0.0,
                ACENTO_PRIMARIO,
            );
        }
        for linha in &linhas {
            painter.text(
                Pos2::new(esquerda, y + linha_corpo / 2.0),
                Align2::LEFT_CENTER,
                linha,
                fonte_corpo.clone(),
                TEXTO_PRIMARIO,
            );
            y += linha_corpo;
        }

        let linha_rodape = y + 36.0 * e;
        painter.line_segment(
            [
                Pos2::new(esquerda, linha_rodape),
                Pos2::new(direita, linha_rodape),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        let rodape_y = linha_rodape + 33.0 * e;
        painter.text(
            Pos2::new(esquerda, rodape_y),
            Align2::LEFT_CENTER,
            "Texto extraído",
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.text(
            Pos2::new(direita, rodape_y),
            Align2::RIGHT_CENTER,
            format!("Folha PDF {}", self.pagina_atual),
            fonte_mono,
            TEXTO_SECUNDARIO,
        );
    }

    fn textos_folha_generica(&self) -> (String, String) {
        let titulo = if self.capitulo.trim().is_empty() {
            "Página do PDF".to_string()
        } else {
            self.capitulo.clone()
        };
        let mut textos = Vec::new();
        if self.origem_fixture {
            textos.push(FOLHA_PARAGRAFO_1.to_string());
        } else {
            for secao in &self.secoes {
                for item in &secao.itens {
                    if !item.texto.trim().is_empty() {
                        textos.push(item.texto.clone());
                    }
                }
            }
            if textos.is_empty() {
                textos.push("Conteúdo da página do PDF".to_string());
            }
        }
        (titulo, textos.join(" "))
    }

    fn altura_folha_generica(
        &self,
        painter: &Painter,
        ctx: &Context,
        largura_folha: f32,
        escala: f32,
    ) -> f32 {
        let e = escala;
        let inner_width = (largura_folha - PADDING_FOLHA_X * e * 2.0).max(40.0 * e);
        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0 * e);
        let fonte_corpo = tema::fonte_ui(14.0 * e);
        let (titulo, corpo) = self.textos_folha_generica();
        let linhas_titulo = quebrar_texto(painter, &titulo, &fonte_titulo, inner_width);
        let linhas_corpo = quebrar_texto(painter, &corpo, &fonte_corpo, inner_width);
        let altura_titulo = linhas_titulo.len() as f32 * LINHA_TITULO_FOLHA * e;
        let altura_corpo = linhas_corpo.len() as f32 * LINHA_CORPO * e;
        PADDING_FOLHA_Y * e
            + 25.0 * e
            + 20.0 * e
            + altura_titulo
            + 16.0 * e
            + altura_corpo
            + 36.0 * e
            + 41.0 * e
            + PADDING_FOLHA_Y * e
    }

    fn desenhar_folha_generica(
        &self,
        painter: &Painter,
        ctx: &Context,
        folha: Rect,
        escala: f32,
    ) {
        let e = escala;
        let inner_width = (folha.width() - PADDING_FOLHA_X * e * 2.0).max(40.0 * e);
        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0 * e);
        let fonte_corpo = tema::fonte_ui(14.0 * e);
        let fonte_mono = tema::fonte_mono(12.0 * e);
        let linha_titulo = LINHA_TITULO_FOLHA * e;
        let linha_corpo = LINHA_CORPO * e;
        let (titulo, corpo) = self.textos_folha_generica();
        let linhas_titulo = quebrar_texto(painter, &titulo, &fonte_titulo, inner_width);
        let linhas_corpo = quebrar_texto(painter, &corpo, &fonte_corpo, inner_width);

        let esquerda = folha.left() + PADDING_FOLHA_X * e;
        let direita = folha.right() - PADDING_FOLHA_X * e;
        let mut y = folha.top() + PADDING_FOLHA_Y * e;
        painter.text(
            Pos2::new(esquerda, y + 8.0 * e),
            Align2::LEFT_CENTER,
            &self.cabecalho_pagina,
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.text(
            Pos2::new(direita, y + 8.0 * e),
            Align2::RIGHT_CENTER,
            self.pagina_atual.to_string(),
            fonte_mono.clone(),
            TEXTO_SECUNDARIO,
        );
        painter.line_segment(
            [
                Pos2::new(esquerda, y + 24.0 * e),
                Pos2::new(direita, y + 24.0 * e),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        y += (25.0 + 20.0) * e;

        for linha in &linhas_titulo {
            if linha.chars().any(emoji_vetorial) {
                desenhar_texto_com_emojis(
                    painter,
                    linha,
                    &fonte_titulo,
                    TEXTO_PRIMARIO,
                    false,
                    esquerda,
                    y + linha_titulo / 2.0,
                );
            } else {
                desenhar_titulo_editorial(
                    painter,
                    Pos2::new(esquerda, y + linha_titulo / 2.0),
                    linha,
                    fonte_titulo.clone(),
                    TEXTO_PRIMARIO,
                    0.4 * e,
                );
            }
            y += linha_titulo;
        }
        y += 16.0 * e;
        for linha in &linhas_corpo {
            if linha.chars().any(emoji_vetorial) {
                desenhar_texto_com_emojis(
                    painter,
                    linha,
                    &fonte_corpo,
                    TEXTO_PRIMARIO,
                    false,
                    esquerda,
                    y + linha_corpo / 2.0,
                );
            } else {
                painter.text(
                    Pos2::new(esquerda, y + linha_corpo / 2.0),
                    Align2::LEFT_CENTER,
                    linha,
                    fonte_corpo.clone(),
                    TEXTO_PRIMARIO,
                );
            }
            y += linha_corpo;
        }
        let linha_rodape = y + 36.0 * e;
        painter.line_segment(
            [
                Pos2::new(esquerda, linha_rodape),
                Pos2::new(direita, linha_rodape),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        painter.text(
            Pos2::new(esquerda, linha_rodape + 33.0 * e),
            Align2::LEFT_CENTER,
            format!("Folha PDF {}", self.pagina_atual),
            fonte_mono,
            TEXTO_SECUNDARIO,
        );
    }
}

fn desenhar_sombra_folha(painter: &Painter, folha: Rect) {
    let sombra_1 = Rect::from_min_size(
        Pos2::new(folha.left() - 1.0, folha.top() + 1.0),
        folha.size() + Vec2::new(2.0, 2.0),
    );
    painter.rect_filled(
        sombra_1,
        3.0,
        Color32::from_rgba_unmultiplied(28, 25, 23, 10),
    );
    let sombra_2 = Rect::from_min_size(
        Pos2::new(folha.left(), folha.top() + 2.0),
        folha.size() + Vec2::new(0.0, 2.0),
    );
    painter.rect_filled(
        sombra_2,
        3.0,
        Color32::from_rgba_unmultiplied(28, 25, 23, 8),
    );
}

fn desenhar_retangulo_destaque(
    painter: &Painter,
    pagina: Rect,
    retangulo: &RetanguloNormalizado,
) {
    let rect = Rect::from_min_size(
        Pos2::new(
            pagina.left() + retangulo.x * pagina.width(),
            pagina.top() + retangulo.y * pagina.height(),
        ),
        Vec2::new(
            retangulo.w * pagina.width(),
            retangulo.h.max(0.02) * pagina.height(),
        ),
    );
    painter.rect_filled(rect, 0.0, DESTAQUE_FOLHA);
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - 2.0),
            Vec2::new(rect.width(), 2.0),
        ),
        0.0,
        ACENTO_PRIMARIO,
    );
}

#[derive(Clone)]
struct TokenInline {
    texto: String,
    fonte: FontId,
    cor: Color32,
    negrito: bool,
    espaco_antes: bool,
    gap_antes: f32,
    chip: Option<(usize, f32)>,
}

impl TokenInline {
    fn chip(indice: usize, largura: f32) -> Self {
        Self {
            texto: String::new(),
            fonte: tema::fonte_ui(12.0),
            cor: ACENTO_TEXTO_ATIVO,
            negrito: false,
            espaco_antes: true,
            gap_antes: 0.0,
            chip: Some((indice, largura)),
        }
    }
}

fn largura_chip(painter: &Painter, citacao: &CitacaoEstudio) -> f32 {
    let galeria = painter.layout_no_wrap(
        citacao.rotulo.clone(),
        tema::fonte_mono(12.0),
        Color32::PLACEHOLDER,
    );
    12.0 + galeria.size().x + if citacao.sincronizada { 4.0 + 12.0 } else { 0.0 }
}

fn adicionar_tokens_texto(
    painter: &Painter,
    tokens: &mut Vec<TokenInline>,
    texto: &str,
    fonte: FontId,
    cor: Color32,
    negrito_padrao: bool,
    negritos: &[(usize, usize)],
    citacoes_indices: &[usize],
    posicoes_citacoes: &[usize],
    citacoes: &[CitacaoEstudio],
) {
    fn emitir_segmento(
        tokens: &mut Vec<TokenInline>,
        segmento: &str,
        offset: usize,
        fonte: &FontId,
        cor: Color32,
        negrito_padrao: bool,
        negritos: &[(usize, usize)],
        forcar_espaco_inicial: bool,
    ) {
        let mut inicio_palavra: Option<usize> = None;
        let mut espaco_palavra = false;
        let mut pendente_espaco = false;
        let mut primeira_palavra_segmento = true;
        let emitir = |tokens: &mut Vec<TokenInline>,
                      inicio_rel: usize,
                      fim_rel: usize,
                      espaco_antes: bool| {
            let inicio_abs = offset + inicio_rel;
            let fim_abs = offset + fim_rel;
            let negrito = negrito_padrao
                || negritos
                    .iter()
                    .any(|(a, b)| inicio_abs < *b && fim_abs > *a);
            tokens.push(TokenInline {
                texto: segmento[inicio_rel..fim_rel].to_string(),
                fonte: fonte.clone(),
                cor,
                negrito,
                espaco_antes,
                gap_antes: 0.0,
                chip: None,
            });
        };
        for (indice_rel, caractere) in segmento.char_indices() {
            if caractere.is_whitespace() {
                if let Some(inicio) = inicio_palavra.take() {
                    emitir(tokens, inicio, indice_rel, espaco_palavra);
                }
                pendente_espaco = true;
            } else if inicio_palavra.is_none() {
                inicio_palavra = Some(indice_rel);
                espaco_palavra = !tokens.is_empty()
                    && (pendente_espaco
                        || (forcar_espaco_inicial && primeira_palavra_segmento));
                primeira_palavra_segmento = false;
                pendente_espaco = false;
            }
        }
        if let Some(inicio) = inicio_palavra {
            emitir(tokens, inicio, segmento.len(), espaco_palavra);
        }
    }

    let mut ordenadas: Vec<(usize, usize)> = Vec::new();
    let mut finais: Vec<usize> = Vec::new();
    for (posicao_no_item, &indice) in citacoes_indices.iter().enumerate() {
        if citacoes.get(indice).is_none() {
            continue;
        }
        let posicao = posicoes_citacoes
            .get(posicao_no_item)
            .copied()
            .unwrap_or(usize::MAX);
        if posicao == usize::MAX {
            finais.push(indice);
        } else {
            ordenadas.push((posicao.min(texto.len()), indice));
        }
    }
    ordenadas.sort_by_key(|(posicao, indice)| (*posicao, *indice));

    let mut cursor = 0usize;
    for (posicao, indice) in ordenadas {
        if posicao < cursor {
            continue;
        }
        if posicao > cursor {
            emitir_segmento(
                tokens,
                &texto[cursor..posicao],
                cursor,
                &fonte,
                cor,
                negrito_padrao,
                negritos,
                cursor == 0,
            );
            cursor = posicao;
        }
        if let Some(citacao) = citacoes.get(indice) {
            let largura = largura_chip(painter, citacao);
            let mut chip = TokenInline::chip(indice, largura);
            chip.espaco_antes = !tokens.is_empty();
            tokens.push(chip);
        }
    }
    if cursor < texto.len() {
        emitir_segmento(
            tokens,
            &texto[cursor..],
            cursor,
            &fonte,
            cor,
            negrito_padrao,
            negritos,
            cursor == 0,
        );
    }
    for indice in finais {
        if let Some(citacao) = citacoes.get(indice) {
            let largura = largura_chip(painter, citacao);
            let mut chip = TokenInline::chip(indice, largura);
            chip.espaco_antes = !tokens.is_empty();
            tokens.push(chip);
        }
    }
}

fn tokens_do_item(
    painter: &Painter,
    item: &ItemRelatorio,
    citacoes: &[CitacaoEstudio],
) -> Vec<TokenInline> {
    let mut tokens = Vec::new();
    if !item.segmentos_cabecalho.is_empty() {
        for (indice_segmento, segmento) in item.segmentos_cabecalho.iter().enumerate() {
            let inicio = tokens.len();
            adicionar_tokens_texto(
                painter,
                &mut tokens,
                segmento,
                tema::fonte_ui(14.0),
                TEXTO_PRIMARIO,
                false,
                &[],
                &[],
                &[],
                citacoes,
            );
            if indice_segmento > 0 {
                if let Some(primeiro) = tokens.get_mut(inicio) {
                    primeiro.espaco_antes = false;
                    primeiro.gap_antes = 16.0;
                }
            }
        }
        for (indice, &indice_citacao) in item.citacoes.iter().enumerate() {
            if let Some(citacao) = citacoes.get(indice_citacao) {
                let largura = largura_chip(painter, citacao);
                let mut chip = TokenInline::chip(indice_citacao, largura);
                if indice == 0 {
                    chip.espaco_antes = false;
                    chip.gap_antes = 16.0;
                }
                tokens.push(chip);
            }
        }
        return tokens;
    }

    adicionar_tokens_texto(
        painter,
        &mut tokens,
        &item.texto,
        tema::fonte_ui(14.0),
        TEXTO_PRIMARIO,
        false,
        &[],
        &item.citacoes,
        &item.posicoes_citacoes,
        citacoes,
    );
    let palavras: Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| token.chip.is_none())
        .map(|(indice, _)| indice)
        .collect();
    if item.enfase_inicial {
        let enfase_ate = if palavras
            .get(1)
            .map(|&indice| tokens[indice].texto.ends_with(':'))
            .unwrap_or(false)
        {
            2
        } else {
            1
        };
        for &indice in palavras.iter().take(enfase_ate) {
            tokens[indice].negrito = true;
        }
    }
    if item.mono_inicial {
        if let Some(&indice) = palavras.first() {
            tokens[indice].fonte = tema::fonte_mono(12.0);
        }
    }
    tokens
}

const TABELA_MIN_COLUNA: f32 = 90.0;
const TABELA_PAD_X: f32 = 8.0;
const TABELA_PAD_Y: f32 = 8.0;

#[derive(Clone)]
struct CelulaLayout {
    tokens: Vec<TokenInline>,
    altura: f32,
}

#[derive(Clone)]
struct LinhaTabelaLayout {
    celulas: Vec<CelulaLayout>,
    altura: f32,
}

#[derive(Clone)]
struct BlocoTabelaLayout {
    tokens: Vec<TokenInline>,
    largura: f32,
    altura: f32,
    espaco_antes: f32,
}

#[derive(Clone)]
struct TabelaLayout {
    colunas: bool,
    larguras: Vec<f32>,
    cabecalho: Vec<CelulaLayout>,
    altura_cabecalho: f32,
    linhas: Vec<LinhaTabelaLayout>,
    blocos: Vec<BlocoTabelaLayout>,
    altura_total: f32,
}

fn altura_tokens(painter: &Painter, tokens: &[TokenInline], largura_max: f32) -> f32 {
    if tokens.is_empty() || largura_max <= 0.0 {
        LINHA_CORPO
    } else {
        posicionar_tokens_inline(painter, tokens, largura_max).len() as f32 * LINHA_CORPO
    }
}

fn construir_celula_layout(
    painter: &Painter,
    texto: &str,
    negritos: &[(usize, usize)],
    citacoes_indices: &[usize],
    posicoes_citacoes: &[usize],
    citacoes: &[CitacaoEstudio],
    fonte: FontId,
    cor: Color32,
    negrito: bool,
    largura: f32,
) -> CelulaLayout {
    let mut tokens = Vec::new();
    adicionar_tokens_texto(
        painter,
        &mut tokens,
        texto,
        fonte,
        cor,
        negrito,
        negritos,
        citacoes_indices,
        posicoes_citacoes,
        citacoes,
    );
    let altura = altura_tokens(painter, &tokens, largura.max(1.0));
    CelulaLayout { tokens, altura }
}

fn largura_natural_celula(
    painter: &Painter,
    texto: &str,
    citacoes_indices: &[usize],
    citacoes: &[CitacaoEstudio],
    tamanho_fonte: f32,
) -> f32 {
    let mut largura = largura_texto(painter, texto, tema::fonte_ui(tamanho_fonte));
    for &indice in citacoes_indices {
        if let Some(citacao) = citacoes.get(indice) {
            largura += largura_chip(painter, citacao) + 4.0;
        }
    }
    largura + TABELA_PAD_X * 2.0
}

fn largura_palavra_mais_longa(
    painter: &Painter,
    texto: &str,
    fonte: &FontId,
) -> f32 {
    texto
        .split_whitespace()
        .map(|palavra| {
            let normal = largura_texto_com_emojis(painter, palavra, fonte, false);
            let enfatizada = largura_texto_com_emojis(painter, palavra, fonte, true);
            normal.max(enfatizada)
        })
        .fold(0.0_f32, f32::max)
}

fn montar_layout_tabela(
    painter: &Painter,
    tabela: &TabelaRelatorio,
    citacoes: &[CitacaoEstudio],
    largura: f32,
) -> TabelaLayout {
    let n_colunas = tabela
        .cabecalho
        .len()
        .max(tabela.linhas.iter().map(Vec::len).max().unwrap_or(0))
        .max(1);
    let largura = largura.max(1.0);
    let cabecalho_inline: Vec<String> = (0..n_colunas)
        .map(|coluna| {
            tabela
                .cabecalho
                .get(coluna)
                .map(|texto| limpar_inline_relatorio(texto))
                .unwrap_or_default()
        })
        .collect();

    let fonte_cabecalho = tema::fonte_ui(13.0);
    let fonte_corpo = tema::fonte_ui(14.0);
    let mut minimas = vec![TABELA_MIN_COLUNA; n_colunas];
    for coluna in 0..n_colunas {
        let mut minima = TABELA_MIN_COLUNA;
        if let Some(cabecalho) = cabecalho_inline.get(coluna) {
            if !cabecalho.is_empty() {
                minima = minima.max(
                    largura_palavra_mais_longa(painter, cabecalho, &fonte_cabecalho)
                        + TABELA_PAD_X * 2.0,
                );
            }
        }
        for linha in &tabela.linhas {
            if let Some(celula) = linha.get(coluna) {
                if !celula.texto.is_empty() {
                    minima = minima.max(
                        largura_palavra_mais_longa(painter, &celula.texto, &fonte_corpo)
                            + TABELA_PAD_X * 2.0,
                    );
                }
            }
        }
        minimas[coluna] = minima;
    }
    let soma_minimas: f32 = minimas.iter().sum();
    if largura + 0.5 >= soma_minimas {
        let mut naturais = minimas.clone();
        for coluna in 0..n_colunas {
            let largura_cabecalho = largura_natural_celula(
                painter,
                &cabecalho_inline[coluna],
                &[],
                citacoes,
                13.0,
            );
            naturais[coluna] = naturais[coluna].max(largura_cabecalho);
            for linha in &tabela.linhas {
                if let Some(celula) = linha.get(coluna) {
                    let natural = largura_natural_celula(
                        painter,
                        &celula.texto,
                        &celula.citacoes,
                        citacoes,
                        14.0,
                    );
                    naturais[coluna] = naturais[coluna].max(natural);
                }
            }
        }

        let extra = (largura - soma_minimas).max(0.0);
        let pesos: Vec<f32> = naturais
            .iter()
            .enumerate()
            .map(|(indice, natural)| (natural - minimas[indice]).max(0.0))
            .collect();
        let soma_pesos: f32 = pesos.iter().sum();
        let mut larguras = minimas.clone();
        if soma_pesos > 0.0 {
            for (indice, largura_coluna) in larguras.iter_mut().enumerate() {
                *largura_coluna += extra * pesos[indice] / soma_pesos;
            }
        } else {
            for largura_coluna in &mut larguras {
                *largura_coluna += extra / n_colunas as f32;
            }
        }
        let soma_larguras: f32 = larguras.iter().sum();
        if let Some(ultima) = larguras.last_mut() {
            *ultima += largura - soma_larguras;
        }

        let cabecalho: Vec<CelulaLayout> = (0..n_colunas)
            .map(|coluna| {
                let largura_conteudo = (larguras[coluna] - TABELA_PAD_X * 2.0).max(1.0);
                construir_celula_layout(
                    painter,
                    &cabecalho_inline[coluna],
                    &[],
                    &[],
                    &[],
                    citacoes,
                    fonte_cabecalho.clone(),
                    TEXTO_SECUNDARIO,
                    false,
                    largura_conteudo,
                )
            })
            .collect();
        let altura_cabecalho = cabecalho
            .iter()
            .map(|celula| celula.altura)
            .fold(LINHA_CORPO, f32::max)
            + TABELA_PAD_Y * 2.0;

        let mut linhas = Vec::with_capacity(tabela.linhas.len());
        for linha in &tabela.linhas {
            let mut celulas = Vec::with_capacity(n_colunas);
            for coluna in 0..n_colunas {
                let largura_conteudo = (larguras[coluna] - TABELA_PAD_X * 2.0).max(1.0);
                let (texto, negritos, indices, posicoes) = linha
                    .get(coluna)
                    .map(|celula| {
                        (
                            celula.texto.as_str(),
                            celula.negritos.as_slice(),
                            celula.citacoes.as_slice(),
                            celula.posicoes_citacoes.as_slice(),
                        )
                    })
                    .unwrap_or(("", &[], &[], &[]));
                celulas.push(construir_celula_layout(
                    painter,
                    texto,
                    negritos,
                    indices,
                    posicoes,
                    citacoes,
                    fonte_corpo.clone(),
                    TEXTO_PRIMARIO,
                    false,
                    largura_conteudo,
                ));
            }
            let altura_celulas = celulas
                .iter()
                .map(|celula| celula.altura)
                .fold(LINHA_CORPO, f32::max);
            linhas.push(LinhaTabelaLayout {
                celulas,
                altura: altura_celulas + TABELA_PAD_Y * 2.0,
            });
        }
        let altura_total = altura_cabecalho
            + linhas.iter().map(|linha| linha.altura).sum::<f32>();
        return TabelaLayout {
            colunas: true,
            larguras,
            cabecalho,
            altura_cabecalho,
            linhas,
            blocos: Vec::new(),
            altura_total,
        };
    }

    let mut blocos: Vec<BlocoTabelaLayout> = Vec::new();
    for linha in &tabela.linhas {
        if let Some(primeira) = linha.first() {
            let mut tokens = Vec::new();
            adicionar_tokens_texto(
                painter,
                &mut tokens,
                &primeira.texto,
                fonte_corpo.clone(),
                TEXTO_PRIMARIO,
                false,
                &primeira.negritos,
                &primeira.citacoes,
                &primeira.posicoes_citacoes,
                citacoes,
            );
            let altura = altura_tokens(painter, &tokens, largura);
            blocos.push(BlocoTabelaLayout {
                tokens,
                largura,
                altura,
                espaco_antes: if blocos.is_empty() { 0.0 } else { 10.0 },
            });
        }
        for coluna in 1..n_colunas {
            let (texto, negritos, indices, posicoes) = linha
                .get(coluna)
                .map(|celula| {
                    (
                        celula.texto.as_str(),
                        celula.negritos.as_slice(),
                        celula.citacoes.as_slice(),
                        celula.posicoes_citacoes.as_slice(),
                    )
                })
                .unwrap_or(("", &[], &[], &[]));
            let rotulo = cabecalho_inline
                .get(coluna)
                .map(String::as_str)
                .unwrap_or("");
            if rotulo.is_empty() && texto.trim().is_empty() && indices.is_empty() {
                continue;
            }
            let mut tokens = Vec::new();
            if !rotulo.is_empty() {
                adicionar_tokens_texto(
                    painter,
                    &mut tokens,
                    &format!("{rotulo}:"),
                    fonte_corpo.clone(),
                    TEXTO_PRIMARIO,
                    true,
                    &[],
                    &[],
                    &[],
                    citacoes,
                );
            }
            adicionar_tokens_texto(
                painter,
                &mut tokens,
                texto,
                fonte_corpo.clone(),
                TEXTO_PRIMARIO,
                false,
                negritos,
                indices,
                posicoes,
                citacoes,
            );
            let altura = altura_tokens(painter, &tokens, largura);
            blocos.push(BlocoTabelaLayout {
                tokens,
                largura,
                altura,
                espaco_antes: 2.0,
            });
        }
    }
    let altura_total = blocos
        .iter()
        .map(|bloco| bloco.altura + bloco.espaco_antes)
        .sum();
    TabelaLayout {
        colunas: false,
        larguras: Vec::new(),
        cabecalho: Vec::new(),
        altura_cabecalho: 0.0,
        linhas: Vec::new(),
        blocos,
        altura_total,
    }
}

fn desenhar_layout_tabela(
    ui: &mut Ui,
    painter: &Painter,
    layout: &TabelaLayout,
    x0: f32,
    y0: f32,
    citacoes: &[CitacaoEstudio],
    geo: &mut GeometriaEstudio,
    pendente: &mut Option<Pendente>,
    paginas: Option<&PaginasDisponiveis>,
) -> f32 {
    if layout.colunas {
        let largura_total: f32 = layout.larguras.iter().sum();
        let mut y = y0;
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(x0, y),
                Vec2::new(largura_total, layout.altura_cabecalho),
            ),
            0.0,
            FUNDO_CHROME,
        );
        let mut x = x0;
        for (indice, celula) in layout.cabecalho.iter().enumerate() {
            let largura_coluna = layout.larguras[indice];
            let _ = desenhar_tokens_inline(
                ui,
                painter,
                &celula.tokens,
                citacoes,
                x + TABELA_PAD_X,
                y + TABELA_PAD_Y,
                (largura_coluna - TABELA_PAD_X * 2.0).max(1.0),
                geo,
                pendente,
                paginas,
            );
            x += largura_coluna;
        }
        y += layout.altura_cabecalho;
        painter.line_segment(
            [Pos2::new(x0, y), Pos2::new(x0 + largura_total, y)],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        for linha in &layout.linhas {
            let mut x = x0;
            for (indice, celula) in linha.celulas.iter().enumerate() {
                let largura_coluna = layout.larguras[indice];
                let _ = desenhar_tokens_inline(
                    ui,
                    painter,
                    &celula.tokens,
                    citacoes,
                    x + TABELA_PAD_X,
                    y + TABELA_PAD_Y,
                    (largura_coluna - TABELA_PAD_X * 2.0).max(1.0),
                    geo,
                    pendente,
                    paginas,
                );
                x += largura_coluna;
            }
            y += linha.altura;
            painter.line_segment(
                [Pos2::new(x0, y), Pos2::new(x0 + largura_total, y)],
                Stroke::new(1.0_f32, DIVISORIA),
            );
        }
        layout.altura_total
    } else {
        let mut y = y0;
        for bloco in &layout.blocos {
            y += bloco.espaco_antes;
            let _ = desenhar_tokens_inline(
                ui,
                painter,
                &bloco.tokens,
                citacoes,
                x0,
                y,
                bloco.largura,
                geo,
                pendente,
                paginas,
            );
            y += bloco.altura;
        }
        layout.altura_total
    }
}

struct TokenPosicionado {
    token: TokenInline,
    dx: f32,
}

fn emoji_vetorial(caractere: char) -> bool {
    matches!(caractere, '🔴' | '🟡' | '⚪' | '✅' | '❌' | '⚠')
}

fn largura_texto_com_emojis(
    painter: &Painter,
    texto: &str,
    fonte: &FontId,
    negrito: bool,
) -> f32 {
    if !texto.chars().any(emoji_vetorial) {
        let base = largura_texto(painter, texto, fonte.clone());
        return if negrito { base + 1.0 } else { base };
    }
    let tamanho_emoji = fonte.size;
    let mut largura = 0.0_f32;
    let mut executar = String::new();
    let fechar_executar = |executar: &mut String, largura: &mut f32| {
        if !executar.is_empty() {
            *largura += largura_texto(painter, executar, fonte.clone());
            executar.clear();
        }
    };
    for caractere in texto.chars() {
        if emoji_vetorial(caractere) {
            fechar_executar(&mut executar, &mut largura);
            largura += tamanho_emoji;
        } else {
            executar.push(caractere);
        }
    }
    fechar_executar(&mut executar, &mut largura);
    if negrito && largura > 0.0 {
        largura += 1.0;
    }
    largura
}

fn desenhar_emoji_vetorial(
    painter: &Painter,
    caractere: char,
    centro: Pos2,
    tamanho: f32,
) {
    let raio = tamanho * 0.38;
    match caractere {
        '🔴' => {
            painter.circle_filled(centro, raio, Color32::from_rgb(0xD9, 0x2D, 0x2D));
        }
        '🟡' => {
            painter.circle_filled(centro, raio, Color32::from_rgb(0xF2, 0xB8, 0x1B));
        }
        '⚪' => {
            painter.circle_filled(centro, raio, Color32::from_rgb(0xF5, 0xF3, 0xEE));
            painter.circle_stroke(
                centro,
                raio,
                Stroke::new(
                    (tamanho * 0.08).max(1.0),
                    Color32::from_rgb(0x8A, 0x86, 0x80),
                ),
            );
        }
        '✅' => {
            let stroke = Stroke::new(
                (tamanho * 0.12).max(1.5),
                Color32::from_rgb(0x1F, 0x9D, 0x55),
            );
            painter.line_segment(
                [
                    centro + Vec2::new(-tamanho * 0.28, 0.0),
                    centro + Vec2::new(-tamanho * 0.08, tamanho * 0.22),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    centro + Vec2::new(-tamanho * 0.08, tamanho * 0.22),
                    centro + Vec2::new(tamanho * 0.30, -tamanho * 0.24),
                ],
                stroke,
            );
        }
        '❌' => {
            let stroke = Stroke::new(
                (tamanho * 0.12).max(1.5),
                Color32::from_rgb(0xD9, 0x2D, 0x2D),
            );
            painter.line_segment(
                [
                    centro + Vec2::new(-tamanho * 0.22, -tamanho * 0.22),
                    centro + Vec2::new(tamanho * 0.22, tamanho * 0.22),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    centro + Vec2::new(tamanho * 0.22, -tamanho * 0.22),
                    centro + Vec2::new(-tamanho * 0.22, tamanho * 0.22),
                ],
                stroke,
            );
        }
        '⚠' => {
            let ambar = Color32::from_rgb(0xE0, 0x9A, 0x1E);
            let topo = centro + Vec2::new(0.0, -tamanho * 0.40);
            let esquerda = centro + Vec2::new(-tamanho * 0.42, tamanho * 0.34);
            let direita = centro + Vec2::new(tamanho * 0.42, tamanho * 0.34);
            painter.add(egui::Shape::convex_polygon(
                vec![topo, esquerda, direita],
                ambar,
                Stroke::NONE,
            ));
            let escuro = Color32::from_rgb(0x5A, 0x3A, 0x08);
            let stroke = Stroke::new((tamanho * 0.11).max(1.5), escuro);
            painter.line_segment(
                [
                    centro + Vec2::new(0.0, -tamanho * 0.18),
                    centro + Vec2::new(0.0, tamanho * 0.08),
                ],
                stroke,
            );
            painter.circle_filled(centro + Vec2::new(0.0, tamanho * 0.21), tamanho * 0.06, escuro);
        }
        _ => {}
    }
}

fn desenhar_texto_com_emojis(
    painter: &Painter,
    texto: &str,
    fonte: &FontId,
    cor: Color32,
    negrito: bool,
    x: f32,
    centro_y: f32,
) {
    fn desenhar_run(
        painter: &Painter,
        texto: &str,
        fonte: &FontId,
        cor: Color32,
        negrito: bool,
        x: f32,
        centro_y: f32,
    ) -> f32 {
        if texto.is_empty() {
            return 0.0;
        }
        let galeria = painter.layout_no_wrap(texto.to_owned(), fonte.clone(), cor);
        let mut posicao = Pos2::new(x, centro_y - galeria.size().y / 2.0);
        let largura = galeria.size().x;
        if negrito {
            let px = 1.0 / painter.ctx().pixels_per_point().max(1.0);
            posicao = Pos2::new(
                (posicao.x / px).round() * px,
                (posicao.y / px).round() * px,
            );
            painter.galley(posicao, galeria.clone(), cor);
            painter.galley(posicao + Vec2::new(px, 0.0), galeria, cor);
            largura + px
        } else {
            painter.galley(posicao, galeria, cor);
            largura
        }
    }
    let tamanho = fonte.size;
    let mut cursor = x;
    let mut run = String::new();
    for caractere in texto.chars() {
        if emoji_vetorial(caractere) {
            cursor += desenhar_run(
                painter,
                &run,
                fonte,
                cor,
                negrito,
                cursor,
                centro_y,
            );
            run.clear();
            desenhar_emoji_vetorial(
                painter,
                caractere,
                Pos2::new(cursor + tamanho / 2.0, centro_y),
                tamanho,
            );
            cursor += tamanho;
        } else {
            run.push(caractere);
        }
    }
    desenhar_run(painter, &run, fonte, cor, negrito, cursor, centro_y);
}

fn posicionar_tokens_inline(
    painter: &Painter,
    tokens: &[TokenInline],
    largura_max: f32,
) -> Vec<Vec<TokenPosicionado>> {
    let fonte_espaco = tema::fonte_ui(14.0);
    let largura_espaco = largura_texto(painter, " ", fonte_espaco);
    let mut expandidos: Vec<TokenInline> = Vec::new();
    for token in tokens {
        if token.chip.is_none() && largura_max > 0.0 {
            let base = largura_texto_com_emojis(
                painter,
                &token.texto,
                &token.fonte,
                token.negrito,
            );
            if base > largura_max && token.texto.chars().count() > 1 {
                let mut parte = String::new();
                let mut primeira_parte = true;
                for caractere in token.texto.chars() {
                    let candidato = format!("{parte}{caractere}");
                    let largura_candidato = largura_texto_com_emojis(
                        painter,
                        &candidato,
                        &token.fonte,
                        token.negrito,
                    );
                    if !parte.is_empty() && largura_candidato > largura_max {
                        expandidos.push(TokenInline {
                            texto: std::mem::take(&mut parte),
                            fonte: token.fonte.clone(),
                            cor: token.cor,
                            negrito: token.negrito,
                            espaco_antes: if primeira_parte { token.espaco_antes } else { false },
                            gap_antes: if primeira_parte { token.gap_antes } else { 0.0 },
                            chip: None,
                        });
                        primeira_parte = false;
                    }
                    parte.push(caractere);
                }
                if !parte.is_empty() {
                    expandidos.push(TokenInline {
                        texto: parte,
                        fonte: token.fonte.clone(),
                        cor: token.cor,
                        negrito: token.negrito,
                        espaco_antes: if primeira_parte { token.espaco_antes } else { false },
                        gap_antes: if primeira_parte { token.gap_antes } else { 0.0 },
                        chip: None,
                    });
                }
                continue;
            }
        }
        expandidos.push(token.clone());
    }

    let mut linhas: Vec<Vec<TokenPosicionado>> = vec![Vec::new()];
    let mut x = 0.0_f32;
    for token in &expandidos {
        let largura = if let Some((_, largura)) = token.chip {
            largura
        } else {
            largura_texto_com_emojis(painter, &token.texto, &token.fonte, token.negrito)
        };
        let espaco = if x > 0.0 {
            (if token.espaco_antes { largura_espaco } else { 0.0 }) + token.gap_antes
        } else {
            0.0
        };
        if x > 0.0 && x + espaco + largura > largura_max + 0.5 {
            linhas.push(Vec::new());
            x = 0.0;
        }
        let espaco_real = if x > 0.0 {
            (if token.espaco_antes { largura_espaco } else { 0.0 }) + token.gap_antes
        } else {
            0.0
        };
        let dx = x + espaco_real;
        x = dx + largura;
        if let Some(linha) = linhas.last_mut() {
            linha.push(TokenPosicionado {
                token: token.clone(),
                dx,
            });
        }
    }
    linhas
}

fn altura_tokens_inline(painter: &Painter, tokens: &[TokenInline], largura_max: f32) -> f32 {
    if tokens.is_empty() || largura_max <= 0.0 {
        return LINHA_CORPO;
    }
    posicionar_tokens_inline(painter, tokens, largura_max).len() as f32 * LINHA_CORPO
}

fn altura_conteudo_relatorio(
    painter: &Painter,
    secoes: &[SecaoRelatorio],
    citacoes: &[CitacaoEstudio],
    largura: f32,
) -> f32 {
    let mut altura = 0.0_f32;
    for (indice_secao, secao) in secoes.iter().enumerate() {
        if !secao.titulo.is_empty() {
            altura += LINHA_TITULO_SECAO;
            if !secao.citacoes_titulo.is_empty() {
                let mut tokens = Vec::new();
                for &indice in &secao.citacoes_titulo {
                    if let Some(citacao) = citacoes.get(indice) {
                        tokens.push(TokenInline::chip(indice, largura_chip(painter, citacao)));
                    }
                }
                altura += altura_tokens_inline(painter, &tokens, largura);
            }
            altura += secao.gap_titulo;
        }
        for (indice_item, item) in secao.itens.iter().enumerate() {
            let proxima_continuacao = secao
                .itens
                .get(indice_item + 1)
                .map(|proximo| proximo.tabela.is_some() && !proximo.tabela_inicio)
                .unwrap_or(false);
            if let Some(tabela) = &item.tabela {
                if item.tabela_inicio {
                    let layout = montar_layout_tabela(painter, tabela, citacoes, largura);
                    altura += layout.altura_total;
                }
                if indice_item + 1 < secao.itens.len() && !proxima_continuacao {
                    altura += 8.0;
                }
                continue;
            }
            let recuo = if item.marcador { 16.0 + item.recuo } else { 0.0 };
            let largura_item = (largura - recuo).max(0.0);
            let tokens = tokens_do_item(painter, item, citacoes);
            altura += altura_tokens_inline(painter, &tokens, largura_item).max(LINHA_CORPO);
            if indice_item + 1 < secao.itens.len() && !proxima_continuacao {
                altura += 8.0;
            }
        }
        if indice_secao + 1 < secoes.len() {
            altura += GAP_SECOES;
        }
    }
    altura
}

fn desenhar_tokens_inline(
    ui: &mut Ui,
    painter: &Painter,
    tokens: &[TokenInline],
    citacoes: &[CitacaoEstudio],
    x0: f32,
    y0: f32,
    largura_max: f32,
    geo: &mut GeometriaEstudio,
    pendente: &mut Option<Pendente>,
    paginas: Option<&PaginasDisponiveis>,
) -> f32 {
    if tokens.is_empty() || largura_max <= 0.0 {
        return LINHA_CORPO;
    }
    let linhas = posicionar_tokens_inline(painter, tokens, largura_max);

    for (indice_linha, linha) in linhas.iter().enumerate() {
        let line_top = y0 + indice_linha as f32 * LINHA_CORPO;
        let centro_y = line_top + LINHA_CORPO / 2.0;
        for posicionado in linha {
            if let Some((indice_citacao, largura)) = posicionado.token.chip {
                let Some(citacao) = citacoes.get(indice_citacao) else {
                    continue;
                };
                let rect = Rect::from_min_size(
                    Pos2::new(x0 + posicionado.dx, centro_y - 10.0),
                    Vec2::new(largura, 20.0),
                );
                if geo.chips.len() <= indice_citacao {
                    geo.chips.resize(indice_citacao + 1, rect_vazio());
                }
                geo.chips[indice_citacao] = rect;
                let resp = ui.interact(
                    rect,
                    Id::new(("estudio_chip_citacao", indice_citacao)),
                    if citacao.navegavel {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                let resp = if paginas
                    .map(|p| p.citacao_fora_da_faixa(citacao.pagina_pdf_inicio))
                    .unwrap_or(false)
                {
                    resp.on_hover_text(TOOLTIP_FORA_DA_FAIXA)
                } else {
                    resp
                };
                let (fundo, cor_texto) = if !citacao.navegavel {
                    (FUNDO_CHROME, TEXTO_DISCRETO)
                } else if citacao.ativa {
                    (ACENTO_PRIMARIO, FUNDO_FOLHA)
                } else if resp.hovered() {
                    (ACENTO_FUNDO_SUAVE, ACENTO_HOVER)
                } else {
                    (ACENTO_FUNDO_SUAVE, ACENTO_TEXTO_ATIVO)
                };
                painter.rect_filled(rect, 4.0, fundo);
                let fonte_chip = tema::fonte_mono(12.0);
                let galeria = painter.layout_no_wrap(citacao.rotulo.clone(), fonte_chip, cor_texto);
                let pos_texto = Pos2::new(
                    rect.left() + 6.0,
                    centro_y - galeria.size().y / 2.0,
                );
                let largura_texto_chip = galeria.size().x;
                painter.galley(pos_texto, galeria, cor_texto);
                if citacao.sincronizada && citacao.navegavel {
                    desenhar_icone_sync_alt(
                        painter,
                        Pos2::new(
                            rect.left() + 6.0 + largura_texto_chip + 4.0 + 6.0,
                            centro_y,
                        ),
                        cor_texto,
                    );
                }
                if citacao.navegavel && resp.clicked() {
                    *pendente = Some(Pendente::Sincronizar(indice_citacao));
                }
                if resp.has_focus() {
                    desenhar_anel_foco(painter, rect, 4.0);
                }
            } else if posicionado
                .token
                .texto
                .chars()
                .any(emoji_vetorial)
            {
                desenhar_texto_com_emojis(
                    painter,
                    &posicionado.token.texto,
                    &posicionado.token.fonte,
                    posicionado.token.cor,
                    posicionado.token.negrito,
                    x0 + posicionado.dx,
                    centro_y,
                );
            } else {
                let galeria = painter.layout_no_wrap(
                    posicionado.token.texto.clone(),
                    posicionado.token.fonte.clone(),
                    posicionado.token.cor,
                );
                let mut posicao = Pos2::new(
                    x0 + posicionado.dx,
                    centro_y - galeria.size().y / 2.0,
                );
                if posicionado.token.negrito {
                    let px = 1.0 / painter.ctx().pixels_per_point().max(1.0);
                    posicao = Pos2::new(
                        (posicao.x / px).round() * px,
                        (posicao.y / px).round() * px,
                    );
                    painter.galley(posicao, galeria.clone(), posicionado.token.cor);
                    painter.galley(
                        posicao + Vec2::new(px, 0.0),
                        galeria,
                        posicionado.token.cor,
                    );
                } else {
                    painter.galley(posicao, galeria, posicionado.token.cor);
                }
            }
        }
    }

    linhas.len() as f32 * LINHA_CORPO
}

fn desenhar_anel_foco(painter: &Painter, rect: Rect, raio: f32) {
    painter.rect_stroke(
        rect.expand(2.0),
        raio + 2.0,
        Stroke::new(2.0_f32, ACENTO_PRIMARIO),
        StrokeKind::Outside,
    );
}

// Reforça levemente o traço da Newsreader Regular para se aproximar dos
// pesos 500/600 do protótipo sem trocar a família editorial do tema.
fn desenhar_titulo_editorial(
    painter: &Painter,
    posicao: Pos2,
    texto: &str,
    fonte: FontId,
    cor: Color32,
    reforco: f32,
) {
    painter.text(posicao, Align2::LEFT_CENTER, texto, fonte.clone(), cor);
    if reforco > 0.0 {
        painter.text(
            posicao + Vec2::new(reforco, 0.0),
            Align2::LEFT_CENTER,
            texto,
            fonte,
            cor,
        );
    }
}

fn largura_texto(painter: &Painter, texto: &str, fonte: FontId) -> f32 {
    painter
        .layout_no_wrap(texto.to_owned(), fonte, Color32::PLACEHOLDER)
        .size()
        .x
}

fn truncar_texto(painter: &Painter, texto: &str, fonte: &FontId, largura_max: f32) -> String {
    if largura_max <= 0.0 {
        return String::new();
    }
    if largura_texto(painter, texto, fonte.clone()) <= largura_max {
        return texto.to_string();
    }
    let mut resultado = texto.to_string();
    while !resultado.is_empty() {
        resultado.pop();
        let candidato = format!("{}…", resultado.trim_end());
        if largura_texto(painter, &candidato, fonte.clone()) <= largura_max {
            return candidato;
        }
    }
    "…".to_string()
}

fn quebrar_texto(
    painter: &Painter,
    texto: &str,
    fonte: &FontId,
    largura_max: f32,
) -> Vec<String> {
    if largura_max <= 0.0 {
        return Vec::new();
    }
    let mut linhas: Vec<String> = Vec::new();
    for palavra in texto.split_whitespace() {
        if linhas.is_empty() {
            linhas.push(palavra.to_string());
            continue;
        }
        let candidato = format!("{} {}", linhas.last().expect("linha"), palavra);
        if largura_texto(painter, &candidato, fonte.clone()) <= largura_max {
            *linhas.last_mut().expect("linha") = candidato;
        } else {
            linhas.push(palavra.to_string());
        }
    }
    linhas
}

// Ícones vetoriais simples, alinhados aos ícones Material do protótipo.

fn desenhar_icone_arrow_forward(painter: &Painter, centro: Pos2, cor: Color32) {
    let stroke = Stroke::new(1.3_f32, cor);
    painter.line_segment(
        [
            Pos2::new(centro.x - 7.0, centro.y),
            Pos2::new(centro.x + 7.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 2.5, centro.y - 4.5),
            Pos2::new(centro.x + 7.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 2.5, centro.y + 4.5),
            Pos2::new(centro.x + 7.0, centro.y),
        ],
        stroke,
    );
}

fn desenhar_icone_chevron(painter: &Painter, centro: Pos2, cor: Color32, esquerda: bool) {
    let stroke = Stroke::new(1.6_f32, cor);
    let sinal = if esquerda { -1.0 } else { 1.0 };
    painter.line_segment(
        [
            Pos2::new(centro.x - 3.0 * sinal, centro.y - 5.0),
            Pos2::new(centro.x + 2.5 * sinal, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 2.5 * sinal, centro.y),
            Pos2::new(centro.x - 3.0 * sinal, centro.y + 5.0),
        ],
        stroke,
    );
}

fn desenhar_icone_busca(painter: &Painter, centro: Pos2, cor: Color32) {
    let stroke = Stroke::new(1.5_f32, cor);
    painter.circle_stroke(
        Pos2::new(centro.x - 1.0, centro.y - 1.0),
        4.5,
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 2.3, centro.y + 2.3),
            Pos2::new(centro.x + 5.5, centro.y + 5.5),
        ],
        stroke,
    );
}

fn desenhar_icone_fit_width(painter: &Painter, centro: Pos2, cor: Color32) {
    let stroke = Stroke::new(1.3_f32, cor);
    painter.line_segment(
        [
            Pos2::new(centro.x - 7.0, centro.y),
            Pos2::new(centro.x + 7.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x - 4.0, centro.y - 3.0),
            Pos2::new(centro.x - 7.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x - 4.0, centro.y + 3.0),
            Pos2::new(centro.x - 7.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 4.0, centro.y - 3.0),
            Pos2::new(centro.x + 7.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 4.0, centro.y + 3.0),
            Pos2::new(centro.x + 7.0, centro.y),
        ],
        stroke,
    );
}

fn desenhar_icone_menos(painter: &Painter, centro: Pos2, cor: Color32) {
    painter.line_segment(
        [
            Pos2::new(centro.x - 5.0, centro.y),
            Pos2::new(centro.x + 5.0, centro.y),
        ],
        Stroke::new(1.5_f32, cor),
    );
}

fn desenhar_icone_mais(painter: &Painter, centro: Pos2, cor: Color32) {
    let stroke = Stroke::new(1.5_f32, cor);
    painter.line_segment(
        [
            Pos2::new(centro.x - 5.0, centro.y),
            Pos2::new(centro.x + 5.0, centro.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x, centro.y - 5.0),
            Pos2::new(centro.x, centro.y + 5.0),
        ],
        stroke,
    );
}

fn desenhar_icone_sync_alt(painter: &Painter, centro: Pos2, cor: Color32) {
    let stroke = Stroke::new(1.2_f32, cor);
    // Setas opostas curtas representando sincronização.
    painter.line_segment(
        [
            Pos2::new(centro.x - 5.0, centro.y - 2.5),
            Pos2::new(centro.x + 4.0, centro.y - 2.5),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 4.0, centro.y - 2.5),
            Pos2::new(centro.x + 1.8, centro.y - 4.6),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x + 5.0, centro.y + 2.5),
            Pos2::new(centro.x - 4.0, centro.y + 2.5),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(centro.x - 4.0, centro.y + 2.5),
            Pos2::new(centro.x - 1.8, centro.y + 4.6),
        ],
        stroke,
    );
}

// Mantém o tipo de retorno explícito usado por helpers de layout.
