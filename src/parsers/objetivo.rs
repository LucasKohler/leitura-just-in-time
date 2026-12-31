use crate::modelos::ObjetivoLivro;
use crate::parsers::sanitizar_markdown;

fn texto_limpo(texto: &str) -> String {
    sanitizar_markdown(texto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_campo_negrito(linha: &str) -> Option<(String, String)> {
    let resto = linha.trim().strip_prefix("**")?;
    let fechamento = resto.find("**")?;
    let chave = resto[..fechamento].trim().trim_end_matches(':').trim();
    let valor = resto[fechamento + 2..]
        .trim_start()
        .trim_start_matches(':')
        .trim();
    if chave.is_empty() {
        None
    } else {
        Some((chave.to_lowercase(), valor.to_string()))
    }
}

fn extrair_arquivo(valor: &str) -> Option<String> {
    if let Some(abre) = valor.find('`') {
        if let Some(fecha_relativo) = valor[abre + 1..].find('`') {
            let caminho = valor[abre + 1..abre + 1 + fecha_relativo].trim();
            if !caminho.is_empty() {
                return Some(caminho.to_string());
            }
        }
    }
    let direto = valor.trim();
    if direto.is_empty() {
        None
    } else {
        Some(direto.to_string())
    }
}

fn extrair_editora_e_ano(valor: &str) -> (Option<String>, Option<u32>) {
    let valor = valor.trim();
    if valor.is_empty() {
        return (None, None);
    }
    if let Some((editora, possivel_ano)) = valor.rsplit_once(',') {
        if let Ok(ano) = possivel_ano.trim().parse::<u32>() {
            let editora = editora.trim();
            return (
                if editora.is_empty() {
                    None
                } else {
                    Some(editora.to_string())
                },
                Some(ano),
            );
        }
    }
    (Some(valor.to_string()), None)
}

pub fn parse_objetivo(md: &str) -> ObjetivoLivro {
    let mut objetivo = ObjetivoLivro::default();
    let linhas: Vec<&str> = md.lines().collect();

    for linha in &linhas {
        if let Some(titulo) = linha.trim().strip_prefix("# ") {
            objetivo.titulo = texto_limpo(titulo);
            break;
        }
    }

    for linha in &linhas {
        let Some(resto) = linha.trim().strip_prefix("- ") else {
            continue;
        };
        let Some((chave, valor)) = parse_campo_negrito(resto) else {
            continue;
        };

        if chave.starts_with("autor") {
            objetivo.autores = valor
                .split([',', ';'])
                .map(texto_limpo)
                .filter(|nome| !nome.is_empty())
                .collect();
        } else if chave.contains("editora") {
            let (editora, ano) = extrair_editora_e_ano(&valor);
            objetivo.editora = editora.map(|nome| texto_limpo(&nome));
            objetivo.ano = ano;
        } else if chave == "arquivo" {
            objetivo.arquivo_pdf = extrair_arquivo(&valor);
        } else if chave == "tipo" {
            let valor = texto_limpo(&valor);
            if !valor.is_empty() {
                objetivo.tipo = Some(valor);
            }
        } else if chave == "status" {
            let valor = texto_limpo(&valor);
            if !valor.is_empty() {
                objetivo.status = Some(valor);
            }
        }
    }

    let mut dentro_do_objetivo = false;
    let mut partes = Vec::new();
    for linha in &linhas {
        let limpa = linha.trim();
        if let Some(cabecalho) = limpa.strip_prefix("## ") {
            dentro_do_objetivo = cabecalho.to_lowercase().contains("objetivo de aprendizado");
            continue;
        }
        if limpa.starts_with("# ") {
            dentro_do_objetivo = false;
            continue;
        }
        if dentro_do_objetivo && !limpa.is_empty() {
            partes.push(limpa);
        }
    }
    objetivo.objetivo_aprendizado = texto_limpo(&partes.join(" "));

    objetivo
}
