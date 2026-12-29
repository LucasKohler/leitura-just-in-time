use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use egui::Key;

use crate::biblioteca::{self, ResumoLivro};
use crate::estado::{self, EstadoLocal, UltimaLeitura};
use crate::modelos::{CapituloMapa, FormatoLivro, Prioridade, RelatorioCapitulo};
use crate::paginas::{
    capitulos_do_mapa, derivar_offset_do_cabecalho_valido, pagina_do_conceito_disponivel,
    PaginasDisponiveis,
};
use crate::parsers::relatorio::parse_relatorio;
use crate::pdf::{self, MotorPdf, OcorrenciaBusca, PaginaRenderizada};
use crate::ui::telas::{
    AcaoBiblioteca, AcaoEnvio, AcaoEstudio, AcaoFixacao, AcaoMapa, AbaEstudio, TelaBiblioteca,
    TelaEnviar, TelaEstudio, TelaFixacao, TelaMapa,
};
use crate::ui::busca::{self, BuscaGlobal, GrupoBusca, ResultadoBusca};
use crate::ui::chrome;
use crate::ui::leitura::{ModoLeitura, PreferenciasLeitura};
use crate::ui::tema;
use crate::ui::telas::estudio::CapituloEstudio;
use crate::ui::telas::fixacao::CapituloSidebar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelaAtual {
    Biblioteca,
    Mapa,
    Estudio,
    Fixacao,
    Enviar,
}

pub const TITULO_JANELA: &str = "Leitura Just-in-Time";
pub const LARGURA_JANELA: f32 = 1440.0;
pub const ALTURA_JANELA: f32 = 900.0;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct IdentidadeArquivo {
    caminho: PathBuf,
    tamanho: u64,
    modificado: Option<SystemTime>,
}

fn identidade_arquivo(caminho: &Path) -> Option<IdentidadeArquivo> {
    let metadata = fs::metadata(caminho).ok()?;
    if !metadata.is_file() {
        return None;
    }
    Some(IdentidadeArquivo {
        caminho: caminho.to_path_buf(),
        tamanho: metadata.len(),
        modificado: metadata.modified().ok(),
    })
}

struct MotorCache {
    slug: String,
    caminho: PathBuf,
    tamanho: u64,
    modificado: Option<SystemTime>,
    txt_auxiliar: Option<IdentidadeArquivo>,
    motor: Arc<dyn MotorPdf>,
}

pub struct AppLeitor {
    pub raiz: PathBuf,
    pub preferencias_leitura: PreferenciasLeitura,
    motor_cache: Option<MotorCache>,
    pub estado: EstadoLocal,
    pub resumos: Vec<ResumoLivro>,
    pub tela_atual: TelaAtual,
    pub biblioteca: TelaBiblioteca,
    pub mapa: Option<TelaMapa>,
    pub estudio: Option<TelaEstudio>,
    pub fixacao: Option<TelaFixacao>,
    pub enviar: Option<TelaEnviar>,
    pub slug_estudio: Option<String>,
    pub numero_estudio: Option<u32>,
    pub lateral_visivel: bool,
    pub busca: BuscaGlobal,
}

impl std::fmt::Debug for AppLeitor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppLeitor")
            .field("raiz", &self.raiz)
            .field("tela_atual", &self.tela_atual)
            .field("resumos", &self.resumos.len())
            .field("slug_estudio", &self.slug_estudio)
            .field("numero_estudio", &self.numero_estudio)
            .finish()
    }
}

pub fn resolver_raiz_aplicativo(cli_raiz: Option<&Path>) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|caminho| caminho.parent().map(Path::to_path_buf));
    let env_raiz = std::env::var("LEITURA_JIT_ROOT").ok();
    biblioteca::resolver_raiz_biblioteca(cli_raiz, env_raiz.as_deref(), &cwd, exe_dir.as_deref())
}

impl Default for AppLeitor {
    fn default() -> Self {
        Self::nova(resolver_raiz_aplicativo(None))
    }
}

impl AppLeitor {
    pub fn nova(raiz: impl Into<PathBuf>) -> Self {
        let raiz = raiz.into();
        let estado = estado::carregar_estado(&raiz);
        let resumos = biblioteca::descobrir_livros(&raiz, &estado);
        let estado_biblioteca = estado_para_biblioteca(&estado, &resumos);
        let mut biblioteca =
            TelaBiblioteca::de_resumos_com_estado(resumos.clone(), &estado_biblioteca);
        biblioteca.definir_raiz_busca(Some(raiz.clone()));
        Self {
            raiz,
            preferencias_leitura: PreferenciasLeitura::default(),
            motor_cache: None,
            estado,
            resumos,
            tela_atual: TelaAtual::Biblioteca,
            biblioteca,
            mapa: None,
            estudio: None,
            fixacao: None,
            enviar: None,
            slug_estudio: None,
            numero_estudio: None,
            lateral_visivel: true,
            busca: BuscaGlobal::default(),
        }
    }

    pub fn com_raiz(raiz: impl Into<PathBuf>) -> Self {
        Self::nova(raiz)
    }

    pub fn tela_atual(&self) -> TelaAtual {
        self.tela_atual
    }

    pub fn recarregar_biblioteca(&mut self) {
        self.estado = estado::carregar_estado(&self.raiz);
        self.resumos = biblioteca::descobrir_livros(&self.raiz, &self.estado);
        let estado_biblioteca = estado_para_biblioteca(&self.estado, &self.resumos);
        self.biblioteca =
            TelaBiblioteca::de_resumos_com_estado(self.resumos.clone(), &estado_biblioteca);
        self.biblioteca.lateral_visivel = self.lateral_visivel;
        self.biblioteca.definir_raiz_busca(Some(self.raiz.clone()));
    }

    fn livros_para_seletor(&self) -> Vec<(String, String)> {
        self.resumos
            .iter()
            .map(|resumo| (resumo.slug.clone(), resumo.titulo.clone()))
            .collect()
    }

    fn aplicar_estado_comum(&mut self) {
        let lateral = self.lateral_visivel;
        let livros = self.livros_para_seletor();
        self.biblioteca.lateral_visivel = lateral;
        if let Some(mapa) = self.mapa.as_mut() {
            mapa.lateral_visivel = lateral;
            mapa.livros = livros.clone();
        }
        if let Some(estudio) = self.estudio.as_mut() {
            estudio.lateral_visivel = lateral;
            estudio.livros = livros.clone();
        }
        if let Some(fixacao) = self.fixacao.as_mut() {
            fixacao.lateral_visivel = lateral;
            fixacao.livros = livros.clone();
        }
        if let Some(enviar) = self.enviar.as_mut() {
            enviar.lateral_visivel = lateral;
            enviar.livros = livros;
        }
    }

    fn alternar_lateral(&mut self) {
        self.lateral_visivel = !self.lateral_visivel;
        self.aplicar_estado_comum();
    }

    pub fn abrir_biblioteca(&mut self) {
        self.busca.fechar();
        self.recarregar_biblioteca();
        self.tela_atual = TelaAtual::Biblioteca;
    }

    fn resumo_por_slug(&self, slug: &str) -> Option<&ResumoLivro> {
        self.resumos.iter().find(|resumo| resumo.slug == slug)
    }

    fn resumo_atualizado(&mut self, slug: &str) -> Option<ResumoLivro> {
        if let Some(resumo) = self.resumo_por_slug(slug) {
            return Some(resumo.clone());
        }
        self.recarregar_biblioteca();
        self.resumo_por_slug(slug).cloned()
    }

    fn abrir_motor_com_cache(&mut self, resumo: &ResumoLivro) -> Result<Arc<dyn MotorPdf>, String> {
        let Some(caminho) = resumo.arquivo_origem.clone() else {
            self.motor_cache = None;
            return Err("Arquivo do livro não encontrado no disco.".to_string());
        };
        let metadata = match fs::metadata(&caminho) {
            Ok(metadata) if metadata.is_file() => metadata,
            _ => {
                self.motor_cache = None;
                return Err(format!(
                    "Arquivo do livro não encontrado no disco: {}",
                    caminho.display()
                ));
            }
        };
        let tamanho = metadata.len();
        let modificado = metadata.modified().ok();
        let txt_auxiliar = identidade_arquivo(
            &self
                .raiz
                .join("livros")
                .join(format!("{}.txt", resumo.slug)),
        );
        if let Some(cache) = &self.motor_cache {
            if cache.slug == resumo.slug
                && cache.caminho == caminho
                && cache.tamanho == tamanho
                && cache.modificado == modificado
                && cache.txt_auxiliar == txt_auxiliar
            {
                return Ok(cache.motor.clone());
            }
        }
        self.motor_cache = None;
        let motor = abrir_motor(resumo, &self.raiz)?;
        let motor: Arc<dyn MotorPdf> = Arc::from(motor);
        self.motor_cache = Some(MotorCache {
            slug: resumo.slug.clone(),
            caminho,
            tamanho,
            modificado,
            txt_auxiliar,
            motor: motor.clone(),
        });
        Ok(motor)
    }

