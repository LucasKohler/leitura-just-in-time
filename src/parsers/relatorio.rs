use std::collections::HashSet;
use std::sync::OnceLock;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use regex::Regex;

use crate::modelos::{
    BlocoRelatorio, PerguntaFixacao, Prioridade, RelatorioCapitulo,
};
use crate::parsers::citacoes::{
    eh_coluna_paginas, extrair_citacoes, extrair_citacoes_tabela,
};

fn opcoes_markdown() -> Options {
    let mut opcoes = Options::empty();
    opcoes.insert(Options::ENABLE_TABLES);
    opcoes.insert(Options::ENABLE_STRIKETHROUGH);
    opcoes
}

fn normalizar_espacos(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalizar_item_lista(texto: &str) -> String {
    texto
        .lines()
        .map(|linha| normalizar_espacos(linha))
        .filter(|linha| !linha.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn converter_nivel(nivel: pulldown_cmark::HeadingLevel) -> u8 {
    use pulldown_cmark::HeadingLevel::*;
    match nivel {
        H1 => 1,
        H2 => 2,
        H3 => 3,
        H4 => 4,
        H5 => 5,
        H6 => 6,
    }
}

struct EstadoBlocos {
    offset: Option<i32>,
    blocos: Vec<BlocoRelatorio>,
    heading_nivel: Option<u8>,
    heading_buf: String,
    em_paragrafo: bool,
    paragrafo_buf: String,
    profundidade_citacao: usize,
    citacao_buf: String,
    em_codigo: bool,
    codigo_linguagem: Option<String>,
    codigo_buf: String,
    profundidade_lista: usize,
    lista_ordenada: bool,
    lista_itens: Vec<String>,
    pilha_itens: Vec<String>,
    em_tabela: bool,
    cabecalho_tabela: Vec<String>,
    linhas_tabela: Vec<Vec<String>>,
    linha_tabela_atual: Vec<String>,
    celula_tabela_atual: String,
    em_celula: bool,
}

impl EstadoBlocos {
    fn novo(offset: Option<i32>) -> Self {
        Self {
            offset,
            blocos: Vec::new(),
            heading_nivel: None,
            heading_buf: String::new(),
            em_paragrafo: false,
            paragrafo_buf: String::new(),
            profundidade_citacao: 0,
            citacao_buf: String::new(),
            em_codigo: false,
            codigo_linguagem: None,
            codigo_buf: String::new(),
            profundidade_lista: 0,
            lista_ordenada: false,
            lista_itens: Vec::new(),
            pilha_itens: Vec::new(),
            em_tabela: false,
            cabecalho_tabela: Vec::new(),
            linhas_tabela: Vec::new(),
            linha_tabela_atual: Vec::new(),
            celula_tabela_atual: String::new(),
            em_celula: false,
        }
    }

    fn adicionar(&mut self, texto: &str) {
        if texto.is_empty() {
            return;
        }
        if self.em_celula {
            self.celula_tabela_atual.push_str(texto);
            return;
        }
        if self.em_codigo {
            self.codigo_buf.push_str(texto);
            return;
        }
        if self.heading_nivel.is_some() {
            self.heading_buf.push_str(texto);
            return;
        }
        if self.em_tabela {
            return;
        }
        if self.profundidade_citacao > 0 {
            self.citacao_buf.push_str(texto);
            return;
        }
        if self.profundidade_lista > 0 {
            if let Some(buffer) = self.pilha_itens.last_mut() {
                buffer.push_str(texto);
            }
            return;
        }
        if self.em_paragrafo {
            self.paragrafo_buf.push_str(texto);
        }
    }
}

fn processar_blocos(md: &str, offset: Option<i32>) -> Vec<BlocoRelatorio> {
    let mut estado = EstadoBlocos::novo(offset);

    for evento in Parser::new_ext(md, opcoes_markdown()) {
        match evento {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    estado.heading_nivel = Some(converter_nivel(level));
                    estado.heading_buf.clear();
                }
                Tag::Paragraph => {
                    let topo = estado.profundidade_lista == 0
                        && estado.profundidade_citacao == 0
                        && !estado.em_tabela
                        && estado.heading_nivel.is_none()
                        && !estado.em_codigo;
                    if topo {
                        estado.paragrafo_buf.clear();
                    }
                    estado.em_paragrafo = true;
                }
                Tag::BlockQuote(_) => {
                    if estado.profundidade_citacao == 0 {
                        estado.citacao_buf.clear();
                    }
                    estado.profundidade_citacao += 1;
                }
                Tag::CodeBlock(tipo) => {
                    estado.em_codigo = true;
                    estado.codigo_buf.clear();
                    estado.codigo_linguagem = match tipo {
                        CodeBlockKind::Fenced(linguagem) => {
                            let linguagem = linguagem.trim();
                            if linguagem.is_empty() {
                                None
                            } else {
                                Some(linguagem.to_string())
                            }
                        }
                        CodeBlockKind::Indented => None,
                    };
                }
                Tag::List(inicio) => {
                    if estado.profundidade_citacao == 0 {
                        if estado.profundidade_lista == 0 {
                            estado.lista_ordenada = inicio.is_some();
                            estado.lista_itens.clear();
                            estado.pilha_itens.clear();
                        }
                        estado.profundidade_lista += 1;
                    }
                }
                Tag::Item => {
                    if estado.profundidade_citacao == 0 {
                        estado.pilha_itens.push(String::new());
                    }
                }
                Tag::Table(_) => {
                    estado.em_tabela = true;
                    estado.cabecalho_tabela.clear();
                    estado.linhas_tabela.clear();
                    estado.linha_tabela_atual.clear();
                    estado.celula_tabela_atual.clear();
                    estado.em_celula = false;
                }
                Tag::TableHead | Tag::TableRow => {
                    estado.linha_tabela_atual.clear();
                }
                Tag::TableCell => {
                    estado.em_celula = true;
                    estado.celula_tabela_atual.clear();
                }
                Tag::Strong => {
                    if estado.em_celula {
                        estado.celula_tabela_atual.push_str("**");
                    }
                }
                _ => {}
            },
            Event::End(fim) => match fim {
                TagEnd::Heading(_) => {
                    if let Some(nivel) = estado.heading_nivel.take() {
                        let texto = normalizar_espacos(&estado.heading_buf);
                        if !texto.is_empty() {
                            let citacoes = extrair_citacoes(&texto, estado.offset);
                            estado
                                .blocos
                                .push(BlocoRelatorio::Heading { nivel, texto, citacoes });
                        }
                    }
                    estado.heading_buf.clear();
                }
                TagEnd::Paragraph => {
                    let topo = estado.profundidade_lista == 0
                        && estado.profundidade_citacao == 0
                        && !estado.em_tabela
                        && !estado.em_codigo;
                    if topo {
                        let texto = normalizar_espacos(&estado.paragrafo_buf);
                        if !texto.is_empty() {
                            let citacoes = extrair_citacoes(&texto, estado.offset);
                            estado
                                .blocos
                                .push(BlocoRelatorio::Paragrafo { texto, citacoes });
                        }
                        estado.paragrafo_buf.clear();
                    } else if estado.profundidade_citacao > 0 {
                        if !estado.citacao_buf.ends_with(char::is_whitespace) {
                            estado.citacao_buf.push(' ');
                        }
                    } else if estado.profundidade_lista > 0 {
                        if let Some(buffer) = estado.pilha_itens.last_mut() {
                            if !buffer.ends_with(char::is_whitespace) {
                                buffer.push(' ');
                            }
                        }
                    }
                    estado.em_paragrafo = false;
                }
                TagEnd::BlockQuote(_) => {
                    estado.profundidade_citacao =
                        estado.profundidade_citacao.saturating_sub(1);
                    if estado.profundidade_citacao == 0 {
                        let texto = normalizar_espacos(&estado.citacao_buf);
                        if !texto.is_empty() {
                            let citacoes = extrair_citacoes(&texto, estado.offset);
                            estado
                                .blocos
                                .push(BlocoRelatorio::Citacao { texto, citacoes });
                        }
                        estado.citacao_buf.clear();
                    }
                }
                TagEnd::CodeBlock => {
                    estado.em_codigo = false;
                    let conteudo = estado.codigo_buf.trim_end_matches('\n').to_string();
                    estado.blocos.push(BlocoRelatorio::Codigo {
                        linguagem: estado.codigo_linguagem.take(),
                        conteudo,
                    });
                    estado.codigo_buf.clear();
                }
                TagEnd::List(_) => {
                    if estado.profundidade_citacao == 0 {
                        estado.profundidade_lista =
                            estado.profundidade_lista.saturating_sub(1);
                        if estado.profundidade_lista == 0 {
                            let itens = std::mem::take(&mut estado.lista_itens);
                            if !itens.is_empty() {
                                let mut citacoes = Vec::new();
                                for item in &itens {
                                    citacoes.extend(extrair_citacoes(item, estado.offset));
                                }
                                estado.blocos.push(BlocoRelatorio::Lista {
                                    ordenada: estado.lista_ordenada,
                                    itens,
                                    citacoes,
                                });
                            }
                            estado.pilha_itens.clear();
                        }
                    }
                }
                TagEnd::Item => {
                    if estado.profundidade_citacao == 0 {
                        let bruto = estado.pilha_itens.pop().unwrap_or_default();
                        let texto = normalizar_item_lista(&bruto);
                        if let Some(pai) = estado.pilha_itens.last_mut() {
                            if !texto.is_empty() {
                                if !pai.trim().is_empty() {
                                    while pai.ends_with(' ') || pai.ends_with('\t') {
                                        pai.pop();
                                    }
                                    if !pai.ends_with('\n') {
                                        pai.push('\n');
                                    }
                                }
                                pai.push_str("- ");
                                pai.push_str(&texto);
                            }
                        } else if estado.profundidade_lista > 0 && !texto.is_empty() {
                            estado.lista_itens.push(texto);
                        }
                    }
                }
                TagEnd::Table => {
                    estado.em_tabela = false;
                    let cabecalho = std::mem::take(&mut estado.cabecalho_tabela);
                    let linhas = std::mem::take(&mut estado.linhas_tabela);
                    let mut citacoes = Vec::new();
                    for (i, cab) in cabecalho.iter().enumerate() {
                        let coluna_paginas = eh_coluna_paginas(cab);
                        for linha in &linhas {
                            if let Some(celula) = linha.get(i) {
                                if coluna_paginas {
                                    citacoes.extend(extrair_citacoes_tabela(
                                        celula,
                                        estado.offset,
                                    ));
                                } else {
                                    citacoes.extend(extrair_citacoes(celula, estado.offset));
                                }
                            }
                        }
                    }
                    estado.blocos.push(BlocoRelatorio::Tabela {
                        cabecalho,
                        linhas,
                        citacoes,
                    });
                    estado.linha_tabela_atual.clear();
                    estado.celula_tabela_atual.clear();
                    estado.em_celula = false;
                }
                TagEnd::TableHead => {
                    estado.cabecalho_tabela =
                        std::mem::take(&mut estado.linha_tabela_atual);
                }
                TagEnd::TableRow => {
                    let linha = std::mem::take(&mut estado.linha_tabela_atual);
                    if estado.em_tabela && !linha.is_empty() {
                        estado.linhas_tabela.push(linha);
                    }
                }
                TagEnd::TableCell => {
                    estado.em_celula = false;
                    let celula = normalizar_espacos(&estado.celula_tabela_atual);
                    estado.celula_tabela_atual.clear();
                    estado.linha_tabela_atual.push(celula);
                }
                TagEnd::Strong => {
                    if estado.em_celula {
                        estado.celula_tabela_atual.push_str("**");
                    }
                }
                _ => {}
            },
            Event::Text(texto) | Event::Code(texto) => estado.adicionar(&texto),
            Event::SoftBreak => estado.adicionar(" "),
            Event::HardBreak => estado.adicionar("\n"),
            _ => {}
        }
    }

    estado.blocos
}

fn extrair_numero_capitulo(titulo: &str) -> Option<u32> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?i)\bcap(?:[ií]tulo)?\.?\s*(\d+)").expect("regex número do capítulo")
    });
    re.captures(titulo)?.get(1)?.as_str().parse::<u32>().ok()
}

