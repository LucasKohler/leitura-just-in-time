use egui::Color32;

use crate::modelos::{PerfilCompressao, Prioridade};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrioridadesLivro {
    pub original: u8,
    pub relatorio: u8,
    pub referencia: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivroBiblioteca {
    pub titulo: &'static str,
    pub autores: &'static str,
    pub objetivo: &'static str,
    pub formato: &'static str,
    pub progresso_pct: u8,
    pub prioridades: PrioridadesLivro,
    pub capa_titulo: &'static str,
    pub capa_cor: Color32,
    pub capa_lombada: Color32,
    pub marcador: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetomarLeitura {
    pub rotulo: &'static str,
    pub titulo: &'static str,
    pub capitulo: &'static str,
    pub pagina_pdf: u32,
    pub pill_pagina: &'static str,
    pub acao: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BibliotecaFixture {
    pub breadcrumb: &'static [&'static str],
    pub texto_busca: &'static str,
    pub livros: &'static [LivroBiblioteca],
    pub retomar: RetomarLeitura,
    pub primeiro_card_acoes: [&'static str; 2],
    pub total_livros_locais: &'static str,
    pub versao: &'static str,
}

pub const LIVROS_BIBLIOTECA: [LivroBiblioteca; 4] = [
    LivroBiblioteca {
        titulo: "Fundamentals of Software Architecture (2ª ed.)",
        autores: "Mark Richards e Neal Ford",
        objetivo:
            "Consolidar decisões arquiteturais e trade-offs para evoluir a arquiteto de software",
        formato: "PDF",
        progresso_pct: 64,
        prioridades: PrioridadesLivro {
            original: 8,
            relatorio: 11,
            referencia: 5,
        },
        capa_titulo: "Software Architecture",
        capa_cor: Color32::from_rgb(0x7C, 0x2D, 0x12),
        capa_lombada: Color32::from_rgb(0x5C, 0x1F, 0x0C),
        marcador: true,
    },
    LivroBiblioteca {
        titulo: "The Mom Test",
        autores: "Rob Fitzpatrick",
        objetivo: "Validar hipóteses de produto com clientes sem induzir respostas",
        formato: "PDF",
        progresso_pct: 100,
        prioridades: PrioridadesLivro {
            original: 3,
            relatorio: 5,
            referencia: 2,
        },
        capa_titulo: "The Mom Test",
        capa_cor: Color32::from_rgb(0x44, 0x40, 0x3C),
        capa_lombada: Color32::from_rgb(0x29, 0x25, 0x24),
        marcador: false,
    },
    LivroBiblioteca {
        titulo: "Designing Data-Intensive Applications",
        autores: "Martin Kleppmann",
        objetivo:
            "Aprofundar replicação, particionamento e consistência em sistemas distribuídos",
        formato: "PDF",
        progresso_pct: 22,
        prioridades: PrioridadesLivro {
            original: 6,
            relatorio: 4,
            referencia: 2,
        },
        capa_titulo: "Data-Intensive Applications",
        capa_cor: Color32::from_rgb(0x33, 0x41, 0x55),
        capa_lombada: Color32::from_rgb(0x1E, 0x29, 0x3B),
        marcador: true,
    },
    LivroBiblioteca {
        titulo: "Building Microservices (2ª ed.)",
        autores: "Sam Newman",
        objetivo: "Revisar fronteiras de serviço e comunicação assíncrona",
        formato: "PDF",
        progresso_pct: 0,
        prioridades: PrioridadesLivro {
            original: 5,
            relatorio: 6,
            referencia: 5,
        },
        capa_titulo: "Building Microservices",
        capa_cor: Color32::from_rgb(0x3F, 0x4E, 0x42),
        capa_lombada: Color32::from_rgb(0x2B, 0x36, 0x2D),
        marcador: false,
    },
];

pub const RETOMAR_LEITURA: RetomarLeitura = RetomarLeitura {
    rotulo: "Retomar leitura",
    titulo: "Fundamentals of Software Architecture (2ª ed.)",
    capitulo: "Cap. 4 — Características Arquiteturais",
    pagina_pdf: 61,
    pill_pagina: "p. 61 no PDF",
    acao: "Abrir leitor",
};

const BREADCRUMB_BIBLIOTECA: &[&str] = &["Biblioteca"];

pub static BIBLIOTECA: BibliotecaFixture = BibliotecaFixture {
    breadcrumb: BREADCRUMB_BIBLIOTECA,
    texto_busca: "Buscar livros ou conceitos",
    livros: &LIVROS_BIBLIOTECA,
    retomar: RETOMAR_LEITURA,
    primeiro_card_acoes: ["Abrir leitor", "Mapa"],
    total_livros_locais: "4 livros locais",
    versao: "v0.4",
};

pub fn livros_biblioteca() -> &'static [LivroBiblioteca] {
    &LIVROS_BIBLIOTECA
}

pub fn biblioteca() -> &'static BibliotecaFixture {
    &BIBLIOTECA
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapituloMapaFixture {
    pub numero: u32,
    pub titulo: &'static str,
    pub rotulo: &'static str,
    pub prioridade: Prioridade,
    pub prioridade_rotulo: &'static str,
    pub paginas_inicio: u32,
    pub paginas_fim: u32,
    pub paginas_label: &'static str,
    pub estado: &'static str,
    pub selecionado: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConceitoMapaFixture {
    pub conceito: &'static str,
    pub pagina: u32,
    pub pagina_label: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoPrioridadeFixture {
    pub prioridade: Prioridade,
    pub rotulo: &'static str,
    pub quantidade: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapaFixture {
    pub breadcrumb: &'static [&'static str],
    pub texto_busca: &'static str,
    pub livro: &'static str,
    pub titulo: &'static str,
    pub edicao: &'static str,
    pub autores: &'static str,
    pub tese_central: &'static str,
    pub offset_pdf: i32,
    pub offset_texto: &'static str,
    pub capitulo_selecionado: u32,
    pub capitulos: &'static [CapituloMapaFixture],
    pub conceitos: &'static [ConceitoMapaFixture],
    pub resumo_prioridades: &'static [ResumoPrioridadeFixture],
    pub arquivo_mapa: &'static str,
    pub acao_primaria: &'static str,
    pub voltar_biblioteca: &'static str,
}

const BREADCRUMB_MAPA: &[&str] = &[
    "Biblioteca",
    "Fundamentals of Software Architecture",
];

const CAPITULOS_MAPA: [CapituloMapaFixture; 8] = [
    CapituloMapaFixture {
        numero: 1,
        titulo: "Introdução",
        rotulo: "Cap. 1 — Introdução",
        prioridade: Prioridade::SoRelatorio,
        prioridade_rotulo: "Só relatório",
        paginas_inicio: 3,
        paginas_fim: 18,
        paginas_label: "pp. 3–18",
        estado: "Relatório pronto",
        selecionado: false,
    },
    CapituloMapaFixture {
        numero: 2,
        titulo: "Pensamento Arquitetural",
        rotulo: "Cap. 2 — Pensamento Arquitetural",
        prioridade: Prioridade::SoRelatorio,
        prioridade_rotulo: "Só relatório",
        paginas_inicio: 19,
        paginas_fim: 34,
        paginas_label: "pp. 19–34",
        estado: "Relatório pronto",
        selecionado: false,
    },
    CapituloMapaFixture {
        numero: 3,
        titulo: "Modularidade",
        rotulo: "Cap. 3 — Modularidade",
        prioridade: Prioridade::LerNoOriginal,
        prioridade_rotulo: "Ler no original",
        paginas_inicio: 35,
        paginas_fim: 46,
        paginas_label: "pp. 35–46",
        estado: "Relatório pronto",
        selecionado: false,
    },
    CapituloMapaFixture {
        numero: 4,
        titulo: "Características Arquiteturais",
        rotulo: "Cap. 4 — Características Arquiteturais",
        prioridade: Prioridade::LerNoOriginal,
        prioridade_rotulo: "Ler no original",
        paginas_inicio: 47,
        paginas_fim: 64,
        paginas_label: "pp. 47–64",
        estado: "Relatório pronto",
        selecionado: true,
    },
    CapituloMapaFixture {
        numero: 5,
        titulo: "Identificando Características Arquiteturais",
        rotulo: "Cap. 5 — Identificando Características Arquiteturais",
        prioridade: Prioridade::LerNoOriginal,
        prioridade_rotulo: "Ler no original",
        paginas_inicio: 65,
        paginas_fim: 82,
        paginas_label: "pp. 65–82",
        estado: "Pendente",
        selecionado: false,
    },
    CapituloMapaFixture {
        numero: 6,
        titulo: "Medindo e Governando Características",
        rotulo: "Cap. 6 — Medindo e Governando Características",
        prioridade: Prioridade::SoRelatorio,
        prioridade_rotulo: "Só relatório",
        paginas_inicio: 83,
        paginas_fim: 98,
        paginas_label: "pp. 83–98",
        estado: "Pendente",
        selecionado: false,
    },
    CapituloMapaFixture {
        numero: 7,
        titulo: "Escopo das Características Arquiteturais",
        rotulo: "Cap. 7 — Escopo das Características Arquiteturais",
        prioridade: Prioridade::Referencia,
        prioridade_rotulo: "Referência",
        paginas_inicio: 99,
        paginas_fim: 110,
        paginas_label: "pp. 99–110",
        estado: "Pendente",
        selecionado: false,
    },
    CapituloMapaFixture {
        numero: 8,
        titulo: "Pensamento Baseado em Componentes",
        rotulo: "Cap. 8 — Pensamento Baseado em Componentes",
        prioridade: Prioridade::LerNoOriginal,
        prioridade_rotulo: "Ler no original",
        paginas_inicio: 111,
        paginas_fim: 128,
        paginas_label: "pp. 111–128",
        estado: "Pendente",
        selecionado: false,
    },
];

const CONCEITOS_MAPA: [ConceitoMapaFixture; 7] = [
    ConceitoMapaFixture {
        conceito: "Fitness Functions",
        pagina: 91,
        pagina_label: "p. 91",
    },
    ConceitoMapaFixture {
        conceito: "Conway's Law",
        pagina: 43,
        pagina_label: "p. 43",
    },
    ConceitoMapaFixture {
        conceito: "Connascence",
        pagina: 39,
        pagina_label: "p. 39",
    },
    ConceitoMapaFixture {
        conceito: "Características Operacionais",
        pagina: 52,
        pagina_label: "p. 52",
    },
    ConceitoMapaFixture {
        conceito: "Características Estruturais",
        pagina: 55,
        pagina_label: "p. 55",
    },
    ConceitoMapaFixture {
        conceito: "Quantum Arquitetural",
        pagina: 102,
        pagina_label: "p. 102",
    },
    ConceitoMapaFixture {
        conceito: "Trade-off Analysis",
        pagina: 15,
        pagina_label: "p. 15",
    },
];

const RESUMO_PRIORIDADES_MAPA: [ResumoPrioridadeFixture; 3] = [
    ResumoPrioridadeFixture {
        prioridade: Prioridade::LerNoOriginal,
        rotulo: "Ler no original",
        quantidade: 8,
    },
    ResumoPrioridadeFixture {
        prioridade: Prioridade::SoRelatorio,
        rotulo: "Só relatório",
        quantidade: 11,
    },
    ResumoPrioridadeFixture {
        prioridade: Prioridade::Referencia,
        rotulo: "Referência",
        quantidade: 5,
    },
];

pub static MAPA_LIVRO: MapaFixture = MapaFixture {
    breadcrumb: BREADCRUMB_MAPA,
    texto_busca: "Buscar capítulos ou conceitos",
    livro: "Fundamentals of Software Architecture",
    titulo: "Fundamentals of Software Architecture (2ª ed.)",
    edicao: "2ª edição",
    autores: "Mark Richards e Neal Ford",
    tese_central:
        "Arquitetura de software é definida pela combinação entre estrutura, características arquiteturais, decisões explícitas e princípios de design, onde toda escolha envolve trade-offs mensuráveis entre qualidades operacionais e estruturais.",
    offset_pdf: 14,
    offset_texto: "Offset do PDF: página impressa + 14",
    capitulo_selecionado: 4,
    capitulos: &CAPITULOS_MAPA,
    conceitos: &CONCEITOS_MAPA,
    resumo_prioridades: &RESUMO_PRIORIDADES_MAPA,
    arquivo_mapa: "00-mapa.md",
    acao_primaria: "Abrir leitor",
    voltar_biblioteca: "Voltar à biblioteca",
};

pub fn mapa_livro() -> &'static MapaFixture {
    &MAPA_LIVRO
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitacaoEstudioFixture {
    pub rotulo: &'static str,
    pub ativa: bool,
    pub sincronizada: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecaoRelatorioFixture {
    pub titulo: &'static str,
    pub itens: &'static [&'static str],
    pub citacoes: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PdfLeitorFixture {
    pub pagina_atual: u32,
    pub total_paginas: u32,
    pub pagina_label: &'static str,
    pub zoom_pct: u16,
    pub zoom_label: &'static str,
    pub modo_foco_label: &'static str,
    pub folha_rodape: &'static str,
    pub cabecalho_pagina: &'static str,
    pub destaque_titulo: &'static str,
    pub destaque_texto: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstudioPdfFixture {
    pub breadcrumb: &'static [&'static str],
    pub texto_busca: &'static str,
    pub livro: &'static str,
    pub abas: [&'static str; 3],
    pub aba_ativa: &'static str,
    pub capitulo: &'static str,
    pub prioridade: Prioridade,
    pub prioridade_rotulo: &'static str,
    pub secoes: &'static [SecaoRelatorioFixture],
    pub citacoes: &'static [CitacaoEstudioFixture],
    pub rodape_sincronia: &'static str,
    pub acao_primaria: &'static str,
    pub pdf: PdfLeitorFixture,
}

const BREADCRUMB_ESTUDIO: &[&str] = &[
    "Biblioteca",
    "Fundamentals of Software Architecture",
    "Cap. 4 — Características Arquiteturais",
];

const CITACOES_IDEIA_CENTRAL: &[&str] = &["p. 47", "p. 49"];
const CITACOES_ARGUMENTOS: &[&str] = &["p. 52–55"];
const CITACOES_APLICACAO: &[&str] = &["p. 58"];

const ITENS_IDEIA_CENTRAL: &[&str] = &[
    "Características arquiteturais (antigos requisitos não funcionais) definem os critérios de sucesso do sistema fora do domínio funcional, exigindo decisões explícitas de estrutura e operação.",
];

const ITENS_ARGUMENTOS: &[&str] = &[
    "Operacionais governam como o sistema se comporta em produção: disponibilidade, escalabilidade, elasticidade e tolerância a falhas.",
    "Estruturais determinam a qualidade interna do código e dos módulos: modularidade, configurabilidade, extensibilidade e manutenibilidade.",
    "Otimizar uma característica invariavelmente degrada outra — máxima performance costuma reduzir manutenibilidade ou aumentar acoplamento.",
];

const ITENS_APLICACAO: &[&str] = &[
    ".NET e microsserviços: definir explicitamente escalabilidade e observabilidade antes de quebrar domínios.",
    "Kubernetes: traduzir disponibilidade e recuperação em probes e políticas de réplica.",
];

const SECOES_ESTUDIO: [SecaoRelatorioFixture; 3] = [
    SecaoRelatorioFixture {
        titulo: "Ideia central",
        itens: ITENS_IDEIA_CENTRAL,
        citacoes: CITACOES_IDEIA_CENTRAL,
    },
    SecaoRelatorioFixture {
        titulo: "Argumentos e trade-offs",
        itens: ITENS_ARGUMENTOS,
        citacoes: CITACOES_ARGUMENTOS,
    },
    SecaoRelatorioFixture {
        titulo: "Aplicação prática",
        itens: ITENS_APLICACAO,
        citacoes: CITACOES_APLICACAO,
    },
];

const CITACOES_ESTUDIO: [CitacaoEstudioFixture; 4] = [
    CitacaoEstudioFixture {
        rotulo: "p. 47",
        ativa: false,
        sincronizada: false,
    },
    CitacaoEstudioFixture {
        rotulo: "p. 49",
        ativa: false,
        sincronizada: false,
    },
    CitacaoEstudioFixture {
        rotulo: "p. 52–55",
        ativa: true,
        sincronizada: true,
    },
    CitacaoEstudioFixture {
        rotulo: "p. 58",
        ativa: false,
        sincronizada: false,
    },
];

const PDF_ESTUDIO: PdfLeitorFixture = PdfLeitorFixture {
    pagina_atual: 61,
    total_paginas: 422,
    pagina_label: "61 / 422",
    zoom_pct: 110,
    zoom_label: "110%",
    modo_foco_label: "Modo foco PDF",
    folha_rodape: "Folha PDF 61",
    cabecalho_pagina: "Chapter 4 — Architectural Characteristics Defined",
    destaque_titulo: "Citação sincronizada [p. 52–55]",
    destaque_texto:
        "Every architectural characteristic carries an inherent cost: optimizing for one quality almost always degrades another. Improving runtime performance through aggressive caching or tight service coupling frequently reduces modularity and long-term maintainability.",
};

pub static ESTUDIO_PDF: EstudioPdfFixture = EstudioPdfFixture {
    breadcrumb: BREADCRUMB_ESTUDIO,
    texto_busca: "Buscar no livro",
    livro: "Fundamentals of Software Architecture",
    abas: ["Mapa", "Leitura", "Fixação"],
    aba_ativa: "Leitura",
    capitulo: "Cap. 4 — Características Arquiteturais",
    prioridade: Prioridade::LerNoOriginal,
    prioridade_rotulo: "Ler no original",
    secoes: &SECOES_ESTUDIO,
    citacoes: &CITACOES_ESTUDIO,
    rodape_sincronia: "Sincronizado com folha 61 do PDF",
    acao_primaria: "Praticar fixação",
    pdf: PDF_ESTUDIO,
};

pub fn estudio_pdf() -> &'static EstudioPdfFixture {
    &ESTUDIO_PDF
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoPerguntaFixacao {
    Respondida,
    Ativa,
    Recolhida,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerguntaFixacaoFixture {
    pub numero: u8,
    pub enunciado: &'static str,
    pub estado: EstadoPerguntaFixacao,
    pub resposta: Option<&'static str>,
    pub feedback: Option<&'static str>,
    pub citacao: &'static str,
    pub citacao_ativa: bool,
    pub citacao_sincronizada: bool,
    pub placeholder_resposta: Option<&'static str>,
    pub acoes: &'static [&'static str],
    pub link_aprofundar: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixacaoFixture {
    pub breadcrumb: &'static [&'static str],
    pub texto_busca: &'static str,
    pub livro: &'static str,
    pub abas: [&'static str; 3],
    pub aba_ativa: &'static str,
    pub capitulo: &'static str,
    pub titulo: &'static str,
    pub progresso_label: &'static str,
    pub perguntas: &'static [PerguntaFixacaoFixture],
    pub pdf: PdfLeitorFixture,
}

const BREADCRUMB_FIXACAO: &[&str] = &[
    "Biblioteca",
    "Fundamentals of Software Architecture",
    "Cap. 4 — Características Arquiteturais",
    "Fixação",
];

const ACOES_PERGUNTA_ATIVA: &[&str] = &["Revelar gabarito", "Verificar resposta"];
const ACOES_VAZIAS: &[&str] = &[];

const PERGUNTAS_FIXACAO: [PerguntaFixacaoFixture; 3] = [
    PerguntaFixacaoFixture {
        numero: 1,
        enunciado:
            "Por que otimizar simultaneamente escalabilidade e desempenho costuma gerar trade-offs em sistemas distribuídos?",
        estado: EstadoPerguntaFixacao::Respondida,
        resposta: Some(
            "Escalar horizontalmente adiciona saltos de rede, balanceamento e sincronização de estado entre nós, o que pode aumentar a latência de cada requisição individual.",
        ),
        feedback: Some(
            "Acerto central: você identificou o custo de coordenação entre nós. O livro reforça ainda que estratégias de particionamento e replicação favorecem vazão global, mas frequentemente penalizam a latência de leitura consistente.",
        ),
        citacao: "p. 53",
        citacao_ativa: false,
        citacao_sincronizada: false,
        placeholder_resposta: None,
        acoes: ACOES_VAZIAS,
        link_aprofundar: Some("Aprofundar conceito →"),
    },
    PerguntaFixacaoFixture {
        numero: 2,
        enunciado:
            "Qual a diferença prática entre uma característica arquitetural implícita e uma explícita ao definir um novo serviço em .NET?",
        estado: EstadoPerguntaFixacao::Ativa,
        resposta: None,
        feedback: None,
        citacao: "p. 51",
        citacao_ativa: true,
        citacao_sincronizada: true,
        placeholder_resposta: Some(
            "Explique com suas palavras como cada uma aparece na decisão do serviço...",
        ),
        acoes: ACOES_PERGUNTA_ATIVA,
        link_aprofundar: None,
    },
    PerguntaFixacaoFixture {
        numero: 3,
        enunciado:
            "Como uma Fitness Function garante que uma característica estrutural não se degrade com o tempo?",
        estado: EstadoPerguntaFixacao::Recolhida,
        resposta: None,
        feedback: None,
        citacao: "p. 59",
        citacao_ativa: false,
        citacao_sincronizada: false,
        placeholder_resposta: None,
        acoes: ACOES_VAZIAS,
        link_aprofundar: None,
    },
];

const PDF_FIXACAO: PdfLeitorFixture = PdfLeitorFixture {
    pagina_atual: 65,
    total_paginas: 422,
    pagina_label: "65 / 422",
    zoom_pct: 110,
    zoom_label: "110%",
    modo_foco_label: "Modo foco PDF",
    folha_rodape: "Folha PDF 65",
    cabecalho_pagina: "Chapter 4 — Architectural Characteristics Defined",
    destaque_titulo: "Referência da Pergunta 2 [p. 51]",
    destaque_texto:
        "Implicit architectural characteristics are rarely specified in requirements, yet they are vital to system success—such as availability, reliability, and security. Explicit characteristics, in contrast, appear directly in requirements documents or service-level agreements with measurable targets.",
};

pub static FIXACAO: FixacaoFixture = FixacaoFixture {
    breadcrumb: BREADCRUMB_FIXACAO,
    texto_busca: "Buscar no livro",
    livro: "Fundamentals of Software Architecture",
    abas: ["Mapa", "Leitura", "Fixação"],
    aba_ativa: "Fixação",
    capitulo: "Cap. 4 — Características Arquiteturais",
    titulo: "Fixação – Cap. 4: Características Arquiteturais",
    progresso_label: "1 de 3 respondidas",
    perguntas: &PERGUNTAS_FIXACAO,
    pdf: PDF_FIXACAO,
};

pub fn fixacao() -> &'static FixacaoFixture {
    &FIXACAO
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArquivoEnvioFixture {
    pub nome: &'static str,
    pub tamanho: &'static str,
    pub paginas: u32,
    pub paginas_label: &'static str,
    pub botao_trocar: &'static str,
    pub acao_selecionar: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcaoPerfilFixture {
    pub perfil: PerfilCompressao,
    pub rotulo: &'static str,
    pub selecionado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvioLivroFixture {
    pub breadcrumb: &'static [&'static str],
    pub texto_busca: &'static str,
    pub link_voltar: &'static str,
    pub titulo: &'static str,
    pub rotulo_arquivo: &'static str,
    pub arquivo: ArquivoEnvioFixture,
    pub rotulo_objetivo: &'static str,
    pub objetivo_valor: &'static str,
    pub rotulo_perfil: &'static str,
    pub perfis: &'static [OpcaoPerfilFixture],
    pub rotulo_offset: &'static str,
    pub offset_valor: &'static str,
    pub acao_secundaria: &'static str,
    pub acao_primaria: &'static str,
    pub estado_carregando: &'static str,
    pub aviso_epub: &'static str,
}

const BREADCRUMB_ENVIO: &[&str] = &["Biblioteca", "Adicionar livro"];

const ARQUIVO_ENVIO: ArquivoEnvioFixture = ArquivoEnvioFixture {
    nome: "system-design-interview-v2.pdf",
    tamanho: "18,4 MB",
    paginas: 432,
    paginas_label: "432 páginas",
    botao_trocar: "Trocar arquivo",
    acao_selecionar: "Selecionar arquivo PDF ou EPUB",
};

const PERFIS_ENVIO: [OpcaoPerfilFixture; 2] = [
    OpcaoPerfilFixture {
        perfil: PerfilCompressao::ArquiteturaEngenharia,
        rotulo: "Arquitetura e Engenharia (~55%)",
        selecionado: true,
    },
    OpcaoPerfilFixture {
        perfil: PerfilCompressao::ProdutoNegocios,
        rotulo: "Produto e Negócios (~80%)",
        selecionado: false,
    },
];

pub static ENVIO_LIVRO: EnvioLivroFixture = EnvioLivroFixture {
    breadcrumb: BREADCRUMB_ENVIO,
    texto_busca: "Buscar livros ou conceitos",
    link_voltar: "← Voltar à biblioteca",
    titulo: "Adicionar livro",
    rotulo_arquivo: "Arquivo do livro (PDF ou EPUB)",
    arquivo: ARQUIVO_ENVIO,
    rotulo_objetivo: "Objetivo de leitura (objetivo.md)",
    objetivo_valor:
        "Dominar padrões de alta escala e desenho de sistemas distribuídos para arquitetura sênior",
    rotulo_perfil: "Perfil de compressão",
    perfis: &PERFIS_ENVIO,
    rotulo_offset: "Offset inicial do PDF (opcional)",
    offset_valor: "14",
    acao_secundaria: "Cancelar",
    acao_primaria: "Gerar mapa",
    estado_carregando: "Preparando livro...",
    aviso_epub: "EPUB usa capítulos em vez de páginas fixas",
};

pub fn envio_livro() -> &'static EnvioLivroFixture {
    &ENVIO_LIVRO
}
