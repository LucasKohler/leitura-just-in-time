use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use lopdf::{Document, Object};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use regex::Regex;
use zip::ZipArchive;

use crate::modelos::{FormatoLivro, PerfilCompressao};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoIngestao {
    pub arquivo_origem: PathBuf,
    pub slug_existente: Option<String>,
    pub titulo: Option<String>,
    pub objetivo_aprendizado: String,
    pub perfil: PerfilCompressao,
    pub offset_pdf: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoIngestao {
    pub slug: String,
    pub caminho_livro: PathBuf,
    pub caminho_txt: Option<PathBuf>,
    pub caminho_objetivo: PathBuf,
    pub caminho_mapa: PathBuf,
}

#[derive(Debug, Clone)]
struct CapituloRascunho {
    titulo: String,
    inicio: u32,
    fim: u32,
}

fn remover_acento_slug(caractere: char) -> char {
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

pub fn gerar_slug(nome: &str) -> String {
    static RE_EDICAO: OnceLock<Regex> = OnceLock::new();
    let re_edicao = RE_EDICAO.get_or_init(|| {
        Regex::new(r"(?i)(\d+)\s*[aªº°]?\s*ed(?:ição|icao)?\.?(?:\s|[).,;:–—-]|$)")
            .expect("regex de edição válida")
    });

    let mut texto = nome.trim().to_lowercase();
    if re_edicao.is_match(&texto) {
        let mut normalizado = String::new();
        let mut ultimo = 0usize;
        for capturas in re_edicao.captures_iter(&texto) {
            let Some(inteiro) = capturas.get(0) else {
                continue;
            };
            normalizado.push_str(&texto[ultimo..inteiro.start()]);
            if let Some(numero) = capturas.get(1) {
                normalizado.push_str(numero.as_str());
                normalizado.push('e');
                normalizado.push(' ');
            }
            ultimo = inteiro.end();
        }
        normalizado.push_str(&texto[ultimo..]);
        texto = normalizado;
    }

    let mut slug = String::new();
    let mut pendente_separador = false;
    for caractere in texto.chars() {
        let caractere = remover_acento_slug(caractere);
        if caractere.is_ascii_alphanumeric() {
            if pendente_separador && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(caractere);
            pendente_separador = false;
        } else {
            pendente_separador = true;
        }
    }

    if slug.is_empty() {
        "livro".to_string()
    } else {
        slug
    }
}

fn garantir_dir(caminho: &Path, criados: &mut Vec<PathBuf>) -> Result<(), String> {
    if caminho.is_dir() {
        return Ok(());
    }
    if caminho.exists() {
        return Err(format!(
            "o caminho {} existe e não é uma pasta",
            caminho.display()
        ));
    }
    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() && !pai.is_dir() {
            garantir_dir(pai, criados)?;
        }
    }
    fs::create_dir(caminho).map_err(|erro| {
        format!(
            "não foi possível criar a pasta {}: {erro}",
            caminho.display()
        )
    })?;
    criados.push(caminho.to_path_buf());
    Ok(())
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

fn copiar_arquivo(origem: &Path, destino: &Path, criados: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entrada = File::open(origem)
        .map_err(|erro| format!("não foi possível abrir o livro original: {erro}"))?;
    let mut saida = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destino)
        .map_err(|erro| format!("não foi possível criar {}: {erro}", destino.display()))?;
    criados.push(destino.to_path_buf());
    io::copy(&mut entrada, &mut saida)
        .map_err(|erro| format!("não foi possível copiar o livro: {erro}"))?;
    Ok(())
}

fn escrever_novo(caminho: &Path, bytes: &[u8], criados: &mut Vec<PathBuf>) -> Result<(), String> {
    criados.push(caminho.to_path_buf());
    let mut arquivo = File::create(caminho)
        .map_err(|erro| format!("não foi possível criar {}: {erro}", caminho.display()))?;
    arquivo
        .write_all(bytes)
        .map_err(|erro| format!("não foi possível escrever {}: {erro}", caminho.display()))?;
    Ok(())
}

fn liberar_escrita(caminho: &Path) {
    let Ok(metadados) = fs::metadata(caminho) else {
        return;
    };
    let mut permissoes = metadados.permissions();
    if !permissoes.readonly() {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissoes.set_mode(permissoes.mode() | 0o200);
    }
    #[cfg(not(unix))]
    {
        permissoes.set_readonly(false);
    }
    let _ = fs::set_permissions(caminho, permissoes);
}

fn limpar_criados(arquivos: &[PathBuf], dirs: &[PathBuf]) {
    for arquivo in arquivos.iter().rev() {
        if arquivo.is_file() {
            liberar_escrita(arquivo);
            let _ = fs::remove_file(arquivo);
        }
    }
    for dir in dirs.iter().rev() {
        if dir.is_dir() {
            let _ = fs::remove_dir(dir);
        }
    }
}

fn decodificar_texto_pdf(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        let unidades: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|par| u16::from_be_bytes([par[0], par[1]]))
            .collect();
        String::from_utf16_lossy(&unidades)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn como_dicionario<'a>(doc: &'a Document, objeto: &'a Object) -> Option<&'a lopdf::Dictionary> {
    let resolvido = match objeto {
        Object::Reference(id) => doc.get_object(*id).ok()?,
        outro => outro,
    };
    match resolvido {
        Object::Dictionary(dicionario) => Some(dicionario),
        _ => None,
    }
}

fn resolver_objeto<'a>(doc: &'a Document, objeto: &'a Object) -> Option<&'a Object> {
    match objeto {
        Object::Reference(id) => doc.get_object(*id).ok(),
        outro => Some(outro),
    }
}

fn resolver_com_visita<'a>(
    doc: &'a Document,
    objeto: &'a Object,
    visitados: &mut HashSet<lopdf::ObjectId>,
) -> Option<&'a Object> {
    match objeto {
        Object::Reference(id) => {
            if !visitados.insert(*id) {
                return None;
            }
            doc.get_object(*id).ok()
        }
        outro => Some(outro),
    }
}

