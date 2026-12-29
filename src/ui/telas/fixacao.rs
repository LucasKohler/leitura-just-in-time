use std::sync::Arc;
use std::time::Duration;

use egui::{
    Align2, Color32, Context, Event, FontId, Id, Key, Painter, PointerButton, Pos2, RawInput, Rect,
    Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
};

use crate::estado::{self, EstadoLocal};
use crate::modelos::{CitacaoPagina, Prioridade, RelatorioCapitulo};
use crate::paginas::PaginasDisponiveis;
use crate::parsers::relatorio::hash_enunciado;
use crate::parsers::sanitizar_markdown;
use crate::pdf::{clamp_escala, clamp_pagina, MotorPdf, OcorrenciaBusca, RetanguloNormalizado};
use crate::ui::chrome::{self, ConfigChrome};
use crate::ui::componentes;
use crate::ui::fixtures::{self, EstadoPerguntaFixacao, FixacaoFixture};
use crate::ui::leitura::{self, ModoLeitura, PreferenciasLeitura, Zoom};
use crate::ui::tema::{
    self, ACENTO_FUNDO_SUAVE, ACENTO_HOVER, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO, DIVISORIA,
    FUNDO_CHROME, FUNDO_FOLHA, FUNDO_PRINCIPAL, FUNDO_VIEWPORT_PDF, RAIO_BOTAO, TEXTO_DISCRETO,
    TEXTO_PRIMARIO, TEXTO_SECUNDARIO,
};

pub const LARGURA_SIDEBAR: f32 = tema::LARGURA_SIDEBAR_ESTUDIO;
pub const PROPORCAO_PAINEL_CENTRAL: f32 = 0.46;
pub const PADDING_CENTRAL_X: f32 = 32.0;
pub const PADDING_CENTRAL_Y: f32 = 24.0;
pub const ALTURA_BARRA_PDF: f32 = 40.0;
pub const LARGURA_FOLHA_PDF: f32 = 500.0;
pub const ALTURA_BOTAO: f32 = 32.0;
pub const ALTURA_TEXTAREA: f32 = 88.0;
pub const OFFSET_PDF_PADRAO: i32 = 14;
pub const LARGURA_BUSCA: f32 = 320.0;
pub const AVISO_GABARITO_AUSENTE: &str =
    "O relatório não traz gabarito extraído para esta pergunta.";
pub const AVISO_FALLBACK_PDF: &str = "Modo texto (fallback) — PDF sem renderização de página";
pub const MARCADOR_PAGINA_SINCRONIZADA: &str = "Página sincronizada";
const ROTULOS_MODO: [&str; 3] = ["Perguntas", "Híbrido", "PDF"];
const TOOLTIP_FORA_DA_FAIXA: &str = "Página citada fora do capítulo";

