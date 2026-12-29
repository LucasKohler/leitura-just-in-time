use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};

use pdfium_render::prelude::{
    PdfDocument, PdfPage, PdfRenderConfig, PdfSearchDirection, PdfSearchOptions, Pdfium,
};

use crate::pdf::{
    buscar_em_paginas, clamp_escala, clamp_pagina, MotorPdf, OcorrenciaBusca,
    PaginaRenderizada, RetanguloNormalizado,
};

#[cfg(target_os = "windows")]
pub const NOME_BIBLIOTECA_PDFIUM: &str = "pdfium.dll";
#[cfg(target_os = "macos")]
pub const NOME_BIBLIOTECA_PDFIUM: &str = "libpdfium.dylib";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub const NOME_BIBLIOTECA_PDFIUM: &str = "libpdfium.so";

pub fn candidatos_biblioteca_pdfium(
    env_path: Option<&str>,
    exe_dir: Option<&Path>,
    raiz_repo: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidatos = Vec::new();
    if let Some(caminho) = env_path {
        let caminho = caminho.trim();
        if !caminho.is_empty() {
            candidatos.push(PathBuf::from(caminho));
        }
    }
    if let Some(diretorio) = exe_dir {
        candidatos.push(diretorio.join(NOME_BIBLIOTECA_PDFIUM));
    }
    if let Some(raiz) = raiz_repo {
        candidatos.push(
            raiz.join("assets")
                .join("pdfium")
                .join(NOME_BIBLIOTECA_PDFIUM),
        );
    }
    candidatos
}

enum ComandoPdfium {
    Abrir {
        caminho: PathBuf,
        candidatos: Vec<PathBuf>,
        resposta: Sender<Result<(u64, usize, Vec<String>, Vec<(f32, f32)>), String>>,
    },
    Renderizar {
        id: u64,
        pagina_1based: usize,
        escala: f32,
        texto_pagina: String,
        termo_destaque: Option<String>,
        resposta: Sender<Result<PaginaRenderizada, String>>,
    },
    Fechar {
        id: u64,
    },
}

static WORKER_PDFIUM: OnceLock<Result<Mutex<Sender<ComandoPdfium>>, String>> = OnceLock::new();

