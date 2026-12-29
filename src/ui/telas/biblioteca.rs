use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

use egui::{
    Align2, Color32, Context, CornerRadius, CursorIcon, Event, FontId, Id, Key, Painter,
    PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::app::{contexto_busca_do_livro, total_paginas_do_livro, ContextoBuscaLivro};
use crate::biblioteca::{
    buscar_rapido, filtrar_livros, FiltroBiblioteca, ResumoLivro, ResultadoBuscaRapida, StatusLivro,
};
use crate::estado::{EstadoLocal, UltimaLeitura};
use crate::modelos::{FormatoLivro, Prioridade};
use crate::paginas::pagina_do_conceito_disponivel;
use crate::parsers::sanitizar_markdown;
use crate::ui::chrome::{self, ConfigChrome};
use crate::ui::componentes;
use crate::ui::fixtures::{self, LivroBiblioteca, PrioridadesLivro, RetomarLeitura};
use crate::ui::tema::{
    self, ACENTO_FUNDO_SUAVE, ACENTO_HOVER, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO, DIVISORIA,
    FUNDO_CHROME, FUNDO_FOLHA, FUNDO_PRINCIPAL, FUNDO_VIEWPORT_PDF, RAIO_BOTAO, RAIO_CARD,
    TEXTO_DISCRETO, TEXTO_PRIMARIO, TEXTO_SECUNDARIO,
};

pub const COLUNAS_GRADE: usize = 4;
pub const GAP_GRADE: f32 = 16.0;
pub const ALTURA_CARD: f32 = 410.0;
const LARGURA_CARD_MIN: f32 = 220.0;
const ALTURA_CAPA_MAX: f32 = 171.0;
pub const LARGURA_CONTEUDO_MAX: f32 = 1152.0;
pub const PADDING_CONTEUDO_X: f32 = 32.0;
pub const PADDING_CONTEUDO_Y: f32 = 24.0;
pub const LARGURA_BUSCA: f32 = 320.0;
pub const ALTURA_RESULTADO_CONCEITO: f32 = 48.0;
pub const GAP_RESULTADO_CONCEITO: f32 = 8.0;

const LINHA_TITULO_CARD: f32 = 19.25;
const LINHA_TEXTO_CARD: f32 = 18.0;
const LINHA_CAPA: f32 = 22.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconeCapa {
    Arquitetura,
    Produto,
    Dados,
    Microservicos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemBiblioteca {
    pub slug: String,
    pub titulo: String,
    pub autores: String,
    pub objetivo: String,
    pub formato: String,
    pub pdf_ausente: bool,
    pub progresso_pct: u8,
    pub prioridades: PrioridadesLivro,
    pub capa_titulo: String,
    pub capa_cor: Color32,
    pub capa_lombada: Color32,
    pub marcador: bool,
    pub tem_mapa: bool,
    pub icone: IconeCapa,
    pub conceitos: Vec<String>,
}

const PALETA_CAPAS: [(Color32, Color32, IconeCapa); 4] = [
    (
        Color32::from_rgb(0x7C, 0x2D, 0x12),
        Color32::from_rgb(0x5C, 0x1F, 0x0C),
        IconeCapa::Arquitetura,
    ),
    (
        Color32::from_rgb(0x44, 0x40, 0x3C),
        Color32::from_rgb(0x29, 0x25, 0x24),
        IconeCapa::Produto,
    ),
    (
        Color32::from_rgb(0x33, 0x41, 0x55),
        Color32::from_rgb(0x1E, 0x29, 0x3B),
        IconeCapa::Dados,
    ),
    (
        Color32::from_rgb(0x3F, 0x4E, 0x42),
        Color32::from_rgb(0x2B, 0x36, 0x2D),
        IconeCapa::Microservicos,
    ),
];

fn limpar_texto_biblioteca(texto: &str) -> String {
    sanitizar_markdown(texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl ItemBiblioteca {
    pub fn da_fixture(livro: &LivroBiblioteca, indice: usize) -> Self {
        let (_, _, icone) = PALETA_CAPAS[indice % PALETA_CAPAS.len()];
        let titulo = limpar_texto_biblioteca(livro.titulo);
        Self {
            slug: slug_de(&titulo),
            titulo: titulo.clone(),
            autores: limpar_texto_biblioteca(livro.autores),
            objetivo: limpar_texto_biblioteca(livro.objetivo),
            formato: livro.formato.to_string(),
            pdf_ausente: false,
            progresso_pct: livro.progresso_pct,
            prioridades: livro.prioridades,
            capa_titulo: limpar_texto_biblioteca(livro.capa_titulo),
            capa_cor: livro.capa_cor,
            capa_lombada: livro.capa_lombada,
            marcador: livro.marcador,
            tem_mapa: true,
            icone,
            conceitos: Vec::new(),
        }
    }

    pub fn de_resumo(resumo: &ResumoLivro, indice: usize) -> Self {
        let (capa_cor, capa_lombada, icone) = PALETA_CAPAS[indice % PALETA_CAPAS.len()];
        let pdf_ausente = !resumo.arquivo_presente;
        let formato = match (pdf_ausente, &resumo.formato) {
            (true, FormatoLivro::Pdf) => "PDF ausente".to_string(),
            (true, FormatoLivro::Epub) => "EPUB ausente".to_string(),
            (false, FormatoLivro::Pdf) => "PDF".to_string(),
            (false, FormatoLivro::Epub) => "EPUB".to_string(),
        };
        let tem_mapa = matches!(resumo.status, StatusLivro::ComMapa) && resumo.mapa.is_some();
        let conceitos = resumo
            .mapa
            .as_ref()
            .map(|mapa| {
                mapa.conceitos
                    .iter()
                    .map(|conceito| limpar_texto_biblioteca(&conceito.conceito))
                    .collect()
            })
            .unwrap_or_default();
        let titulo = limpar_texto_biblioteca(&resumo.titulo);
        let autores = resumo
            .autores
            .iter()
            .map(|autor| limpar_texto_biblioteca(autor))
            .collect::<Vec<_>>();
        Self {
            slug: resumo.slug.clone(),
            titulo: titulo.clone(),
            autores: limpar_texto_biblioteca(&juntar_autores(&autores)),
            objetivo: limpar_texto_biblioteca(&resumo.objetivo),
            formato,
            pdf_ausente,
            progresso_pct: resumo.progresso_pct.min(100),
            prioridades: PrioridadesLivro {
                original: resumo.total_ler_original.min(255) as u8,
                relatorio: resumo.total_so_relatorio.min(255) as u8,
                referencia: resumo.total_referencia.min(255) as u8,
            },
            capa_titulo: titulo,
            capa_cor,
            capa_lombada,
            marcador: resumo.progresso_pct > 0 && resumo.progresso_pct < 100,
            tem_mapa,
            icone,
            conceitos,
        }
    }
}

fn juntar_autores(autores: &[String]) -> String {
    match autores.len() {
        0 => String::new(),
        1 => autores[0].clone(),
        _ => {
            let (ultimo, resto) = autores.split_last().expect("lista não vazia");
            format!("{} e {}", resto.join(", "), ultimo)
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

fn normalizar_busca(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(sans_acento)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoRetomar {
    pub slug: String,
    pub rotulo: String,
    pub titulo: String,
    pub capitulo: String,
    pub pill_pagina: String,
    pub acao: String,
}

impl ResumoRetomar {
    fn da_fixture(retomar: &RetomarLeitura) -> Self {
        Self {
            slug: slug_de(&limpar_texto_biblioteca(retomar.titulo)),
            rotulo: limpar_texto_biblioteca(retomar.rotulo),
            titulo: limpar_texto_biblioteca(retomar.titulo),
            capitulo: limpar_texto_biblioteca(retomar.capitulo),
            pill_pagina: limpar_texto_biblioteca(retomar.pill_pagina),
            acao: limpar_texto_biblioteca(retomar.acao),
        }
    }

    fn da_ultima_leitura(ultima: &UltimaLeitura, resumos: &[ResumoLivro]) -> Option<Self> {
        let slug = ultima.livro_slug.trim();
        if slug.is_empty() || ultima.pagina_pdf == 0 {
            return None;
        }
        let capitulo = if !ultima.capitulo_titulo.trim().is_empty() {
            limpar_texto_biblioteca(&ultima.capitulo_titulo)
        } else if !ultima.capitulo_id.trim().is_empty() {
            format!("Cap. {}", ultima.capitulo_id.trim())
        } else {
            return None;
        };
        let titulo = resumos
            .iter()
            .find(|resumo| resumo.slug == slug)
            .map(|resumo| limpar_texto_biblioteca(&resumo.titulo))
            .unwrap_or_else(|| slug.to_string());
        Some(Self {
            slug: slug.to_string(),
            rotulo: "Retomar leitura".to_string(),
            titulo,
            capitulo,
            pill_pagina: format!("p. {} no PDF", ultima.pagina_pdf),
            acao: "Abrir leitor".to_string(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoBiblioteca {
    AdicionarLivro,
    AbrirLeitor(String),
    AbrirMapa(String),
    CriarMapa(String),
    AbrirConceito {
        slug: String,
        pagina_pdf: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeometriaBiblioteca {
    pub tela: Rect,
    pub chrome: Rect,
    pub sidebar: Rect,
    pub principal: Rect,
    pub conteudo: Rect,
    pub cabecalho: Rect,
    pub retomar: Option<Rect>,
    pub conceitos_cabecalho: Option<Rect>,
    pub conceitos: Vec<Rect>,
    pub cabecalho_livros: Rect,
    pub faixa_erro: Option<Rect>,
    pub grade: Rect,
    pub cards: Vec<Rect>,
}

pub fn calcular_geometria(
    principal: Rect,
    com_retomar: bool,
    com_erro: bool,
    quantidade_cards: usize,
) -> GeometriaBiblioteca {
    calcular_geometria_com_conceitos(
        principal,
        com_retomar,
        com_erro,
        quantidade_cards,
        0,
    )
}

fn calcular_geometria_com_conceitos(
    principal: Rect,
    com_retomar: bool,
    com_erro: bool,
    quantidade_cards: usize,
    quantidade_conceitos: usize,
) -> GeometriaBiblioteca {
    let tela = Rect::from_min_max(
        Pos2::new(0.0, 0.0),
        Pos2::new(principal.right(), principal.bottom()),
    );
    let chrome = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(tela.right(), principal.top()));
    let sidebar = Rect::from_min_max(
        Pos2::new(0.0, principal.top()),
        Pos2::new(principal.left(), principal.bottom()),
    );

    let largura_container = principal.width().min(LARGURA_CONTEUDO_MAX);
    let container_left = principal.left() + (principal.width() - largura_container) / 2.0;
    let content_left = container_left + PADDING_CONTEUDO_X;
    let content_right = container_left + largura_container - PADDING_CONTEUDO_X;
    let content_width = (content_right - content_left).max(0.0);
    let conteudo = Rect::from_min_max(
        Pos2::new(content_left, principal.top() + PADDING_CONTEUDO_Y),
        Pos2::new(content_right, principal.bottom() - PADDING_CONTEUDO_Y),
    );

    let mut y = principal.top() + PADDING_CONTEUDO_Y;
    let cabecalho = Rect::from_min_size(Pos2::new(content_left, y), Vec2::new(content_width, 34.0));
    y += 34.0;

    let retomar = if com_retomar {
        y += 24.0;
        let rect = Rect::from_min_size(Pos2::new(content_left, y), Vec2::new(content_width, 76.0));
        y += 76.0;
        Some(rect)
    } else {
        None
    };

    let y_secao = y + 24.0;
    let mut conceitos_cabecalho = None;
    let mut conceitos = Vec::new();
    let cabecalho_livros_y = if quantidade_conceitos > 0 {
        conceitos_cabecalho = Some(Rect::from_min_size(
            Pos2::new(content_left, y_secao),
            Vec2::new(content_width, 16.0),
        ));
        let mut y_conceito = y_secao + 16.0 + 8.0;
        for _ in 0..quantidade_conceitos {
            conceitos.push(Rect::from_min_size(
                Pos2::new(content_left, y_conceito),
                Vec2::new(content_width, ALTURA_RESULTADO_CONCEITO),
            ));
            y_conceito += ALTURA_RESULTADO_CONCEITO + GAP_RESULTADO_CONCEITO;
        }
        y_conceito - GAP_RESULTADO_CONCEITO + 24.0
    } else {
        y_secao
    };
    y = cabecalho_livros_y;
    let cabecalho_livros =
        Rect::from_min_size(Pos2::new(content_left, y), Vec2::new(content_width, 16.0));
    y += 16.0 + 16.0;

    let faixa_erro = if com_erro {
        let rect = Rect::from_min_size(Pos2::new(content_left, y), Vec2::new(content_width, 32.0));
        y += 32.0 + 16.0;
        Some(rect)
    } else {
        None
    };

    let grade_top = y;
    let colunas = (((content_width + GAP_GRADE) / (LARGURA_CARD_MIN + GAP_GRADE)).floor()
        as usize)
        .clamp(1, COLUNAS_GRADE);
    let largura_card =
        ((content_width - GAP_GRADE * (colunas - 1) as f32) / colunas as f32).max(0.0);
    let mut cards = Vec::with_capacity(quantidade_cards);
    for indice in 0..quantidade_cards {
        let coluna = indice % colunas;
        let linha = indice / colunas;
        let x = content_left + coluna as f32 * (largura_card + GAP_GRADE);
        let card_y = grade_top + linha as f32 * (ALTURA_CARD + GAP_GRADE);
        cards.push(Rect::from_min_size(
            Pos2::new(x, card_y),
            Vec2::new(largura_card, ALTURA_CARD),
        ));
    }
    let linhas = quantidade_cards.div_ceil(colunas);
    let altura_grade = if linhas == 0 {
        0.0
    } else {
        linhas as f32 * ALTURA_CARD + (linhas as f32 - 1.0) * GAP_GRADE
    };
    let grade = Rect::from_min_size(
        Pos2::new(content_left, grade_top),
        Vec2::new(content_width, altura_grade),
    );

    GeometriaBiblioteca {
        tela,
        chrome,
        sidebar,
        principal,
        conteudo,
        cabecalho,
        retomar,
        conceitos_cabecalho,
        conceitos,
        cabecalho_livros,
        faixa_erro,
        grade,
        cards,
    }
}

pub fn geometria_1440() -> GeometriaBiblioteca {
    let principal = Rect::from_min_size(
        Pos2::new(tema::LARGURA_SIDEBAR_PRINCIPAL, tema::ALTURA_CHROME),
        Vec2::new(
            1440.0 - tema::LARGURA_SIDEBAR_PRINCIPAL,
            900.0 - tema::ALTURA_CHROME,
        ),
    );
    calcular_geometria(principal, true, false, 4)
}

fn area_principal_padrao() -> Rect {
    Rect::from_min_size(
        Pos2::new(tema::LARGURA_SIDEBAR_PRINCIPAL, tema::ALTURA_CHROME),
        Vec2::new(
            1440.0 - tema::LARGURA_SIDEBAR_PRINCIPAL,
            900.0 - tema::ALTURA_CHROME,
        ),
    )
}

pub struct TelaBiblioteca {
    pub livros: Vec<ItemBiblioteca>,
    resumos: Vec<ResumoLivro>,
    pub filtro: FiltroBiblioteca,
    pub busca: String,
    pub busca_focada: bool,
    pub carregando: bool,
    pub erro: Option<String>,
    pub destaque: Option<usize>,
    pub ultima_acao: Option<AcaoBiblioteca>,
    pub retomar: Option<ResumoRetomar>,
    pub texto_busca_placeholder: String,
    pub breadcrumb: Vec<String>,
    pub total_livros_locais: String,
    pub versao: String,
    pub recentes: Vec<usize>,
    pub lateral_visivel: bool,
    pub ultimo_topo: chrome::RespostaTopo,
    area_principal: Rect,
    raiz_busca: Option<PathBuf>,
    contextos_busca: RefCell<(String, HashMap<String, ContextoBuscaLivro>)>,
}

impl std::fmt::Debug for TelaBiblioteca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelaBiblioteca")
            .field("livros", &self.livros.len())
            .field("filtro", &self.filtro)
            .field("busca", &self.busca)
            .field("busca_focada", &self.busca_focada)
            .field("carregando", &self.carregando)
            .field("erro", &self.erro)
            .field("destaque", &self.destaque)
            .field("ultima_acao", &self.ultima_acao)
            .finish()
    }
}

impl Clone for TelaBiblioteca {
    fn clone(&self) -> Self {
        Self {
            livros: self.livros.clone(),
            resumos: self.resumos.clone(),
            filtro: self.filtro,
            busca: self.busca.clone(),
            busca_focada: self.busca_focada,
            carregando: self.carregando,
            erro: self.erro.clone(),
            destaque: self.destaque,
            ultima_acao: self.ultima_acao.clone(),
            retomar: self.retomar.clone(),
            texto_busca_placeholder: self.texto_busca_placeholder.clone(),
            breadcrumb: self.breadcrumb.clone(),
            total_livros_locais: self.total_livros_locais.clone(),
            versao: self.versao.clone(),
            recentes: self.recentes.clone(),
            lateral_visivel: self.lateral_visivel,
            ultimo_topo: self.ultimo_topo.clone(),
            area_principal: self.area_principal,
            raiz_busca: self.raiz_busca.clone(),
            contextos_busca: RefCell::new(self.contextos_busca.borrow().clone()),
        }
    }
}

impl TelaBiblioteca {
    pub fn da_fixture() -> Self {
        let fixture = fixtures::biblioteca();
        let livros: Vec<ItemBiblioteca> = fixture
            .livros
            .iter()
            .enumerate()
            .map(|(indice, livro)| ItemBiblioteca::da_fixture(livro, indice))
            .collect();
        let recentes = if livros.len() >= 3 {
            vec![0, 2, 1]
        } else {
            (0..livros.len()).collect()
        };
        Self {
            livros,
            resumos: Vec::new(),
            filtro: FiltroBiblioteca::Todos,
            busca: String::new(),
            busca_focada: false,
            carregando: false,
            erro: None,
            destaque: Some(0),
            ultima_acao: None,
            retomar: Some(ResumoRetomar::da_fixture(&fixture.retomar)),
            texto_busca_placeholder: fixture.texto_busca.to_string(),
            breadcrumb: fixture
                .breadcrumb
                .iter()
                .map(|item| item.to_string())
                .collect(),
            total_livros_locais: fixture.total_livros_locais.to_string(),
            versao: fixture.versao.to_string(),
            recentes,
            lateral_visivel: true,
            ultimo_topo: chrome::RespostaTopo::default(),
            area_principal: area_principal_padrao(),
            raiz_busca: None,
            contextos_busca: RefCell::default(),
        }
    }

    pub fn de_resumos(resumos: Vec<ResumoLivro>) -> Self {
        Self::de_resumos_com_ultima_leitura(resumos, None)
    }

    pub fn de_resumos_com_estado(resumos: Vec<ResumoLivro>, estado: &EstadoLocal) -> Self {
        Self::de_resumos_com_ultima_leitura(resumos, estado.ultima_leitura.as_ref())
    }

    pub fn de_resumos_com_ultima_leitura(
        resumos: Vec<ResumoLivro>,
        ultima_leitura: Option<&UltimaLeitura>,
    ) -> Self {
        let fixture = fixtures::biblioteca();
        let livros: Vec<ItemBiblioteca> = resumos
            .iter()
            .enumerate()
            .map(|(indice, resumo)| ItemBiblioteca::de_resumo(resumo, indice))
            .collect();
        let recentes: Vec<usize> = resumos
            .iter()
            .enumerate()
            .filter(|(_, resumo)| resumo.progresso_pct > 0)
            .take(3)
            .map(|(indice, _)| indice)
            .collect();
        let retomar = ultima_leitura
            .and_then(|ultima| ResumoRetomar::da_ultima_leitura(ultima, &resumos));
        let total_livros_locais = match resumos.len() {
            1 => "1 livro local".to_string(),
            quantidade => format!("{quantidade} livros locais"),
        };
        Self {
            livros,
            resumos,
            filtro: FiltroBiblioteca::Todos,
            busca: String::new(),
            busca_focada: false,
            carregando: false,
            erro: None,
            destaque: None,
            ultima_acao: None,
            retomar,
            texto_busca_placeholder: fixture.texto_busca.to_string(),
            breadcrumb: fixture
                .breadcrumb
                .iter()
                .map(|item| item.to_string())
                .collect(),
            total_livros_locais,
            versao: fixture.versao.to_string(),
            recentes,
            lateral_visivel: true,
            ultimo_topo: chrome::RespostaTopo::default(),
            area_principal: area_principal_padrao(),
            raiz_busca: None,
            contextos_busca: RefCell::default(),
        }
    }

    pub fn definir_raiz_busca(&mut self, raiz: Option<PathBuf>) {
        if self.raiz_busca != raiz {
            self.raiz_busca = raiz;
            *self.contextos_busca.get_mut() = Default::default();
        }
    }

    pub fn livros_visiveis(&self) -> Vec<&ItemBiblioteca> {
        let filtrados_resumo: Option<Vec<String>> = if self.resumos.is_empty() {
            None
        } else {
            Some(
                filtrar_livros(&self.resumos, self.filtro)
                    .into_iter()
                    .map(|resumo| resumo.slug.clone())
                    .collect(),
            )
        };
        let consulta = self.busca.trim();
        let encontrados: Option<Vec<String>> = if consulta.is_empty() {
            None
        } else if !self.resumos.is_empty() {
            Some(
                buscar_rapido(&self.resumos, &self.busca)
                    .into_iter()
                    .map(|resultado| match resultado {
                        ResultadoBuscaRapida::Livro { slug, .. } => slug,
                        ResultadoBuscaRapida::Conceito { slug_livro, .. } => slug_livro,
                    })
                    .collect(),
            )
        } else {
            let termo = normalizar_busca(consulta);
            Some(
                self.livros
                    .iter()
                    .filter(|livro| {
                        let texto = format!(
                            "{} {} {} {}",
                            livro.titulo,
                            livro.autores,
                            livro.objetivo,
                            livro.conceitos.join(" ")
                        );
                        normalizar_busca(&texto).contains(&termo)
                    })
                    .map(|livro| livro.slug.clone())
                    .collect(),
            )
        };
        self.livros
            .iter()
            .filter(|livro| {
                let passa_filtro = match &filtrados_resumo {
                    Some(slugs) => slugs.iter().any(|slug| slug == &livro.slug),
                    None => match self.filtro {
                        FiltroBiblioteca::Todos => true,
                        FiltroBiblioteca::EmLeitura => {
                            (1..=99).contains(&livro.progresso_pct)
                        }
                        FiltroBiblioteca::Concluidos => livro.progresso_pct == 100,
                    },
                };
                let passa_busca = encontrados
                    .as_ref()
                    .map_or(true, |slugs| slugs.iter().any(|slug| slug == &livro.slug));
                passa_filtro && passa_busca
            })
            .collect()
    }

    pub fn conceitos_encontrados(&self) -> Vec<ResultadoBuscaRapida> {
        if self.resumos.is_empty() || self.busca.trim().is_empty() {
            return Vec::new();
        }
        let resultados = buscar_rapido(&self.resumos, &self.busca);
        let Some(raiz) = self.raiz_busca.as_deref() else {
            return resultados
                .into_iter()
                .filter(|resultado| matches!(resultado, ResultadoBuscaRapida::Conceito { .. }))
                .collect();
        };
        // Cada busca nova relê os relatórios; repetir o quadro com o mesmo texto não lê nada.
        let mut busca_em_cache = self.contextos_busca.borrow_mut();
        let (termo, cache) = &mut *busca_em_cache;
        if *termo != self.busca {
            termo.clone_from(&self.busca);
            cache.clear();
        }
        resultados
            .into_iter()
            .filter_map(|resultado| match resultado {
                ResultadoBuscaRapida::Conceito {
                    slug_livro,
                    titulo_livro,
                    conceito,
                    paginas,
                    ..
                } => {
                    let resumo = self.resumos.iter().find(|resumo| resumo.slug == slug_livro)?;
                    let mapa = resumo.mapa.as_ref()?;
                    let conceito_ref = mapa
                        .conceitos
                        .iter()
                        .find(|item| item.conceito == conceito && item.paginas == paginas)?;
                    let contexto = cache.entry(slug_livro.clone()).or_insert_with(|| {
                        let total = total_paginas_do_livro(raiz, resumo);
                        contexto_busca_do_livro(raiz, resumo, total)
                    });
                    let pagina = pagina_do_conceito_disponivel(
                        conceito_ref,
                        mapa.offset_pdf,
                        &contexto.capitulos,
                        &contexto.com_paginas,
                    )?;
                    Some(ResultadoBuscaRapida::Conceito {
                        slug_livro,
                        titulo_livro,
                        conceito,
                        paginas,
                        pagina_pdf: Some(pagina),
                    })
                }
                ResultadoBuscaRapida::Livro { .. } => None,
            })
            .collect()
    }

    fn conceitos_visiveis(&self) -> Vec<ResultadoBuscaRapida> {
        if self.carregando {
            Vec::new()
        } else {
            self.conceitos_encontrados()
        }
    }

    fn mostrar_retomar(&self) -> bool {
        self.retomar.is_some() && (self.carregando || !self.livros.is_empty())
    }

    pub fn geometria(&self) -> GeometriaBiblioteca {
        let principal = self.area_principal;
        let quantidade = if self.carregando {
            1
        } else {
            self.livros_visiveis().len()
        };
        calcular_geometria_com_conceitos(
            principal,
            self.mostrar_retomar(),
            self.erro.is_some(),
            quantidade,
            self.conceitos_visiveis().len(),
        )
    }

    pub fn mostrar(&mut self, ctx: &Context) {
        tema::aplicar_tema(ctx);
        let tela_rect = ctx.screen_rect();
        self.processar_entrada_busca(ctx, tela_rect);

        let texto_busca = if self.busca.is_empty() {
            self.texto_busca_placeholder.clone()
        } else {
            self.busca.clone()
        };
        let breadcrumb: Vec<&str> = self.breadcrumb.iter().map(String::as_str).collect();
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
        }
        self.ultimo_topo = resposta;

        if self.lateral_visivel {
            chrome::desenhar_sidebar_base(ctx, tema::LARGURA_SIDEBAR_PRINCIPAL, |ui| {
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
                self.desenhar_principal(ui, area);
            });

        if self.busca_focada {
            let rect = rect_busca_chrome(tela_rect, self.ultimo_topo.busca);
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::new("bib_foco_busca"),
            ));
            painter.rect_stroke(
                rect.expand(2.0),
                8.0,
                Stroke::new(2.0_f32, ACENTO_PRIMARIO),
                StrokeKind::Outside,
            );
        }
    }

    fn processar_entrada_busca(&mut self, ctx: &Context, tela: Rect) {
        let rect_busca = rect_busca_chrome(tela, self.ultimo_topo.busca);
        let (ctrl_k, clique_busca, clique_fora, eventos) = ctx.input(|entrada| {
            let ctrl_k_estado = entrada.modifiers.ctrl && entrada.key_pressed(Key::K);
            let ctrl_k_evento = entrada.events.iter().any(|evento| {
                matches!(
                    evento,
                    Event::Key {
                        key: Key::K,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.ctrl
                )
            });
            let ctrl_k = ctrl_k_estado || ctrl_k_evento;
            let clicou = entrada.pointer.button_clicked(PointerButton::Primary);
            let posicao = entrada.pointer.interact_pos();
            let dentro = posicao.map_or(false, |pos| rect_busca.contains(pos));
            let clique_busca = clicou && dentro;
            let clique_fora = clicou && !dentro;
            (ctrl_k, clique_busca, clique_fora, entrada.events.clone())
        });

        if clique_fora && !ctrl_k {
            self.busca_focada = false;
        }
        if ctrl_k || clique_busca {
            self.busca_focada = true;
        }

        for evento in eventos {
            match evento {
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    if self.busca_focada || !self.busca.is_empty() {
                        self.busca.clear();
                        self.busca_focada = false;
                    }
                }
                Event::Text(texto) => {
                    if self.busca_focada {
                        self.busca.push_str(&texto);
                    }
                }
                Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    if self.busca_focada {
                        self.busca.pop();
                    }
                }
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => {
                    if self.busca_focada {
                        self.busca_focada = false;
                    }
                }
                _ => {}
            }
        }
    }
    fn desenhar_sidebar(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let painter = ui.painter().clone();
        let x0 = area.left();
        let top = area.top();
        let largura = area.width();

        // Marca Leitura JIT
        let logo_icone = Rect::from_min_size(Pos2::new(x0 + 8.0, top + 1.0), Vec2::splat(16.0));
        desenhar_icone_livro_aberto(&painter, logo_icone, ACENTO_PRIMARIO);
        painter.text(
            Pos2::new(x0 + 8.0 + 16.0 + 8.0, top + 9.0),
            Align2::LEFT_CENTER,
            "Leitura Just-in-Time",
            tema::fonte_ui(13.0),
            TEXTO_PRIMARIO,
        );

        // Navegação principal
        let nav_top = top + 18.0 + 24.0;
        let itens = [
            (FiltroBiblioteca::Todos, "Biblioteca"),
            (FiltroBiblioteca::EmLeitura, "Em leitura"),
            (FiltroBiblioteca::Concluidos, "Concluídos"),
        ];
        let mut mudar_filtro = None;
        for (indice, (filtro, rotulo)) in itens.iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(x0, nav_top + indice as f32 * 36.0),
                Vec2::new(largura, 32.0),
            );
            let resp = ui.interact(rect, Id::new(("bib_filtro", indice)), Sense::click());
            if resp.clicked() {
                mudar_filtro = Some(*filtro);
            }
            let ativo = self.filtro == *filtro;
            if ativo {
                ui.painter().rect_filled(rect, RAIO_BOTAO, ACENTO_FUNDO_SUAVE);
            } else if resp.hovered() {
                ui.painter().rect_filled(rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
            }
            let cor = if ativo {
                ACENTO_TEXTO_ATIVO
            } else if resp.hovered() {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            };
            let icone = Rect::from_min_size(
                Pos2::new(rect.left() + 8.0, rect.center().y - 8.0),
                Vec2::splat(16.0),
            );
            match indice {
                0 => desenhar_icone_biblioteca(&painter, icone, cor),
                1 => desenhar_icone_livro_aberto(&painter, icone, cor),
                _ => desenhar_icone_concluido(&painter, icone, cor),
            }
            painter.text(
                Pos2::new(rect.left() + 8.0 + 16.0 + 8.0, rect.center().y),
                Align2::LEFT_CENTER,
                *rotulo,
                tema::fonte_ui(13.0),
                cor,
            );
            if resp.has_focus() {
                desenhar_anel_foco(&painter, rect);
            }
        }
        if let Some(filtro) = mudar_filtro {
            self.filtro = filtro;
        }

        // Recentes
        let recentes_top = nav_top + 104.0 + 24.0;
        painter.line_segment(
            [
                Pos2::new(x0, recentes_top),
                Pos2::new(x0 + largura, recentes_top),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        painter.text(
            Pos2::new(x0 + 8.0, recentes_top + 8.0 + 8.0),
            Align2::LEFT_CENTER,
            "Recentes",
            tema::fonte_ui(12.0),
            TEXTO_SECUNDARIO,
        );
        let itens_top = recentes_top + 8.0 + 16.0 + 4.0;
        let recentes = self.recentes.clone();
        let carregando = self.carregando;
        let mut acao_recente = None;
        for (posicao, indice_livro) in recentes.iter().enumerate().take(3) {
            let Some(livro) = self.livros.get(*indice_livro) else {
                continue;
            };
            let row = Rect::from_min_size(
                Pos2::new(x0, itens_top + posicao as f32 * 34.0),
                Vec2::new(largura, 30.0),
            );
            let resp = ui.interact(row, Id::new(("bib_recente", posicao)), Sense::click());
            if resp.hovered() {
                painter.rect_filled(row, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
            }
            let cor_titulo = if posicao == 0 || resp.hovered() {
                TEXTO_PRIMARIO
            } else {
                TEXTO_SECUNDARIO
            };
            let pct_texto = format!("{}%", livro.progresso_pct);
            let fonte_pct = tema::fonte_mono(12.0);
            let largura_pct = largura_texto(&painter, &pct_texto, fonte_pct.clone());
            let x_texto = row.left() + 8.0;
            let limite_texto = row.right() - 8.0 - largura_pct - 4.0;
            let fonte_titulo = tema::fonte_ui(13.0);
            let linhas = quebrar_texto(
                &painter,
                &livro.titulo,
                &fonte_titulo,
                (limite_texto - x_texto).max(0.0),
                1,
                true,
            );
            if let Some(linha) = linhas.first() {
                painter.text(
                    Pos2::new(x_texto, row.center().y),
                    Align2::LEFT_CENTER,
                    linha,
                    fonte_titulo,
                    cor_titulo,
                );
            }
            painter.text(
                Pos2::new(row.right() - 8.0, row.center().y),
                Align2::RIGHT_CENTER,
                pct_texto,
                fonte_pct,
                TEXTO_SECUNDARIO,
            );
            if resp.clicked() && !carregando {
                acao_recente = Some(AcaoBiblioteca::AbrirLeitor(livro.slug.clone()));
            }
        }
        if let Some(acao) = acao_recente {
            self.ultima_acao = Some(acao);
        }

        // Rodapé fixo da sidebar
        let footer_top = area.bottom() - 24.0;
        painter.line_segment(
            [
                Pos2::new(x0, footer_top),
                Pos2::new(x0 + largura, footer_top),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        let footer_y = footer_top + 8.0 + 8.0;
        painter.text(
            Pos2::new(x0 + 8.0, footer_y),
            Align2::LEFT_CENTER,
            &self.total_livros_locais,
            tema::fonte_mono(12.0),
            TEXTO_SECUNDARIO,
        );
        painter.text(
            Pos2::new(x0 + largura - 8.0, footer_y),
            Align2::RIGHT_CENTER,
            &self.versao,
            tema::fonte_mono(12.0),
            TEXTO_SECUNDARIO,
        );
    }

    fn desenhar_principal(&mut self, ui: &mut Ui, area: Rect) {
        self.area_principal = area;
        let ctx = ui.ctx().clone();
        let conceitos = self.conceitos_visiveis();
        let quantidade = if self.carregando {
            1
        } else {
            self.livros_visiveis().len()
        };
        let geo = calcular_geometria_com_conceitos(
            area,
            self.mostrar_retomar(),
            self.erro.is_some(),
            quantidade,
            conceitos.len(),
        );
        let mut nova_acao = None;

        desenhar_cabecalho(ui, &ctx, &geo, &mut nova_acao);

        if let (Some(rect), Some(retomar)) = (geo.retomar, &self.retomar) {
            desenhar_retomar(ui, &ctx, rect, retomar, !self.carregando, &mut nova_acao);
        }

        if let Some(rect) = geo.conceitos_cabecalho {
            ui.painter().text(
                Pos2::new(rect.left(), rect.center().y),
                Align2::LEFT_CENTER,
                "Conceitos",
                tema::fonte_ui(12.0),
                TEXTO_SECUNDARIO,
            );
        }
        for (indice, (rect, resultado)) in geo.conceitos.iter().zip(conceitos.iter()).enumerate() {
            desenhar_resultado_conceito(ui, *rect, resultado, indice, &mut nova_acao);
        }

        let carregando = self.carregando;
        let vazio_global = self.livros.is_empty() && !carregando;
        let filtro = self.filtro;
        let busca = self.busca.clone();
        let destaque = self.destaque;
        let erro = self.erro.clone();
        let visiveis: Vec<ItemBiblioteca> = if carregando {
            Vec::new()
        } else {
            self.livros_visiveis().into_iter().cloned().collect()
        };

        let base_scroll = Pos2::new(geo.cabecalho_livros.left(), geo.cabecalho_livros.top());
        let scroll_rect = Rect::from_min_max(
            base_scroll,
            Pos2::new(geo.conteudo.right(), geo.conteudo.bottom()),
        );
        let altura_conteudo =
            (geo.grade.bottom() - geo.cabecalho_livros.top()).max(geo.cabecalho_livros.height());

        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(scroll_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("biblioteca_livros_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let tamanho = Vec2::new(
                            scroll_rect.width().max(0.0),
                            altura_conteudo,
                        );
                        ui.set_min_size(tamanho);
                        let (_, conteudo_rect) = ui.allocate_space(tamanho);
                        let delta = conteudo_rect.min - base_scroll;
                        let deslocar = |rect: Rect| rect.translate(delta);

                        if !vazio_global {
                            let cabecalho = deslocar(geo.cabecalho_livros);
                            ui.painter().text(
                                Pos2::new(cabecalho.left(), cabecalho.center().y),
                                Align2::LEFT_CENTER,
                                "Livros enviados",
                                tema::fonte_ui(12.0),
                                TEXTO_SECUNDARIO,
                            );
                        }

                        if let (Some(rect), Some(mensagem)) =
                            (geo.faixa_erro, erro.as_deref())
                        {
                            desenhar_faixa_erro(ui, deslocar(rect), mensagem);
                        }

                        if carregando {
                            if let Some(&card) = geo.cards.first() {
                                desenhar_skeleton(ui, deslocar(card));
                            }
                        } else if vazio_global {
                            let origem = deslocar(geo.cabecalho_livros);
                            desenhar_estado_vazio(
                                &ui.painter().clone(),
                                origem.left(),
                                origem.top(),
                                "Nenhum livro enviado ainda",
                                "Adicione um PDF ou EPUB em livros/ ou relatorios/ para começar.",
                            );
                        } else if visiveis.is_empty() {
                            let grade = deslocar(geo.grade);
                            let (titulo, subtitulo) = mensagem_filtro_vazio(filtro, &busca);
                            desenhar_estado_vazio(
                                &ui.painter().clone(),
                                grade.left(),
                                grade.top(),
                                &titulo,
                                &subtitulo,
                            );
                        } else {
                            for (posicao, item) in visiveis.iter().enumerate() {
                                if let Some(&card) = geo.cards.get(posicao) {
                                    let forcado = destaque == Some(posicao);
                                    desenhar_card(
                                        ui,
                                        &ctx,
                                        deslocar(card),
                                        item,
                                        forcado,
                                        posicao,
                                        &mut nova_acao,
                                    );
                                }
                            }
                        }
                    });
            },
        );

        if carregando {
            if let Some(acao) = nova_acao {
                self.ultima_acao = Some(acao);
            }
            return;
        }

        if vazio_global {
            if let Some(acao) = nova_acao {
                self.ultima_acao = Some(acao);
            }
            return;
        }

        if let Some(acao) = nova_acao {
            self.ultima_acao = Some(acao);
        }
    }
}

fn pagina_pdf_do_conceito(pagina_pdf: Option<u32>, paginas: &str) -> Option<u32> {
    if pagina_pdf.is_some() {
        return pagina_pdf;
    }
    let mut digitos = String::new();
    for caractere in paginas.chars() {
        if caractere.is_ascii_digit() {
            digitos.push(caractere);
        } else if !digitos.is_empty() {
            break;
        }
    }
    digitos
        .parse::<u32>()
        .ok()
        .filter(|pagina| *pagina > 0)
}

fn desenhar_resultado_conceito(
    ui: &mut Ui,
    rect: Rect,
    resultado: &ResultadoBuscaRapida,
    indice: usize,
    acao: &mut Option<AcaoBiblioteca>,
) {
    let ResultadoBuscaRapida::Conceito {
        slug_livro,
        titulo_livro,
        conceito,
        paginas,
        pagina_pdf,
    } = resultado
    else {
        return;
    };
    let resp = ui.interact(
        rect,
        Id::new(("bib_conceito_resultado", indice)),
        Sense::click(),
    );
    let painter = ui.painter().clone();
    let fundo = if resp.hovered() {
        FUNDO_VIEWPORT_PDF
    } else {
        FUNDO_FOLHA
    };
    let borda = if resp.hovered() {
        ACENTO_PRIMARIO
    } else {
        DIVISORIA
    };
    painter.rect_filled(rect, RAIO_CARD, fundo);
    painter.rect_stroke(
        rect,
        RAIO_CARD,
        Stroke::new(1.0_f32, borda),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        desenhar_anel_foco(&painter, rect);
    }
    let x = rect.left() + 16.0;
    let conceito_limpo = limpar_texto_biblioteca(conceito);
    painter.text(
        Pos2::new(x, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        conceito_limpo,
        tema::fonte_ui(14.0),
        TEXTO_PRIMARIO,
    );
    let titulo_livro_limpo = limpar_texto_biblioteca(titulo_livro);
    let paginas_limpo = limpar_texto_biblioteca(paginas);
    let meta = if paginas_limpo.trim().is_empty() {
        titulo_livro_limpo
    } else {
        format!("{} · {}", titulo_livro_limpo, paginas_limpo.trim())
    };
    painter.text(
        Pos2::new(x, rect.top() + 34.0),
        Align2::LEFT_CENTER,
        meta,
        tema::fonte_ui(12.0),
        TEXTO_SECUNDARIO,
    );
    let destino = pagina_pdf_do_conceito(*pagina_pdf, paginas);
    let rotulo = destino
        .map(|pagina| format!("Abrir p. {pagina} no PDF"))
        .unwrap_or_else(|| "Abrir no livro".to_string());
    painter.text(
        Pos2::new(rect.right() - 16.0, rect.center().y),
        Align2::RIGHT_CENTER,
        rotulo,
        tema::fonte_mono(12.0),
        if resp.hovered() {
            ACENTO_HOVER
        } else {
            ACENTO_PRIMARIO
        },
    );
    if resp.clicked() {
        *acao = Some(AcaoBiblioteca::AbrirConceito {
            slug: slug_livro.clone(),
            pagina_pdf: destino,
        });
    }
}

fn mensagem_filtro_vazio(filtro: FiltroBiblioteca, busca: &str) -> (String, String) {
    if !busca.trim().is_empty() {
        (
            format!("Nenhum livro encontrado para “{}”", busca.trim()),
            "Tente outro termo ou limpe a busca com Esc.".to_string(),
        )
    } else {
        match filtro {
            FiltroBiblioteca::EmLeitura => (
                "Nenhum livro em leitura".to_string(),
                "Abra um livro para acompanhar o progresso aqui.".to_string(),
            ),
            FiltroBiblioteca::Concluidos => (
                "Nenhum livro concluído".to_string(),
                "Termine uma leitura para vê-la nesta lista.".to_string(),
            ),
            FiltroBiblioteca::Todos => (
                "Nenhum livro encontrado".to_string(),
                String::new(),
            ),
        }
    }
}

fn rect_busca_chrome(tela: Rect, real: Option<Rect>) -> Rect {
    if let Some(rect) = real {
        return rect;
    }
    let limite = tela.right() - 16.0;
    let minimo = tela.left() + 118.0;
    let largura = LARGURA_BUSCA.min((limite - minimo).max(0.0));
    Rect::from_min_size(
        Pos2::new(limite - largura, tela.top() + 6.0),
        Vec2::new(largura, 28.0),
    )
}

fn largura_texto(painter: &Painter, texto: &str, fonte: FontId) -> f32 {
    painter
        .layout_no_wrap(texto.to_owned(), fonte, Color32::PLACEHOLDER)
        .size()
        .x
}

fn quebrar_texto(
    painter: &Painter,
    texto: &str,
    fonte: &FontId,
    largura_max: f32,
    max_linhas: usize,
    reticencias: bool,
) -> Vec<String> {
    if largura_max <= 0.0 || max_linhas == 0 {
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
        if largura <= largura_max {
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
        // Mantém o texto inteiro quando coube no limite de linhas.
    }
    linhas
}

fn desenhar_anel_foco(painter: &Painter, rect: Rect) {
    painter.rect_stroke(
        rect.expand(2.0),
        RAIO_BOTAO + 2.0,
        Stroke::new(2.0_f32, ACENTO_PRIMARIO),
        StrokeKind::Outside,
    );
}

fn desenhar_cabecalho(
    ui: &mut Ui,
    ctx: &Context,
    geo: &GeometriaBiblioteca,
    acao: &mut Option<AcaoBiblioteca>,
) {
    let painter = ui.painter().clone();
    painter.text(
        Pos2::new(geo.cabecalho.left(), geo.cabecalho.center().y),
        Align2::LEFT_CENTER,
        "Biblioteca",
        tema::fonte_editorial_para(ctx, 28.0),
        TEXTO_PRIMARIO,
    );

    let fonte = tema::fonte_ui(13.0);
    let rotulo = "Adicionar livro";
    let largura = 16.0 + 16.0 + 4.0 + largura_texto(&painter, rotulo, fonte.clone()) + 16.0;
    let rect = Rect::from_min_size(
        Pos2::new(geo.cabecalho.right() - largura, geo.cabecalho.center().y - 16.0),
        Vec2::new(largura, 32.0),
    );
    let resp = ui.interact(rect, Id::new("bib_adicionar_livro"), Sense::click());
    if resp.clicked() {
        *acao = Some(AcaoBiblioteca::AdicionarLivro);
    }
    let fundo = if resp.hovered() {
        ACENTO_HOVER
    } else {
        ACENTO_PRIMARIO
    };
    painter.rect_filled(rect, RAIO_BOTAO, fundo);
    desenhar_icone_mais(
        &painter,
        Rect::from_min_size(
            Pos2::new(rect.left() + 16.0, rect.center().y - 8.0),
            Vec2::splat(16.0),
        ),
        FUNDO_FOLHA,
    );
    painter.text(
        Pos2::new(rect.left() + 16.0 + 16.0 + 4.0, rect.center().y),
        Align2::LEFT_CENTER,
        rotulo,
        fonte,
        FUNDO_FOLHA,
    );
    if resp.has_focus() {
        desenhar_anel_foco(&painter, rect);
    }
}

fn desenhar_retomar(
    ui: &mut Ui,
    ctx: &Context,
    rect: Rect,
    retomar: &ResumoRetomar,
    permitir_acao: bool,
    acao: &mut Option<AcaoBiblioteca>,
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, RAIO_CARD, FUNDO_CHROME);
    let x = rect.left() + 24.0;
    painter.text(
        Pos2::new(x, rect.top() + 16.0 + 8.0),
        Align2::LEFT_CENTER,
        &retomar.rotulo,
        tema::fonte_ui(12.0),
        TEXTO_SECUNDARIO,
    );

    let centro_linha = rect.top() + 16.0 + 16.0 + 4.0 + 12.0;
    let mut cursor_x = x;
    let fonte_titulo = tema::fonte_editorial_para(ctx, 18.0);
    let largura_titulo = largura_texto(&painter, &retomar.titulo, fonte_titulo.clone());
    painter.text(
        Pos2::new(cursor_x, centro_linha),
        Align2::LEFT_CENTER,
        &retomar.titulo,
        fonte_titulo,
        TEXTO_PRIMARIO,
    );
    cursor_x += largura_titulo + 16.0;

    let fonte_capitulo = tema::fonte_ui(13.0);
    let largura_capitulo = largura_texto(&painter, &retomar.capitulo, fonte_capitulo.clone());
    painter.text(
        Pos2::new(cursor_x, centro_linha),
        Align2::LEFT_CENTER,
        &retomar.capitulo,
        fonte_capitulo,
        TEXTO_SECUNDARIO,
    );
    cursor_x += largura_capitulo + 16.0;

    let fonte_pill = tema::fonte_mono(12.0);
    let largura_pill = largura_texto(&painter, &retomar.pill_pagina, fonte_pill.clone()) + 16.0;
    let pill = Rect::from_center_size(
        Pos2::new(cursor_x + largura_pill / 2.0, centro_linha),
        Vec2::new(largura_pill, 20.0),
    );
    painter.rect_filled(pill, 4.0, ACENTO_FUNDO_SUAVE);
    painter.text(
        pill.center(),
        Align2::CENTER_CENTER,
        &retomar.pill_pagina,
        fonte_pill,
        ACENTO_TEXTO_ATIVO,
    );

    let fonte_botao = tema::fonte_ui(13.0);
    let largura_botao =
        16.0 + 16.0 + 4.0 + largura_texto(&painter, &retomar.acao, fonte_botao.clone()) + 16.0;
    let botao = Rect::from_min_size(
        Pos2::new(
            rect.right() - 24.0 - largura_botao,
            rect.center().y - 16.0,
        ),
        Vec2::new(largura_botao, 32.0),
    );
    let resp = ui.interact(botao, Id::new("bib_retomar_abrir"), Sense::click());
    if resp.clicked() && permitir_acao {
        *acao = Some(AcaoBiblioteca::AbrirLeitor(retomar.slug.clone()));
    }
    let fundo = if resp.hovered() {
        FUNDO_VIEWPORT_PDF
    } else {
        FUNDO_PRINCIPAL
    };
    painter.rect_filled(botao, RAIO_BOTAO, fundo);
    painter.rect_stroke(
        botao,
        RAIO_BOTAO,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    desenhar_icone_livro_aberto(
        &painter,
        Rect::from_min_size(
            Pos2::new(botao.left() + 16.0, botao.center().y - 8.0),
            Vec2::splat(16.0),
        ),
        TEXTO_PRIMARIO,
    );
    painter.text(
        Pos2::new(botao.left() + 16.0 + 16.0 + 4.0, botao.center().y),
        Align2::LEFT_CENTER,
        &retomar.acao,
        fonte_botao,
        TEXTO_PRIMARIO,
    );
    if resp.has_focus() {
        desenhar_anel_foco(&painter, botao);
    }
}

fn desenhar_faixa_erro(ui: &mut Ui, rect: Rect, mensagem: &str) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, RAIO_BOTAO, ACENTO_FUNDO_SUAVE);
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect.shrink(8.0)));
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        mensagem,
        tema::fonte_ui(13.0),
        ACENTO_TEXTO_ATIVO,
    );
}

fn desenhar_skeleton(ui: &mut Ui, card: Rect) {
    let painter = ui.painter().clone();
    painter.rect_filled(card, RAIO_CARD, FUNDO_FOLHA);
    painter.rect_stroke(
        card,
        RAIO_CARD,
        Stroke::new(1.0_f32, DIVISORIA),
        StrokeKind::Inside,
    );
    let px = card.left() + 16.0;
    let largura = card.width() - 32.0;
    let capa = Rect::from_min_size(
        Pos2::new(px, card.top() + 16.0),
        Vec2::new(largura, (largura * 0.75).min(ALTURA_CAPA_MAX)),
    );
    painter.rect_filled(capa, 4.0, FUNDO_VIEWPORT_PDF);
    let barra1 = Rect::from_min_size(
        Pos2::new(px, capa.bottom() + 16.0),
        Vec2::new(largura * 0.72, 10.0),
    );
    painter.rect_filled(barra1, 3.0, FUNDO_VIEWPORT_PDF);
    let barra2 = Rect::from_min_size(
        Pos2::new(px, barra1.bottom() + 8.0),
        Vec2::new(largura * 0.5, 10.0),
    );
    painter.rect_filled(barra2, 3.0, FUNDO_VIEWPORT_PDF);
}

fn desenhar_estado_vazio(
    painter: &Painter,
    x: f32,
    y: f32,
    titulo: &str,
    subtitulo: &str,
) {
    painter.text(
        Pos2::new(x, y + 11.0),
        Align2::LEFT_CENTER,
        titulo,
        tema::fonte_ui(15.0),
        TEXTO_PRIMARIO,
    );
    if !subtitulo.is_empty() {
        painter.text(
            Pos2::new(x, y + 36.0),
            Align2::LEFT_CENTER,
            subtitulo,
            tema::fonte_ui(13.0),
            TEXTO_SECUNDARIO,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn desenhar_card(
    ui: &mut Ui,
    ctx: &Context,
    base: Rect,
    item: &ItemBiblioteca,
    forcado: bool,
    indice: usize,
    acao: &mut Option<AcaoBiblioteca>,
) {
    let resp = ui.interact(base, Id::new(("bib_card", indice)), Sense::click());
    if resp.contains_pointer() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let destacado = forcado || resp.contains_pointer() || resp.has_focus();
    let rect = if destacado {
        base.translate(Vec2::new(0.0, -4.0))
    } else {
        base
    };
    let painter = ui.painter().clone();

    if destacado {
        for (expansao, deslocamento, alpha) in
            [(6.0_f32, 6.0_f32, 4_u8), (3.0, 4.0, 6), (1.0, 2.0, 8)]
        {
            painter.rect_filled(
                rect.translate(Vec2::new(0.0, deslocamento)).expand(expansao),
                RAIO_CARD + expansao,
                Color32::from_rgba_unmultiplied(28, 25, 23, alpha),
            );
        }
    }

    painter.rect_filled(rect, RAIO_CARD, FUNDO_FOLHA);
    let cor_borda = if destacado { ACENTO_PRIMARIO } else { DIVISORIA };
    painter.rect_stroke(
        rect,
        RAIO_CARD,
        Stroke::new(1.0_f32, cor_borda),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            RAIO_CARD + 2.0,
            Stroke::new(2.0_f32, ACENTO_PRIMARIO),
            StrokeKind::Outside,
        );
    }

    let px = rect.left() + 16.0;
    let largura = rect.width() - 32.0;
    let capa = Rect::from_min_size(
        Pos2::new(px, rect.top() + 16.0),
        Vec2::new(largura, (largura * 0.75).min(ALTURA_CAPA_MAX)),
    );
    painter.rect_filled(capa, 4.0, item.capa_cor);
    painter.rect_filled(
        Rect::from_min_size(capa.min, Vec2::new(10.0, capa.height())),
        CornerRadius {
            nw: 4,
            ne: 0,
            sw: 4,
            se: 0,
        },
        item.capa_lombada,
    );

    let icone = Rect::from_min_size(
        Pos2::new(capa.left() + 18.0, capa.top() + 8.0),
        Vec2::splat(16.0),
    );
    desenhar_icone_capa(&painter, item.icone, icone, FUNDO_FOLHA);
    if item.marcador {
        let marcador = Rect::from_min_size(
            Pos2::new(capa.right() - 8.0 - 16.0, capa.top() + 8.0),
            Vec2::splat(16.0),
        );
        desenhar_icone_marcador(&painter, marcador, FUNDO_FOLHA);
    }

    let fonte_capa = tema::fonte_editorial_para(ctx, 18.0);
    let linhas_capa = quebrar_texto(
        &painter,
        &item.capa_titulo,
        &fonte_capa,
        largura - 10.0 - 16.0,
        3,
        true,
    );
    let bloco_capa = linhas_capa.len() as f32 * LINHA_CAPA;
    let capa_topo = capa.bottom() - 8.0 - bloco_capa;
    for (linha_idx, linha) in linhas_capa.iter().enumerate() {
        painter.text(
            Pos2::new(
                capa.left() + 18.0,
                capa_topo + linha_idx as f32 * LINHA_CAPA + LINHA_CAPA / 2.0,
            ),
            Align2::LEFT_CENTER,
            linha,
            fonte_capa.clone(),
            FUNDO_FOLHA,
        );
    }

    let mut y = capa.bottom() + 8.0;
    let fonte_titulo = tema::fonte_ui(14.0);
    let linhas_titulo = quebrar_texto(&painter, &item.titulo, &fonte_titulo, largura, 2, true);
    for (linha_idx, linha) in linhas_titulo.iter().enumerate() {
        painter.text(
            Pos2::new(
                px,
                y + linha_idx as f32 * LINHA_TITULO_CARD + LINHA_TITULO_CARD / 2.0,
            ),
            Align2::LEFT_CENTER,
            linha,
            fonte_titulo.clone(),
            TEXTO_PRIMARIO,
        );
    }
    y += linhas_titulo.len() as f32 * LINHA_TITULO_CARD + 4.0;

    let fonte_meta = tema::fonte_ui(13.0);
    let linhas_autor = quebrar_texto(&painter, &item.autores, &fonte_meta, largura, 1, true);
    for (linha_idx, linha) in linhas_autor.iter().enumerate() {
        painter.text(
            Pos2::new(
                px,
                y + linha_idx as f32 * LINHA_TEXTO_CARD + LINHA_TEXTO_CARD / 2.0,
            ),
            Align2::LEFT_CENTER,
            linha,
            fonte_meta.clone(),
            TEXTO_SECUNDARIO,
        );
    }
    y += LINHA_TEXTO_CARD + 4.0 + 4.0;

    let linhas_objetivo = quebrar_texto(&painter, &item.objetivo, &fonte_meta, largura, 2, true);
    for (linha_idx, linha) in linhas_objetivo.iter().enumerate() {
        painter.text(
            Pos2::new(
                px,
                y + linha_idx as f32 * LINHA_TEXTO_CARD + LINHA_TEXTO_CARD / 2.0,
            ),
            Align2::LEFT_CENTER,
            linha,
            fonte_meta.clone(),
            TEXTO_SECUNDARIO,
        );
    }

    let actions_top = rect.bottom() - 16.0 - 20.0;
    let prioridades_top = actions_top - 8.0 - 16.0;
    let progresso_top = prioridades_top - 8.0 - 4.0;
    let formato_top = progresso_top - 8.0 - 14.0;
    let formato_y = formato_top + 7.0;

    let cor_formato = if item.pdf_ausente {
        TEXTO_DISCRETO
    } else {
        TEXTO_SECUNDARIO
    };
    desenhar_icone_pdf(
        &painter,
        Rect::from_min_size(Pos2::new(px, formato_y - 7.0), Vec2::splat(14.0)),
        cor_formato,
    );
    painter.text(
        Pos2::new(px + 14.0 + 4.0, formato_y),
        Align2::LEFT_CENTER,
        &item.formato,
        tema::fonte_mono(12.0),
        cor_formato,
    );
    painter.text(
        Pos2::new(px + largura, formato_y),
        Align2::RIGHT_CENTER,
        format!("{}%", item.progresso_pct),
        tema::fonte_mono(12.0),
        TEXTO_SECUNDARIO,
    );

    let barra_rect = Rect::from_min_size(Pos2::new(px, progresso_top), Vec2::new(largura, 4.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(barra_rect), |ui| {
        componentes::barra_progresso(ui, largura, item.progresso_pct);
    });

    desenhar_prioridades(&painter, px, largura, prioridades_top, &item.prioridades);

    let mut acao_acoes = None;
    desenhar_acoes_card(
        ui,
        &painter,
        px,
        largura,
        actions_top,
        base,
        item,
        indice,
        &mut acao_acoes,
    );
    if let Some(acao_das_acoes) = acao_acoes {
        *acao = Some(acao_das_acoes);
    } else if resp.clicked() {
        *acao = Some(AcaoBiblioteca::AbrirLeitor(item.slug.clone()));
    }
}

fn desenhar_prioridades(
    painter: &Painter,
    x: f32,
    largura: f32,
    topo: f32,
    prioridades: &PrioridadesLivro,
) {
    let fonte = tema::fonte_ui(11.0);
    let grupos = [
        (
            Prioridade::LerNoOriginal,
            format!("{} Original", prioridades.original),
        ),
        (
            Prioridade::SoRelatorio,
            format!("{} Relatório", prioridades.relatorio),
        ),
        (
            Prioridade::Referencia,
            format!("{} Referência", prioridades.referencia),
        ),
    ];
    let larguras: Vec<f32> = grupos
        .iter()
        .map(|(_, texto)| 8.0 + 4.0 + largura_texto(painter, texto, fonte.clone()))
        .collect();
    let x0 = x;
    let x2 = x + largura - larguras[2];
    let x1 = (x0 + larguras[0] + x2) / 2.0 - larguras[1] / 2.0;
    let centro_y = topo + 8.0;
    for ((prioridade, texto), (xi, _)) in grupos
        .iter()
        .zip([x0, x1, x2].iter().zip(larguras.iter()))
    {
        let cor = componentes::cor_prioridade(prioridade);
        painter.circle_filled(Pos2::new(xi + 4.0, centro_y), 4.0, cor);
        painter.text(
            Pos2::new(xi + 12.0, centro_y),
            Align2::LEFT_CENTER,
            texto,
            fonte.clone(),
            TEXTO_SECUNDARIO,
        );
    }
}

fn desenhar_acoes_card(
    ui: &mut Ui,
    painter: &Painter,
    px: f32,
    largura: f32,
    actions_top: f32,
    base: Rect,
    item: &ItemBiblioteca,
    indice: usize,
    acao: &mut Option<AcaoBiblioteca>,
) {
    let centro_y = actions_top + 4.0 + 8.0;
    let centro_y_base = base.bottom() - 16.0 - 20.0 + 4.0 + 8.0;
    let fonte = tema::fonte_ui(12.0);

    let rotulo_abrir = "Abrir leitor";
    let largura_abrir = 16.0 + 4.0 + largura_texto(painter, rotulo_abrir, fonte.clone());
    let area_abrir = Rect::from_min_size(
        Pos2::new(px - 2.0, centro_y_base - 14.0),
        Vec2::new(largura_abrir + 8.0, 24.0),
    );
    let resp_abrir = ui.interact(area_abrir, Id::new(("bib_acao_abrir", indice)), Sense::click());
    if resp_abrir.contains_pointer() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp_abrir.clicked() {
        *acao = Some(AcaoBiblioteca::AbrirLeitor(item.slug.clone()));
    }
    let cor_abrir = if resp_abrir.hovered() {
        ACENTO_HOVER
    } else {
        ACENTO_PRIMARIO
    };
    desenhar_icone_livro_aberto(
        painter,
        Rect::from_min_size(Pos2::new(px, centro_y - 8.0), Vec2::splat(16.0)),
        cor_abrir,
    );
    painter.text(
        Pos2::new(px + 16.0 + 4.0, centro_y),
        Align2::LEFT_CENTER,
        rotulo_abrir,
        fonte.clone(),
        cor_abrir,
    );

    let rotulo_mapa = if item.tem_mapa { "Mapa" } else { "Criar mapa" };
    let largura_mapa = 16.0 + 4.0 + largura_texto(painter, rotulo_mapa, fonte.clone());
    let mapa_x = px + largura - largura_mapa;
    let area_mapa = Rect::from_min_size(
        Pos2::new(mapa_x - 4.0, centro_y_base - 14.0),
        Vec2::new(largura_mapa + 8.0, 24.0),
    );
    let resp_mapa = ui.interact(area_mapa, Id::new(("bib_acao_mapa", indice)), Sense::click());
    if resp_mapa.contains_pointer() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp_mapa.clicked() {
        *acao = Some(if item.tem_mapa {
            AcaoBiblioteca::AbrirMapa(item.slug.clone())
        } else {
            AcaoBiblioteca::CriarMapa(item.slug.clone())
        });
    }
    let cor_mapa = if resp_mapa.hovered() {
        TEXTO_PRIMARIO
    } else {
        TEXTO_SECUNDARIO
    };
    desenhar_icone_mapa(
        painter,
        Rect::from_min_size(Pos2::new(mapa_x, centro_y - 8.0), Vec2::splat(16.0)),
        cor_mapa,
    );
    painter.text(
        Pos2::new(mapa_x + 16.0 + 4.0, centro_y),
        Align2::LEFT_CENTER,
        rotulo_mapa,
        fonte,
        cor_mapa,
    );
}

fn ponto_icone(origem: Pos2, tamanho: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(
        origem.x + x * tamanho / 24.0,
        origem.y + y * tamanho / 24.0,
    )
}

fn linha_icone(
    painter: &Painter,
    origem: Pos2,
    tamanho: f32,
    pontos: &[(f32, f32)],
    cor: Color32,
) {
    let pontos: Vec<Pos2> = pontos
        .iter()
        .map(|&(x, y)| ponto_icone(origem, tamanho, x, y))
        .collect();
    let espessura = (1.5_f32 * tamanho / 24.0).max(1.0);
    painter.add(Shape::line(pontos, Stroke::new(espessura, cor)));
}

fn linha_fechada_icone(
    painter: &Painter,
    origem: Pos2,
    tamanho: f32,
    pontos: &[(f32, f32)],
    cor: Color32,
) {
    let pontos: Vec<Pos2> = pontos
        .iter()
        .map(|&(x, y)| ponto_icone(origem, tamanho, x, y))
        .collect();
    let espessura = (1.5_f32 * tamanho / 24.0).max(1.0);
    painter.add(Shape::closed_line(pontos, Stroke::new(espessura, cor)));
}

fn circulo_icone(
    painter: &Painter,
    origem: Pos2,
    tamanho: f32,
    cx: f32,
    cy: f32,
    r: f32,
    cor: Color32,
) {
    let espessura = (1.5_f32 * tamanho / 24.0).max(1.0);
    painter.circle_stroke(
        ponto_icone(origem, tamanho, cx, cy),
        r * tamanho / 24.0,
        Stroke::new(espessura, cor),
    );
}

fn retangulo_icone(
    painter: &Painter,
    origem: Pos2,
    tamanho: f32,
    x: f32,
    y: f32,
    largura: f32,
    altura: f32,
    cor: Color32,
) {
    let min = ponto_icone(origem, tamanho, x, y);
    let rect = Rect::from_min_size(
        min,
        Vec2::new(
            largura * tamanho / 24.0,
            altura * tamanho / 24.0,
        ),
    );
    let espessura = (1.5_f32 * tamanho / 24.0).max(1.0);
    painter.rect_stroke(
        rect,
        1.5,
        Stroke::new(espessura, cor),
        StrokeKind::Inside,
    );
}

fn elipse_icone(
    painter: &Painter,
    origem: Pos2,
    tamanho: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    inicio: f32,
    fim: f32,
    cor: Color32,
) {
    let passos = 16;
    let pontos: Vec<Pos2> = (0..=passos)
        .map(|passo| {
            let angulo = inicio + (fim - inicio) * passo as f32 / passos as f32;
            ponto_icone(
                origem,
                tamanho,
                cx + rx * angulo.cos(),
                cy + ry * angulo.sin(),
            )
        })
        .collect();
    let espessura = (1.5_f32 * tamanho / 24.0).max(1.0);
    painter.add(Shape::line(pontos, Stroke::new(espessura, cor)));
}

fn desenhar_icone_livro_aberto(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(
        painter,
        o,
        t,
        &[
            (2.0, 3.0),
            (8.0, 3.0),
            (11.0, 5.0),
            (12.0, 7.0),
            (12.0, 21.0),
            (10.0, 19.0),
            (7.0, 18.0),
            (2.0, 18.0),
            (2.0, 3.0),
        ],
        cor,
    );
    linha_icone(
        painter,
        o,
        t,
        &[
            (22.0, 3.0),
            (16.0, 3.0),
            (13.0, 5.0),
            (12.0, 7.0),
            (12.0, 21.0),
            (14.0, 19.0),
            (17.0, 18.0),
            (22.0, 18.0),
            (22.0, 3.0),
        ],
        cor,
    );
}

fn desenhar_icone_biblioteca(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(16.0, 6.0), (20.0, 20.0)], cor);
    linha_icone(painter, o, t, &[(12.0, 6.0), (12.0, 20.0)], cor);
    linha_icone(painter, o, t, &[(8.0, 8.0), (8.0, 20.0)], cor);
    linha_icone(painter, o, t, &[(4.0, 4.0), (4.0, 20.0)], cor);
}

fn desenhar_icone_concluido(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    circulo_icone(painter, o, t, 12.0, 12.0, 9.0, cor);
    linha_icone(
        painter,
        o,
        t,
        &[(9.0, 12.0), (11.0, 14.0), (15.0, 10.0)],
        cor,
    );
}

fn desenhar_icone_mais(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(5.0, 12.0), (19.0, 12.0)], cor);
    linha_icone(painter, o, t, &[(12.0, 5.0), (12.0, 19.0)], cor);
}

fn desenhar_icone_mapa(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_fechada_icone(
        painter,
        o,
        t,
        &[
            (3.0, 6.0),
            (9.0, 3.0),
            (15.0, 6.0),
            (21.0, 3.0),
            (21.0, 18.0),
            (15.0, 21.0),
            (9.0, 18.0),
            (3.0, 21.0),
        ],
        cor,
    );
    linha_icone(painter, o, t, &[(9.0, 3.0), (9.0, 18.0)], cor);
    linha_icone(painter, o, t, &[(15.0, 6.0), (15.0, 21.0)], cor);
}

fn desenhar_icone_pdf(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_fechada_icone(
        painter,
        o,
        t,
        &[
            (14.5, 2.0),
            (6.0, 2.0),
            (4.0, 4.0),
            (4.0, 20.0),
            (20.0, 20.0),
            (20.0, 7.5),
        ],
        cor,
    );
    linha_icone(
        painter,
        o,
        t,
        &[(14.0, 2.0), (14.0, 8.0), (20.0, 8.0)],
        cor,
    );
}

fn desenhar_icone_marcador(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_fechada_icone(
        painter,
        o,
        t,
        &[
            (19.0, 21.0),
            (12.0, 17.0),
            (5.0, 21.0),
            (5.0, 5.0),
            (7.0, 3.0),
            (17.0, 3.0),
            (19.0, 5.0),
        ],
        cor,
    );
}

fn desenhar_icone_capa(painter: &Painter, icone: IconeCapa, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    match icone {
        IconeCapa::Arquitetura => {
            linha_icone(painter, o, t, &[(3.0, 22.0), (21.0, 22.0)], cor);
            for x in [6.0, 10.0, 14.0, 18.0] {
                linha_icone(painter, o, t, &[(x, 18.0), (x, 11.0)], cor);
            }
            linha_fechada_icone(painter, o, t, &[(12.0, 2.0), (3.0, 7.0), (21.0, 7.0)], cor);
        }
        IconeCapa::Produto => {
            circulo_icone(painter, o, t, 12.0, 12.0, 9.0, cor);
            linha_fechada_icone(
                painter,
                o,
                t,
                &[
                    (16.24, 7.76),
                    (14.12, 14.12),
                    (7.76, 16.24),
                    (9.88, 9.88),
                ],
                cor,
            );
        }
        IconeCapa::Dados => {
            elipse_icone(
                painter,
                o,
                t,
                12.0,
                5.0,
                9.0,
                3.0,
                0.0,
                std::f32::consts::TAU,
                cor,
            );
            linha_icone(painter, o, t, &[(3.0, 5.0), (3.0, 19.0)], cor);
            linha_icone(painter, o, t, &[(21.0, 5.0), (21.0, 19.0)], cor);
            elipse_icone(
                painter,
                o,
                t,
                12.0,
                12.0,
                9.0,
                3.0,
                0.0,
                std::f32::consts::PI,
                cor,
            );
            elipse_icone(
                painter,
                o,
                t,
                12.0,
                19.0,
                9.0,
                3.0,
                0.0,
                std::f32::consts::PI,
                cor,
            );
        }
        IconeCapa::Microservicos => {
            retangulo_icone(painter, o, t, 3.0, 3.0, 7.0, 7.0, cor);
            retangulo_icone(painter, o, t, 14.0, 3.0, 7.0, 7.0, cor);
            retangulo_icone(painter, o, t, 14.0, 14.0, 7.0, 7.0, cor);
            linha_icone(painter, o, t, &[(10.0, 6.5), (14.0, 6.5)], cor);
            linha_icone(painter, o, t, &[(17.5, 10.0), (17.5, 14.0)], cor);
        }
    }
}