fn detectar_prioridade(md: &str) -> Option<Prioridade> {
    let inicio: String = md.chars().take(400).collect();
    let mut melhor: Option<(usize, Prioridade)> = None;
    for (emoji, prioridade) in [
        ('🔴', Prioridade::LerNoOriginal),
        ('🟡', Prioridade::SoRelatorio),
        ('⚪', Prioridade::Referencia),
    ] {
        if let Some(posicao) = inicio.find(emoji) {
            if melhor
                .as_ref()
                .map(|(melhor_posicao, _)| posicao < *melhor_posicao)
                .unwrap_or(true)
            {
                melhor = Some((posicao, prioridade));
            }
        }
    }
    melhor.map(|(_, prioridade)| prioridade)
}

fn abertura_fence(linha: &str) -> Option<(char, usize)> {
    let limpa = linha.trim_start();
    let marcador = limpa.chars().next()?;
    if marcador != '`' && marcador != '~' {
        return None;
    }
    let tamanho = limpa.chars().take_while(|c| *c == marcador).count();
    if tamanho >= 3 {
        Some((marcador, tamanho))
    } else {
        None
    }
}

fn fechamento_fence(linha: &str, marcador: char, tamanho: usize) -> bool {
    let limpa = linha.trim();
    let quantidade = limpa.chars().take_while(|c| *c == marcador).count();
    quantidade >= tamanho && limpa[quantidade..].trim().is_empty()
}

