use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::estado::EstadoLocal;
use crate::modelos::{FormatoLivro, MapaLivro, Prioridade};
use crate::parsers::mapa::parse_mapa;
use crate::parsers::objetivo::parse_objetivo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiltroBiblioteca {
    Todos,
    EmLeitura,
    Concluidos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLivro {
    ComMapa,
    SemMapa,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoLivro {
    pub slug: String,
    pub titulo: String,
    pub autores: Vec<String>,
    pub objetivo: String,
    pub formato: FormatoLivro,
    pub status: StatusLivro,
    pub arquivo_origem: Option<PathBuf>,
    pub arquivo_presente: bool,
    pub progresso_pct: u8,
    pub total_ler_original: usize,
    pub total_so_relatorio: usize,
    pub total_referencia: usize,
    pub mapa: Option<MapaLivro>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoBuscaRapida {
    Livro {
        slug: String,
        titulo: String,
        autores: Vec<String>,
    },
    Conceito {
        slug_livro: String,
        titulo_livro: String,
        conceito: String,
        paginas: String,
        pagina_pdf: Option<u32>,
    },
}

fn tem_estrutura_biblioteca(dir: &Path) -> bool {
    dir.join("relatorios").is_dir() || dir.join("livros").is_dir()
}

pub fn resolver_raiz_biblioteca(
    cli_raiz: Option<&Path>,
    env_raiz: Option<&str>,
    cwd: &Path,
    exe_dir: Option<&Path>,
) -> PathBuf {
    if let Some(cli) = cli_raiz {
        if !cli.as_os_str().is_empty() {
            return cli.to_path_buf();
        }
    }

    if let Some(env) = env_raiz {
        let env = env.trim();
        if !env.is_empty() {
            return PathBuf::from(env);
        }
    }

    if tem_estrutura_biblioteca(cwd) {
        return cwd.to_path_buf();
    }

    if let Some(exe) = exe_dir {
        for ancestral in exe.ancestors() {
            if tem_estrutura_biblioteca(ancestral) {
                return ancestral.to_path_buf();
            }
        }
    }

    cwd.to_path_buf()
}

fn formato_por_caminho(caminho: &Path) -> Option<FormatoLivro> {
    let extensao = caminho.extension()?.to_str()?.to_lowercase();
    match extensao.as_str() {
        "pdf" => Some(FormatoLivro::Pdf),
        "epub" => Some(FormatoLivro::Epub),
        _ => None,
    }
}

fn mesmo_arquivo(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

fn resumir_a_partir_do_relatorio(
    raiz: &Path,
    slug: &str,
    dir_livro: &Path,
    estado: &EstadoLocal,
) -> Option<(ResumoLivro, Option<PathBuf>)> {
    let objetivo_path = dir_livro.join("objetivo.md");
    let mapa_path = dir_livro.join("00-mapa.md");

    let objetivo_md = fs::read_to_string(&objetivo_path).ok();
    let mapa_md = fs::read_to_string(&mapa_path).ok();
    if objetivo_md.is_none() && mapa_md.is_none() {
        return None;
    }

    let objetivo = objetivo_md
        .as_deref()
        .map(parse_objetivo)
        .unwrap_or_default();
    let mapa = mapa_md.as_deref().map(parse_mapa);
    let status = if mapa.is_some() {
        StatusLivro::ComMapa
    } else {
        StatusLivro::SemMapa
    };

    let arquivo_declarado = objetivo
        .arquivo_pdf
        .as_deref()
        .map(str::trim)
        .filter(|valor| !valor.is_empty())
        .map(|valor| {
            let caminho = PathBuf::from(valor);
            if caminho.is_absolute() {
                caminho
            } else {
                raiz.join(caminho)
            }
        });

    let arquivo_origem = if let Some(declarado) = arquivo_declarado {
        Some(declarado)
    } else {
        let pdf = raiz.join("livros").join(format!("{slug}.pdf"));
        let epub = raiz.join("livros").join(format!("{slug}.epub"));
        if pdf.is_file() {
            Some(pdf)
        } else if epub.is_file() {
            Some(epub)
        } else {
            None
        }
    };

    let formato = arquivo_origem
        .as_deref()
        .and_then(formato_por_caminho)
        .unwrap_or(FormatoLivro::Pdf);
    let arquivo_presente = arquivo_origem
        .as_ref()
        .map(|caminho| caminho.is_file())
        .unwrap_or(false);

    let titulo = if !objetivo.titulo.trim().is_empty() {
        objetivo.titulo.trim().to_string()
    } else if let Some(mapa) = &mapa {
        if !mapa.titulo.trim().is_empty() {
            mapa.titulo.trim().to_string()
        } else {
            slug.to_string()
        }
    } else {
        slug.to_string()
    };

    let mut total_ler_original = 0usize;
    let mut total_so_relatorio = 0usize;
    let mut total_referencia = 0usize;
    if let Some(mapa) = &mapa {
        for capitulo in &mapa.capitulos {
            match capitulo.prioridade {
                Prioridade::LerNoOriginal => total_ler_original += 1,
                Prioridade::SoRelatorio => total_so_relatorio += 1,
                Prioridade::Referencia => total_referencia += 1,
            }
        }
    }

    let progresso_pct = estado
        .progresso_livros
        .get(slug)
        .copied()
        .unwrap_or(0)
        .min(100);

    let referencia_para_scan = arquivo_origem.clone();
    let resumo = ResumoLivro {
        slug: slug.to_string(),
        titulo,
        autores: objetivo.autores,
        objetivo: objetivo.objetivo_aprendizado,
        formato,
        status,
        arquivo_origem,
        arquivo_presente,
        progresso_pct,
        total_ler_original,
        total_so_relatorio,
        total_referencia,
        mapa,
    };

    Some((resumo, referencia_para_scan))
}

pub fn descobrir_livros(raiz: &Path, estado: &EstadoLocal) -> Vec<ResumoLivro> {
    let mut livros = Vec::new();
    let mut slugs: HashSet<String> = HashSet::new();
    let mut arquivos_referenciados: Vec<PathBuf> = Vec::new();

    let relatorios_dir = raiz.join("relatorios");
    if let Ok(entradas) = fs::read_dir(&relatorios_dir) {
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if !caminho.is_dir() {
                continue;
            }
            let Some(slug) = caminho
                .file_name()
                .and_then(|nome| nome.to_str())
                .map(str::to_string)
            else {
                continue;
            };
            if let Some((resumo, arquivo_referenciado)) =
                resumir_a_partir_do_relatorio(raiz, &slug, &caminho, estado)
            {
                if let Some(arquivo) = arquivo_referenciado {
                    arquivos_referenciados.push(arquivo);
                }
                slugs.insert(slug);
                livros.push(resumo);
            }
        }
    }

    let livros_dir = raiz.join("livros");
    if let Ok(entradas) = fs::read_dir(&livros_dir) {
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if !caminho.is_file() {
                continue;
            }
            let Some(formato) = formato_por_caminho(&caminho) else {
                continue;
            };
            let Some(slug) = caminho
                .file_stem()
                .and_then(|nome| nome.to_str())
                .map(str::to_string)
            else {
                continue;
            };
            if slugs.contains(&slug) {
                continue;
            }
            if arquivos_referenciados
                .iter()
                .any(|referencia| mesmo_arquivo(referencia, &caminho))
            {
                continue;
            }
            slugs.insert(slug.clone());
            let progresso_pct = estado
                .progresso_livros
                .get(&slug)
                .copied()
                .unwrap_or(0)
                .min(100);
            livros.push(ResumoLivro {
                slug: slug.clone(),
                titulo: slug,
                autores: Vec::new(),
                objetivo: String::new(),
                formato,
                status: StatusLivro::SemMapa,
                arquivo_origem: Some(caminho),
                arquivo_presente: true,
                progresso_pct,
                total_ler_original: 0,
                total_so_relatorio: 0,
                total_referencia: 0,
                mapa: None,
            });
        }
    }

    livros.sort_by(|a, b| a.slug.cmp(&b.slug));
    livros
}

pub fn filtrar_livros<'a>(
    livros: &'a [ResumoLivro],
    filtro: FiltroBiblioteca,
) -> Vec<&'a ResumoLivro> {
    livros
        .iter()
        .filter(|livro| match filtro {
            FiltroBiblioteca::Todos => true,
            FiltroBiblioteca::EmLeitura => (1..=99).contains(&livro.progresso_pct),
            FiltroBiblioteca::Concluidos => livro.progresso_pct == 100,
        })
        .collect()
}