fn iniciar_worker_pdfium() -> Result<Mutex<Sender<ComandoPdfium>>, String> {
    let (tx_comando, rx_comando) = mpsc::channel::<ComandoPdfium>();
    std::thread::Builder::new()
        .name("pdfium-worker".to_string())
        .spawn(move || {
            let mut pdfium: Option<(PathBuf, &'static Pdfium)> = None;
            let mut documentos: HashMap<u64, PdfDocument<'static>> = HashMap::new();
            let mut proximo_id: u64 = 1;

            for comando in rx_comando {
                match comando {
                    ComandoPdfium::Abrir {
                        caminho,
                        candidatos,
                        resposta,
                    } => {
                        if candidatos.is_empty() {
                            let _ = resposta.send(Err(
                                "nenhum candidato de biblioteca PDFium configurado".to_string(),
                            ));
                            continue;
                        }
                        if !candidatos
                            .iter()
                            .any(|candidato| caminho_biblioteca(candidato).exists())
                        {
                            let _ = resposta.send(Err(
                                "biblioteca PDFium não encontrada nos candidatos".to_string(),
                            ));
                            continue;
                        }
                        let biblioteca = match &pdfium {
                            // Só cabe uma biblioteca por processo: recusa o pedido que aponta para outra.
                            Some((origem, biblioteca)) => {
                                if !candidatos.iter().any(|c| caminho_biblioteca(c) == *origem) {
                                    let _ = resposta.send(Err(format!(
                                        "PDFium já carregado de {}",
                                        origem.display()
                                    )));
                                    continue;
                                }
                                *biblioteca
                            }
                            None => match carregar_pdfium(&candidatos) {
                                Ok((origem, biblioteca)) => {
                                    pdfium = Some((origem, biblioteca));
                                    biblioteca
                                }
                                Err(erro) => {
                                    let _ = resposta.send(Err(erro));
                                    continue;
                                }
                            },
                        };
                        let documento = match biblioteca.load_pdf_from_file(&caminho, None) {
                            Ok(documento) => documento,
                            Err(erro) => {
                                let _ = resposta.send(Err(format!(
                                    "falha ao carregar PDF {}: {erro}",
                                    caminho.display()
                                )));
                                continue;
                            }
                        };
                        let total_paginas = documento.pages().len() as usize;
                        let mut textos = Vec::with_capacity(total_paginas);
                        let mut tamanhos = Vec::with_capacity(total_paginas);
                        for indice in 0..total_paginas {
                            let pagina = documento.pages().get(indice as u16).ok();
                            let texto = pagina
                                .as_ref()
                                .map(|pagina| {
                                    pagina
                                        .text()
                                        .map(|texto| texto.all())
                                        .unwrap_or_default()
                                })
                                .unwrap_or_default();
                            let tamanho = pagina
                                .as_ref()
                                .map(|pagina| {
                                    (pagina.width().value, pagina.height().value)
                                })
                                .unwrap_or(crate::pdf::PONTOS_PAGINA_PADRAO);
                            textos.push(texto);
                            tamanhos.push(tamanho);
                        }
                        let id = proximo_id;
                        proximo_id = proximo_id.wrapping_add(1);
                        documentos.insert(id, documento);
                        if resposta
                            .send(Ok((id, total_paginas, textos, tamanhos)))
                            .is_err()
                        {
                            documentos.remove(&id);
                        }
                    }
                    ComandoPdfium::Renderizar {
                        id,
                        pagina_1based,
                        escala,
                        texto_pagina,
                        termo_destaque,
                        resposta,
                    } => {
                        let resultado = match documentos.get(&id) {
                            Some(documento) => {
                                let total_paginas = documento.pages().len() as usize;
                                renderizar_no_worker(
                                    documento,
                                    total_paginas,
                                    pagina_1based,
                                    escala,
                                    texto_pagina,
                                    termo_destaque.as_deref(),
                                )
                            }
                            None => Err("documento PDFium não está aberto".to_string()),
                        };
                        let _ = resposta.send(resultado);
                    }
                    ComandoPdfium::Fechar { id } => {
                        documentos.remove(&id);
                    }
                }
            }
        })
        .map_err(|erro| format!("não foi possível iniciar thread do PDFium: {erro}"))?;
    Ok(Mutex::new(tx_comando))
}

fn sender_worker_pdfium() -> Result<Sender<ComandoPdfium>, String> {
    match WORKER_PDFIUM.get_or_init(iniciar_worker_pdfium) {
        Ok(sender) => sender
            .lock()
            .map(|sender| sender.clone())
            .map_err(|_| "motor PDFium indisponível".to_string()),
        Err(erro) => Err(erro.clone()),
    }
}

pub struct PdfiumMotor {
    id: u64,
    total_paginas: usize,
    textos: Vec<String>,
    tamanhos: Vec<(f32, f32)>,
    comando: Mutex<Sender<ComandoPdfium>>,
}

impl PdfiumMotor {
    pub(crate) fn abrir(caminho_pdf: &Path, candidatos: &[PathBuf]) -> Result<Self, String> {
        let sender = sender_worker_pdfium()?;
        let (tx_resposta, rx_resposta) = mpsc::channel();
        sender
            .send(ComandoPdfium::Abrir {
                caminho: caminho_pdf.to_path_buf(),
                candidatos: candidatos.to_vec(),
                resposta: tx_resposta,
            })
            .map_err(|_| "worker do PDFium encerrou inesperadamente".to_string())?;
        let (id, total_paginas, textos, tamanhos) = rx_resposta
            .recv()
            .map_err(|_| "worker do PDFium encerrou inesperadamente".to_string())??;

        Ok(Self {
            id,
            total_paginas,
            textos,
            tamanhos,
            comando: Mutex::new(sender),
        })
    }
}

impl Drop for PdfiumMotor {
    fn drop(&mut self) {
        if let Ok(sender) = self.comando.lock() {
            let _ = sender.send(ComandoPdfium::Fechar { id: self.id });
        }
    }
}

fn caminho_biblioteca(candidato: &Path) -> PathBuf {
    if candidato.is_dir() {
        candidato.join(NOME_BIBLIOTECA_PDFIUM)
    } else {
        candidato.to_path_buf()
    }
}

fn carregar_pdfium(candidatos: &[PathBuf]) -> Result<(PathBuf, &'static Pdfium), String> {
    let mut erros = Vec::new();
    for candidato in candidatos {
        let caminho = caminho_biblioteca(candidato);
        if !caminho.exists() {
            continue;
        }
        match Pdfium::bind_to_library(&caminho) {
            Ok(bindings) => {
                let pdfium: &'static Pdfium = Box::leak(Box::new(Pdfium::new(bindings)));
                return Ok((caminho, pdfium));
            }
            Err(erro) => erros.push(format!("{}: {erro}", caminho.display())),
        }
    }
    if erros.is_empty() {
        Err("biblioteca PDFium não encontrada nos candidatos".to_string())
    } else {
        Err(format!("falha ao carregar PDFium: {}", erros.join("; ")))
    }
}

fn renderizar_no_worker(
    documento: &PdfDocument<'_>,
    total_paginas: usize,
    pagina_1based: usize,
    escala: f32,
    texto_pagina: String,
    termo_destaque: Option<&str>,
) -> Result<PaginaRenderizada, String> {
    let pagina = clamp_pagina(pagina_1based, total_paginas);
    let escala = clamp_escala(escala);
    let indice = (pagina.saturating_sub(1)) as u16;
    let pagina_pdf = documento
        .pages()
        .get(indice)
        .map_err(|erro| format!("página {pagina} indisponível: {erro}"))?;
    let largura_pt = pagina_pdf.width().value.max(1.0);
    let altura_pt = pagina_pdf.height().value.max(1.0);
    let maior_px = (largura_pt.max(altura_pt) * escala).max(1.0);
    let fator_limite = (crate::ui::leitura::LIMITE_LADO_IMAGEM / maior_px).min(1.0);
    let config = PdfRenderConfig::new().scale_page_by_factor(escala * fator_limite);
    let bitmap = pagina_pdf
        .render_with_config(&config)
        .map_err(|erro| format!("falha ao renderizar página {pagina}: {erro}"))?;
    let largura = bitmap.width() as usize;
    let altura = bitmap.height() as usize;
    let rgba = bitmap.as_rgba_bytes();
    if rgba.len() != largura * altura * 4 {
        return Err(format!(
            "bitmap RGBA com tamanho inesperado: {} bytes para {largura}x{altura}",
            rgba.len()
        ));
    }
    let destaques = destaques_pdfium(&pagina_pdf, termo_destaque);
    Ok(PaginaRenderizada {
        largura,
        altura,
        rgba,
        texto_pagina: Some(texto_pagina),
        modo_fallback: false,
        destaques,
    })
}

fn destaques_pdfium(
    pagina_pdf: &PdfPage<'_>,
    termo_destaque: Option<&str>,
) -> Vec<RetanguloNormalizado> {
    let termo = match termo_destaque.map(str::trim) {
        Some(termo) if !termo.is_empty() => termo,
        _ => return Vec::new(),
    };
    let largura_pagina = pagina_pdf.width().value;
    let altura_pagina = pagina_pdf.height().value;
    if largura_pagina <= 0.0 || altura_pagina <= 0.0 {
        return Vec::new();
    }
    let texto = match pagina_pdf.text() {
        Ok(texto) => texto,
        Err(_) => return Vec::new(),
    };
    let busca = match texto.search(termo, &PdfSearchOptions::default()) {
        Ok(busca) => busca,
        Err(_) => return Vec::new(),
    };
    let mut destaques = Vec::new();
    for resultado in busca.iter(PdfSearchDirection::SearchForward) {
        for segmento in resultado.iter() {
            let rect = segmento.bounds();
            let esquerda = (rect.left().value / largura_pagina).clamp(0.0, 1.0);
            let direita = (rect.right().value / largura_pagina).clamp(0.0, 1.0);
            let base = (rect.bottom().value / altura_pagina).clamp(0.0, 1.0);
            let topo = (rect.top().value / altura_pagina).clamp(0.0, 1.0);
            let x = esquerda.min(direita);
            let w = (direita - esquerda).abs().min(1.0 - x);
            let y = (1.0 - topo.max(base)).clamp(0.0, 1.0);
            let h = (topo - base).abs().min(1.0 - y);
            if w > 0.0 && h > 0.0 {
                destaques.push(RetanguloNormalizado { x, y, w, h });
            }
        }
    }
    destaques
}

impl MotorPdf for PdfiumMotor {
    fn total_paginas(&self) -> usize {
        self.total_paginas
    }

    fn modo_fallback(&self) -> bool {
        false
    }

    fn tamanho_pagina_pontos(&self, pagina_1based: usize) -> (f32, f32) {
        let pagina = clamp_pagina(pagina_1based, self.total_paginas);
        self.tamanhos
            .get(pagina.saturating_sub(1))
            .copied()
            .unwrap_or(crate::pdf::PONTOS_PAGINA_PADRAO)
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        let pagina = clamp_pagina(pagina_1based, self.total_paginas);
        let escala = clamp_escala(escala);
        let texto_pagina = self
            .textos
            .get(pagina.saturating_sub(1))
            .cloned()
            .unwrap_or_default();
        let (tx_resposta, rx_resposta) = mpsc::channel();
        let sender = self
            .comando
            .lock()
            .map_err(|_| "motor PDFium indisponível".to_string())?;
        sender
            .send(ComandoPdfium::Renderizar {
                id: self.id,
                pagina_1based: pagina,
                escala,
                texto_pagina,
                termo_destaque: termo_destaque.map(str::to_string),
                resposta: tx_resposta,
            })
            .map_err(|_| "worker do PDFium encerrou inesperadamente".to_string())?;
        drop(sender);
        rx_resposta
            .recv()
            .map_err(|_| "worker do PDFium não respondeu".to_string())?
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        buscar_em_paginas(&self.textos, consulta)
    }
}