fn extrair_secao_perguntas(md: &str) -> Option<String> {
    let linhas: Vec<&str> = md.lines().collect();
    let mut inicio = None;
    let mut nivel_cabecalho = 0usize;
    let mut fence: Option<(char, usize)> = None;

    for (indice, linha) in linhas.iter().enumerate() {
        if let Some((marcador, tamanho)) = fence {
            if fechamento_fence(linha, marcador, tamanho) {
                fence = None;
            }
            continue;
        }
        if let Some((marcador, tamanho)) = abertura_fence(linha) {
            fence = Some((marcador, tamanho));
            continue;
        }
        let limpa = linha.trim();
        if !limpa.starts_with('#') {
            continue;
        }
        let hashes = limpa.chars().take_while(|c| *c == '#').count();
        let titulo = limpa[hashes..].trim().to_lowercase();
        if titulo.contains("perguntas de fixação") || titulo.contains("perguntas de fixacao") {
            inicio = Some(indice + 1);
            nivel_cabecalho = hashes;
            break;
        }
    }

    let inicio = inicio?;
    let mut fim = linhas.len();
    let mut indice = inicio;
    let mut fence: Option<(char, usize)> = None;
    while indice < linhas.len() {
        let linha = linhas[indice];
        if let Some((marcador, tamanho)) = fence {
            if fechamento_fence(linha, marcador, tamanho) {
                fence = None;
            }
            indice += 1;
            continue;
        }
        if let Some((marcador, tamanho)) = abertura_fence(linha) {
            fence = Some((marcador, tamanho));
            indice += 1;
            continue;
        }
        let limpa = linha.trim();
        if limpa == "---" || limpa == "***" || limpa == "___" {
            fim = indice;
            break;
        }
        if limpa.starts_with('#') {
            let hashes = limpa.chars().take_while(|c| *c == '#').count();
            if hashes >= 1 && hashes <= nivel_cabecalho {
                fim = indice;
                break;
            }
        }
        indice += 1;
    }

    Some(linhas[inicio..fim].join("\n"))
}