const PADDING_BLOCO_Y: f32 = 20.0;
const PADDING_BLOCO_ATIVO_Y: f32 = 24.0;
const LINHA_TITULO_PERGUNTA: f32 = 24.0;
const LINHA_TEXTO_BLOCO: f32 = 18.0;
const LINHA_TEXTOAREA: f32 = 22.0;
const LINHA_CORPO_PDF: f32 = 22.75;
// Realce do PDF conforme o protótipo: rgba(253, 230, 138, 0.45), já pré-multiplicado.
const REALCE_PDF: Color32 = Color32::from_rgba_premultiplied(114, 104, 62, 115);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoPergunta {
    Respondida,
    Ativa,
    Pendente,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapituloSidebar {
    pub numero: u32,
    pub rotulo: String,
    pub prioridade: Prioridade,
    pub selecionado: bool,
    pub relatorio_pronto: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerguntaTela {
    pub numero: usize,
    pub hash_enunciado: String,
    pub enunciado: String,
    pub estado: EstadoPergunta,
    pub resposta: String,
    pub resposta_verificada: Option<String>,
    pub feedback: Option<String>,
    pub pontos_gabarito: Vec<String>,
    pub gabarito_revelado: bool,
    pub citacao: Option<CitacaoPagina>,
    pub rotulo_pagina: String,
    pub pagina_impressa: u32,
    pub pagina_pdf: u32,
    pub pagina_pdf_alvo: Option<u32>,
    pub citacao_ativa: bool,
    pub citacao_sincronizada: bool,
    pub placeholder: String,
    pub erro_validacao: Option<String>,
    pub link_aprofundar: Option<String>,
    pub acoes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeitorPdfEstado {
    pub pagina_atual: u32,
    pub total_paginas: u32,
    pub pagina_impressa: u32,
    pub folha_rodape: String,
    pub cabecalho_pagina: String,
    pub destaque_titulo: String,
    pub destaque_texto: String,
    pub mostrar_destaque: bool,
    pub pagina_destaque_pdf: Option<u32>,
    pub titulo_pagina: String,
    pub paragrafos: Vec<String>,
    pub paragrafos_secundarios: Vec<String>,
    pub rodape_esquerdo: String,
    pub busca_aberta: bool,
    pub busca_texto: String,
    pub busca_resultados: Vec<OcorrenciaBusca>,
    pub pagina_editando: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoFixacao {
    IrParaAba(String),
    VoltarParaLeitura,
    SelecionarCapitulo(u32),
    SincronizarPdf {
        pergunta: usize,
        pagina_impressa: u32,
        pagina_pdf: u32,
    },
    AprofundarConceito {
        pergunta: usize,
        pagina_pdf: u32,
    },
    TrocarLivro(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeometriaPergunta {
    pub indice: usize,
    pub rect: Rect,
    pub titulo: Rect,
    pub status: Option<Rect>,
    pub resposta_box: Option<Rect>,
    pub feedback: Option<Rect>,
    pub chip_pagina: Option<Rect>,
    pub link_aprofundar: Option<Rect>,
    pub textarea: Option<Rect>,
    pub botao_revelar: Option<Rect>,
    pub botao_verificar: Option<Rect>,
    pub erro_validacao: Option<Rect>,
    pub gabarito_box: Option<Rect>,
    pub seta_expandir: Option<Rect>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeometriaFixacao {
    pub tela: Rect,
    pub chrome: Rect,
    pub sidebar: Rect,
    pub central: Rect,
    pub painel_pdf: Rect,
    pub barra_pdf: Rect,
    pub viewport_pdf: Rect,
    pub folha_pdf: Rect,
    pub cabecalho: Rect,
    pub lista: Rect,
    pub perguntas: Vec<GeometriaPergunta>,
    pub seletor_livro: Rect,
    pub lista_livros: Option<Rect>,
    pub itens_livros: Vec<Rect>,
    pub abas: Vec<Rect>,
    pub capitulos: Vec<Rect>,
    pub botao_pagina_anterior: Rect,
    pub botao_proxima_pagina: Rect,
    pub rotulo_pagina: Rect,
    pub botao_zoom_menos: Rect,
    pub rotulo_zoom: Rect,
    pub botao_zoom_mais: Rect,
    pub botao_buscar_pdf: Rect,
    pub botao_ajustar_largura: Rect,
    pub controle_modo: Rect,
    pub segmentos_modo: [Rect; 3],
    pub link_voltar_leitura: Option<Rect>,
    pub scroll_perguntas_max: f32,
    pub scroll_pdf_max: f32,
    pub scroll_pdf_x_max: f32,
    pub campo_busca_pdf: Option<Rect>,
    pub resultados_busca_pdf: Vec<Rect>,
}

impl GeometriaFixacao {
    fn vazia() -> Self {
        let zero = Rect::ZERO;
        Self {
            tela: zero,
            chrome: zero,
            sidebar: zero,
            central: zero,
            painel_pdf: zero,
            barra_pdf: zero,
            viewport_pdf: zero,
            folha_pdf: zero,
            cabecalho: zero,
            lista: zero,
            perguntas: Vec::new(),
            seletor_livro: zero,
            lista_livros: None,
            itens_livros: Vec::new(),
            abas: Vec::new(),
            capitulos: Vec::new(),
            botao_pagina_anterior: zero,
            botao_proxima_pagina: zero,
            rotulo_pagina: zero,
            botao_zoom_menos: zero,
            rotulo_zoom: zero,
            botao_zoom_mais: zero,
            botao_buscar_pdf: zero,
            botao_ajustar_largura: zero,
            controle_modo: zero,
            segmentos_modo: [zero; 3],
            link_voltar_leitura: None,
            scroll_perguntas_max: 0.0,
            scroll_pdf_max: 0.0,
            scroll_pdf_x_max: 0.0,
            campo_busca_pdf: None,
            resultados_busca_pdf: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
struct LayoutEditorial {
    altura: f32,
    header_linha_y: f32,
    header_borda_y: f32,
    titulo_y: f32,
    titulo_linhas: Vec<String>,
    para1_y: f32,
    para1_linhas: Vec<String>,
    ref_label_y: f32,
    ref_y: f32,
    ref_linhas: Vec<String>,
    para3_y: f32,
    para3_linhas: Vec<String>,
    footer_borda_y: f32,
    footer_linha_y: f32,
}

pub struct TelaFixacao {
    pub breadcrumb: Vec<String>,
    pub texto_busca: String,
    pub livro: String,
    pub livro_slug: String,
    pub capitulo: String,
    pub capitulo_id: String,
    pub titulo: String,
    pub abas: [String; 3],
    pub aba_ativa: String,
    pub perguntas: Vec<PerguntaTela>,
    pub pdf: LeitorPdfEstado,
    pub preferencias: PreferenciasLeitura,
    pub estado_local: EstadoLocal,
    pub capitulos: Vec<CapituloSidebar>,
    pub capitulo_selecionado: Option<u32>,
    pub indice_ativa: Option<usize>,
    pub ultima_acao: Option<AcaoFixacao>,
    pub lateral_visivel: bool,
    pub livros: Vec<(String, String)>,
    pub seletor_livro_aberto: bool,
    pub scroll_lista_livros: f32,
    pub ultimo_topo: chrome::RespostaTopo,
    pub foco_resposta: Option<usize>,
    pub offset_pdf: Option<i32>,
    pub motor_pdf: Option<Arc<dyn MotorPdf>>,
    pub ultima_geometria: GeometriaFixacao,
    pub scroll_perguntas: f32,
    pub scroll_pdf: f32,
    pub scroll_pdf_x: f32,
    pub foco_busca_pdf: bool,
    pub foco_pagina_pdf: bool,
    pub paginas: Option<PaginasDisponiveis>,
    pub modo_fallback_pdf: bool,
    pub texto_pagina_pdf: Option<String>,
    origem_fixture: bool,
    textura_pdf: Option<TextureHandle>,
    chave_textura: Option<(u32, u32, u32, bool)>,
    pendente_resize: Option<((u32, u32, u32, bool), f64)>,
    largura_leitura_atual: f32,
    dimensoes_textura: Option<(usize, usize)>,
    destaques_pdf: Vec<RetanguloNormalizado>,
    erro_pdf: Option<String>,
}

impl std::fmt::Debug for TelaFixacao {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelaFixacao")
            .field("livro", &self.livro)
            .field("capitulo", &self.capitulo)
            .field("perguntas", &self.perguntas.len())
            .field("respondidas", &self.respondidas())
            .field("pagina_atual", &self.pdf.pagina_atual)
            .field("ultima_acao", &self.ultima_acao)
            .finish()
    }
}

impl Clone for TelaFixacao {
    fn clone(&self) -> Self {
        Self {
            breadcrumb: self.breadcrumb.clone(),
            texto_busca: self.texto_busca.clone(),
            livro: self.livro.clone(),
            livro_slug: self.livro_slug.clone(),
            capitulo: self.capitulo.clone(),
            capitulo_id: self.capitulo_id.clone(),
            titulo: self.titulo.clone(),
            abas: self.abas.clone(),
            aba_ativa: self.aba_ativa.clone(),
            perguntas: self.perguntas.clone(),
            pdf: self.pdf.clone(),
            preferencias: self.preferencias,
            estado_local: self.estado_local.clone(),
            capitulos: self.capitulos.clone(),
            capitulo_selecionado: self.capitulo_selecionado,
            indice_ativa: self.indice_ativa,
            ultima_acao: self.ultima_acao.clone(),
            lateral_visivel: self.lateral_visivel,
            livros: self.livros.clone(),
            seletor_livro_aberto: self.seletor_livro_aberto,
            scroll_lista_livros: self.scroll_lista_livros,
            ultimo_topo: self.ultimo_topo.clone(),
            foco_resposta: self.foco_resposta,
            offset_pdf: self.offset_pdf,
            motor_pdf: self.motor_pdf.clone(),
            ultima_geometria: self.ultima_geometria.clone(),
            scroll_perguntas: self.scroll_perguntas,
            scroll_pdf: self.scroll_pdf,
            scroll_pdf_x: self.scroll_pdf_x,
            foco_busca_pdf: self.foco_busca_pdf,
            foco_pagina_pdf: self.foco_pagina_pdf,
            paginas: self.paginas.clone(),
            modo_fallback_pdf: self.modo_fallback_pdf,
            texto_pagina_pdf: self.texto_pagina_pdf.clone(),
            origem_fixture: self.origem_fixture,
            textura_pdf: self.textura_pdf.clone(),
            chave_textura: self.chave_textura,
            pendente_resize: self.pendente_resize,
            largura_leitura_atual: self.largura_leitura_atual,
            dimensoes_textura: self.dimensoes_textura,
            destaques_pdf: self.destaques_pdf.clone(),
            erro_pdf: self.erro_pdf.clone(),
        }
    }
}

fn sans_acento(caractere: char) -> char {
    match caractere {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        _ => caractere,
    }
}

fn slug_de(titulo: &str) -> String {
    let mut slug = String::new();
    for caractere in titulo.to_lowercase().chars().map(sans_acento) {
        if caractere.is_ascii_alphanumeric() {
            slug.push(caractere);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_string()
}

fn extrair_pagina_label(label: &str) -> Option<u32> {
    let mut digitos = String::new();
    for caractere in label.chars() {
        if caractere.is_ascii_digit() {
            digitos.push(caractere);
        } else if !digitos.is_empty() {
            break;
        }
    }
    digitos.parse::<u32>().ok()
}

fn rotulo_pagina_impressa(
    citacao: &Option<CitacaoPagina>,
    offset: Option<i32>,
) -> Option<String> {
    let citacao = citacao.as_ref()?;
    let texto = citacao.texto_original.trim();
    let impressa_derivada = citacao.pagina_impressa_inicio.or_else(|| {
        offset.and_then(|offset| {
            citacao
                .pagina_pdf_inicio
                .map(|pdf| (pdf as i32 - offset).max(1) as u32)
        })
    });
    if !texto.is_empty() {
        if texto.to_lowercase().starts_with("pdf") {
            if let Some(pagina) = impressa_derivada {
                return Some(format!("p. {pagina}"));
            }
            return Some(texto.to_string());
        }
        return Some(texto.to_string());
    }
    if let Some(pagina) = impressa_derivada {
        return Some(format!("p. {pagina}"));
    }
    citacao
        .pagina_pdf_inicio
        .map(|pdf| format!("p. {pdf}"))
}

fn dados_pagina(
    citacao: &Option<CitacaoPagina>,
    offset: Option<i32>,
) -> (Option<String>, u32, Option<u32>) {
    let rotulo = rotulo_pagina_impressa(citacao, offset);
    let Some(citacao) = citacao.as_ref() else {
        return (None, 0, None);
    };
    let pagina_pdf = citacao.pagina_pdf_inicio.or_else(|| {
        offset.and_then(|offset| {
            citacao
                .pagina_impressa_inicio
                .map(|impressa| (impressa as i32 + offset).max(1) as u32)
        })
    });
    let impressa = citacao.pagina_impressa_inicio.unwrap_or_else(|| {
        offset
            .and_then(|offset| pagina_pdf.map(|pdf| (pdf as i32 - offset).max(1) as u32))
            .unwrap_or(0)
    });
    (rotulo, impressa, pagina_pdf)
}

fn pagina_impressa_por_offset(pagina_pdf: u32, offset: Option<i32>) -> u32 {
    match offset {
        Some(offset) => (pagina_pdf as i32 - offset).max(1) as u32,
        None => pagina_pdf,
    }
}

fn texto_gabarito_exibido(pergunta: &PerguntaTela) -> String {
    let pontos = formatar_pontos(&pergunta.pontos_gabarito);
    if !pontos.is_empty() {
        pontos
    } else {
        AVISO_GABARITO_AUSENTE.to_string()
    }
}

fn rotulo_pagina_pergunta(pergunta: &PerguntaTela) -> String {
    let impressa = if pergunta.pagina_impressa > 0 {
        pergunta.pagina_impressa
    } else {
        pergunta.pagina_pdf
    };
    format!("p. {impressa}")
}

fn montar_titulo_fixacao(relatorio: &RelatorioCapitulo) -> String {
    let titulo = relatorio.titulo.trim();
    if titulo.is_empty() {
        if let Some(numero) = relatorio.numero {
            return format!("Fixação – Cap. {numero}");
        }
        return "Fixação".to_string();
    }
    let sem_prefixo = titulo
        .strip_prefix("Cap. ")
        .or_else(|| titulo.strip_prefix("Capítulo "))
        .unwrap_or("");
    if !sem_prefixo.is_empty() {
        for separador in [" — ", " – ", " - ", ": "] {
            if let Some((numero, resto)) = sem_prefixo.split_once(separador) {
                if numero.chars().all(|c| c.is_ascii_digit()) {
                    return format!("Fixação – Cap. {numero}: {}", resto.trim());
                }
            }
        }
    }
    format!("Fixação – {titulo}")
}

fn formatar_pontos(pontos: &[String]) -> String {
    pontos
        .iter()
        .map(|ponto| {
            sanitizar_markdown(ponto)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|ponto| !ponto.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn avaliar_resposta(resposta: &str, pontos_gabarito: &[String]) -> String {
    let resposta_lower = resposta.to_lowercase();
    let palavras: Vec<&str> = resposta_lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|palavra| palavra.len() >= 5)
        .collect();
    let mut melhor_trecho = String::new();
    let mut melhor_pontos = 0usize;
    for ponto in pontos_gabarito {
        let ponto_lower = ponto.to_lowercase();
        let comuns = palavras
            .iter()
            .filter(|palavra| ponto_lower.contains(**palavra))
            .count();
        if comuns > melhor_pontos {
            melhor_pontos = comuns;
            melhor_trecho = ponto.trim().to_string();
        }
    }
    if melhor_pontos > 0 && !melhor_trecho.is_empty() {
        format!("Acerto central: sua resposta dialoga com o ponto-chave do relatório. Referência: {melhor_trecho}")
    } else if let Some(primeiro) = pontos_gabarito
        .iter()
        .map(|ponto| ponto.trim())
        .find(|ponto| !ponto.is_empty())
    {
        format!("Acerto central: resposta registrada. Pontos-chave do relatório para revisão: {primeiro}")
    } else {
        "Acerto central: resposta registrada para revisão.".to_string()
    }
}

fn pagina_editorial_fixture() -> LeitorPdfEstado {
    let fixture = fixtures::fixacao();
    let pdf = &fixture.pdf;
    LeitorPdfEstado {
        pagina_atual: pdf.pagina_atual,
        total_paginas: pdf.total_paginas,
        pagina_impressa: 51,
        folha_rodape: pdf.folha_rodape.to_string(),
        cabecalho_pagina: pdf.cabecalho_pagina.to_string(),
        destaque_titulo: pdf.destaque_titulo.to_string(),
        destaque_texto: pdf.destaque_texto.to_string(),
        mostrar_destaque: true,
        pagina_destaque_pdf: Some(pdf.pagina_atual),
        titulo_pagina: "Implicit vs. Explicit Characteristics".to_string(),
        paragrafos: vec![
            "Architectural characteristics seldom appear in a single requirements document. Some are stated directly in specifications, while others remain unspoken expectations assumed by stakeholders and engineering teams alike.".to_string(),
        ],
        paragrafos_secundarios: vec![
            "When defining a new service, architects must surface implicit expectations early so they receive concrete instrumentation, capacity planning, and governance alongside explicit goals.".to_string(),
        ],
        rodape_esquerdo: "O'Reilly Media".to_string(),
        busca_aberta: false,
        busca_texto: String::new(),
        busca_resultados: Vec::new(),
        pagina_editando: None,
    }
}

fn capitulos_da_fixture(selecionado: Option<u32>) -> Vec<CapituloSidebar> {
    fixtures::mapa_livro()
        .capitulos
        .iter()
        .map(|capitulo| CapituloSidebar {
            numero: capitulo.numero,
            rotulo: capitulo.rotulo.to_string(),
            prioridade: capitulo.prioridade.clone(),
            selecionado: Some(capitulo.numero) == selecionado,
            relatorio_pronto: capitulo.estado == "Relatório pronto",
        })
        .collect()
}

fn estado_da_fixture(estado: EstadoPerguntaFixacao) -> EstadoPergunta {
    match estado {
        EstadoPerguntaFixacao::Respondida => EstadoPergunta::Respondida,
        EstadoPerguntaFixacao::Ativa => EstadoPergunta::Ativa,
        EstadoPerguntaFixacao::Recolhida => EstadoPergunta::Pendente,
    }
}

fn pergunta_da_fixture(
    fixture: &FixacaoFixture,
    pergunta: &fixtures::PerguntaFixacaoFixture,
    estado_local: &mut EstadoLocal,
    livro_slug: &str,
    capitulo_id: &str,
) -> PerguntaTela {
    let estado = estado_da_fixture(pergunta.estado);
    let rotulo_pagina = pergunta.citacao.to_string();
    let pagina_impressa = extrair_pagina_label(pergunta.citacao).unwrap_or(pergunta.numero as u32);
    let pagina_pdf = ((pagina_impressa as i32) + OFFSET_PDF_PADRAO).max(1) as u32;
    let resposta = pergunta.resposta.unwrap_or("").to_string();
    let mut pontos_gabarito = Vec::new();
    if pergunta.numero == 2 {
        pontos_gabarito.push(fixture.pdf.destaque_texto.to_string());
    } else if !resposta.is_empty() {
        pontos_gabarito.push(resposta.clone());
    }
    let placeholder = pergunta.placeholder_resposta.unwrap_or("").to_string();
    let mut tela = PerguntaTela {
        numero: pergunta.numero as usize,
        hash_enunciado: hash_enunciado(pergunta.enunciado),
        enunciado: pergunta.enunciado.to_string(),
        estado,
        resposta: resposta.clone(),
        resposta_verificada: if estado == EstadoPergunta::Respondida {
            Some(resposta.clone())
        } else {
            None
        },
        feedback: pergunta.feedback.map(str::to_string),
        pontos_gabarito,
        gabarito_revelado: false,
        citacao: None,
        rotulo_pagina,
        pagina_impressa,
        pagina_pdf,
        pagina_pdf_alvo: Some(pagina_pdf),
        citacao_ativa: pergunta.citacao_ativa,
        citacao_sincronizada: pergunta.citacao_sincronizada,
        placeholder,
        erro_validacao: None,
        link_aprofundar: pergunta.link_aprofundar.map(str::to_string),
        acoes: pergunta.acoes.iter().map(|acao| acao.to_string()).collect(),
    };
    if estado == EstadoPergunta::Respondida {
        if tela.link_aprofundar.is_none() {
            tela.link_aprofundar = Some("Aprofundar conceito →".to_string());
        }
        if !resposta.is_empty() {
            let _ = estado::registrar_resposta(
                estado_local,
                livro_slug,
                capitulo_id,
                &tela.enunciado,
                &resposta,
            );
        }
    }
    tela
}

impl TelaFixacao {
    pub fn da_fixture() -> Self {
        let fixture = fixtures::fixacao();
        let livro_slug = slug_de(fixture.livro);
        let capitulo_id = "04".to_string();
        let mut estado_local = EstadoLocal::default();
        let perguntas: Vec<PerguntaTela> = fixture
            .perguntas
            .iter()
            .map(|pergunta| {
                pergunta_da_fixture(
                    fixture,
                    pergunta,
                    &mut estado_local,
                    &livro_slug,
                    &capitulo_id,
                )
            })
            .collect();
        let indice_ativa = perguntas
            .iter()
            .position(|pergunta| pergunta.estado == EstadoPergunta::Ativa);
        let pdf = pagina_editorial_fixture();
        let selecionado = Some(4);
        Self {
            breadcrumb: fixture
                .breadcrumb
                .iter()
                .map(|item| item.to_string())
                .collect(),
            texto_busca: fixture.texto_busca.to_string(),
            livro: fixture.livro.to_string(),
            livro_slug,
            capitulo: fixture.capitulo.to_string(),
            capitulo_id,
            titulo: fixture.titulo.to_string(),
            abas: [
                fixture.abas[0].to_string(),
                fixture.abas[1].to_string(),
                fixture.abas[2].to_string(),
            ],
            aba_ativa: fixture.aba_ativa.to_string(),
            perguntas,
            pdf,
            preferencias: PreferenciasLeitura::default(),
            estado_local,
            capitulos: capitulos_da_fixture(selecionado),
            capitulo_selecionado: selecionado,
            indice_ativa,
            ultima_acao: None,
            lateral_visivel: true,
            livros: Vec::new(),
            seletor_livro_aberto: false,
            scroll_lista_livros: 0.0,
            ultimo_topo: chrome::RespostaTopo::default(),
            foco_resposta: None,
            offset_pdf: Some(OFFSET_PDF_PADRAO),
            motor_pdf: None,
            ultima_geometria: GeometriaFixacao::vazia(),
            scroll_perguntas: 0.0,
            scroll_pdf: 0.0,
            scroll_pdf_x: 0.0,
            foco_busca_pdf: false,
            foco_pagina_pdf: false,
            paginas: None,
            modo_fallback_pdf: false,
            texto_pagina_pdf: None,
            origem_fixture: true,
            textura_pdf: None,
            chave_textura: None,
            pendente_resize: None,
            largura_leitura_atual: 500.0,
            dimensoes_textura: None,
            destaques_pdf: Vec::new(),
            erro_pdf: None,
        }
    }

    pub fn de_relatorio(relatorio: &RelatorioCapitulo, estado: &EstadoLocal) -> Self {
        let slug_base = if relatorio.titulo.trim().is_empty() {
            "livro-local"
        } else {
            &relatorio.titulo
        };
        let livro_slug = slug_de(slug_base);
        let capitulo_id = relatorio
            .numero
            .map(|numero| format!("{numero:02}"))
            .unwrap_or_else(|| "00".to_string());
        Self::de_relatorio_com_contexto(
            relatorio,
            estado,
            "Livro local",
            &livro_slug,
            &capitulo_id,
        )
    }

    pub fn de_relatorio_com_estado(
        relatorio: &RelatorioCapitulo,
        estado: &EstadoLocal,
    ) -> Self {
        Self::de_relatorio(relatorio, estado)
    }

    pub fn de_relatorio_com_contexto(
        relatorio: &RelatorioCapitulo,
        estado: &EstadoLocal,
        livro: &str,
        livro_slug: &str,
        capitulo_id: &str,
    ) -> Self {
        let fixture = fixtures::fixacao();
        let offset = relatorio.offset_pdf;
        let capitulo = if relatorio.titulo.trim().is_empty() {
            relatorio
                .numero
                .map(|numero| format!("Cap. {numero}"))
                .unwrap_or_else(|| "Capítulo".to_string())
        } else {
            relatorio.titulo.clone()
        };
        let titulo = montar_titulo_fixacao(relatorio);
        let mut perguntas = Vec::new();
        for (indice, pergunta) in relatorio.perguntas.iter().enumerate() {
            let hash = if pergunta.hash_enunciado.trim().is_empty() {
                hash_enunciado(&pergunta.enunciado)
            } else {
                pergunta.hash_enunciado.clone()
            };
            let chave = format!("{livro_slug}::{capitulo_id}::{hash}");
            let salva = estado.respostas.get(&chave).cloned().unwrap_or_default();
            let (rotulo_pagina, pagina_impressa, pagina_pdf_alvo) =
                dados_pagina(&pergunta.citacao, offset);
            let pagina_pdf = pagina_pdf_alvo.unwrap_or(1);
            let estado_pergunta = if salva.verificada {
                EstadoPergunta::Respondida
            } else {
                EstadoPergunta::Pendente
            };
            let resposta = salva.texto_usuario.clone();
            let feedback = if salva.verificada {
                Some(avaliar_resposta(&resposta, &pergunta.pontos_gabarito))
            } else {
                None
            };
            let link_aprofundar = if salva.verificada {
                Some("Aprofundar conceito →".to_string())
            } else {
                None
            };
            perguntas.push(PerguntaTela {
                numero: if pergunta.numero > 0 {
                    pergunta.numero
                } else {
                    indice + 1
                },
                hash_enunciado: hash,
                enunciado: pergunta.enunciado.clone(),
                estado: estado_pergunta,
                resposta: resposta.clone(),
                resposta_verificada: if salva.verificada {
                    Some(resposta)
                } else {
                    None
                },
                feedback,
                pontos_gabarito: pergunta.pontos_gabarito.clone(),
                gabarito_revelado: salva.gabarito_revelado,
                citacao: pergunta.citacao.clone(),
                rotulo_pagina: rotulo_pagina.unwrap_or_default(),
                pagina_impressa,
                pagina_pdf,
                pagina_pdf_alvo,
                citacao_ativa: false,
                citacao_sincronizada: false,
                placeholder: "Explique com suas palavras como isso aparece na prática...".to_string(),
                erro_validacao: None,
                link_aprofundar,
                acoes: Vec::new(),
            });
        }
        let indice_ativa = perguntas
            .iter()
            .position(|pergunta| pergunta.estado != EstadoPergunta::Respondida);
        if let Some(ativa) = indice_ativa {
            perguntas[ativa].estado = EstadoPergunta::Ativa;
            perguntas[ativa].acoes = vec![
                "Revelar gabarito".to_string(),
                "Verificar resposta".to_string(),
            ];
            perguntas[ativa].citacao_ativa = true;
            perguntas[ativa].citacao_sincronizada = true;
        }
        let pagina_atual = indice_ativa
            .and_then(|indice| perguntas.get(indice))
            .and_then(|pergunta| pergunta.pagina_pdf_alvo)
            .or_else(|| {
                perguntas
                    .iter()
                    .find_map(|pergunta| pergunta.pagina_pdf_alvo)
            })
            .unwrap_or(1)
            .clamp(1, 422);
        let pagina_impressa = indice_ativa
            .and_then(|indice| perguntas.get(indice))
            .map(|pergunta| pergunta.pagina_impressa)
            .filter(|pagina| *pagina > 0)
            .unwrap_or_else(|| pagina_impressa_por_offset(pagina_atual, offset));
        let pagina_ativa_tem_alvo = indice_ativa
            .and_then(|indice| perguntas.get(indice))
            .map_or(false, |pergunta| pergunta.pagina_pdf_alvo.is_some());
        let referencia_ativa = indice_ativa.and_then(|indice| perguntas.get(indice));
        let destaque_titulo = referencia_ativa
            .filter(|pergunta| !pergunta.rotulo_pagina.trim().is_empty())
            .map(|pergunta| {
                format!(
                    "Referência da Pergunta {} [{}]",
                    pergunta.numero,
                    rotulo_pagina_pergunta(pergunta)
                )
            })
            .unwrap_or_default();
        // A folha nunca recebe pontos de gabarito do relatório antes de o
        // usuário revelar o gabarito; a referência destaca apenas o enunciado.
        let destaque_texto = referencia_ativa
            .map(|pergunta| pergunta.enunciado.clone())
            .unwrap_or_default();
        let paragrafo_fonte = relatorio
            .blocos
            .iter()
            .find_map(|bloco| match bloco {
                crate::modelos::BlocoRelatorio::Paragrafo { texto, .. }
                | crate::modelos::BlocoRelatorio::Citacao { texto, .. }
                    if !texto.trim().is_empty() =>
                {
                    Some(texto.trim().to_string())
                }
                _ => None,
            });
        let titulo_pagina = relatorio
            .blocos
            .iter()
            .find_map(|bloco| match bloco {
                crate::modelos::BlocoRelatorio::Heading { nivel, texto, .. }
                    if *nivel >= 2 && !texto.to_lowercase().contains("perguntas de fixação") =>
                {
                    Some(texto.clone())
                }
                _ => None,
            })
            .unwrap_or_else(|| titulo.clone());
        let paragrafos = paragrafo_fonte
            .or_else(|| {
                perguntas
                    .first()
                    .map(|pergunta| pergunta.enunciado.clone())
            })
            .map(|texto| vec![texto])
            .unwrap_or_default();
        let paragrafos_secundarios = Vec::new();
        let capitulos = relatorio
            .numero
            .map(|numero| {
                vec![CapituloSidebar {
                    numero,
                    rotulo: capitulo.clone(),
                    prioridade: relatorio
                        .prioridade
                        .clone()
                        .unwrap_or(Prioridade::SoRelatorio),
                    selecionado: true,
                    relatorio_pronto: true,
                }]
            })
            .unwrap_or_default();
        let pdf = LeitorPdfEstado {
            pagina_atual,
            total_paginas: 422,
            pagina_impressa,
            folha_rodape: format!("Folha PDF {pagina_atual}"),
            cabecalho_pagina: fixture.pdf.cabecalho_pagina.to_string(),
            destaque_titulo,
            destaque_texto,
            mostrar_destaque: pagina_ativa_tem_alvo,
            pagina_destaque_pdf: if pagina_ativa_tem_alvo {
                Some(pagina_atual)
            } else {
                None
            },
            titulo_pagina,
            paragrafos,
            paragrafos_secundarios,
            rodape_esquerdo: "O'Reilly Media".to_string(),
            busca_aberta: false,
            busca_texto: String::new(),
            busca_resultados: Vec::new(),
            pagina_editando: None,
        };
        let breadcrumb = vec![
            "Biblioteca".to_string(),
            livro.to_string(),
            capitulo.clone(),
            "Fixação".to_string(),
        ];
        let mut tela = Self {
            breadcrumb,
            texto_busca: fixture.texto_busca.to_string(),
            livro: livro.to_string(),
            livro_slug: livro_slug.to_string(),
            capitulo,
            capitulo_id: capitulo_id.to_string(),
            titulo,
            abas: [
                fixture.abas[0].to_string(),
                fixture.abas[1].to_string(),
                fixture.abas[2].to_string(),
            ],
            aba_ativa: fixture.aba_ativa.to_string(),
            perguntas,
            pdf,
            preferencias: PreferenciasLeitura::default(),
            estado_local: estado.clone(),
            capitulos,
            capitulo_selecionado: relatorio.numero,
            indice_ativa,
            ultima_acao: None,
            lateral_visivel: true,
            livros: Vec::new(),
            seletor_livro_aberto: false,
            scroll_lista_livros: 0.0,
            ultimo_topo: chrome::RespostaTopo::default(),
            foco_resposta: None,
            offset_pdf: offset,
            motor_pdf: None,
            ultima_geometria: GeometriaFixacao::vazia(),
            scroll_perguntas: 0.0,
            scroll_pdf: 0.0,
            scroll_pdf_x: 0.0,
            foco_busca_pdf: false,
            foco_pagina_pdf: false,
            paginas: None,
            modo_fallback_pdf: false,
            texto_pagina_pdf: None,
            origem_fixture: false,
            textura_pdf: None,
            chave_textura: None,
            pendente_resize: None,
            largura_leitura_atual: 500.0,
            dimensoes_textura: None,
            destaques_pdf: Vec::new(),
            erro_pdf: None,
        };
        tela.sanitizar_textos();
        tela
    }

    pub fn motor_compartilhado(&self) -> Option<Arc<dyn MotorPdf>> {
        self.motor_pdf.clone()
    }

    pub fn com_motor(mut self, motor: Arc<dyn MotorPdf>) -> Self {
        let total = motor.total_paginas();
        if total > 0 {
            self.pdf.total_paginas = total as u32;
            self.pdf.pagina_atual =
                clamp_pagina(self.pdf.pagina_atual as usize, total) as u32;
            if self.offset_pdf.is_some() {
                self.pdf.pagina_impressa =
                    pagina_impressa_por_offset(self.pdf.pagina_atual, self.offset_pdf);
            }
            if self.pdf.pagina_destaque_pdf.is_some() {
                self.pdf.pagina_destaque_pdf = Some(self.pdf.pagina_atual);
            }
            self.pdf.folha_rodape = format!("Folha PDF {}", self.pdf.pagina_atual);
        }
        self.motor_pdf = Some(motor);
        self.chave_textura = None;
        self.pendente_resize = None;
        self.erro_pdf = None;
        self.textura_pdf = None;
        self.destaques_pdf.clear();
        self.modo_fallback_pdf = false;
        self.texto_pagina_pdf = None;
        self
    }

    pub fn respondidas(&self) -> usize {
        self.perguntas
            .iter()
            .filter(|pergunta| pergunta.estado == EstadoPergunta::Respondida)
            .count()
    }

    pub fn total_perguntas(&self) -> usize {
        self.perguntas.len()
    }

    pub fn progresso_label(&self) -> String {
        format!("{} de {} respondidas", self.respondidas(), self.total_perguntas())
    }

    pub fn geometria(&self) -> GeometriaFixacao {
        self.ultima_geometria.clone()
    }

    pub fn largura_pagina_pontos(&self) -> f32 {
        self.motor_pdf
            .as_ref()
            .map(|motor| motor.tamanho_pagina_pontos(self.pdf.pagina_atual as usize).0)
            .unwrap_or(595.0)
    }

    pub fn altura_pagina_pontos(&self) -> f32 {
        self.motor_pdf
            .as_ref()
            .map(|motor| motor.tamanho_pagina_pontos(self.pdf.pagina_atual as usize).1)
            .unwrap_or(842.0)
    }

    pub fn percentual_zoom_exibido(&self) -> u16 {
        self.preferencias.percentual_exibido(
            self.ultima_geometria.viewport_pdf.width(),
            self.largura_pagina_pontos(),
        )
    }

    pub fn definir_paginas(&mut self, paginas: PaginasDisponiveis) {
        let total = self.pdf.total_paginas;
        let atual = if total > 0 {
            paginas.normalizar(self.pdf.pagina_atual, total as usize)
        } else {
            self.pdf.pagina_atual
        };
        self.paginas = Some(paginas);
        if total > 0 {
            self.ir_para_pagina_pdf(atual);
        }
    }

    pub fn ir_para_pagina(&mut self, pagina: u32) {
        self.ir_para_pagina_pdf(pagina);
    }

    fn rotulo_contador_pagina(&self) -> String {
        if let Some(paginas) = &self.paginas {
            paginas.rotulo_contador(self.pdf.pagina_atual, self.pdf.total_paginas as usize)
        } else {
            format!(
                "{} / {}",
                self.pdf.pagina_atual, self.pdf.total_paginas
            )
        }
    }

    fn pagina_disponivel(&self, pagina: u32) -> bool {
        self.paginas
            .as_ref()
            .map(|paginas| paginas.contem(pagina))
            .unwrap_or(true)
    }

    fn pergunta_tem_alvo_disponivel(&self, indice: usize) -> bool {
        self.perguntas
            .get(indice)
            .and_then(|pergunta| pergunta.pagina_pdf_alvo)
            .map(|pagina| self.pagina_disponivel(pagina))
            .unwrap_or(false)
    }

    fn pagina_anterior_destino(&self) -> Option<u32> {
        let atual = self.pdf.pagina_atual;
        if let Some(paginas) = &self.paginas {
            paginas.anterior(atual)
        } else if atual > 1 {
            Some(atual - 1)
        } else {
            None
        }
    }

    fn proxima_pagina_destino(&self) -> Option<u32> {
        let atual = self.pdf.pagina_atual;
        if let Some(paginas) = &self.paginas {
            paginas.proxima(atual)
        } else if atual < self.pdf.total_paginas {
            Some(atual + 1)
        } else {
            None
        }
    }

    fn citacao_fora_da_faixa(&self, pagina: u32) -> bool {
        self.paginas
            .as_ref()
            .map(|paginas| paginas.citacao_fora_da_faixa(pagina))
            .unwrap_or(false)
    }

    fn sanitizar_textos(&mut self) {
        fn limpar(texto: &str) -> String {
            sanitizar_markdown(texto)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        }
        self.titulo = limpar(&self.titulo);
        self.capitulo = limpar(&self.capitulo);
        self.livro = limpar(&self.livro);
        self.aba_ativa = limpar(&self.aba_ativa);
        for item in &mut self.breadcrumb {
            *item = limpar(item);
        }
        for capitulo in &mut self.capitulos {
            capitulo.rotulo = limpar(&capitulo.rotulo);
        }
        for livro in &mut self.livros {
            livro.0 = limpar(&livro.0);
            livro.1 = limpar(&livro.1);
        }
        self.pdf.cabecalho_pagina = limpar(&self.pdf.cabecalho_pagina);
        self.pdf.destaque_titulo = limpar(&self.pdf.destaque_titulo);
        self.pdf.destaque_texto = limpar(&self.pdf.destaque_texto);
        self.pdf.titulo_pagina = limpar(&self.pdf.titulo_pagina);
        self.pdf.folha_rodape = limpar(&self.pdf.folha_rodape);
        self.pdf.rodape_esquerdo = limpar(&self.pdf.rodape_esquerdo);
        for paragrafo in &mut self.pdf.paragrafos {
            *paragrafo = limpar(paragrafo);
        }
        for paragrafo in &mut self.pdf.paragrafos_secundarios {
            *paragrafo = limpar(paragrafo);
        }
        for pergunta in &mut self.perguntas {
            pergunta.enunciado = limpar(&pergunta.enunciado);
            pergunta.feedback = pergunta.feedback.as_ref().map(|f| limpar(f));
            pergunta.rotulo_pagina = limpar(&pergunta.rotulo_pagina);
            pergunta.placeholder = limpar(&pergunta.placeholder);
            pergunta.resposta_verificada = pergunta
                .resposta_verificada
                .as_ref()
                .map(|texto| limpar(texto));
            pergunta.link_aprofundar = pergunta
                .link_aprofundar
                .as_ref()
                .map(|texto| limpar(texto));
            pergunta.erro_validacao = pergunta
                .erro_validacao
                .as_ref()
                .map(|texto| limpar(texto));
            for acao in &mut pergunta.acoes {
                *acao = limpar(acao);
            }
            for ponto in &mut pergunta.pontos_gabarito {
                *ponto = limpar(ponto);
            }
        }
    }

    pub fn mostrar(&mut self, ctx: &Context) {
        tema::aplicar_tema(ctx);
        self.sanitizar_textos();
        chrome::tratar_escape_seletor(ctx, &mut self.seletor_livro_aberto);
        let seletor_estava_aberto = self.seletor_livro_aberto;
        let tela_rect = ctx.screen_rect();
        let texto_busca = self.texto_busca.clone();
        let breadcrumb_owned: Vec<String> = if self.breadcrumb.is_empty() {
            vec![
                "Biblioteca".to_string(),
                self.livro.clone(),
                self.capitulo.clone(),
                "Fixação".to_string(),
            ]
        } else {
            self.breadcrumb.clone()
        };
        let breadcrumb: Vec<&str> = breadcrumb_owned.iter().map(String::as_str).collect();
        let resposta = chrome::desenhar_barra_superior_com_lateral(
            ctx,
            &ConfigChrome {
                breadcrumb: &breadcrumb,
                mostrar_busca: true,
                texto_busca: &texto_busca,
                acao_direita: None,
                largura_busca: Some(LARGURA_BUSCA),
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

        if self.lateral_visivel {
            chrome::desenhar_sidebar_base(ctx, LARGURA_SIDEBAR, |ui| {
                self.desenhar_sidebar(ui);
            });
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(FUNDO_PRINCIPAL)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| {
                let area = ui.max_rect();
                let painter = ui.painter().clone();
                let mut geo = self.calcular_geometria(ctx, &painter, tela_rect, area);
                if !self.seletor_livro_aberto && self.processar_scroll(ctx, &geo) {
                    geo = self.calcular_geometria(ctx, &painter, tela_rect, area);
                }
                let campo_busca_antes = geo.campo_busca_pdf.is_some();
                let resultados_busca_antes = geo.resultados_busca_pdf.len();
                let mudou = if self.seletor_livro_aberto {
                    false
                } else {
                    self.processar_interacoes(ui, ctx, &geo)
                };
                if mudou {
                    geo = self.calcular_geometria(ctx, &painter, tela_rect, area);
                    if let Some(campo) = geo.campo_busca_pdf {
                        if !campo_busca_antes {
                            ui.interact(campo, Id::new("fix_pdf_busca_campo"), Sense::click());
                        }
                    }
                    for (indice, rect) in geo.resultados_busca_pdf.iter().enumerate() {
                        if indice >= resultados_busca_antes {
                            ui.interact(
                                *rect,
                                Id::new(("fix_pdf_busca_resultado", indice)),
                                Sense::click(),
                            );
                        }
                    }
                }
                if self.preferencias.modo != ModoLeitura::Pdf {
                    self.scroll_perguntas = self
                        .scroll_perguntas
                        .clamp(0.0, geo.scroll_perguntas_max);
                }
                if self.preferencias.modo != ModoLeitura::Texto {
                    self.scroll_pdf = self.scroll_pdf.clamp(0.0, geo.scroll_pdf_max);
                    self.scroll_pdf_x = self.scroll_pdf_x.clamp(0.0, geo.scroll_pdf_x_max);
                }
                self.ultima_geometria = geo.clone();
                self.desenhar_principal(ui, ctx, &geo);
            });

        if self.lateral_visivel && self.seletor_livro_aberto && self.livros.len() > 1 {
            let seletor = self.ultima_geometria.seletor_livro;
            if let Some(slug) = chrome::mostrar_lista_livros(
                ctx,
                tela_rect,
                seletor,
                &self.livros,
                &self.livro_slug,
                &mut self.seletor_livro_aberto,
                &mut self.scroll_lista_livros,
                seletor_estava_aberto,
            ) {
                self.ultima_acao = Some(AcaoFixacao::TrocarLivro(slug));
            }
        }
        if self.lateral_visivel && self.seletor_livro_aberto && self.livros.len() > 1 {
            let layout = chrome::layout_lista_livros(
                self.ultima_geometria.seletor_livro,
                tela_rect,
                self.livros.len(),
                self.scroll_lista_livros,
            );
            self.ultima_geometria.lista_livros = Some(layout.lista);
            self.ultima_geometria.itens_livros = layout.itens;
        } else {
            self.ultima_geometria.lista_livros = None;
            self.ultima_geometria.itens_livros.clear();
        }
    }

    fn desenhar_sidebar(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let inner = Rect::from_min_max(
            Pos2::new(area.left(), area.top() + 4.0),
            area.max,
        );
        let (seletor, abas, capitulos) = layout_sidebar_area(inner, self.capitulos.len());
        let painter = ui.painter().clone();
        let hover = ui.ctx().pointer_hover_pos();
        if self.livros.len() <= 1 {
            self.seletor_livro_aberto = false;
        }
        let retorno_seletor = chrome::botao_seletor_livro(
            ui,
            Id::new("fix_sidebar_livro"),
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

        let container_abas = Rect::from_min_size(
            Pos2::new(seletor.left(), seletor.bottom() + 16.0),
            Vec2::new(seletor.width(), 28.0),
        );
        painter.rect_filled(container_abas, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        for (indice, aba) in self.abas.clone().iter().enumerate() {
            let Some(rect) = abas.get(indice) else {
                continue;
            };
            let resp = ui.interact(*rect, Id::new(("fix_aba", indice)), Sense::click());
            let ativa = *aba == self.aba_ativa;
            if ativa {
                painter.rect_filled(*rect, 4.0, FUNDO_FOLHA);
            } else if resp.hovered() {
                painter.rect_filled(*rect, 4.0, FUNDO_CHROME);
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
                aba,
                tema::fonte_ui(12.0),
                cor,
            );
            if resp.clicked() && !ativa {
                self.ultima_acao = Some(AcaoFixacao::IrParaAba(aba.clone()));
            }
        }

        let mut capitulo_clicado = None;
        for (indice, capitulo) in self.capitulos.iter().enumerate() {
            let Some(rect) = capitulos.get(indice) else {
                continue;
            };
            let pronto = capitulo.relatorio_pronto;
            let resp = ui.interact(
                *rect,
                Id::new(("fix_capitulo", indice)),
                if pronto { Sense::click() } else { Sense::hover() },
            );
            let resp = if pronto {
                resp
            } else {
                resp.on_hover_text("Pendente")
            };
            let selecionado = capitulo.selecionado && pronto;
            if selecionado {
                painter.rect_filled(*rect, RAIO_BOTAO, ACENTO_FUNDO_SUAVE);
            } else if pronto && resp.hovered() {
                painter.rect_filled(*rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
            }
            let cor_ponto = componentes::cor_prioridade(&capitulo.prioridade);
            painter.circle_filled(
                Pos2::new(rect.left() + 12.0, rect.center().y),
                4.0,
                if pronto { cor_ponto } else { TEXTO_DISCRETO },
            );
            let cor_texto = if !pronto {
                TEXTO_DISCRETO
            } else if selecionado {
                ACENTO_TEXTO_ATIVO
            } else if resp.hovered() || hover.map_or(false, |pos| rect.contains(pos)) {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            };
            let fonte = tema::fonte_ui(13.0);
            let largura_texto_cap = rect.width() - 24.0 - 8.0;
            painter.text(
                Pos2::new(rect.left() + 24.0, rect.center().y),
                Align2::LEFT_CENTER,
                truncar_rotulo(&painter, &capitulo.rotulo, &fonte, largura_texto_cap),
                fonte,
                cor_texto,
            );
            if pronto && resp.clicked() {
                capitulo_clicado = Some(capitulo.numero);
            }
        }
        if let Some(numero) = capitulo_clicado {
            self.capitulo_selecionado = Some(numero);
            for row in &mut self.capitulos {
                row.selecionado = row.numero == numero;
            }
            self.scroll_perguntas = 0.0;
            self.scroll_pdf = 0.0;
            self.scroll_pdf_x = 0.0;
            self.ultima_acao = Some(AcaoFixacao::SelecionarCapitulo(numero));
        }
    }

    fn calcular_geometria(
        &self,
        ctx: &Context,
        painter: &Painter,
        screen: Rect,
        _principal: Rect,
    ) -> GeometriaFixacao {
        let tela = Rect::from_min_size(Pos2::ZERO, screen.size());
        let chrome = Rect::from_min_size(Pos2::ZERO, Vec2::new(tela.width(), tema::ALTURA_CHROME));
        let largura_sidebar = if self.lateral_visivel { LARGURA_SIDEBAR } else { 0.0 };
        let sidebar = Rect::from_min_max(
            Pos2::new(0.0, tema::ALTURA_CHROME),
            Pos2::new(largura_sidebar, tela.bottom()),
        );
        let largura_livre = (tela.width() - largura_sidebar).max(0.0);
        let central_largura = match self.preferencias.modo {
            ModoLeitura::Texto => largura_livre,
            ModoLeitura::Pdf => 0.0,
            ModoLeitura::Hibrido => {
                (tela.width() * PROPORCAO_PAINEL_CENTRAL).min(largura_livre)
            }
        };
        // Só com as perguntas não há barra do PDF: a faixa dela fica para o controle de modo.
        let topo_central = if self.preferencias.modo == ModoLeitura::Texto {
            tema::ALTURA_CHROME + ALTURA_BARRA_PDF
        } else {
            tema::ALTURA_CHROME
        };
        let central = Rect::from_min_max(
            Pos2::new(largura_sidebar, topo_central),
            Pos2::new(largura_sidebar + central_largura, tela.bottom()),
        );
        let (painel_inicio, painel_fim) = match self.preferencias.modo {
            ModoLeitura::Pdf => (largura_sidebar, tela.right()),
            ModoLeitura::Hibrido => (central.right(), tela.right()),
            ModoLeitura::Texto => (central.right(), central.right()),
        };
        let painel_pdf = Rect::from_min_max(
            Pos2::new(painel_inicio, tema::ALTURA_CHROME),
            Pos2::new(painel_fim, tela.bottom()),
        );
        let barra_pdf = Rect::from_min_size(
            painel_pdf.min,
            Vec2::new(painel_pdf.width(), ALTURA_BARRA_PDF),
        );
        let viewport_pdf = Rect::from_min_max(
            Pos2::new(painel_pdf.left(), barra_pdf.bottom()),
            painel_pdf.max,
        );

        let (seletor_livro, abas, capitulos) = if self.lateral_visivel {
            let inner_sidebar = Rect::from_min_max(
                Pos2::new(sidebar.left() + 8.0, sidebar.top() + 16.0),
                Pos2::new(sidebar.right() - 8.0, sidebar.bottom() - 12.0),
            );
            layout_sidebar_area(inner_sidebar, self.capitulos.len())
        } else {
            (
                Rect::ZERO,
                [Rect::ZERO; 3],
                (0..self.capitulos.len()).map(|_| Rect::ZERO).collect(),
            )
        };
        let (lista_livros, itens_livros) = if self.lateral_visivel
            && self.seletor_livro_aberto
            && self.livros.len() > 1
        {
            let layout = chrome::layout_lista_livros(
                seletor_livro,
                tela,
                self.livros.len(),
                self.scroll_lista_livros,
            );
            (Some(layout.lista), layout.itens)
        } else {
            (None, Vec::new())
        };

        let largura_coluna = (central.width() - PADDING_CENTRAL_X * 2.0)
            .clamp(0.0, leitura::LARGURA_TEXTO_MAX);
        let content_left = central.center().x - largura_coluna / 2.0;
        let content_right = content_left + largura_coluna;
        let content_width = largura_coluna.max(0.0);
        let header_top = central.top() + PADDING_CENTRAL_Y;

        let progresso = self.progresso_label();
        let fonte_progresso = tema::fonte_ui(13.0);
        let largura_progresso = largura_texto(painter, &progresso, fonte_progresso.clone());
        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0);
        let largura_titulo_max = (content_width - largura_progresso - 16.0).max(0.0);
        let linhas_titulo = quebrar_texto(
            painter,
            &self.titulo,
            &fonte_titulo,
            largura_titulo_max,
            4,
            false,
        );
        let linhas_titulo = if linhas_titulo.is_empty() {
            vec![String::new()]
        } else {
            linhas_titulo
        };
        let altura_titulo = linhas_titulo.len() as f32 * 28.0;
        let altura_cabecalho = altura_titulo.max(28.0);
        let mut cabecalho = Rect::from_min_size(
            Pos2::new(content_left, header_top),
            Vec2::new(content_width, altura_cabecalho + 16.0),
        );
        let lista_top = cabecalho.bottom() + 1.0 + 24.0;

        let mut perguntas_geo = Vec::with_capacity(self.perguntas.len());
        let mut cursor = lista_top;
        let mut link_voltar_leitura = None;
        if self.perguntas.is_empty() {
            let link_y = lista_top + 40.0;
            link_voltar_leitura = Some(Rect::from_min_size(
                Pos2::new(content_left, link_y),
                Vec2::new(160.0, 24.0),
            ));
        }
        for (indice, pergunta) in self.perguntas.iter().enumerate() {
            let top_padding = if indice == 0 {
                0.0
            } else if pergunta.estado == EstadoPergunta::Pendente {
                24.0
            } else if pergunta.estado == EstadoPergunta::Ativa {
                PADDING_BLOCO_ATIVO_Y
            } else {
                PADDING_BLOCO_Y
            };
            let inicio = cursor;
            let mut y = inicio + top_padding;
            let mut gp = GeometriaPergunta {
                indice,
                rect: Rect::ZERO,
                titulo: Rect::ZERO,
                status: None,
                resposta_box: None,
                feedback: None,
                chip_pagina: None,
                link_aprofundar: None,
                textarea: None,
                botao_revelar: None,
                botao_verificar: None,
                erro_validacao: None,
                gabarito_box: None,
                seta_expandir: None,
            };
            match pergunta.estado {
                EstadoPergunta::Respondida => {
                    let fonte_status = tema::fonte_ui(12.0);
                    let status_texto = "Respondida";
                    let largura_status =
                        largura_texto(painter, status_texto, fonte_status);
                    let status_rect = Rect::from_min_size(
                        Pos2::new(content_right - largura_status, y),
                        Vec2::new(largura_status, 16.0),
                    );
                    gp.status = Some(status_rect);
                    let fonte_titulo = tema::fonte_editorial_para(ctx, 18.0);
                    let largura_titulo =
                        (content_width - largura_status - 16.0).max(0.0);
                    let linhas = quebrar_texto(
                        painter,
                        &pergunta.enunciado,
                        &fonte_titulo,
                        largura_titulo,
                        usize::MAX,
                        false,
                    );
                    let altura = linhas.len().max(1) as f32 * LINHA_TITULO_PERGUNTA;
                    gp.titulo = Rect::from_min_size(
                        Pos2::new(content_left, y),
                        Vec2::new(largura_titulo, altura),
                    );
                    y += altura + 8.0;

                    let fonte_bloco = tema::fonte_ui(13.0);
                    let linhas_resposta = quebrar_texto(
                        painter,
                        &pergunta.resposta,
                        &fonte_bloco,
                        content_width - 32.0,
                        usize::MAX,
                        false,
                    );
                    let altura_resposta =
                        8.0 + 16.0 + 4.0 + linhas_resposta.len().max(1) as f32 * LINHA_TEXTO_BLOCO + 8.0;
                    gp.resposta_box = Some(Rect::from_min_size(
                        Pos2::new(content_left, y),
                        Vec2::new(content_width, altura_resposta),
                    ));
                    y += altura_resposta + 8.0;

                    if let Some(feedback) = pergunta.feedback.as_deref() {
                        y += 4.0;
                        let linhas_feedback = quebrar_texto(
                            painter,
                            feedback,
                            &fonte_bloco,
                            content_width,
                            usize::MAX,
                            false,
                        );
                        let altura_feedback =
                            linhas_feedback.len().max(1) as f32 * LINHA_TEXTO_BLOCO;
                        gp.feedback = Some(Rect::from_min_size(
                            Pos2::new(content_left, y),
                            Vec2::new(content_width, altura_feedback),
                        ));
                        y += altura_feedback + 4.0;
                    }

                    let fonte_chip = tema::fonte_mono(12.0);
                    if !pergunta.rotulo_pagina.trim().is_empty() {
                        let largura_chip =
                            largura_texto(painter, &pergunta.rotulo_pagina, fonte_chip) + 12.0;
                        let chip = Rect::from_min_size(
                            Pos2::new(content_left, y),
                            Vec2::new(largura_chip, 20.0),
                        );
                        gp.chip_pagina = Some(chip);
                    }

                    if let Some(link) = pergunta.link_aprofundar.as_deref() {
                        let fonte_link = tema::fonte_ui(12.0);
                        let largura_link = largura_texto(painter, link, fonte_link) + 4.0;
                        gp.link_aprofundar = Some(Rect::from_min_size(
                            Pos2::new(content_right - largura_link, y),
                            Vec2::new(largura_link, 20.0),
                        ));
                    }
                    y += 20.0 + PADDING_BLOCO_ATIVO_Y;
                }
                EstadoPergunta::Ativa => {
                    let fonte_chip = tema::fonte_mono(12.0);
                    let largura_chip = if pergunta.rotulo_pagina.trim().is_empty() {
                        0.0
                    } else {
                        let rotulo_chip = if pergunta.citacao_sincronizada
                            || pergunta.citacao_ativa
                        {
                            format!("{} ⇄", pergunta.rotulo_pagina)
                        } else {
                            pergunta.rotulo_pagina.clone()
                        };
                        let largura = largura_texto(painter, &rotulo_chip, fonte_chip) + 12.0;
                        gp.chip_pagina = Some(Rect::from_min_size(
                            Pos2::new(content_right - largura, y),
                            Vec2::new(largura, 20.0),
                        ));
                        largura
                    };

                    let fonte_titulo = tema::fonte_editorial_para(ctx, 18.0);
                    let largura_titulo =
                        (content_width - largura_chip - 8.0).max(0.0);
                    let linhas = quebrar_texto(
                        painter,
                        &pergunta.enunciado,
                        &fonte_titulo,
                        largura_titulo,
                        usize::MAX,
                        false,
                    );
                    let altura = linhas.len().max(1) as f32 * LINHA_TITULO_PERGUNTA;
                    gp.titulo = Rect::from_min_size(
                        Pos2::new(content_left, y),
                        Vec2::new(largura_titulo, altura),
                    );
                    y += altura + 16.0;

                    y += 16.0 + 4.0;
                    let textarea = Rect::from_min_size(
                        Pos2::new(content_left, y),
                        Vec2::new(content_width, ALTURA_TEXTAREA),
                    );
                    gp.textarea = Some(textarea);
                    y += ALTURA_TEXTAREA;

                    if let Some(erro) = pergunta.erro_validacao.as_deref() {
                        y += 4.0;
                        let linhas_erro = quebrar_texto(
                            painter,
                            erro,
                            &tema::fonte_ui(12.0),
                            content_width,
                            2,
                            false,
                        );
                        let altura_erro =
                            linhas_erro.len().max(1) as f32 * 16.0;
                        gp.erro_validacao = Some(Rect::from_min_size(
                            Pos2::new(content_left, y),
                            Vec2::new(content_width, altura_erro),
                        ));
                        y += altura_erro;
                    }

                    if pergunta.gabarito_revelado {
                        y += 8.0;
                        let texto_gabarito = texto_gabarito_exibido(pergunta);
                        let linhas_gabarito = quebrar_texto(
                            painter,
                            &texto_gabarito,
                            &tema::fonte_ui(13.0),
                            content_width - 32.0,
                            usize::MAX,
                            false,
                        );
                        let altura_gabarito = 8.0
                            + 16.0
                            + 4.0
                            + linhas_gabarito.len().max(1) as f32 * LINHA_TEXTO_BLOCO
                            + 8.0;
                        gp.gabarito_box = Some(Rect::from_min_size(
                            Pos2::new(content_left, y),
                            Vec2::new(content_width, altura_gabarito),
                        ));
                        y += altura_gabarito;
                    }

                    y += 16.0;
                    let fonte_botao = tema::fonte_ui(13.0);
                    let largura_revelar =
                        largura_texto(painter, "Revelar gabarito", fonte_botao.clone()) + 32.0;
                    let largura_verificar =
                        largura_texto(painter, "Verificar resposta", fonte_botao) + 32.0;
                    let revelar = Rect::from_min_size(
                        Pos2::new(content_left, y),
                        Vec2::new(largura_revelar, ALTURA_BOTAO),
                    );
                    let verificar = Rect::from_min_size(
                        Pos2::new(content_right - largura_verificar, y),
                        Vec2::new(largura_verificar, ALTURA_BOTAO),
                    );
                    gp.botao_revelar = Some(revelar);
                    gp.botao_verificar = Some(verificar);
                    y += ALTURA_BOTAO + PADDING_BLOCO_ATIVO_Y;
                }
                EstadoPergunta::Pendente => {
                    let fonte = tema::fonte_ui(14.0);
                    let seta = Rect::from_min_size(
                        Pos2::new(content_right - 18.0, y + 2.0),
                        Vec2::splat(18.0),
                    );
                    gp.seta_expandir = Some(seta);
                    let linhas = quebrar_texto_pretty(
                        painter,
                        &pergunta.enunciado,
                        &fonte,
                        content_width - 18.0 - 16.0,
                        usize::MAX,
                        false,
                    );
                    let altura = linhas.len().max(1) as f32 * 22.0;
                    gp.titulo = Rect::from_min_size(
                        Pos2::new(content_left, y),
                        Vec2::new(content_width - 18.0 - 16.0, altura),
                    );
                    y += altura + 4.0;

                    let fonte_chip = tema::fonte_mono(12.0);
                    if !pergunta.rotulo_pagina.trim().is_empty() {
                        let largura_chip =
                            largura_texto(painter, &pergunta.rotulo_pagina, fonte_chip) + 12.0;
                        gp.chip_pagina = Some(Rect::from_min_size(
                            Pos2::new(content_left, y),
                            Vec2::new(largura_chip, 20.0),
                        ));
                        y += 20.0;
                    }
                }
            }
            gp.rect = Rect::from_min_max(
                Pos2::new(content_left, inicio),
                Pos2::new(content_right, y),
            );
            cursor = y + 1.0;
            perguntas_geo.push(gp);
        }
        let mut lista = Rect::from_min_max(
            Pos2::new(content_left, lista_top),
            Pos2::new(content_right, (cursor - 1.0).max(lista_top)),
        );
        let conteudo_bottom = if self.perguntas.is_empty() {
            link_voltar_leitura
                .map(|rect| rect.bottom())
                .unwrap_or(lista.bottom())
        } else {
            lista.bottom()
        };
        let scroll_perguntas_max =
            (conteudo_bottom + PADDING_CENTRAL_Y - central.bottom()).max(0.0);
        let off_central = if self.preferencias.modo == ModoLeitura::Pdf {
            0.0
        } else {
            self.scroll_perguntas.clamp(0.0, scroll_perguntas_max)
        };
        if off_central > 0.0 {
            let delta = Vec2::new(0.0, -off_central);
            cabecalho = cabecalho.translate(delta);
            lista = lista.translate(delta);
            link_voltar_leitura = link_voltar_leitura.map(|rect| rect.translate(delta));
            for gp in &mut perguntas_geo {
                transladar_geometria_pergunta(gp, delta);
            }
        }
        if self.preferencias.modo == ModoLeitura::Pdf {
            cabecalho = Rect::ZERO;
            lista = Rect::ZERO;
            perguntas_geo.clear();
            link_voltar_leitura = None;
        }

        let painel_left = painel_pdf.left();
        let painel_right = painel_pdf.right();
        let toolbar_centro_y = barra_pdf.center().y;
        let pagina_label = self.rotulo_contador_pagina();
        let fonte_mono = tema::fonte_mono(12.0);
        let largura_pagina_label = largura_texto(painter, &pagina_label, fonte_mono.clone()) + 8.0;
        let pontos_largura = self
            .motor_pdf
            .as_ref()
            .map(|motor| motor.tamanho_pagina_pontos(self.pdf.pagina_atual as usize).0)
            .unwrap_or(595.0);
        let pontos_altura = self
            .motor_pdf
            .as_ref()
            .map(|motor| motor.tamanho_pagina_pontos(self.pdf.pagina_atual as usize).1)
            .unwrap_or(842.0);
        let zoom_exibido = self
            .preferencias
            .percentual_exibido(viewport_pdf.width(), pontos_largura);
        let zoom_label = format!("{}%", zoom_exibido);
        let largura_zoom_texto = largura_texto(painter, &zoom_label, fonte_mono);
        let compacto_controle = tela.width() < leitura::LIMITE_CONTROLE_MODO_COMPACTO;
        let controle_modo = leitura::rect_controle(tela, tema::ALTURA_CHROME, compacto_controle);
        let segmentos_modo = leitura::segmentos_controle(controle_modo);
        let largura_controle = controle_modo.width();

        let niveis_barra = [
            (16.0_f32, 4.0_f32, 28.0_f32, true),
            (8.0_f32, 2.0_f32, 26.0_f32, true),
            (4.0_f32, 1.0_f32, 22.0_f32, false),
        ];
        let mut nivel_barra = niveis_barra[2];
        nivel_barra.2 = ((barra_pdf.width()
            - largura_controle
            - 24.0
            - largura_pagina_label
            - 4.0
            - 6.0)
            / 6.0)
            .floor()
            .clamp(1.0, 22.0);
        for nivel in niveis_barra {
            let (margem, espaco, botao, mostrar_rotulo_zoom) = nivel;
            let zoom_largura = if mostrar_rotulo_zoom {
                largura_zoom_texto + 8.0
            } else {
                0.0
            };
            let espacos_zoom = if mostrar_rotulo_zoom {
                2.0 * espaco
            } else {
                espaco
            };
            let largura_necessaria = margem
                + 6.0 * botao
                + largura_controle
                + 24.0
                + largura_pagina_label
                + zoom_largura
                + espacos_zoom
                + 6.0 * espaco;
            if largura_necessaria <= barra_pdf.width() {
                nivel_barra = nivel;
                break;
            }
        }
        let (margem_barra, espaco_barra, botao_barra, mostrar_rotulo_zoom) = nivel_barra;
        let metade_botao = botao_barra / 2.0;
        let botao_y = toolbar_centro_y - metade_botao;
        let botao_pagina_anterior = Rect::from_min_size(
            Pos2::new(painel_left + margem_barra, botao_y),
            Vec2::splat(botao_barra),
        );
        let rotulo_pagina = Rect::from_min_size(
            Pos2::new(botao_pagina_anterior.right() + espaco_barra, botao_y),
            Vec2::new(largura_pagina_label, botao_barra),
        );
        let botao_proxima_pagina = Rect::from_min_size(
            Pos2::new(rotulo_pagina.right() + espaco_barra, botao_y),
            Vec2::splat(botao_barra),
        );

        let botao_ajustar_largura = Rect::from_min_size(
            Pos2::new(
                controle_modo.left() - 8.0 - botao_barra,
                botao_y,
            ),
            Vec2::splat(botao_barra),
        );
        let botao_buscar_pdf = Rect::from_min_size(
            Pos2::new(
                botao_ajustar_largura.left() - espaco_barra - botao_barra,
                botao_y,
            ),
            Vec2::splat(botao_barra),
        );
        let _ = (painel_left, painel_right);

        let largura_zoom_label = if mostrar_rotulo_zoom {
            largura_zoom_texto + 8.0
        } else {
            0.0
        };
        let largura_grupo_zoom = if mostrar_rotulo_zoom {
            botao_barra + espaco_barra + largura_zoom_label + espaco_barra + botao_barra
        } else {
            botao_barra + espaco_barra + botao_barra
        };
        let centro_grupo = (botao_proxima_pagina.right() + botao_buscar_pdf.left()) / 2.0;
        let zoom_inicio_x = centro_grupo - largura_grupo_zoom / 2.0;
        let botao_zoom_menos = Rect::from_min_size(
            Pos2::new(zoom_inicio_x, botao_y),
            Vec2::splat(botao_barra),
        );
        let rotulo_zoom = if mostrar_rotulo_zoom {
            Rect::from_min_size(
                Pos2::new(botao_zoom_menos.right() + espaco_barra, botao_y),
                Vec2::new(largura_zoom_label, botao_barra),
            )
        } else {
            Rect::from_min_size(
                Pos2::new(botao_zoom_menos.right() + espaco_barra / 2.0, botao_y),
                Vec2::new(0.0, botao_barra),
            )
        };
        let botao_zoom_mais = Rect::from_min_size(
            Pos2::new(
                if mostrar_rotulo_zoom {
                    rotulo_zoom.right() + espaco_barra
                } else {
                    botao_zoom_menos.right() + espaco_barra
                },
                botao_y,
            ),
            Vec2::splat(botao_barra),
        );

        let largura_folha = self
            .preferencias
            .largura_folha(viewport_pdf.width(), pontos_largura);
        let excesso_x = (largura_folha + 48.0 - viewport_pdf.width()).max(0.0);
        let scroll_pdf_x_max = excesso_x;
        let off_x = self.scroll_pdf_x.clamp(0.0, scroll_pdf_x_max);
        let folha_left = if excesso_x > 0.0 {
            viewport_pdf.left() + 24.0 - off_x
        } else {
            viewport_pdf.left() + (viewport_pdf.width() - largura_folha) / 2.0
        };
        let folha_top_base = viewport_pdf.top() + 24.0;
        let altura_folha = if self.motor_pdf.is_some() {
            largura_folha * pontos_altura.max(1.0) / pontos_largura.max(1.0)
        } else {
            let layout = self.layout_editorial(ctx, painter, largura_folha - 80.0);
            let fator = largura_folha / LARGURA_FOLHA_PDF;
            if fator > 1.0001 {
                layout
                    .altura
                    .max(largura_folha * 842.0 / 595.0)
            } else {
                layout.altura
            }
        };
        let scroll_pdf_max =
            (folha_top_base + altura_folha + 24.0 - viewport_pdf.bottom()).max(0.0);
        let off_y = self.scroll_pdf.clamp(0.0, scroll_pdf_max);
        let folha_pdf = Rect::from_min_size(
            Pos2::new(folha_left, folha_top_base - off_y),
            Vec2::new(largura_folha, altura_folha),
        );
        let largura_campo_busca = (viewport_pdf.width() - 32.0).clamp(120.0, LARGURA_BUSCA);
        let campo_busca_pdf = if self.pdf.busca_aberta {
            Some(Rect::from_min_size(
                Pos2::new(barra_pdf.left() + 16.0, viewport_pdf.top() + 8.0),
                Vec2::new(largura_campo_busca, 32.0),
            ))
        } else {
            None
        };
        let resultados_busca_pdf = if let Some(campo) = campo_busca_pdf {
            (0..self.pdf.busca_resultados.len().min(5))
                .map(|indice| {
                    Rect::from_min_size(
                        Pos2::new(
                            campo.left(),
                            campo.bottom() + 4.0 + indice as f32 * 34.0,
                        ),
                        Vec2::new(campo.width(), 32.0),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };

        GeometriaFixacao {
            tela,
            chrome,
            sidebar,
            central,
            painel_pdf,
            barra_pdf,
            viewport_pdf,
            folha_pdf,
            cabecalho,
            lista,
            perguntas: perguntas_geo,
            seletor_livro,
            lista_livros,
            itens_livros,
            abas: abas.to_vec(),
            capitulos,
            botao_pagina_anterior,
            botao_proxima_pagina,
            rotulo_pagina,
            botao_zoom_menos,
            rotulo_zoom,
            botao_zoom_mais,
            botao_buscar_pdf,
            botao_ajustar_largura,
            controle_modo,
            segmentos_modo,
            link_voltar_leitura,
            scroll_perguntas_max,
            scroll_pdf_max,
            scroll_pdf_x_max,
            campo_busca_pdf,
            resultados_busca_pdf,
        }
    }

    fn processar_scroll(&mut self, ctx: &Context, geo: &GeometriaFixacao) -> bool {
        if crate::ui::busca::entrada_bloqueada(ctx) {
            return false;
        }
        let Some(pos) = ctx.pointer_hover_pos() else {
            return false;
        };
        let (scroll, modifiers) = ctx.input(|entrada| (entrada.raw_scroll_delta, entrada.modifiers));
        if scroll == Vec2::ZERO {
            return false;
        }
        let mut mudou = false;
        if self.preferencias.modo != ModoLeitura::Pdf && geo.central.contains(pos) {
            let antes = self.scroll_perguntas;
            self.scroll_perguntas =
                (self.scroll_perguntas - scroll.y).clamp(0.0, geo.scroll_perguntas_max);
            mudou |= (self.scroll_perguntas - antes).abs() > f32::EPSILON;
        } else if geo.viewport_pdf.contains(pos) {
            let (delta_y, delta_x) = if modifiers.shift && scroll.x == 0.0 {
                (0.0, scroll.y)
            } else {
                (scroll.y, scroll.x)
            };
            let antes_y = self.scroll_pdf;
            let antes_x = self.scroll_pdf_x;
            self.scroll_pdf = (self.scroll_pdf - delta_y).clamp(0.0, geo.scroll_pdf_max);
            self.scroll_pdf_x =
                (self.scroll_pdf_x - delta_x).clamp(0.0, geo.scroll_pdf_x_max);
            mudou |= (self.scroll_pdf - antes_y).abs() > f32::EPSILON;
            mudou |= (self.scroll_pdf_x - antes_x).abs() > f32::EPSILON;
        }
        mudou
    }

    fn atualizar_busca_pdf(&mut self) {
        let consulta = self.pdf.busca_texto.trim().to_string();
        if consulta.is_empty() {
            self.pdf.busca_resultados.clear();
            return;
        }
        let mut resultados = if let Some(motor) = &self.motor_pdf {
            motor.buscar_texto(&consulta)
        } else {
            Vec::new()
        };
        if let Some(paginas) = &self.paginas {
            resultados.retain(|ocorrencia| paginas.contem(ocorrencia.pagina_1based as u32));
        }
        self.pdf.busca_resultados = resultados;
    }

    fn confirmar_pagina_editada(&mut self) {
        let texto = self.pdf.pagina_editando.take().unwrap_or_default();
        self.foco_pagina_pdf = false;
        if let Ok(pagina) = texto.trim().parse::<u32>() {
            if pagina > 0 {
                let pagina_pdf = if let Some(paginas) = &self.paginas {
                    if !paginas.ilimitada() && paginas.offset_pdf().is_some() {
                        paginas.pagina_pdf_de_impressa(pagina)
                    } else {
                        pagina
                    }
                } else {
                    pagina
                };
                self.ir_para_pagina_pdf(pagina_pdf);
            }
        }
    }

    fn processar_interacoes(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        geo: &GeometriaFixacao,
    ) -> bool {
        let mut mudou = false;

        if self.preferencias.modo != ModoLeitura::Pdf {
            for (indice, gp) in geo.perguntas.iter().enumerate() {
                let Some(estado) = self.perguntas.get(indice).map(|p| p.estado) else {
                    continue;
                };
                let tem_alvo = self.pergunta_tem_alvo_disponivel(indice);
                match estado {
                    EstadoPergunta::Respondida => {
                        if tem_alvo {
                            if let Some(chip) = gp.chip_pagina.and_then(|rect| {
                                interagir_no_recorte(
                                    ui,
                                    rect,
                                    geo.central,
                                    Id::new(("fix_chip_pagina", indice)),
                                    Sense::click(),
                                )
                            }) {
                                if chip.clicked() {
                                    self.sincronizar_com_pergunta(indice);
                                    mudou = true;
                                }
                            }
                        }
                        if let Some(link) = gp.link_aprofundar.and_then(|rect| {
                            interagir_no_recorte(
                                ui,
                                rect,
                                geo.central,
                                Id::new(("fix_aprofundar", indice)),
                                Sense::click(),
                            )
                        }) {
                            if link.clicked() {
                                if tem_alvo {
                                    self.sincronizar_com_pergunta(indice);
                                }
                                let pagina_pdf = self.pdf.pagina_atual;
                                self.ultima_acao = Some(AcaoFixacao::AprofundarConceito {
                                    pergunta: indice,
                                    pagina_pdf,
                                });
                                mudou = true;
                            }
                        }
                    }
                    EstadoPergunta::Ativa => {
                        if tem_alvo {
                            if let Some(chip) = gp.chip_pagina.and_then(|rect| {
                                interagir_no_recorte(
                                    ui,
                                    rect,
                                    geo.central,
                                    Id::new(("fix_chip_pagina", indice)),
                                    Sense::click(),
                                )
                            }) {
                                if chip.clicked() {
                                    self.sincronizar_com_pergunta(indice);
                                    mudou = true;
                                }
                            }
                        }
                        if let Some(textarea) = gp.textarea.and_then(|rect| {
                            interagir_no_recorte(
                                ui,
                                rect,
                                geo.central,
                                Id::new(("fix_textarea", indice)),
                                Sense::click(),
                            )
                        }) {
                            if textarea.clicked() {
                                self.foco_resposta = Some(indice);
                                self.foco_busca_pdf = false;
                                self.foco_pagina_pdf = false;
                                self.pdf.pagina_editando = None;
                                mudou = true;
                            }
                        }
                        if let Some(botao) = gp.botao_revelar.and_then(|rect| {
                            interagir_no_recorte(
                                ui,
                                rect,
                                geo.central,
                                Id::new(("fix_revelar", indice)),
                                Sense::click(),
                            )
                        }) {
                            if botao.clicked() {
                                self.revelar_gabarito_de(indice);
                                mudou = true;
                            }
                        }
                        if let Some(botao) = gp.botao_verificar.and_then(|rect| {
                            interagir_no_recorte(
                                ui,
                                rect,
                                geo.central,
                                Id::new(("fix_verificar", indice)),
                                Sense::click(),
                            )
                        }) {
                            if botao.clicked() && self.verificar_resposta_de(indice) {
                                mudou = true;
                            }
                        }
                    }
                    EstadoPergunta::Pendente => {
                        let resp_row = interagir_no_recorte(
                            ui,
                            gp.rect,
                            geo.central,
                            Id::new(("fix_expandir", indice)),
                            Sense::click(),
                        );
                        let resp_chip = if tem_alvo {
                            gp.chip_pagina.and_then(|chip| {
                                interagir_no_recorte(
                                    ui,
                                    chip,
                                    geo.central,
                                    Id::new(("fix_chip_pagina", indice)),
                                    Sense::click(),
                                )
                            })
                        } else {
                            None
                        };
                        if resp_chip.as_ref().map_or(false, |resp| resp.clicked()) {
                            self.sincronizar_com_pergunta(indice);
                            mudou = true;
                        } else if resp_row.map_or(false, |resp| resp.clicked()) {
                            self.ativar_pergunta(indice);
                            mudou = true;
                        }
                    }
                }
            }
        }

        let resp_anterior = ui.interact(
            geo.botao_pagina_anterior,
            Id::new("fix_pdf_anterior"),
            Sense::click(),
        );
        if resp_anterior.clicked() {
            self.foco_pagina_pdf = false;
            self.pdf.pagina_editando = None;
            if let Some(pagina) = self.pagina_anterior_destino() {
                self.ir_para_pagina_pdf(pagina);
                mudou = true;
            }
        }
        let resp_proxima = ui.interact(
            geo.botao_proxima_pagina,
            Id::new("fix_pdf_proxima"),
            Sense::click(),
        );
        if resp_proxima.clicked() {
            self.foco_pagina_pdf = false;
            self.pdf.pagina_editando = None;
            if let Some(pagina) = self.proxima_pagina_destino() {
                self.ir_para_pagina_pdf(pagina);
                mudou = true;
            }
        }

        let mut resp_pagina = ui.interact(
            geo.rotulo_pagina,
            Id::new("fix_pdf_pagina"),
            Sense::click(),
        );
        if self.citacao_fora_da_faixa(self.pdf.pagina_atual) {
            resp_pagina = resp_pagina.on_hover_text(TOOLTIP_FORA_DA_FAIXA);
        }
        if resp_pagina.clicked() {
            self.pdf.pagina_editando = Some(String::new());
            self.foco_pagina_pdf = true;
            self.foco_resposta = None;
            self.foco_busca_pdf = false;
            mudou = true;
        }

        let resp_zoom_menos = ui.interact(
            geo.botao_zoom_menos,
            Id::new("fix_pdf_zoom_menos"),
            Sense::click(),
        );
        if resp_zoom_menos.clicked() {
            let pontos = self.largura_pagina_pontos();
            self.preferencias.zoom = self.preferencias.passo_zoom(
                geo.viewport_pdf.width(),
                pontos,
                false,
            );
            self.erro_pdf = None;
            mudou = true;
        }
        let resp_zoom_mais = ui.interact(
            geo.botao_zoom_mais,
            Id::new("fix_pdf_zoom_mais"),
            Sense::click(),
        );
        if resp_zoom_mais.clicked() {
            let pontos = self.largura_pagina_pontos();
            self.preferencias.zoom = self.preferencias.passo_zoom(
                geo.viewport_pdf.width(),
                pontos,
                true,
            );
            self.erro_pdf = None;
            mudou = true;
        }
        let resp_buscar = ui.interact(
            geo.botao_buscar_pdf,
            Id::new("fix_pdf_buscar"),
            Sense::click(),
        );
        if resp_buscar.clicked() {
            self.pdf.busca_aberta = !self.pdf.busca_aberta;
            self.foco_busca_pdf = self.pdf.busca_aberta;
            self.foco_resposta = None;
            self.foco_pagina_pdf = false;
            self.pdf.pagina_editando = None;
            if !self.pdf.busca_aberta {
                self.pdf.busca_resultados.clear();
            }
            mudou = true;
        }
        if let Some(campo) = geo.campo_busca_pdf {
            let resp_campo = ui.interact(campo, Id::new("fix_pdf_busca_campo"), Sense::click());
            if resp_campo.clicked() {
                self.foco_busca_pdf = true;
                self.foco_resposta = None;
                self.foco_pagina_pdf = false;
                self.pdf.pagina_editando = None;
                mudou = true;
            }
        }
        for (indice_resultado, rect) in geo.resultados_busca_pdf.iter().enumerate() {
            let resp = ui.interact(
                *rect,
                Id::new(("fix_pdf_busca_resultado", indice_resultado)),
                Sense::click(),
            );
            if resp.clicked() {
                if let Some(ocorrencia) = self.pdf.busca_resultados.get(indice_resultado).cloned() {
                    self.ir_para_pagina_pdf(ocorrencia.pagina_1based as u32);
                    self.pdf.busca_aberta = false;
                    self.foco_busca_pdf = false;
                    self.pdf.busca_resultados.clear();
                    mudou = true;
                }
            }
        }
        let resp_ajustar = ui.interact(
            geo.botao_ajustar_largura,
            Id::new("fix_pdf_ajustar"),
            Sense::click(),
        );
        if resp_ajustar.clicked() {
            self.preferencias.zoom = Zoom::Largura;
            self.erro_pdf = None;
            mudou = true;
        }
        let mut modo = self.preferencias.modo;
        if leitura::interagir_controle_modo(ui, geo.controle_modo, &mut modo, ROTULOS_MODO) {
            if modo != self.preferencias.modo {
                self.foco_busca_pdf = false;
            }
            self.preferencias.modo = modo;
            self.erro_pdf = None;
            mudou = true;
        }

        if let Some(link) = geo.link_voltar_leitura.and_then(|rect| {
            interagir_no_recorte(
                ui,
                rect,
                geo.central,
                Id::new("fix_voltar_leitura"),
                Sense::click(),
            )
        }) {
            if link.clicked() {
                self.ultima_acao = Some(AcaoFixacao::VoltarParaLeitura);
            }
        }

        let (eventos, clicou_primario, pos_clique) = if crate::ui::busca::entrada_bloqueada(ctx) {
            (Vec::new(), false, None)
        } else {
            ctx.input(|entrada| {
                let clicou = entrada.pointer.button_clicked(PointerButton::Primary);
                (
                    entrada.events.clone(),
                    clicou,
                    entrada.pointer.interact_pos(),
                )
            })
        };
        if clicou_primario {
            if let Some(pos) = pos_clique {
                let em_textarea = geo.perguntas.iter().any(|gp| {
                    gp.textarea
                        .map_or(false, |rect| rect.contains(pos) && geo.central.contains(pos))
                });
                if !em_textarea {
                    self.foco_resposta = None;
                }
            }
        }
        // Com o painel do PDF oculto, as teclas não mexem nele às escondidas.
        let pdf_visivel = self.preferencias.modo != ModoLeitura::Texto;
        for evento in eventos {
            if pdf_visivel && self.foco_pagina_pdf {
                match evento {
                    Event::Text(texto) => {
                        if let Some(valor) = &mut self.pdf.pagina_editando {
                            let digitos: String = texto
                                .chars()
                                .filter(|caractere| caractere.is_ascii_digit())
                                .collect();
                            if !digitos.is_empty() && valor.len() < 6 {
                                valor.push_str(&digitos);
                            }
                        }
                        mudou = true;
                    }
                    Event::Key {
                        key: Key::Backspace,
                        pressed: true,
                        ..
                    } => {
                        if let Some(valor) = &mut self.pdf.pagina_editando {
                            valor.pop();
                        }
                        mudou = true;
                    }
                    Event::Key {
                        key: Key::Enter,
                        pressed: true,
                        ..
                    } => {
                        self.confirmar_pagina_editada();
                        mudou = true;
                    }
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    } => {
                        self.foco_pagina_pdf = false;
                        self.pdf.pagina_editando = None;
                        mudou = true;
                    }
                    _ => {}
                }
                continue;
            }
            if pdf_visivel && self.foco_busca_pdf {
                match evento {
                    Event::Text(texto) => {
                        self.pdf.busca_texto.push_str(&texto);
                        self.atualizar_busca_pdf();
                        mudou = true;
                    }
                    Event::Key {
                        key: Key::Backspace,
                        pressed: true,
                        ..
                    } => {
                        self.pdf.busca_texto.pop();
                        self.atualizar_busca_pdf();
                        mudou = true;
                    }
                    Event::Key {
                        key: Key::Enter,
                        pressed: true,
                        ..
                    } => {
                        if let Some(primeiro) = self.pdf.busca_resultados.first().cloned() {
                            self.ir_para_pagina_pdf(primeiro.pagina_1based as u32);
                            self.pdf.busca_aberta = false;
                            self.foco_busca_pdf = false;
                            self.pdf.busca_resultados.clear();
                            mudou = true;
                        }
                    }
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    } => {
                        self.pdf.busca_aberta = false;
                        self.foco_busca_pdf = false;
                        self.pdf.busca_resultados.clear();
                        mudou = true;
                    }
                    _ => {}
                }
                continue;
            }
            match evento {
                Event::Text(texto) => {
                    if let Some(indice) = self.foco_resposta {
                        if let Some(pergunta) = self.perguntas.get_mut(indice) {
                            if pergunta.estado == EstadoPergunta::Ativa {
                                pergunta.resposta.push_str(&texto);
                                pergunta.erro_validacao = None;
                            }
                        }
                    }
                }
                Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    if let Some(indice) = self.foco_resposta {
                        if let Some(pergunta) = self.perguntas.get_mut(indice) {
                            if pergunta.estado == EstadoPergunta::Ativa {
                                pergunta.resposta.pop();
                            }
                        }
                    }
                }
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => {
                    if let Some(indice) = self.foco_resposta {
                        if let Some(pergunta) = self.perguntas.get_mut(indice) {
                            if pergunta.estado == EstadoPergunta::Ativa {
                                pergunta.resposta.push('\n');
                            }
                        }
                    }
                }
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    self.foco_resposta = None;
                }
                Event::Key {
                    key: Key::ArrowLeft,
                    pressed: true,
                    modifiers,
                    ..
                } if pdf_visivel
                    && self.foco_resposta.is_none()
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.shift
                    && !modifiers.mac_cmd
                    && !modifiers.command =>
                {
                    if let Some(pagina) = self.pagina_anterior_destino() {
                        self.ir_para_pagina_pdf(pagina);
                        mudou = true;
                    }
                }
                Event::Key {
                    key: Key::ArrowRight,
                    pressed: true,
                    modifiers,
                    ..
                } if pdf_visivel
                    && self.foco_resposta.is_none()
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.shift
                    && !modifiers.mac_cmd
                    && !modifiers.command =>
                {
                    if let Some(pagina) = self.proxima_pagina_destino() {
                        self.ir_para_pagina_pdf(pagina);
                        mudou = true;
                    }
                }
                _ => {}
            }
        }

        mudou
    }

    pub fn guardar_rascunhos(&mut self) {
        for pergunta in &self.perguntas {
            if pergunta.estado != EstadoPergunta::Respondida {
                estado::guardar_rascunho(
                    &mut self.estado_local,
                    &self.livro_slug,
                    &self.capitulo_id,
                    &pergunta.enunciado,
                    &pergunta.resposta,
                );
            }
        }
    }

    fn revelar_gabarito_de(&mut self, indice: usize) {
        let Some(pergunta) = self.perguntas.get_mut(indice) else {
            return;
        };
        // Sem pontos extraídos no relatório, não reutilizamos resposta do
        // usuário, feedback nem destaque do PDF: a tela mostra um aviso próprio.
        pergunta.gabarito_revelado = true;
        let enunciado = self.perguntas[indice].enunciado.clone();
        estado::revelar_gabarito(
            &mut self.estado_local,
            &self.livro_slug,
            &self.capitulo_id,
            &enunciado,
        );
    }

    fn verificar_resposta_de(&mut self, indice: usize) -> bool {
        let Some(pergunta) = self.perguntas.get(indice) else {
            return false;
        };
        let resposta = pergunta.resposta.trim().to_string();
        if resposta.is_empty() {
            if let Some(pergunta) = self.perguntas.get_mut(indice) {
                pergunta.erro_validacao =
                    Some("Escreva sua resposta antes de verificar".to_string());
            }
            return true;
        }
        let enunciado = pergunta.enunciado.clone();
        let pontos = pergunta.pontos_gabarito.clone();
        let resultado = estado::registrar_resposta(
            &mut self.estado_local,
            &self.livro_slug,
            &self.capitulo_id,
            &enunciado,
            &resposta,
        );
        match resultado {
            Ok(()) => {
                let feedback = avaliar_resposta(&resposta, &pontos);
                if let Some(pergunta) = self.perguntas.get_mut(indice) {
                    pergunta.estado = EstadoPergunta::Respondida;
                    pergunta.resposta = resposta.clone();
                    pergunta.resposta_verificada = Some(resposta);
                    pergunta.feedback = Some(feedback);
                    pergunta.erro_validacao = None;
                    pergunta.link_aprofundar =
                        Some("Aprofundar conceito →".to_string());
                    pergunta.acoes.clear();
                    pergunta.citacao_ativa = false;
                }
                self.foco_resposta = None;
                let proxima = self
                    .perguntas
                    .iter()
                    .enumerate()
                    .find(|(indice_pergunta, pergunta)| {
                        *indice_pergunta != indice
                            && pergunta.estado == EstadoPergunta::Pendente
                    })
                    .map(|(indice_pergunta, _)| indice_pergunta);
                if let Some(proxima) = proxima {
                    if let Some(pergunta) = self.perguntas.get_mut(proxima) {
                        pergunta.estado = EstadoPergunta::Ativa;
                        pergunta.acoes = vec![
                            "Revelar gabarito".to_string(),
                            "Verificar resposta".to_string(),
                        ];
                        pergunta.citacao_ativa = true;
                    }
                    self.indice_ativa = Some(proxima);
                } else {
                    self.indice_ativa = None;
                }
                true
            }
            Err(mensagem) => {
                if let Some(pergunta) = self.perguntas.get_mut(indice) {
                    pergunta.erro_validacao = Some(mensagem);
                }
                true
            }
        }
    }

    fn ativar_pergunta(&mut self, indice: usize) {
        if self
            .perguntas
            .get(indice)
            .map(|pergunta| pergunta.estado)
            != Some(EstadoPergunta::Pendente)
        {
            return;
        }
        if let Some(ativa) = self.indice_ativa {
            if ativa != indice {
                if let Some(pergunta) = self.perguntas.get_mut(ativa) {
                    if pergunta.estado == EstadoPergunta::Ativa {
                        pergunta.estado = EstadoPergunta::Pendente;
                        pergunta.acoes.clear();
                        pergunta.citacao_ativa = false;
                    }
                }
            }
        }
        if let Some(pergunta) = self.perguntas.get_mut(indice) {
            pergunta.estado = EstadoPergunta::Ativa;
            pergunta.acoes = vec![
                "Revelar gabarito".to_string(),
                "Verificar resposta".to_string(),
            ];
            pergunta.citacao_ativa = true;
            pergunta.erro_validacao = None;
        }
        self.indice_ativa = Some(indice);
        self.foco_resposta = Some(indice);
    }

    fn sincronizar_com_pergunta(&mut self, indice: usize) {
        let Some(pergunta) = self.perguntas.get(indice).cloned() else {
            return;
        };
        let Some(alvo) = pergunta.pagina_pdf_alvo else {
            return;
        };
        let total = self.pdf.total_paginas.max(1) as usize;
        if let Some(paginas) = &self.paginas {
            if !paginas.contem(alvo) {
                return;
            }
        }
        let pagina = clamp_pagina(alvo as usize, total) as u32;
        let impressa = if let Some(paginas) = &self.paginas {
            paginas.numero_impresso(pagina)
        } else if self.offset_pdf.is_some() {
            pagina_impressa_por_offset(pagina, self.offset_pdf)
        } else if pergunta.pagina_impressa > 0 {
            pergunta.pagina_impressa
        } else {
            pagina
        };
        if self.preferencias.modo == ModoLeitura::Texto {
            self.preferencias.modo = ModoLeitura::Hibrido;
        }
        self.pdf.pagina_atual = pagina;
        self.pdf.pagina_impressa = impressa;
        self.pdf.pagina_destaque_pdf = Some(pagina);
        self.pdf.mostrar_destaque = true;
        self.pdf.folha_rodape = format!("Folha PDF {pagina}");
        self.pdf.destaque_titulo = format!(
            "Referência da Pergunta {} [p. {}]",
            pergunta.numero, impressa
        );
        if self.origem_fixture && pergunta.numero == 2 {
            let fixture_pdf = &fixtures::fixacao().pdf;
            self.pdf.cabecalho_pagina = fixture_pdf.cabecalho_pagina.to_string();
            self.pdf.destaque_texto = fixture_pdf.destaque_texto.to_string();
            self.pdf.titulo_pagina = "Implicit vs. Explicit Characteristics".to_string();
            self.pdf.paragrafos = vec![
                "Architectural characteristics seldom appear in a single requirements document. Some are stated directly in specifications, while others remain unspoken expectations assumed by stakeholders and engineering teams alike.".to_string(),
            ];
            self.pdf.paragrafos_secundarios = vec![
                "When defining a new service, architects must surface implicit expectations early so they receive concrete instrumentation, capacity planning, and governance alongside explicit goals.".to_string(),
            ];
        } else {
            // Nunca usar pontos de gabarito, feedback ou resposta do usuário
            // como destaque da folha: apenas a referência da pergunta.
            let paragrafo_principal = if self.origem_fixture {
                pergunta.enunciado.clone()
            } else {
                self.pdf
                    .paragrafos
                    .first()
                    .cloned()
                    .unwrap_or_else(|| pergunta.enunciado.clone())
            };
            self.pdf.destaque_texto = pergunta.enunciado.clone();
            self.pdf.titulo_pagina = format!("Referência da Pergunta {}", pergunta.numero);
            self.pdf.paragrafos = vec![paragrafo_principal];
            self.pdf.paragrafos_secundarios = Vec::new();
        }
        for item in &mut self.perguntas {
            item.citacao_sincronizada = false;
        }
        if let Some(item) = self.perguntas.get_mut(indice) {
            item.citacao_sincronizada = true;
        }
        self.ultima_acao = Some(AcaoFixacao::SincronizarPdf {
            pergunta: indice,
            pagina_impressa: impressa,
            pagina_pdf: pagina,
        });
        self.scroll_pdf = 0.0;
        self.scroll_pdf_x = 0.0;
        self.chave_textura = None;
    }

    fn ir_para_pagina_pdf(&mut self, pagina: u32) {
        let total = self.pdf.total_paginas.max(1) as usize;
        let mut nova = clamp_pagina(pagina as usize, total) as u32;
        if let Some(paginas) = &self.paginas {
            nova = paginas.normalizar(nova, total);
        }
        self.pdf.pagina_atual = nova;
        self.pdf.pagina_impressa = if let Some(paginas) = &self.paginas {
            paginas.numero_impresso(nova)
        } else if self.offset_pdf.is_some() {
            pagina_impressa_por_offset(nova, self.offset_pdf)
        } else {
            nova
        };
        self.pdf.folha_rodape = format!("Folha PDF {nova}");
        self.pdf.mostrar_destaque = self.pdf.pagina_destaque_pdf == Some(nova);
        self.scroll_pdf = 0.0;
        self.scroll_pdf_x = 0.0;
        self.chave_textura = None;
        self.destaques_pdf.clear();
    }

    fn layout_editorial(
        &self,
        ctx: &Context,
        painter: &Painter,
        largura_conteudo: f32,
    ) -> LayoutEditorial {
        let page_top = 0.0;
        let pad_x = 40.0;
        let pad_y_top = 44.0;
        let pad_y_bottom = 44.0;
        let mut y = page_top + pad_y_top;
        let header_linha_y = y + 8.0;
        let header_borda_y = y + 16.0 + 8.0;
        y = header_borda_y + 1.0 + 20.0;

        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0);
        let titulo_linhas = quebrar_texto(
            painter,
            &self.pdf.titulo_pagina,
            &fonte_titulo,
            largura_conteudo,
            4,
            false,
        );
        let titulo_y = y;
        y += titulo_linhas.len().max(1) as f32 * 28.0 + 16.0;

        let fonte_corpo = tema::fonte_ui(14.0);
        let para1_texto = self
            .pdf
            .paragrafos
            .first()
            .map(String::as_str)
            .unwrap_or("");
        let para1_linhas = quebrar_texto(
            painter,
            para1_texto,
            &fonte_corpo,
            largura_conteudo,
            12,
            false,
        );
        let para1_y = y;
        y += para1_linhas.len().max(1) as f32 * LINHA_CORPO_PDF + 16.0;

        let ref_label_y = y + 8.0;
        let ref_y = y + 16.0 + 6.0;
        let ref_linhas = if self.pdf.mostrar_destaque {
            quebrar_texto(
                painter,
                &self.pdf.destaque_texto,
                &fonte_corpo,
                largura_conteudo,
                14,
                false,
            )
        } else {
            Vec::new()
        };
        y = ref_y + ref_linhas.len().max(1) as f32 * LINHA_CORPO_PDF + 16.0;

        let para3_texto = self
            .pdf
            .paragrafos_secundarios
            .first()
            .map(String::as_str)
            .unwrap_or("");
        let para3_linhas = quebrar_texto(
            painter,
            para3_texto,
            &fonte_corpo,
            largura_conteudo,
            12,
            false,
        );
        let para3_y = y;
        y += para3_linhas.len().max(1) as f32 * LINHA_CORPO_PDF;

        let footer_borda_y = y + 20.0 + 16.0;
        let footer_linha_y = footer_borda_y + 1.0 + 24.0 + 8.0;
        let altura = footer_borda_y + 1.0 + 24.0 + 16.0 + pad_y_bottom;
        let _ = pad_x;
        LayoutEditorial {
            altura,
            header_linha_y,
            header_borda_y,
            titulo_y,
            titulo_linhas,
            para1_y,
            para1_linhas,
            ref_label_y,
            ref_y,
            ref_linhas,
            para3_y,
            para3_linhas,
            footer_borda_y,
            footer_linha_y,
        }
    }

    fn desenhar_principal(&mut self, ui: &mut Ui, ctx: &Context, geo: &GeometriaFixacao) {
        let painter = ui.painter().clone();
        let hover = ctx.pointer_hover_pos();

        painter.rect_filled(geo.central, 0.0, FUNDO_PRINCIPAL);
        painter.rect_filled(geo.painel_pdf, 0.0, FUNDO_VIEWPORT_PDF);

        if self.preferencias.modo != ModoLeitura::Pdf {
            let painter_central = painter.with_clip_rect(geo.central);
            if self.perguntas.is_empty() {
                self.desenhar_estado_vazio(&painter_central, geo, &hover);
            } else {
                for (indice, gp) in geo.perguntas.iter().enumerate() {
                    if let Some(pergunta) = self.perguntas.get(indice) {
                        self.desenhar_pergunta(
                            &painter_central, ctx, gp, pergunta, &hover,
                        );
                    }
                    if indice + 1 < geo.perguntas.len() {
                        let y = gp.rect.bottom();
                        painter_central.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(geo.cabecalho.left(), y),
                                Pos2::new(geo.cabecalho.right(), y + 1.0),
                            ),
                            0.0,
                            DIVISORIA,
                        );
                    }
                }
            }

            self.desenhar_cabecalho_principal(&painter_central, ctx, geo);
            if geo.scroll_perguntas_max > 0.0 {
                desenhar_barra_rolagem_vertical(
                    &painter,
                    geo.central,
                    self.scroll_perguntas,
                    geo.scroll_perguntas_max,
                );
            }

            if self.preferencias.modo == ModoLeitura::Hibrido {
                let borda_central = Rect::from_min_max(
                    Pos2::new(geo.central.right() - 1.0, geo.central.top()),
                    Pos2::new(geo.central.right(), geo.central.bottom()),
                );
                painter.rect_filled(borda_central, 0.0, DIVISORIA);
            }
        }

        if self.preferencias.modo != ModoLeitura::Texto {
            self.desenhar_painel_pdf(ui, ctx, &painter, geo, &hover);
        }
        // Por último, para ficar por cima dos painéis.
        leitura::pintar_controle_modo(
            ui,
            geo.controle_modo,
            self.preferencias.modo,
            ROTULOS_MODO,
            geo.controle_modo.width() < leitura::LARGURA_CONTROLE_MODO - 0.5,
        );
    }

    fn desenhar_estado_vazio(
        &self,
        painter: &Painter,
        geo: &GeometriaFixacao,
        hover: &Option<Pos2>,
    ) {
        let x = geo.cabecalho.left();
        let y = geo.lista.top() + 8.0;
        painter.text(
            Pos2::new(x, y + 8.0),
            Align2::LEFT_CENTER,
            "Este capítulo ainda não tem perguntas de fixação",
            tema::fonte_ui(15.0),
            TEXTO_PRIMARIO,
        );
        painter.text(
            Pos2::new(x, y + 32.0),
            Align2::LEFT_CENTER,
            "As perguntas aparecem na seção de fixação do relatório do capítulo.",
            tema::fonte_ui(13.0),
            TEXTO_SECUNDARIO,
        );
        if let Some(link) = geo.link_voltar_leitura {
            let hovered = hover.map_or(false, |pos| link.contains(pos));
            painter.text(
                Pos2::new(link.left(), link.center().y),
                Align2::LEFT_CENTER,
                "Voltar à Leitura",
                tema::fonte_ui(13.0),
                if hovered {
                    ACENTO_HOVER
                } else {
                    ACENTO_PRIMARIO
                },
            );
        }
    }

    fn desenhar_cabecalho_principal(
        &self,
        painter: &Painter,
        ctx: &Context,
        geo: &GeometriaFixacao,
    ) {
        let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0);
        let progresso = self.progresso_label();
        let fonte_progresso = tema::fonte_ui(13.0);
        let largura_progresso = largura_texto(painter, &progresso, fonte_progresso.clone());
        let largura_titulo_max =
            (geo.cabecalho.width() - largura_progresso - 16.0).max(0.0);
        let linhas = quebrar_texto(
            painter,
            &self.titulo,
            &fonte_titulo,
            largura_titulo_max,
            4,
            false,
        );
        for (linha_idx, linha) in linhas.iter().enumerate() {
            desenhar_texto_editorial(
                painter,
                Pos2::new(
                    geo.cabecalho.left(),
                    geo.cabecalho.top() + linha_idx as f32 * 28.0 + 14.0,
                ),
                Align2::LEFT_CENTER,
                linha,
                fonte_titulo.clone(),
                TEXTO_PRIMARIO,
            );
        }
        painter.text(
            Pos2::new(
                geo.cabecalho.right(),
                geo.cabecalho.top() + 14.0,
            ),
            Align2::RIGHT_CENTER,
            progresso,
            fonte_progresso,
            TEXTO_SECUNDARIO,
        );
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(geo.cabecalho.left(), geo.cabecalho.bottom()),
                Pos2::new(geo.cabecalho.right(), geo.cabecalho.bottom() + 1.0),
            ),
            0.0,
            DIVISORIA,
        );
    }

    fn desenhar_pergunta(
        &self,
        painter: &Painter,
        ctx: &Context,
        gp: &GeometriaPergunta,
        pergunta: &PerguntaTela,
        hover: &Option<Pos2>,
    ) {
        match pergunta.estado {
            EstadoPergunta::Respondida => {
                let fonte_titulo = tema::fonte_editorial_para(ctx, 18.0);
                let linhas_titulo = quebrar_texto(
                    painter,
                    &pergunta.enunciado,
                    &fonte_titulo,
                    gp.titulo.width(),
                    usize::MAX,
                    false,
                );
                for (linha_idx, linha) in linhas_titulo.iter().enumerate() {
                    desenhar_texto_editorial(
                        painter,
                        Pos2::new(
                            gp.titulo.left(),
                            gp.titulo.top()
                                + linha_idx as f32 * LINHA_TITULO_PERGUNTA
                                + LINHA_TITULO_PERGUNTA / 2.0,
                        ),
                        Align2::LEFT_CENTER,
                        linha,
                        fonte_titulo.clone(),
                        TEXTO_PRIMARIO,
                    );
                }
                painter.text(
                    Pos2::new(
                        gp.rect.right(),
                        gp.status.map(|rect| rect.center().y).unwrap_or(gp.titulo.top() + 8.0),
                    ),
                    Align2::RIGHT_CENTER,
                    "Respondida",
                    tema::fonte_ui(12.0),
                    TEXTO_DISCRETO,
                );
                if let Some(box_rect) = gp.resposta_box {
                    painter.rect_filled(box_rect, RAIO_BOTAO, FUNDO_CHROME);
                    painter.text(
                        Pos2::new(box_rect.left() + 16.0, box_rect.top() + 8.0 + 8.0),
                        Align2::LEFT_CENTER,
                        "Sua resposta",
                        tema::fonte_ui(12.0),
                        TEXTO_SECUNDARIO,
                    );
                    let fonte_resposta = tema::fonte_ui(13.0);
                    let linhas_resposta = quebrar_texto(
                        painter,
                        &pergunta.resposta,
                        &fonte_resposta,
                        box_rect.width() - 32.0,
                        usize::MAX,
                        false,
                    );
                    let texto_topo = box_rect.top() + 8.0 + 16.0 + 4.0;
                    for (linha_idx, linha) in linhas_resposta.iter().enumerate() {
                        painter.text(
                            Pos2::new(
                                box_rect.left() + 16.0,
                                texto_topo
                                    + linha_idx as f32 * LINHA_TEXTO_BLOCO
                                    + LINHA_TEXTO_BLOCO / 2.0,
                            ),
                            Align2::LEFT_CENTER,
                            linha,
                            fonte_resposta.clone(),
                            TEXTO_PRIMARIO,
                        );
                    }
                }
                if let Some(feedback_rect) = gp.feedback {
                    if let Some(feedback) = pergunta.feedback.as_deref() {
                        let fonte = tema::fonte_ui(13.0);
                        let linhas = quebrar_texto(
                            painter,
                            feedback,
                            &fonte,
                            feedback_rect.width(),
                            usize::MAX,
                            false,
                        );
                        for (linha_idx, linha) in linhas.iter().enumerate() {
                            painter.text(
                                Pos2::new(
                                    feedback_rect.left(),
                                    feedback_rect.top()
                                        + linha_idx as f32 * LINHA_TEXTO_BLOCO
                                        + LINHA_TEXTO_BLOCO / 2.0,
                                ),
                                Align2::LEFT_CENTER,
                                linha,
                                fonte.clone(),
                                TEXTO_PRIMARIO,
                            );
                        }
                    }
                }
                if let Some(chip) = gp.chip_pagina {
                    let hovered = hover.map_or(false, |pos| chip.contains(pos));
                    painter.rect_filled(chip, 4.0, ACENTO_FUNDO_SUAVE);
                    painter.text(
                        chip.center(),
                        Align2::CENTER_CENTER,
                        &pergunta.rotulo_pagina,
                        tema::fonte_mono(12.0),
                        if hovered {
                            ACENTO_HOVER
                        } else {
                            ACENTO_TEXTO_ATIVO
                        },
                    );
                }
                if let Some(link) = gp.link_aprofundar {
                    if let Some(rotulo) = pergunta.link_aprofundar.as_deref() {
                        let hovered = hover.map_or(false, |pos| link.contains(pos));
                        painter.text(
                            Pos2::new(link.right(), link.center().y),
                            Align2::RIGHT_CENTER,
                            rotulo,
                            tema::fonte_ui(12.0),
                            if hovered {
                                TEXTO_PRIMARIO
                            } else {
                                TEXTO_SECUNDARIO
                            },
                        );
                    }
                }
            }
            EstadoPergunta::Ativa => {
                let fonte_titulo = tema::fonte_editorial_para(ctx, 18.0);
                let linhas_titulo = quebrar_texto(
                    painter,
                    &pergunta.enunciado,
                    &fonte_titulo,
                    gp.titulo.width(),
                    usize::MAX,
                    false,
                );
                for (linha_idx, linha) in linhas_titulo.iter().enumerate() {
                    desenhar_texto_editorial(
                        painter,
                        Pos2::new(
                            gp.titulo.left(),
                            gp.titulo.top()
                                + linha_idx as f32 * LINHA_TITULO_PERGUNTA
                                + LINHA_TITULO_PERGUNTA / 2.0,
                        ),
                        Align2::LEFT_CENTER,
                        linha,
                        fonte_titulo.clone(),
                        TEXTO_PRIMARIO,
                    );
                }
                if let Some(chip) = gp.chip_pagina {
                    let rotulo = if pergunta.citacao_sincronizada
                        || pergunta.citacao_ativa
                    {
                        format!("{} ⇄", pergunta.rotulo_pagina)
                    } else {
                        pergunta.rotulo_pagina.clone()
                    };
                    let habilitado = pergunta.pagina_pdf_alvo.is_some();
                    let hovered = habilitado && hover.map_or(false, |pos| chip.contains(pos));
                    painter.rect_filled(
                        chip,
                        4.0,
                        if habilitado {
                            if hovered { ACENTO_HOVER } else { ACENTO_PRIMARIO }
                        } else {
                            FUNDO_VIEWPORT_PDF
                        },
                    );
                    painter.text(
                        chip.center(),
                        Align2::CENTER_CENTER,
                        rotulo,
                        tema::fonte_mono(12.0),
                        if habilitado {
                            FUNDO_FOLHA
                        } else {
                            TEXTO_SECUNDARIO
                        },
                    );
                }
                if let Some(textarea) = gp.textarea {
                    let rotulo_y = textarea.top() - 12.0;
                    painter.text(
                        Pos2::new(textarea.left(), rotulo_y),
                        Align2::LEFT_CENTER,
                        "Sua resposta",
                        tema::fonte_ui(12.0),
                        TEXTO_PRIMARIO,
                    );
                    let focado = self.foco_resposta == Some(gp.indice);
                    painter.rect_filled(textarea, RAIO_BOTAO, FUNDO_FOLHA);
                    painter.rect_stroke(
                        textarea,
                        RAIO_BOTAO,
                        Stroke::new(
                            if focado { 1.5_f32 } else { 1.0_f32 },
                            if focado {
                                ACENTO_PRIMARIO
                            } else {
                                DIVISORIA
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    let fonte = tema::fonte_ui(14.0);
                    let texto = if pergunta.resposta.is_empty() {
                        if pergunta.placeholder.is_empty() {
                            "Escreva sua resposta..."
                        } else {
                            pergunta.placeholder.as_str()
                        }
                    } else {
                        pergunta.resposta.as_str()
                    };
                    let cor_texto = if pergunta.resposta.is_empty() {
                        TEXTO_SECUNDARIO
                    } else {
                        TEXTO_PRIMARIO
                    };
                    let clip = painter.clip_rect().intersect(textarea.shrink(1.0));
                    let painter_texto = painter.with_clip_rect(clip);
                    let linhas = quebrar_texto(
                        &painter_texto,
                        texto,
                        &fonte,
                        textarea.width() - 32.0,
                        4,
                        false,
                    );
                    let mut ultima_largura = 0.0;
                    for (linha_idx, linha) in linhas.iter().enumerate() {
                        let y = textarea.top()
                            + 8.0
                            + linha_idx as f32 * LINHA_TEXTOAREA
                            + LINHA_TEXTOAREA / 2.0;
                        painter_texto.text(
                            Pos2::new(textarea.left() + 16.0, y),
                            Align2::LEFT_CENTER,
                            linha,
                            fonte.clone(),
                            cor_texto,
                        );
                        ultima_largura =
                            largura_texto(&painter_texto, linha, fonte.clone());
                    }
                    if focado && !pergunta.resposta.is_empty() {
                        let linhas_visiveis = linhas.len().max(1);
                        let y_cursor = textarea.top()
                            + 8.0
                            + (linhas_visiveis - 1) as f32 * LINHA_TEXTOAREA
                            + 5.0;
                        let x_cursor = textarea.left() + 16.0 + ultima_largura;
                        painter_texto.line_segment(
                            [
                                Pos2::new(x_cursor, y_cursor),
                                Pos2::new(x_cursor, y_cursor + 16.0),
                            ],
                            Stroke::new(1.0_f32, ACENTO_PRIMARIO),
                        );
                    }
                }
                if let Some(erro_rect) = gp.erro_validacao {
                    if let Some(erro) = pergunta.erro_validacao.as_deref() {
                        painter.text(
                            Pos2::new(erro_rect.left(), erro_rect.center().y),
                            Align2::LEFT_CENTER,
                            erro,
                            tema::fonte_ui(12.0),
                            ACENTO_TEXTO_ATIVO,
                        );
                    }
                }
                if let Some(gabarito_rect) = gp.gabarito_box {
                    painter.rect_filled(gabarito_rect, RAIO_BOTAO, FUNDO_CHROME);
                    painter.text(
                        Pos2::new(
                            gabarito_rect.left() + 16.0,
                            gabarito_rect.top() + 8.0 + 8.0,
                        ),
                        Align2::LEFT_CENTER,
                        "Gabarito",
                        tema::fonte_ui(12.0),
                        TEXTO_SECUNDARIO,
                    );
                    let texto_gabarito = texto_gabarito_exibido(pergunta);
                    let fonte = tema::fonte_ui(13.0);
                    let linhas = quebrar_texto(
                        painter,
                        &texto_gabarito,
                        &fonte,
                        gabarito_rect.width() - 32.0,
                        usize::MAX,
                        false,
                    );
                    let texto_topo = gabarito_rect.top() + 8.0 + 16.0 + 4.0;
                    for (linha_idx, linha) in linhas.iter().enumerate() {
                        painter.text(
                            Pos2::new(
                                gabarito_rect.left() + 16.0,
                                texto_topo
                                    + linha_idx as f32 * LINHA_TEXTO_BLOCO
                                    + LINHA_TEXTO_BLOCO / 2.0,
                            ),
                            Align2::LEFT_CENTER,
                            linha,
                            fonte.clone(),
                            TEXTO_PRIMARIO,
                        );
                    }
                }
                if let Some(botao) = gp.botao_revelar {
                    desenhar_botao_secundario(
                        painter,
                        botao,
                        "Revelar gabarito",
                        hover,
                    );
                }
                if let Some(botao) = gp.botao_verificar {
                    desenhar_botao_primario(painter, botao, "Verificar resposta", hover);
                }
            }
            EstadoPergunta::Pendente => {
                let fonte = tema::fonte_ui(14.0);
                let linhas = quebrar_texto_pretty(
                    painter,
                    &pergunta.enunciado,
                    &fonte,
                    gp.titulo.width(),
                    usize::MAX,
                    false,
                );
                for (linha_idx, linha) in linhas.iter().enumerate() {
                    painter.text(
                        Pos2::new(
                            gp.titulo.left(),
                            gp.titulo.top()
                                + linha_idx as f32 * 22.0
                                + 11.0,
                        ),
                        Align2::LEFT_CENTER,
                        linha,
                        fonte.clone(),
                        TEXTO_PRIMARIO,
                    );
                }
                if let Some(chip) = gp.chip_pagina {
                    painter.rect_filled(chip, 4.0, ACENTO_FUNDO_SUAVE);
                    painter.text(
                        chip.center(),
                        Align2::CENTER_CENTER,
                        &pergunta.rotulo_pagina,
                        tema::fonte_mono(12.0),
                        ACENTO_TEXTO_ATIVO,
                    );
                }
                if let Some(seta) = gp.seta_expandir {
                    desenhar_chevron_baixo(painter, seta, TEXTO_SECUNDARIO);
                }
            }
        }
    }

    fn desenhar_painel_pdf(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        painter: &Painter,
        geo: &GeometriaFixacao,
        hover: &Option<Pos2>,
    ) {
        painter.rect_filled(geo.barra_pdf, 0.0, FUNDO_CHROME);
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(geo.barra_pdf.left(), geo.barra_pdf.bottom() - 1.0),
                geo.barra_pdf.max,
            ),
            0.0,
            DIVISORIA,
        );
        let _ = ui;

        desenhar_botao_icone_pdf_com_estado(
            painter,
            geo.botao_pagina_anterior,
            hover,
            IconePdf::Anterior,
            self.pagina_anterior_destino().is_some(),
        );
        desenhar_botao_icone_pdf_com_estado(
            painter,
            geo.botao_proxima_pagina,
            hover,
            IconePdf::Proxima,
            self.proxima_pagina_destino().is_some(),
        );
        if let Some(editado) = self.pdf.pagina_editando.as_deref() {
            painter.rect_filled(geo.rotulo_pagina, 4.0, FUNDO_FOLHA);
            painter.rect_stroke(
                geo.rotulo_pagina,
                4.0,
                Stroke::new(1.5_f32, ACENTO_PRIMARIO),
                StrokeKind::Inside,
            );
            let pagina_visivel = if let Some(paginas) = &self.paginas {
                paginas.numero_impresso(self.pdf.pagina_atual)
            } else {
                self.pdf.pagina_atual
            };
            let total_visivel = if let Some(paginas) = &self.paginas {
                match paginas.faixa() {
                    Some((_, fim)) if !paginas.ilimitada() => paginas.numero_impresso(fim),
                    _ => self.pdf.total_paginas,
                }
            } else {
                self.pdf.total_paginas
            };
            let visivel = if editado.is_empty() {
                pagina_visivel.to_string()
            } else {
                editado.to_string()
            };
            let label = format!("{visivel} / {total_visivel}");
            let texto = quebrar_texto(
                painter,
                &label,
                &tema::fonte_mono(12.0),
                geo.rotulo_pagina.width() - 6.0,
                1,
                true,
            )
            .into_iter()
            .next()
            .unwrap_or(label);
            painter.text(
                geo.rotulo_pagina.center(),
                Align2::CENTER_CENTER,
                texto,
                tema::fonte_mono(12.0),
                if editado.is_empty() {
                    TEXTO_SECUNDARIO
                } else {
                    TEXTO_PRIMARIO
                },
            );
        } else {
            let pagina_label = self.rotulo_contador_pagina();
            painter.text(
                geo.rotulo_pagina.center(),
                Align2::CENTER_CENTER,
                pagina_label,
                tema::fonte_mono(12.0),
                TEXTO_PRIMARIO,
            );
        }
        desenhar_botao_icone_pdf(
            painter,
            geo.botao_zoom_menos,
            hover,
            IconePdf::Menos,
        );
        let zoom_exibido = self.preferencias.percentual_exibido(
            geo.viewport_pdf.width(),
            self.largura_pagina_pontos(),
        );
        if geo.rotulo_zoom.width() > 0.0 {
            painter.text(
                geo.rotulo_zoom.center(),
                Align2::CENTER_CENTER,
                format!("{zoom_exibido}%"),
                tema::fonte_mono(12.0),
                TEXTO_SECUNDARIO,
            );
        }
        desenhar_botao_icone_pdf(
            painter,
            geo.botao_zoom_mais,
            hover,
            IconePdf::Mais,
        );
        desenhar_botao_icone_pdf(
            painter,
            geo.botao_buscar_pdf,
            hover,
            IconePdf::Buscar,
        );
        let ajuste_ativo = matches!(self.preferencias.zoom, Zoom::Largura);
        if ajuste_ativo {
            painter.rect_filled(geo.botao_ajustar_largura, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        }
        desenhar_botao_icone_pdf(
            painter,
            geo.botao_ajustar_largura,
            hover,
            IconePdf::Ajustar,
        );

        let clip_viewport = painter.clip_rect().intersect(geo.viewport_pdf);
        let painter_viewport = painter.with_clip_rect(clip_viewport);

        let folha = geo.folha_pdf;
        for (expansao, deslocamento, alpha) in
            [(2.0_f32, 3.0_f32, 5_u8), (1.0, 1.0, 8)]
        {
            painter_viewport.rect_filled(
                folha.translate(Vec2::new(0.0, deslocamento)).expand(expansao),
                0.0,
                Color32::from_rgba_unmultiplied(28, 25, 23, alpha),
            );
        }
        painter_viewport.rect_filled(folha, 0.0, FUNDO_FOLHA);

        if self.motor_pdf.is_some() {
            self.desenhar_pagina_motor(
                ctx,
                &painter_viewport,
                folha,
                geo.viewport_pdf.width(),
            );
        } else {
            let layout = self.layout_editorial(ctx, &painter_viewport, folha.width() - 80.0);
            let sem_destaque = self.pdf.destaque_texto.trim().is_empty()
                || layout.ref_linhas.is_empty();
            desenhar_pagina_editorial(
                ctx,
                &painter_viewport,
                folha,
                &self.pdf,
                &layout,
            );
            if self.pdf.mostrar_destaque
                && self.pdf.pagina_destaque_pdf == Some(self.pdf.pagina_atual)
                && sem_destaque
            {
                desenhar_marcador_sincronizacao(&painter_viewport, folha, &self.pdf);
            }
        }

        if geo.scroll_pdf_max > 0.0 {
            desenhar_barra_rolagem_vertical(
                painter,
                geo.viewport_pdf,
                self.scroll_pdf,
                geo.scroll_pdf_max,
            );
        }
        if geo.scroll_pdf_x_max > 0.0 {
            desenhar_barra_rolagem_horizontal(
                painter,
                geo.viewport_pdf,
                self.scroll_pdf_x,
                geo.scroll_pdf_x_max,
            );
        }

        if let Some(campo) = geo.campo_busca_pdf {
            desenhar_campo_busca_pdf(
                painter,
                campo,
                geo,
                &self.pdf,
                self.foco_busca_pdf,
                hover,
            );
        }
    }

    fn desenhar_pagina_motor(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        folha: Rect,
        largura_painel: f32,
    ) {
        let Some(motor) = self.motor_pdf.clone() else {
            return;
        };
        let ppp = ctx.pixels_per_point();
        let largura_px = (folha.width() * ppp).round().max(1.0) as u32;
        let altura_px = (folha.height() * ppp).round().max(1.0) as u32;
        let chave = (
            self.pdf.pagina_atual,
            largura_px,
            altura_px,
            self.pdf.mostrar_destaque,
        );
        if self.chave_textura != Some(chave) {
            let mesma_pagina = self
                .chave_textura
                .map(|anterior| {
                    anterior.0 == chave.0 && anterior.3 == chave.3 && self.chave_textura.is_some()
                })
                .unwrap_or(false);
            if mesma_pagina {
                let agora = ctx.input(|entrada| entrada.time);
                match self.pendente_resize {
                    Some((pendente, inicio)) if pendente == chave => {
                        if agora - inicio < leitura::ATRASO_RENDER_MS as f64 / 1000.0 {
                            self.pintar_pdf_renderizado(painter, folha);
                            ctx.request_repaint_after(Duration::from_millis(
                                leitura::ATRASO_RENDER_MS,
                            ));
                            return;
                        }
                    }
                    _ => {
                        self.pendente_resize = Some((chave, agora));
                        self.pintar_pdf_renderizado(painter, folha);
                        ctx.request_repaint_after(Duration::from_millis(
                            leitura::ATRASO_RENDER_MS,
                        ));
                        return;
                    }
                }
            }
            self.pendente_resize = None;
            let pontos = self.largura_pagina_pontos();
            let escala = clamp_escala(self.preferencias.escala_render(
                largura_painel,
                pontos,
                ppp,
            ));
            let termo = if self.pdf.mostrar_destaque && !self.pdf.destaque_texto.is_empty() {
                Some(self.pdf.destaque_texto.as_str())
            } else {
                None
            };
            match motor.renderizar_pagina(self.pdf.pagina_atual as usize, escala, termo) {
                Ok(pagina) => {
                    let usar_fallback = pagina.modo_fallback || motor.modo_fallback();
                    self.modo_fallback_pdf = usar_fallback;
                    self.texto_pagina_pdf = pagina.texto_pagina.clone();
                    self.dimensoes_textura = Some((pagina.largura, pagina.altura));
                    self.destaques_pdf = pagina.destaques.clone();
                    if usar_fallback {
                        self.textura_pdf = None;
                    } else {
                        let textura = leitura::carregar_textura_imagem(
                            ctx,
                            format!(
                                "fixacao_pdf_{}_{}_{}",
                                self.pdf.pagina_atual, largura_px, altura_px
                            ),
                            pagina.largura,
                            pagina.altura,
                            &pagina.rgba,
                        );
                        self.textura_pdf = Some(textura);
                    }
                    self.erro_pdf = None;
                }
                Err(erro) => {
                    self.erro_pdf = Some(erro);
                    self.textura_pdf = None;
                    self.modo_fallback_pdf = false;
                    self.texto_pagina_pdf = None;
                    self.destaques_pdf.clear();
                }
            }
            self.chave_textura = Some(chave);
        }
        self.pintar_pdf_renderizado(painter, folha);
    }

    fn pintar_pdf_renderizado(&self, painter: &Painter, folha: Rect) {
        let sincronizada_sem_coordenadas = self.pdf.mostrar_destaque
            && self.pdf.pagina_destaque_pdf == Some(self.pdf.pagina_atual)
            && self.destaques_pdf.is_empty();
        if self.modo_fallback_pdf {
            let escala_texto = self.preferencias.escala_texto(
                folha.width(),
                self.largura_pagina_pontos(),
            );
            desenhar_pagina_fallback(
                painter,
                folha,
                &self.pdf,
                self.texto_pagina_pdf.as_deref(),
                &self.destaques_pdf,
                escala_texto,
            );
            if sincronizada_sem_coordenadas {
                desenhar_marcador_sincronizacao(painter, folha, &self.pdf);
            }
            return;
        }
        if let Some(textura) = &self.textura_pdf {
            painter.image(
                textura.id(),
                folha,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            if self.pdf.mostrar_destaque {
                for destaque in &self.destaques_pdf {
                    desenhar_destaque_pdf(painter, folha, destaque);
                }
            }
            if sincronizada_sem_coordenadas {
                desenhar_marcador_sincronizacao(painter, folha, &self.pdf);
            }
        } else if let Some(erro) = &self.erro_pdf {
            painter.text(
                folha.center(),
                Align2::CENTER_CENTER,
                erro.as_str(),
                tema::fonte_ui(13.0),
                TEXTO_SECUNDARIO,
            );
        }
    }
}

fn transladar_opcional(rect: Option<Rect>, delta: Vec2) -> Option<Rect> {
    rect.map(|r| r.translate(delta))
}

fn transladar_geometria_pergunta(gp: &mut GeometriaPergunta, delta: Vec2) {
    gp.rect = gp.rect.translate(delta);
    gp.titulo = gp.titulo.translate(delta);
    gp.status = transladar_opcional(gp.status, delta);
    gp.resposta_box = transladar_opcional(gp.resposta_box, delta);
    gp.feedback = transladar_opcional(gp.feedback, delta);
    gp.chip_pagina = transladar_opcional(gp.chip_pagina, delta);
    gp.link_aprofundar = transladar_opcional(gp.link_aprofundar, delta);
    gp.textarea = transladar_opcional(gp.textarea, delta);
    gp.botao_revelar = transladar_opcional(gp.botao_revelar, delta);
    gp.botao_verificar = transladar_opcional(gp.botao_verificar, delta);
    gp.erro_validacao = transladar_opcional(gp.erro_validacao, delta);
    gp.gabarito_box = transladar_opcional(gp.gabarito_box, delta);
    gp.seta_expandir = transladar_opcional(gp.seta_expandir, delta);
}

fn interagir_no_recorte(
    ui: &mut Ui,
    rect: Rect,
    clip: Rect,
    id: Id,
    sense: Sense,
) -> Option<egui::Response> {
    let visivel = rect.intersect(clip);
    if visivel.width() <= 0.5 || visivel.height() <= 0.5 {
        return None;
    }
    Some(ui.interact(visivel, id, sense))
}

fn desenhar_barra_rolagem_vertical(
    painter: &Painter,
    area: Rect,
    scroll: f32,
    max_scroll: f32,
) {
    if max_scroll <= 0.0 {
        return;
    }
    let track = Rect::from_min_max(
        Pos2::new(area.right() - 7.0, area.top() + 8.0),
        Pos2::new(area.right() - 3.0, area.bottom() - 8.0),
    );
    if track.height() <= 8.0 {
        return;
    }
    painter.rect_filled(track, 2.0, DIVISORIA);
    let proporcao = track.height() / (track.height() + max_scroll);
    let thumb_h = (track.height() * proporcao).clamp(24.0, track.height());
    let thumb_y = track.top()
        + (scroll / max_scroll).clamp(0.0, 1.0) * (track.height() - thumb_h);
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(track.left(), thumb_y), Vec2::new(track.width(), thumb_h)),
        2.0,
        TEXTO_SECUNDARIO,
    );
}

fn desenhar_barra_rolagem_horizontal(
    painter: &Painter,
    area: Rect,
    scroll: f32,
    max_scroll: f32,
) {
    if max_scroll <= 0.0 {
        return;
    }
    let track = Rect::from_min_max(
        Pos2::new(area.left() + 8.0, area.bottom() - 7.0),
        Pos2::new(area.right() - 8.0, area.bottom() - 3.0),
    );
    if track.width() <= 8.0 {
        return;
    }
    painter.rect_filled(track, 2.0, DIVISORIA);
    let proporcao = track.width() / (track.width() + max_scroll);
    let thumb_w = (track.width() * proporcao).clamp(24.0, track.width());
    let thumb_x = track.left()
        + (scroll / max_scroll).clamp(0.0, 1.0) * (track.width() - thumb_w);
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(thumb_x, track.top()), Vec2::new(thumb_w, track.height())),
        2.0,
        TEXTO_SECUNDARIO,
    );
}

fn desenhar_destaque_pdf(
    painter: &Painter,
    folha: Rect,
    destaque: &RetanguloNormalizado,
) {
    let rect = Rect::from_min_size(
        Pos2::new(
            folha.left() + destaque.x * folha.width(),
            folha.top() + destaque.y * folha.height(),
        ),
        Vec2::new(
            destaque.w * folha.width(),
            destaque.h * folha.height(),
        ),
    );
    painter.rect_filled(rect, 0.0, REALCE_PDF);
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom() - 2.0),
            Pos2::new(rect.right(), rect.bottom()),
        ),
        0.0,
        ACENTO_PRIMARIO,
    );
}

fn desenhar_pagina_fallback(
    painter: &Painter,
    folha: Rect,
    pdf: &LeitorPdfEstado,
    texto_pagina: Option<&str>,
    destaques: &[RetanguloNormalizado],
    escala_texto: f32,
) {
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(folha));
    let pad = 28.0;
    let topo = folha.top() + 44.0;
    let body_bottom = (folha.bottom() - 44.0).max(topo + 18.0);
    let largura = (folha.width() - 2.0 * pad).max(60.0);
    let texto_limpo = texto_pagina.map(str::trim).unwrap_or("");
    let conteudo = if texto_limpo.is_empty() {
        "Sem texto extraído nesta página."
    } else {
        texto_limpo
    };
    let escala = escala_texto.clamp(0.3, 4.0);
    let fonte = tema::fonte_ui(12.5 * escala);
    let passo_linha = 18.0 * escala;
    let max_linhas = (((body_bottom - topo) / passo_linha).floor() as usize).max(1);
    let linhas = quebrar_texto(
        &painter,
        conteudo,
        &fonte,
        largura,
        max_linhas,
        !texto_limpo.is_empty(),
    );
    for (indice, linha) in linhas.iter().enumerate() {
        painter.text(
            Pos2::new(
                folha.left() + pad,
                topo + indice as f32 * passo_linha + passo_linha / 2.0,
            ),
            Align2::LEFT_CENTER,
            linha,
            fonte.clone(),
            if texto_limpo.is_empty() {
                TEXTO_SECUNDARIO
            } else {
                TEXTO_PRIMARIO
            },
        );
    }
    if pdf.mostrar_destaque && pdf.pagina_destaque_pdf == Some(pdf.pagina_atual) {
        for destaque in destaques {
            desenhar_destaque_pdf(&painter, folha, destaque);
        }
    }
    let y_divisoria = folha.bottom() - 30.0;
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(folha.left() + pad, y_divisoria),
            Pos2::new(folha.right() - pad, y_divisoria + 1.0),
        ),
        0.0,
        DIVISORIA,
    );
    let fonte_aviso = tema::fonte_mono(10.0);
    let aviso = quebrar_texto(
        &painter,
        AVISO_FALLBACK_PDF,
        &fonte_aviso,
        largura,
        1,
        true,
    )
    .into_iter()
    .next()
    .unwrap_or_else(|| AVISO_FALLBACK_PDF.to_string());
    painter.text(
        Pos2::new(folha.left() + pad, folha.bottom() - 16.0),
        Align2::LEFT_CENTER,
        aviso,
        fonte_aviso,
        TEXTO_SECUNDARIO,
    );
}

fn desenhar_marcador_sincronizacao(
    painter: &Painter,
    folha: Rect,
    pdf: &LeitorPdfEstado,
) {
    let texto = if pdf.pagina_impressa > 0 {
        format!(
            "{} · p. {} / folha {}",
            MARCADOR_PAGINA_SINCRONIZADA, pdf.pagina_impressa, pdf.pagina_atual
        )
    } else {
        format!(
            "{} · folha {}",
            MARCADOR_PAGINA_SINCRONIZADA, pdf.pagina_atual
        )
    };
    let fonte = tema::fonte_mono(10.5);
    let largura_max = (folha.width() - 24.0).max(80.0);
    let texto = quebrar_texto(painter, &texto, &fonte, largura_max - 22.0, 1, true)
        .into_iter()
        .next()
        .unwrap_or_else(|| MARCADOR_PAGINA_SINCRONIZADA.to_string());
    let largura = (largura_texto(painter, &texto, fonte.clone()) + 24.0).min(largura_max);
    let rect = Rect::from_min_size(
        Pos2::new(folha.center().x - largura / 2.0, folha.top() + 10.0),
        Vec2::new(largura, 22.0),
    );
    painter.rect_filled(rect, 11.0, FUNDO_CHROME);
    painter.rect_stroke(
        rect,
        11.0,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    painter.circle_filled(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        3.0,
        ACENTO_PRIMARIO,
    );
    painter.text(
        Pos2::new(rect.left() + 18.0, rect.center().y),
        Align2::LEFT_CENTER,
        texto,
        fonte,
        TEXTO_SECUNDARIO,
    );
}

fn desenhar_campo_busca_pdf(
    painter: &Painter,
    campo: Rect,
    geo: &GeometriaFixacao,
    pdf: &LeitorPdfEstado,
    focado: bool,
    hover: &Option<Pos2>,
) {
    painter.rect_filled(campo, RAIO_BOTAO, FUNDO_FOLHA);
    painter.rect_stroke(
        campo,
        RAIO_BOTAO,
        Stroke::new(
            if focado { 1.5_f32 } else { 1.0_f32 },
            if focado {
                ACENTO_PRIMARIO
            } else {
                DIVISORIA
            },
        ),
        StrokeKind::Inside,
    );
    let centro = campo.center();
    let cor_icone = TEXTO_SECUNDARIO;
    let stroke = Stroke::new(1.4_f32, cor_icone);
    painter.circle_stroke(Pos2::new(campo.left() + 15.0, centro.y - 1.0), 4.0, stroke);
    painter.line_segment(
        [
            Pos2::new(campo.left() + 18.0, centro.y + 2.0),
            Pos2::new(campo.left() + 21.0, centro.y + 5.0),
        ],
        stroke,
    );
    let (texto, cor) = if pdf.busca_texto.is_empty() {
        ("Buscar no PDF", TEXTO_SECUNDARIO)
    } else {
        (pdf.busca_texto.as_str(), TEXTO_PRIMARIO)
    };
    let largura_contagem = if pdf.busca_resultados.is_empty() {
        0.0
    } else {
        64.0
    };
    let linhas = quebrar_texto(
        painter,
        texto,
        &tema::fonte_ui(13.0),
        campo.width() - 40.0 - largura_contagem,
        1,
        true,
    );
    if let Some(linha) = linhas.first() {
        painter.text(
            Pos2::new(campo.left() + 28.0, centro.y),
            Align2::LEFT_CENTER,
            linha,
            tema::fonte_ui(13.0),
            cor,
        );
    }
    if !pdf.busca_resultados.is_empty() {
        painter.text(
            Pos2::new(campo.right() - 12.0, centro.y),
            Align2::RIGHT_CENTER,
            format!("1 de {}", pdf.busca_resultados.len()),
            tema::fonte_ui(11.0),
            TEXTO_SECUNDARIO,
        );
    }
    if pdf.busca_resultados.is_empty() {
        if !pdf.busca_texto.trim().is_empty() {
            let aviso = Rect::from_min_size(
                Pos2::new(campo.left(), campo.bottom() + 4.0),
                Vec2::new(campo.width(), 28.0),
            );
            painter.rect_filled(aviso, RAIO_BOTAO, FUNDO_FOLHA);
            painter.rect_stroke(
                aviso,
                RAIO_BOTAO,
                Stroke::new(1.0_f32, DIVISORIA),
                StrokeKind::Inside,
            );
            painter.text(
                Pos2::new(aviso.left() + 12.0, aviso.center().y),
                Align2::LEFT_CENTER,
                "Nenhum resultado",
                tema::fonte_ui(12.0),
                TEXTO_SECUNDARIO,
            );
        }
        return;
    }
    for (indice, rect) in geo.resultados_busca_pdf.iter().enumerate() {
        let Some(ocorrencia) = pdf.busca_resultados.get(indice) else {
            continue;
        };
        let hovered = hover.map_or(false, |pos| rect.contains(pos));
        painter.rect_filled(
            *rect,
            RAIO_BOTAO,
            if hovered {
                FUNDO_VIEWPORT_PDF
            } else {
                FUNDO_FOLHA
            },
        );
        painter.rect_stroke(
            *rect,
            RAIO_BOTAO,
            Stroke::new(1.0_f32, DIVISORIA),
            StrokeKind::Inside,
        );
        let rotulo = format!("p. {} · {}", ocorrencia.pagina_1based, ocorrencia.trecho);
        let linhas = quebrar_texto(
            painter,
            &rotulo,
            &tema::fonte_ui(12.0),
            rect.width() - 20.0,
            1,
            true,
        );
        if let Some(linha) = linhas.first() {
            let painter_linha = painter.with_clip_rect(rect.shrink(1.0));
            painter_linha.text(
                Pos2::new(rect.left() + 10.0, rect.center().y),
                Align2::LEFT_CENTER,
                linha,
                tema::fonte_ui(12.0),
                TEXTO_PRIMARIO,
            );
        }
    }
}

fn layout_sidebar_area(
    inner: Rect,
    capitulos: usize,
) -> (Rect, [Rect; 3], Vec<Rect>) {
    let seletor = Rect::from_min_size(
        Pos2::new(inner.left(), inner.top()),
        Vec2::new(inner.width(), 28.0),
    );
    let abas_container = Rect::from_min_size(
        Pos2::new(inner.left(), seletor.bottom() + 16.0),
        Vec2::new(inner.width(), 28.0),
    );
    let abas_inner = abas_container.shrink2(Vec2::new(2.0, 2.0));
    let largura_aba = abas_inner.width() / 3.0;
    let abas = [
        Rect::from_min_size(
            Pos2::new(abas_inner.left(), abas_inner.top()),
            Vec2::new(largura_aba, abas_inner.height()),
        ),
        Rect::from_min_size(
            Pos2::new(abas_inner.left() + largura_aba, abas_inner.top()),
            Vec2::new(largura_aba, abas_inner.height()),
        ),
        Rect::from_min_size(
            Pos2::new(abas_inner.left() + 2.0 * largura_aba, abas_inner.top()),
            Vec2::new(largura_aba, abas_inner.height()),
        ),
    ];
    let capitulos_top = abas_container.bottom() + 16.0;
    let mut rects = Vec::with_capacity(capitulos);
    for indice in 0..capitulos {
        rects.push(Rect::from_min_size(
            Pos2::new(inner.left(), capitulos_top + indice as f32 * 32.0),
            Vec2::new(inner.width(), 30.0),
        ));
    }
    (seletor, abas, rects)
}

fn largura_texto(painter: &Painter, texto: &str, fonte: FontId) -> f32 {
    painter
        .layout_no_wrap(texto.to_owned(), fonte, Color32::PLACEHOLDER)
        .size()
        .x
}

/// Corta no caractere, e não na palavra, para aproveitar a linha toda.
fn truncar_rotulo(painter: &Painter, texto: &str, fonte: &FontId, largura_max: f32) -> String {
    if largura_texto(painter, texto, fonte.clone()) <= largura_max {
        return texto.to_string();
    }
    let mut resultado = texto.to_string();
    while resultado.pop().is_some() {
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
    max_linhas: usize,
    reticencias: bool,
) -> Vec<String> {
    if max_linhas == 0 {
        return Vec::new();
    }
    let mut linhas: Vec<String> = Vec::new();
    for palavra in texto.split_whitespace() {
        if linhas.is_empty() {
            linhas.push(palavra.to_string());
            continue;
        }
        let candidato = format!("{} {}", linhas.last().expect("linha"), palavra);
        let largura = largura_texto(painter, &candidato, fonte.clone());
        if largura <= largura_max || largura_max <= 0.0 {
            *linhas.last_mut().expect("linha") = candidato;
        } else {
            linhas.push(palavra.to_string());
        }
    }
    if linhas.len() > max_linhas {
        linhas.truncate(max_linhas);
        if reticencias {
            let ultima = linhas.last_mut().expect("linha");
            while largura_texto(painter, &format!("{ultima}…"), fonte.clone()) > largura_max
                && ultima.chars().count() > 1
            {
                ultima.pop();
            }
            ultima.push('…');
        }
    } else if reticencias && linhas.len() == max_linhas {
        let largura = linhas
            .last()
            .map(|linha| largura_texto(painter, linha, fonte.clone()))
            .unwrap_or(0.0);
        if largura > largura_max && !linhas.is_empty() {
            let ultima = linhas.last_mut().expect("linha");
            while largura_texto(painter, &format!("{ultima}…"), fonte.clone()) > largura_max
                && ultima.chars().count() > 1
            {
                ultima.pop();
            }
            ultima.push('…');
        }
    }
    linhas
}

fn quebrar_texto_pretty(
    painter: &Painter,
    texto: &str,
    fonte: &FontId,
    largura_max: f32,
    max_linhas: usize,
    reticencias: bool,
) -> Vec<String> {
    let mut linhas = quebrar_texto(painter, texto, fonte, largura_max, max_linhas, reticencias);
    if linhas.len() == 2 && !reticencias {
        loop {
            let largura0 = largura_texto(painter, &linhas[0], fonte.clone());
            let largura1 = largura_texto(painter, &linhas[1], fonte.clone());
            if largura1 >= largura0 * 0.3 {
                break;
            }
            let palavras: Vec<&str> = linhas[0].split_whitespace().collect();
            if palavras.len() <= 1 {
                break;
            }
            let ultima = palavras[palavras.len() - 1].to_string();
            let nova0 = palavras[..palavras.len() - 1].join(" ");
            let nova1 = format!("{ultima} {}", linhas[1]);
            if largura_texto(painter, &nova1, fonte.clone()) > largura_max {
                break;
            }
            linhas[0] = nova0;
            linhas[1] = nova1;
        }
    }
    linhas
}

fn desenhar_texto_editorial(
    painter: &Painter,
    pos: Pos2,
    alinhamento: Align2,
    texto: &str,
    fonte: FontId,
    cor: Color32,
) {
    painter.text(pos, alinhamento, texto, fonte.clone(), cor);
    if fonte.size >= 17.0 {
        painter.text(
            pos + Vec2::new(0.35, 0.0),
            alinhamento,
            texto,
            fonte,
            cor,
        );
    }
}

fn desenhar_botao_secundario(
    painter: &Painter,
    rect: Rect,
    rotulo: &str,
    hover: &Option<Pos2>,
) {
    let hovered = hover.map_or(false, |pos| rect.contains(pos));
    painter.rect_filled(
        rect,
        RAIO_BOTAO,
        if hovered {
            FUNDO_VIEWPORT_PDF
        } else {
            FUNDO_PRINCIPAL
        },
    );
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
        tema::fonte_ui(13.0),
        TEXTO_PRIMARIO,
    );
}

fn desenhar_botao_primario(
    painter: &Painter,
    rect: Rect,
    rotulo: &str,
    hover: &Option<Pos2>,
) {
    let hovered = hover.map_or(false, |pos| rect.contains(pos));
    painter.rect_filled(
        rect,
        RAIO_BOTAO,
        if hovered { ACENTO_HOVER } else { ACENTO_PRIMARIO },
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        rotulo,
        tema::fonte_ui(13.0),
        FUNDO_FOLHA,
    );
}

fn desenhar_pagina_editorial(
    ctx: &Context,
    painter: &Painter,
    folha: Rect,
    pdf: &LeitorPdfEstado,
    layout: &LayoutEditorial,
) {
    let x = folha.left() + 40.0;
    let x_direita = folha.right() - 40.0;
    let topo = folha.top();
    let fonte_mono = tema::fonte_mono(12.0);

    painter.text(
        Pos2::new(x, topo + layout.header_linha_y),
        Align2::LEFT_CENTER,
        &pdf.cabecalho_pagina,
        fonte_mono.clone(),
        TEXTO_SECUNDARIO,
    );
    painter.text(
        Pos2::new(x_direita, topo + layout.header_linha_y),
        Align2::RIGHT_CENTER,
        pdf.pagina_impressa.to_string(),
        fonte_mono.clone(),
        TEXTO_SECUNDARIO,
    );
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(x, topo + layout.header_borda_y),
            Pos2::new(x_direita, topo + layout.header_borda_y + 1.0),
        ),
        0.0,
        DIVISORIA,
    );

    let fonte_titulo = tema::fonte_editorial_para(ctx, 22.0);
    for (indice, linha) in layout.titulo_linhas.iter().enumerate() {
        desenhar_texto_editorial(
            painter,
            Pos2::new(x, topo + layout.titulo_y + indice as f32 * 28.0 + 14.0),
            Align2::LEFT_CENTER,
            linha,
            fonte_titulo.clone(),
            TEXTO_PRIMARIO,
        );
    }

    let fonte_corpo = tema::fonte_ui(14.0);
    for (indice, linha) in layout.para1_linhas.iter().enumerate() {
        painter.text(
            Pos2::new(x, topo + layout.para1_y + indice as f32 * LINHA_CORPO_PDF + LINHA_CORPO_PDF / 2.0),
            Align2::LEFT_CENTER,
            linha,
            fonte_corpo.clone(),
            TEXTO_PRIMARIO,
        );
    }

    if pdf.mostrar_destaque {
        painter.circle_filled(
            Pos2::new(x + 4.0, topo + layout.ref_label_y),
            4.0,
            ACENTO_PRIMARIO,
        );
        painter.text(
            Pos2::new(x + 12.0, topo + layout.ref_label_y),
            Align2::LEFT_CENTER,
            &pdf.destaque_titulo,
            tema::fonte_mono(12.0),
            ACENTO_TEXTO_ATIVO,
        );
        for (indice, linha) in layout.ref_linhas.iter().enumerate() {
            let y_topo = topo + layout.ref_y + indice as f32 * LINHA_CORPO_PDF;
            let largura = largura_texto(painter, linha, fonte_corpo.clone());
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(x, y_topo),
                    Vec2::new(largura, LINHA_CORPO_PDF),
                ),
                0.0,
                REALCE_PDF,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(x, y_topo + LINHA_CORPO_PDF - 2.0),
                    Pos2::new(x + largura, y_topo + LINHA_CORPO_PDF),
                ),
                0.0,
                ACENTO_PRIMARIO,
            );
            painter.text(
                Pos2::new(x, y_topo + LINHA_CORPO_PDF / 2.0),
                Align2::LEFT_CENTER,
                linha,
                fonte_corpo.clone(),
                TEXTO_PRIMARIO,
            );
        }
    }

    for (indice, linha) in layout.para3_linhas.iter().enumerate() {
        painter.text(
            Pos2::new(x, topo + layout.para3_y + indice as f32 * LINHA_CORPO_PDF + LINHA_CORPO_PDF / 2.0),
            Align2::LEFT_CENTER,
            linha,
            fonte_corpo.clone(),
            TEXTO_SECUNDARIO,
        );
    }

    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(x, topo + layout.footer_borda_y),
            Pos2::new(x_direita, topo + layout.footer_borda_y + 1.0),
        ),
        0.0,
        DIVISORIA,
    );
    painter.text(
        Pos2::new(x, topo + layout.footer_linha_y),
        Align2::LEFT_CENTER,
        &pdf.rodape_esquerdo,
        fonte_mono.clone(),
        TEXTO_SECUNDARIO,
    );
    painter.text(
        Pos2::new(x_direita, topo + layout.footer_linha_y),
        Align2::RIGHT_CENTER,
        &pdf.folha_rodape,
        fonte_mono,
        TEXTO_SECUNDARIO,
    );
}

