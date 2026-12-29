use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use zip::ZipArchive;

use crate::pdf::{
    clamp_pagina, gerar_buffer_branco, ocorrencias_trechos, retangulos_destaque, MotorPdf,
    OcorrenciaBusca, PaginaRenderizada,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapituloEpub {
    pub indice: usize,
    pub titulo: String,
    pub texto: String,
}

#[derive(Debug, Clone)]
pub struct LeitorEpub {
    capitulos: Vec<CapituloEpub>,
}

impl LeitorEpub {
    pub fn abrir(caminho: &Path) -> Result<Self, String> {
        let arquivo = File::open(caminho).map_err(|erro| {
            format!(
                "não foi possível abrir o EPUB {}: {erro}",
                caminho.display()
            )
        })?;
        let mut zip =
            ZipArchive::new(arquivo).map_err(|erro| format!("EPUB inválido (ZIP): {erro}"))?;

        let container = ler_arquivo_zip(&mut zip, "META-INF/container.xml")?;
        let opf_path = extrair_container_xml(&container)?;
        let opf = ler_arquivo_zip(&mut zip, &opf_path)?;
        let pacote = extrair_opf(&opf)?;

        let base_opf = diretorio_pai(&opf_path);
        let mut capitulos = Vec::new();
        for (indice_zero, idref) in pacote.spine.iter().enumerate() {
            let href = pacote
                .manifest
                .get(idref)
                .ok_or_else(|| format!("spine referencia item ausente no manifest: {idref}"))?;
            let conteudo = ler_item_zip(&mut zip, base_opf, href)?;
            let indice = indice_zero + 1;
            let extraido = extrair_xhtml(&conteudo, &format!("Capítulo {indice}"))?;
            let titulo = if extraido.titulo.is_empty() {
                format!("Capítulo {indice}")
            } else {
                extraido.titulo
            };
            capitulos.push(CapituloEpub {
                indice,
                titulo,
                texto: extraido.texto,
            });
        }

        if capitulos.is_empty() {
            return Err("EPUB sem capítulos no spine".to_string());
        }

        Ok(Self { capitulos })
    }

    pub fn total_capitulos(&self) -> usize {
        self.capitulos.len()
    }

    pub fn capitulo(&self, indice_1based: usize) -> Option<&CapituloEpub> {
        if self.capitulos.is_empty() {
            return None;
        }
        let indice = clamp_pagina(indice_1based, self.capitulos.len());
        self.capitulos.get(indice - 1)
    }

    pub fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        let mut ocurrencias = Vec::new();
        for capitulo in &self.capitulos {
            for trecho in ocorrencias_trechos(&capitulo.texto, consulta) {
                ocurrencias.push(OcorrenciaBusca {
                    pagina_1based: capitulo.indice,
                    trecho,
                });
            }
        }
        ocurrencias
    }
}

impl MotorPdf for LeitorEpub {
    fn total_paginas(&self) -> usize {
        self.capitulos.len()
    }

    fn modo_fallback(&self) -> bool {
        false
    }

    fn renderizar_pagina(
        &self,
        pagina_1based: usize,
        escala: f32,
        termo_destaque: Option<&str>,
    ) -> Result<PaginaRenderizada, String> {
        let cap = self
            .capitulo(pagina_1based)
            .ok_or_else(|| "EPUB sem capítulos".to_string())?;
        let (largura, altura, rgba) = gerar_buffer_branco(escala);
        let destaques = retangulos_destaque(&cap.texto, termo_destaque);
        Ok(PaginaRenderizada {
            largura,
            altura,
            rgba,
            texto_pagina: Some(cap.texto.clone()),
            modo_fallback: false,
            destaques,
        })
    }

    fn buscar_texto(&self, consulta: &str) -> Vec<OcorrenciaBusca> {
        LeitorEpub::buscar_texto(self, consulta)
    }
}

fn ler_arquivo_zip(zip: &mut ZipArchive<File>, nome: &str) -> Result<String, String> {
    let nome_normalizado = nome.trim_start_matches('/');
    let mut arquivo = zip
        .by_name(nome_normalizado)
        .map_err(|erro| format!("arquivo ausente no EPUB ({nome_normalizado}): {erro}"))?;
    let mut conteudo = String::new();
    arquivo
        .read_to_string(&mut conteudo)
        .map_err(|erro| format!("falha ao ler {nome_normalizado} do EPUB: {erro}"))?;
    Ok(conteudo)
}