#[derive(Default)]
struct PerguntaBruta {
    numero: usize,
    enunciado: String,
    pontos: Vec<String>,
}

fn parse_perguntas_secao(secao: &str) -> Vec<PerguntaBruta> {
    let mut resultado: Vec<PerguntaBruta> = Vec::new();
    let mut profundidade_lista = 0usize;
    let mut capturando = false;
    let mut numero_inicial = 1usize;
    let mut atual: Option<PerguntaBruta> = None;
    let mut gabarito_pilha: Vec<String> = Vec::new();

    for evento in Parser::new_ext(secao, Options::empty()) {
        match evento {
            Event::Start(Tag::List(inicio)) => {
                profundidade_lista += 1;
                if profundidade_lista == 1 {
                    if let Some(numero) = inicio {
                        capturando = true;
                        numero_inicial = numero as usize;
                    } else {
                        capturando = false;
                    }
                }
            }
            Event::End(TagEnd::List(_)) => {
                profundidade_lista = profundidade_lista.saturating_sub(1);
                if profundidade_lista == 0 {
                    capturando = false;
                }
            }
            Event::Start(Tag::Item) => {
                if !capturando {
                    continue;
                }
                if profundidade_lista == 1 {
                    atual = Some(PerguntaBruta {
                        numero: numero_inicial + resultado.len(),
                        enunciado: String::new(),
                        pontos: Vec::new(),
                    });
                } else {
                    gabarito_pilha.push(String::new());
                }
            }
            Event::End(TagEnd::Item) => {
                if !capturando {
                    continue;
                }
                if profundidade_lista == 1 {
                    if let Some(pergunta) = atual.take() {
                        resultado.push(pergunta);
                    }
                } else if let Some(bruto) = gabarito_pilha.pop() {
                    let texto = normalizar_espacos(&bruto);
                    if !texto.is_empty() {
                        if let Some(pai) = gabarito_pilha.last_mut() {
                            if !pai.ends_with(char::is_whitespace) {
                                pai.push(' ');
                            }
                            pai.push_str(&texto);
                        } else if let Some(pergunta) = atual.as_mut() {
                            pergunta.pontos.push(texto);
                        }
                    }
                }
            }
            Event::Text(texto) | Event::Code(texto) => {
                if !capturando {
                    continue;
                }
                if let Some(buffer) = gabarito_pilha.last_mut() {
                    buffer.push_str(&texto);
                } else if let Some(pergunta) = atual.as_mut() {
                    pergunta.enunciado.push_str(&texto);
                }
            }
            Event::SoftBreak => {
                if !capturando {
                    continue;
                }
                if let Some(buffer) = gabarito_pilha.last_mut() {
                    buffer.push(' ');
                } else if let Some(pergunta) = atual.as_mut() {
                    pergunta.enunciado.push(' ');
                }
            }
            Event::HardBreak => {
                if !capturando {
                    continue;
                }
                if let Some(buffer) = gabarito_pilha.last_mut() {
                    buffer.push('\n');
                } else if let Some(pergunta) = atual.as_mut() {
                    pergunta.enunciado.push('\n');
                }
            }
            _ => {}
        }
    }

    resultado
}