fn buscar_em_name_tree<'a>(
    doc: &'a Document,
    no: &'a Object,
    nome: &[u8],
    visitados: &mut HashSet<lopdf::ObjectId>,
) -> Option<&'a Object> {
    let resolvido = resolver_com_visita(doc, no, visitados)?;
    let dicionario = match resolvido {
        Object::Dictionary(dicionario) => dicionario,
        _ => return None,
    };
    if let Ok(names_obj) = dicionario.get(b"Names") {
        if let Some(Object::Array(itens)) = resolver_com_visita(doc, names_obj, visitados) {
            let mut indice = 0usize;
            while indice + 1 < itens.len() {
                let confere = match resolver_com_visita(doc, &itens[indice], visitados) {
                    Some(Object::String(bytes, _)) | Some(Object::Name(bytes)) => {
                        bytes.as_slice() == nome
                    }
                    _ => false,
                };
                if confere {
                    return Some(&itens[indice + 1]);
                }
                indice += 2;
            }
        }
    }
    if let Ok(kids_obj) = dicionario.get(b"Kids") {
        if let Some(Object::Array(kids)) = resolver_com_visita(doc, kids_obj, visitados) {
            for kid in kids {
                if let Some(destino) = buscar_em_name_tree(doc, kid, nome, visitados) {
                    return Some(destino);
                }
            }
        }
    }
    None
}

fn procurar_destino_nomeado<'a>(
    doc: &'a Document,
    nome: &[u8],
    visitados: &mut HashSet<lopdf::ObjectId>,
) -> Option<&'a Object> {
    let catalogo = doc.catalog().ok()?;
    if let Ok(dests_obj) = catalogo.get(b"Dests") {
        if let Some(dicionario) = como_dicionario(doc, dests_obj) {
            if let Ok(destino) = dicionario.get(nome) {
                return Some(destino);
            }
            if let Some(sem_barra) = nome.strip_prefix(b"/") {
                if let Ok(destino) = dicionario.get(sem_barra) {
                    return Some(destino);
                }
            }
        }
    }
    if let Ok(names_obj) = catalogo.get(b"Names") {
        if let Some(names_dict) = como_dicionario(doc, names_obj) {
            if let Ok(dests_tree) = names_dict.get(b"Dests") {
                if let Some(destino) = buscar_em_name_tree(doc, dests_tree, nome, visitados) {
                    return Some(destino);
                }
            }
        }
    }
    None
}

