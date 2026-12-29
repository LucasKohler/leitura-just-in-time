use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;

use crate::modelos::{BlocoRelatorio, FormatoLivro, MapaLivro, RelatorioCapitulo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaginasDisponiveis {
    paginas: Vec<u32>,
    ilimitada: bool,
    faixa: Option<(u32, u32)>,
    offset_pdf: Option<i32>,
    total_paginas: u32,
}

impl PaginasDisponiveis {
    pub fn sem_limite(total_paginas: usize) -> Self {
        Self {
            paginas: Vec::new(),
            ilimitada: true,
            faixa: None,
            offset_pdf: None,
            total_paginas: total_paginas.min(u32::MAX as usize) as u32,
        }
    }

    pub fn de_relatorio(relatorio: &RelatorioCapitulo, total_paginas: usize) -> Self {
        Self::calcular(
            Some(relatorio),
            None,
            relatorio.numero.unwrap_or(1),
            total_paginas,
            FormatoLivro::Pdf,
        )
    }

    pub fn calcular(
        relatorio: Option<&RelatorioCapitulo>,
        mapa: Option<&MapaLivro>,
        numero_capitulo: u32,
        total_paginas: usize,
        formato: FormatoLivro,
    ) -> Self {
        let total = total_paginas.min(u32::MAX as usize) as u32;
        let offset = relatorio
            .and_then(|r| derivar_offset_do_cabecalho_valido(r, total_paginas))
            .or_else(|| mapa.and_then(|m| m.offset_pdf))
            .or_else(|| relatorio.and_then(|r| r.offset_pdf));
        if matches!(formato, FormatoLivro::Epub) || total == 0 {
            let mut disponiveis = Self::sem_limite(total_paginas);
            disponiveis.offset_pdf = offset;
            return disponiveis;
        }

        let faixa_cabecalho = relatorio
            .and_then(|r| faixa_do_cabecalho(r, offset))
            .and_then(|(inicio, fim)| validar_faixa_cabecalho(inicio, fim, total));
        let faixa_mapa = mapa
            .and_then(|m| faixa_do_mapa(m, numero_capitulo, offset))
            .and_then(|(inicio, fim)| validar_faixa(inicio, fim, total));
        let faixa = faixa_cabecalho.or(faixa_mapa);

        let mut citadas = BTreeSet::new();
        if let Some(relatorio) = relatorio {
            for bloco in &relatorio.blocos {
                for citacao in citacoes_do_bloco(bloco) {
                    adicionar_citacao(&mut citadas, citacao, offset, total);
                }
            }
            for pergunta in &relatorio.perguntas {
                if let Some(citacao) = pergunta.citacao.as_ref() {
                    adicionar_citacao(&mut citadas, citacao, offset, total);
                }
            }
        }

        let Some(faixa) = faixa else {
            if citadas.is_empty() {
                let mut disponiveis = Self::sem_limite(total_paginas);
                disponiveis.offset_pdf = offset;
                disponiveis.faixa = None;
                return disponiveis;
            }
            return Self {
                paginas: citadas.into_iter().collect(),
                ilimitada: false,
                faixa: None,
                offset_pdf: offset,
                total_paginas: total,
            };
        };

        let mut paginas = BTreeSet::new();
        for pagina in faixa.0..=faixa.1 {
            if pagina >= 1 && pagina <= total {
                paginas.insert(pagina);
            }
        }
        paginas.extend(citadas);

        Self {
            paginas: paginas.into_iter().collect(),
            ilimitada: false,
            faixa: Some(faixa),
            offset_pdf: offset,
            total_paginas: total,
        }
    }

    pub fn ilimitada(&self) -> bool {
        self.ilimitada
    }

    pub fn faixa(&self) -> Option<(u32, u32)> {
        self.faixa
    }

    pub fn offset_pdf(&self) -> Option<i32> {
        self.offset_pdf
    }

    pub fn paginas(&self) -> &[u32] {
        &self.paginas
    }

    pub fn contem(&self, pagina: u32) -> bool {
        if pagina == 0 || pagina > self.total_paginas {
            return false;
        }
        if self.ilimitada {
            return true;
        }
        self.paginas.binary_search(&pagina).is_ok()
    }

    pub fn inicio_capitulo(&self) -> u32 {
        if let Some((inicio, _)) = self.faixa {
            if self.contem(inicio) {
                return inicio;
            }
        }
        self.paginas
            .first()
            .copied()
            .filter(|pagina| self.contem(*pagina))
            .unwrap_or(1)
    }

    pub fn normalizar(&self, pagina: u32, total_paginas: usize) -> u32 {
        let total = total_paginas.min(u32::MAX as usize) as u32;
        if total == 0 {
            return 1;
        }
        let pagina = pagina.clamp(1, total);
        if self.ilimitada || self.contem(pagina) {
            return pagina;
        }
        let inicio = self.inicio_capitulo();
        if self.contem(inicio) {
            inicio
        } else {
            1
        }
    }

    pub fn anterior(&self, pagina: u32) -> Option<u32> {
        if self.ilimitada {
            return (pagina > 1).then(|| pagina - 1);
        }
        self.paginas.iter().rev().copied().find(|p| *p < pagina)
    }

    pub fn proxima(&self, pagina: u32) -> Option<u32> {
        if self.ilimitada {
            return (pagina < self.total_paginas).then(|| pagina + 1);
        }
        self.paginas.iter().copied().find(|p| *p > pagina)
    }

    pub fn citacao_fora_da_faixa(&self, pagina: u32) -> bool {
        match self.faixa {
            Some((inicio, fim)) => pagina < inicio || pagina > fim,
            None => false,
        }
    }

    pub fn numero_impresso(&self, pagina: u32) -> u32 {
        match self.offset_pdf {
            Some(offset) => (pagina as i64 - offset as i64).max(1) as u32,
            None => pagina,
        }
    }

    pub fn rotulo_contador(&self, pagina: u32, total_paginas: usize) -> String {
        if !self.ilimitada {
            if let Some((inicio, fim)) = self.faixa {
                let impresso = self.numero_impresso(pagina);
                if pagina < inicio || pagina > fim {
                    return format!("p. {impresso}");
                }
                return format!("{} / {}", impresso, self.numero_impresso(fim));
            }
            if self.offset_pdf.is_some() {
                return format!("p. {}", self.numero_impresso(pagina));
            }
        }
        let total = total_paginas.max(1);
        format!("{pagina} / {total}")
    }

    pub fn rodape_sincronia(&self, pagina: u32) -> Option<String> {
        if self.ilimitada || self.faixa.is_none() {
            return None;
        }
        Some(format!("Página {}", self.numero_impresso(pagina)))
    }

    pub fn pagina_pdf_de_impressa(&self, impressa: u32) -> u32 {
        if self.ilimitada {
            return impressa;
        }
        match self.offset_pdf {
            Some(offset) => (impressa as i64 + offset as i64).max(1) as u32,
            None => impressa,
        }
    }
}

fn citacoes_do_bloco(bloco: &BlocoRelatorio) -> &[crate::modelos::CitacaoPagina] {
    match bloco {
        BlocoRelatorio::Heading { citacoes, .. } => citacoes,
        BlocoRelatorio::Paragrafo { citacoes, .. } => citacoes,
        BlocoRelatorio::Lista { citacoes, .. } => citacoes,
        BlocoRelatorio::Citacao { citacoes, .. } => citacoes,
        BlocoRelatorio::Tabela { citacoes, .. } => citacoes,
        BlocoRelatorio::Codigo { .. } => &[],
    }
}

fn adicionar_citacao(
    paginas: &mut BTreeSet<u32>,
    citacao: &crate::modelos::CitacaoPagina,
    offset: Option<i32>,
    total: u32,
) {
    let usar_impressa = !citacao.explicita_pdf && citacao.pagina_impressa_inicio.is_some();
    let (inicio, fim) = if usar_impressa {
        let Some(impressa) = citacao.pagina_impressa_inicio.filter(|pagina| *pagina > 0) else {
            return;
        };
        let fim_impresso = citacao.pagina_impressa_fim.unwrap_or(impressa);
        if let Some(offset) = offset {
            let Some(inicio) = converter_impressa(impressa, Some(offset)) else {
                return;
            };
            let Some(fim) = converter_impressa(fim_impresso, Some(offset)) else {
                return;
            };
            (inicio, fim)
        } else if let Some(inicio) = citacao.pagina_pdf_inicio.filter(|pagina| *pagina > 0) {
            (inicio, citacao.pagina_pdf_fim.unwrap_or(inicio))
        } else {
            return;
        }
    } else {
        let Some(inicio) = citacao.pagina_pdf_inicio.filter(|pagina| *pagina > 0) else {
            return;
        };
        (inicio, citacao.pagina_pdf_fim.unwrap_or(inicio))
    };
    if inicio == 0 || fim == 0 || inicio > fim {
        return;
    }
    if inicio > total {
        return;
    }
    let fim = fim.min(total);
    for pagina in inicio..=fim {
        if pagina >= 1 {
            paginas.insert(pagina);
        }
    }
}

fn validar_faixa(inicio: u32, fim: u32, total: u32) -> Option<(u32, u32)> {
    if inicio == 0 || fim == 0 || inicio > fim || inicio > total {
        return None;
    }
    let fim = fim.min(total);
    if fim < 1 {
        None
    } else {
        Some((inicio.max(1), fim))
    }
}

fn validar_faixa_cabecalho(inicio: u32, fim: u32, total: u32) -> Option<(u32, u32)> {
    if total == 0 || inicio == 0 || fim == 0 || inicio > fim || fim > total {
        return None;
    }
    Some((inicio, fim))
}

fn converter_impressa(pagina: u32, offset: Option<i32>) -> Option<u32> {
    let offset = offset?;
    let convertida = pagina as i64 + offset as i64;
    if convertida > 0 && convertida <= u32::MAX as i64 {
        Some(convertida as u32)
    } else {
        None
    }
}

fn texto_do_cabecalho(relatorio: &RelatorioCapitulo) -> Option<&str> {
    let mut blocos = relatorio.blocos.iter();
    match blocos.next()? {
        BlocoRelatorio::Heading { .. } => {}
        _ => return None,
    }
    match blocos.next()? {
        BlocoRelatorio::Citacao { texto, .. } => Some(texto.as_str()),
        _ => None,
    }
}

fn faixa_do_cabecalho(relatorio: &RelatorioCapitulo, offset: Option<i32>) -> Option<(u32, u32)> {
    let texto = texto_do_cabecalho(relatorio)?;
    parse_faixa_cabecalho_texto(texto, offset)
}

pub fn derivar_offset_do_cabecalho(relatorio: &RelatorioCapitulo) -> Option<i32> {
    let texto = texto_do_cabecalho(relatorio)?;
    derivar_offset_do_texto_cabecalho(texto)
}

pub fn derivar_offset_do_cabecalho_valido(
    relatorio: &RelatorioCapitulo,
    total_paginas: usize,
) -> Option<i32> {
    let texto = texto_do_cabecalho(relatorio)?;
    let offset = derivar_offset_do_texto_cabecalho(texto)?;
    let (inicio, fim) = parse_faixa_cabecalho_texto(texto, Some(offset))?;
    let total = total_paginas.min(u32::MAX as usize) as u32;
    validar_faixa_cabecalho(inicio, fim, total)?;
    Some(offset)
}

fn derivar_offset_do_texto_cabecalho(texto: &str) -> Option<i32> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(
            r"(?i)p(?:á|a)ginas\s+(\d+)(?:\s*[-–—−]\s*(\d+))?(?:\s*\(([^)]*?PDF\s+\d+(?:\s*[-–—−]\s*\d+)?)[^)]*\))?",
        )
        .expect("regex offset do cabeçalho")
    });
    let c = re.captures(texto)?;
    let contexto_pdf = c.get(3)?.as_str();
    let inicio_impresso = c[1].parse::<u32>().ok()?;
    let fim_impresso = c
        .get(2)
        .and_then(|m| m.as_str().parse::<u32>().ok())
        .unwrap_or(inicio_impresso);
    if inicio_impresso == 0 || fim_impresso < inicio_impresso {
        return None;
    }
    static RE_PDF: OnceLock<Regex> = OnceLock::new();
    let re_pdf = RE_PDF.get_or_init(|| {
        Regex::new(r"(?i)\bPDF\s+(\d+)(?:\s*[-–—−]\s*(\d+))?")
            .expect("regex PDF do cabeçalho")
    });
    let pdf = re_pdf.captures(contexto_pdf)?;
    let inicio_pdf = pdf[1].parse::<u32>().ok()?;
    let fim_pdf = pdf
        .get(2)
        .and_then(|m| m.as_str().parse::<u32>().ok())
        .unwrap_or(inicio_pdf);
    if inicio_pdf == 0 || fim_pdf < inicio_pdf {
        return None;
    }
    let extensao_impressa = fim_impresso - inicio_impresso;
    let extensao_pdf = fim_pdf - inicio_pdf;
    if extensao_impressa != extensao_pdf {
        return None;
    }
    let offset = inicio_pdf as i64 - inicio_impresso as i64;
    i32::try_from(offset).ok()
}