fn ler_item_zip(zip: &mut ZipArchive<File>, base_opf: &str, href: &str) -> Result<String, String> {
    let href_limpo = href.split('#').next().unwrap_or(href);
    let href_limpo = href_limpo.split('?').next().unwrap_or(href_limpo);
    let decodificado = percent_decodificar(href_limpo);
    let caminho_decodificado = resolver_caminho(base_opf, &decodificado);
    let mut caminhos = vec![caminho_decodificado.clone()];
    let caminho_literal = resolver_caminho(base_opf, href_limpo);
    if caminho_literal != caminho_decodificado {
        caminhos.push(caminho_literal);
    }
    let mut ultimo_erro = None;
    for caminho in caminhos {
        match ler_arquivo_zip(zip, &caminho) {
            Ok(conteudo) => return Ok(conteudo),
            Err(erro) => ultimo_erro = Some(erro),
        }
    }
    Err(ultimo_erro.unwrap_or_else(|| format!("arquivo ausente no EPUB: {href}")))
}

fn percent_decodificar(texto: &str) -> String {
    fn valor_hexadecimal(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut indice = 0usize;
    while indice < bytes.len() {
        if bytes[indice] == b'%' && indice + 2 < bytes.len() {
            if let (Some(alto), Some(baixo)) = (
                valor_hexadecimal(bytes[indice + 1]),
                valor_hexadecimal(bytes[indice + 2]),
            ) {
                saida.push((alto << 4) | baixo);
                indice += 3;
                continue;
            }
        }
        saida.push(bytes[indice]);
        indice += 1;
    }
    String::from_utf8(saida).unwrap_or_else(|_| texto.to_string())
}

fn nome_local(tag: &str) -> String {
    tag.rsplit(':').next().unwrap_or(tag).to_ascii_lowercase()
}

fn nome_tag(tag: &BytesStart<'_>) -> String {
    let nome = String::from_utf8_lossy(tag.name().as_ref()).into_owned();
    nome_local(&nome)
}

fn atributo(tag: &BytesStart<'_>, nome_procurado: &str) -> Option<String> {
    for atributo in tag.attributes().flatten() {
        let chave = String::from_utf8_lossy(atributo.key.as_ref());
        if chave.eq_ignore_ascii_case(nome_procurado) {
            if let Ok(valor) = atributo.unescape_value() {
                return Some(valor.into_owned());
            }
            return Some(String::from_utf8_lossy(&atributo.value).into_owned());
        }
    }
    None
}

fn extrair_container_xml(xml: &str) -> Result<String, String> {
    let mut reader = Reader::from_str(xml);
    let mut buffer = Vec::new();
    let mut caminho_encontrado = None;
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(tag)) | Ok(Event::Empty(tag)) => {
                if caminho_encontrado.is_none() && nome_tag(&tag) == "rootfile" {
                    if let Some(caminho) = atributo(&tag, "full-path") {
                        let caminho = caminho.trim().to_string();
                        if !caminho.is_empty() {
                            caminho_encontrado = Some(caminho);
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(erro) => return Err(format!("XML inválido em container.xml: {erro}")),
            _ => {}
        }
        buffer.clear();
    }
    caminho_encontrado.ok_or_else(|| "container.xml sem rootfile full-path".to_string())
}

struct PacoteOpf {
    manifest: HashMap<String, String>,
    spine: Vec<String>,
}

fn extrair_opf(xml: &str) -> Result<PacoteOpf, String> {
    let mut reader = Reader::from_str(xml);
    let mut buffer = Vec::new();
    let mut manifest = HashMap::new();
    let mut spine = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(tag)) | Ok(Event::Empty(tag)) => {
                let nome = nome_tag(&tag);
                if nome == "item" {
                    if let (Some(id), Some(href)) = (atributo(&tag, "id"), atributo(&tag, "href")) {
                        manifest.insert(id, href);
                    }
                } else if nome == "itemref" {
                    if let Some(idref) = atributo(&tag, "idref") {
                        spine.push(idref);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(erro) => return Err(format!("XML inválido em content.opf: {erro}")),
            _ => {}
        }
        buffer.clear();
    }
    Ok(PacoteOpf { manifest, spine })
}

fn diretorio_pai(caminho: &str) -> &str {
    match caminho.rsplit_once('/') {
        Some((diretorio, _)) => diretorio,
        None => "",
    }
}

fn resolver_caminho(base: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or(href);
    let href = href.split('?').next().unwrap_or(href);
    let mut partes: Vec<&str> = Vec::new();
    let absoluto = href.starts_with('/');
    if !absoluto && !base.is_empty() {
        for parte in base.split('/') {
            if !parte.is_empty() && parte != "." {
                if parte == ".." {
                    partes.pop();
                } else {
                    partes.push(parte);
                }
            }
        }
    }
    for parte in href.split('/') {
        if parte.is_empty() || parte == "." {
            continue;
        }
        if parte == ".." {
            partes.pop();
        } else {
            partes.push(parte);
        }
    }
    partes.join("/")
}

struct ConteudoXhtml {
    titulo: String,
    texto: String,
}

fn extrair_xhtml(xml: &str, titulo_padrao: &str) -> Result<ConteudoXhtml, String> {
    let mut reader = Reader::from_str(xml);
    let mut buffer = Vec::new();
    let mut texto = String::new();
    let mut titulo_tag = String::new();
    let mut heading = String::new();
    let mut dentro_head = false;
    let mut dentro_title = false;
    let mut dentro_heading = false;
    let mut ignorar = 0usize;

    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(tag)) => {
                let nome = nome_tag(&tag);
                match nome.as_str() {
                    "head" => dentro_head = true,
                    "title" => dentro_title = true,
                    "script" | "style" => ignorar += 1,
                    "h1" | "h2" | "h3" if !dentro_head && ignorar == 0 => {
                        dentro_heading = true;
                        texto.push('\n');
                    }
                    "p" | "div" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote"
                    | "section" | "article" | "tr" | "br"
                        if !dentro_head && ignorar == 0 =>
                    {
                        texto.push('\n');
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(tag)) => {
                let nome = nome_tag(&tag);
                if matches!(nome.as_str(), "br" | "hr") && !dentro_head && ignorar == 0 {
                    texto.push('\n');
                }
            }
            Ok(Event::Text(evento)) => {
                let conteudo = evento
                    .unescape()
                    .map_err(|erro| format!("texto XHTML inválido: {erro}"))?
                    .into_owned();
                if dentro_title {
                    titulo_tag.push_str(&conteudo);
                } else if !dentro_head && ignorar == 0 {
                    if dentro_heading {
                        heading.push_str(&conteudo);
                    }
                    texto.push_str(&conteudo);
                }
            }
            Ok(Event::CData(evento)) => {
                if !dentro_head && ignorar == 0 {
                    let conteudo = String::from_utf8_lossy(evento.as_ref());
                    if dentro_heading {
                        heading.push_str(&conteudo);
                    }
                    texto.push_str(&conteudo);
                }
            }
            Ok(Event::End(tag)) => {
                let nome = nome_local(&String::from_utf8_lossy(tag.name().as_ref()));
                match nome.as_str() {
                    "head" => dentro_head = false,
                    "title" => dentro_title = false,
                    "script" | "style" => ignorar = ignorar.saturating_sub(1),
                    "h1" | "h2" | "h3" => {
                        dentro_heading = false;
                        if !dentro_head && ignorar == 0 {
                            texto.push('\n');
                        }
                    }
                    "p" | "div" | "li" | "h4" | "h5" | "h6" | "blockquote" | "section"
                    | "article" | "tr"
                        if !dentro_head && ignorar == 0 =>
                    {
                        texto.push('\n');
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(erro) => return Err(format!("XHTML inválido: {erro}")),
            _ => {}
        }
        buffer.clear();
    }

    let titulo = normalizar_titulo(&titulo_tag);
    let titulo = if titulo.is_empty() {
        let do_heading = normalizar_titulo(&heading);
        if do_heading.is_empty() {
            titulo_padrao.to_string()
        } else {
            do_heading
        }
    } else {
        titulo
    };

    Ok(ConteudoXhtml {
        titulo,
        texto: normalizar_texto_html(&texto),
    })
}

fn normalizar_titulo(bruto: &str) -> String {
    bruto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalizar_texto_html(bruto: &str) -> String {
    let mut linhas = Vec::new();
    for linha in bruto.lines() {
        let colapsada = linha.split_whitespace().collect::<Vec<_>>().join(" ");
        if !colapsada.is_empty() {
            linhas.push(colapsada);
        }
    }
    linhas.join("\n")
}