fn remover_acento(caractere: char) -> char {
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

fn normalizar_busca(texto: &str) -> String {
    let sem_acento: String = texto
        .to_lowercase()
        .chars()
        .map(remover_acento)
        .collect();
    sem_acento.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn buscar_rapido(livros: &[ResumoLivro], consulta: &str) -> Vec<ResultadoBuscaRapida> {
    let consulta = normalizar_busca(consulta);
    if consulta.is_empty() {
        return Vec::new();
    }

    let mut resultados = Vec::new();
    for livro in livros {
        let titulo = normalizar_busca(&livro.titulo);
        let autores: Vec<String> = livro
            .autores
            .iter()
            .map(|autor| normalizar_busca(autor))
            .collect();
        if titulo.contains(&consulta) || autores.iter().any(|autor| autor.contains(&consulta)) {
            resultados.push(ResultadoBuscaRapida::Livro {
                slug: livro.slug.clone(),
                titulo: livro.titulo.clone(),
                autores: livro.autores.clone(),
            });
        }

        if let Some(mapa) = &livro.mapa {
            for conceito in &mapa.conceitos {
                if normalizar_busca(&conceito.conceito).contains(&consulta) {
                    let pagina_pdf = conceito
                        .citacoes
                        .iter()
                        .find_map(|citacao| citacao.pagina_pdf_inicio);
                    resultados.push(ResultadoBuscaRapida::Conceito {
                        slug_livro: livro.slug.clone(),
                        titulo_livro: livro.titulo.clone(),
                        conceito: conceito.conceito.clone(),
                        paginas: conceito.paginas.clone(),
                        pagina_pdf,
                    });
                }
            }
        }
    }
    resultados
}
