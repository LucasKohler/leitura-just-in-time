pub mod citacoes;
pub mod mapa;
pub mod objetivo;
pub mod relatorio;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// Remove marcação Markdown de textos que serão exibidos na interface,
/// preservando conteúdo que se parece com Markdown mas não é ênfase
/// (por exemplo `snake_case`, `2 * 3`, `C*` e asteriscos isolados).
pub fn sanitizar_markdown(texto: &str) -> String {
    sanitizar_markdown_com_negritos(texto).0
}

/// Como `sanitizar_markdown`, mas também devolve os intervalos de bytes
/// (no texto resultante) que estavam em negrito no Markdown original.
pub fn sanitizar_markdown_com_negritos(texto: &str) -> (String, Vec<(usize, usize)>) {
    // Sai antes do parse: removido depois, deslocaria os intervalos de negrito.
    let texto = &texto.replace('\u{FE0F}', "");
    if texto.trim().is_empty() {
        return (texto.clone(), Vec::new());
    }

    let mut saida = String::with_capacity(texto.len());
    let mut listas: Vec<Option<u64>> = Vec::new();
    let mut negritos: Vec<(usize, usize)> = Vec::new();
    let mut inicio_negrito: Vec<usize> = Vec::new();

    for evento in Parser::new_ext(texto, Options::empty()) {
        match evento {
            Event::Start(Tag::List(inicio)) => {
                listas.push(inicio);
            }
            Event::End(TagEnd::List(_)) => {
                listas.pop();
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
            }
            Event::Start(Tag::Item) => {
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
                match listas.last_mut() {
                    Some(Some(numero)) => {
                        saida.push_str(&format!("{numero}. "));
                        *numero += 1;
                    }
                    Some(None) => saida.push_str("• "),
                    None => {}
                }
            }
            Event::End(TagEnd::Item) => {
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
            }
            Event::Start(Tag::Heading { .. }) => {
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
            }
            Event::Start(Tag::Strong) => {
                inicio_negrito.push(saida.len());
            }
            Event::End(TagEnd::Strong) => {
                if let Some(inicio) = inicio_negrito.pop() {
                    if saida.len() > inicio {
                        negritos.push((inicio, saida.len()));
                    }
                }
            }
            Event::Text(trecho) => {
                saida.push_str(&trecho);
            }
            Event::Code(trecho) => {
                saida.push_str(&trecho);
            }
            Event::SoftBreak => {
                if !saida.ends_with([' ', '\n']) {
                    saida.push(' ');
                }
            }
            Event::HardBreak => {
                saida.push('\n');
            }
            Event::Html(trecho) | Event::InlineHtml(trecho) => {
                saida.push_str(&trecho);
            }
            Event::Start(Tag::CodeBlock(_)) | Event::End(TagEnd::CodeBlock) => {}
            Event::Rule => {}
            _ => {}
        }
    }

    let mut linhas: Vec<&str> = saida.lines().map(|linha| linha.trim_end()).collect();
    while linhas
        .first()
        .map(|linha| linha.trim().is_empty())
        .unwrap_or(false)
    {
        linhas.remove(0);
    }
    while linhas
        .last()
        .map(|linha| linha.trim().is_empty())
        .unwrap_or(false)
    {
        linhas.pop();
    }
    let mut resultado = linhas.join("\n");
    if resultado.is_empty() || resultado == "•" {
        resultado = texto.trim().to_string();
    }
    let mut negritos_ajustados: Vec<(usize, usize)> = Vec::new();
    for (inicio, fim) in negritos {
        let inicio = inicio.min(resultado.len());
        let fim = fim.min(resultado.len());
        if fim > inicio {
            negritos_ajustados.push((inicio, fim));
        }
    }
    (resultado, negritos_ajustados)
}