fn pagina_do_destino(
    doc: &Document,
    destino: &Object,
    paginas: &BTreeMap<u32, lopdf::ObjectId>,
    visitados: &mut HashSet<lopdf::ObjectId>,
) -> Option<u32> {
    match destino {
        Object::Array(elementos) => {
            let primeiro = elementos.first()?;
            pagina_do_destino(doc, primeiro, paginas, visitados)
        }
        Object::Dictionary(dicionario) => {
            let d = dicionario.get(b"D").ok()?;
            pagina_do_destino(doc, d, paginas, visitados)
        }
        Object::String(nome, _) | Object::Name(nome) => {
            let alvo = procurar_destino_nomeado(doc, nome, visitados)?;
            pagina_do_destino(doc, alvo, paginas, visitados)
        }
        Object::Reference(id) => {
            if let Some((numero, _)) = paginas.iter().find(|(_, page_id)| *page_id == id) {
                return Some(*numero);
            }
            if !visitados.insert(*id) {
                return None;
            }
            let objeto = doc.get_object(*id).ok()?;
            match objeto {
                Object::Array(elementos) => {
                    let primeiro = elementos.first()?;
                    pagina_do_destino(doc, primeiro, paginas, visitados)
                }
                Object::Dictionary(dicionario) => {
                    let d = dicionario.get(b"D").ok()?;
                    pagina_do_destino(doc, d, paginas, visitados)
                }
                Object::String(nome, _) | Object::Name(nome) => {
                    let alvo = procurar_destino_nomeado(doc, nome, visitados)?;
                    pagina_do_destino(doc, alvo, paginas, visitados)
                }
                Object::Reference(_) => pagina_do_destino(doc, objeto, paginas, visitados),
                _ => None,
            }
        }
        Object::Integer(indice) => {
            if *indice >= 0 {
                Some(*indice as u32 + 1)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn pagina_do_item_outline(
    doc: &Document,
    dicionario: &lopdf::Dictionary,
    paginas: &BTreeMap<u32, lopdf::ObjectId>,
) -> Option<u32> {
    if let Ok(destino) = dicionario.get(b"Dest") {
        let mut visitados = HashSet::new();
        if let Some(pagina) = pagina_do_destino(doc, destino, paginas, &mut visitados) {
            return Some(pagina);
        }
    }
    if let Ok(acao) = dicionario.get(b"A") {
        if let Some(acao_dict) = como_dicionario(doc, acao) {
            if let Ok(destino) = acao_dict.get(b"D") {
                let mut visitados = HashSet::new();
                return pagina_do_destino(doc, destino, paginas, &mut visitados);
            }
        }
    }
    None
}

fn extrair_capitulos_outline(doc: &Document) -> Vec<(String, u32)> {
    let Ok(catalogo) = doc.catalog() else {
        return Vec::new();
    };
    let Ok(outlines_obj) = catalogo.get(b"Outlines") else {
        return Vec::new();
    };
    let Some(outlines) = como_dicionario(doc, outlines_obj) else {
        return Vec::new();
    };
    let Ok(mut atual) = outlines.get(b"First") else {
        return Vec::new();
    };

    let paginas = doc.get_pages();
    let mut capitulos = Vec::new();
    for _ in 0..500 {
        let Some(dicionario) = como_dicionario(doc, atual) else {
            break;
        };
        if let Ok(titulo_obj) = dicionario.get(b"Title") {
            if let Some(Object::String(bytes, _)) = resolver_objeto(doc, titulo_obj) {
                let titulo = decodificar_texto_pdf(bytes).trim().to_string();
                if !titulo.is_empty() {
                    let pagina = pagina_do_item_outline(doc, dicionario, &paginas).unwrap_or(1);
                    capitulos.push((titulo, pagina));
                }
            }
        }
        let Ok(proximo) = dicionario.get(b"Next") else {
            break;
        };
        atual = proximo;
    }
    capitulos
}

fn extrair_dados_pdf(caminho: &Path) -> (Option<String>, Vec<CapituloRascunho>) {
    let fallback = || {
        vec![CapituloRascunho {
            titulo: "Livro completo".to_string(),
            inicio: 1,
            fim: 1,
        }]
    };

    let Ok(doc) = Document::load(caminho) else {
        return (None, fallback());
    };

    let paginas = doc.get_pages();
    let total_paginas = paginas.len() as u32;
    let mut textos_paginas = Vec::with_capacity(paginas.len());
    for numero_pagina in paginas.keys() {
        let texto = doc.extract_text(&[*numero_pagina]).unwrap_or_default();
        textos_paginas.push(texto.trim().to_string());
    }
    let texto = if textos_paginas.iter().any(|pagina| !pagina.is_empty()) {
        Some(textos_paginas.join("\u{0C}"))
    } else {
        None
    };

    let outline = extrair_capitulos_outline(&doc);
    if outline.is_empty() {
        let fim = total_paginas.max(1);
        return (
            texto,
            vec![CapituloRascunho {
                titulo: "Livro completo".to_string(),
                inicio: 1,
                fim,
            }],
        );
    }

    let total = total_paginas.max(1);
    let mut capitulos = Vec::with_capacity(outline.len());
    for (indice, (titulo, pagina)) in outline.iter().enumerate() {
        let inicio = (*pagina).clamp(1, total);
        let proximo = outline
            .get(indice + 1)
            .map(|(_, pagina)| (*pagina).clamp(1, total))
            .unwrap_or(total + 1);
        let fim = if proximo > inicio {
            (proximo - 1).min(total)
        } else {
            inicio
        };
        capitulos.push(CapituloRascunho {
            titulo: titulo.clone(),
            inicio,
            fim,
        });
    }
    (texto, capitulos)
}

fn atributo(evento: &BytesStart, chave: &[u8]) -> Option<String> {
    for atributo in evento.attributes().flatten() {
        if atributo.key.as_ref().eq_ignore_ascii_case(chave) {
            if let Ok(valor) = atributo.unescape_value() {
                return Some(valor.into_owned());
            }
            return Some(String::from_utf8_lossy(atributo.value.as_ref()).into_owned());
        }
    }
    None
}

fn nome_local(nome: &[u8]) -> &[u8] {
    match nome.iter().rposition(|byte| *byte == b':') {
        Some(posicao) => &nome[posicao + 1..],
        None => nome,
    }
}

fn ler_texto_zip(archive: &mut ZipArchive<File>, nome: &str) -> Result<String, String> {
    let mut arquivo = archive
        .by_name(nome)
        .map_err(|erro| format!("arquivo {nome} ausente no EPUB: {erro}"))?;
    let mut conteudo = String::new();
    arquivo
        .read_to_string(&mut conteudo)
        .map_err(|erro| format!("não foi possível ler {nome} no EPUB: {erro}"))?;
    Ok(conteudo)
}

fn extrair_rootfile(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    loop {
        match reader.read_event() {
            Ok(Event::Start(evento)) | Ok(Event::Empty(evento)) => {
                if nome_local(evento.name().as_ref()).eq_ignore_ascii_case(b"rootfile") {
                    if let Some(caminho) = atributo(&evento, b"full-path") {
                        return Some(caminho);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    None
}

fn parse_opf(xml: &str) -> (HashMap<String, String>, Vec<String>, Vec<String>) {
    let mut manifest = HashMap::new();
    let mut manifest_ordem = Vec::new();
    let mut spine = Vec::new();

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    loop {
        match reader.read_event() {
            Ok(Event::Start(evento)) | Ok(Event::Empty(evento)) => {
                let nome = evento.name();
                let local = nome_local(nome.as_ref());
                if local.eq_ignore_ascii_case(b"item") {
                    if let (Some(id), Some(href)) =
                        (atributo(&evento, b"id"), atributo(&evento, b"href"))
                    {
                        if !manifest.contains_key(&id) {
                            manifest_ordem.push(href.clone());
                        }
                        manifest.insert(id, href);
                    }
                } else if local.eq_ignore_ascii_case(b"itemref") {
                    if let Some(idref) = atributo(&evento, b"idref") {
                        spine.push(idref);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    (manifest, manifest_ordem, spine)
}

fn percent_decode_utf8(valor: &str) -> String {
    let bytes = valor.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut indice = 0usize;
    while indice < bytes.len() {
        if bytes[indice] == b'%' && indice + 2 < bytes.len() {
            let alto = (bytes[indice + 1] as char).to_digit(16);
            let baixo = (bytes[indice + 2] as char).to_digit(16);
            if let (Some(alto), Some(baixo)) = (alto, baixo) {
                saida.push((alto * 16 + baixo) as u8);
                indice += 3;
                continue;
            }
        }
        saida.push(bytes[indice]);
        indice += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}

fn normalizar_caminho_zip(partes: &[&str]) -> Option<String> {
    let mut pilha: Vec<&str> = Vec::new();
    for parte in partes {
        match *parte {
            "" | "." => {}
            ".." => {
                if pilha.is_empty() {
                    return None;
                }
                pilha.pop();
            }
            outra => pilha.push(outra),
        }
    }
    if pilha.is_empty() {
        None
    } else {
        Some(pilha.join("/"))
    }
}

fn resolver_href_zip(opf_path: &str, href: &str) -> Option<String> {
    let href = href.split(['#', '?']).next().unwrap_or(href);
    if let Some(sem_barra) = href.strip_prefix('/') {
        let partes: Vec<&str> = sem_barra.split('/').collect();
        return normalizar_caminho_zip(&partes);
    }
    let mut partes: Vec<&str> = Vec::new();
    if let Some((diretorio, _)) = opf_path.rsplit_once('/') {
        partes.extend(diretorio.split('/'));
    }
    partes.extend(href.split('/'));
    normalizar_caminho_zip(&partes)
}

fn candidatos_href_zip(opf_path: &str, href: &str) -> Vec<String> {
    let decodificado = percent_decode_utf8(href);
    let mut candidatos = Vec::new();
    if let Some(caminho) = resolver_href_zip(opf_path, &decodificado) {
        candidatos.push(caminho);
    }
    if let Some(caminho) = resolver_href_zip(opf_path, href) {
        if !candidatos.contains(&caminho) {
            candidatos.push(caminho);
        }
    }
    candidatos
}

fn extrair_titulo_xhtml(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut titulo_tag: Option<String> = None;
    let mut h1: Option<String> = None;
    let mut h2: Option<String> = None;
    let mut h3: Option<String> = None;
    let mut atual: Option<(String, String)> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(evento)) => {
                let local = String::from_utf8_lossy(nome_local(evento.name().as_ref()))
                    .to_ascii_lowercase();
                if atual.is_none() && matches!(local.as_str(), "title" | "h1" | "h2" | "h3") {
                    atual = Some((local, String::new()));
                }
            }
            Ok(Event::Text(evento)) => {
                if let Some((_, buffer)) = atual.as_mut() {
                    let texto = evento
                        .unescape()
                        .map(|valor| valor.into_owned())
                        .unwrap_or_else(|_| String::from_utf8_lossy(evento.as_ref()).into_owned());
                    buffer.push_str(&texto);
                }
            }
            Ok(Event::CData(evento)) => {
                if let Some((_, buffer)) = atual.as_mut() {
                    buffer.push_str(&String::from_utf8_lossy(evento.as_ref()));
                }
            }
            Ok(Event::End(evento)) => {
                let local = String::from_utf8_lossy(nome_local(evento.name().as_ref()))
                    .to_ascii_lowercase();
                if let Some((tag, buffer)) = atual.take() {
                    if tag == local {
                        let limpo = buffer.split_whitespace().collect::<Vec<_>>().join(" ");
                        if !limpo.is_empty() {
                            match tag.as_str() {
                                "title" if titulo_tag.is_none() => titulo_tag = Some(limpo),
                                "h1" if h1.is_none() => h1 = Some(limpo),
                                "h2" if h2.is_none() => h2 = Some(limpo),
                                "h3" if h3.is_none() => h3 = Some(limpo),
                                _ => {}
                            }
                        }
                    } else {
                        atual = Some((tag, buffer));
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    titulo_tag.or(h1).or(h2).or(h3)
}

fn extrair_capitulos_epub(caminho: &Path) -> Result<Vec<String>, String> {
    let arquivo =
        File::open(caminho).map_err(|erro| format!("não foi possível abrir o EPUB: {erro}"))?;
    let mut archive =
        ZipArchive::new(arquivo).map_err(|erro| format!("EPUB inválido ou corrompido: {erro}"))?;

    let container = ler_texto_zip(&mut archive, "META-INF/container.xml")?;
    let opf_path = extrair_rootfile(&container)
        .ok_or_else(|| "container.xml do EPUB não declara o rootfile".to_string())?;
    let opf_xml = ler_texto_zip(&mut archive, &opf_path)?;
    let (manifest, manifest_ordem, spine) = parse_opf(&opf_xml);

    let mut hrefs: Vec<Vec<String>> = Vec::new();
    for id in spine {
        if let Some(href) = manifest.get(&id) {
            let candidatos = candidatos_href_zip(&opf_path, href);
            if !candidatos.is_empty() {
                hrefs.push(candidatos);
            }
        }
    }
    if hrefs.is_empty() {
        for href in manifest_ordem {
            let candidatos = candidatos_href_zip(&opf_path, &href);
            if !candidatos.is_empty() {
                hrefs.push(candidatos);
            }
        }
    }

    let mut titulos = Vec::new();
    for candidatos in hrefs {
        let mut encontrado = None;
        for href in &candidatos {
            if let Ok(xhtml) = ler_texto_zip(&mut archive, href) {
                encontrado = Some((href.clone(), xhtml));
                break;
            }
        }
        let Some((href, xhtml)) = encontrado else {
            continue;
        };
        let titulo = extrair_titulo_xhtml(&xhtml).unwrap_or_else(|| {
            Path::new(&href)
                .file_stem()
                .and_then(|nome| nome.to_str())
                .filter(|nome| !nome.is_empty())
                .unwrap_or("Capítulo")
                .to_string()
        });
        titulos.push(titulo);
    }
    if titulos.is_empty() {
        titulos.push("Livro completo".to_string());
    }
    Ok(titulos)
}

fn limpar_celula_md(texto: &str) -> String {
    texto
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "/")
}

fn descricao_perfil(perfil: &PerfilCompressao) -> &'static str {
    match perfil {
        PerfilCompressao::ArquiteturaEngenharia => {
            "Arquitetura / Engenharia (compressão alvo ~50–60%)"
        }
        PerfilCompressao::ProdutoNegocios => "Produto (compressão alvo ~75–85%)",
    }
}

fn montar_objetivo(
    titulo: &str,
    arquivo_relativo: &str,
    perfil: &PerfilCompressao,
    objetivo: &str,
) -> String {
    let titulo = limpar_celula_md(titulo);
    format!(
        "# {titulo}\n\n- **Autores:** \n- **Editora / ano:** \n- **Arquivo:** `{arquivo_relativo}`\n- **Tipo:** {}\n- **Status:** Rascunho inicial\n\n## Objetivo de aprendizado\n\n{}\n",
        descricao_perfil(perfil),
        objetivo.trim()
    )
}

fn montar_mapa(
    titulo: &str,
    perfil: &PerfilCompressao,
    offset_pdf: Option<i32>,
    capitulos: &[CapituloRascunho],
    eh_epub: bool,
    objetivo: &str,
) -> String {
    let titulo = limpar_celula_md(titulo);
    let objetivo_curto = limpar_celula_md(objetivo);
    let mut md = String::new();

    md.push_str(&format!("# Mapa do livro — {titulo}\n\n"));
    md.push_str("> **Rascunho inicial** — gerado automaticamente na ingestão. Revise a tese central, a classificação dos capítulos e o índice de conceitos antes de usar.\n>\n");
    md.push_str(&format!("> **Seu objetivo:** {objetivo_curto}\n\n"));

    if eh_epub {
        md.push_str(
            "**Referência de páginas:** EPUB não tem paginação fixa; use capítulo e seção como referência. A coluna Páginas abaixo é apenas a posição do capítulo no spine.\n\n",
        );
    } else {
        match offset_pdf {
            Some(0) => md.push_str(
                "**Como achar as páginas no PDF:** aqui o deslocamento zero vale para as citações de página.\n\n",
            ),
            Some(valor) if valor > 0 => md.push_str(&format!(
                "**Como achar as páginas no PDF:** a página do PDF é a página impressa + {valor}.\n\n"
            )),
            Some(valor) => md.push_str(&format!(
                "**Como achar as páginas no PDF:** a página do PDF é a página impressa - {}.\n\n",
                valor.unsigned_abs()
            )),
            None => md.push_str(
                "**Deslocamento de páginas:** ainda não calibrado; ajuste a relação entre página impressa e página do PDF antes de usar as citações.\n\n",
            ),
        }
    }

    md.push_str("---\n\n## 1. Tese central\n\n");
    md.push_str(
        "Rascunho inicial gerado a partir do arquivo enviado. Complete a tese central após a leitura exploratória.\n\n",
    );
    md.push_str(&format!(
        "**Perfil de compressão:** {}.\n\n",
        descricao_perfil(perfil)
    ));

    md.push_str("## 3. Classificação dos capítulos\n\n");
    md.push_str("| Cap. | Título | Páginas | Classe | Por quê |\n");
    md.push_str("|---|---|---|---|---|\n");
    let converter_pagina = |pagina: u32| -> u32 {
        if eh_epub {
            pagina
        } else if let Some(offset) = offset_pdf {
            (pagina as i64 - offset as i64).max(1) as u32
        } else {
            pagina
        }
    };
    for (indice, capitulo) in capitulos.iter().enumerate() {
        let inicio = converter_pagina(capitulo.inicio);
        let fim = converter_pagina(capitulo.fim);
        let paginas = if inicio == fim {
            format!("{inicio}")
        } else {
            format!("{inicio}–{fim}")
        };
        md.push_str(&format!(
            "| {} | {} | {} | 🔴 | Rascunho inicial — revisar |\n",
            indice + 1,
            limpar_celula_md(&capitulo.titulo),
            paginas
        ));
    }

    md.push_str("\n## 5. Índice de conceitos\n\n");
    md.push_str("| Conceito | Cap. | Páginas |\n");
    md.push_str("|---|---|---|\n");
    md.push_str("\n## 6. Próximo passo\n\n");
    md.push_str("Revise este rascunho e peça o relatório do primeiro capítulo.\n");
    md
}

pub fn ingerir_livro(raiz: &Path, pedido: &PedidoIngestao) -> Result<ResultadoIngestao, String> {
    if pedido.objetivo_aprendizado.trim().is_empty() {
        return Err("o objetivo de aprendizado não pode estar vazio".to_string());
    }

    let origem = &pedido.arquivo_origem;
    if !origem.exists() {
        return Err(format!("arquivo não encontrado: {}", origem.display()));
    }
    if !origem.is_file() {
        return Err(format!(
            "o caminho informado não é um arquivo: {}",
            origem.display()
        ));
    }

    let formato = match origem
        .extension()
        .and_then(|extensao| extensao.to_str())
        .map(|extensao| extensao.to_lowercase())
        .as_deref()
    {
        Some("pdf") => FormatoLivro::Pdf,
        Some("epub") => FormatoLivro::Epub,
        _ => return Err("formato não suportado: envie um arquivo .pdf ou .epub".to_string()),
    };
    let extensao = match formato {
        FormatoLivro::Pdf => "pdf",
        FormatoLivro::Epub => "epub",
    };

    let slug = if let Some(existente) = pedido.slug_existente.as_deref() {
        let valido = !existente.is_empty()
            && !existente.contains("..")
            && existente.chars().all(|caractere| {
                caractere.is_ascii_lowercase()
                    || caractere.is_ascii_digit()
                    || caractere == '_'
                    || caractere == '-'
            });
        if !valido {
            return Err(format!(
                "slug existente inválido: '{existente}' (use apenas [a-z0-9_-])"
            ));
        }
        existente.to_string()
    } else {
        let do_arquivo = origem
            .file_stem()
            .and_then(|nome| nome.to_str())
            .map(str::trim)
            .filter(|nome| !nome.is_empty())
            .unwrap_or("");
        if !do_arquivo.is_empty() {
            gerar_slug(do_arquivo)
        } else {
            gerar_slug(pedido.titulo.as_deref().unwrap_or(""))
        }
    };

    let relatorios_livro = raiz.join("relatorios").join(&slug);
    if relatorios_livro.exists() {
        return Err(format!(
            "já existe um livro com o slug '{slug}' em relatorios/"
        ));
    }

    let titulo = pedido
        .titulo
        .as_deref()
        .map(str::trim)
        .filter(|valor| !valor.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            origem
                .file_stem()
                .and_then(|nome| nome.to_str())
                .map(|nome| nome.replace(['-', '_'], " "))
                .unwrap_or_else(|| slug.clone())
        });

    let livros_dir = raiz.join("livros");
    let caminho_livro = livros_dir.join(format!("{slug}.{extensao}"));
    if caminho_livro.exists() {
        let pode_reutilizar =
            pedido.slug_existente.is_some() && mesmo_arquivo(origem, &caminho_livro);
        if !pode_reutilizar {
            return Err(format!(
                "já existe um arquivo em {}; envie outro slug ou reingira o mesmo arquivo",
                caminho_livro.display()
            ));
        }
    }
    let caminho_txt = livros_dir.join(format!("{slug}.txt"));
    let caminho_objetivo = relatorios_livro.join("objetivo.md");
    let caminho_mapa = relatorios_livro.join("00-mapa.md");
    let arquivo_relativo = format!("livros/{slug}.{extensao}");

    let arquivo_para_extrair = if caminho_livro.is_file() {
        caminho_livro.as_path()
    } else {
        origem.as_path()
    };

    let (texto_pdf, capitulos) = match formato {
        FormatoLivro::Pdf => {
            let (texto, capitulos) = extrair_dados_pdf(arquivo_para_extrair);
            (texto, capitulos)
        }
        FormatoLivro::Epub => {
            let titulos = extrair_capitulos_epub(arquivo_para_extrair)?;
            let capitulos = titulos
                .into_iter()
                .enumerate()
                .map(|(indice, titulo)| CapituloRascunho {
                    titulo,
                    inicio: indice as u32 + 1,
                    fim: indice as u32 + 1,
                })
                .collect();
            (None, capitulos)
        }
    };

    let eh_epub = formato == FormatoLivro::Epub;
    let mut arquivos_criados: Vec<PathBuf> = Vec::new();
    let mut dirs_criados: Vec<PathBuf> = Vec::new();

    let operacao = (|| -> Result<ResultadoIngestao, String> {
        if !caminho_livro.exists() {
            garantir_dir(&livros_dir, &mut dirs_criados)?;
            copiar_arquivo(origem, &caminho_livro, &mut arquivos_criados)?;
        }

        let caminho_txt_final = if let Some(texto) = texto_pdf.as_ref() {
            if !caminho_txt.exists() {
                garantir_dir(&livros_dir, &mut dirs_criados)?;
                escrever_novo(&caminho_txt, texto.as_bytes(), &mut arquivos_criados)?;
            }
            Some(caminho_txt.clone())
        } else {
            None
        };

        garantir_dir(&relatorios_livro, &mut dirs_criados)?;

        let md_objetivo = montar_objetivo(
            &titulo,
            &arquivo_relativo,
            &pedido.perfil,
            &pedido.objetivo_aprendizado,
        );
        escrever_novo(
            &caminho_objetivo,
            md_objetivo.as_bytes(),
            &mut arquivos_criados,
        )?;

        let offset_mapa = if eh_epub { None } else { pedido.offset_pdf };
        let md_mapa = montar_mapa(
            &titulo,
            &pedido.perfil,
            offset_mapa,
            &capitulos,
            eh_epub,
            &pedido.objetivo_aprendizado,
        );
        escrever_novo(&caminho_mapa, md_mapa.as_bytes(), &mut arquivos_criados)?;

        Ok(ResultadoIngestao {
            slug: slug.clone(),
            caminho_livro: caminho_livro.clone(),
            caminho_txt: caminho_txt_final,
            caminho_objetivo: caminho_objetivo.clone(),
            caminho_mapa: caminho_mapa.clone(),
        })
    })();

    match operacao {
        Ok(resultado) => Ok(resultado),
        Err(erro) => {
            limpar_criados(&arquivos_criados, &dirs_criados);
            Err(erro)
        }
    }
}

#[cfg(test)]
mod testes_limpeza {
    use super::*;

    #[test]
    fn limpar_criados_remove_arquivo_somente_leitura() {
        let dir = tempfile::tempdir().expect("tempdir");
        let arquivo = dir.path().join("parcial.pdf");
        fs::write(&arquivo, b"parcial").expect("escrever arquivo parcial");
        let mut permissoes = fs::metadata(&arquivo).unwrap().permissions();
        permissoes.set_readonly(true);
        fs::set_permissions(&arquivo, permissoes).unwrap();

        limpar_criados(std::slice::from_ref(&arquivo), &[]);

        assert!(
            !arquivo.exists(),
            "rollback deve remover arquivo somente leitura"
        );
    }
}
