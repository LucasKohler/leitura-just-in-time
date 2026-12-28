use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Prioridade {
    LerNoOriginal,
    SoRelatorio,
    Referencia,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormatoLivro {
    Pdf,
    Epub,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PerfilCompressao {
    ArquiteturaEngenharia,
    ProdutoNegocios,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CitacaoPagina {
    pub texto_original: String,
    pub pagina_impressa_inicio: Option<u32>,
    pub pagina_impressa_fim: Option<u32>,
    pub pagina_pdf_inicio: Option<u32>,
    pub pagina_pdf_fim: Option<u32>,
    pub explicita_pdf: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerguntaFixacao {
    pub numero: usize,
    pub hash_enunciado: String,
    pub enunciado: String,
    pub citacao: Option<CitacaoPagina>,
    pub pontos_gabarito: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ObjetivoLivro {
    pub titulo: String,
    pub autores: Vec<String>,
    pub editora: Option<String>,
    pub ano: Option<u32>,
    pub arquivo_pdf: Option<String>,
    pub tipo: Option<String>,
    pub status: Option<String>,
    pub objetivo_aprendizado: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapituloMapa {
    pub numero: u32,
    pub titulo: String,
    pub paginas_inicio: u32,
    pub paginas_fim: u32,
    #[serde(default)]
    pub pagina_pdf_inicio: Option<u32>,
    #[serde(default)]
    pub pagina_pdf_fim: Option<u32>,
    pub prioridade: Prioridade,
    pub justificativa: String,
    pub arquivo: Option<String>,
    pub status: Option<String>,
    pub secao: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConceitoIndice {
    pub conceito: String,
    pub capitulos: Vec<String>,
    pub onde: Option<String>,
    pub paginas: String,
    pub citacoes: Vec<CitacaoPagina>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MapaLivro {
    pub titulo: String,
    pub tese_central: String,
    pub offset_pdf: Option<i32>,
    pub capitulos: Vec<CapituloMapa>,
    pub conceitos: Vec<ConceitoIndice>,
    pub proximo_passo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlocoRelatorio {
    Heading {
        nivel: u8,
        texto: String,
        citacoes: Vec<CitacaoPagina>,
    },
    Paragrafo {
        texto: String,
        citacoes: Vec<CitacaoPagina>,
    },
    Lista {
        ordenada: bool,
        itens: Vec<String>,
        citacoes: Vec<CitacaoPagina>,
    },
    Citacao {
        texto: String,
        citacoes: Vec<CitacaoPagina>,
    },
    Tabela {
        cabecalho: Vec<String>,
        linhas: Vec<Vec<String>>,
        citacoes: Vec<CitacaoPagina>,
    },
    Codigo {
        linguagem: Option<String>,
        conteudo: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RelatorioCapitulo {
    pub titulo: String,
    pub numero: Option<u32>,
    pub prioridade: Option<Prioridade>,
    pub offset_pdf: Option<i32>,
    pub blocos: Vec<BlocoRelatorio>,
    pub perguntas: Vec<PerguntaFixacao>,
}