const PADRAO_CITACAO: &str =
    r"(?:(?:p\.|pp\.|págs?\.?|páginas)\s*\d+(?:\s*[-–—−]\s*\d+)?|PDF\s+\d+(?:\s*[-–—−]\s*\d+)?)";

fn re_citacao_final_entre_parenteses() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(
            r"(?i)\s*\(\s*{PADRAO_CITACAO}(?:\s*(?:[,;/]|e)\s*{PADRAO_CITACAO})*\s*\)\s*$"
        ))
        .expect("regex de citação final entre parênteses")
    })
}

fn re_citacao_final_solta() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(r"(?i)\s*{PADRAO_CITACAO}\s*$"))
            .expect("regex de citação final solta")
    })
}

fn re_espaco_antes_pontuacao() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+([?.!,;:])").expect("regex espaço antes de pontuação"))
}

fn remover_citacao_final(texto: &str) -> String {
    let texto = texto.trim();
    let sem = if re_citacao_final_entre_parenteses().is_match(texto) {
        re_citacao_final_entre_parenteses()
            .replace(texto, "")
            .into_owned()
    } else if re_citacao_final_solta().is_match(texto) {
        re_citacao_final_solta()
            .replace(texto, "")
            .into_owned()
    } else {
        texto.to_string()
    };
    let sem = re_espaco_antes_pontuacao().replace_all(&sem, "$1");
    normalizar_espacos(&sem)
}

pub fn normalizar_enunciado(texto: &str) -> String {
    let minusculo = texto.to_lowercase();
    let colapsado = minusculo
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    colapsado
        .trim_end_matches(|c: char| {
            c.is_whitespace() || matches!(c, '.' | '?' | '!' | ';' | ':' | ',' | '…')
        })
        .to_string()
}

pub fn hash_enunciado(texto: &str) -> String {
    let normalizado = normalizar_enunciado(texto);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normalizado.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

const STOPWORDS: &[&str] = &[
    "que", "com", "para", "por", "uma", "um", "uns", "umas", "dos", "das", "nos", "nas",
    "nao", "não", "mais", "como", "qual", "quais", "seu", "sua", "seus", "suas", "entre",
    "sobre", "pelo", "pela", "pelos", "pelas", "ser", "são", "sao", "tem", "ter", "foi",
    "the", "and", "of", "this", "that", "voce", "você", "pdf", "usando", "usar", "pode",
    "poderia", "muda", "mudar", "algo", "todos", "todas", "quando", "onde", "porque",
];

fn tokenizar_para_busca(texto: &str) -> HashSet<String> {
    texto
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| token.chars().count() >= 3 && !STOPWORDS.contains(token))
        .map(str::to_string)
        .collect()
}

