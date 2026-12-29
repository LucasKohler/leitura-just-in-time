use std::sync::OnceLock;

use regex::Regex;

use crate::modelos::{
    CapituloMapa, ConceitoIndice, MapaLivro, Prioridade,
};
use crate::parsers::citacoes::{eh_coluna_paginas, extrair_citacoes_tabela};
use crate::parsers::sanitizar_markdown;

struct TabelaMd {
    inicio: usize,
    cabecalho: Vec<String>,
    linhas: Vec<Vec<String>>,
}

fn eh_delimitador(linha: &str) -> bool {
    let limpa = linha.trim();
    if !limpa.contains('-') {
        return false;
    }
    let conteudo = limpa.trim_matches('|').trim();
    if conteudo.is_empty() {
        return false;
    }
    conteudo.split('|').all(|celula| {
        let celula = celula.trim();
        !celula.is_empty()
            && celula
                .chars()
                .all(|c| c == '-' || c == ':' || c.is_whitespace())
    })
}

fn dividir_linha_tabela(linha: &str) -> Vec<String> {
    let mut conteudo = linha.trim();
    if let Some(resto) = conteudo.strip_prefix('|') {
        conteudo = resto;
    }
    if let Some(resto) = conteudo.strip_suffix('|') {
        conteudo = resto;
    }

    let mut celulas = Vec::new();
    let mut atual = String::new();
    let mut escapado = false;
    for caractere in conteudo.chars() {
        if escapado {
            atual.push(caractere);
            escapado = false;
            continue;
        }
        if caractere == '\\' {
            escapado = true;
            continue;
        }
        if caractere == '|' {
            celulas.push(atual.trim().to_string());
            atual.clear();
        } else {
            atual.push(caractere);
        }
    }
    celulas.push(atual.trim().to_string());
    celulas
}

fn extrair_tabelas(md: &str) -> Vec<TabelaMd> {
    let linhas: Vec<&str> = md.lines().collect();
    let mut tabelas = Vec::new();
    let mut i = 0usize;

    while i + 1 < linhas.len() {
        let linha = linhas[i].trim();
        if linha.contains('|') && eh_delimitador(linhas[i + 1]) {
            let inicio = i;
            let cabecalho = dividir_linha_tabela(linha);
            let mut linhas_dados = Vec::new();
            let mut j = i + 2;
            while j < linhas.len() {
                let atual = linhas[j].trim();
                if !atual.contains('|') {
                    break;
                }
                if eh_delimitador(atual) {
                    j += 1;
                    continue;
                }
                let celulas = dividir_linha_tabela(atual);
                if !celulas.is_empty() && celulas.iter().any(|c| !c.is_empty()) {
                    linhas_dados.push(celulas);
                }
                j += 1;
            }
            tabelas.push(TabelaMd {
                inicio,
                cabecalho,
                linhas: linhas_dados,
            });
            i = j;
            continue;
        }
        i += 1;
    }

    tabelas
}