fn desenhar_chevron_baixo(painter: &Painter, rect: Rect, cor: Color32) {
    let cx = rect.center().x;
    let cy = rect.center().y;
    let stroke = Stroke::new(1.5_f32, cor);
    painter.line_segment(
        [Pos2::new(cx - 4.5, cy - 2.0), Pos2::new(cx, cy + 2.5)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(cx, cy + 2.5), Pos2::new(cx + 4.5, cy - 2.0)],
        stroke,
    );
}

enum IconePdf {
    Anterior,
    Proxima,
    Menos,
    Mais,
    Buscar,
    Ajustar,
}

fn desenhar_botao_icone_pdf(
    painter: &Painter,
    rect: Rect,
    hover: &Option<Pos2>,
    icone: IconePdf,
) {
    desenhar_botao_icone_pdf_com_estado(painter, rect, hover, icone, true);
}

fn desenhar_botao_icone_pdf_com_estado(
    painter: &Painter,
    rect: Rect,
    hover: &Option<Pos2>,
    icone: IconePdf,
    habilitado: bool,
) {
    let hovered = habilitado && hover.map_or(false, |pos| rect.contains(pos));
    if hovered {
        painter.rect_filled(rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
    }
    let cor = if !habilitado {
        TEXTO_DISCRETO
    } else if hovered {
        TEXTO_PRIMARIO
    } else {
        TEXTO_SECUNDARIO
    };
    let centro = rect.center();
    let stroke = Stroke::new(1.5_f32, cor);
    match icone {
        IconePdf::Anterior => {
            painter.line_segment(
                [Pos2::new(centro.x + 2.5, centro.y - 5.0), Pos2::new(centro.x - 2.5, centro.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(centro.x - 2.5, centro.y), Pos2::new(centro.x + 2.5, centro.y + 5.0)],
                stroke,
            );
        }
        IconePdf::Proxima => {
            painter.line_segment(
                [Pos2::new(centro.x - 2.5, centro.y - 5.0), Pos2::new(centro.x + 2.5, centro.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(centro.x + 2.5, centro.y), Pos2::new(centro.x - 2.5, centro.y + 5.0)],
                stroke,
            );
        }
        IconePdf::Menos => {
            painter.line_segment(
                [Pos2::new(centro.x - 5.0, centro.y), Pos2::new(centro.x + 5.0, centro.y)],
                stroke,
            );
        }
        IconePdf::Mais => {
            painter.line_segment(
                [Pos2::new(centro.x - 5.0, centro.y), Pos2::new(centro.x + 5.0, centro.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(centro.x, centro.y - 5.0), Pos2::new(centro.x, centro.y + 5.0)],
                stroke,
            );
        }
        IconePdf::Buscar => {
            painter.circle_stroke(
                Pos2::new(centro.x - 1.0, centro.y - 1.0),
                4.0,
                stroke,
            );
            painter.line_segment(
                [Pos2::new(centro.x + 2.0, centro.y + 2.0), Pos2::new(centro.x + 5.0, centro.y + 5.0)],
                stroke,
            );
        }
        IconePdf::Ajustar => {
            let largura = 12.0;
            let altura = 9.0;
            let min = Pos2::new(centro.x - largura / 2.0, centro.y - altura / 2.0);
            let r = Rect::from_min_size(min, Vec2::new(largura, altura));
            painter.rect_stroke(r, 1.0, stroke, StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(r.left() + 2.0, r.center().y), Pos2::new(r.left() + 5.0, r.center().y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(r.right() - 2.0, r.center().y), Pos2::new(r.right() - 5.0, r.center().y)],
                stroke,
            );
        }
    }
}

pub fn geometria_1440() -> GeometriaFixacao {
    let ctx = Context::default();
    ctx.set_pixels_per_point(1.0);
    let mut tela = TelaFixacao::da_fixture();
    for _ in 0..2 {
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1440.0, 900.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(entrada, |ctx| tela.mostrar(ctx));
    }
    tela.geometria()
}
