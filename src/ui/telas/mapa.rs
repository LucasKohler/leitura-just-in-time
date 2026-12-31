use egui::{
    Align2, Color32, Context, Event, FontId, Id, Key, Painter, PointerButton, Pos2, Rect, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::biblioteca::ResumoLivro;
use crate::modelos::{CapituloMapa, MapaLivro, Prioridade};
pub use crate::paginas::DestinoConceito;
use crate::paginas::{
    capitulos_do_mapa, converter_pagina, destinos_do_conceito, rotulo_intervalo, PaginasDisponiveis,
};
use crate::parsers::mapa::separar_lista_numerada;
use crate::parsers::sanitizar_markdown;
use crate::ui::chrome::{self, ConfigChrome};
use crate::ui::componentes;
use crate::ui::fixtures;
use crate::ui::tema::{
    self, ACENTO_FUNDO_SUAVE, ACENTO_HOVER, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO,
    ALTURA_BOTAO_PRIMARIO, ALTURA_CHROME, DIAMETRO_PONTO_PRIORIDADE, DIVISORIA, FUNDO_CHROME,
    FUNDO_FOLHA, FUNDO_PRINCIPAL, FUNDO_VIEWPORT_PDF, LARGURA_SIDEBAR_PRINCIPAL, RAIO_BOTAO,
    TEXTO_DISCRETO, TEXTO_PRIMARIO, TEXTO_SECUNDARIO,
};

pub const LARGURA_BUSCA_SUPERIOR: f32 = 288.0;
pub const PADDING_CONTEUDO_X: f32 = 32.0;
pub const PADDING_CONTEUDO_Y: f32 = 24.0;
pub const ALTURA_LINHA_TABELA: f32 = 48.0;
pub const ALTURA_ITEM_CONCEITO: f32 = 42.0;
pub const ALTURA_BUSCA_CONCEITO: f32 = 32.0;
pub const ALTURA_CABECALHO_TABELA: f32 = 32.0;
pub const PROPORCAO_PAINEL_CONCEITOS: f32 = 0.68;

const LARGURA_TESE_MAX: f32 = 560.0;
const ESPACO_LINHA_TEXTO: f32 = 22.0;
const TESE_MAX_LINHAS: usize = 6;
const ALTURA_TOGGLE_TESE: f32 = 22.0;
const ESPACO_ENTRE_LINHAS_TABELA: f32 = 1.0;
const ALTURA_CHIP_DESTINO: f32 = 20.0;
const GAP_CHIP_DESTINO: f32 = 6.0;
const LARGURA_MIN_NOME_CONCEITO: f32 = 96.0;
const ALTURA_NOME_CONCEITO_EMPILHADO: f32 = 18.0;
const PADDING_CIMA_CHIPS: f32 = 3.0;
const ESPACO_CHIPS_VERTICAL: f32 = 4.0;
const PADDING_BAIXO_CHIPS: f32 = 4.0;
const ID_BUSCA_CONCEITO: &str = "mapa_busca_conceito";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemConceitoMapa {
    pub conceito: String,
    pub destinos: Vec<DestinoConceito>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemCapituloMapa {
    pub numero: u32,
    pub rotulo: String,
    pub titulo: String,
    pub prioridade: Prioridade,
    pub prioridade_rotulo: String,
    pub paginas_inicio: u32,
    pub paginas_fim: u32,
    pub paginas_label: String,
    pub estado: String,
    pub relatorio_pronto: bool,
    pub pagina_pdf: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoPrioridadeMapa {
    pub prioridade: Prioridade,
    pub rotulo: String,
    pub quantidade: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoMapa {
    AbrirLeitor(String),
    AbrirCapitulo {
        numero: u32,
        pagina_pdf: Option<u32>,
        relatorio_pronto: bool,
    },
    AbrirConceito {
        conceito: String,
        pagina_pdf: Option<u32>,
    },
    VoltarBiblioteca,
    AbrirEstudio {
        numero: Option<u32>,
        pagina_pdf: Option<u32>,
    },
    AbrirFixacao {
        numero: Option<u32>,
        pagina_pdf: Option<u32>,
    },
    GerarMapa,
    TrocarLivro(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeometriaMapa {
    pub tela: Rect,
    pub chrome: Rect,
    pub sidebar: Rect,
    pub principal: Rect,
    pub conteudo: Rect,
    pub cabecalho: Rect,
    pub botao_abrir: Rect,
    pub tabela: Rect,
    pub cabecalho_tabela: Rect,
    pub tabela_viewport: Rect,
    pub linhas: Vec<Rect>,
    pub max_scroll_capitulos: f32,
    pub painel_conceitos: Rect,
    pub painel_conteudo: Rect,
    pub busca_conceito: Rect,
    pub conceitos_viewport: Rect,
    pub conceitos: Vec<Rect>,
    pub destinos: Vec<Vec<Rect>>,
    pub max_scroll_conceitos: f32,
    pub seletor_livro: Rect,
    pub lista_livros: Option<Rect>,
    pub itens_livros: Vec<Rect>,
    pub item_mapa: Rect,
    pub item_estudio: Rect,
    pub item_fixacao: Rect,
    pub voltar: Rect,
}

pub struct TelaMapa {
    pub slug: String,
    pub breadcrumb: Vec<String>,
    pub texto_busca: String,
    pub livro: String,
    pub titulo: String,
    pub edicao: String,
    pub autores: String,
    pub tese_central: String,
    pub offset_pdf: Option<i32>,
    pub arquivo_mapa: String,
    pub acao_primaria: String,
    pub voltar_biblioteca: String,
    pub capitulos: Vec<ItemCapituloMapa>,
    pub conceitos: Vec<ItemConceitoMapa>,
    pub resumo_prioridades: Vec<ResumoPrioridadeMapa>,
    pub capitulo_selecionado: Option<u32>,
    pub busca_conceito: String,
    pub busca_conceito_focada: bool,
    pub scroll_capitulos: f32,
    pub scroll_conceitos: f32,
    pub ultima_acao: Option<AcaoMapa>,
    pub tem_mapa: bool,
    pub estado_vazio_titulo: String,
    pub estado_vazio_subtitulo: String,
    pub lateral_visivel: bool,
    pub livros: Vec<(String, String)>,
    pub seletor_livro_aberto: bool,
    pub scroll_lista_livros: f32,
    pub ultimo_topo: chrome::RespostaTopo,
    pub ultima_tela: Rect,
    linhas_tese: usize,
    tese_expandida: bool,
    tese_tem_mais: bool,
    linhas_titulo: usize,
    largura_botao_abrir: f32,
    larguras_destinos: Vec<Vec<f32>>,
}

impl Clone for TelaMapa {
    fn clone(&self) -> Self {
        Self {
            slug: self.slug.clone(),
            breadcrumb: self.breadcrumb.clone(),
            texto_busca: self.texto_busca.clone(),
            livro: self.livro.clone(),
            titulo: self.titulo.clone(),
            edicao: self.edicao.clone(),
            autores: self.autores.clone(),
            tese_central: self.tese_central.clone(),
            offset_pdf: self.offset_pdf,
            arquivo_mapa: self.arquivo_mapa.clone(),
            acao_primaria: self.acao_primaria.clone(),
            voltar_biblioteca: self.voltar_biblioteca.clone(),
            capitulos: self.capitulos.clone(),
            conceitos: self.conceitos.clone(),
            resumo_prioridades: self.resumo_prioridades.clone(),
            capitulo_selecionado: self.capitulo_selecionado,
            busca_conceito: self.busca_conceito.clone(),
            busca_conceito_focada: self.busca_conceito_focada,
            scroll_capitulos: self.scroll_capitulos,
            scroll_conceitos: self.scroll_conceitos,
            ultima_acao: self.ultima_acao.clone(),
            tem_mapa: self.tem_mapa,
            estado_vazio_titulo: self.estado_vazio_titulo.clone(),
            estado_vazio_subtitulo: self.estado_vazio_subtitulo.clone(),
            lateral_visivel: self.lateral_visivel,
            livros: self.livros.clone(),
            seletor_livro_aberto: self.seletor_livro_aberto,
            scroll_lista_livros: self.scroll_lista_livros,
            ultimo_topo: self.ultimo_topo.clone(),
            ultima_tela: self.ultima_tela,
            linhas_tese: self.linhas_tese,
            tese_expandida: self.tese_expandida,
            tese_tem_mais: self.tese_tem_mais,
            linhas_titulo: self.linhas_titulo,
            largura_botao_abrir: self.largura_botao_abrir,
            larguras_destinos: self.larguras_destinos.clone(),
        }
    }
}

impl std::fmt::Debug for TelaMapa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelaMapa")
            .field("titulo", &self.titulo)
            .field("capitulos", &self.capitulos.len())
            .field("conceitos", &self.conceitos.len())
            .field("busca_conceito", &self.busca_conceito)
            .field("ultima_acao", &self.ultima_acao)
            .finish()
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

fn prioridade_rotulo(prioridade: &Prioridade) -> &'static str {
    match prioridade {
        Prioridade::LerNoOriginal => "Ler no original",
        Prioridade::SoRelatorio => "Só relatório",
        Prioridade::Referencia => "Referência",
    }
}

fn capitulo_tem_relatorio(arquivo: Option<&str>, status: Option<&str>) -> bool {
    let arquivo_valido = arquivo
        .map(str::trim)
        .map(|valor| !valor.is_empty() && valor != "—" && valor != "-")
        .unwrap_or(false);
    let status_pronto = status
        .map(str::to_lowercase)
        .map(|valor| {
            valor.contains("pronto") || valor.contains("concluído") || valor.contains("concluido")
        })
        .unwrap_or(false);
    arquivo_valido || status_pronto
}

fn nome_arquivo_normalizado(caminho: &str) -> String {
    caminho
        .trim()
        .trim_matches(|caractere| caractere == '"' || caractere == '\'')
        .replace('\\', "/")
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase()
}

fn numero_capitulo_do_arquivo(nome: &str) -> Option<u32> {
    let digitos: String = nome.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digitos.is_empty() {
        return None;
    }
    let resto = &nome[digitos.len()..];
    let separador_valido = resto
        .chars()
        .next()
        .is_none_or(|c| !c.is_ascii_alphanumeric());
    if separador_valido {
        digitos.parse().ok()
    } else {
        None
    }
}

fn normalizar_relatorios_existentes<S: AsRef<str>>(
    relatorios: &[S],
) -> std::collections::HashSet<String> {
    relatorios
        .iter()
        .filter_map(|relatorio| {
            let nome = nome_arquivo_normalizado(relatorio.as_ref());
            if nome.is_empty() {
                None
            } else {
                Some(nome)
            }
        })
        .collect()
}

fn capitulo_tem_relatorio_existente(
    numero: u32,
    arquivo: Option<&str>,
    existentes: &std::collections::HashSet<String>,
) -> bool {
    if existentes.is_empty() {
        return false;
    }
    if let Some(nome) = arquivo.map(nome_arquivo_normalizado) {
        if !nome.is_empty() && nome != "—" && nome != "-" && existentes.contains(&nome) {
            return true;
        }
    }
    existentes
        .iter()
        .any(|nome| nome.ends_with(".md") && numero_capitulo_do_arquivo(nome) == Some(numero))
}

fn pagina_pdf_do_capitulo(capitulo: &CapituloMapa, offset: Option<i32>) -> Option<u32> {
    if capitulo.paginas_inicio == 0 {
        return capitulo.pagina_pdf_inicio.filter(|pagina| *pagina > 0);
    }
    converter_pagina(capitulo.paginas_inicio, offset)
}

fn paginas_label_do_capitulo(capitulo: &CapituloMapa) -> String {
    if capitulo.paginas_inicio == 0 {
        let inicio = capitulo.pagina_pdf_inicio.unwrap_or(0);
        if inicio == 0 {
            return "—".to_string();
        }
        return rotulo_intervalo("PDF", inicio, capitulo.pagina_pdf_fim);
    }
    if capitulo.paginas_fim > capitulo.paginas_inicio {
        format!("pp. {}–{}", capitulo.paginas_inicio, capitulo.paginas_fim)
    } else {
        format!("p. {}", capitulo.paginas_inicio)
    }
}

fn edicao_do_resumo(resumo: &ResumoLivro) -> String {
    let minusculo = resumo.titulo.to_lowercase();
    if minusculo.contains("2ª ed") || minusculo.contains("2a ed") || minusculo.contains("2nd ed") {
        "2ª edição".to_string()
    } else {
        match resumo.formato {
            crate::modelos::FormatoLivro::Pdf => "PDF".to_string(),
            crate::modelos::FormatoLivro::Epub => "EPUB".to_string(),
        }
    }
}

impl TelaMapa {
    pub fn da_fixture() -> Self {
        let fixture = fixtures::mapa_livro();
        let offset = Some(fixture.offset_pdf);
        let capitulos = fixture
            .capitulos
            .iter()
            .map(|capitulo| ItemCapituloMapa {
                numero: capitulo.numero,
                rotulo: capitulo.rotulo.to_string(),
                titulo: capitulo.titulo.to_string(),
                prioridade: capitulo.prioridade.clone(),
                prioridade_rotulo: capitulo.prioridade_rotulo.to_string(),
                paginas_inicio: capitulo.paginas_inicio,
                paginas_fim: capitulo.paginas_fim,
                paginas_label: capitulo.paginas_label.to_string(),
                estado: capitulo.estado.to_string(),
                relatorio_pronto: capitulo.estado == "Relatório pronto",
                pagina_pdf: converter_pagina(capitulo.paginas_inicio, offset),
            })
            .collect();
        let conceitos = fixture
            .conceitos
            .iter()
            .map(|conceito| ItemConceitoMapa {
                conceito: conceito.conceito.to_string(),
                destinos: vec![DestinoConceito {
                    rotulo: conceito.pagina_label.to_string(),
                    pagina_pdf: converter_pagina(conceito.pagina, offset),
                    disponivel: true,
                }],
            })
            .collect();
        let resumo_prioridades = fixture
            .resumo_prioridades
            .iter()
            .map(|resumo| ResumoPrioridadeMapa {
                prioridade: resumo.prioridade.clone(),
                rotulo: resumo.rotulo.to_string(),
                quantidade: resumo.quantidade,
            })
            .collect();
        let tese = fixture.tese_central.to_string();
        let linhas_tese = 3;
        Self {
            slug: "fundamentals-of-software-architecture".to_string(),
            breadcrumb: fixture
                .breadcrumb
                .iter()
                .map(|item| item.to_string())
                .collect(),
            texto_busca: fixture.texto_busca.to_string(),
            livro: fixture.livro.to_string(),
            titulo: fixture.titulo.to_string(),
            edicao: fixture.edicao.to_string(),
            autores: fixture.autores.to_string(),
            tese_central: tese,
            offset_pdf: offset,
            arquivo_mapa: fixture.arquivo_mapa.to_string(),
            acao_primaria: fixture.acao_primaria.to_string(),
            voltar_biblioteca: fixture.voltar_biblioteca.to_string(),
            capitulos,
            conceitos,
            resumo_prioridades,
            capitulo_selecionado: Some(fixture.capitulo_selecionado),
            busca_conceito: String::new(),
            busca_conceito_focada: false,
            scroll_capitulos: 0.0,
            scroll_conceitos: 0.0,
            ultima_acao: None,
            tem_mapa: true,
            estado_vazio_titulo: "Mapa do livro ainda não gerado".to_string(),
            estado_vazio_subtitulo:
                "Gere o mapa para organizar capítulos, prioridades e conceitos.".to_string(),
            lateral_visivel: true,
            livros: Vec::new(),
            seletor_livro_aberto: false,
            scroll_lista_livros: 0.0,
            ultimo_topo: chrome::RespostaTopo::default(),
            ultima_tela: Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0)),
            linhas_tese,
            tese_expandida: false,
            tese_tem_mais: false,
            linhas_titulo: 1,
            largura_botao_abrir: 104.0,
            larguras_destinos: Vec::new(),
        }
    }

    pub fn de_resumo(resumo: &ResumoLivro) -> Self {
        Self::montar_de_resumo(resumo, None::<&[&str]>)
    }

    /// Monta a tela a partir do resumo e da lista real de relatórios encontrados
    /// no diretório do livro (por exemplo `01-fundamentos.md`). Quando a lista é
    /// informada, ela é a fonte de verdade para o estado "Relatório pronto".
    pub fn de_resumo_com_relatorios<S: AsRef<str>>(
        resumo: &ResumoLivro,
        relatorios_existentes: &[S],
    ) -> Self {
        Self::montar_de_resumo(resumo, Some(relatorios_existentes))
    }

    fn montar_de_resumo<S: AsRef<str>>(
        resumo: &ResumoLivro,
        relatorios_existentes: Option<&[S]>,
    ) -> Self {
        let fixture = fixtures::mapa_livro();
        let relatorios_existentes = relatorios_existentes.map(normalizar_relatorios_existentes);
        let titulo = if !resumo.titulo.trim().is_empty() {
            resumo.titulo.trim().to_string()
        } else if let Some(mapa) = &resumo.mapa {
            if !mapa.titulo.trim().is_empty() {
                mapa.titulo.trim().to_string()
            } else {
                resumo.slug.clone()
            }
        } else {
            resumo.slug.clone()
        };
        let autores = juntar_autores(&resumo.autores);
        let edicao = edicao_do_resumo(resumo);
        let tem_mapa = resumo.mapa.is_some();
        let offset_pdf = resumo.mapa.as_ref().and_then(|mapa| mapa.offset_pdf);
        let tese_central = match &resumo.mapa {
            Some(mapa) if !mapa.tese_central.trim().is_empty() => {
                mapa.tese_central.trim().to_string()
            }
            _ => resumo.objetivo.clone(),
        };
        let mut capitulos = Vec::new();
        let mut conceitos = Vec::new();
        let resumo_prioridades;
        if let Some(mapa) = &resumo.mapa {
            for capitulo in &mapa.capitulos {
                let paginas_label = paginas_label_do_capitulo(capitulo);
                let relatorio_pronto = match &relatorios_existentes {
                    Some(existentes) => capitulo_tem_relatorio_existente(
                        capitulo.numero,
                        capitulo.arquivo.as_deref(),
                        existentes,
                    ),
                    None => capitulo_tem_relatorio(
                        capitulo.arquivo.as_deref(),
                        capitulo.status.as_deref(),
                    ),
                };
                capitulos.push(ItemCapituloMapa {
                    numero: capitulo.numero,
                    rotulo: format!("Cap. {} — {}", capitulo.numero, capitulo.titulo),
                    titulo: capitulo.titulo.clone(),
                    prioridade: capitulo.prioridade.clone(),
                    prioridade_rotulo: prioridade_rotulo(&capitulo.prioridade).to_string(),
                    paginas_inicio: capitulo.paginas_inicio,
                    paginas_fim: capitulo.paginas_fim,
                    paginas_label,
                    estado: if relatorio_pronto {
                        "Relatório pronto".to_string()
                    } else {
                        "Pendente".to_string()
                    },
                    relatorio_pronto,
                    pagina_pdf: pagina_pdf_do_capitulo(capitulo, offset_pdf),
                });
            }
            let capitulos_mapa = capitulos_do_mapa(mapa, &[]);
            for conceito in &mapa.conceitos {
                conceitos.push(ItemConceitoMapa {
                    conceito: conceito.conceito.clone(),
                    destinos: destinos_do_conceito(conceito, offset_pdf, &capitulos_mapa),
                });
            }
            let original = mapa
                .capitulos
                .iter()
                .filter(|capitulo| matches!(capitulo.prioridade, Prioridade::LerNoOriginal))
                .count() as u32;
            let relatorio = mapa
                .capitulos
                .iter()
                .filter(|capitulo| matches!(capitulo.prioridade, Prioridade::SoRelatorio))
                .count() as u32;
            let referencia = mapa
                .capitulos
                .iter()
                .filter(|capitulo| matches!(capitulo.prioridade, Prioridade::Referencia))
                .count() as u32;
            resumo_prioridades = vec![
                ResumoPrioridadeMapa {
                    prioridade: Prioridade::LerNoOriginal,
                    rotulo: "Ler no original".to_string(),
                    quantidade: original,
                },
                ResumoPrioridadeMapa {
                    prioridade: Prioridade::SoRelatorio,
                    rotulo: "Só relatório".to_string(),
                    quantidade: relatorio,
                },
                ResumoPrioridadeMapa {
                    prioridade: Prioridade::Referencia,
                    rotulo: "Referência".to_string(),
                    quantidade: referencia,
                },
            ];
        } else {
            resumo_prioridades = vec![
                ResumoPrioridadeMapa {
                    prioridade: Prioridade::LerNoOriginal,
                    rotulo: "Ler no original".to_string(),
                    quantidade: resumo.total_ler_original as u32,
                },
                ResumoPrioridadeMapa {
                    prioridade: Prioridade::SoRelatorio,
                    rotulo: "Só relatório".to_string(),
                    quantidade: resumo.total_so_relatorio as u32,
                },
                ResumoPrioridadeMapa {
                    prioridade: Prioridade::Referencia,
                    rotulo: "Referência".to_string(),
                    quantidade: resumo.total_referencia as u32,
                },
            ];
        }
        let linhas_tese = estimar_linhas_tese(&tese_central);
        let acao_primaria = if tem_mapa {
            fixture.acao_primaria.to_string()
        } else {
            "Gerar mapa".to_string()
        };
        let breadcrumb = vec!["Biblioteca".to_string(), titulo.clone()];
        Self {
            slug: resumo.slug.clone(),
            breadcrumb,
            texto_busca: fixture.texto_busca.to_string(),
            livro: titulo.clone(),
            titulo,
            edicao,
            autores,
            tese_central,
            offset_pdf,
            arquivo_mapa: fixture.arquivo_mapa.to_string(),
            acao_primaria,
            voltar_biblioteca: fixture.voltar_biblioteca.to_string(),
            capitulos,
            conceitos,
            resumo_prioridades,
            capitulo_selecionado: None,
            busca_conceito: String::new(),
            busca_conceito_focada: false,
            scroll_capitulos: 0.0,
            scroll_conceitos: 0.0,
            ultima_acao: None,
            tem_mapa,
            estado_vazio_titulo: "Mapa do livro ainda não gerado".to_string(),
            estado_vazio_subtitulo:
                "Gere o mapa para organizar capítulos, prioridades e conceitos.".to_string(),
            lateral_visivel: true,
            livros: Vec::new(),
            seletor_livro_aberto: false,
            scroll_lista_livros: 0.0,
            ultimo_topo: chrome::RespostaTopo::default(),
            ultima_tela: Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0)),
            linhas_tese,
            tese_expandida: false,
            tese_tem_mais: false,
            linhas_titulo: 1,
            largura_botao_abrir: 104.0,
            larguras_destinos: Vec::new(),
        }
    }

    pub fn aplicar_paginas_disponiveis(&mut self, disponiveis: &[PaginasDisponiveis]) {
        for conceito in &mut self.conceitos {
            for destino in &mut conceito.destinos {
                destino.disponivel = destino
                    .pagina_pdf
                    .map(|pagina| disponiveis.iter().any(|pgs| pgs.contem(pagina)))
                    .unwrap_or(false);
            }
        }
    }

    pub fn aplicar_paginas_por_capitulo(
        &mut self,
        disponiveis: &[(u32, PaginasDisponiveis)],
        mapa: Option<&MapaLivro>,
    ) {
        if let Some(mapa) = mapa {
            let capitulos = capitulos_do_mapa(mapa, disponiveis);
            for (item, conceito) in self.conceitos.iter_mut().zip(mapa.conceitos.iter()) {
                item.destinos = destinos_do_conceito(conceito, self.offset_pdf, &capitulos);
            }
        }
        let paginas: Vec<PaginasDisponiveis> = disponiveis
            .iter()
            .map(|(_, paginas)| paginas.clone())
            .collect();
        self.aplicar_paginas_disponiveis(&paginas);
    }

    pub fn texto_offset(&self) -> String {
        match self.offset_pdf {
            Some(valor) if valor > 0 => format!("Offset do PDF: página impressa + {valor}"),
            Some(valor) if valor < 0 => {
                format!("Offset do PDF: página impressa - {}", valor.abs())
            }
            Some(_) => "Offset do PDF: deslocamento zero".to_string(),
            None => "Offset do PDF não encontrado".to_string(),
        }
    }

    pub fn conceitos_visiveis(&self) -> Vec<&ItemConceitoMapa> {
        let termo = normalizar_busca(&self.busca_conceito);
        self.conceitos
            .iter()
            .filter(|conceito| {
                termo.is_empty() || normalizar_busca(&conceito.conceito).contains(&termo)
            })
            .collect()
    }

    fn conceitos_visiveis_com_indice(&self) -> Vec<(usize, &ItemConceitoMapa)> {
        let termo = normalizar_busca(&self.busca_conceito);
        self.conceitos
            .iter()
            .enumerate()
            .filter(|(_, conceito)| {
                termo.is_empty() || normalizar_busca(&conceito.conceito).contains(&termo)
            })
            .collect()
    }

    pub fn geometria(&self) -> GeometriaMapa {
        let tela = self.ultima_tela;
        let largura_lateral = if self.lateral_visivel {
            LARGURA_SIDEBAR_PRINCIPAL
        } else {
            0.0
        };
        let principal = Rect::from_min_max(
            Pos2::new(tela.left() + largura_lateral, tela.top() + ALTURA_CHROME),
            tela.max,
        );
        self.calcular_layout(principal)
    }

    fn calcular_layout(&self, area: Rect) -> GeometriaMapa {
        let tela = Rect::from_min_max(Pos2::ZERO, Pos2::new(area.right(), area.bottom()));
        let chrome = Rect::from_min_max(Pos2::ZERO, Pos2::new(area.right(), area.top()));
        let sidebar = Rect::from_min_max(
            Pos2::new(0.0, area.top()),
            Pos2::new(area.left(), area.bottom()),
        );
        let principal = area;

        let painel_x = (area.left() + area.width() * PROPORCAO_PAINEL_CONCEITOS).floor();
        let painel_conceitos = Rect::from_min_max(
            Pos2::new(painel_x, area.top()),
            Pos2::new(area.right(), area.bottom()),
        );

        let conteudo_left = area.left() + PADDING_CONTEUDO_X;
        let conteudo_right = painel_x - PADDING_CONTEUDO_X;
        let conteudo_top = area.top() + PADDING_CONTEUDO_Y;
        let conteudo_bottom = area.bottom() - PADDING_CONTEUDO_Y;
        let conteudo = Rect::from_min_max(
            Pos2::new(conteudo_left, conteudo_top),
            Pos2::new(conteudo_right, conteudo_bottom),
        );
        let largura_conteudo = conteudo.width().max(0.0);

        let cabecalho = Rect::from_min_size(
            Pos2::new(conteudo_left, conteudo_top),
            Vec2::new(largura_conteudo, 60.0),
        );

        let largura_botao = self.largura_botao_abrir.max(80.0);
        let botao_abrir = if self.tem_mapa {
            Rect::from_min_size(
                Pos2::new(conteudo_right - largura_botao, conteudo_top),
                Vec2::new(largura_botao, ALTURA_BOTAO_PRIMARIO),
            )
        } else {
            Rect::from_min_size(
                Pos2::new(
                    conteudo.center().x - largura_botao / 2.0,
                    conteudo_top + 220.0,
                ),
                Vec2::new(largura_botao, ALTURA_BOTAO_PRIMARIO),
            )
        };

        let deslocamento_titulo = (self.linhas_titulo.max(1) as f32 - 1.0) * 34.0;
        let linhas_tese = self.linhas_tese.max(1) as f32;
        let deslocamento_tese = (linhas_tese - 3.0) * ESPACO_LINHA_TEXTO;
        let deslocamento_toggle = if self.tese_tem_mais {
            ALTURA_TOGGLE_TESE
        } else {
            0.0
        };
        let cabecalho_tabela_top =
            conteudo_top + 206.0 + deslocamento_titulo + deslocamento_tese + deslocamento_toggle;
        let cabecalho_tabela = Rect::from_min_size(
            Pos2::new(conteudo_left, cabecalho_tabela_top),
            Vec2::new(largura_conteudo, ALTURA_CABECALHO_TABELA),
        );

        let linhas_top = cabecalho_tabela.bottom() + ESPACO_ENTRE_LINHAS_TABELA;
        let tabela_viewport = Rect::from_min_max(
            Pos2::new(conteudo_left, linhas_top),
            Pos2::new(conteudo_right, conteudo_bottom),
        );
        let altura_linhas = if self.capitulos.is_empty() {
            0.0
        } else {
            self.capitulos.len() as f32 * ALTURA_LINHA_TABELA
                + (self.capitulos.len() - 1) as f32 * ESPACO_ENTRE_LINHAS_TABELA
        };
        let max_scroll_capitulos = (altura_linhas - tabela_viewport.height().max(0.0)).max(0.0);
        let scroll_capitulos = self.scroll_capitulos.clamp(0.0, max_scroll_capitulos);
        let mut linhas = Vec::with_capacity(self.capitulos.len());
        for indice in 0..self.capitulos.len() {
            let top = linhas_top
                + indice as f32 * (ALTURA_LINHA_TABELA + ESPACO_ENTRE_LINHAS_TABELA)
                - scroll_capitulos;
            linhas.push(Rect::from_min_size(
                Pos2::new(conteudo_left, top),
                Vec2::new(largura_conteudo, ALTURA_LINHA_TABELA),
            ));
        }
        let altura_tabela = if self.capitulos.is_empty() {
            ALTURA_CABECALHO_TABELA
        } else {
            ALTURA_CABECALHO_TABELA
                + ESPACO_ENTRE_LINHAS_TABELA
                + self.capitulos.len() as f32 * (ALTURA_LINHA_TABELA + ESPACO_ENTRE_LINHAS_TABELA)
                - ESPACO_ENTRE_LINHAS_TABELA
        };
        let tabela = Rect::from_min_size(
            Pos2::new(conteudo_left, cabecalho_tabela_top),
            Vec2::new(largura_conteudo, altura_tabela),
        );

        let painel_conteudo = Rect::from_min_max(
            Pos2::new(
                painel_x + 1.0 + PADDING_CONTEUDO_Y,
                area.top() + PADDING_CONTEUDO_Y,
            ),
            Pos2::new(
                area.right() - PADDING_CONTEUDO_Y,
                area.bottom() - PADDING_CONTEUDO_Y,
            ),
        );
        let busca_top = painel_conteudo.top() + 24.0 + 8.0;
        let busca_conceito = Rect::from_min_size(
            Pos2::new(painel_conteudo.left(), busca_top),
            Vec2::new(painel_conteudo.width().max(0.0), ALTURA_BUSCA_CONCEITO),
        );

        let conceitos_visiveis = self.conceitos_visiveis_com_indice();
        let lista_top = busca_conceito.bottom() + 16.0;
        let conceitos_viewport = Rect::from_min_max(
            Pos2::new(painel_conteudo.left(), lista_top),
            Pos2::new(painel_conteudo.right(), painel_conteudo.bottom()),
        );
        let largura_conceito = painel_conteudo.width().max(0.0);
        let mut conceitos_base = Vec::with_capacity(conceitos_visiveis.len());
        let mut destinos_base = Vec::with_capacity(conceitos_visiveis.len());
        let mut topo_conceito = lista_top;
        for (indice_original, conceito) in conceitos_visiveis.iter() {
            let linha_left = painel_conteudo.left();
            let linha_right = linha_left + largura_conceito;
            let mut chips = Vec::new();
            let mut altura_linha = ALTURA_ITEM_CONCEITO;
            if conceito.destinos.len() > 1 {
                let larguras: Vec<f32> = self
                    .larguras_destinos
                    .get(*indice_original)
                    .cloned()
                    .unwrap_or_else(|| {
                        conceito
                            .destinos
                            .iter()
                            .map(|destino| largura_destino_estimada(&destino.rotulo))
                            .collect()
                    })
                    .into_iter()
                    .map(|largura| largura.clamp(8.0, largura_conceito.max(8.0)))
                    .collect();
                let total = larguras.iter().sum::<f32>()
                    + GAP_CHIP_DESTINO * (larguras.len().saturating_sub(1)) as f32;
                let largura_max_com_nome = (largura_conceito - LARGURA_MIN_NOME_CONCEITO).max(0.0);
                if total <= largura_max_com_nome {
                    let mut x = linha_right - total;
                    for largura in larguras {
                        chips.push(Rect::from_min_size(
                            Pos2::new(
                                x,
                                topo_conceito + (ALTURA_ITEM_CONCEITO - ALTURA_CHIP_DESTINO) / 2.0,
                            ),
                            Vec2::new(largura, ALTURA_CHIP_DESTINO),
                        ));
                        x += largura + GAP_CHIP_DESTINO;
                    }
                } else {
                    let mut x = linha_left;
                    let mut y = topo_conceito
                        + PADDING_CIMA_CHIPS
                        + ALTURA_NOME_CONCEITO_EMPILHADO
                        + ESPACO_CHIPS_VERTICAL;
                    for largura in larguras {
                        let largura = largura.min(largura_conceito);
                        if x > linha_left + 0.01 && x + largura > linha_right + 0.01 {
                            x = linha_left;
                            y += ALTURA_CHIP_DESTINO + ESPACO_CHIPS_VERTICAL;
                        }
                        chips.push(Rect::from_min_size(
                            Pos2::new(x, y),
                            Vec2::new(largura, ALTURA_CHIP_DESTINO),
                        ));
                        x += largura + GAP_CHIP_DESTINO;
                    }
                    if let Some(ultimo) = chips.last() {
                        altura_linha = (ultimo.bottom() + PADDING_BAIXO_CHIPS - topo_conceito)
                            .max(ALTURA_ITEM_CONCEITO);
                    }
                }
            }
            let linha = Rect::from_min_size(
                Pos2::new(linha_left, topo_conceito),
                Vec2::new(largura_conceito, altura_linha),
            );
            conceitos_base.push(linha);
            destinos_base.push(chips);
            topo_conceito += altura_linha + ESPACO_ENTRE_LINHAS_TABELA;
        }
        let altura_conceitos = conceitos_base
            .last()
            .map(|linha| linha.bottom() - lista_top)
            .unwrap_or(0.0);
        let max_scroll_conceitos =
            (altura_conceitos - conceitos_viewport.height().max(0.0)).max(0.0);
        let scroll_conceitos = self.scroll_conceitos.clamp(0.0, max_scroll_conceitos);
        let deslocamento_conceitos = Vec2::new(0.0, -scroll_conceitos);
        let conceitos: Vec<Rect> = conceitos_base
            .into_iter()
            .map(|linha| linha.translate(deslocamento_conceitos))
            .collect();
        let destinos: Vec<Vec<Rect>> = destinos_base
            .into_iter()
            .map(|chips| {
                chips
                    .into_iter()
                    .map(|chip| chip.translate(deslocamento_conceitos))
                    .collect()
            })
            .collect();

        // Geometria da sidebar (coordenadas absolutas da janela).
        let sidebar_visivel = self.lateral_visivel && sidebar.width() > 0.0;
        let seletor_livro = if sidebar_visivel {
            Rect::from_min_size(Pos2::new(12.0, 56.0), Vec2::new(208.0, 50.0))
        } else {
            Rect::ZERO
        };
        let nav_top = 56.0 + 50.0 + 24.0;
        let item_mapa = if sidebar_visivel {
            Rect::from_min_size(Pos2::new(8.0, nav_top), Vec2::new(216.0, 32.0))
        } else {
            Rect::ZERO
        };
        let item_estudio = if sidebar_visivel {
            Rect::from_min_size(Pos2::new(8.0, nav_top + 36.0), Vec2::new(216.0, 32.0))
        } else {
            Rect::ZERO
        };
        let item_fixacao = if sidebar_visivel {
            Rect::from_min_size(Pos2::new(8.0, nav_top + 72.0), Vec2::new(216.0, 32.0))
        } else {
            Rect::ZERO
        };
        let voltar = if sidebar_visivel {
            Rect::from_min_size(Pos2::new(16.0, 867.0), Vec2::new(200.0, 16.0))
        } else {
            Rect::ZERO
        };
        let (lista_livros, itens_livros) =
            if sidebar_visivel && self.seletor_livro_aberto && self.livros.len() > 1 {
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

        GeometriaMapa {
            tela,
            chrome,
            sidebar,
            principal,
            conteudo,
            cabecalho,
            botao_abrir,
            tabela,
            cabecalho_tabela,
            tabela_viewport,
            linhas,
            max_scroll_capitulos,
            painel_conceitos,
            painel_conteudo,
            busca_conceito,
            conceitos_viewport,
            conceitos,
            destinos,
            max_scroll_conceitos,
            seletor_livro,
            lista_livros,
            itens_livros,
            item_mapa,
            item_estudio,
            item_fixacao,
            voltar,
        }
    }

    pub fn mostrar(&mut self, ctx: &Context) {
        tema::aplicar_tema(ctx);
        self.titulo = limpar_texto_mapa(&self.titulo);
        self.livro = limpar_texto_mapa(&self.livro);
        self.edicao = limpar_texto_mapa(&self.edicao);
        self.autores = limpar_texto_mapa(&self.autores);
        self.tese_central = limpar_tese_mapa(&self.tese_central);
        self.arquivo_mapa = limpar_texto_mapa(&self.arquivo_mapa);
        self.acao_primaria = limpar_texto_mapa(&self.acao_primaria);
        self.voltar_biblioteca = limpar_texto_mapa(&self.voltar_biblioteca);
        self.estado_vazio_titulo = limpar_texto_mapa(&self.estado_vazio_titulo);
        self.estado_vazio_subtitulo = limpar_texto_mapa(&self.estado_vazio_subtitulo);
        for item in &mut self.breadcrumb {
            *item = limpar_texto_mapa(item);
        }
        for livro in &mut self.livros {
            livro.0 = limpar_texto_mapa(&livro.0);
            livro.1 = limpar_texto_mapa(&livro.1);
        }
        for capitulo in &mut self.capitulos {
            capitulo.rotulo = limpar_texto_mapa(&capitulo.rotulo);
            capitulo.titulo = limpar_texto_mapa(&capitulo.titulo);
            capitulo.prioridade_rotulo = limpar_texto_mapa(&capitulo.prioridade_rotulo);
            capitulo.paginas_label = limpar_texto_mapa(&capitulo.paginas_label);
            capitulo.estado = limpar_texto_mapa(&capitulo.estado);
        }
        for conceito in &mut self.conceitos {
            conceito.conceito = limpar_texto_mapa(&conceito.conceito);
            for destino in &mut conceito.destinos {
                destino.rotulo = limpar_texto_mapa(&destino.rotulo);
            }
        }
        for resumo in &mut self.resumo_prioridades {
            resumo.rotulo = limpar_texto_mapa(&resumo.rotulo);
        }
        let tela_rect = ctx.screen_rect();
        self.ultima_tela = tela_rect;
        chrome::tratar_escape_seletor(ctx, &mut self.seletor_livro_aberto);
        let seletor_estava_aberto = self.seletor_livro_aberto;
        let largura_lateral = if self.lateral_visivel {
            LARGURA_SIDEBAR_PRINCIPAL
        } else {
            0.0
        };
        let principal = Rect::from_min_max(
            Pos2::new(
                tela_rect.left() + largura_lateral,
                tela_rect.top() + ALTURA_CHROME,
            ),
            tela_rect.max,
        );
        if !self.seletor_livro_aberto {
            self.processar_entrada_busca(ctx, principal);
        }

        let breadcrumb_owned: Vec<String> = if self.breadcrumb.is_empty() {
            vec!["Biblioteca".to_string(), self.livro.clone()]
        } else {
            self.breadcrumb.clone()
        };
        let breadcrumb: Vec<&str> = breadcrumb_owned.iter().map(String::as_str).collect();
        let resposta = chrome::desenhar_barra_superior_com_lateral(
            ctx,
            &ConfigChrome {
                breadcrumb: &breadcrumb,
                mostrar_busca: true,
                texto_busca: &self.texto_busca,
                acao_direita: None,
                largura_busca: Some(LARGURA_BUSCA_SUPERIOR),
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
            chrome::desenhar_sidebar_base(ctx, LARGURA_SIDEBAR_PRINCIPAL, |ui| {
                self.desenhar_sidebar(ui);
            });
        }

        let mut area_principal = principal;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(FUNDO_PRINCIPAL)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| {
                let area = ui.max_rect();
                area_principal = area;
                self.desenhar_principal(ui, area);
            });

        if self.seletor_livro_aberto && self.lateral_visivel && self.livros.len() > 1 {
            let seletor = self.calcular_layout(area_principal).seletor_livro;
            if let Some(slug) = chrome::mostrar_lista_livros(
                ctx,
                tela_rect,
                seletor,
                &self.livros,
                &self.slug,
                &mut self.seletor_livro_aberto,
                &mut self.scroll_lista_livros,
                seletor_estava_aberto,
            ) {
                self.ultima_acao = Some(AcaoMapa::TrocarLivro(slug));
            }
        }
    }

    fn rect_busca_conceito(&self, area: Rect) -> Rect {
        self.calcular_layout(area).busca_conceito
    }

    fn processar_entrada_busca(&mut self, ctx: &Context, area: Rect) {
        if crate::ui::busca::entrada_bloqueada(ctx) {
            return;
        }
        let rect_busca = self.rect_busca_conceito(area);
        let id_busca = Id::new(ID_BUSCA_CONCEITO);
        let (clique_busca, clique_fora, eventos) = ctx.input(|entrada| {
            let clicou = entrada.pointer.button_clicked(PointerButton::Primary);
            let posicao = entrada.pointer.interact_pos();
            let dentro = posicao.is_some_and(|pos| rect_busca.contains(pos));
            (clicou && dentro, clicou && !dentro, entrada.events.clone())
        });

        let mut foco_egui = ctx.memory(|memoria| memoria.has_focus(id_busca));
        if clique_fora {
            if foco_egui {
                ctx.memory_mut(|memoria| memoria.surrender_focus(id_busca));
            }
            foco_egui = false;
        }
        if clique_busca {
            ctx.memory_mut(|memoria| memoria.request_focus(id_busca));
            foco_egui = true;
        }
        self.busca_conceito_focada = foco_egui;

        let mut busca_alterada = false;
        for evento in eventos {
            match evento {
                Event::Key {
                    key: Key::Tab,
                    pressed: true,
                    ..
                } => {
                    if self.busca_conceito_focada {
                        // Deixa o egui mover o foco para o próximo widget; apenas
                        // paramos de aceitar texto na busca a partir daqui.
                        self.busca_conceito_focada = false;
                    }
                }
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    if self.busca_conceito_focada || !self.busca_conceito.is_empty() {
                        busca_alterada = busca_alterada || !self.busca_conceito.is_empty();
                        self.busca_conceito.clear();
                        self.busca_conceito_focada = false;
                        ctx.memory_mut(|memoria| memoria.surrender_focus(id_busca));
                    }
                }
                Event::Text(texto) => {
                    if self.busca_conceito_focada
                        && ctx.memory(|memoria| memoria.has_focus(id_busca))
                    {
                        self.busca_conceito.push_str(&texto);
                        busca_alterada = true;
                    }
                }
                Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    if self.busca_conceito_focada
                        && ctx.memory(|memoria| memoria.has_focus(id_busca))
                    {
                        busca_alterada = busca_alterada || self.busca_conceito.pop().is_some();
                    }
                }
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } if self.busca_conceito_focada => {
                    self.busca_conceito_focada = false;
                    ctx.memory_mut(|memoria| memoria.surrender_focus(id_busca));
                }
                _ => {}
            }
        }
        if busca_alterada {
            self.scroll_conceitos = 0.0;
        }
    }

    fn desenhar_sidebar(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let painter = ui.painter().clone();
        let mut nova_acao: Option<AcaoMapa> = None;

        if self.livros.len() <= 1 {
            self.seletor_livro_aberto = false;
        }
        let seletor = Rect::from_min_size(
            Pos2::new(area.left() + 4.0, area.top()),
            Vec2::new((area.width() - 8.0).max(0.0), 50.0),
        );
        let retorno_seletor = chrome::botao_seletor_livro(
            ui,
            Id::new("mapa_seletor_livro"),
            seletor,
            &self.livro,
            Some(&self.edicao),
            self.livros.len() > 1,
            self.seletor_livro_aberto,
        );
        if retorno_seletor.alternar {
            self.seletor_livro_aberto = !self.seletor_livro_aberto;
            self.scroll_lista_livros = 0.0;
        }

        let nav_top = area.top() + 50.0 + 24.0;
        let itens = [
            "Mapa do livro",
            "Estúdio de leitura",
            "Perguntas de fixação",
        ];
        for (indice, rotulo) in itens.iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(area.left(), nav_top + indice as f32 * 36.0),
                Vec2::new(area.width(), 32.0),
            );
            let resp = ui.interact(rect, Id::new(("mapa_nav", indice)), Sense::click());
            let ativo = indice == 0;
            if ativo {
                painter.rect_filled(rect, RAIO_BOTAO, ACENTO_FUNDO_SUAVE);
            } else if resp.hovered() {
                painter.rect_filled(rect, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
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
                Vec2::new(17.0, 17.0),
            );
            match indice {
                0 => desenhar_icone_mapa(&painter, icone, cor),
                1 => desenhar_icone_livro_aberto(&painter, icone, cor),
                _ => desenhar_icone_quiz(&painter, icone, cor),
            }
            painter.text(
                Pos2::new(rect.left() + 8.0 + 17.0 + 8.0, rect.center().y),
                Align2::LEFT_CENTER,
                *rotulo,
                tema::fonte_ui(13.0),
                cor,
            );
            if resp.has_focus() {
                desenhar_anel_foco(&painter, rect);
            }
            if resp.clicked() && !ativo {
                let selecionado = self
                    .capitulos
                    .iter()
                    .find(|capitulo| Some(capitulo.numero) == self.capitulo_selecionado);
                let numero = selecionado.map(|capitulo| capitulo.numero);
                let pagina_pdf = selecionado.and_then(|capitulo| capitulo.pagina_pdf);
                nova_acao = Some(if indice == 1 {
                    AcaoMapa::AbrirEstudio { numero, pagina_pdf }
                } else {
                    AcaoMapa::AbrirFixacao { numero, pagina_pdf }
                });
            }
        }

        let metadata_top = nav_top + 3.0 * 32.0 + 2.0 * 4.0 + 24.0;
        painter.line_segment(
            [
                Pos2::new(area.left(), metadata_top),
                Pos2::new(area.right(), metadata_top),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        let x_meta = area.left() + 8.0;
        painter.text(
            Pos2::new(x_meta, metadata_top + 16.0),
            Align2::LEFT_CENTER,
            &self.arquivo_mapa,
            tema::fonte_mono(12.0),
            TEXTO_SECUNDARIO,
        );
        let prioridades_top = metadata_top + 32.0;
        for (indice, resumo) in self.resumo_prioridades.iter().enumerate() {
            let centro_y = prioridades_top + indice as f32 * 24.0 + 9.0;
            let cor = componentes::cor_prioridade(&resumo.prioridade);
            painter.circle_filled(
                Pos2::new(x_meta + DIAMETRO_PONTO_PRIORIDADE / 2.0, centro_y),
                DIAMETRO_PONTO_PRIORIDADE / 2.0,
                cor,
            );
            painter.text(
                Pos2::new(x_meta + DIAMETRO_PONTO_PRIORIDADE + 8.0, centro_y),
                Align2::LEFT_CENTER,
                format!("{} {}", resumo.quantidade, resumo.rotulo),
                tema::fonte_ui(13.0),
                TEXTO_SECUNDARIO,
            );
        }

        let footer_top = area.bottom() - 25.0;
        painter.line_segment(
            [
                Pos2::new(area.left(), footer_top),
                Pos2::new(area.right(), footer_top),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );
        let voltar_rect = Rect::from_min_size(
            Pos2::new(area.left() + 8.0, footer_top + 8.0),
            Vec2::new((area.width() - 16.0).max(0.0), 16.0),
        );
        let resp_voltar = ui.interact(voltar_rect, Id::new("mapa_voltar"), Sense::click());
        let cor_voltar = if resp_voltar.hovered() || resp_voltar.has_focus() {
            TEXTO_PRIMARIO
        } else {
            TEXTO_SECUNDARIO
        };
        desenhar_icone_voltar(
            &painter,
            Rect::from_min_size(
                Pos2::new(voltar_rect.left(), voltar_rect.center().y - 7.5),
                Vec2::splat(15.0),
            ),
            cor_voltar,
        );
        painter.text(
            Pos2::new(voltar_rect.left() + 15.0 + 4.0, voltar_rect.center().y),
            Align2::LEFT_CENTER,
            &self.voltar_biblioteca,
            tema::fonte_ui(12.0),
            cor_voltar,
        );
        if resp_voltar.clicked() {
            nova_acao = Some(AcaoMapa::VoltarBiblioteca);
        }
        if resp_voltar.has_focus() {
            desenhar_anel_foco(&painter, voltar_rect);
        }

        if let Some(acao) = nova_acao {
            self.ultima_acao = Some(acao);
        }
    }

    fn desenhar_principal(&mut self, ui: &mut Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().clone();

        painter.rect_filled(area, 0.0, FUNDO_PRINCIPAL);

        // Medidas dependentes das fontes carregadas.
        let fonte_botao = tema::fonte_ui(13.0);
        let largura_texto_botao = largura_texto(&painter, &self.acao_primaria, fonte_botao.clone());
        self.largura_botao_abrir = largura_texto_botao + 32.0;

        let fonte_chip = tema::fonte_mono(12.0);
        self.larguras_destinos = self
            .conceitos
            .iter()
            .map(|conceito| {
                conceito
                    .destinos
                    .iter()
                    .map(|destino| {
                        largura_texto(&painter, &destino.rotulo, fonte_chip.clone()) + 12.0
                    })
                    .collect()
            })
            .collect();

        let geo_base = self.calcular_layout(area);
        let fonte_titulo = tema::fonte_editorial_para(&ctx, 28.0);
        let largura_titulo =
            ((geo_base.botao_abrir.left() - 24.0) - geo_base.conteudo.left()).max(1.0);
        let linhas_titulo = quebrar_texto(
            &painter,
            &self.titulo,
            &fonte_titulo,
            largura_titulo,
            usize::MAX,
            false,
        );
        self.linhas_titulo = linhas_titulo.len().max(1);

        let fonte_tese = tema::fonte_ui(14.0);
        let largura_tese = LARGURA_TESE_MAX.min(geo_base.conteudo.width().max(1.0));
        let linhas_completas =
            linhas_da_tese(&painter, &self.tese_central, &fonte_tese, largura_tese);
        self.tese_tem_mais = linhas_completas.len() > TESE_MAX_LINHAS;
        let linhas_tese = if self.tese_tem_mais && !self.tese_expandida {
            linhas_da_tese_cortada(&painter, &linhas_completas, &fonte_tese, largura_tese)
        } else {
            linhas_completas
        };
        self.linhas_tese = linhas_tese.len().max(1);

        let mut geo = self.calcular_layout(area);
        let delta_roda = ctx.input(|entrada| entrada.raw_scroll_delta.y);
        if !self.seletor_livro_aberto
            && !crate::ui::busca::entrada_bloqueada(&ctx)
            && delta_roda.abs() > f32::EPSILON
        {
            if let Some(posicao) = ctx.input(|entrada| entrada.pointer.hover_pos()) {
                if geo.tabela_viewport.contains(posicao) || geo.cabecalho_tabela.contains(posicao) {
                    if geo.max_scroll_capitulos > 0.0 {
                        self.scroll_capitulos = (self.scroll_capitulos - delta_roda)
                            .clamp(0.0, geo.max_scroll_capitulos);
                        geo = self.calcular_layout(area);
                    }
                } else if geo.painel_conceitos.contains(posicao) && geo.max_scroll_conceitos > 0.0 {
                    self.scroll_conceitos =
                        (self.scroll_conceitos - delta_roda).clamp(0.0, geo.max_scroll_conceitos);
                    geo = self.calcular_layout(area);
                }
            }
        }
        let capitulos_antes = self.scroll_capitulos;
        let conceitos_antes = self.scroll_conceitos;
        self.scroll_capitulos = self.scroll_capitulos.clamp(0.0, geo.max_scroll_capitulos);
        self.scroll_conceitos = self.scroll_conceitos.clamp(0.0, geo.max_scroll_conceitos);
        if (self.scroll_capitulos - capitulos_antes).abs() > f32::EPSILON
            || (self.scroll_conceitos - conceitos_antes).abs() > f32::EPSILON
        {
            geo = self.calcular_layout(area);
        }
        let mut nova_acao: Option<AcaoMapa> = None;
        let mut novo_selecionado: Option<u32> = None;

        // Painel direito (índice de conceitos) por trás do conteúdo.
        painter.rect_filled(geo.painel_conceitos, 0.0, FUNDO_CHROME);
        painter.rect_filled(
            Rect::from_min_size(
                geo.painel_conceitos.min,
                Vec2::new(1.0, geo.painel_conceitos.height()),
            ),
            0.0,
            DIVISORIA,
        );

        if !self.tem_mapa {
            self.desenhar_estado_vazio(&mut *ui, &ctx, &painter, &geo, &mut nova_acao);
        } else {
            self.desenhar_cabecalho_livro(
                &mut *ui,
                &painter,
                &ctx,
                &geo,
                &linhas_titulo,
                &linhas_tese,
                &fonte_tese,
                &mut nova_acao,
            );
            self.desenhar_tabela(
                &mut *ui,
                &painter,
                &geo,
                &mut nova_acao,
                &mut novo_selecionado,
            );
        }

        self.desenhar_painel_conceitos(&mut *ui, &ctx, &painter, &geo, &mut nova_acao);

        if let Some(numero) = novo_selecionado {
            self.capitulo_selecionado = Some(numero);
        }
        if let Some(acao) = nova_acao {
            self.ultima_acao = Some(acao);
        }
    }

    fn desenhar_estado_vazio(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        painter: &Painter,
        geo: &GeometriaMapa,
        acao: &mut Option<AcaoMapa>,
    ) {
        let centro_x = geo.conteudo.center().x;
        let titulo_y = geo.conteudo.top() + 150.0;
        let mut painter_titulo = painter.clone();
        painter_titulo.set_clip_rect(painter_titulo.clip_rect().intersect(geo.conteudo));
        painter_titulo.text(
            Pos2::new(centro_x, titulo_y),
            Align2::CENTER_CENTER,
            &self.estado_vazio_titulo,
            tema::fonte_editorial_para(ctx, 22.0),
            TEXTO_PRIMARIO,
        );
        painter_titulo.text(
            Pos2::new(centro_x, titulo_y + 30.0),
            Align2::CENTER_CENTER,
            &self.estado_vazio_subtitulo,
            tema::fonte_ui(14.0),
            TEXTO_SECUNDARIO,
        );

        let resp = ui.interact(geo.botao_abrir, Id::new("mapa_gerar_mapa"), Sense::click());
        if resp.clicked() {
            *acao = Some(AcaoMapa::GerarMapa);
        }
        let fundo = if resp.hovered() {
            ACENTO_HOVER
        } else {
            ACENTO_PRIMARIO
        };
        painter.rect_filled(geo.botao_abrir, RAIO_BOTAO, fundo);
        painter.text(
            geo.botao_abrir.center(),
            Align2::CENTER_CENTER,
            &self.acao_primaria,
            tema::fonte_ui(13.0),
            FUNDO_FOLHA,
        );
        if resp.has_focus() {
            desenhar_anel_foco(painter, geo.botao_abrir);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn desenhar_cabecalho_livro(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        ctx: &Context,
        geo: &GeometriaMapa,
        linhas_titulo: &[String],
        linhas_tese: &[String],
        fonte_tese: &FontId,
        acao: &mut Option<AcaoMapa>,
    ) {
        let conteudo = geo.conteudo;
        let deslocamento_titulo = (linhas_titulo.len().max(1) as f32 - 1.0) * 34.0;
        let titulo_rect = Rect::from_min_max(
            Pos2::new(conteudo.left(), conteudo.top()),
            Pos2::new(
                (geo.botao_abrir.left() - 24.0).max(conteudo.left()),
                conteudo.top() + 34.0 * linhas_titulo.len().max(1) as f32,
            ),
        );
        let painter_titulo = painter.with_clip_rect(painter.clip_rect().intersect(titulo_rect));
        let fonte_titulo = tema::fonte_editorial_para(ctx, 28.0);
        for (indice, linha) in linhas_titulo.iter().enumerate() {
            painter_titulo.text(
                Pos2::new(
                    conteudo.left(),
                    conteudo.top() + 17.0 + indice as f32 * 34.0,
                ),
                Align2::LEFT_CENTER,
                linha,
                fonte_titulo.clone(),
                TEXTO_PRIMARIO,
            );
        }

        painter.text(
            Pos2::new(conteudo.left(), conteudo.top() + 49.0 + deslocamento_titulo),
            Align2::LEFT_CENTER,
            &self.autores,
            tema::fonte_ui(14.0),
            TEXTO_SECUNDARIO,
        );

        let tese_top = conteudo.top() + 72.0 + deslocamento_titulo;
        let mut painter_tese = painter.clone();
        painter_tese.set_clip_rect(painter_tese.clip_rect().intersect(conteudo));
        for (indice, linha) in linhas_tese.iter().enumerate() {
            painter_tese.text(
                Pos2::new(
                    conteudo.left(),
                    tese_top + indice as f32 * ESPACO_LINHA_TEXTO + ESPACO_LINHA_TEXTO / 2.0,
                ),
                Align2::LEFT_CENTER,
                linha,
                fonte_tese.clone(),
                TEXTO_PRIMARIO,
            );
        }

        let deslocamento_tese = (linhas_tese.len().max(1) as f32 - 3.0) * ESPACO_LINHA_TEXTO;
        let deslocamento_toggle = if self.tese_tem_mais {
            ALTURA_TOGGLE_TESE
        } else {
            0.0
        };
        if self.tese_tem_mais {
            let botao_rect = Rect::from_min_size(
                Pos2::new(
                    conteudo.left(),
                    tese_top + linhas_tese.len().max(1) as f32 * ESPACO_LINHA_TEXTO + 2.0,
                ),
                Vec2::new(100.0, 18.0),
            );
            let resp = ui.interact(botao_rect, Id::new("mapa_toggle_tese"), Sense::click());
            let rotulo = if self.tese_expandida {
                "Mostrar menos"
            } else {
                "Mostrar mais"
            };
            let cor = if resp.hovered() {
                ACENTO_HOVER
            } else {
                ACENTO_TEXTO_ATIVO
            };
            painter.text(
                Pos2::new(botao_rect.left(), botao_rect.center().y),
                Align2::LEFT_CENTER,
                rotulo,
                tema::fonte_ui(13.0),
                cor,
            );
            if resp.has_focus() {
                desenhar_anel_foco(painter, botao_rect);
            }
            if resp.clicked() {
                self.tese_expandida = !self.tese_expandida;
            }
        }
        let offset_top =
            conteudo.top() + 156.0 + deslocamento_titulo + deslocamento_tese + deslocamento_toggle;
        painter.text(
            Pos2::new(conteudo.left(), offset_top + 8.0),
            Align2::LEFT_CENTER,
            self.texto_offset(),
            tema::fonte_mono(12.0),
            TEXTO_DISCRETO,
        );

        let resp = ui.interact(
            geo.botao_abrir,
            Id::new("mapa_abrir_leitor"),
            Sense::click(),
        );
        if resp.clicked() {
            *acao = Some(AcaoMapa::AbrirLeitor(self.slug.clone()));
        }
        let fundo = if resp.hovered() {
            ACENTO_HOVER
        } else {
            ACENTO_PRIMARIO
        };
        painter.rect_filled(geo.botao_abrir, RAIO_BOTAO, fundo);
        painter.text(
            geo.botao_abrir.center(),
            Align2::CENTER_CENTER,
            &self.acao_primaria,
            tema::fonte_ui(13.0),
            FUNDO_FOLHA,
        );
        if resp.has_focus() {
            desenhar_anel_foco(painter, geo.botao_abrir);
        }
    }

    fn tabela_completa(&self, painter: &Painter, conteudo: Rect) -> bool {
        let largura = conteudo.width();
        let fonte_prioridade = tema::fonte_ui(13.0);
        let maior_prioridade = self
            .capitulos
            .iter()
            .map(|capitulo| {
                largura_texto(
                    painter,
                    &capitulo.prioridade_rotulo,
                    fonte_prioridade.clone(),
                )
            })
            .fold(0.0_f32, f32::max);
        let folga_prioridade =
            largura * 0.17 - (DIAMETRO_PONTO_PRIORIDADE + 8.0 + maior_prioridade) - 12.0;
        if folga_prioridade < 0.0 {
            return false;
        }
        let fonte_estado = tema::fonte_ui(13.0);
        let maior_estado = self
            .capitulos
            .iter()
            .map(|capitulo| largura_texto(painter, &capitulo.estado, fonte_estado.clone()))
            .fold(0.0_f32, f32::max);
        let disponivel_estado = largura - (largura * 0.68 + 100.0) - 24.0;
        disponivel_estado >= maior_estado + 8.0
    }

    fn desenhar_tabela(
        &self,
        ui: &mut Ui,
        painter: &Painter,
        geo: &GeometriaMapa,
        acao: &mut Option<AcaoMapa>,
        novo_selecionado: &mut Option<u32>,
    ) {
        let conteudo = geo.conteudo;
        let prioridade_x = conteudo.left() + conteudo.width() * 0.51;
        let paginas_x = conteudo.left() + conteudo.width() * 0.68;
        let completa = self.tabela_completa(painter, conteudo);
        let cabecalho = geo.cabecalho_tabela;
        let centro_cabecalho = cabecalho.center().y;
        let fonte_cabecalho = tema::fonte_ui(12.0);
        let mut cabecalhos = vec![
            ("Capítulo", conteudo.left(), Align2::LEFT_CENTER),
            ("Prioridade", prioridade_x, Align2::LEFT_CENTER),
        ];
        if completa {
            cabecalhos.push(("Páginas", paginas_x, Align2::LEFT_CENTER));
        }
        cabecalhos.push(("Estado", conteudo.right(), Align2::RIGHT_CENTER));
        for (texto, x, align) in cabecalhos {
            painter.text(
                Pos2::new(x, centro_cabecalho),
                align,
                texto,
                fonte_cabecalho.clone(),
                TEXTO_SECUNDARIO,
            );
        }
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(conteudo.left(), cabecalho.bottom()),
                Vec2::new(conteudo.width(), 1.0),
            ),
            0.0,
            DIVISORIA,
        );

        let viewport = geo.tabela_viewport;
        let painter_tabela = painter.with_clip_rect(painter.clip_rect().intersect(viewport));
        let capitulos = self.capitulos.clone();
        for (indice, capitulo) in capitulos.iter().enumerate() {
            let Some(&linha) = geo.linhas.get(indice) else {
                continue;
            };
            let visivel = linha.intersect(viewport);
            if visivel.width() <= 0.0 || visivel.height() <= 0.0 {
                continue;
            }
            let pronto = capitulo.relatorio_pronto;
            let ativo = pronto && self.capitulo_selecionado == Some(capitulo.numero);
            let resp = ui.interact(
                visivel,
                Id::new(("mapa_capitulo", indice)),
                if pronto {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let teclado = pronto
                && resp.has_focus()
                && ui.ctx().input(|entrada| {
                    entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                });
            if pronto && (resp.clicked() || teclado) {
                *acao = Some(AcaoMapa::AbrirCapitulo {
                    numero: capitulo.numero,
                    pagina_pdf: capitulo.pagina_pdf,
                    relatorio_pronto: capitulo.relatorio_pronto,
                });
                *novo_selecionado = Some(capitulo.numero);
            }
            let resp = if completa {
                resp
            } else {
                resp.on_hover_text(capitulo.prioridade_rotulo.clone())
            };

            if ativo {
                painter_tabela.rect_filled(linha, 4.0, ACENTO_FUNDO_SUAVE);
            } else if pronto && resp.hovered() {
                painter_tabela.rect_filled(linha, 4.0, FUNDO_CHROME);
            }

            if indice > 0 {
                painter_tabela.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(conteudo.left(), linha.top() - 1.0),
                        Vec2::new(conteudo.width(), 1.0),
                    ),
                    0.0,
                    DIVISORIA,
                );
            }

            let cor_texto = if !pronto {
                TEXTO_DISCRETO
            } else if ativo {
                ACENTO_TEXTO_ATIVO
            } else {
                TEXTO_PRIMARIO
            };
            let cor_meta = if !pronto {
                TEXTO_DISCRETO
            } else if ativo {
                ACENTO_TEXTO_ATIVO
            } else {
                TEXTO_SECUNDARIO
            };
            let padding_esq = if ativo { 8.0 } else { 0.0 };
            let padding_dir = if ativo { 8.0 } else { 0.0 };
            let centro_y = linha.center().y;

            let titulo_rect = Rect::from_min_max(
                Pos2::new(linha.left() + padding_esq, linha.top()),
                Pos2::new(prioridade_x - 16.0, linha.bottom()),
            );
            let painter_titulo =
                painter_tabela.with_clip_rect(painter_tabela.clip_rect().intersect(titulo_rect));
            let fonte_cap = tema::fonte_ui(14.0);
            let linhas_titulo = quebrar_texto(
                &painter_titulo,
                &capitulo.rotulo,
                &fonte_cap,
                titulo_rect.width().max(0.0),
                1,
                true,
            );
            if let Some(texto) = linhas_titulo.first() {
                painter_titulo.text(
                    Pos2::new(titulo_rect.left(), centro_y),
                    Align2::LEFT_CENTER,
                    texto,
                    fonte_cap,
                    cor_texto,
                );
            }

            let cor_ponto = componentes::cor_prioridade(&capitulo.prioridade);
            painter_tabela.circle_filled(
                Pos2::new(prioridade_x + DIAMETRO_PONTO_PRIORIDADE / 2.0, centro_y),
                DIAMETRO_PONTO_PRIORIDADE / 2.0,
                cor_ponto,
            );
            if completa {
                painter_tabela.text(
                    Pos2::new(prioridade_x + DIAMETRO_PONTO_PRIORIDADE + 8.0, centro_y),
                    Align2::LEFT_CENTER,
                    &capitulo.prioridade_rotulo,
                    tema::fonte_ui(13.0),
                    cor_meta,
                );

                painter_tabela.text(
                    Pos2::new(paginas_x, centro_y),
                    Align2::LEFT_CENTER,
                    &capitulo.paginas_label,
                    tema::fonte_mono(12.0),
                    cor_meta,
                );
            }

            let direita = linha.right() - padding_dir;
            let estado_x = if capitulo.relatorio_pronto {
                let icone_rect = Rect::from_min_size(
                    Pos2::new(direita - 16.0, centro_y - 8.0),
                    Vec2::splat(16.0),
                );
                desenhar_icone_arrow_forward(&painter_tabela, icone_rect, cor_meta);
                icone_rect.left() - 8.0
            } else {
                direita
            };
            let estado_esquerda = if completa {
                paginas_x + 100.0
            } else {
                prioridade_x + DIAMETRO_PONTO_PRIORIDADE + 24.0
            };
            let estado_rect = Rect::from_min_max(
                Pos2::new(estado_esquerda.min(estado_x), linha.top()),
                Pos2::new(estado_x, linha.bottom()),
            );
            let painter_estado =
                painter_tabela.with_clip_rect(painter_tabela.clip_rect().intersect(estado_rect));
            painter_estado.text(
                Pos2::new(estado_x, centro_y),
                Align2::RIGHT_CENTER,
                &capitulo.estado,
                tema::fonte_ui(13.0),
                cor_meta,
            );

            if resp.has_focus() {
                desenhar_anel_foco(&painter_tabela, linha);
            }
        }

        if capitulos.is_empty() {
            painter.text(
                Pos2::new(conteudo.left(), geo.tabela.bottom() + 24.0),
                Align2::LEFT_CENTER,
                "Nenhum capítulo no mapa",
                tema::fonte_ui(13.0),
                TEXTO_SECUNDARIO,
            );
        }
    }

    fn desenhar_painel_conceitos(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        painter: &Painter,
        geo: &GeometriaMapa,
        acao: &mut Option<AcaoMapa>,
    ) {
        let clip_painel = painter.clip_rect().intersect(geo.painel_conceitos);
        let painter_painel = painter.with_clip_rect(clip_painel);
        let painel = geo.painel_conteudo;
        painter_painel.text(
            Pos2::new(painel.left(), painel.top() + 12.0),
            Align2::LEFT_CENTER,
            "Índice de conceitos",
            tema::fonte_editorial_para(ctx, 18.0),
            TEXTO_PRIMARIO,
        );

        let busca = geo.busca_conceito;
        painter_painel.rect_filled(busca, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        let centro_busca = busca.center().y;
        desenhar_icone_busca(
            &painter_painel,
            Rect::from_min_size(
                Pos2::new(busca.left() + 10.0, centro_busca - 7.5),
                Vec2::splat(15.0),
            ),
            TEXTO_SECUNDARIO,
        );
        let texto_busca = if self.busca_conceito.is_empty() {
            "Buscar conceito"
        } else {
            &self.busca_conceito
        };
        let cor_busca = if self.busca_conceito.is_empty() {
            TEXTO_SECUNDARIO
        } else {
            TEXTO_PRIMARIO
        };
        let busca_texto_rect = Rect::from_min_max(
            Pos2::new(busca.left() + 32.0, busca.top()),
            Pos2::new(busca.right() - 8.0, busca.bottom()),
        );
        let painter_busca =
            painter_painel.with_clip_rect(painter_painel.clip_rect().intersect(busca_texto_rect));
        painter_busca.text(
            Pos2::new(busca_texto_rect.left(), centro_busca),
            Align2::LEFT_CENTER,
            texto_busca,
            tema::fonte_ui(13.0),
            cor_busca,
        );
        if self.busca_conceito_focada {
            painter_painel.rect_stroke(
                busca.expand(2.0),
                RAIO_BOTAO + 2.0,
                Stroke::new(2.0_f32, ACENTO_PRIMARIO),
                StrokeKind::Outside,
            );
        }
        let busca_interativa = busca.intersect(clip_painel);
        let resp_busca = ui.interact(busca_interativa, Id::new(ID_BUSCA_CONCEITO), Sense::click());
        if resp_busca.clicked() {
            ctx.memory_mut(|memoria| memoria.request_focus(Id::new(ID_BUSCA_CONCEITO)));
            self.busca_conceito_focada = true;
        }

        let clip_lista = clip_painel.intersect(geo.conceitos_viewport);
        let painter_lista = painter.with_clip_rect(clip_lista);
        let visiveis = self.conceitos_visiveis_com_indice();
        if visiveis.is_empty() {
            let mensagem = if !self.busca_conceito.trim().is_empty() {
                "Nenhum conceito encontrado"
            } else {
                "Nenhum conceito no mapa"
            };
            let list_top = geo.conceitos_viewport.top();
            painter_lista.text(
                Pos2::new(painel.left(), list_top + ALTURA_ITEM_CONCEITO / 2.0),
                Align2::LEFT_CENTER,
                mensagem,
                tema::fonte_ui(13.0),
                TEXTO_SECUNDARIO,
            );
            return;
        }

        for (posicao, (indice_original, conceito)) in visiveis.iter().enumerate() {
            let Some(&linha) = geo.conceitos.get(posicao) else {
                continue;
            };
            let visivel = linha.intersect(clip_lista);
            if visivel.width() <= 0.0 || visivel.height() <= 0.0 {
                continue;
            }
            let multi = conceito.destinos.len() > 1;
            let chips = geo.destinos.get(posicao).cloned().unwrap_or_default();
            if !multi {
                let habilitado = conceito
                    .destinos
                    .first()
                    .is_some_and(|destino| destino.disponivel);
                let resp = ui.interact(
                    visivel,
                    Id::new(("mapa_conceito", *indice_original)),
                    if habilitado {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                let teclado = habilitado
                    && resp.has_focus()
                    && ui.ctx().input(|entrada| {
                        entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                    });
                if habilitado && (resp.clicked() || teclado) && !conceito.destinos.is_empty() {
                    *acao = Some(AcaoMapa::AbrirConceito {
                        conceito: conceito.conceito.clone(),
                        pagina_pdf: conceito.destinos[0].pagina_pdf,
                    });
                }
                if habilitado && resp.hovered() {
                    painter_lista.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(linha.left() - 4.0, linha.top()),
                            Pos2::new(linha.right() + 4.0, linha.bottom()),
                        ),
                        RAIO_BOTAO,
                        FUNDO_VIEWPORT_PDF,
                    );
                }
                if habilitado && resp.has_focus() {
                    desenhar_anel_foco(&painter_lista, linha);
                }
                let cor_nome = if habilitado {
                    TEXTO_PRIMARIO
                } else {
                    TEXTO_DISCRETO
                };
                let cor_destino = if habilitado {
                    TEXTO_SECUNDARIO
                } else {
                    TEXTO_DISCRETO
                };

                let rotulo_destino = conceito
                    .destinos
                    .first()
                    .map(|destino| destino.rotulo.as_str())
                    .unwrap_or("");
                let fonte_destino = tema::fonte_mono(12.0);
                let largura_destino =
                    largura_texto(&painter_lista, rotulo_destino, fonte_destino.clone());
                let limite_nome = (linha.right() - largura_destino - 8.0).max(linha.left());
                let nome_rect = Rect::from_min_max(
                    Pos2::new(linha.left(), linha.top()),
                    Pos2::new(limite_nome, linha.bottom()),
                );
                let painter_nome =
                    painter_lista.with_clip_rect(painter_lista.clip_rect().intersect(nome_rect));
                let fonte_conceito = tema::fonte_ui(14.0);
                let linhas_nome = quebrar_texto(
                    &painter_nome,
                    &conceito.conceito,
                    &fonte_conceito,
                    nome_rect.width().max(0.0),
                    1,
                    true,
                );
                if let Some(texto) = linhas_nome.first() {
                    painter_nome.text(
                        Pos2::new(linha.left(), linha.center().y),
                        Align2::LEFT_CENTER,
                        texto,
                        fonte_conceito,
                        cor_nome,
                    );
                }
                painter_lista.text(
                    Pos2::new(linha.right(), linha.center().y),
                    Align2::RIGHT_CENTER,
                    rotulo_destino,
                    fonte_destino,
                    cor_destino,
                );
            } else {
                let empilhado = linha.height() > ALTURA_ITEM_CONCEITO + 0.5;
                let (nome_rect, nome_y) = if empilhado {
                    (
                        Rect::from_min_max(
                            Pos2::new(linha.left(), linha.top() + PADDING_CIMA_CHIPS),
                            Pos2::new(
                                linha.right(),
                                linha.top() + PADDING_CIMA_CHIPS + ALTURA_NOME_CONCEITO_EMPILHADO,
                            ),
                        ),
                        linha.top() + PADDING_CIMA_CHIPS + ALTURA_NOME_CONCEITO_EMPILHADO / 2.0,
                    )
                } else {
                    let limite_nome = chips
                        .first()
                        .map(|chip| chip.left() - 8.0)
                        .unwrap_or(linha.right())
                        .max(linha.left());
                    (
                        Rect::from_min_max(
                            Pos2::new(linha.left(), linha.top()),
                            Pos2::new(limite_nome, linha.bottom()),
                        ),
                        linha.center().y,
                    )
                };
                let painter_nome =
                    painter_lista.with_clip_rect(painter_lista.clip_rect().intersect(nome_rect));
                let fonte_conceito = tema::fonte_ui(14.0);
                let linhas_nome = quebrar_texto(
                    &painter_nome,
                    &conceito.conceito,
                    &fonte_conceito,
                    nome_rect.width().max(0.0),
                    1,
                    true,
                );
                if let Some(texto) = linhas_nome.first() {
                    painter_nome.text(
                        Pos2::new(linha.left(), nome_y),
                        Align2::LEFT_CENTER,
                        texto,
                        fonte_conceito,
                        if conceito.destinos.iter().any(|destino| destino.disponivel) {
                            TEXTO_PRIMARIO
                        } else {
                            TEXTO_DISCRETO
                        },
                    );
                }
                for (indice_destino, chip_rect) in chips.iter().enumerate() {
                    let Some(destino) = conceito.destinos.get(indice_destino) else {
                        continue;
                    };
                    let chip_visivel = chip_rect.intersect(clip_lista);
                    if chip_visivel.width() <= 0.0 || chip_visivel.height() <= 0.0 {
                        continue;
                    }
                    let habilitado = destino.disponivel;
                    let resp = ui.interact(
                        chip_visivel,
                        Id::new(("mapa_destino", *indice_original, indice_destino)),
                        if habilitado {
                            Sense::click()
                        } else {
                            Sense::hover()
                        },
                    );
                    let teclado = habilitado
                        && resp.has_focus()
                        && ui.ctx().input(|entrada| {
                            entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                        });
                    if habilitado && (resp.clicked() || teclado) {
                        *acao = Some(AcaoMapa::AbrirConceito {
                            conceito: conceito.conceito.clone(),
                            pagina_pdf: destino.pagina_pdf,
                        });
                    }
                    let (fundo, cor_texto) = if !habilitado {
                        (FUNDO_VIEWPORT_PDF, TEXTO_DISCRETO)
                    } else if resp.hovered() || resp.has_focus() {
                        (ACENTO_PRIMARIO, FUNDO_FOLHA)
                    } else {
                        (ACENTO_FUNDO_SUAVE, ACENTO_TEXTO_ATIVO)
                    };
                    painter_lista.rect_filled(*chip_rect, 4.0, fundo);
                    let painter_chip = painter_lista
                        .with_clip_rect(painter_lista.clip_rect().intersect(*chip_rect));
                    painter_chip.text(
                        chip_rect.center(),
                        Align2::CENTER_CENTER,
                        &destino.rotulo,
                        tema::fonte_mono(12.0),
                        cor_texto,
                    );
                    if habilitado && resp.has_focus() {
                        desenhar_anel_foco(&painter_chip, *chip_rect);
                    }
                }
            }

            if posicao + 1 < visiveis.len() {
                painter_lista.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(linha.left(), linha.bottom()),
                        Vec2::new(linha.width(), 1.0),
                    ),
                    0.0,
                    DIVISORIA,
                );
            }
        }
    }
}