    pub fn abrir_mapa(&mut self, slug: &str) -> bool {
        self.busca.fechar();
        let Some(resumo) = self.resumo_atualizado(slug) else {
            return false;
        };
        let relatorios = listar_relatorios(&self.raiz, slug);
        let total = match self.abrir_motor_com_cache(&resumo) {
            Ok(motor) => {
                let total = motor.total_paginas();
                if total > 0 {
                    total
                } else {
                    total_paginas_fallback(&resumo)
                }
            }
            Err(_) => total_paginas_fallback(&resumo),
        };
        let com_paginas = capitulos_com_paginas(&self.raiz, slug, &resumo, total);
        let mut tela = TelaMapa::de_resumo_com_relatorios(&resumo, &relatorios);
        tela.aplicar_paginas_por_capitulo(&com_paginas, resumo.mapa.as_ref());
        tela.lateral_visivel = self.lateral_visivel;
        tela.livros = self.livros_para_seletor();
        self.mapa = Some(tela);
        self.tela_atual = TelaAtual::Mapa;
        true
    }

    pub fn abrir_estudio(
        &mut self,
        slug: &str,
        numero: Option<u32>,
        pagina: Option<u32>,
    ) -> bool {
        self.busca.fechar();
        let Some(resumo) = self.resumo_atualizado(slug) else {
            return false;
        };
        let relatorios = listar_relatorios(&self.raiz, slug);
        let resultado_motor = self.abrir_motor_com_cache(&resumo);
        let total_motor = resultado_motor
            .as_ref()
            .map(|motor| motor.total_paginas())
            .unwrap_or(0);
        let total = if total_motor > 0 {
            total_motor
        } else {
            total_paginas_fallback(&resumo)
        };
        let com_paginas = capitulos_com_paginas_com_lista(
            &self.raiz,
            slug,
            &resumo,
            total,
            &relatorios,
        );
        if com_paginas.is_empty() {
            if resumo.mapa.is_some() {
                return self.abrir_mapa(slug);
            }
            return false;
        }
        let disponiveis: Vec<u32> = com_paginas.iter().map(|(numero, _)| *numero).collect();
        let ultima = self
            .estado
            .ultima_leitura
            .as_ref()
            .filter(|ultima| ultima.livro_slug == slug)
            .cloned();

        let numero_alvo = if let Some(numero) = numero {
            if !disponiveis.contains(&numero) {
                return false;
            }
            numero
        } else if let Some(pagina) = pagina {
            let Some(numero) = capitulo_para_pagina_disponivel(&com_paginas, pagina) else {
                return false;
            };
            numero
        } else if let Some(ultima) = &ultima {
            let numero = ultima
                .capitulo_id
                .trim()
                .parse::<u32>()
                .unwrap_or(1);
            if disponiveis.contains(&numero) {
                numero
            } else {
                disponiveis[0]
            }
        } else {
            disponiveis[0]
        };

        let relatorio = carregar_relatorio(&self.raiz, slug, &resumo, Some(numero_alvo), total);
        let paginas = PaginasDisponiveis::calcular(
            Some(&relatorio),
            resumo.mapa.as_ref(),
            numero_alvo,
            total,
            resumo.formato.clone(),
        );
        let pagina_alvo = pagina
            .or_else(|| {
                if numero.is_none() {
                    ultima
                        .as_ref()
                        .map(|ultima| ultima.pagina_pdf)
                        .filter(|pagina| *pagina > 0)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| paginas.inicio_capitulo());
        let pagina_final = if total > 0 {
            paginas.normalizar(pagina_alvo, total)
        } else {
            pagina_alvo.max(1)
        };

        let mut tela = TelaEstudio::de_relatorio(resumo.titulo.clone(), &relatorio);
        tela.preferencias = self.preferencias_leitura;
        tela.livro_slug = slug.to_string();
        tela.lateral_visivel = self.lateral_visivel;
        tela.livros = self.livros_para_seletor();
        let capitulos = montar_capitulos_estudio(&self.raiz, slug, &resumo, numero_alvo);
        let indice_ativo = capitulos
            .iter()
            .position(|capitulo| capitulo.numero == numero_alvo)
            .unwrap_or(0);
        tela.capitulos = capitulos;
        tela.capitulo_ativo = indice_ativo;

        match resultado_motor {
            Ok(motor) => {
                tela = tela.com_motor_arc(motor);
                tela.definir_paginas(paginas);
                tela.ir_para_pagina(pagina_final);
            }
            Err(mensagem) => {
                tela = tela.com_erro_pdf(mensagem);
                if total > 0 {
                    tela.total_paginas = total;
                }
                tela.definir_paginas(paginas);
                tela.ir_para_pagina(pagina_final);
            }
        }

        self.estudio = Some(tela);
        self.slug_estudio = Some(slug.to_string());
        self.numero_estudio = Some(numero_alvo);
        self.tela_atual = TelaAtual::Estudio;
        self.sincronizar_ultima_leitura_estudio();
        true
    }

    pub fn abrir_fixacao(
        &mut self,
        slug: &str,
        numero: Option<u32>,
        pagina: Option<u32>,
    ) -> bool {
        self.busca.fechar();
        let Some(resumo) = self.resumo_atualizado(slug) else {
            return false;
        };
        let relatorios = listar_relatorios(&self.raiz, slug);
        let resultado_motor = self.abrir_motor_com_cache(&resumo);
        let total_motor = resultado_motor
            .as_ref()
            .map(|motor| motor.total_paginas())
            .unwrap_or(0);
        let total = if total_motor > 0 {
            total_motor
        } else {
            total_paginas_fallback(&resumo)
        };
        let com_paginas = capitulos_com_paginas_com_lista(
            &self.raiz,
            slug,
            &resumo,
            total,
            &relatorios,
        );
        if com_paginas.is_empty() {
            return false;
        }
        let disponiveis: Vec<u32> = com_paginas.iter().map(|(numero, _)| *numero).collect();
        let numero_alvo = if let Some(numero) = numero {
            if !disponiveis.contains(&numero) {
                return false;
            }
            numero
        } else if let Some(pagina) = pagina {
            let Some(numero) = capitulo_para_pagina_disponivel(&com_paginas, pagina) else {
                return false;
            };
            numero
        } else if let Some(ultima) = self
            .estado
            .ultima_leitura
            .as_ref()
            .filter(|ultima| ultima.livro_slug == slug)
        {
            let numero = ultima.capitulo_id.trim().parse::<u32>().unwrap_or(1);
            if disponiveis.contains(&numero) {
                numero
            } else {
                disponiveis[0]
            }
        } else {
            disponiveis[0]
        };

        let relatorio = carregar_relatorio(&self.raiz, slug, &resumo, Some(numero_alvo), total);
        let paginas = PaginasDisponiveis::calcular(
            Some(&relatorio),
            resumo.mapa.as_ref(),
            numero_alvo,
            total,
            resumo.formato.clone(),
        );
        let capitulo_id = format!("{numero_alvo:02}");
        let mut tela = TelaFixacao::de_relatorio_com_contexto(
            &relatorio,
            &self.estado,
            &resumo.titulo,
            slug,
            &capitulo_id,
        );
        tela.preferencias = self.preferencias_leitura;
        tela.capitulos = montar_capitulos_fixacao(&self.raiz, slug, &resumo, numero_alvo);
        tela.capitulo_selecionado = Some(numero_alvo);
        tela.breadcrumb = vec![
            "Biblioteca".to_string(),
            resumo.titulo.clone(),
            tela.capitulo.clone(),
            "Fixação".to_string(),
        ];
        tela.lateral_visivel = self.lateral_visivel;
        tela.livros = self.livros_para_seletor();
        match resultado_motor {
            Ok(motor) => {
                tela = tela.com_motor(motor);
                tela.definir_paginas(paginas.clone());
                if let Some(pagina) = pagina.filter(|pagina| *pagina > 0) {
                    let alvo = if total > 0 {
                        paginas.normalizar(pagina, total)
                    } else {
                        pagina
                    };
                    if tela.pdf.pagina_destaque_pdf != Some(alvo) {
                        tela.pdf.mostrar_destaque = false;
                        tela.pdf.pagina_destaque_pdf = None;
                    }
                    tela.ir_para_pagina(alvo);
                } else {
                    let alvo_ativo = if tela.indice_ativa.is_some() {
                        tela.indice_ativa
                            .and_then(|indice| tela.perguntas.get(indice))
                            .and_then(|pergunta| pergunta.pagina_pdf_alvo)
                            .filter(|pagina| match paginas.faixa() {
                                Some((inicio, fim)) => *pagina >= inicio && *pagina <= fim,
                                None => paginas.contem(*pagina),
                            })
                    } else {
                        None
                    };
                    let alvo = alvo_ativo.unwrap_or_else(|| paginas.inicio_capitulo());
                    let manter_destaque = alvo_ativo.is_some()
                        && tela.pdf.pagina_destaque_pdf == Some(alvo);
                    if !manter_destaque {
                        tela.pdf.mostrar_destaque = false;
                        tela.pdf.pagina_destaque_pdf = None;
                    }
                    tela.ir_para_pagina(alvo);
                }
            }
            Err(mensagem) => {
                tela.pdf.total_paginas = 0;
                tela.pdf.pagina_atual = 0;
                tela.pdf.mostrar_destaque = false;
                tela.pdf.pagina_destaque_pdf = None;
                tela.pdf.titulo_pagina = "Arquivo do livro ausente".to_string();
                tela.pdf.paragrafos = vec![mensagem];
                tela.pdf.paragrafos_secundarios = Vec::new();
                tela.pdf.folha_rodape = "PDF indisponivel".to_string();
            }
        }
        self.fixacao = Some(tela);
        self.tela_atual = TelaAtual::Fixacao;
        true
    }

    pub fn abrir_enviar_novo(&mut self) {
        self.busca.fechar();
        let mut tela = TelaEnviar::nova(self.raiz.clone());
        tela.definir_seletor_arquivo(selecionar_arquivo_nativo);
        tela.lateral_visivel = self.lateral_visivel;
        tela.livros = self.livros_para_seletor();
        self.enviar = Some(tela);
        self.tela_atual = TelaAtual::Enviar;
    }

    pub fn abrir_enviar_para_livro(&mut self, slug: &str) -> bool {
        self.busca.fechar();
        let Some(resumo) = self.resumo_atualizado(slug) else {
            self.abrir_enviar_novo();
            return false;
        };
        let mut tela = TelaEnviar::nova(self.raiz.clone());
        tela.definir_seletor_arquivo(selecionar_arquivo_nativo);
        tela.lateral_visivel = self.lateral_visivel;
        tela.livros = self.livros_para_seletor();
        if let Some(caminho) = resumo.arquivo_origem.as_ref().filter(|caminho| caminho.is_file()) {
            tela.selecionar_arquivo(caminho.clone());
        }
        if !resumo.objetivo.trim().is_empty() {
            tela.objetivo = resumo.objetivo.clone();
        }
        self.enviar = Some(tela);
        self.tela_atual = TelaAtual::Enviar;
        true
    }

    pub fn retomar_leitura(&mut self) -> bool {
        let Some(ultima) = self.estado.ultima_leitura.clone() else {
            return false;
        };
        if self.resumo_por_slug(&ultima.livro_slug).is_none() {
            self.recarregar_biblioteca();
        }
        if self.resumo_por_slug(&ultima.livro_slug).is_none() {
            return false;
        }
        let numero = ultima.capitulo_id.trim().parse::<u32>().ok();
        let pagina = if ultima.pagina_pdf > 0 {
            Some(ultima.pagina_pdf)
        } else {
            None
        };
        self.abrir_estudio(&ultima.livro_slug, numero, pagina)
    }

    fn processar_atalho_global(&mut self, ctx: &egui::Context) {
        if self.tela_atual == TelaAtual::Biblioteca {
            return;
        }
        let ctrl_k = ctx.input(|entrada| {
            let pelo_estado = entrada.modifiers.ctrl && entrada.key_pressed(Key::K);
            let pelo_evento = entrada.events.iter().any(|evento| {
                matches!(
                    evento,
                    egui::Event::Key {
                        key: Key::K,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.ctrl
                )
            });
            pelo_estado || pelo_evento
        });
        if !ctrl_k {
            return;
        }
        if self.tela_atual == TelaAtual::Enviar
            && self
                .enviar
                .as_ref()
                .is_some_and(|enviar| enviar.carregando)
        {
            return;
        }
        if self.busca.aberta {
            self.busca.selecionar_tudo();
            return;
        }
        self.abrir_busca_global();
    }

    fn guardar_rascunho_fixacao(&mut self) {
        if let Some(fixacao) = self.fixacao.as_mut() {
            fixacao.guardar_rascunhos();
        }
        self.sincronizar_estado_fixacao();
    }

    fn fechar_seletores(&mut self) {
        if let Some(mapa) = self.mapa.as_mut() {
            mapa.seletor_livro_aberto = false;
        }
        if let Some(estudio) = self.estudio.as_mut() {
            estudio.seletor_livro_aberto = false;
        }
        if let Some(fixacao) = self.fixacao.as_mut() {
            fixacao.seletor_livro_aberto = false;
        }
    }

    fn abrir_busca_global(&mut self) {
        if self.tela_atual == TelaAtual::Biblioteca {
            return;
        }
        if self.tela_atual == TelaAtual::Enviar
            && self
                .enviar
                .as_ref()
                .is_some_and(|enviar| enviar.carregando)
        {
            return;
        }
        if self.tela_atual == TelaAtual::Fixacao {
            self.guardar_rascunho_fixacao();
        }
        self.fechar_seletores();
        self.busca.abrir();
    }

    fn campo_busca_atual(&self) -> Option<egui::Rect> {
        match self.tela_atual {
            TelaAtual::Biblioteca => self.biblioteca.ultimo_topo.busca,
            TelaAtual::Mapa => self.mapa.as_ref().and_then(|tela| tela.ultimo_topo.busca),
            TelaAtual::Estudio => self.estudio.as_ref().and_then(|tela| tela.ultimo_topo.busca),
            TelaAtual::Fixacao => self.fixacao.as_ref().and_then(|tela| tela.ultimo_topo.busca),
            TelaAtual::Enviar => self.enviar.as_ref().and_then(|tela| tela.ultimo_topo.busca),
        }
    }

    fn fechar_busca_global(&mut self, ctx: &egui::Context) {
        self.busca.fechar();
        busca::publicar_aberta(ctx, false);
    }

    fn atualizar_resultados_busca_global(&mut self, ctx: &egui::Context) {
        if !self.busca.aberta {
            return;
        }
        let consulta = self.busca.texto.trim().to_string();
        if self.busca.ultima_consulta.as_deref() == Some(consulta.as_str()) {
            return;
        }
        self.busca.ultima_consulta = Some(consulta.clone());
        self.busca.atualizacoes = self.busca.atualizacoes.saturating_add(1);
        self.busca.selecao = 0;
        self.busca.scroll_lista = 0.0;
        if consulta.is_empty() {
            self.busca.grupos.clear();
            return;
        }
        let grupos = if self.tela_atual == TelaAtual::Enviar {
            self.resultados_busca_enviar(&consulta)
        } else {
            self.resultados_busca_livro_atual(&consulta)
        };
        self.busca.grupos = grupos;
        if self.busca.selecao >= self.busca.total_itens() {
            self.busca.selecao = self.busca.total_itens().saturating_sub(1);
        }
        let _ = ctx;
    }

    fn resultados_busca_livro_atual(&mut self, consulta: &str) -> Vec<GrupoBusca> {
        let slug = match self.tela_atual {
            TelaAtual::Mapa => self.mapa.as_ref().map(|tela| tela.slug.clone()),
            TelaAtual::Estudio => self.slug_estudio.clone(),
            TelaAtual::Fixacao => self
                .fixacao
                .as_ref()
                .map(|tela| tela.livro_slug.clone()),
            TelaAtual::Enviar => Some(String::new()),
            TelaAtual::Biblioteca => Some(String::new()),
        };
        let Some(slug) = slug.filter(|slug| !slug.is_empty()) else {
            return Vec::new();
        };
        let Some(resumo) = self.resumo_por_slug(&slug).cloned() else {
            return Vec::new();
        };
        let relatorios = listar_relatorios(&self.raiz, &slug);
        let motor = self.abrir_motor_com_cache(&resumo).ok();
        let total_motor = motor
            .as_ref()
            .map(|motor| motor.total_paginas())
            .unwrap_or(0);
        let total = if total_motor > 0 {
            total_motor
        } else {
            total_paginas_fallback(&resumo)
        };
        let com_paginas = capitulos_com_paginas_com_lista(
            &self.raiz,
            &slug,
            &resumo,
            total,
            &relatorios,
        );
        let mut tela_mapa = TelaMapa::de_resumo_com_relatorios(&resumo, &relatorios);
        tela_mapa.aplicar_paginas_por_capitulo(&com_paginas, resumo.mapa.as_ref());
        let termo = normalizar_consulta_global(consulta);
        let offset = resumo.mapa.as_ref().and_then(|mapa| mapa.offset_pdf);

        let mut capitulos = Vec::new();
        for capitulo in tela_mapa
            .capitulos
            .iter()
            .filter(|capitulo| capitulo.relatorio_pronto)
        {
            let alvo = normalizar_consulta_global(&capitulo.rotulo);
            let titulo = normalizar_consulta_global(&capitulo.titulo);
            if alvo.contains(&termo) || titulo.contains(&termo) {
                capitulos.push(ResultadoBusca::Capitulo {
                    slug: slug.clone(),
                    numero: capitulo.numero,
                    rotulo: capitulo.rotulo.clone(),
                });
                if capitulos.len() >= 5 {
                    break;
                }
            }
        }

        let capitulos_conceito = resumo
            .mapa
            .as_ref()
            .map(|mapa| capitulos_do_mapa(mapa, &com_paginas))
            .unwrap_or_default();
        let conceitos_mapa = resumo
            .mapa
            .as_ref()
            .map(|mapa| mapa.conceitos.as_slice())
            .unwrap_or(&[]);
        let mut conceitos = Vec::new();
        for conceito in conceitos_mapa {
            if !normalizar_consulta_global(&conceito.conceito).contains(&termo) {
                continue;
            }
            let Some(pagina) = pagina_do_conceito_disponivel(
                conceito,
                offset,
                &capitulos_conceito,
                &com_paginas,
            ) else {
                continue;
            };
            conceitos.push(ResultadoBusca::Conceito {
                slug: slug.clone(),
                livro_titulo: None,
                nome: conceito.conceito.clone(),
                pagina_pdf: Some(pagina),
                pagina_rotulo: pagina_rotulo_busca(&com_paginas, pagina),
            });
            if conceitos.len() >= 5 {
                break;
            }
        }

        let mut trechos = Vec::new();
        let letras = consulta.chars().filter(|c| c.is_alphanumeric()).count();
        if let Some(motor) = motor.as_ref() {
            if letras >= 2 && !com_paginas.is_empty() {
                let mut vistos = std::collections::HashSet::new();
                for ocorrencia in motor.buscar_texto(consulta) {
                    let pagina = ocorrencia.pagina_1based as u32;
                    let Some(numero_capitulo) =
                        capitulo_para_pagina_disponivel(&com_paginas, pagina)
                    else {
                        continue;
                    };
                    let Some((_, paginas)) = com_paginas
                        .iter()
                        .find(|(numero, _)| *numero == numero_capitulo)
                    else {
                        continue;
                    };
                    if !paginas.contem(pagina) {
                        continue;
                    }
                    // Um trecho por página: o termo destacado mostra os outros ao abrir.
                    if !vistos.insert(pagina) {
                        continue;
                    }
                    let termo = busca::termo_no_trecho(&ocorrencia.trecho, consulta);
                    trechos.push(ResultadoBusca::Trecho {
                        slug: slug.clone(),
                        capitulo: numero_capitulo,
                        pagina_pdf: pagina,
                        pagina_rotulo: paginas.rotulo_pagina(pagina),
                        texto: busca::aparar_trecho(&ocorrencia.trecho, consulta),
                        termo,
                    });
                    if trechos.len() >= 8 {
                        break;
                    }
                }
            }
        }

        let mut grupos = Vec::new();
        if !capitulos.is_empty() {
            grupos.push(GrupoBusca::novo("Capítulos", capitulos));
        }
        if !conceitos.is_empty() {
            grupos.push(GrupoBusca::novo("Conceitos", conceitos));
        }
        if !trechos.is_empty() {
            grupos.push(GrupoBusca::novo("Trechos do livro", trechos));
        }
        grupos
    }

    fn resultados_busca_enviar(&mut self, consulta: &str) -> Vec<GrupoBusca> {
        let rapidos = biblioteca::buscar_rapido(&self.resumos, consulta);
        let mut livros = Vec::new();
        let mut conceitos = Vec::new();
        let mut disponibilidade: std::collections::HashMap<String, ContextoBuscaLivro> =
            std::collections::HashMap::new();
        for resultado in rapidos {
            match resultado {
                biblioteca::ResultadoBuscaRapida::Livro { slug, titulo, .. } => {
                    if livros.len() < 5 {
                        livros.push(ResultadoBusca::Livro { slug, titulo });
                    }
                }
                biblioteca::ResultadoBuscaRapida::Conceito {
                    slug_livro,
                    titulo_livro,
                    conceito,
                    paginas,
                    ..
                } => {
                    if conceitos.len() >= 5 {
                        continue;
                    }
                    let Some(resumo) = self.resumo_por_slug(&slug_livro).cloned() else {
                        continue;
                    };
                    let Some(mapa) = resumo.mapa.as_ref() else {
                        continue;
                    };
                    let Some(conceito_ref) = mapa
                        .conceitos
                        .iter()
                        .find(|item| item.conceito == conceito && item.paginas == paginas)
                    else {
                        continue;
                    };
                    let offset_mapa = mapa.offset_pdf;
                    let contexto = disponibilidade
                        .entry(slug_livro.clone())
                        .or_insert_with(|| {
                            let total = total_paginas_do_livro(&self.raiz, &resumo);
                            contexto_busca_do_livro(&self.raiz, &resumo, total)
                        });
                    let Some(pagina) = pagina_do_conceito_disponivel(
                        conceito_ref,
                        offset_mapa,
                        &contexto.capitulos,
                        &contexto.com_paginas,
                    ) else {
                        continue;
                    };
                    conceitos.push(ResultadoBusca::Conceito {
                        slug: slug_livro,
                        livro_titulo: Some(titulo_livro),
                        nome: conceito,
                        pagina_pdf: Some(pagina),
                        pagina_rotulo: String::new(),
                    });
                }
            }
        }
        let mut grupos = Vec::new();
        if !livros.is_empty() {
            grupos.push(GrupoBusca::novo("Livros", livros));
        }
        if !conceitos.is_empty() {
            grupos.push(GrupoBusca::novo("Conceitos", conceitos));
        }
        grupos
    }

    fn executar_resultado_busca(&mut self, ctx: &egui::Context, resultado: ResultadoBusca) {
        if self.tela_atual == TelaAtual::Fixacao {
            self.guardar_rascunho_fixacao();
        }
        self.fechar_busca_global(ctx);
        let modo_texto = self.preferencias_leitura.modo == ModoLeitura::Texto;
        match resultado {
            ResultadoBusca::Livro { slug, .. } => {
                if !self.abrir_estudio(&slug, None, None) {
                    self.abrir_mapa(&slug);
                }
            }
            ResultadoBusca::Capitulo { slug, numero, .. } => {
                self.abrir_estudio(&slug, Some(numero), None);
            }
            ResultadoBusca::Conceito {
                slug, pagina_pdf, ..
            } => {
                if modo_texto {
                    self.preferencias_leitura.modo = ModoLeitura::Hibrido;
                }
                self.abrir_estudio(&slug, None, pagina_pdf);
            }
            ResultadoBusca::Trecho {
                slug,
                capitulo,
                pagina_pdf,
                termo,
                ..
            } => {
                if modo_texto {
                    self.preferencias_leitura.modo = ModoLeitura::Hibrido;
                }
                if self.abrir_estudio(&slug, Some(capitulo), Some(pagina_pdf)) {
                    if let Some(estudio) = self.estudio.as_mut() {
                        estudio.definir_termo_busca_ativo(Some(termo));
                    }
                }
            }
        }
    }

    fn persistir_ultima_leitura(&mut self, nova: UltimaLeitura) {
        self.persistir_ultima_leitura_e_progresso(nova, None);
    }

    fn persistir_ultima_leitura_e_progresso(
        &mut self,
        nova: UltimaLeitura,
        progresso: Option<(String, u8)>,
    ) {
        let mudou_ultima = self.estado.ultima_leitura.as_ref() != Some(&nova);
        let precisa_progresso = progresso.as_ref().is_some_and(|(slug, valor)| {
            *valor > self.estado.progresso_livros.get(slug).copied().unwrap_or(0)
        });
        if !mudou_ultima && !precisa_progresso {
            return;
        }
        let base = self.estado.clone();
        let mut local = base.clone();
        if mudou_ultima {
            local.ultima_leitura = Some(nova);
        }
        if let Some((slug, valor)) = progresso {
            let atual = local.progresso_livros.get(&slug).copied().unwrap_or(0);
            local.progresso_livros.insert(slug, atual.max(valor));
        }
        let disco = estado::carregar_estado(&self.raiz);
        let mesclado = mesclar_estado_local(&base, &local, disco);
        if estado::salvar_estado(&self.raiz, &mesclado).is_ok() {
            self.estado = mesclado;
        }
    }

    fn sincronizar_ultima_leitura_estudio(&mut self) {
        let (slug, numero, pagina, capitulo_titulo, progresso) = {
            let Some(estudio) = self.estudio.as_ref() else {
                return;
            };
            let Some(slug) = self.slug_estudio.clone() else {
                return;
            };
            let Some(numero) = self.numero_estudio else {
                return;
            };
            let pagina = estudio.pagina_atual.max(1) as u32;
            let total = estudio.total_paginas.max(1) as u64;
            let progresso = (((pagina as u64) * 100) / total).clamp(1, 100) as u8;
            let capitulo_titulo = if !estudio.capitulo.trim().is_empty() {
                estudio.capitulo.trim().to_string()
            } else {
                format!("Capítulo {numero}")
            };
            (slug, numero, pagina, capitulo_titulo, progresso)
        };
        let slug_progresso = slug.clone();
        let nova = UltimaLeitura {
            livro_slug: slug,
            capitulo_id: format!("{numero:02}"),
            capitulo_titulo,
            pagina_pdf: pagina,
        };
        self.persistir_ultima_leitura_e_progresso(
            nova,
            Some((slug_progresso, progresso)),
        );
    }

    fn sincronizar_estado_fixacao(&mut self) {
        let Some(local) = self
            .fixacao
            .as_ref()
            .map(|fixacao| fixacao.estado_local.clone())
        else {
            return;
        };
        if local == self.estado {
            return;
        }
        let base = self.estado.clone();
        let disco = estado::carregar_estado(&self.raiz);
        let mesclado = mesclar_estado_local(&base, &local, disco);
        if estado::salvar_estado(&self.raiz, &mesclado).is_ok() {
            self.estado = mesclado.clone();
            if let Some(fixacao) = self.fixacao.as_mut() {
                fixacao.estado_local = mesclado;
            }
        }
    }

    fn tratar_acao_biblioteca(&mut self, acao: AcaoBiblioteca) {
        match acao {
            AcaoBiblioteca::AdicionarLivro => self.abrir_enviar_novo(),
            AcaoBiblioteca::AbrirMapa(slug) => {
                self.abrir_mapa(&slug);
            }
            AcaoBiblioteca::CriarMapa(slug) => {
                self.abrir_enviar_para_livro(&slug);
            }
            AcaoBiblioteca::AbrirLeitor(slug) => {
                self.abrir_estudio(&slug, None, None);
            }
            AcaoBiblioteca::AbrirConceito { slug, pagina_pdf } => {
                self.abrir_estudio(&slug, None, pagina_pdf);
            }
        }
    }

    fn tratar_acao_mapa(&mut self, acao: AcaoMapa, slug: &str) {
        match acao {
            AcaoMapa::AbrirLeitor(slug_mapa) => {
                let alvo = if slug_mapa.trim().is_empty() {
                    slug.to_string()
                } else {
                    slug_mapa
                };
                self.abrir_estudio(&alvo, None, None);
            }
            AcaoMapa::AbrirCapitulo {
                numero,
                relatorio_pronto: _,
                pagina_pdf: _,
            } => {
                self.abrir_estudio(slug, Some(numero), None);
            }
            AcaoMapa::AbrirConceito { pagina_pdf, .. } => {
                self.abrir_estudio(slug, None, pagina_pdf);
            }
            AcaoMapa::VoltarBiblioteca => self.abrir_biblioteca(),
            AcaoMapa::AbrirEstudio { numero, .. } => {
                self.abrir_estudio(slug, numero, None);
            }
            AcaoMapa::AbrirFixacao { numero, .. } => {
                self.abrir_fixacao(slug, numero, None);
            }
            AcaoMapa::GerarMapa => {
                self.abrir_enviar_para_livro(slug);
            }
            AcaoMapa::TrocarLivro(slug_novo) => {
                self.abrir_mapa(&slug_novo);
            }
        }
    }

    fn tratar_acao_estudio(
        &mut self,
        acao: AcaoEstudio,
        slug: &str,
        numero: u32,
        _pagina: u32,
    ) {
        match acao {
            AcaoEstudio::PraticarFixacao | AcaoEstudio::IrParaFixacao => {
                self.abrir_fixacao(slug, Some(numero), None);
            }
            AcaoEstudio::TrocarAba(aba) => match aba {
                AbaEstudio::Mapa => {
                    if !self.abrir_mapa(slug) {
                        self.abrir_biblioteca();
                    }
                }
                AbaEstudio::Leitura => {
                    self.tela_atual = TelaAtual::Estudio;
                }
                AbaEstudio::Fixacao => {
                    self.abrir_fixacao(slug, Some(numero), None);
                }
            },
            AcaoEstudio::SelecionarCapitulo(indice) => {
                let Some(capitulo) = self
                    .estudio
                    .as_ref()
                    .and_then(|estudio| estudio.capitulos.get(indice))
                    .cloned()
                else {
                    return;
                };
                self.abrir_estudio(slug, Some(capitulo.numero), None);
            }
            AcaoEstudio::SincronizarCitacao { pagina_pdf, .. } => {
                if let Some(mut nova) = self.estado.ultima_leitura.clone() {
                    if nova.livro_slug == slug && pagina_pdf > 0 {
                        nova.pagina_pdf = pagina_pdf;
                        self.persistir_ultima_leitura(nova);
                    }
                }
            }
            AcaoEstudio::BuscarNoPdf(_) => {}
            AcaoEstudio::AbrirLeitor => {
                self.tela_atual = TelaAtual::Estudio;
            }
            AcaoEstudio::TrocarLivro(slug_novo) => {
                self.abrir_estudio(&slug_novo, None, None);
            }
        }
    }

    fn tratar_acao_fixacao(
        &mut self,
        acao: AcaoFixacao,
        slug: &str,
        numero: u32,
        pagina: u32,
    ) {
        match acao {
            AcaoFixacao::IrParaAba(aba) => {
                let minusculo = aba.to_lowercase();
                if minusculo.contains("mapa") {
                    if !self.abrir_mapa(slug) {
                        self.abrir_biblioteca();
                    }
                } else if minusculo.contains("leitura") {
                    self.abrir_estudio(slug, Some(numero), Some(pagina));
                } else if minusculo.contains("fixa") {
                    self.tela_atual = TelaAtual::Fixacao;
                }
            }
            AcaoFixacao::VoltarParaLeitura => {
                self.abrir_estudio(slug, Some(numero), Some(pagina));
            }
            AcaoFixacao::SelecionarCapitulo(numero_capitulo) => {
                self.abrir_fixacao(slug, Some(numero_capitulo), None);
            }
            AcaoFixacao::AprofundarConceito { pagina_pdf, .. } => {
                self.abrir_estudio(slug, Some(numero), Some(pagina_pdf));
            }
            AcaoFixacao::SincronizarPdf { .. } => {}
            AcaoFixacao::TrocarLivro(slug_novo) => {
                self.abrir_fixacao(&slug_novo, None, None);
            }
        }
    }

    fn tratar_acao_envio(&mut self, acao: AcaoEnvio) {
        match acao {
            AcaoEnvio::VoltarBiblioteca => {
                self.enviar = None;
                self.abrir_biblioteca();
            }
            AcaoEnvio::MapaGerado(resultado) => {
                self.enviar = None;
                self.abrir_biblioteca();
                if !self.abrir_mapa(&resultado.slug) {
                    self.tela_atual = TelaAtual::Biblioteca;
                }
            }
        }
    }

    pub fn mostrar(&mut self, ctx: &egui::Context) {
        tema::aplicar_tema(ctx);
        self.aplicar_estado_comum();
        if self.tela_atual == TelaAtual::Enviar
            && self
                .enviar
                .as_ref()
                .is_some_and(|enviar| enviar.carregando)
            && self.busca.aberta
        {
            self.busca.fechar();
        }
        self.processar_atalho_global(ctx);
        busca::publicar_aberta(
            ctx,
            self.tela_atual != TelaAtual::Biblioteca && self.busca.aberta,
        );

        match self.tela_atual {
            TelaAtual::Biblioteca => {
                self.biblioteca.mostrar(ctx);
                let topo = self.biblioteca.ultimo_topo.acao.take();
                if let Some(acao) = topo {
                    match acao {
                        chrome::AcaoTopo::AlternarLateral => self.alternar_lateral(),
                        chrome::AcaoTopo::Migalha(_) => {}
                    }
                } else {
                    self.lateral_visivel = self.biblioteca.lateral_visivel;
                }
                if let Some(acao) = self.biblioteca.ultima_acao.take() {
                    self.tratar_acao_biblioteca(acao);
                }
            }
            TelaAtual::Mapa => {
                let (topo, acao, slug) = {
                    let Some(mapa) = self.mapa.as_mut() else {
                        self.abrir_biblioteca();
                        self.biblioteca.mostrar(ctx);
                        return;
                    };
                    mapa.mostrar(ctx);
                    (
                        mapa.ultimo_topo.acao.take(),
                        mapa.ultima_acao.take(),
                        mapa.slug.clone(),
                    )
                };
                let mut navegou = false;
                if let Some(acao_topo) = topo {
                    match acao_topo {
                        chrome::AcaoTopo::AlternarLateral => self.alternar_lateral(),
                        chrome::AcaoTopo::Migalha(0) => {
                            self.abrir_biblioteca();
                            navegou = true;
                        }
                        chrome::AcaoTopo::Migalha(_) => {}
                    }
                } else {
                    self.lateral_visivel = self
                        .mapa
                        .as_ref()
                        .map(|mapa| mapa.lateral_visivel)
                        .unwrap_or(self.lateral_visivel);
                }
                if !navegou {
                    if let Some(acao) = acao {
                        self.tratar_acao_mapa(acao, &slug);
                    }
                }
            }
            TelaAtual::Estudio => {
                let (topo, acao) = {
                    let Some(estudio) = self.estudio.as_mut() else {
                        self.abrir_biblioteca();
                        self.biblioteca.mostrar(ctx);
                        return;
                    };
                    estudio.mostrar(ctx);
                    self.preferencias_leitura = estudio.preferencias;
                    (estudio.ultimo_topo.acao.take(), estudio.ultima_acao.take())
                };
                self.sincronizar_ultima_leitura_estudio();
                let mut navegou = false;
                if let Some(acao_topo) = topo {
                    match acao_topo {
                        chrome::AcaoTopo::AlternarLateral => self.alternar_lateral(),
                        chrome::AcaoTopo::Migalha(0) => {
                            self.abrir_biblioteca();
                            navegou = true;
                        }
                        chrome::AcaoTopo::Migalha(1) => {
                            let slug = self.slug_estudio.clone().unwrap_or_default();
                            self.abrir_mapa(&slug);
                            navegou = true;
                        }
                        chrome::AcaoTopo::Migalha(_) => {}
                    }
                } else {
                    self.lateral_visivel = self
                        .estudio
                        .as_ref()
                        .map(|estudio| estudio.lateral_visivel)
                        .unwrap_or(self.lateral_visivel);
                }
                if !navegou {
                    if let Some(acao) = acao {
                        let slug = self.slug_estudio.clone().unwrap_or_default();
                        let numero = self.numero_estudio.unwrap_or(1);
                        let pagina = self
                            .estudio
                            .as_ref()
                            .map(|estudio| estudio.pagina_atual.max(1) as u32)
                            .unwrap_or(1);
                        self.tratar_acao_estudio(acao, &slug, numero, pagina);
                    }
                }
            }
            TelaAtual::Fixacao => {
                let (topo, acao) = {
                    let Some(fixacao) = self.fixacao.as_mut() else {
                        self.abrir_biblioteca();
                        self.biblioteca.mostrar(ctx);
                        return;
                    };
                    fixacao.mostrar(ctx);
                    self.preferencias_leitura = fixacao.preferencias;
                    let topo = fixacao.ultimo_topo.acao.take();
                    let acao = fixacao.ultima_acao.take();
                    if topo.is_some() || acao.is_some() {
                        fixacao.guardar_rascunhos();
                    }
                    (topo, acao)
                };
                self.sincronizar_estado_fixacao();
                let (slug, numero, pagina) = self
                    .fixacao
                    .as_ref()
                    .map(|fixacao| {
                        (
                            fixacao.livro_slug.clone(),
                            fixacao.capitulo_selecionado.unwrap_or(1),
                            fixacao.pdf.pagina_atual.max(1),
                        )
                    })
                    .unwrap_or_default();
                let mut navegou = false;
                if let Some(acao_topo) = topo {
                    match acao_topo {
                        chrome::AcaoTopo::AlternarLateral => self.alternar_lateral(),
                        chrome::AcaoTopo::Migalha(0) => {
                            self.abrir_biblioteca();
                            navegou = true;
                        }
                        chrome::AcaoTopo::Migalha(1) => {
                            self.abrir_mapa(&slug);
                            navegou = true;
                        }
                        chrome::AcaoTopo::Migalha(2) => {
                            let pagina = self
                                .estado
                                .ultima_leitura
                                .as_ref()
                                .filter(|ultima| {
                                    ultima.livro_slug == slug
                                        && ultima.capitulo_id == format!("{numero:02}")
                                })
                                .map(|ultima| ultima.pagina_pdf);
                            self.abrir_estudio(&slug, Some(numero), pagina);
                            navegou = true;
                        }
                        chrome::AcaoTopo::Migalha(_) => {}
                    }
                } else {
                    self.lateral_visivel = self
                        .fixacao
                        .as_ref()
                        .map(|fixacao| fixacao.lateral_visivel)
                        .unwrap_or(self.lateral_visivel);
                }
                if !navegou {
                    if let Some(acao) = acao {
                        self.tratar_acao_fixacao(acao, &slug, numero, pagina);
                    }
                }
            }
            TelaAtual::Enviar => {
                let (topo, acao, carregando) = {
                    let Some(enviar) = self.enviar.as_mut() else {
                        self.abrir_biblioteca();
                        self.biblioteca.mostrar(ctx);
                        return;
                    };
                    enviar.mostrar(ctx);
                    (
                        enviar.ultimo_topo.acao.take(),
                        enviar.ultima_acao.take(),
                        enviar.carregando,
                    )
                };
                let mut navegou = false;
                if let Some(acao_topo) = topo {
                    match acao_topo {
                        chrome::AcaoTopo::AlternarLateral => self.alternar_lateral(),
                        chrome::AcaoTopo::Migalha(_) => {
                            if !carregando {
                                self.enviar = None;
                                self.abrir_biblioteca();
                                navegou = true;
                            }
                        }
                    }
                } else {
                    self.lateral_visivel = self
                        .enviar
                        .as_ref()
                        .map(|enviar| enviar.lateral_visivel)
                        .unwrap_or(self.lateral_visivel);
                }
                if !navegou {
                    if let Some(acao) = acao {
                        self.tratar_acao_envio(acao);
                    }
                }
            }
        }

        if self.tela_atual != TelaAtual::Biblioteca {
            let tela_rect = ctx.screen_rect();
            let campo = self.campo_busca_atual();
            if !self.busca.aberta {
                if let Some(campo) = campo {
                    let clicou_campo = ctx.input(|entrada| {
                        entrada.pointer.button_clicked(egui::PointerButton::Primary)
                            && entrada
                                .pointer
                                .interact_pos()
                                .is_some_and(|pos| campo.contains(pos))
                    });
                    let carregando = self.tela_atual == TelaAtual::Enviar
                        && self
                            .enviar
                            .as_ref()
                            .is_some_and(|enviar| enviar.carregando);
                    if clicou_campo && !carregando {
                        self.abrir_busca_global();
                        self.busca.ultimo_campo = Some(campo);
                    }
                }
            } else {
                self.busca.ultimo_campo = campo;
            }
            if self.busca.aberta {
                busca::publicar_aberta(ctx, true);
                busca::bloquear_fundo(ctx, tela_rect);
                busca::mostrar_campo(ctx, &mut self.busca, tela_rect);
                if self.busca.aberta {
                    self.atualizar_resultados_busca_global(ctx);
                    busca::mostrar_lista(ctx, &mut self.busca, tela_rect);
                    if let Some(resultado) = self.busca.acao.take() {
                        self.executar_resultado_busca(ctx, resultado);
                    }
                }
            } else {
                busca::publicar_aberta(ctx, false);
            }
        } else {
            busca::publicar_aberta(ctx, false);
        }
    }
}

fn normalizar_consulta_global(texto: &str) -> String {
    let sem_acento: String = texto
        .to_lowercase()
        .chars()
        .map(pdf::remover_acento)
        .collect();
    sem_acento.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl eframe::App for AppLeitor {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.mostrar(ctx);
    }
}

fn selecionar_arquivo_nativo() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Selecionar livro")
        .add_filter("Livros (PDF ou EPUB)", &["pdf", "epub"])
        .pick_file()
}

fn listar_relatorios(raiz: &Path, slug: &str) -> Vec<String> {
    let dir = raiz.join("relatorios").join(slug);
    let Ok(entradas) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut nomes: Vec<String> = entradas
        .flatten()
        .filter_map(|entrada| {
            let caminho = entrada.path();
            if !caminho.is_file() {
                return None;
            }
            let nome = caminho.file_name()?.to_str()?.to_string();
            if !nome.to_lowercase().ends_with(".md") {
                return None;
            }
            let numero = numero_relatorio(&nome)?;
            if numero == 0 {
                return None;
            }
            Some(nome)
        })
        .collect();
    nomes.sort();
    nomes
}

fn numero_relatorio(nome: &str) -> Option<u32> {
    let (prefixo, _) = nome.split_once('-')?;
    if prefixo.len() != 2 || !prefixo.chars().all(|caractere| caractere.is_ascii_digit()) {
        return None;
    }
    prefixo.parse::<u32>().ok()
}

fn titulo_capitulo(resumo: &ResumoLivro, numero: u32, raiz: &Path, slug: &str) -> String {
    if let Some(capitulo) = resumo
        .mapa
        .as_ref()
        .and_then(|mapa| mapa.capitulos.iter().find(|capitulo| capitulo.numero == numero))
    {
        if !capitulo.titulo.trim().is_empty() {
            return capitulo.titulo.trim().to_string();
        }
    }
    if let Some(nome) = listar_relatorios(raiz, slug)
        .into_iter()
        .find(|nome| numero_relatorio(nome) == Some(numero))
    {
        let caminho = raiz.join("relatorios").join(slug).join(nome);
        if let Ok(conteudo) = fs::read_to_string(caminho) {
            if let Some(linha) = conteudo
                .lines()
                .find(|linha| linha.trim_start().starts_with("# "))
            {
                let titulo = linha.trim_start().trim_start_matches("# ").trim();
                if let Some((_, resto)) = titulo.split_once(" — ") {
                    if !resto.trim().is_empty() {
                        return resto.trim().to_string();
                    }
                }
                if !titulo.is_empty() {
                    return titulo.to_string();
                }
            }
        }
    }
    format!("Capítulo {numero}")
}

fn prioridade_capitulo(resumo: &ResumoLivro, numero: u32) -> Prioridade {
    resumo
        .mapa
        .as_ref()
        .and_then(|mapa| {
            mapa.capitulos
                .iter()
                .find(|capitulo| capitulo.numero == numero)
                .map(|capitulo| capitulo.prioridade.clone())
        })
        .unwrap_or(Prioridade::SoRelatorio)
}

fn relatorio_minimo(resumo: &ResumoLivro, numero: u32) -> RelatorioCapitulo {
    let titulo = titulo_capitulo(resumo, numero, Path::new(""), "");
    let prioridade = prioridade_capitulo(resumo, numero);
    RelatorioCapitulo {
        titulo: format!("Cap. {numero} — {titulo}"),
        numero: if numero > 0 { Some(numero) } else { None },
        prioridade: Some(prioridade),
        offset_pdf: resumo.mapa.as_ref().and_then(|mapa| mapa.offset_pdf),
        blocos: Vec::new(),
        perguntas: Vec::new(),
    }
}

fn carregar_relatorio(
    raiz: &Path,
    slug: &str,
    resumo: &ResumoLivro,
    numero: Option<u32>,
    total_paginas: usize,
) -> RelatorioCapitulo {
    let nomes = listar_relatorios(raiz, slug);
    let nome_alvo = if let Some(numero) = numero {
        nomes
            .iter()
            .find(|nome| numero_relatorio(nome) == Some(numero))
            .cloned()
    } else {
        nomes.first().cloned()
    };
    let numero_arquivo = nome_alvo.as_deref().and_then(numero_relatorio);
    if let Some(nome) = nome_alvo {
        let caminho = raiz.join("relatorios").join(slug).join(nome);
        if let Ok(markdown) = fs::read_to_string(&caminho) {
            let provisorio = parse_relatorio(&markdown, None);
            let offset = derivar_offset_do_cabecalho_valido(&provisorio, total_paginas)
                .or_else(|| resumo.mapa.as_ref().and_then(|mapa| mapa.offset_pdf));
            let mut relatorio = parse_relatorio(&markdown, offset);
            let numero_efetivo = relatorio.numero.or(numero_arquivo).or(numero);
            relatorio.numero = numero_efetivo;
            if relatorio.titulo.trim().is_empty() {
                let numero_texto = numero_efetivo.unwrap_or(0);
                relatorio.titulo = format!(
                    "Cap. {numero_texto} — {}",
                    titulo_capitulo(resumo, numero_texto, raiz, slug)
                );
            }
            if relatorio.prioridade.is_none() {
                relatorio.prioridade = Some(prioridade_capitulo(
                    resumo,
                    numero_efetivo.unwrap_or(1),
                ));
            }
            if relatorio.offset_pdf.is_none() {
                relatorio.offset_pdf = offset;
            }
            return relatorio;
        }
    }
    let numero_efetivo = numero
        .or(numero_arquivo)
        .or_else(|| {
            resumo
                .mapa
                .as_ref()
                .and_then(|mapa| mapa.capitulos.first().map(|capitulo| capitulo.numero))
        })
        .unwrap_or(1);
    let mut minimo = relatorio_minimo(resumo, numero_efetivo);
    if !slug.is_empty() && numero_efetivo > 0 {
        let titulo = titulo_capitulo(resumo, numero_efetivo, raiz, slug);
        minimo.titulo = format!("Cap. {numero_efetivo} — {titulo}");
    }
    minimo
}

fn montar_capitulos_estudio(
    raiz: &Path,
    slug: &str,
    resumo: &ResumoLivro,
    ativo: u32,
) -> Vec<CapituloEstudio> {
    let mut numeros: Vec<u32> = listar_relatorios(raiz, slug)
        .iter()
        .filter_map(|nome| numero_relatorio(nome))
        .collect();
    let prontos = numeros.clone();
    if let Some(mapa) = &resumo.mapa {
        numeros.extend(mapa.capitulos.iter().map(|capitulo| capitulo.numero));
    }
    if ativo > 0 {
        numeros.push(ativo);
    }
    numeros.sort_unstable();
    numeros.dedup();
    if numeros.is_empty() {
        numeros.push(ativo.max(1));
    }
    let mapa_capitulos: Vec<CapituloMapa> = resumo
        .mapa
        .as_ref()
        .map(|mapa| mapa.capitulos.clone())
        .unwrap_or_default();
    numeros
        .into_iter()
        .map(|numero| {
            let titulo = titulo_capitulo(resumo, numero, raiz, slug);
            let prioridade = mapa_capitulos
                .iter()
                .find(|capitulo| capitulo.numero == numero)
                .map(|capitulo| capitulo.prioridade.clone())
                .unwrap_or(Prioridade::SoRelatorio);
            CapituloEstudio {
                numero,
                rotulo: format!("Cap. {numero} — {titulo}"),
                prioridade,
                ativo: numero == ativo,
                relatorio_pronto: prontos.contains(&numero),
            }
        })
        .collect()
}

fn montar_capitulos_fixacao(
    raiz: &Path,
    slug: &str,
    resumo: &ResumoLivro,
    ativo: u32,
) -> Vec<CapituloSidebar> {
    let mut numeros: Vec<u32> = listar_relatorios(raiz, slug)
        .iter()
        .filter_map(|nome| numero_relatorio(nome))
        .collect();
    let prontos = numeros.clone();
    if let Some(mapa) = &resumo.mapa {
        numeros.extend(mapa.capitulos.iter().map(|capitulo| capitulo.numero));
    }
    if ativo > 0 {
        numeros.push(ativo);
    }
    numeros.sort_unstable();
    numeros.dedup();
    if numeros.is_empty() {
        numeros.push(ativo.max(1));
    }
    let mapa_capitulos: Vec<CapituloMapa> = resumo
        .mapa
        .as_ref()
        .map(|mapa| mapa.capitulos.clone())
        .unwrap_or_default();
    numeros
        .into_iter()
        .map(|numero| {
            let titulo = titulo_capitulo(resumo, numero, raiz, slug);
            let prioridade = mapa_capitulos
                .iter()
                .find(|capitulo| capitulo.numero == numero)
                .map(|capitulo| capitulo.prioridade.clone())
                .unwrap_or(Prioridade::SoRelatorio);
            CapituloSidebar {
                numero,
                rotulo: format!("Cap. {numero} — {titulo}"),
                prioridade,
                selecionado: numero == ativo,
                relatorio_pronto: prontos.contains(&numero),
            }
        })
        .collect()
}

fn total_paginas_fallback(resumo: &ResumoLivro) -> usize {
    let Some(mapa) = resumo.mapa.as_ref() else {
        return 0;
    };
    let offset = mapa.offset_pdf.unwrap_or(0) as i64;
    mapa.capitulos
        .iter()
        .filter_map(|capitulo| {
            capitulo
                .pagina_pdf_fim
                .filter(|pagina| *pagina > 0)
                .or_else(|| capitulo.pagina_pdf_inicio.filter(|pagina| *pagina > 0))
                .or_else(|| {
                    (capitulo.paginas_fim > 0)
                        .then(|| (capitulo.paginas_fim as i64 + offset).max(1) as u32)
                })
        })
        .max()
        .unwrap_or(0) as usize
}

#[derive(Debug, Clone)]
pub(crate) struct ContextoBuscaLivro {
    pub com_paginas: Vec<(u32, PaginasDisponiveis)>,
    pub capitulos: Vec<(u32, u32, u32, Option<i32>)>,
}

pub(crate) fn contexto_busca_do_livro(
    raiz: &Path,
    resumo: &ResumoLivro,
    total_paginas: usize,
) -> ContextoBuscaLivro {
    let relatorios = listar_relatorios(raiz, &resumo.slug);
    let com_paginas =
        capitulos_com_paginas_com_lista(raiz, &resumo.slug, resumo, total_paginas, &relatorios);
    let capitulos = resumo
        .mapa
        .as_ref()
        .map(|mapa| capitulos_do_mapa(mapa, &com_paginas))
        .unwrap_or_default();
    ContextoBuscaLivro {
        com_paginas,
        capitulos,
    }
}

type ChaveTotal = (IdentidadeArquivo, Option<IdentidadeArquivo>);

/// Contar as páginas abre o PDF inteiro (cerca de 0,4 s), e a busca precisa disso a cada letra:
/// o total fica guardado enquanto o arquivo não muda.
pub(crate) fn total_paginas_do_livro(raiz: &Path, resumo: &ResumoLivro) -> usize {
    static TOTAIS: OnceLock<Mutex<HashMap<ChaveTotal, usize>>> = OnceLock::new();
    let chave = resumo.arquivo_origem.as_ref().and_then(|caminho| {
        let txt = raiz.join("livros").join(format!("{}.txt", resumo.slug));
        Some((identidade_arquivo(caminho)?, identidade_arquivo(&txt)))
    });
    let totais = TOTAIS.get_or_init(Default::default);
    if let Some(chave) = &chave {
        if let Some(total) = totais.lock().ok().and_then(|totais| totais.get(chave).copied()) {
            return total;
        }
    }
    let total = abrir_motor(resumo, raiz)
        .map(|motor| motor.total_paginas())
        .unwrap_or(0);
    if total == 0 {
        return total_paginas_fallback(resumo);
    }
    if let (Some(chave), Ok(mut totais)) = (chave, totais.lock()) {
        totais.insert(chave, total);
    }
    total
}

fn capitulos_com_paginas(
    raiz: &Path,
    slug: &str,
    resumo: &ResumoLivro,
    total_paginas: usize,
) -> Vec<(u32, PaginasDisponiveis)> {
    let relatorios = listar_relatorios(raiz, slug);
    capitulos_com_paginas_com_lista(raiz, slug, resumo, total_paginas, &relatorios)
}

fn capitulos_com_paginas_com_lista(
    raiz: &Path,
    slug: &str,
    resumo: &ResumoLivro,
    total_paginas: usize,
    relatorios: &[String],
) -> Vec<(u32, PaginasDisponiveis)> {
    let mut numeros: Vec<u32> = relatorios
        .iter()
        .filter_map(|nome| numero_relatorio(nome))
        .collect();
    numeros.sort_unstable();
    numeros.dedup();
    numeros
        .into_iter()
        .map(|numero| {
            let relatorio = carregar_relatorio(raiz, slug, resumo, Some(numero), total_paginas);
            let paginas = PaginasDisponiveis::calcular(
                Some(&relatorio),
                resumo.mapa.as_ref(),
                numero,
                total_paginas,
                resumo.formato.clone(),
            );
            (numero, paginas)
        })
        .collect()
}

fn pagina_rotulo_busca(com_paginas: &[(u32, PaginasDisponiveis)], pagina: u32) -> String {
    if let Some(numero) = capitulo_para_pagina_disponivel(com_paginas, pagina) {
        if let Some((_, paginas)) = com_paginas.iter().find(|(numero_cap, _)| *numero_cap == numero) {
            return paginas.rotulo_pagina(pagina);
        }
    }
    format!("p. {pagina}")
}

fn capitulo_para_pagina_disponivel(
    com_paginas: &[(u32, PaginasDisponiveis)],
    pagina: u32,
) -> Option<u32> {
    let mut primeiro = None;
    for (numero, paginas) in com_paginas {
        if !paginas.contem(pagina) {
            continue;
        }
        if primeiro.is_none() {
            primeiro = Some(*numero);
        }
        if let Some((inicio, fim)) = paginas.faixa() {
            if pagina >= inicio && pagina <= fim {
                return Some(*numero);
            }
        }
    }
    primeiro
}


fn estado_para_biblioteca(estado: &EstadoLocal, resumos: &[ResumoLivro]) -> EstadoLocal {
    let mut sanitizado = estado.clone();
    let existe = sanitizado.ultima_leitura.as_ref().is_some_and(|ultima| {
        resumos
            .iter()
            .any(|resumo| resumo.slug == ultima.livro_slug)
    });
    if !existe {
        sanitizado.ultima_leitura = None;
    }
    sanitizado
}

/// Um rascunho nunca substitui a resposta que outra janela já verificou.
fn mesclar_resposta(disco: &mut EstadoLocal, chave: &str, local: &estado::RespostaSalva) {
    match disco.respostas.get_mut(chave) {
        Some(salva) if salva.verificada && !local.verificada => {
            salva.gabarito_revelado |= local.gabarito_revelado;
        }
        _ => {
            disco.respostas.insert(chave.to_string(), local.clone());
        }
    }
}

fn mesclar_estado_local(
    base: &EstadoLocal,
    local: &EstadoLocal,
    mut disco: EstadoLocal,
) -> EstadoLocal {
    if local.ultima_leitura != base.ultima_leitura {
        disco.ultima_leitura = local.ultima_leitura.clone();
    }
    for (slug, valor) in &local.progresso_livros {
        match disco.progresso_livros.get_mut(slug) {
            Some(atual) => *atual = (*atual).max(*valor),
            None => {
                disco.progresso_livros.insert(slug.clone(), *valor);
            }
        }
    }
    for (livro, capitulos) in &local.progresso_capitulos {
        let destino = disco.progresso_capitulos.entry(livro.clone()).or_default();
        for (capitulo, valor) in capitulos {
            match destino.get_mut(capitulo) {
                Some(atual) => *atual = (*atual).max(*valor),
                None => {
                    destino.insert(capitulo.clone(), *valor);
                }
            }
        }
    }
    for (chave, valor_base) in &base.respostas {
        match local.respostas.get(chave) {
            Some(valor_local) if valor_local != valor_base => {
                mesclar_resposta(&mut disco, chave, valor_local);
            }
            None => {
                disco.respostas.remove(chave);
            }
            _ => {}
        }
    }
    for (chave, valor_local) in &local.respostas {
        if !base.respostas.contains_key(chave) {
            mesclar_resposta(&mut disco, chave, valor_local);
        }
    }
    disco
}

struct MotorEpubTexto(pdf::epub::LeitorEpub);

impl MotorPdf for MotorEpubTexto {
    fn total_paginas(&self) -> usize {
        self.0.total_paginas()
    }

    fn modo_fallback(&self) -> bool {
        true
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        let mut pagina = self.0.renderizar_pagina(pagina_1based, escala, termo_destaque)?;
        pagina.modo_fallback = true;
        Ok(pagina)
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        self.0.buscar_texto(consulta)
    }
}

fn abrir_motor(resumo: &ResumoLivro, raiz: &Path) -> Result<Box<dyn MotorPdf>, String> {
    let Some(caminho) = resumo.arquivo_origem.as_ref() else {
        return Err("Arquivo do livro não encontrado no disco.".to_string());
    };
    if !caminho.is_file() {
        return Err(format!(
            "Arquivo do livro não encontrado no disco: {}",
            caminho.display()
        ));
    }
    match resumo.formato {
        FormatoLivro::Pdf => {
            let txt = raiz.join("livros").join(format!("{}.txt", resumo.slug));
            let txt_opcional = if txt.is_file() {
                Some(txt.as_path())
            } else {
                None
            };
            pdf::abrir_pdf(caminho, txt_opcional)
        }
        FormatoLivro::Epub => {
            let leitor = pdf::epub::LeitorEpub::abrir(caminho)?;
            Ok(Box::new(MotorEpubTexto(leitor)))
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use lopdf::{dictionary, Document, Object};

    fn salvar_pdf(caminho: &Path, paginas: usize) {
        let mut doc = Document::with_version("1.5");
        let raiz = doc.new_object_id();
        let folhas: Vec<Object> = (0..paginas)
            .map(|_| {
                doc.add_object(dictionary! {
                    "Type" => "Page",
                    "Parent" => raiz,
                    "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                })
                .into()
            })
            .collect();
        doc.objects.insert(
            raiz,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => folhas,
                "Count" => paginas as i64,
            }),
        );
        let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => raiz });
        doc.trailer.set("Root", catalogo);
        doc.save(caminho).expect("salvar PDF de teste");
    }

    #[test]
    fn total_de_paginas_nao_reabre_arquivo_intacto_e_reconta_quando_ele_muda() {
        let dir = tempfile::tempdir().expect("tempdir");
        let raiz = dir.path();
        fs::create_dir_all(raiz.join("livros")).unwrap();
        fs::create_dir_all(raiz.join("relatorios/alfa")).unwrap();
        let pdf = raiz.join("livros/alfa.pdf");
        salvar_pdf(&pdf, 7);
        fs::write(
            raiz.join("relatorios/alfa/objetivo.md"),
            "# Livro Alfa\n\n**Arquivo:** `livros/alfa.pdf`\n",
        )
        .unwrap();
        let resumo = biblioteca::descobrir_livros(raiz, &EstadoLocal::default()).remove(0);
        assert_eq!(total_paginas_do_livro(raiz, &resumo), 7);

        // Mesmo tamanho e mesma data, conteúdo ilegível: só responde 7 quem não reabriu.
        let meta = fs::metadata(&pdf).unwrap();
        fs::write(&pdf, vec![b'x'; meta.len() as usize]).unwrap();
        fs::File::options()
            .write(true)
            .open(&pdf)
            .unwrap()
            .set_modified(meta.modified().unwrap())
            .unwrap();
        assert_eq!(total_paginas_do_livro(raiz, &resumo), 7);

        salvar_pdf(&pdf, 9);
        assert_eq!(total_paginas_do_livro(raiz, &resumo), 9);
    }
}