fn limpar_inline(texto: &str) -> String {
    sanitizar_markdown(texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn separar_lista_numerada(texto: &str) -> String {
    static RE_ITEM: OnceLock<Regex> = OnceLock::new();
    let re = RE_ITEM
        .get_or_init(|| Regex::new(r"(^|\s)(\d{1,3}\.\s)").expect("regex lista numerada"));
    let mut saida = String::new();
    let mut cursor = 0usize;
    for capturas in re.captures_iter(texto) {
        let Some(marcador) = capturas.get(2) else {
            continue;
        };
        let prefixo = texto[cursor..marcador.start()].trim();
        if !prefixo.is_empty() {
            if !saida.is_empty() {
                saida.push('\n');
            }
            saida.push_str(prefixo);
        }
        cursor = marcador.start();
    }
    let resto = texto[cursor..].trim();
    if !resto.is_empty() {
        if !saida.is_empty() && !saida.ends_with('\n') {
            saida.push('\n');
        }
        saida.push_str(resto);
    }
    saida
}

fn chave_cabecalho(texto: &str) -> String {
    limpar_inline(texto)
        .trim_end_matches(':')
        .trim()
        .to_lowercase()
}

fn valor_celula(linha: &[String], indice: Option<usize>) -> String {
    indice
        .and_then(|i| linha.get(i))
        .map(|c| limpar_inline(c))
        .unwrap_or_default()
}

pub fn parse_offset_pdf(md: &str) -> Option<i32> {
    static RE_PLUS: OnceLock<Regex> = OnceLock::new();
    static RE_MINUS: OnceLock<Regex> = OnceLock::new();
    static RE_ZERO: OnceLock<Regex> = OnceLock::new();

    let re_plus = RE_PLUS.get_or_init(|| {
        Regex::new(r"impressa\s*\+\s*(\d+)").expect("regex offset positivo")
    });
    let re_minus = RE_MINUS.get_or_init(|| {
        Regex::new(r"impressa\s*[-−–—]\s*(\d+)").expect("regex offset negativo")
    });
    let re_zero = RE_ZERO.get_or_init(|| {
        Regex::new(r"(?i)deslocamento\s+zero").expect("regex deslocamento zero")
    });

    if let Some(capturas) = re_plus.captures(md) {
        if let Ok(valor) = capturas[1].parse::<i32>() {
            return Some(valor);
        }
    }
    if let Some(capturas) = re_minus.captures(md) {
        if let Ok(valor) = capturas[1].parse::<i32>() {
            return Some(-valor);
        }
    }
    if re_zero.is_match(md) {
        return Some(0);
    }
    None
}

fn extrair_secao(md: &str, predicado: impl Fn(&str) -> bool) -> Option<String> {
    let linhas: Vec<&str> = md.lines().collect();
    let mut iniciou = false;
    let mut acumulado: Vec<&str> = Vec::new();

    for linha in linhas {
        let limpa = linha.trim();
        if !iniciou {
            if let Some(titulo) = limpa.strip_prefix("## ") {
                if predicado(titulo) {
                    iniciou = true;
                }
            }
            continue;
        }
        if limpa.starts_with("## ") || limpa.starts_with("# ") {
            break;
        }
        acumulado.push(linha);
    }

    if !iniciou {
        return None;
    }

    while acumulado
        .last()
        .map(|linha| linha.trim().is_empty())
        .unwrap_or(false)
    {
        acumulado.pop();
    }
    if acumulado
        .last()
        .map(|linha| linha.trim() == "---")
        .unwrap_or(false)
    {
        acumulado.pop();
    }
    while acumulado
        .last()
        .map(|linha| linha.trim().is_empty())
        .unwrap_or(false)
    {
        acumulado.pop();
    }

    Some(acumulado.join("\n").trim().to_string())
}

fn h3_antes(linhas: &[&str], indice: usize) -> Option<String> {
    for linha in linhas[..indice].iter().rev() {
        let limpa = linha.trim();
        if let Some(titulo) = limpa.strip_prefix("### ") {
            return Some(limpar_inline(titulo));
        }
        if limpa.starts_with("## ") || limpa.starts_with("# ") {
            return None;
        }
    }
    None
}

fn parse_prioridade(celula: &str) -> Option<Prioridade> {
    if celula.contains('🔴') {
        Some(Prioridade::LerNoOriginal)
    } else if celula.contains('🟡') {
        Some(Prioridade::SoRelatorio)
    } else if celula.contains('⚪') {
        Some(Prioridade::Referencia)
    } else {
        let minusculo = celula.to_lowercase();
        if minusculo.contains("essencial") || minusculo.contains("ler no original") {
            Some(Prioridade::LerNoOriginal)
        } else if minusculo.contains("só relatório")
            || minusculo.contains("so relatorio")
        {
            Some(Prioridade::SoRelatorio)
        } else if minusculo.contains("referência")
            || minusculo.contains("referencia")
            || minusculo.contains("branco")
        {
            Some(Prioridade::Referencia)
        } else if minusculo.contains("vermelho") {
            Some(Prioridade::LerNoOriginal)
        } else if minusculo.contains("amarelo") {
            Some(Prioridade::SoRelatorio)
        } else {
            None
        }
    }
}

fn cabecalho_e_capitulos(cabecalho: &[String]) -> bool {
    let chaves: Vec<String> = cabecalho.iter().map(|c| chave_cabecalho(c)).collect();
    let tem_cap = chaves.iter().any(|c| {
        c == "cap"
            || c == "cap."
            || c.starts_with("cap.")
            || c == "capítulo"
            || c == "capitulo"
    });
    let tem_titulo = chaves
        .iter()
        .any(|c| c == "título" || c == "titulo");
    tem_cap && tem_titulo
}

fn parse_capitulos(
    tabela: &TabelaMd,
    tabelas_linhas: &[&str],
    offset: Option<i32>,
) -> Vec<CapituloMapa> {
    let chaves: Vec<String> = tabela
        .cabecalho
        .iter()
        .map(|c| chave_cabecalho(c))
        .collect();

    let indice = |predicado: &dyn Fn(&str) -> bool| -> Option<usize> {
        chaves.iter().position(|c| predicado(c))
    };

    let col_numero = indice(&|c| {
        c == "cap"
            || c == "cap."
            || c.starts_with("cap.")
            || c == "capítulo"
            || c == "capitulo"
    });
    let col_titulo = indice(&|c| c == "título" || c == "titulo");
    let col_paginas = tabela
        .cabecalho
        .iter()
        .position(|c| eh_coluna_paginas(c));
    let col_classe = indice(&|c| c == "classe" || c == "prioridade");
    let col_porque = indice(&|c| c.starts_with("por qu"));
    let col_arquivo = indice(&|c| c == "arquivo");
    let col_status = indice(&|c| c == "status");

    let secao = h3_antes(tabelas_linhas, tabela.inicio);
    let mut capitulos = Vec::new();

    for linha in &tabela.linhas {
        let texto_numero = valor_celula(linha, col_numero);
        let digitos: String = texto_numero
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let Ok(numero) = digitos.parse::<u32>() else {
            continue;
        };

        let titulo = valor_celula(linha, col_titulo);
        if titulo.is_empty() {
            continue;
        }

        let celula_paginas = col_paginas
            .and_then(|i| linha.get(i))
            .map(String::as_str)
            .unwrap_or("");
        let citacoes = extrair_citacoes_tabela(celula_paginas, offset);
        let Some(citacao) = citacoes.first() else {
            continue;
        };
        let pagina_inicio = citacao.pagina_impressa_inicio.unwrap_or(0);
        let pagina_fim = citacao.pagina_impressa_fim.unwrap_or(pagina_inicio);

        let classe_bruta = col_classe
            .and_then(|i| linha.get(i))
            .map(String::as_str)
            .unwrap_or("");
        let Some(prioridade) = parse_prioridade(classe_bruta) else {
            continue;
        };

        let arquivo_bruto = valor_celula(linha, col_arquivo);
        let status_bruto = valor_celula(linha, col_status);

        capitulos.push(CapituloMapa {
            numero,
            titulo,
            paginas_inicio: pagina_inicio,
            paginas_fim: pagina_fim,
            pagina_pdf_inicio: citacao.pagina_pdf_inicio,
            pagina_pdf_fim: citacao.pagina_pdf_fim,
            prioridade,
            justificativa: valor_celula(linha, col_porque),
            arquivo: if arquivo_bruto.is_empty() {
                None
            } else {
                Some(arquivo_bruto)
            },
            status: if status_bruto.is_empty() {
                None
            } else {
                Some(status_bruto)
            },
            secao: secao.clone(),
        });
    }

    capitulos
}

fn cabecalho_e_conceitos(cabecalho: &[String]) -> bool {
    let chaves: Vec<String> = cabecalho.iter().map(|c| chave_cabecalho(c)).collect();
    let tem_conceito = chaves
        .iter()
        .any(|c| c == "conceito" || c.starts_with("conceito"));
    let tem_paginas = cabecalho.iter().any(|c| eh_coluna_paginas(c));
    tem_conceito && tem_paginas
}

fn parse_conceitos(tabela: &TabelaMd, offset: Option<i32>) -> Vec<ConceitoIndice> {
    let chaves: Vec<String> = tabela
        .cabecalho
        .iter()
        .map(|c| chave_cabecalho(c))
        .collect();

    let col_conceito = chaves
        .iter()
        .position(|c| c == "conceito" || c.starts_with("conceito"));
    let col_cap = chaves.iter().position(|c| {
        c == "cap"
            || c == "cap."
            || c.starts_with("cap.")
            || c == "capítulo"
            || c == "capitulo"
    });
    let col_onde = chaves.iter().position(|c| c == "onde");
    let col_paginas = tabela
        .cabecalho
        .iter()
        .position(|c| eh_coluna_paginas(c));

    let Some(col_conceito) = col_conceito else {
        return Vec::new();
    };
    let Some(col_paginas) = col_paginas else {
        return Vec::new();
    };

    let mut conceitos = Vec::new();
    for linha in &tabela.linhas {
        let conceito = valor_celula(linha, Some(col_conceito));
        if conceito.is_empty() {
            continue;
        }

        let capitulos = col_cap
            .and_then(|i| linha.get(i))
            .map(|celula| {
                limpar_inline(celula)
                    .split(',')
                    .map(str::trim)
                    .filter(|parte| !parte.is_empty() && *parte != "—" && *parte != "-")
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let onde = col_onde
            .and_then(|i| linha.get(i))
            .map(|celula| limpar_inline(celula))
            .filter(|texto| !texto.is_empty());

        let celula_paginas = linha
            .get(col_paginas)
            .map(String::as_str)
            .unwrap_or("");
        let paginas = limpar_inline(celula_paginas);
        let citacoes = extrair_citacoes_tabela(celula_paginas, offset);

        conceitos.push(ConceitoIndice {
            conceito,
            capitulos,
            onde,
            paginas,
            citacoes,
        });
    }

    conceitos
}

pub fn parse_mapa(md: &str) -> MapaLivro {
    let linhas: Vec<&str> = md.lines().collect();
    let mut titulo = String::new();
    for linha in &linhas {
        if let Some(resto) = linha.trim().strip_prefix("# ") {
            titulo = limpar_inline(resto);
            break;
        }
    }

    let offset = parse_offset_pdf(md);
    let tese_central = extrair_secao(md, |titulo| {
        titulo.to_lowercase().contains("tese central")
    })
    .map(|texto| separar_lista_numerada(&sanitizar_markdown(&texto)))
    .unwrap_or_default();
    let proximo_passo = extrair_secao(md, |titulo| {
        let minusculo = titulo.to_lowercase();
        minusculo.contains("próximo passo") || minusculo.contains("proximo passo")
    })
    .map(|texto| sanitizar_markdown(&texto));

    let mut capitulos = Vec::new();
    let mut conceitos = Vec::new();

    for tabela in extrair_tabelas(md) {
        if cabecalho_e_capitulos(&tabela.cabecalho) {
            capitulos.extend(parse_capitulos(&tabela, &linhas, offset));
        } else if cabecalho_e_conceitos(&tabela.cabecalho) {
            conceitos.extend(parse_conceitos(&tabela, offset));
        }
    }

    MapaLivro {
        titulo,
        tese_central,
        offset_pdf: offset,
        capitulos,
        conceitos,
        proximo_passo,
    }
}
