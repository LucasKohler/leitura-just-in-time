use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;

use pdfium_render::prelude::{PdfDocument, PdfRenderConfig, Pdfium};

use crate::pdf::{
    buscar_em_paginas, clamp_escala, clamp_pagina, retangulos_destaque, MotorPdf,
    OcorrenciaBusca, PaginaRenderizada,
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
    Renderizar {
        pagina_1based: usize,
        escala: f32,
        texto_pagina: String,
        termo_destaque: Option<String>,
        resposta: Sender<Result<PaginaRenderizada, String>>,
    },
}

pub struct PdfiumMotor {
    total_paginas: usize,
    textos: Vec<String>,
    comando: Mutex<Sender<ComandoPdfium>>,
}

impl PdfiumMotor {
    pub(crate) fn abrir(caminho_pdf: &Path, candidatos: &[PathBuf]) -> Result<Self, String> {
        if candidatos.is_empty() {
            return Err("nenhum candidato de biblioteca PDFium configurado".to_string());
        }
        let caminho_worker = caminho_pdf.to_path_buf();
        let candidatos_worker = candidatos.to_vec();

        let (tx_comando, rx_comando) = mpsc::channel::<ComandoPdfium>();
        let (tx_inicio, rx_inicio) =
            mpsc::channel::<Result<(usize, Vec<String>), String>>();

        std::thread::spawn(move || {
            let pdfium = match carregar_pdfium(&candidatos_worker) {
                Ok(pdfium) => pdfium,
                Err(erro) => {
                    let _ = tx_inicio.send(Err(erro));
                    return;
                }
            };
            let documento = match pdfium.load_pdf_from_file(&caminho_worker, None) {
                Ok(documento) => documento,
                Err(erro) => {
                    let _ = tx_inicio.send(Err(format!(
                        "falha ao carregar PDF {}: {erro}",
                        caminho_worker.display()
                    )));
                    return;
                }
            };
            let total_paginas = documento.pages().len() as usize;
            let mut textos = Vec::with_capacity(total_paginas);
            for indice in 0..total_paginas {
                let texto = documento
                    .pages()
                    .get(indice as u16)
                    .ok()
                    .map(|pagina| {
                        pagina
                            .text()
                            .map(|texto| texto.all())
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();
                textos.push(texto);
            }
            if tx_inicio.send(Ok((total_paginas, textos))).is_err() {
                return;
            }
            for comando in rx_comando {
                match comando {
                    ComandoPdfium::Renderizar {
                        pagina_1based,
                        escala,
                        texto_pagina,
                        termo_destaque,
                        resposta,
                    } => {
                        let resultado = renderizar_no_worker(
                            &documento,
                            total_paginas,
                            pagina_1based,
                            escala,
                            texto_pagina,
                            termo_destaque.as_deref(),
                        );
                        let _ = resposta.send(resultado);
                    }
                }
            }
        });

        let (total_paginas, textos) = rx_inicio
            .recv()
            .map_err(|_| "worker do PDFium encerrou inesperadamente".to_string())??;

        Ok(Self {
            total_paginas,
            textos,
            comando: Mutex::new(tx_comando),
        })
    }
}

fn carregar_pdfium(candidatos: &[PathBuf]) -> Result<Pdfium, String> {
    let mut erros = Vec::new();
    for candidato in candidatos {
        let caminho = if candidato.is_dir() {
            candidato.join(NOME_BIBLIOTECA_PDFIUM)
        } else {
            candidato.clone()
        };
        if !caminho.exists() {
            continue;
        }
        match Pdfium::bind_to_library(&caminho) {
            Ok(bindings) => return Ok(Pdfium::new(bindings)),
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
    let config = PdfRenderConfig::new().scale_page_by_factor(escala);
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
    let destaques = retangulos_destaque(&texto_pagina, termo_destaque);
    Ok(PaginaRenderizada {
        largura,
        altura,
        rgba,
        texto_pagina: Some(texto_pagina),
        modo_fallback: false,
        destaques,
    })
}

impl MotorPdf for PdfiumMotor {
    fn total_paginas(&self) -> usize {
        self.total_paginas
    }

    fn modo_fallback(&self) -> bool {
        false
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
