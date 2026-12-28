use egui::{
    Align2, Color32, Context, Event, FontId, Id, Key, Painter, PointerButton, Pos2, Rect, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::biblioteca::ResumoLivro;
use crate::modelos::{CitacaoPagina, ConceitoIndice, Prioridade};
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
const ESPACO_ENTRE_LINHAS_TABELA: f32 = 1.0;
const ALTURA_CHIP_DESTINO: f32 = 20.0;
const GAP_CHIP_DESTINO: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinoConceito {
    pub rotulo: String,
    pub pagina_pdf: Option<u32>,
}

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
    pub linhas: Vec<Rect>,
    pub painel_conceitos: Rect,
    pub painel_conteudo: Rect,
    pub busca_conceito: Rect,
    pub conceitos: Vec<Rect>,
    pub destinos: Vec<Vec<Rect>>,
    pub seletor_livro: Rect,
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
    pub ultima_acao: Option<AcaoMapa>,
    pub tem_mapa: bool,
    pub estado_vazio_titulo: String,
    pub estado_vazio_subtitulo: String,
    linhas_tese: usize,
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
            ultima_acao: self.ultima_acao.clone(),
            tem_mapa: self.tem_mapa,
            estado_vazio_titulo: self.estado_vazio_titulo.clone(),
            estado_vazio_subtitulo: self.estado_vazio_subtitulo.clone(),
            linhas_tese: self.linhas_tese,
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

fn converter_pagina(pagina_impressa: u32, offset: Option<i32>) -> Option<u32> {
    let deslocamento = offset?;
    let convertida = pagina_impressa as i64 + deslocamento as i64;
    if convertida > 0 && convertida <= u32::MAX as i64 {
        Some(convertida as u32)
    } else {
        None
    }
}

fn rotulo_intervalo(prefixo: &str, inicio: u32, fim: Option<u32>) -> String {
    match fim {
        Some(f) if f != inicio && inicio > 0 => format!("{prefixo} {inicio}–{f}"),
        _ => format!("{prefixo} {inicio}"),
    }
}

fn numeros_do_texto(texto: &str) -> Vec<u32> {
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

fn destino_de_citacao(citacao: &CitacaoPagina, offset: Option<i32>) -> DestinoConceito {
    let explicita_pdf = citacao.explicita_pdf
        || (citacao.pagina_impressa_inicio.is_none() && citacao.pagina_pdf_inicio.is_some());
    if explicita_pdf {
        let inicio = citacao
            .pagina_pdf_inicio
            .or(citacao.pagina_impressa_inicio)
            .unwrap_or(0);
        let fim = citacao.pagina_pdf_fim.or(citacao.pagina_pdf_inicio);
        return DestinoConceito {
            rotulo: rotulo_intervalo("PDF", inicio, fim),
            pagina_pdf: citacao.pagina_pdf_inicio.filter(|pagina| *pagina > 0),
        };
    }
    let inicio = citacao
        .pagina_impressa_inicio
        .or(citacao.pagina_pdf_inicio)
        .unwrap_or(0);
    let fim = citacao.pagina_impressa_fim.or(citacao.pagina_impressa_inicio);
    let pagina_pdf = citacao
        .pagina_pdf_inicio
        .or_else(|| converter_pagina(inicio, offset))
        .filter(|pagina| *pagina > 0);
    DestinoConceito {
        rotulo: rotulo_intervalo("p.", inicio, fim),
        pagina_pdf,
    }
}

fn destinos_das_paginas_texto(paginas: &str, offset: Option<i32>) -> Vec<DestinoConceito> {
    let mut destinos = Vec::new();
    for pedaco in paginas.split([',', ';']) {
        let token = pedaco.trim();
        if token.is_empty() {
            continue;
        }
        let numeros = numeros_do_texto(token);
        if numeros.is_empty() {
            continue;
        }
        let explicita_pdf = token.to_lowercase().contains("pdf");
        if explicita_pdf {
            let inicio = numeros[0];
            let fim = numeros.get(1).copied();
            destinos.push(DestinoConceito {
                rotulo: rotulo_intervalo("PDF", inicio, fim),
                pagina_pdf: Some(inicio).filter(|pagina| *pagina > 0),
            });
        } else {
            let inicio = numeros[0];
            let fim = numeros.get(1).copied();
            destinos.push(DestinoConceito {
                rotulo: rotulo_intervalo("p.", inicio, fim),
                pagina_pdf: converter_pagina(inicio, offset),
            });
        }
    }
    destinos
}

fn destinos_do_conceito(conceito: &ConceitoIndice, offset: Option<i32>) -> Vec<DestinoConceito> {
    if !conceito.citacoes.is_empty() {
        return conceito
            .citacoes
            .iter()
            .map(|citacao| destino_de_citacao(citacao, offset))
            .collect();
    }
    destinos_das_paginas_texto(&conceito.paginas, offset)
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
        .map(|valor| valor.contains("pronto") || valor.contains("concluído") || valor.contains("concluido"))
        .unwrap_or(false);
    arquivo_valido || status_pronto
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
            ultima_acao: None,
            tem_mapa: true,
            estado_vazio_titulo: "Mapa do livro ainda não gerado".to_string(),
            estado_vazio_subtitulo:
                "Gere o mapa para organizar capítulos, prioridades e conceitos.".to_string(),
            linhas_tese,
            largura_botao_abrir: 104.0,
            larguras_destinos: Vec::new(),
        }
    }

    pub fn de_resumo(resumo: &ResumoLivro) -> Self {
        let fixture = fixtures::mapa_livro();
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
                let paginas_label = if capitulo.paginas_fim > capitulo.paginas_inicio {
                    format!("pp. {}–{}", capitulo.paginas_inicio, capitulo.paginas_fim)
                } else {
                    format!("p. {}", capitulo.paginas_inicio)
                };
                let relatorio_pronto = capitulo_tem_relatorio(
                    capitulo.arquivo.as_deref(),
                    capitulo.status.as_deref(),
                );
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
                    pagina_pdf: converter_pagina(capitulo.paginas_inicio, offset_pdf),
                });
            }
            for conceito in &mapa.conceitos {
                conceitos.push(ItemConceitoMapa {
                    conceito: conceito.conceito.clone(),
                    destinos: destinos_do_conceito(conceito, offset_pdf),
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
        let breadcrumb = if tem_mapa {
            vec![
                "Biblioteca".to_string(),
                titulo.clone(),
                "Mapa do livro".to_string(),
            ]
        } else {
            vec![
                "Biblioteca".to_string(),
                titulo.clone(),
                "Mapa do livro".to_string(),
            ]
        };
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
            ultima_acao: None,
            tem_mapa,
            estado_vazio_titulo: "Mapa do livro ainda não gerado".to_string(),
            estado_vazio_subtitulo:
                "Gere o mapa para organizar capítulos, prioridades e conceitos.".to_string(),
            linhas_tese,
            largura_botao_abrir: 104.0,
            larguras_destinos: Vec::new(),
        }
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
        let tela = Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0));
        let principal = Rect::from_min_max(
            Pos2::new(tela.left() + LARGURA_SIDEBAR_PRINCIPAL, tela.top() + ALTURA_CHROME),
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

        let linhas_tese = self.linhas_tese.max(1) as f32;
        let deslocamento_tese = (linhas_tese - 3.0) * ESPACO_LINHA_TEXTO;
        let cabecalho_tabela_top = conteudo_top + 206.0 + deslocamento_tese;
        let cabecalho_tabela = Rect::from_min_size(
            Pos2::new(conteudo_left, cabecalho_tabela_top),
            Vec2::new(largura_conteudo, ALTURA_CABECALHO_TABELA),
        );

        let linhas_top = cabecalho_tabela.bottom() + ESPACO_ENTRE_LINHAS_TABELA;
        let mut linhas = Vec::with_capacity(self.capitulos.len());
        for indice in 0..self.capitulos.len() {
            let top = linhas_top
                + indice as f32 * (ALTURA_LINHA_TABELA + ESPACO_ENTRE_LINHAS_TABELA);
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
                + self.capitulos.len() as f32
                    * (ALTURA_LINHA_TABELA + ESPACO_ENTRE_LINHAS_TABELA)
                - ESPACO_ENTRE_LINHAS_TABELA
        };
        let tabela = Rect::from_min_size(
            Pos2::new(conteudo_left, cabecalho_tabela_top),
            Vec2::new(largura_conteudo, altura_tabela),
        );

        let painel_conteudo = Rect::from_min_max(
            Pos2::new(painel_x + 1.0 + PADDING_CONTEUDO_Y, area.top() + PADDING_CONTEUDO_Y),
            Pos2::new(area.right() - PADDING_CONTEUDO_Y, area.bottom() - PADDING_CONTEUDO_Y),
        );
        let busca_top = painel_conteudo.top() + 24.0 + 8.0;
        let busca_conceito = Rect::from_min_size(
            Pos2::new(painel_conteudo.left(), busca_top),
            Vec2::new(painel_conteudo.width().max(0.0), ALTURA_BUSCA_CONCEITO),
        );

        let conceitos_visiveis = self.conceitos_visiveis_com_indice();
        let lista_top = busca_conceito.bottom() + 16.0;
        let mut conceitos = Vec::with_capacity(conceitos_visiveis.len());
        let mut destinos = Vec::with_capacity(conceitos_visiveis.len());
        for (posicao, (indice_original, conceito)) in
            conceitos_visiveis.iter().enumerate()
        {
            let top = lista_top
                + posicao as f32 * (ALTURA_ITEM_CONCEITO + ESPACO_ENTRE_LINHAS_TABELA);
            let linha = Rect::from_min_size(
                Pos2::new(painel_conteudo.left(), top),
                Vec2::new(painel_conteudo.width().max(0.0), ALTURA_ITEM_CONCEITO),
            );
            conceitos.push(linha);
            let mut chips = Vec::new();
            if conceito.destinos.len() > 1 {
                let larguras = self
                    .larguras_destinos
                    .get(*indice_original)
                    .cloned()
                    .unwrap_or_else(|| {
                        conceito
                            .destinos
                            .iter()
                            .map(|destino| largura_destino_estimada(&destino.rotulo))
                            .collect()
                    });
                let total: f32 = larguras.iter().sum::<f32>()
                    + GAP_CHIP_DESTINO * (larguras.len().saturating_sub(1)) as f32;
                let mut x = linha.right() - total;
                for largura in larguras {
                    chips.push(Rect::from_min_size(
                        Pos2::new(
                            x,
                            linha.center().y - ALTURA_CHIP_DESTINO / 2.0,
                        ),
                        Vec2::new(largura, ALTURA_CHIP_DESTINO),
                    ));
                    x += largura + GAP_CHIP_DESTINO;
                }
            }
            destinos.push(chips);
        }

        // Geometria da sidebar (coordenadas absolutas da janela).
        let seletor_livro = Rect::from_min_size(Pos2::new(12.0, 56.0), Vec2::new(208.0, 50.0));
        let nav_top = 56.0 + 50.0 + 24.0;
        let item_mapa = Rect::from_min_size(Pos2::new(8.0, nav_top), Vec2::new(216.0, 32.0));
        let item_estudio =
            Rect::from_min_size(Pos2::new(8.0, nav_top + 36.0), Vec2::new(216.0, 32.0));
        let item_fixacao =
            Rect::from_min_size(Pos2::new(8.0, nav_top + 72.0), Vec2::new(216.0, 32.0));
        let voltar = Rect::from_min_size(Pos2::new(16.0, 867.0), Vec2::new(200.0, 16.0));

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
            linhas,
            painel_conceitos,
            painel_conteudo,
            busca_conceito,
            conceitos,
            destinos,
            seletor_livro,
            item_mapa,
            item_estudio,
            item_fixacao,
            voltar,
        }
    }

    pub fn mostrar(&mut self, ctx: &Context) {
        tema::aplicar_tema(ctx);
        let tela_rect = ctx.screen_rect();
        let principal = Rect::from_min_max(
            Pos2::new(
                tela_rect.left() + LARGURA_SIDEBAR_PRINCIPAL,
                tela_rect.top() + ALTURA_CHROME,
            ),
            tela_rect.max,
        );
        self.processar_entrada_busca(ctx, principal);

        let breadcrumb: Vec<&str> = if self.breadcrumb.is_empty() {
            vec!["Biblioteca", "Mapa do livro"]
        } else {
            self.breadcrumb.iter().map(String::as_str).collect()
        };
        chrome::desenhar_barra_superior(
            ctx,
            &ConfigChrome {
                breadcrumb: &breadcrumb,
                mostrar_busca: true,
                texto_busca: &self.texto_busca,
                acao_direita: None,
                largura_busca: Some(LARGURA_BUSCA_SUPERIOR),
            },
        );

        chrome::desenhar_sidebar_base(ctx, LARGURA_SIDEBAR_PRINCIPAL, |ui| {
            self.desenhar_sidebar(ui);
        });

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
    }

    fn rect_busca_conceito(&self, area: Rect) -> Rect {
        self.calcular_layout(area).busca_conceito
    }

    fn processar_entrada_busca(&mut self, ctx: &Context, area: Rect) {
        let rect_busca = self.rect_busca_conceito(area);
        let (clique_busca, clique_fora, eventos) = ctx.input(|entrada| {
            let clicou = entrada.pointer.button_clicked(PointerButton::Primary);
            let posicao = entrada.pointer.interact_pos();
            let dentro = posicao.map_or(false, |pos| rect_busca.contains(pos));
            (clicou && dentro, clicou && !dentro, entrada.events.clone())
        });

        if clique_fora {
            self.busca_conceito_focada = false;
        }
        if clique_busca {
            self.busca_conceito_focada = true;
        }

        for evento in eventos {
            match evento {
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    if self.busca_conceito_focada || !self.busca_conceito.is_empty() {
                        self.busca_conceito.clear();
                        self.busca_conceito_focada = false;
                    }
                }
                Event::Text(texto) => {
                    if self.busca_conceito_focada {
                        self.busca_conceito.push_str(&texto);
                    }
                }
                Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    if self.busca_conceito_focada {
                        self.busca_conceito.pop();
                    }
                }
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => {
                    if self.busca_conceito_focada {
                        self.busca_conceito_focada = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn desenhar_sidebar(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let painter = ui.painter().clone();
        let mut nova_acao: Option<AcaoMapa> = None;

        let seletor = Rect::from_min_size(
            Pos2::new(area.left() + 4.0, area.top()),
            Vec2::new((area.width() - 8.0).max(0.0), 50.0),
        );
        let resp_seletor = ui.interact(seletor, Id::new("mapa_seletor_livro"), Sense::click());
        painter.rect_filled(seletor, RAIO_BOTAO, FUNDO_PRINCIPAL);
        painter.rect_stroke(
            seletor,
            RAIO_BOTAO,
            Stroke::new(1.0_f32, DIVISORIA),
            StrokeKind::Inside,
        );
        let x_texto = seletor.left() + 8.0;
        let largura_texto_livro = (seletor.width() - 16.0 - 16.0 - 8.0).max(0.0);
        let fonte_livro = tema::fonte_ui(13.0);
        let linhas_livro = quebrar_texto(
            &painter,
            &self.livro,
            &fonte_livro,
            largura_texto_livro,
            1,
            true,
        );
        if let Some(linha) = linhas_livro.first() {
            painter.text(
                Pos2::new(x_texto, seletor.top() + 9.0),
                Align2::LEFT_CENTER,
                linha,
                fonte_livro,
                TEXTO_PRIMARIO,
            );
        }
        painter.text(
            Pos2::new(x_texto, seletor.top() + 27.0),
            Align2::LEFT_CENTER,
            &self.edicao,
            tema::fonte_mono(12.0),
            TEXTO_SECUNDARIO,
        );
        desenhar_icone_unfold(
            &painter,
            Rect::from_min_size(
                Pos2::new(seletor.right() - 8.0 - 16.0, seletor.center().y - 8.0),
                Vec2::splat(16.0),
            ),
            TEXTO_SECUNDARIO,
        );
        if resp_seletor.has_focus() {
            desenhar_anel_foco(&painter, seletor);
        }

        let nav_top = area.top() + 50.0 + 24.0;
        let itens = ["Mapa do livro", "Estúdio de leitura", "Perguntas de fixação"];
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
                Pos2::new(
                    x_meta + DIAMETRO_PONTO_PRIORIDADE + 8.0,
                    centro_y,
                ),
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
        let fonte_tese = tema::fonte_ui(14.0);
        let linhas_tese = quebrar_texto(
            &painter,
            &self.tese_central,
            &fonte_tese,
            LARGURA_TESE_MAX,
            6,
            true,
        );
        self.linhas_tese = linhas_tese.len().max(1);

        let fonte_botao = tema::fonte_ui(13.0);
        let largura_texto_botao =
            largura_texto(&painter, &self.acao_primaria, fonte_botao.clone());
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

        let geo = self.calcular_layout(area);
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
                &linhas_tese,
                &fonte_tese,
                &mut nova_acao,
            );
            self.desenhar_tabela(&mut *ui, &painter, &geo, &mut nova_acao, &mut novo_selecionado);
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
        painter_titulo.set_clip_rect(
            painter_titulo.clip_rect().intersect(geo.conteudo),
        );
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
        linhas_tese: &[String],
        fonte_tese: &FontId,
        acao: &mut Option<AcaoMapa>,
    ) {
        let conteudo = geo.conteudo;
        let titulo_rect = Rect::from_min_max(
            Pos2::new(conteudo.left(), conteudo.top()),
            Pos2::new(
                (geo.botao_abrir.left() - 24.0).max(conteudo.left()),
                conteudo.top() + 34.0,
            ),
        );
        let painter_titulo = painter.with_clip_rect(painter.clip_rect().intersect(titulo_rect));
        painter_titulo.text(
            Pos2::new(conteudo.left(), conteudo.top() + 17.0),
            Align2::LEFT_CENTER,
            &self.titulo,
            tema::fonte_editorial_para(ctx, 28.0),
            TEXTO_PRIMARIO,
        );

        painter.text(
            Pos2::new(conteudo.left(), conteudo.top() + 49.0),
            Align2::LEFT_CENTER,
            &self.autores,
            tema::fonte_ui(14.0),
            TEXTO_SECUNDARIO,
        );

        let tese_top = conteudo.top() + 72.0;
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

        let deslocamento_tese = (self.linhas_tese.max(1) as f32 - 3.0) * ESPACO_LINHA_TEXTO;
        let offset_top = conteudo.top() + 156.0 + deslocamento_tese;
        painter.text(
            Pos2::new(conteudo.left(), offset_top + 8.0),
            Align2::LEFT_CENTER,
            self.texto_offset(),
            tema::fonte_mono(12.0),
            TEXTO_DISCRETO,
        );

        let resp = ui.interact(geo.botao_abrir, Id::new("mapa_abrir_leitor"), Sense::click());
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
        let cabecalho = geo.cabecalho_tabela;
        let centro_cabecalho = cabecalho.center().y;
        let fonte_cabecalho = tema::fonte_ui(12.0);
        for (texto, x, align) in [
            ("Capítulo", conteudo.left(), Align2::LEFT_CENTER),
            ("Prioridade", prioridade_x, Align2::LEFT_CENTER),
            ("Páginas", paginas_x, Align2::LEFT_CENTER),
            ("Estado", conteudo.right(), Align2::RIGHT_CENTER),
        ] {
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

        let capitulos = self.capitulos.clone();
        for (indice, capitulo) in capitulos.iter().enumerate() {
            let Some(&linha) = geo.linhas.get(indice) else {
                continue;
            };
            let ativo = self.capitulo_selecionado == Some(capitulo.numero);
            let resp = ui.interact(
                linha,
                Id::new(("mapa_capitulo", indice)),
                Sense::click(),
            );
            let teclado = resp.has_focus()
                && ui.ctx().input(|entrada| {
                    entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                });
            if resp.clicked() || teclado {
                *acao = Some(AcaoMapa::AbrirCapitulo {
                    numero: capitulo.numero,
                    pagina_pdf: capitulo.pagina_pdf,
                    relatorio_pronto: capitulo.relatorio_pronto,
                });
                *novo_selecionado = Some(capitulo.numero);
            }

            if ativo {
                painter.rect_filled(linha, 4.0, ACENTO_FUNDO_SUAVE);
            } else if resp.hovered() {
                painter.rect_filled(linha, 4.0, FUNDO_CHROME);
            }

            if indice > 0 {
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(conteudo.left(), linha.top() - 1.0),
                        Vec2::new(conteudo.width(), 1.0),
                    ),
                    0.0,
                    DIVISORIA,
                );
            }

            let cor_texto = if ativo {
                ACENTO_TEXTO_ATIVO
            } else {
                TEXTO_PRIMARIO
            };
            let cor_meta = if ativo {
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
                painter.with_clip_rect(painter.clip_rect().intersect(titulo_rect));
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
            painter.circle_filled(
                Pos2::new(prioridade_x + DIAMETRO_PONTO_PRIORIDADE / 2.0, centro_y),
                DIAMETRO_PONTO_PRIORIDADE / 2.0,
                cor_ponto,
            );
            painter.text(
                Pos2::new(
                    prioridade_x + DIAMETRO_PONTO_PRIORIDADE + 8.0,
                    centro_y,
                ),
                Align2::LEFT_CENTER,
                &capitulo.prioridade_rotulo,
                tema::fonte_ui(13.0),
                cor_meta,
            );

            painter.text(
                Pos2::new(paginas_x, centro_y),
                Align2::LEFT_CENTER,
                &capitulo.paginas_label,
                tema::fonte_mono(12.0),
                cor_meta,
            );

            let direita = linha.right() - padding_dir;
            let icone_rect = Rect::from_min_size(
                Pos2::new(direita - 16.0, centro_y - 8.0),
                Vec2::splat(16.0),
            );
            desenhar_icone_arrow_forward(painter, icone_rect, cor_meta);
            let estado_x = icone_rect.left() - 8.0;
            let estado_rect = Rect::from_min_max(
                Pos2::new(paginas_x + 100.0, linha.top()),
                Pos2::new(estado_x, linha.bottom()),
            );
            let painter_estado =
                painter.with_clip_rect(painter.clip_rect().intersect(estado_rect));
            painter_estado.text(
                Pos2::new(estado_x, centro_y),
                Align2::RIGHT_CENTER,
                &capitulo.estado,
                tema::fonte_ui(13.0),
                cor_meta,
            );

            if resp.has_focus() {
                desenhar_anel_foco(painter, linha);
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
        let painel = geo.painel_conteudo;
        painter.text(
            Pos2::new(painel.left(), painel.top() + 12.0),
            Align2::LEFT_CENTER,
            "Índice de conceitos",
            tema::fonte_editorial_para(ctx, 18.0),
            TEXTO_PRIMARIO,
        );

        let busca = geo.busca_conceito;
        painter.rect_filled(busca, RAIO_BOTAO, FUNDO_VIEWPORT_PDF);
        let centro_busca = busca.center().y;
        desenhar_icone_busca(
            painter,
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
            painter.with_clip_rect(painter.clip_rect().intersect(busca_texto_rect));
        painter_busca.text(
            Pos2::new(busca_texto_rect.left(), centro_busca),
            Align2::LEFT_CENTER,
            texto_busca,
            tema::fonte_ui(13.0),
            cor_busca,
        );
        if self.busca_conceito_focada {
            painter.rect_stroke(
                busca.expand(2.0),
                RAIO_BOTAO + 2.0,
                Stroke::new(2.0_f32, ACENTO_PRIMARIO),
                StrokeKind::Outside,
            );
        }
        let _ = ui.interact(busca, Id::new("mapa_busca_conceito"), Sense::click());

        let visiveis = self.conceitos_visiveis_com_indice();
        if visiveis.is_empty() {
            let mensagem = if !self.busca_conceito.trim().is_empty() {
                "Nenhum conceito encontrado"
            } else {
                "Nenhum conceito no mapa"
            };
            let list_top = busca.bottom() + 16.0;
            painter.text(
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
            let multi = conceito.destinos.len() > 1;
            if !multi {
                let resp = ui.interact(
                    linha,
                    Id::new(("mapa_conceito", *indice_original)),
                    Sense::click(),
                );
                let teclado = resp.has_focus()
                    && ui.ctx().input(|entrada| {
                        entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                    });
                if (resp.clicked() || teclado) && !conceito.destinos.is_empty() {
                    *acao = Some(AcaoMapa::AbrirConceito {
                        conceito: conceito.conceito.clone(),
                        pagina_pdf: conceito.destinos[0].pagina_pdf,
                    });
                }
                if resp.hovered() {
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(linha.left() - 4.0, linha.top()),
                            Pos2::new(linha.right() + 4.0, linha.bottom()),
                        ),
                        RAIO_BOTAO,
                        FUNDO_VIEWPORT_PDF,
                    );
                }
                if resp.has_focus() {
                    desenhar_anel_foco(painter, linha);
                }

                let rotulo_destino = conceito
                    .destinos
                    .first()
                    .map(|destino| destino.rotulo.as_str())
                    .unwrap_or("");
                let fonte_destino = tema::fonte_mono(12.0);
                let largura_destino = largura_texto(painter, rotulo_destino, fonte_destino.clone());
                let limite_nome = (linha.right() - largura_destino - 8.0).max(linha.left());
                let nome_rect = Rect::from_min_max(
                    Pos2::new(linha.left(), linha.top()),
                    Pos2::new(limite_nome, linha.bottom()),
                );
                let painter_nome =
                    painter.with_clip_rect(painter.clip_rect().intersect(nome_rect));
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
                        TEXTO_PRIMARIO,
                    );
                }
                painter.text(
                    Pos2::new(linha.right(), linha.center().y),
                    Align2::RIGHT_CENTER,
                    rotulo_destino,
                    fonte_destino,
                    TEXTO_SECUNDARIO,
                );
            } else {
                let chips = geo
                    .destinos
                    .get(posicao)
                    .cloned()
                    .unwrap_or_default();
                let limite_nome = chips
                    .first()
                    .map(|chip| chip.left() - 8.0)
                    .unwrap_or(linha.right());
                let nome_rect = Rect::from_min_max(
                    Pos2::new(linha.left(), linha.top()),
                    Pos2::new(limite_nome.max(linha.left()), linha.bottom()),
                );
                let painter_nome =
                    painter.with_clip_rect(painter.clip_rect().intersect(nome_rect));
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
                        TEXTO_PRIMARIO,
                    );
                }
                for (indice_destino, chip_rect) in chips.iter().enumerate() {
                    let Some(destino) = conceito.destinos.get(indice_destino) else {
                        continue;
                    };
                    let resp = ui.interact(
                        *chip_rect,
                        Id::new((
                            "mapa_destino",
                            *indice_original,
                            indice_destino,
                        )),
                        Sense::click(),
                    );
                    let teclado = resp.has_focus()
                        && ui.ctx().input(|entrada| {
                            entrada.key_pressed(Key::Enter) || entrada.key_pressed(Key::Space)
                        });
                    if resp.clicked() || teclado {
                        *acao = Some(AcaoMapa::AbrirConceito {
                            conceito: conceito.conceito.clone(),
                            pagina_pdf: destino.pagina_pdf,
                        });
                    }
                    let (fundo, cor_texto) = if resp.hovered() || resp.has_focus() {
                        (ACENTO_PRIMARIO, FUNDO_FOLHA)
                    } else {
                        (ACENTO_FUNDO_SUAVE, ACENTO_TEXTO_ATIVO)
                    };
                    painter.rect_filled(*chip_rect, 4.0, fundo);
                    painter.text(
                        chip_rect.center(),
                        Align2::CENTER_CENTER,
                        &destino.rotulo,
                        tema::fonte_mono(12.0),
                        cor_texto,
                    );
                }
            }

            if posicao + 1 < visiveis.len() {
                painter.rect_filled(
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

fn desenhar_icone_unfold(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(5.0, 9.0), (12.0, 4.0), (19.0, 9.0)], cor);
    linha_icone(painter, o, t, &[(5.0, 15.0), (12.0, 20.0), (19.0, 15.0)], cor);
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
    linha_icone(painter, o, t, &[(10.0, 6.0), (4.0, 12.0), (10.0, 18.0)], cor);
}

fn desenhar_icone_arrow_forward(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(4.0, 12.0), (20.0, 12.0)], cor);
    linha_icone(painter, o, t, &[(14.0, 6.0), (20.0, 12.0), (14.0, 18.0)], cor);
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