fn parse_faixa_cabecalho_texto(texto: &str, offset: Option<i32>) -> Option<(u32, u32)> {
    static RE_SO_PDF: OnceLock<Regex> = OnceLock::new();
    static RE_IMPRESSA_PDF: OnceLock<Regex> = OnceLock::new();
    static RE_PDF: OnceLock<Regex> = OnceLock::new();

    let re_so_pdf = RE_SO_PDF.get_or_init(|| {
        Regex::new(r"(?i)p(?:á|a)ginas\s+do\s+PDF\s+(\d+)(?:\s*[-–—−]\s*(\d+))?")
            .expect("regex faixa cabeçalho PDF")
    });
    if let Some(c) = re_so_pdf.captures(texto) {
        let inicio = c[1].parse::<u32>().ok()?;
        let fim = c
            .get(2)
            .and_then(|m| m.as_str().parse::<u32>().ok())
            .unwrap_or(inicio);
        return Some((inicio, fim));
    }

    let re_impressa_pdf = RE_IMPRESSA_PDF.get_or_init(|| {
        Regex::new(
            r"(?i)p(?:á|a)ginas\s+(\d+)(?:\s*[-–—−]\s*(\d+))?(?:\s*\(([^)]*?PDF\s+\d+(?:\s*[-–—−]\s*\d+)?)[^)]*\))?",
        )
        .expect("regex faixa cabeçalho impressa/PDF")
    });
    if let Some(c) = re_impressa_pdf.captures(texto) {
        let inicio_impresso = c[1].parse::<u32>().ok()?;
        let fim_impresso = c
            .get(2)
            .and_then(|m| m.as_str().parse::<u32>().ok())
            .unwrap_or(inicio_impresso);
        if let Some(pdf_texto) = c.get(3).map(|m| m.as_str()) {
            let re_pdf = RE_PDF.get_or_init(|| {
                Regex::new(r"(?i)\bPDF\s+(\d+)(?:\s*[-–—−]\s*(\d+))?")
                    .expect("regex PDF no cabeçalho")
            });
            if let Some(capt) = re_pdf.captures(pdf_texto) {
                let inicio = capt[1].parse::<u32>().ok()?;
                let fim = capt
                    .get(2)
                    .and_then(|m| m.as_str().parse::<u32>().ok())
                    .unwrap_or(inicio);
                if inicio <= fim && inicio > 0 {
                    return Some((inicio, fim));
                }
            }
        }
        if inicio_impresso <= fim_impresso && inicio_impresso > 0 {
            let inicio = converter_impressa(inicio_impresso, offset)?;
            let fim = converter_impressa(fim_impresso, offset)?;
            if inicio <= fim {
                return Some((inicio, fim));
            }
        }
        return None;
    }

    let re_pdf = RE_PDF.get_or_init(|| {
        Regex::new(r"(?i)\bPDF\s+(\d+)(?:\s*[-–—−]\s*(\d+))?")
            .expect("regex PDF no cabeçalho")
    });
    if let Some(c) = re_pdf.captures(texto) {
        let inicio = c[1].parse::<u32>().ok()?;
        let fim = c
            .get(2)
            .and_then(|m| m.as_str().parse::<u32>().ok())
            .unwrap_or(inicio);
        if inicio <= fim && inicio > 0 {
            return Some((inicio, fim));
        }
    }
    None
}