fn limpar_texto_mapa(texto: &str) -> String {
    sanitizar_markdown(texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn limpar_tese_mapa(texto: &str) -> String {
    let base = sanitizar_markdown(texto);
    separar_lista_numerada(&base)
        .lines()
        .map(str::trim)
        .filter(|linha| !linha.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn linhas_da_tese(painter: &Painter, tese: &str, fonte: &FontId, largura_max: f32) -> Vec<String> {
    if tese.trim().is_empty() {
        return Vec::new();
    }
    let mut linhas = Vec::new();
    for bloco in tese.lines() {
        let bloco = bloco.trim();
        if bloco.is_empty() {
            continue;
        }
        let mut quebradas = quebrar_texto(painter, bloco, fonte, largura_max, usize::MAX, false);
        linhas.append(&mut quebradas);
    }
    linhas
}

fn linhas_da_tese_cortada(
    painter: &Painter,
    linhas: &[String],
    fonte: &FontId,
    largura_max: f32,
) -> Vec<String> {
    let mut cortadas = linhas
        .iter()
        .take(TESE_MAX_LINHAS)
        .cloned()
        .collect::<Vec<_>>();
    if let Some(ultima) = cortadas.last_mut() {
        *ultima = truncar_linha_com_reticencia(painter, ultima, fonte, largura_max);
    }
    cortadas
}

fn truncar_linha_com_reticencia(
    painter: &Painter,
    linha: &str,
    fonte: &FontId,
    largura_max: f32,
) -> String {
    let mut base = linha
        .trim_end_matches(|c: char| c == '.' || c == '…' || c.is_whitespace())
        .to_string();
    if base.is_empty() {
        return "…".to_string();
    }
    loop {
        let candidato = format!("{base}…");
        if largura_texto(painter, &candidato, fonte.clone()) <= largura_max
            || base.chars().count() <= 1
        {
            return candidato;
        }
        base.pop();
        while base.ends_with(['.', '…', ' ']) {
            base.pop();
        }
    }
}

fn estimar_linhas_tese(tese: &str) -> usize {
    if tese.trim().is_empty() {
        return 1;
    }
    let estimativa = (tese.chars().count() as f32 / 86.0).ceil() as usize;
    estimativa.clamp(1, 6)
}

fn largura_destino_estimada(rotulo: &str) -> f32 {
    rotulo.chars().count() as f32 * 7.2 + 12.0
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

fn ponto_icone(origem: Pos2, tamanho: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(origem.x + x * tamanho / 24.0, origem.y + y * tamanho / 24.0)
}

fn linha_icone(painter: &Painter, origem: Pos2, tamanho: f32, pontos: &[(f32, f32)], cor: Color32) {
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

fn desenhar_icone_quiz(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    circulo_icone(painter, o, t, 12.0, 12.0, 9.0, cor);
    linha_icone(
        painter,
        o,
        t,
        &[
            (9.5, 9.0),
            (10.5, 7.0),
            (12.5, 6.5),
            (14.5, 8.0),
            (14.0, 10.0),
            (12.0, 11.5),
            (12.0, 13.5),
        ],
        cor,
    );
    circulo_icone(painter, o, t, 12.0, 16.5, 0.4, cor);
}

fn desenhar_icone_voltar(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(20.0, 12.0), (4.0, 12.0)], cor);
    linha_icone(
        painter,
        o,
        t,
        &[(10.0, 6.0), (4.0, 12.0), (10.0, 18.0)],
        cor,
    );
}

fn desenhar_icone_arrow_forward(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(4.0, 12.0), (20.0, 12.0)], cor);
    linha_icone(
        painter,
        o,
        t,
        &[(14.0, 6.0), (20.0, 12.0), (14.0, 18.0)],
        cor,
    );
}

fn desenhar_icone_busca(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    circulo_icone(painter, o, t, 10.5, 10.5, 6.5, cor);
    linha_icone(painter, o, t, &[(15.5, 15.5), (21.0, 21.0)], cor);
}

pub fn geometria_1440() -> GeometriaMapa {
    let tela = TelaMapa::da_fixture();
    tela.geometria()
}
