use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::parsers::relatorio::hash_enunciado;

pub const ARQUIVO_ESTADO: &str = ".leitura-estado.json";

static CONTADOR_TEMPORARIO: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UltimaLeitura {
    pub livro_slug: String,
    pub capitulo_id: String,
    pub capitulo_titulo: String,
    pub pagina_pdf: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RespostaSalva {
    pub texto_usuario: String,
    pub verificada: bool,
    pub gabarito_revelado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EstadoLocal {
    pub ultima_leitura: Option<UltimaLeitura>,
    pub progresso_livros: BTreeMap<String, u8>,
    pub progresso_capitulos: BTreeMap<String, BTreeMap<String, u8>>,
    pub respostas: BTreeMap<String, RespostaSalva>,
}

fn chave_resposta(livro_slug: &str, capitulo_id: &str, enunciado: &str) -> String {
    format!(
        "{livro_slug}::{capitulo_id}::{}",
        hash_enunciado(enunciado)
    )
}

pub fn carregar_estado(raiz: &Path) -> EstadoLocal {
    let caminho = raiz.join(ARQUIVO_ESTADO);
    let Ok(conteudo) = fs::read_to_string(&caminho) else {
        return EstadoLocal::default();
    };
    serde_json::from_str(&conteudo).unwrap_or_default()
}

pub fn salvar_estado(raiz: &Path, estado: &EstadoLocal) -> Result<(), String> {
    fs::create_dir_all(raiz)
        .map_err(|erro| format!("não foi possível criar a pasta da biblioteca: {erro}"))?;

    let json = serde_json::to_string_pretty(estado)
        .map_err(|erro| format!("não foi possível serializar o estado local: {erro}"))?;

    let sequencia = CONTADOR_TEMPORARIO.fetch_add(1, Ordering::Relaxed);
    let temporario = raiz.join(format!(
        "{ARQUIVO_ESTADO}.tmp-{}-{sequencia}",
        std::process::id()
    ));
    let destino = raiz.join(ARQUIVO_ESTADO);

    let resultado = (|| -> Result<(), String> {
        let mut arquivo = fs::File::create(&temporario)
            .map_err(|erro| format!("não foi possível criar arquivo temporário: {erro}"))?;
        arquivo
            .write_all(json.as_bytes())
            .map_err(|erro| format!("não foi possível gravar o estado local: {erro}"))?;
        arquivo
            .sync_all()
            .map_err(|erro| format!("não foi possível sincronizar o estado local: {erro}"))?;
        drop(arquivo);
        fs::rename(&temporario, &destino)
            .map_err(|erro| format!("não foi possível substituir o estado local: {erro}"))?;
        Ok(())
    })();

    if resultado.is_err() {
        let _ = fs::remove_file(&temporario);
    }
    resultado
}

pub fn registrar_resposta(
    estado: &mut EstadoLocal,
    livro_slug: &str,
    capitulo_id: &str,
    enunciado: &str,
    resposta: &str,
) -> Result<(), String> {
    let texto = resposta.trim();
    if texto.is_empty() {
        return Err("a resposta não pode estar vazia".to_string());
    }

    let chave = chave_resposta(livro_slug, capitulo_id, enunciado);
    let gabarito_revelado = estado
        .respostas
        .get(&chave)
        .map(|salva| salva.gabarito_revelado)
        .unwrap_or(false);
    estado.respostas.insert(
        chave,
        RespostaSalva {
            texto_usuario: texto.to_string(),
            verificada: true,
            gabarito_revelado,
        },
    );
    Ok(())
}

/// Guarda o texto ainda não verificado, sem mudar as outras marcas da resposta.
pub fn guardar_rascunho(
    estado: &mut EstadoLocal,
    livro_slug: &str,
    capitulo_id: &str,
    enunciado: &str,
    texto: &str,
) {
    let chave = chave_resposta(livro_slug, capitulo_id, enunciado);
    match estado.respostas.get_mut(&chave) {
        Some(salva) if !salva.verificada => salva.texto_usuario = texto.to_string(),
        Some(_) => {}
        None if texto.is_empty() => {}
        None => {
            estado.respostas.insert(
                chave,
                RespostaSalva {
                    texto_usuario: texto.to_string(),
                    ..RespostaSalva::default()
                },
            );
        }
    }
}

pub fn revelar_gabarito(
    estado: &mut EstadoLocal,
    livro_slug: &str,
    capitulo_id: &str,
    enunciado: &str,
) {
    let chave = chave_resposta(livro_slug, capitulo_id, enunciado);
    let mut salva = estado.respostas.remove(&chave).unwrap_or_default();
    salva.gabarito_revelado = true;
    estado.respostas.insert(chave, salva);
}