fn faixa_do_mapa(
    mapa: &MapaLivro,
    numero_capitulo: u32,
    offset: Option<i32>,
) -> Option<(u32, u32)> {
    let capitulo = mapa
        .capitulos
        .iter()
        .find(|capitulo| capitulo.numero == numero_capitulo)?;
    if let (Some(inicio), Some(fim)) = (
        capitulo.pagina_pdf_inicio.filter(|p| *p > 0),
        capitulo.pagina_pdf_fim.filter(|p| *p > 0),
    ) {
        if inicio <= fim {
            return Some((inicio, fim));
        }
    }
    if capitulo.paginas_inicio > 0 && capitulo.paginas_fim >= capitulo.paginas_inicio {
        let offset = offset.or(mapa.offset_pdf)?;
        let inicio = converter_impressa(capitulo.paginas_inicio, Some(offset))?;
        let fim = converter_impressa(capitulo.paginas_fim, Some(offset))?;
        if inicio <= fim {
            return Some((inicio, fim));
        }
    }
    if capitulo.paginas_inicio == 0 {
        let inicio = capitulo.pagina_pdf_inicio.filter(|p| *p > 0)?;
        let fim = capitulo.pagina_pdf_fim.unwrap_or(inicio);
        if inicio <= fim {
            return Some((inicio, fim));
        }
    }
    None
}
