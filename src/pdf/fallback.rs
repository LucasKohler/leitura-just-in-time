use std::path::Path;

use crate::pdf::{
    buscar_em_paginas, clamp_escala, clamp_pagina, gerar_buffer_branco, retangulos_destaque,
    MotorPdf, OcorrenciaBusca, PaginaRenderizada,
};

pub struct FallbackTextoMotor {
    total_paginas: usize,
    textos: Vec<String>,
}

impl FallbackTextoMotor {
    pub fn abrir(
        caminho_pdf: &Path,
        caminho_txt_opcional: Option<&Path>,
    ) -> Result<Self, String> {
        let mut texto_pdf = Vec::new();
        let mut erro_pdf = None;

        match lopdf::Document::load(caminho_pdf) {
            Ok(documento) => {
                let numeros_paginas: Vec<u32> = documento.get_pages().keys().copied().collect();
                for numero in numeros_paginas {
                    let texto = documento.extract_text(&[numero]).unwrap_or_default();
                    texto_pdf.push(texto);
                }
            }
            Err(erro) => erro_pdf = Some(erro.to_string()),
        }

        let texto_arquivo = caminho_txt_opcional
            .filter(|caminho| caminho.exists())
            .and_then(|caminho| std::fs::read_to_string(caminho).ok());

        if let Some(conteudo) = texto_arquivo {
            let mut paginas: Vec<String> = conteudo
                .split('\x0c')
                .map(|pagina| pagina.trim().to_string())
                .collect();
            if paginas.len() > 1 && paginas.last().map(|p| p.is_empty()).unwrap_or(false) {
                paginas.pop();
            }
            if !texto_pdf.is_empty() && paginas.len() > texto_pdf.len() {
                paginas.truncate(texto_pdf.len());
            }
            if paginas.len() < texto_pdf.len() {
                let total = texto_pdf.len();
                paginas.resize(total, String::new());
            }
            for (indice, pagina_pdf) in texto_pdf.iter().enumerate() {
                if let Some(pagina) = paginas.get_mut(indice) {
                    if pagina.is_empty() && !pagina_pdf.trim().is_empty() {
                        *pagina = pagina_pdf.clone();
                    }
                }
            }
            if paginas.is_empty() {
                paginas.push(String::new());
            }
            let total_paginas = paginas.len();
            return Ok(Self {
                total_paginas,
                textos: paginas,
            });
        }

        if texto_pdf.is_empty() {
            let detalhe = erro_pdf.unwrap_or_else(|| "documento sem páginas".to_string());
            return Err(format!(
                "não foi possível abrir o PDF {}: {detalhe}",
                caminho_pdf.display()
            ));
        }

        let total_paginas = texto_pdf.len();
        Ok(Self {
            total_paginas,
            textos: texto_pdf,
        })
    }
}

impl MotorPdf for FallbackTextoMotor {
    fn total_paginas(&self) -> usize {
        self.total_paginas
    }

    fn modo_fallback(&self) -> bool {
        true
    }

    fn tamanho_pagina_pontos(&self, _pagina_1based: usize) -> (f32, f32) {
        crate::pdf::PONTOS_PAGINA_PADRAO
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        let pagina = clamp_pagina(pagina_1based, self.total_paginas);
        let escala = clamp_escala(escala);
        let (largura, altura, rgba) = gerar_buffer_branco(escala);
        let texto = self
            .textos
            .get(pagina.saturating_sub(1))
            .cloned()
            .unwrap_or_default();
        let destaques = retangulos_destaque(&texto, termo_destaque);
        Ok(PaginaRenderizada {
            largura,
            altura,
            rgba,
            texto_pagina: Some(texto),
            modo_fallback: true,
            destaques,
        })
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        buscar_em_paginas(&self.textos, consulta)
    }
}
