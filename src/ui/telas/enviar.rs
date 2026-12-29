use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use egui::{
    Align2, Color32, Context, Event, FontId, Id, Key, Painter, PointerButton, Pos2, Rect, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::ingestao::{ingerir_livro, PedidoIngestao, ResultadoIngestao};
use crate::modelos::PerfilCompressao;
use crate::ui::chrome::{self, ConfigChrome};
use crate::ui::fixtures;
use crate::ui::tema::{
    self, ACENTO_FUNDO_SUAVE, ACENTO_HOVER, ACENTO_PRIMARIO, ACENTO_TEXTO_ATIVO, DIVISORIA,
    FUNDO_CHROME, FUNDO_FOLHA, FUNDO_PRINCIPAL, RAIO_BOTAO, TEXTO_DISCRETO, TEXTO_PRIMARIO,
    TEXTO_SECUNDARIO,
};

pub const LARGURA_FORMULARIO_MAX: f32 = 640.0;
pub const PADDING_FORMULARIO: f32 = 32.0;
pub const LARGURA_CAMPO_OFFSET: f32 = 96.0;
pub const ALTURA_CAMPO_OFFSET: f32 = 32.0;
pub const ALTURA_OPCAO_PERFIL: f32 = 44.0;
pub const ALTURA_AREA_ARQUIVO: f32 = 66.0;
pub const ALTURA_BOTAO_ACAO: f32 = 32.0;
pub const ALTURA_TEXTAREA_OBJETIVO: f32 = 84.0;
pub const GAP_SECOES: f32 = 24.0;
pub const GAP_COLUNAS_PERFIL: f32 = 16.0;
pub const LARGURA_BUSCA: f32 = 320.0;

pub const MSG_ARQUIVO_AUSENTE: &str = "Selecione um arquivo PDF ou EPUB para gerar o mapa.";
pub const MSG_FORMATO_INVALIDO: &str =
    "Formato não suportado. Escolha um arquivo .pdf ou .epub.";
pub const MSG_PDF_INVALIDO: &str =
    "Arquivo PDF inválido ou corrompido. Selecione um PDF válido.";
pub const MSG_EPUB_INVALIDO: &str =
    "Arquivo EPUB inválido ou corrompido. Selecione um EPUB válido.";
pub const MSG_ARQUIVO_NAO_ENCONTRADO: &str = "Arquivo não encontrado no disco.";
pub const MSG_OBJETIVO_VAZIO: &str =
    "Informe o objetivo de leitura antes de gerar o mapa.";
pub const MSG_OFFSET_INVALIDO: &str =
    "Informe um número inteiro para o offset (ex.: 14) ou deixe em branco.";
pub const MSG_INGESTAO_INTERROMPIDA: &str =
    "A ingestão foi interrompida antes de concluir. Tente novamente.";
pub const MSG_PREEXISTENTE: &str =
    "Arquivo existente em livros/ será preservado; apenas os relatórios serão criados.";

const ALTURA_LINHA_MENSAGEM: f32 = 18.0;
const MARGEM_LINHA_MENSAGEM: f32 = 6.0;
const ALTURA_ROTULO: f32 = 18.0;
const GAP_ROTULO_CAMPO: f32 = 8.0;
const PADDING_LINHA: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoEnvio {
    Pdf,
    Epub,
}

impl FormatoEnvio {
    pub fn de_caminho(caminho: &Path) -> Option<Self> {
        match caminho
            .extension()
            .and_then(|extensao| extensao.to_str())
            .map(|extensao| extensao.to_ascii_lowercase())
            .as_deref()
        {
            Some("pdf") => Some(Self::Pdf),
            Some("epub") => Some(Self::Epub),
            _ => None,
        }
    }

    pub fn extensao(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Epub => "epub",
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Epub => "EPUB",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoSelecionado {
    pub caminho: Option<PathBuf>,
    pub nome: String,
    pub tamanho_label: String,
    pub paginas_label: Option<String>,
    pub formato: Option<FormatoEnvio>,
    pub slug_existente: Option<String>,
    pub exibicao_fixture: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampoFormulario {
    Objetivo,
    Offset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoEnvio {
    VoltarBiblioteca,
    MapaGerado(ResultadoIngestao),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeometriaEnvio {
    pub tela: Rect,
    pub chrome: Rect,
    pub sidebar: Rect,
    pub principal: Rect,
    pub container: Rect,
    pub link_voltar: Rect,
    pub titulo: Rect,
    pub rotulo_arquivo: Rect,
    pub area_arquivo: Rect,
    pub botao_arquivo: Rect,
    pub linha_preexistente: Option<Rect>,
    pub linha_erro_arquivo: Option<Rect>,
    pub rotulo_objetivo: Rect,
    pub textarea_objetivo: Rect,
    pub linha_erro_objetivo: Option<Rect>,
    pub rotulo_perfil: Rect,
    pub opcoes_perfil: Vec<Rect>,
    pub rotulo_offset: Rect,
    pub campo_offset: Rect,
    pub aviso_offset: Option<Rect>,
    pub divisor_rodape_y: f32,
    pub rodape: Rect,
    pub botao_cancelar: Rect,
    pub botao_gerar: Rect,
    pub linha_rodape: Option<Rect>,
}

pub struct TelaEnviar {
    pub raiz: PathBuf,
    pub arquivo: Option<ArquivoSelecionado>,
    pub objetivo: String,
    pub perfil: PerfilCompressao,
    pub offset: String,
    pub carregando: bool,
    pub tentou_submeter: bool,
    pub erro_arquivo: Option<String>,
    pub erro_objetivo: Option<String>,
    pub erro_offset: Option<String>,
    pub erro_ingestao: Option<String>,
    pub ultima_acao: Option<AcaoEnvio>,
    pub ultima_ingestao: Option<ResultadoIngestao>,
    pub campo_focado: Option<CampoFormulario>,
    pub lateral_visivel: bool,
    pub livros: Vec<(String, String)>,
    pub ultimo_topo: chrome::RespostaTopo,
    seletor_arquivo: Option<Box<dyn FnMut() -> Option<PathBuf>>>,
    recebimento_ingestao: Option<Receiver<Result<ResultadoIngestao, String>>>,
    ingestao_iniciada_neste_frame: bool,
    validacao_conteudo: Option<(PathBuf, Option<String>)>,
}

impl std::fmt::Debug for TelaEnviar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelaEnviar")
            .field("raiz", &self.raiz)
            .field("arquivo", &self.arquivo)
            .field("objetivo", &self.objetivo)
            .field("perfil", &self.perfil)
            .field("offset", &self.offset)
            .field("carregando", &self.carregando)
            .field("tentou_submeter", &self.tentou_submeter)
            .field("erro_arquivo", &self.erro_arquivo)
            .field("erro_objetivo", &self.erro_objetivo)
            .field("erro_offset", &self.erro_offset)
            .field("erro_ingestao", &self.erro_ingestao)
            .field("ultima_acao", &self.ultima_acao)
            .field("ultima_ingestao", &self.ultima_ingestao)
            .field("campo_focado", &self.campo_focado)
            .finish()
    }
}

impl TelaEnviar {
    pub fn da_fixture() -> Self {
        let fixture = fixtures::envio_livro();
        let perfil = fixture
            .perfis
            .iter()
            .find(|opcao| opcao.selecionado)
            .map(|opcao| opcao.perfil.clone())
            .unwrap_or(PerfilCompressao::ArquiteturaEngenharia);
        Self {
            raiz: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            arquivo: Some(ArquivoSelecionado {
                caminho: None,
                nome: fixture.arquivo.nome.to_string(),
                tamanho_label: fixture.arquivo.tamanho.to_string(),
                paginas_label: Some(fixture.arquivo.paginas_label.to_string()),
                formato: Some(FormatoEnvio::Pdf),
                slug_existente: None,
                exibicao_fixture: true,
            }),
            objetivo: fixture.objetivo_valor.to_string(),
            perfil,
            offset: fixture.offset_valor.to_string(),
            carregando: false,
            tentou_submeter: false,
            erro_arquivo: None,
            erro_objetivo: None,
            erro_offset: None,
            erro_ingestao: None,
            ultima_acao: None,
            ultima_ingestao: None,
            campo_focado: None,
            lateral_visivel: true,
            livros: Vec::new(),
            ultimo_topo: chrome::RespostaTopo::default(),
            seletor_arquivo: None,
            recebimento_ingestao: None,
            ingestao_iniciada_neste_frame: false,
            validacao_conteudo: None,
        }
    }

    pub fn nova(raiz: impl Into<PathBuf>) -> Self {
        Self {
            raiz: raiz.into(),
            arquivo: None,
            objetivo: String::new(),
            perfil: PerfilCompressao::ArquiteturaEngenharia,
            offset: String::new(),
            carregando: false,
            tentou_submeter: false,
            erro_arquivo: None,
            erro_objetivo: None,
            erro_offset: None,
            erro_ingestao: None,
            ultima_acao: None,
            ultima_ingestao: None,
            campo_focado: None,
            lateral_visivel: true,
            livros: Vec::new(),
            ultimo_topo: chrome::RespostaTopo::default(),
            seletor_arquivo: None,
            recebimento_ingestao: None,
            ingestao_iniciada_neste_frame: false,
            validacao_conteudo: None,
        }
    }

    pub fn definir_seletor_arquivo(
        &mut self,
        seletor: impl FnMut() -> Option<PathBuf> + 'static,
    ) {
        self.seletor_arquivo = Some(Box::new(seletor));
    }

    pub fn selecionar_arquivo(&mut self, caminho: impl Into<PathBuf>) {
        let caminho = caminho.into();
        let nome = caminho
            .file_name()
            .and_then(|nome| nome.to_str())
            .filter(|nome| !nome.is_empty())
            .unwrap_or("arquivo")
            .to_string();
        let formato = FormatoEnvio::de_caminho(&caminho);
        let tamanho_label = fs::metadata(&caminho)
            .map(|metadados| formatar_tamanho(metadados.len()))
            .unwrap_or_else(|_| "0 B".to_string());
        let paginas_label = if formato == Some(FormatoEnvio::Pdf) && caminho.is_file() {
            inspecionar_pdf(&caminho).ok().map(|paginas| {
                if paginas == 1 {
                    "1 página".to_string()
                } else {
                    format!("{paginas} páginas")
                }
            })
        } else {
            None
        };
        let erro_conteudo = if caminho.is_file() {
            match formato {
                Some(FormatoEnvio::Pdf) => inspecionar_pdf(&caminho).err(),
                Some(FormatoEnvio::Epub) => validar_epub(&caminho).err(),
                None => None,
            }
        } else {
            None
        };
        let slug_existente = detectar_slug_existente(&self.raiz, &caminho);

        self.arquivo = Some(ArquivoSelecionado {
            caminho: Some(caminho.clone()),
            nome,
            tamanho_label,
            paginas_label,
            formato,
            slug_existente,
            exibicao_fixture: false,
        });
        self.validacao_conteudo = Some((caminho, erro_conteudo));
        self.erro_ingestao = None;
        if self.tentou_submeter {
            self.recalcular_erros_campos();
        } else {
            self.erro_arquivo = self.erro_arquivo_atual();
        }
    }

    pub fn offset_desabilitado(&self) -> bool {
        matches!(
            self.arquivo.as_ref().and_then(|arquivo| arquivo.formato),
            Some(FormatoEnvio::Epub)
        )
    }

    pub fn modo_preexistente(&self) -> bool {
        self.arquivo
            .as_ref()
            .and_then(|arquivo| arquivo.slug_existente.as_ref())
            .is_some()
    }

    pub fn pode_gerar_mapa(&self) -> bool {
        !self.carregando && self.explicacao_bloqueio().is_none()
    }

    fn erro_arquivo_atual(&self) -> Option<String> {
        match &self.arquivo {
            None => Some(MSG_ARQUIVO_AUSENTE.to_string()),
            Some(arquivo) => self.erro_arquivo_para(arquivo),
        }
    }

    fn erro_arquivo_para(&self, arquivo: &ArquivoSelecionado) -> Option<String> {
        if arquivo.exibicao_fixture {
            return None;
        }
        let Some(formato) = arquivo.formato else {
            return Some(MSG_FORMATO_INVALIDO.to_string());
        };
        let Some(caminho) = arquivo.caminho.as_deref() else {
            return Some(MSG_ARQUIVO_NAO_ENCONTRADO.to_string());
        };
        if !caminho.is_file() {
            return Some(MSG_ARQUIVO_NAO_ENCONTRADO.to_string());
        }
        if let Some(mensagem) = self.erro_conteudo_arquivo(caminho, formato) {
            return Some(mensagem);
        }
        if arquivo.slug_existente.is_none() {
            if let Some(colisao) = detectar_colisao_livros(&self.raiz, caminho, formato) {
                let nome = colisao
                    .file_name()
                    .and_then(|nome| nome.to_str())
                    .unwrap_or("arquivo");
                return Some(mensagem_colisao_extensao(nome));
            }
        }
        None
    }

    fn erro_conteudo_arquivo(&self, caminho: &Path, formato: FormatoEnvio) -> Option<String> {
        if let Some((caminho_cache, erro)) = &self.validacao_conteudo {
            if caminho_cache == caminho {
                return erro.clone();
            }
        }
        match formato {
            FormatoEnvio::Pdf => inspecionar_pdf(caminho).err(),
            FormatoEnvio::Epub => validar_epub(caminho).err(),
        }
    }

    fn atualizar_validacao_conteudo(&mut self) {
        let avaliacao = self.arquivo.as_ref().and_then(|arquivo| {
            if arquivo.exibicao_fixture {
                return None;
            }
            let formato = arquivo.formato?;
            let caminho = arquivo.caminho.as_ref()?.clone();
            if !caminho.is_file() {
                return None;
            }
            let erro = match formato {
                FormatoEnvio::Pdf => inspecionar_pdf(&caminho).err(),
                FormatoEnvio::Epub => validar_epub(&caminho).err(),
            };
            Some((caminho, erro))
        });
        self.validacao_conteudo = avaliacao;
    }

    fn explicacao_bloqueio(&self) -> Option<String> {
        if let Some(erro) = self.erro_arquivo_atual() {
            return Some(erro);
        }
        if self.objetivo.trim().is_empty() {
            return Some(MSG_OBJETIVO_VAZIO.to_string());
        }
        if !self.offset_valido() {
            return Some(MSG_OFFSET_INVALIDO.to_string());
        }
        None
    }

    fn offset_valido(&self) -> bool {
        if self.offset_desabilitado() {
            return true;
        }
        let texto = self.offset.trim();
        if texto.is_empty() {
            return true;
        }
        match texto.parse::<i32>() {
            Ok(valor) => valor != i32::MIN,
            Err(_) => false,
        }
    }

    fn recalcular_erros_campos(&mut self) {
        let erro_arquivo = self.erro_arquivo_atual();
        self.erro_arquivo = erro_arquivo;
        self.erro_objetivo = if self.objetivo.trim().is_empty() {
            Some(MSG_OBJETIVO_VAZIO.to_string())
        } else {
            None
        };
        self.erro_offset = if self.offset_valido() {
            None
        } else {
            Some(MSG_OFFSET_INVALIDO.to_string())
        };
    }

    pub fn validar(&mut self) -> bool {
        self.tentou_submeter = true;
        self.atualizar_validacao_conteudo();
        self.recalcular_erros_campos();
        self.erro_arquivo.is_none()
            && self.erro_objetivo.is_none()
            && self.erro_offset.is_none()
    }

    pub fn submeter(&mut self) -> Result<(), String> {
        self.iniciar_submissao(None)
    }

    fn iniciar_submissao(&mut self, ctx: Option<&Context>) -> Result<(), String> {
        if self.carregando {
            return Err("A ingestão já está em andamento.".to_string());
        }
        self.erro_ingestao = None;
        if !self.validar() {
            let mensagem = self
                .erro_arquivo
                .clone()
                .or_else(|| self.erro_objetivo.clone())
                .or_else(|| self.erro_offset.clone())
                .unwrap_or_else(|| "Preencha os campos obrigatórios.".to_string());
            return Err(mensagem);
        }

        let (caminho, slug_existente) = {
            let arquivo = self.arquivo.as_ref().expect("arquivo validado");
            (
                arquivo
                    .caminho
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(&arquivo.nome)),
                arquivo.slug_existente.clone(),
            )
        };
        let offset_pdf = if self.offset_desabilitado() {
            None
        } else {
            let texto = self.offset.trim();
            if texto.is_empty() {
                None
            } else {
                texto.parse::<i32>().ok().filter(|valor| *valor != i32::MIN)
            }
        };
        let pedido = PedidoIngestao {
            arquivo_origem: caminho,
            slug_existente,
            titulo: None,
            objetivo_aprendizado: self.objetivo.trim().to_string(),
            perfil: self.perfil.clone(),
            offset_pdf,
        };

        let (envio, recebimento) = mpsc::channel();
        let raiz = self.raiz.clone();
        let ctx_reparo = ctx.cloned();
        self.carregando = true;
        self.ultima_ingestao = None;
        self.ultima_acao = None;
        self.recebimento_ingestao = Some(recebimento);
        self.ingestao_iniciada_neste_frame = true;
        std::thread::spawn(move || {
            let resultado = ingerir_livro(&raiz, &pedido);
            let _ = envio.send(resultado);
            if let Some(ctx) = ctx_reparo {
                ctx.request_repaint();
            }
        });
        Ok(())
    }

    fn coletar_resultado_ingestao(&mut self, ctx: &Context) {
        let recebido = match self.recebimento_ingestao.as_ref() {
            Some(recebimento) => Some(recebimento.try_recv()),
            None => None,
        };
        let Some(recebido) = recebido else {
            return;
        };
        match recebido {
            Ok(resultado) => {
                self.recebimento_ingestao = None;
                self.carregando = false;
                match resultado {
                    Ok(resultado) => {
                        self.ultima_ingestao = Some(resultado.clone());
                        self.ultima_acao = Some(AcaoEnvio::MapaGerado(resultado));
                    }
                    Err(erro) => {
                        self.erro_ingestao = Some(erro);
                    }
                }
                ctx.request_repaint();
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(TryRecvError::Disconnected) => {
                self.recebimento_ingestao = None;
                self.carregando = false;
                self.erro_ingestao = Some(MSG_INGESTAO_INTERROMPIDA.to_string());
                ctx.request_repaint();
            }
        }
    }

    fn abrir_seletor_nativo(&mut self) {
        if let Some(seletor) = self.seletor_arquivo.as_mut() {
            if let Some(caminho) = seletor() {
                self.selecionar_arquivo(caminho);
            }
            return;
        }
        if let Some(caminho) = rfd::FileDialog::new()
            .add_filter("Livros (PDF ou EPUB)", &["pdf", "epub"])
            .pick_file()
        {
            self.selecionar_arquivo(caminho);
        }
    }

    pub fn geometria(&self) -> GeometriaEnvio {
        let largura_lateral = if self.lateral_visivel {
            tema::LARGURA_SIDEBAR_PRINCIPAL
        } else {
            0.0
        };
        let principal = Rect::from_min_size(
            Pos2::new(largura_lateral, tema::ALTURA_CHROME),
            Vec2::new(
                1440.0 - largura_lateral,
                900.0 - tema::ALTURA_CHROME,
            ),
        );
        self.calcular_geometria(principal)
    }

    fn calcular_geometria(&self, principal: Rect) -> GeometriaEnvio {
        let fixture = fixtures::envio_livro();
        let tela = Rect::from_min_max(
            Pos2::ZERO,
            Pos2::new(principal.right(), principal.bottom()),
        );
        let chrome = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(tela.right(), tema::ALTURA_CHROME),
        );
        let largura_sidebar = if self.lateral_visivel {
            tema::LARGURA_SIDEBAR_PRINCIPAL
        } else {
            0.0
        };
        let sidebar = Rect::from_min_size(
            Pos2::new(0.0, tema::ALTURA_CHROME),
            Vec2::new(largura_sidebar, tela.bottom() - tema::ALTURA_CHROME),
        );

        let largura_container = LARGURA_FORMULARIO_MAX.min(principal.width());
        let container_left = principal.left() + (principal.width() - largura_container) / 2.0;
        let container_right = container_left + largura_container;
        let container = Rect::from_min_max(
            Pos2::new(container_left, principal.top() + PADDING_FORMULARIO),
            Pos2::new(
                container_right,
                principal.bottom() - PADDING_FORMULARIO,
            ),
        );

        let mut y = principal.top() + PADDING_FORMULARIO;
        // O link ocupa a linha de base do bloco (24px), com o conteúdo
        // visualmente alinhado ao topo como no protótipo.
        let link_voltar =
            Rect::from_min_size(Pos2::new(container_left, y), Vec2::new(largura_container, 24.0));
        y += 24.0 + 8.0;
        let titulo =
            Rect::from_min_size(Pos2::new(container_left, y), Vec2::new(largura_container, 34.0));
        y += 34.0 + GAP_SECOES;

        let rotulo_arquivo =
            Rect::from_min_size(Pos2::new(container_left, y), Vec2::new(largura_container, ALTURA_ROTULO));
        y += ALTURA_ROTULO + GAP_ROTULO_CAMPO;
        let area_arquivo = Rect::from_min_size(
            Pos2::new(container_left, y),
            Vec2::new(largura_container, ALTURA_AREA_ARQUIVO),
        );
        let rotulo_botao_arquivo = if self.arquivo.is_some() {
            fixture.arquivo.botao_trocar
        } else {
            fixture.arquivo.acao_selecionar
        };
        let largura_botao_arquivo =
            largura_botao_aprox(rotulo_botao_arquivo);
        let botao_arquivo = Rect::from_min_size(
            Pos2::new(
                area_arquivo.right() - 16.0 - largura_botao_arquivo,
                area_arquivo.center().y - ALTURA_BOTAO_ACAO / 2.0,
            ),
            Vec2::new(largura_botao_arquivo, ALTURA_BOTAO_ACAO),
        );
        y += ALTURA_AREA_ARQUIVO;

        let linha_preexistente = if self.modo_preexistente() {
            let rect = Rect::from_min_size(
                Pos2::new(container_left, y + MARGEM_LINHA_MENSAGEM),
                Vec2::new(largura_container, ALTURA_LINHA_MENSAGEM),
            );
            y += MARGEM_LINHA_MENSAGEM + ALTURA_LINHA_MENSAGEM;
            Some(rect)
        } else {
            None
        };
        let linha_erro_arquivo = if self.mostrar_erro_arquivo() {
            let rect = Rect::from_min_size(
                Pos2::new(container_left, y + MARGEM_LINHA_MENSAGEM),
                Vec2::new(largura_container, ALTURA_LINHA_MENSAGEM),
            );
            y += MARGEM_LINHA_MENSAGEM + ALTURA_LINHA_MENSAGEM;
            Some(rect)
        } else {
            None
        };
        y += GAP_SECOES;

        let rotulo_objetivo =
            Rect::from_min_size(Pos2::new(container_left, y), Vec2::new(largura_container, ALTURA_ROTULO));
        y += ALTURA_ROTULO + GAP_ROTULO_CAMPO;
        let textarea_objetivo = Rect::from_min_size(
            Pos2::new(container_left, y),
            Vec2::new(largura_container, ALTURA_TEXTAREA_OBJETIVO),
        );
        y += ALTURA_TEXTAREA_OBJETIVO;
        let linha_erro_objetivo = if self.mostrar_erro_objetivo() {
            let rect = Rect::from_min_size(
                Pos2::new(container_left, y + MARGEM_LINHA_MENSAGEM),
                Vec2::new(largura_container, ALTURA_LINHA_MENSAGEM),
            );
            y += MARGEM_LINHA_MENSAGEM + ALTURA_LINHA_MENSAGEM;
            Some(rect)
        } else {
            None
        };
        y += GAP_SECOES;

        let rotulo_perfil =
            Rect::from_min_size(Pos2::new(container_left, y), Vec2::new(largura_container, ALTURA_ROTULO));
        y += ALTURA_ROTULO + 4.0;
        let largura_opcao =
            ((largura_container - GAP_COLUNAS_PERFIL) / 2.0).max(0.0);
        let opcoes_perfil = (0..fixture.perfis.len())
            .map(|indice| {
                Rect::from_min_size(
                    Pos2::new(
                        container_left
                            + indice as f32 * (largura_opcao + GAP_COLUNAS_PERFIL),
                        y,
                    ),
                    Vec2::new(largura_opcao, ALTURA_OPCAO_PERFIL),
                )
            })
            .collect::<Vec<_>>();
        y += ALTURA_OPCAO_PERFIL;
        y += GAP_SECOES;

        let offset_row_top = y + 4.0;
        let rotulo_offset = Rect::from_min_size(
            Pos2::new(container_left, offset_row_top),
            Vec2::new(
                (largura_container - LARGURA_CAMPO_OFFSET - GAP_COLUNAS_PERFIL).max(0.0),
                ALTURA_CAMPO_OFFSET,
            ),
        );
        let campo_offset = Rect::from_min_size(
            Pos2::new(
                container_right - LARGURA_CAMPO_OFFSET,
                offset_row_top,
            ),
            Vec2::new(LARGURA_CAMPO_OFFSET, ALTURA_CAMPO_OFFSET),
        );
        y = offset_row_top + ALTURA_CAMPO_OFFSET;

        let aviso_offset = if self.offset_desabilitado() || self.mostrar_erro_offset() {
            let rect = Rect::from_min_size(
                Pos2::new(container_left, y + MARGEM_LINHA_MENSAGEM),
                Vec2::new(largura_container, ALTURA_LINHA_MENSAGEM),
            );
            y += MARGEM_LINHA_MENSAGEM + ALTURA_LINHA_MENSAGEM;
            Some(rect)
        } else {
            None
        };
        y += GAP_SECOES;

        let divisor_rodape_y = y;
        let botoes_top = divisor_rodape_y + 1.0 + 24.0;
        let largura_primario = largura_botao_aprox(fixture.acao_primaria);
        let largura_secundario = largura_botao_aprox(fixture.acao_secundaria);
        let botao_gerar = Rect::from_min_size(
            Pos2::new(container_right - largura_primario, botoes_top),
            Vec2::new(largura_primario, ALTURA_BOTAO_ACAO),
        );
        let botao_cancelar = Rect::from_min_size(
            Pos2::new(
                botao_gerar.left() - 8.0 - largura_secundario,
                botoes_top,
            ),
            Vec2::new(largura_secundario, ALTURA_BOTAO_ACAO),
        );
        let rodape = Rect::from_min_size(
            Pos2::new(container_left, divisor_rodape_y),
            Vec2::new(
                largura_container,
                1.0 + 24.0 + ALTURA_BOTAO_ACAO,
            ),
        );
        let linha_rodape = self
            .explicacao_bloqueio()
            .map(|_| {
                Rect::from_min_size(
                    Pos2::new(container_left, botoes_top),
                    Vec2::new(
                        (botao_cancelar.left() - 12.0 - container_left).max(0.0),
                        ALTURA_BOTAO_ACAO,
                    ),
                )
            });

        GeometriaEnvio {
            tela,
            chrome,
            sidebar,
            principal,
            container,
            link_voltar,
            titulo,
            rotulo_arquivo,
            area_arquivo,
            botao_arquivo,
            linha_preexistente,
            linha_erro_arquivo,
            rotulo_objetivo,
            textarea_objetivo,
            linha_erro_objetivo,
            rotulo_perfil,
            opcoes_perfil,
            rotulo_offset,
            campo_offset,
            aviso_offset,
            divisor_rodape_y,
            rodape,
            botao_cancelar,
            botao_gerar,
            linha_rodape,
        }
    }

    fn mostrar_erro_arquivo(&self) -> bool {
        self.erro_ingestao.is_some() || self.erro_arquivo.is_some()
    }

    fn mostrar_erro_objetivo(&self) -> bool {
        self.tentou_submeter && self.erro_objetivo.is_some()
    }

    fn mostrar_erro_offset(&self) -> bool {
        self.tentou_submeter && self.erro_offset.is_some()
    }

    fn processar_entrada(&mut self, ctx: &Context) {
        if crate::ui::busca::entrada_bloqueada(ctx) {
            return;
        }
        let arquivos_soltos = ctx.input(|entrada| entrada.raw.dropped_files.clone());
        if let Some(caminho) = arquivos_soltos.into_iter().find_map(|arquivo| arquivo.path) {
            self.selecionar_arquivo(caminho);
        }

        let Some(campo) = self.campo_focado else {
            return;
        };
        let eventos = ctx.input(|entrada| entrada.events.clone());
        let mut alterado = false;
        for evento in eventos {
            match evento {
                Event::Text(texto) | Event::Paste(texto) => match campo {
                    CampoFormulario::Objetivo => {
                        self.objetivo.push_str(&texto);
                        alterado = true;
                    }
                    CampoFormulario::Offset => {
                        if !self.offset_desabilitado() {
                            self.offset.push_str(&texto);
                            alterado = true;
                        }
                    }
                },
                Event::Key {
                    key,
                    pressed: true,
                    ..
                } => match key {
                    Key::Backspace => match campo {
                        CampoFormulario::Objetivo => {
                            self.objetivo.pop();
                            alterado = true;
                        }
                        CampoFormulario::Offset => {
                            if !self.offset_desabilitado() {
                                self.offset.pop();
                                alterado = true;
                            }
                        }
                    },
                    Key::Enter => match campo {
                        CampoFormulario::Objetivo => {
                            self.objetivo.push('\n');
                            alterado = true;
                        }
                        CampoFormulario::Offset => {
                            self.campo_focado = None;
                        }
                    },
                    Key::Escape => {
                        self.campo_focado = None;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if alterado {
            self.erro_ingestao = None;
            if self.tentou_submeter {
                self.recalcular_erros_campos();
            }
        }
    }

    pub fn mostrar(&mut self, ctx: &Context) {
        tema::aplicar_tema(ctx);
        self.processar_entrada(ctx);

        let fixture = fixtures::envio_livro();
        let breadcrumb: Vec<&str> = fixture.breadcrumb.to_vec();
        let mut resposta = chrome::desenhar_barra_superior_com_lateral_e_busca(
            ctx,
            &ConfigChrome {
                breadcrumb: &breadcrumb,
                mostrar_busca: true,
                texto_busca: fixture.texto_busca,
                acao_direita: None,
                largura_busca: Some(LARGURA_BUSCA),
            },
            self.lateral_visivel,
            self.carregando,
        );
        if self.carregando && matches!(resposta.acao, Some(chrome::AcaoTopo::Migalha(_))) {
            resposta.acao = None;
        }
        if resposta.acao == Some(chrome::AcaoTopo::AlternarLateral) {
            self.lateral_visivel = !self.lateral_visivel;
        }
        self.ultimo_topo = resposta;
        if self.lateral_visivel {
            chrome::desenhar_sidebar_base(ctx, tema::LARGURA_SIDEBAR_PRINCIPAL, |ui| {
                desenhar_sidebar(ui);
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

        if self.ingestao_iniciada_neste_frame {
            self.ingestao_iniciada_neste_frame = false;
            if self.recebimento_ingestao.is_some() {
                ctx.request_repaint();
            }
        } else {
            self.coletar_resultado_ingestao(ctx);
        }
    }

    fn desenhar_principal(&mut self, ui: &mut Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        let geo = self.calcular_geometria(area);
        let fixture = fixtures::envio_livro();
        let painter = ui.painter().clone();

        // Link voltar
        let resp_voltar = ui.interact(geo.link_voltar, Id::new("envio_voltar"), Sense::click());
        if resp_voltar.clicked() {
            self.ultima_acao = Some(AcaoEnvio::VoltarBiblioteca);
        }
        let cor_voltar = if resp_voltar.hovered() {
            TEXTO_PRIMARIO
        } else {
            TEXTO_SECUNDARIO
        };
        let icone_voltar = Rect::from_min_size(
            Pos2::new(geo.link_voltar.left(), geo.link_voltar.top() + 2.0),
            Vec2::splat(16.0),
        );
        desenhar_icone_voltar(&painter, icone_voltar, cor_voltar);
        let texto_voltar = fixture
            .link_voltar
            .trim_start_matches('←')
            .trim_start();
        painter.text(
            Pos2::new(
                geo.link_voltar.left() + 16.0 + 4.0,
                geo.link_voltar.top() + 10.0,
            ),
            Align2::LEFT_CENTER,
            texto_voltar,
            tema::fonte_ui(13.0),
            cor_voltar,
        );
        if resp_voltar.has_focus() {
            desenhar_anel_foco(&painter, geo.link_voltar.shrink2(Vec2::new(0.0, 3.0)));
        }

        // Título editorial
        painter.text(
            Pos2::new(geo.titulo.left(), geo.titulo.center().y),
            Align2::LEFT_CENTER,
            fixture.titulo,
            tema::fonte_editorial_para(&ctx, 28.0),
            TEXTO_PRIMARIO,
        );

        let clique_fora_campos = !crate::ui::busca::entrada_bloqueada(&ctx)
            && ctx.input(|entrada| {
                entrada.pointer.button_clicked(PointerButton::Primary)
                    && entrada
                    .pointer
                    .interact_pos()
                    .map_or(false, |pos| {
                        !geo.textarea_objetivo.contains(pos)
                            && !(geo.campo_offset.contains(pos)
                                && !self.offset_desabilitado())
                    })
        });

        // Rótulo do arquivo e caixa de seleção/drop
        self.desenhar_rotulo(&painter, geo.rotulo_arquivo, fixture.rotulo_arquivo);
        self.desenhar_area_arquivo(ui, &painter, &geo, &ctx);

        if let Some(rect) = geo.linha_preexistente {
            painter.text(
                Pos2::new(rect.left(), rect.center().y),
                Align2::LEFT_CENTER,
                MSG_PREEXISTENTE,
                tema::fonte_ui(12.0),
                TEXTO_SECUNDARIO,
            );
        }
        if let Some(rect) = geo.linha_erro_arquivo {
            let mensagem = self
                .erro_ingestao
                .as_deref()
                .or(self.erro_arquivo.as_deref());
            if let Some(mensagem) = mensagem {
                let painter_recortado = painter.with_clip_rect(
                    painter.clip_rect().intersect(rect),
                );
                painter_recortado.text(
                    Pos2::new(rect.left(), rect.center().y),
                    Align2::LEFT_CENTER,
                    mensagem,
                    tema::fonte_ui(12.0),
                    ACENTO_TEXTO_ATIVO,
                );
            }
        }

        // Objetivo de leitura
        self.desenhar_rotulo(&painter, geo.rotulo_objetivo, fixture.rotulo_objetivo);
        self.desenhar_textarea_objetivo(ui, &painter, &geo, &ctx);
        if let Some(rect) = geo.linha_erro_objetivo {
            if let Some(mensagem) = self.erro_objetivo.as_deref() {
                painter.text(
                    Pos2::new(rect.left(), rect.center().y),
                    Align2::LEFT_CENTER,
                    mensagem,
                    tema::fonte_ui(12.0),
                    ACENTO_TEXTO_ATIVO,
                );
            }
        }

        // Perfil de compressão
        self.desenhar_rotulo(&painter, geo.rotulo_perfil, fixture.rotulo_perfil);
        for (indice, opcao) in fixture.perfis.iter().enumerate() {
            let Some(&rect) = geo.opcoes_perfil.get(indice) else {
                continue;
            };
            let resp = ui.interact(
                rect,
                Id::new(("envio_perfil", indice)),
                Sense::click(),
            );
            if resp.clicked() {
                self.perfil = opcao.perfil.clone();
                self.erro_ingestao = None;
            }
            let ativo = self.perfil == opcao.perfil;
            let fundo = if ativo {
                ACENTO_FUNDO_SUAVE
            } else if resp.hovered() {
                FUNDO_CHROME
            } else {
                FUNDO_PRINCIPAL
            };
            painter.rect_filled(rect, RAIO_BOTAO, fundo);
            painter.rect_stroke(
                rect,
                RAIO_BOTAO,
                Stroke::new(
                    1.0_f32,
                    if ativo { ACENTO_PRIMARIO } else { DIVISORIA },
                ),
                StrokeKind::Inside,
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                opcao.rotulo,
                tema::fonte_ui(13.0),
                if ativo {
                    ACENTO_TEXTO_ATIVO
                } else {
                    TEXTO_PRIMARIO
                },
            );
            if resp.has_focus() {
                desenhar_anel_foco(&painter, rect);
            }
        }

        // Offset inicial
        painter.text(
            Pos2::new(geo.rotulo_offset.left(), geo.rotulo_offset.center().y),
            Align2::LEFT_CENTER,
            fixture.rotulo_offset,
            tema::fonte_ui(13.0),
            if self.offset_desabilitado() {
                TEXTO_DISCRETO
            } else {
                TEXTO_PRIMARIO
            },
        );
        self.desenhar_campo_offset(ui, &painter, &geo);
        if let Some(rect) = geo.aviso_offset {
            let (mensagem, cor) = if self.offset_desabilitado() {
                (fixture.aviso_epub, ACENTO_TEXTO_ATIVO)
            } else if let Some(mensagem) = self.erro_offset.as_deref() {
                (mensagem, ACENTO_TEXTO_ATIVO)
            } else {
                ("", TEXTO_SECUNDARIO)
            };
            if !mensagem.is_empty() {
                painter.text(
                    Pos2::new(rect.left(), rect.center().y),
                    Align2::LEFT_CENTER,
                    mensagem,
                    tema::fonte_ui(12.0),
                    cor,
                );
            }
        }

        // Rodapé de ações
        painter.line_segment(
            [
                Pos2::new(geo.container.left(), geo.divisor_rodape_y),
                Pos2::new(geo.container.right(), geo.divisor_rodape_y),
            ],
            Stroke::new(1.0_f32, DIVISORIA),
        );

        // Medidas reais dos botões para manter o alinhamento à direita.
        let fonte_botao = tema::fonte_ui(13.0);
        let rotulo_primario = if self.carregando {
            fixture.estado_carregando
        } else {
            fixture.acao_primaria
        };
        let largura_primario =
            largura_texto(&painter, rotulo_primario, fonte_botao.clone()) + 32.0;
        let largura_secundario =
            largura_texto(&painter, fixture.acao_secundaria, fonte_botao.clone()) + 32.0;
        let botao_gerar_rect = Rect::from_min_size(
            Pos2::new(
                geo.container.right() - largura_primario,
                geo.botao_gerar.top(),
            ),
            Vec2::new(largura_primario, ALTURA_BOTAO_ACAO),
        );
        let botao_cancelar_rect = Rect::from_min_size(
            Pos2::new(
                botao_gerar_rect.left() - 8.0 - largura_secundario,
                geo.botao_cancelar.top(),
            ),
            Vec2::new(largura_secundario, ALTURA_BOTAO_ACAO),
        );

        if let Some(rect) = geo.linha_rodape {
            if let Some(explicacao) = self.explicacao_bloqueio() {
                let largura_disponivel = (botao_cancelar_rect.left() - 12.0 - rect.left()).max(0.0);
                let rect_texto = Rect::from_min_size(
                    rect.min,
                    Vec2::new(largura_disponivel, rect.height()),
                );
                let painter_texto = painter.with_clip_rect(
                    painter.clip_rect().intersect(rect_texto),
                );
                painter_texto.text(
                    Pos2::new(rect_texto.left(), rect_texto.center().y),
                    Align2::LEFT_CENTER,
                    explicacao.as_str(),
                    tema::fonte_ui(12.0),
                    TEXTO_SECUNDARIO,
                );
            }
        }

        let resp_cancelar = ui.interact(
            botao_cancelar_rect,
            Id::new("envio_cancelar"),
            Sense::click(),
        );
        desenhar_botao_secundario(
            &painter,
            botao_cancelar_rect,
            fixture.acao_secundaria,
            resp_cancelar.hovered() && !self.carregando,
            resp_cancelar.has_focus(),
        );
        if resp_cancelar.clicked() && !self.carregando {
            self.ultima_acao = Some(AcaoEnvio::VoltarBiblioteca);
        }

        let habilitado = self.pode_gerar_mapa();
        let resp_gerar = ui.interact(
            botao_gerar_rect,
            Id::new("envio_gerar_mapa"),
            Sense::click(),
        );
        desenhar_botao_primario(
            &painter,
            botao_gerar_rect,
            rotulo_primario,
            habilitado,
            resp_gerar.hovered() && habilitado,
            resp_gerar.has_focus() && habilitado,
        );
        if resp_gerar.clicked() && !self.carregando {
            let _ = self.iniciar_submissao(Some(&ctx));
        }

        if clique_fora_campos {
            self.campo_focado = None;
        }
    }

    fn desenhar_rotulo(&self, painter: &Painter, rect: Rect, rotulo: &str) {
        painter.text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            rotulo,
            tema::fonte_ui(13.0),
            TEXTO_PRIMARIO,
        );
    }

    fn desenhar_area_arquivo(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        geo: &GeometriaEnvio,
        ctx: &Context,
    ) {
        let fixture = fixtures::envio_livro();
        let arrastando = ctx.input(|entrada| !entrada.raw.hovered_files.is_empty());
        let resp_area = ui.interact(
            geo.area_arquivo,
            Id::new("envio_area_arquivo"),
            Sense::click(),
        );
        let (rotulo_botao, _) = if self.arquivo.is_some() {
            (fixture.arquivo.botao_trocar, true)
        } else {
            (fixture.arquivo.acao_selecionar, false)
        };
        let fonte_botao = tema::fonte_ui(13.0);
        let largura_botao = largura_texto(painter, rotulo_botao, fonte_botao.clone()) + 32.0;
        let botao_rect = Rect::from_min_size(
            Pos2::new(
                geo.area_arquivo.right() - 16.0 - largura_botao,
                geo.area_arquivo.center().y - ALTURA_BOTAO_ACAO / 2.0,
            ),
            Vec2::new(largura_botao, ALTURA_BOTAO_ACAO),
        );
        let resp_botao = ui.interact(
            botao_rect,
            Id::new("envio_botao_arquivo"),
            Sense::click(),
        );

        let fundo = if arrastando {
            ACENTO_FUNDO_SUAVE
        } else {
            FUNDO_CHROME
        };
        painter.rect_filled(geo.area_arquivo, RAIO_BOTAO, fundo);
        let cor_borda = if arrastando {
            ACENTO_PRIMARIO
        } else {
            DIVISORIA
        };
        desenhar_borda_tracejada(
            painter,
            geo.area_arquivo.shrink(0.5),
            RAIO_BOTAO,
            Stroke::new(1.0_f32, cor_borda),
        );

        let icone = Rect::from_min_size(
            Pos2::new(geo.area_arquivo.left() + 16.0, geo.area_arquivo.center().y - 11.0),
            Vec2::splat(22.0),
        );
        desenhar_icone_descricao(painter, icone, ACENTO_PRIMARIO);

        let texto_x = geo.area_arquivo.left() + 16.0 + 22.0 + 16.0;
        if let Some(arquivo) = &self.arquivo {
            painter.text(
                Pos2::new(texto_x, geo.area_arquivo.top() + 25.0),
                Align2::LEFT_CENTER,
                &arquivo.nome,
                tema::fonte_mono(12.0),
                TEXTO_PRIMARIO,
            );
            let meta_y = geo.area_arquivo.top() + 42.0;
            let mut meta_x = texto_x;
            let tamanho_largura = largura_texto(
                painter,
                &arquivo.tamanho_label,
                tema::fonte_mono(12.0),
            );
            painter.text(
                Pos2::new(meta_x, meta_y),
                Align2::LEFT_CENTER,
                &arquivo.tamanho_label,
                tema::fonte_mono(12.0),
                TEXTO_SECUNDARIO,
            );
            meta_x += tamanho_largura + 16.0;
            let paginas = arquivo
                .paginas_label
                .clone()
                .or_else(|| arquivo.formato.map(|formato| formato.rotulo().to_string()));
            if let Some(paginas) = paginas {
                painter.text(
                    Pos2::new(meta_x, meta_y),
                    Align2::LEFT_CENTER,
                    paginas,
                    tema::fonte_mono(12.0),
                    TEXTO_SECUNDARIO,
                );
            }
        } else {
            painter.text(
                Pos2::new(texto_x, geo.area_arquivo.top() + 25.0),
                Align2::LEFT_CENTER,
                "Nenhum arquivo selecionado",
                tema::fonte_ui(13.0),
                TEXTO_PRIMARIO,
            );
            painter.text(
                Pos2::new(texto_x, geo.area_arquivo.top() + 42.0),
                Align2::LEFT_CENTER,
                "Arraste e solte um PDF ou EPUB aqui",
                tema::fonte_ui(12.0),
                TEXTO_SECUNDARIO,
            );
        }

        desenhar_botao_secundario(
            painter,
            botao_rect,
            rotulo_botao,
            resp_botao.hovered(),
            resp_botao.has_focus(),
        );

        if resp_botao.clicked() || resp_area.clicked() {
            self.abrir_seletor_nativo();
        }
    }

    fn desenhar_textarea_objetivo(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        geo: &GeometriaEnvio,
        ctx: &Context,
    ) {
        let focado = self.campo_focado == Some(CampoFormulario::Objetivo);
        let resp = ui.interact(
            geo.textarea_objetivo,
            Id::new("envio_objetivo"),
            Sense::click(),
        );
        if resp.clicked() {
            self.campo_focado = Some(CampoFormulario::Objetivo);
        }
        let focado_agora = focado || self.campo_focado == Some(CampoFormulario::Objetivo);
        painter.rect_filled(geo.textarea_objetivo, RAIO_BOTAO, FUNDO_FOLHA);
        painter.rect_stroke(
            geo.textarea_objetivo,
            RAIO_BOTAO,
            Stroke::new(
                1.0_f32,
                if focado_agora {
                    ACENTO_PRIMARIO
                } else {
                    DIVISORIA
                },
            ),
            StrokeKind::Inside,
        );
        let fonte = tema::fonte_ui(14.0);
        let largura_texto_disponivel = (geo.textarea_objetivo.width() - 32.0).max(0.0);
        let linhas = quebrar_texto(
            painter,
            &self.objetivo,
            &fonte,
            largura_texto_disponivel,
            3,
            false,
        );
        let topo_texto = geo.textarea_objetivo.top() + 8.0;
        for (indice, linha) in linhas.iter().enumerate() {
            painter.text(
                Pos2::new(
                    geo.textarea_objetivo.left() + 16.0,
                    topo_texto + indice as f32 * 22.0 + 11.0,
                ),
                Align2::LEFT_CENTER,
                linha,
                fonte.clone(),
                TEXTO_PRIMARIO,
            );
        }
        if self.objetivo.is_empty() && focado_agora {
            // Cursor sutil no início do campo vazio.
            let cursor_x = geo.textarea_objetivo.left() + 16.0;
            let cursor_y = topo_texto + 2.0;
            painter.line_segment(
                [
                    Pos2::new(cursor_x, cursor_y),
                    Pos2::new(cursor_x, cursor_y + 15.0),
                ],
                Stroke::new(1.0_f32, TEXTO_PRIMARIO),
            );
        }
        let _ = ctx;
    }

    fn desenhar_campo_offset(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        geo: &GeometriaEnvio,
    ) {
        let desabilitado = self.offset_desabilitado();
        let resp = if desabilitado {
            None
        } else {
            Some(ui.interact(
                geo.campo_offset,
                Id::new("envio_offset"),
                Sense::click(),
            ))
        };
        if let Some(resp) = &resp {
            if resp.clicked() {
                self.campo_focado = Some(CampoFormulario::Offset);
            }
        }
        let focado = self.campo_focado == Some(CampoFormulario::Offset) && !desabilitado;
        let fundo = if desabilitado {
            FUNDO_CHROME
        } else {
            FUNDO_FOLHA
        };
        painter.rect_filled(geo.campo_offset, RAIO_BOTAO, fundo);
        painter.rect_stroke(
            geo.campo_offset,
            RAIO_BOTAO,
            Stroke::new(
                1.0_f32,
                if focado { ACENTO_PRIMARIO } else { DIVISORIA },
            ),
            StrokeKind::Inside,
        );
        painter.text(
            Pos2::new(
                geo.campo_offset.right() - PADDING_LINHA,
                geo.campo_offset.center().y,
            ),
            Align2::RIGHT_CENTER,
            &self.offset,
            tema::fonte_mono(12.0),
            if desabilitado {
                TEXTO_DISCRETO
            } else {
                TEXTO_PRIMARIO
            },
        );
    }
}

fn formatar_tamanho(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)).replace('.', ",")
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0).replace('.', ",")
    } else {
        format!("{bytes} B")
    }
}

fn mensagem_colisao_extensao(nome: &str) -> String {
    format!(
        "Já existe um livro com o mesmo slug em livros/ com extensão diferente ({nome})."
    )
}

fn inspecionar_pdf(caminho: &Path) -> Result<u32, String> {
    let mut arquivo = fs::File::open(caminho).map_err(|_| MSG_PDF_INVALIDO.to_string())?;
    let mut cabecalho = [0u8; 5];
    arquivo
        .read_exact(&mut cabecalho)
        .map_err(|_| MSG_PDF_INVALIDO.to_string())?;
    drop(arquivo);
    if &cabecalho != b"%PDF-" {
        return Err(MSG_PDF_INVALIDO.to_string());
    }
    let documento =
        lopdf::Document::load(caminho).map_err(|_| MSG_PDF_INVALIDO.to_string())?;
    let paginas = documento.get_pages().len() as u32;
    if paginas == 0 {
        Err(MSG_PDF_INVALIDO.to_string())
    } else {
        Ok(paginas)
    }
}

fn validar_epub(caminho: &Path) -> Result<(), String> {
    let arquivo = fs::File::open(caminho).map_err(|_| MSG_EPUB_INVALIDO.to_string())?;
    let mut zip = zip::ZipArchive::new(arquivo).map_err(|_| MSG_EPUB_INVALIDO.to_string())?;
    let container = {
        let mut entrada = zip
            .by_name("META-INF/container.xml")
            .map_err(|_| MSG_EPUB_INVALIDO.to_string())?;
        let mut conteudo = String::new();
        entrada
            .read_to_string(&mut conteudo)
            .map_err(|_| MSG_EPUB_INVALIDO.to_string())?;
        conteudo
    };
    let rootfile = extrair_rootfile_epub(&container).ok_or_else(|| MSG_EPUB_INVALIDO.to_string())?;
    let rootfile = rootfile.trim_start_matches('/');
    if rootfile.is_empty() || zip.by_name(rootfile).is_err() {
        return Err(MSG_EPUB_INVALIDO.to_string());
    }
    Ok(())
}

fn extrair_rootfile_epub(container: &str) -> Option<String> {
    let inicio = container.find("full-path=")? + "full-path=".len();
    let resto = &container[inicio..];
    let aspas = resto.chars().next()?;
    if aspas != '"' && aspas != '\'' {
        return None;
    }
    let resto = &resto[aspas.len_utf8()..];
    let fim = resto.find(aspas)?;
    let valor = &resto[..fim];
    if valor.is_empty() {
        None
    } else {
        Some(valor.to_string())
    }
}

fn mesmo_arquivo(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(canonico_a), Ok(canonico_b)) => canonico_a == canonico_b,
        _ => false,
    }
}

fn detectar_slug_existente(raiz: &Path, caminho: &Path) -> Option<String> {
    let dir_livros = fs::canonicalize(raiz.join("livros")).ok()?;
    let arquivo = fs::canonicalize(caminho).ok()?;
    if arquivo.parent()? != dir_livros.as_path() {
        return None;
    }
    if FormatoEnvio::de_caminho(&arquivo).is_none() {
        return None;
    }
    let stem = arquivo.file_stem()?.to_str()?;
    let slug = crate::ingestao::gerar_slug(stem);
    if raiz.join("relatorios").join(&slug).exists() {
        return None;
    }
    Some(slug)
}

fn detectar_colisao_livros(
    raiz: &Path,
    caminho: &Path,
    formato: FormatoEnvio,
) -> Option<PathBuf> {
    let stem = caminho.file_stem()?.to_str()?;
    let slug = crate::ingestao::gerar_slug(stem);
    let dir_livros = fs::read_dir(raiz.join("livros")).ok()?;
    for entrada in dir_livros.flatten() {
        let outro = entrada.path();
        if !outro.is_file() || mesmo_arquivo(caminho, &outro) {
            continue;
        }
        let Some(formato_outro) = FormatoEnvio::de_caminho(&outro) else {
            continue;
        };
        if formato_outro == formato {
            continue;
        }
        let Some(stem_outro) = outro.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if crate::ingestao::gerar_slug(stem_outro) == slug {
            return Some(outro);
        }
    }
    None
}

fn largura_texto(painter: &Painter, texto: &str, fonte: FontId) -> f32 {
    painter
        .layout_no_wrap(texto.to_owned(), fonte, Color32::PLACEHOLDER)
        .size()
        .x
}

fn largura_botao_aprox(texto: &str) -> f32 {
    32.0 + texto
        .chars()
        .map(|caractere| match caractere {
            ' ' => 3.3,
            '.' | ',' | ':' | ';' | 'i' | 'l' | 'I' => 3.2,
            'm' | 'M' | 'w' | 'W' => 10.6,
            'r' | 't' | 'f' | 'j' => 4.4,
            'c' | 's' | 'z' => 6.2,
            'a' | 'e' | 'o' | 'u' | 'n' | 'v' | 'x' => 6.9,
            'g' | 'p' | 'q' | 'y' | 'b' | 'd' | 'h' | 'k' => 7.2,
            caractere if caractere.is_ascii_uppercase() => 8.8,
            '-' | '/' => 4.8,
            _ => 6.8,
        })
        .sum::<f32>()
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

fn desenhar_botao_primario(
    painter: &Painter,
    rect: Rect,
    rotulo: &str,
    habilitado: bool,
    hovered: bool,
    focado: bool,
) {
    let (fundo, cor_texto) = if !habilitado {
        (DIVISORIA, TEXTO_DISCRETO)
    } else if hovered {
        (ACENTO_HOVER, FUNDO_FOLHA)
    } else {
        (ACENTO_PRIMARIO, FUNDO_FOLHA)
    };
    painter.rect_filled(rect, RAIO_BOTAO, fundo);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        rotulo,
        tema::fonte_ui(13.0),
        cor_texto,
    );
    if focado {
        desenhar_anel_foco(painter, rect);
    }
}

fn desenhar_botao_secundario(
    painter: &Painter,
    rect: Rect,
    rotulo: &str,
    hovered: bool,
    focado: bool,
) {
    let fundo = if hovered {
        FUNDO_CHROME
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
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        rotulo,
        tema::fonte_ui(13.0),
        TEXTO_PRIMARIO,
    );
    if focado {
        desenhar_anel_foco(painter, rect);
    }
}

fn desenhar_borda_tracejada(painter: &Painter, rect: Rect, raio: f32, stroke: Stroke) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let raio = raio.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let mut pontos: Vec<Pos2> = Vec::new();
    let mut adicionar_arco = |centro: Pos2, inicio: f32, fim: f32| {
        let passos = 4;
        for passo in 0..=passos {
            let angulo = inicio + (fim - inicio) * passo as f32 / passos as f32;
            pontos.push(Pos2::new(
                centro.x + raio * angulo.cos(),
                centro.y + raio * angulo.sin(),
            ));
        }
    };
    let pi = std::f32::consts::PI;
    adicionar_arco(
        Pos2::new(rect.left() + raio, rect.top() + raio),
        pi,
        1.5 * pi,
    );
    adicionar_arco(
        Pos2::new(rect.right() - raio, rect.top() + raio),
        1.5 * pi,
        2.0 * pi,
    );
    adicionar_arco(
        Pos2::new(rect.right() - raio, rect.bottom() - raio),
        0.0,
        0.5 * pi,
    );
    adicionar_arco(
        Pos2::new(rect.left() + raio, rect.bottom() - raio),
        0.5 * pi,
        pi,
    );
    if pontos.len() < 2 {
        return;
    }
    pontos.push(pontos[0]);

    let comprimento_traco = 4.0_f32;
    let comprimento_espaco = 4.0_f32;
    let ciclo = comprimento_traco + comprimento_espaco;
    let mut fase = 0.0_f32;
    for par in pontos.windows(2) {
        let inicio = par[0];
        let fim = par[1];
        let delta = fim - inicio;
        let comprimento = delta.length();
        if comprimento <= 0.0 {
            continue;
        }
        let direcao = delta / comprimento;
        let mut percorrido = 0.0_f32;
        while percorrido < comprimento {
            let posicao_no_ciclo = fase % ciclo;
            if posicao_no_ciclo < comprimento_traco {
                let restante_traco = comprimento_traco - posicao_no_ciclo;
                let passo = restante_traco.min(comprimento - percorrido);
                let p0 = inicio + direcao * percorrido;
                let p1 = inicio + direcao * (percorrido + passo);
                painter.line_segment([p0, p1], stroke);
                percorrido += passo;
                fase += passo;
            } else {
                let restante_espaco = ciclo - posicao_no_ciclo;
                let passo = restante_espaco.min(comprimento - percorrido);
                percorrido += passo;
                fase += passo;
            }
        }
    }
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

fn desenhar_icone_voltar(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_icone(painter, o, t, &[(19.0, 12.0), (5.0, 12.0)], cor);
    linha_icone(painter, o, t, &[(11.0, 6.0), (5.0, 12.0), (11.0, 18.0)], cor);
}

fn desenhar_icone_descricao(painter: &Painter, rect: Rect, cor: Color32) {
    let o = rect.left_top();
    let t = rect.width();
    linha_fechada_icone(
        painter,
        o,
        t,
        &[
            (15.0, 2.0),
            (6.0, 2.0),
            (4.0, 4.0),
            (4.0, 20.0),
            (20.0, 20.0),
            (20.0, 7.0),
        ],
        cor,
    );
    linha_icone(painter, o, t, &[(14.5, 2.0), (14.5, 7.5), (20.0, 7.5)], cor);
    linha_icone(painter, o, t, &[(8.0, 12.0), (16.0, 12.0)], cor);
    linha_icone(painter, o, t, &[(8.0, 16.0), (14.0, 16.0)], cor);
}

fn desenhar_sidebar(ui: &mut Ui) {
    let fixture = fixtures::biblioteca();
    let area = ui.max_rect();
    let painter = ui.painter().clone();
    let x0 = area.left();
    let top = area.top();
    let largura = area.width();

    // Marca Leitura Just-in-Time
    let logo_icone = Rect::from_min_size(Pos2::new(x0 + 8.0, top + 1.0), Vec2::splat(16.0));
    desenhar_icone_livro_aberto(&painter, logo_icone, ACENTO_PRIMARIO);
    painter.text(
        Pos2::new(x0 + 8.0 + 16.0 + 8.0, top + 9.0),
        Align2::LEFT_CENTER,
        "Leitura Just-in-Time",
        tema::fonte_ui(13.0),
        TEXTO_PRIMARIO,
    );

    // Navegação principal (Biblioteca ativa)
    let nav_top = top + 18.0 + 24.0;
    let itens = ["Biblioteca", "Em leitura", "Concluídos"];
    for (indice, rotulo) in itens.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(x0, nav_top + indice as f32 * 36.0),
            Vec2::new(largura, 32.0),
        );
        let ativo = indice == 0;
        if ativo {
            painter.rect_filled(rect, RAIO_BOTAO, ACENTO_FUNDO_SUAVE);
        }
        let cor = if ativo {
            ACENTO_TEXTO_ATIVO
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
    let livros = fixture.livros;
    let indices: Vec<usize> = if livros.len() >= 3 {
        vec![0, 2, 1]
    } else {
        (0..livros.len()).collect()
    };
    for (posicao, indice_livro) in indices.iter().enumerate().take(3) {
        let Some(livro) = livros.get(*indice_livro) else {
            continue;
        };
        let row = Rect::from_min_size(
            Pos2::new(x0, itens_top + posicao as f32 * 34.0),
            Vec2::new(largura, 30.0),
        );
        let cor_titulo = if posicao == 0 {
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
            livro.titulo,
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
        fixture.total_livros_locais,
        tema::fonte_mono(12.0),
        TEXTO_SECUNDARIO,
    );
    painter.text(
        Pos2::new(x0 + largura - 8.0, footer_y),
        Align2::RIGHT_CENTER,
        fixture.versao,
        tema::fonte_mono(12.0),
        TEXTO_SECUNDARIO,
    );
}
