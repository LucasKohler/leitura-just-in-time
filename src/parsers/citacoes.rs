use std::sync::OnceLock;

use regex::Regex;

use crate::modelos::CitacaoPagina;

fn re_impressa() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:páginas|págs?\.?|p\.)\s*(\d+)(?:\s*[-–—−]\s*(\d+))?")
            .expect("regex de citação impressa válida")
    })
}

fn re_pdf() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\bPDF\s+(\d+)(?:\s*[-–—−]\s*(\d+))?")
            .expect("regex de citação PDF válida")
    })
}

fn converter_para_pdf(pagina_impressa: u32, offset: Option<i32>) -> Option<u32> {
    let deslocamento = offset?;
    let convertida = pagina_impressa as i64 + deslocamento as i64;
    if convertida > 0 && convertida <= u32::MAX as i64 {
        Some(convertida as u32)
    } else {
        None
    }
}

fn validar_pagina_pdf(pagina: u32) -> Option<u32> {
    if pagina >= 1 {
        Some(pagina)
    } else {
        None
    }
}

fn citacao_intervalo(
    texto_original: String,
    inicio: u32,
    fim: Option<u32>,
    offset: Option<i32>,
) -> CitacaoPagina {
    let fim_impresso = fim.unwrap_or(inicio);
    let pdf_inicio = converter_para_pdf(inicio, offset);
    let pdf_fim = fim
        .map(|valor| converter_para_pdf(valor, offset))
        .unwrap_or(pdf_inicio);
    CitacaoPagina {
        texto_original,
        pagina_impressa_inicio: Some(inicio),
        pagina_impressa_fim: Some(fim_impresso),
        pagina_pdf_inicio: pdf_inicio,
        pagina_pdf_fim: pdf_fim,
        explicita_pdf: false,
    }
}

pub fn extrair_citacoes(texto: &str, offset: Option<i32>) -> Vec<CitacaoPagina> {
    struct Achada {
        posicao: usize,
        citacao: CitacaoPagina,
    }

    let mut achadas: Vec<Achada> = Vec::new();

    for capturas in re_impressa().captures_iter(texto) {
        let Some(marca) = capturas.get(0) else {
            continue;
        };
        let Ok(inicio) = capturas[1].parse::<u32>() else {
            continue;
        };
        let fim = capturas
            .get(2)
            .and_then(|m| m.as_str().parse::<u32>().ok());
        let citacao = citacao_intervalo(
            marca.as_str().to_string(),
            inicio,
            fim,
            offset,
        );
        achadas.push(Achada {
            posicao: marca.start(),
            citacao,
        });
    }

    for capturas in re_pdf().captures_iter(texto) {
        let Some(marca) = capturas.get(0) else {
            continue;
        };
        let Ok(inicio) = capturas[1].parse::<u32>() else {
            continue;
        };
        let fim = capturas
            .get(2)
            .and_then(|m| m.as_str().parse::<u32>().ok())
            .unwrap_or(inicio);
        achadas.push(Achada {
            posicao: marca.start(),
            citacao: CitacaoPagina {
                texto_original: marca.as_str().to_string(),
                pagina_impressa_inicio: None,
                pagina_impressa_fim: None,
                pagina_pdf_inicio: validar_pagina_pdf(inicio),
                pagina_pdf_fim: validar_pagina_pdf(fim),
                explicita_pdf: true,
            },
        });
    }

    achadas.sort_by_key(|achada| achada.posicao);
    achadas.into_iter().map(|achada| achada.citacao).collect()
}

pub fn eh_coluna_paginas(cabecalho: &str) -> bool {
    let limpo = cabecalho
        .trim()
        .trim_matches('*')
        .trim_matches('_')
        .trim_matches('`')
        .trim()
        .to_lowercase();
    limpo.starts_with("páginas") || limpo.starts_with("paginas")
}

fn limpar_celula(celula: &str) -> String {
    celula
        .replace("**", "")
        .replace(['*', '_', '`'], "")
        .trim()
        .to_string()
}

pub fn extrair_citacoes_tabela(celula: &str, offset: Option<i32>) -> Vec<CitacaoPagina> {
    let limpa = limpar_celula(celula);
    if limpa.is_empty() {
        return Vec::new();
    }

    let mut resultado = Vec::new();

    for pedaco in limpa.split([',', ';']) {
        let token = pedaco.trim();
        if token.is_empty() {
            continue;
        }

        if token.to_lowercase().contains("pdf")
            || re_impressa().is_match(token)
        {
            let citacoes = extrair_citacoes(token, offset);
            if !citacoes.is_empty() {
                resultado.extend(citacoes);
                continue;
            }
        }

        if let Some(capturas) = re_intervalo_simples().captures(token) {
            let Ok(inicio) = capturas[1].parse::<u32>() else {
                continue;
            };
            let fim = capturas
                .get(2)
                .and_then(|m| m.as_str().parse::<u32>().ok());
            let aberto = capturas.get(3).is_some() && fim.is_none();
            let texto_original = token.to_string();
            if aberto {
                let pdf_inicio = converter_para_pdf(inicio, offset);
                resultado.push(CitacaoPagina {
                    texto_original,
                    pagina_impressa_inicio: Some(inicio),
                    pagina_impressa_fim: None,
                    pagina_pdf_inicio: pdf_inicio,
                    pagina_pdf_fim: None,
                    explicita_pdf: false,
                });
            } else {
                resultado.push(citacao_intervalo(
                    texto_original,
                    inicio,
                    fim,
                    offset,
                ));
            }
        }
    }

    resultado
}

fn re_intervalo_simples() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(\d+)(?:\s*[-–—−]\s*(\d+))?(\+)?$")
            .expect("regex de intervalo de páginas válida")
    })
}