fn coletar_candidatos(blocos: &[BlocoRelatorio]) -> Vec<String> {
    let mut candidatos = Vec::new();
    for bloco in blocos {
        match bloco {
            BlocoRelatorio::Heading { texto, .. } => {
                candidatos.push(normalizar_espacos(texto));
            }
            BlocoRelatorio::Paragrafo { texto, .. } => {
                candidatos.push(normalizar_espacos(texto));
            }
            BlocoRelatorio::Lista { itens, .. } => {
                for item in itens {
                    for linha in item.lines() {
                        let limpa = linha.trim().trim_start_matches("- ").trim();
                        if !limpa.is_empty() {
                            candidatos.push(normalizar_espacos(limpa));
                        }
                    }
                }
            }
            BlocoRelatorio::Tabela { linhas, .. } => {
                for linha in linhas {
                    let texto = normalizar_espacos(&linha.join(" — "));
                    if !texto.is_empty() {
                        candidatos.push(texto);
                    }
                }
            }
            BlocoRelatorio::Citacao { .. } | BlocoRelatorio::Codigo { .. } => {}
        }
    }

    let mut vistos = HashSet::new();
    candidatos
        .into_iter()
        .filter(|candidato| !candidato.is_empty() && vistos.insert(candidato.clone()))
        .collect()
}

fn derivar_pontos_gabarito(enunciado: &str, blocos: &[BlocoRelatorio]) -> Vec<String> {
    let termos = tokenizar_para_busca(enunciado);
    if termos.is_empty() {
        return Vec::new();
    }

    let candidatos = coletar_candidatos(blocos);
    let mut pontuados: Vec<(usize, usize, String)> = Vec::new();
    for (ordem, candidato) in candidatos.into_iter().enumerate() {
        let minusculo = candidato.to_lowercase();
        let mut pontuacao = 0usize;
        for termo in &termos {
            if minusculo.contains(termo.as_str()) {
                pontuacao += 1;
            }
        }
        if pontuacao > 0 {
            pontuados.push((pontuacao, ordem, candidato));
        }
    }

    pontuados.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    pontuados
        .into_iter()
        .take(3)
        .map(|(_, _, texto)| texto)
        .collect()
}

fn montar_perguntas(
    brutas: &[PerguntaBruta],
    offset: Option<i32>,
    blocos: &[BlocoRelatorio],
) -> Vec<PerguntaFixacao> {
    let indice_perguntas = blocos
        .iter()
        .position(|bloco| match bloco {
            BlocoRelatorio::Heading { texto, .. } => {
                let minusculo = texto.to_lowercase();
                minusculo.contains("perguntas de fixação")
                    || minusculo.contains("perguntas de fixacao")
            }
            _ => false,
        })
        .unwrap_or(blocos.len());
    let blocos_referencia = &blocos[..indice_perguntas];

    brutas
        .iter()
        .map(|bruta| {
            let enunciado_bruto = normalizar_espacos(&bruta.enunciado);
            let citacoes = extrair_citacoes(&enunciado_bruto, offset);
            let citacao = citacoes
                .iter()
                .find(|c| c.pagina_pdf_inicio.is_some())
                .cloned()
                .or_else(|| citacoes.first().cloned());
            let enunciado = remover_citacao_final(&enunciado_bruto);
            let hash = hash_enunciado(&enunciado);
            let pontos_gabarito = if !bruta.pontos.is_empty() {
                bruta
                    .pontos
                    .iter()
                    .map(|ponto| normalizar_espacos(ponto))
                    .filter(|ponto| !ponto.is_empty())
                    .collect()
            } else {
                derivar_pontos_gabarito(&enunciado, blocos_referencia)
            };

            PerguntaFixacao {
                numero: bruta.numero,
                hash_enunciado: hash,
                enunciado,
                citacao,
                pontos_gabarito,
            }
        })
        .collect()
}

pub fn parse_relatorio(md: &str, offset: Option<i32>) -> RelatorioCapitulo {
    let blocos = processar_blocos(md, offset);
    let titulo = blocos
        .iter()
        .find_map(|bloco| match bloco {
            BlocoRelatorio::Heading { nivel, texto, .. } if *nivel == 1 => {
                Some(texto.clone())
            }
            _ => None,
        })
        .unwrap_or_default();
    let numero = extrair_numero_capitulo(&titulo);
    let prioridade = detectar_prioridade(md);

    let perguntas = extrair_secao_perguntas(md)
        .map(|secao| {
            let brutas = parse_perguntas_secao(&secao);
            montar_perguntas(&brutas, offset, &blocos)
        })
        .unwrap_or_default();

    RelatorioCapitulo {
        titulo,
        numero,
        prioridade,
        offset_pdf: offset,
        blocos,
        perguntas,
    }
}
