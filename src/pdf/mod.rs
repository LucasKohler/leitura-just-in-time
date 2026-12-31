pub mod epub;
pub mod fallback;
pub mod pdfium;

use std::path::{Path, PathBuf};

use pdfium::PdfiumMotor;

const LARGURA_BASE_PAGINA: usize = 595;
const ALTURA_BASE_PAGINA: usize = 842;
pub const ESCALA_MINIMA: f32 = 0.5;
pub const ESCALA_MAXIMA: f32 = 6.0;
pub const PONTOS_PAGINA_PADRAO: (f32, f32) = (595.0, 842.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetanguloNormalizado {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaginaRenderizada {
    pub largura: usize,
    pub altura: usize,
    pub rgba: Vec<u8>,
    pub texto_pagina: Option<String>,
    pub modo_fallback: bool,
    pub destaques: Vec<RetanguloNormalizado>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcorrenciaBusca {
    pub pagina_1based: usize,
    pub trecho: String,
}

pub trait MotorPdf: Send + Sync {
    fn total_paginas(&self) -> usize;
    fn modo_fallback(&self) -> bool;

    /// Dimensões da página em pontos (1/72 polegada), sem renderizar.
    fn tamanho_pagina_pontos(&self, _pagina_1based: usize) -> (f32, f32) {
        PONTOS_PAGINA_PADRAO
    }
    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String>;
    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca>;
}

pub fn clamp_pagina(pagina: usize, total: usize) -> usize {
    if total == 0 {
        return 1;
    }
    pagina.clamp(1, total)
}

pub fn clamp_escala(escala: f32) -> f32 {
    if escala.is_nan() {
        return 1.0;
    }
    if escala == f32::INFINITY {
        return ESCALA_MAXIMA;
    }
    if escala == f32::NEG_INFINITY {
        return ESCALA_MINIMA;
    }
    escala.clamp(ESCALA_MINIMA, ESCALA_MAXIMA)
}

pub fn abrir_pdf(
    caminho_pdf: &Path,
    caminho_txt_opcional: Option<&Path>,
) -> Result<Box<dyn MotorPdf>, String> {
    let env_path = std::env::var("PDFIUM_LIB_PATH").ok();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|caminho| caminho.parent().map(Path::to_path_buf));
    let raiz_repo = Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let candidatos = pdfium::candidatos_biblioteca_pdfium(
        env_path.as_deref(),
        exe_dir.as_deref(),
        raiz_repo.as_deref(),
    );

    abrir_pdf_com_candidatos(caminho_pdf, caminho_txt_opcional, &candidatos)
}

pub fn abrir_pdf_com_candidatos(
    caminho_pdf: &Path,
    caminho_txt_opcional: Option<&Path>,
    candidatos: &[PathBuf],
) -> Result<Box<dyn MotorPdf>, String> {
    if let Ok(motor) = PdfiumMotor::abrir(caminho_pdf, candidatos) {
        return Ok(Box::new(motor));
    }

    fallback::FallbackTextoMotor::abrir(caminho_pdf, caminho_txt_opcional)
        .map(|motor| Box::new(motor) as Box<dyn MotorPdf>)
}

pub(crate) fn gerar_buffer_branco(escala: f32) -> (usize, usize, Vec<u8>) {
    let escala = clamp_escala(escala);
    let fator_limite = (crate::ui::leitura::LIMITE_LADO_IMAGEM
        / (ALTURA_BASE_PAGINA as f32 * escala).max(1.0))
    .min(1.0);
    let escala = escala * fator_limite;
    let largura = ((LARGURA_BASE_PAGINA as f32 * escala).round() as usize).max(1);
    let altura = ((ALTURA_BASE_PAGINA as f32 * escala).round() as usize).max(1);
    let rgba = vec![255u8; largura * altura * 4];
    (largura, altura, rgba)
}

pub(crate) fn remover_acento(caractere: char) -> char {
    match caractere {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        'ý' | 'ÿ' => 'y',
        outro => outro,
    }
}

pub(crate) fn ocorrencias_trechos(texto: &str, consulta: &str) -> Vec<String> {
    let consulta = consulta.trim();
    if consulta.is_empty() || texto.is_empty() {
        return Vec::new();
    }
    let mut consulta_lower = String::with_capacity(consulta.len());
    for caractere in consulta.chars() {
        consulta_lower.extend(caractere.to_lowercase().map(remover_acento));
    }
    if consulta_lower.is_empty() {
        return Vec::new();
    }

    let mut texto_lower = String::with_capacity(texto.len());
    let mut mapa: Vec<(usize, usize)> = Vec::with_capacity(texto.len() + 1);
    for (indice_original, caractere) in texto.char_indices() {
        mapa.push((texto_lower.len(), indice_original));
        for minusculo in caractere.to_lowercase() {
            texto_lower.push(remover_acento(minusculo));
        }
    }
    mapa.push((texto_lower.len(), texto.len()));

    let inicio_original = |pos_lower: usize| -> usize {
        let indice = mapa.partition_point(|(pos, _)| *pos <= pos_lower);
        if indice == 0 {
            0
        } else {
            mapa[indice - 1].1
        }
    };
    let fim_original = |pos_lower: usize| -> usize {
        let indice = mapa.partition_point(|(pos, _)| *pos < pos_lower);
        mapa.get(indice)
            .map(|(_, original)| *original)
            .unwrap_or(texto.len())
    };

    let mut trechos = Vec::new();
    let mut cursor = 0usize;
    while cursor <= texto_lower.len() {
        let Some(relativo) = texto_lower[cursor..].find(&consulta_lower) else {
            break;
        };
        let inicio_lower = cursor + relativo;
        let fim_lower = inicio_lower + consulta_lower.len();
        let inicio = inicio_original(inicio_lower).min(texto.len());
        let fim = fim_original(fim_lower).min(texto.len()).max(inicio);

        let antes: String = texto[..inicio]
            .chars()
            .rev()
            .take(40)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let depois: String = texto[fim..].chars().take(40).collect();
        let bruto = format!("{antes}{}{depois}", &texto[inicio..fim]);
        let trecho = bruto.split_whitespace().collect::<Vec<_>>().join(" ");
        if !trecho.is_empty() {
            trechos.push(trecho);
        }

        cursor = fim_lower.max(inicio_lower + 1);
    }
    trechos
}

pub(crate) fn buscar_em_paginas(textos: &[String], consulta: &str) -> Vec<OcorrenciaBusca> {
    let mut resultado = Vec::new();
    for (indice, texto) in textos.iter().enumerate() {
        for trecho in ocorrencias_trechos(texto, consulta) {
            resultado.push(OcorrenciaBusca {
                pagina_1based: indice + 1,
                trecho,
            });
        }
    }
    resultado
}

pub(crate) fn retangulos_destaque(
    texto: &str,
    termo_destaque: Option<&str>,
) -> Vec<RetanguloNormalizado> {
    let termo = match termo_destaque.map(str::trim) {
        Some(termo) if !termo.is_empty() => termo,
        _ => return Vec::new(),
    };
    let termo_lower = termo.to_lowercase();
    if termo_lower.is_empty() {
        return Vec::new();
    }
    if !texto.to_lowercase().contains(&termo_lower) {
        return Vec::new();
    }

    let linhas: Vec<&str> = texto
        .lines()
        .filter(|linha| !linha.trim().is_empty())
        .collect();
    let mut retangulos = Vec::new();
    if linhas.is_empty() {
        retangulos.push(RetanguloNormalizado {
            x: 0.06,
            y: 0.06,
            w: 0.88,
            h: 0.03,
        });
        return retangulos;
    }

    let total_linhas = linhas.len() as f32;
    let altura = 0.024_f32;
    for (indice_linha, linha) in linhas.iter().enumerate() {
        let linha_lower = linha.to_lowercase();
        let total_chars = linha_lower.chars().count().max(1) as f32;
        let mut cursor = 0usize;
        while cursor <= linha_lower.len() {
            let Some(relativo) = linha_lower[cursor..].find(&termo_lower) else {
                break;
            };
            let pos = cursor + relativo;
            let coluna_chars = linha_lower[..pos].chars().count() as f32;
            let largura_termo = termo_lower.chars().count() as f32;
            let x = (0.06 + (coluna_chars / total_chars) * 0.88).clamp(0.0, 0.94);
            let w = ((largura_termo / total_chars) * 0.88).clamp(0.025, 0.88);
            let w = w.min((0.98 - x).max(0.01));
            let y = (0.06 + (indice_linha as f32 / total_linhas) * 0.88)
                .clamp(0.0, (1.0 - altura).max(0.0));
            retangulos.push(RetanguloNormalizado { x, y, w, h: altura });
            let proximo = pos + termo_lower.len();
            cursor = proximo.max(pos + 1);
        }
    }

    if retangulos.is_empty() {
        retangulos.push(RetanguloNormalizado {
            x: 0.06,
            y: 0.06,
            w: 0.88,
            h: 0.03,
        });
    }
    retangulos
}
