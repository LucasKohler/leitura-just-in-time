use std::fs;
use std::path::PathBuf;

use leitura_just_in_time::captura;
use leitura_just_in_time::modelos::{
    BlocoRelatorio, CapituloMapa, MapaLivro, Prioridade, RelatorioCapitulo,
};
use leitura_just_in_time::parsers::citacoes::{
    eh_coluna_paginas, extrair_citacoes, extrair_citacoes_tabela,
};
use leitura_just_in_time::parsers::mapa::parse_mapa;
use leitura_just_in_time::parsers::objetivo::parse_objetivo;
use leitura_just_in_time::parsers::relatorio::{
    hash_enunciado, normalizar_enunciado, parse_relatorio,
};

fn ler_relatorio(nome: &str) -> String {
    let caminho = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("relatorios")
        .join("fundamentals-of-software-architecture")
        .join(nome);
    fs::read_to_string(&caminho)
        .unwrap_or_else(|erro| panic!("não consegui ler {}: {erro}", caminho.display()))
}

fn capitulo(mapa: &MapaLivro, numero: u32) -> &CapituloMapa {
    mapa.capitulos
        .iter()
        .find(|c| c.numero == numero)
        .unwrap_or_else(|| panic!("capítulo {numero} não encontrado"))
}

#[test]
fn objetivo_real() {
    let md = ler_relatorio("objetivo.md");
    let objetivo = parse_objetivo(&md);

    assert_eq!(
        objetivo.titulo,
        "Fundamentals of Software Architecture (2ª ed.)"
    );
    assert_eq!(objetivo.autores, vec!["Mark Richards", "Neal Ford"]);
    assert_eq!(objetivo.editora.as_deref(), Some("O'Reilly Media"));
    assert_eq!(objetivo.ano, Some(2025));
    assert_eq!(
        objetivo.arquivo_pdf.as_deref(),
        Some("livros/fundamentals-of-software-architecture-2e.pdf")
    );
    assert!(objetivo
        .tipo
        .as_deref()
        .unwrap_or_default()
        .contains("Arquitetura"));
    assert!(objetivo
        .status
        .as_deref()
        .unwrap_or_default()
        .contains("piloto da Fase 1"));
    assert!(objetivo
        .objetivo_aprendizado
        .contains("transição real para o papel de arquiteto de software"));
}

#[test]
fn objetivo_sintetico() {
    let md = r#"# Livro Sintético (1ª ed.)

- **Autores:** Ana Silva, Bruno Costa
- **Editora / ano:** Editora Exemplo, 2024
- **Arquivo:** `livros/sintetico.pdf`
- **Tipo:** Produto (compressão alvo ~75–85%)
- **Status:** rascunho

## Objetivo de aprendizado

Aprender   
algo novo.
"#;

    let objetivo = parse_objetivo(md);
    assert_eq!(objetivo.titulo, "Livro Sintético (1ª ed.)");
    assert_eq!(objetivo.autores, vec!["Ana Silva", "Bruno Costa"]);
    assert_eq!(objetivo.editora.as_deref(), Some("Editora Exemplo"));
    assert_eq!(objetivo.ano, Some(2024));
    assert_eq!(
        objetivo.arquivo_pdf.as_deref(),
        Some("livros/sintetico.pdf")
    );
    assert_eq!(
        objetivo.tipo.as_deref(),
        Some("Produto (compressão alvo ~75–85%)")
    );
    assert_eq!(objetivo.status.as_deref(), Some("rascunho"));
    assert_eq!(objetivo.objetivo_aprendizado, "Aprender algo novo.");
}

#[test]
fn mapa_real() {
    let md = ler_relatorio("00-mapa.md");
    let mapa = parse_mapa(&md);

    assert_eq!(mapa.offset_pdf, Some(24));
    assert!(mapa.tese_central.contains("least worst architecture"));
    assert!(mapa.tese_central.contains("três leis"));
    assert_eq!(mapa.capitulos.len(), 27);

    let cap2 = capitulo(&mapa, 2);
    assert_eq!(cap2.titulo, "Architectural Thinking");
    assert_eq!(cap2.prioridade, Prioridade::LerNoOriginal);
    assert_eq!((cap2.paginas_inicio, cap2.paginas_fim), (17, 36));
    assert!(cap2.justificativa.contains("amplitude técnica"));
    assert_eq!(cap2.arquivo, None);
    assert_eq!(cap2.status, None);

    assert_eq!(capitulo(&mapa, 1).prioridade, Prioridade::SoRelatorio);
    assert_eq!(capitulo(&mapa, 12).prioridade, Prioridade::Referencia);
    assert_eq!(capitulo(&mapa, 27).prioridade, Prioridade::LerNoOriginal);

    let leis = mapa
        .conceitos
        .iter()
        .find(|c| c.conceito == "Leis da arquitetura")
        .expect("conceito Leis da arquitetura");
    assert_eq!(leis.capitulos, vec!["1", "27"]);
    assert_eq!(leis.citacoes.len(), 2);
    assert_eq!(leis.citacoes[0].texto_original, "6–8");
    assert_eq!(leis.citacoes[0].pagina_impressa_inicio, Some(6));
    assert_eq!(leis.citacoes[0].pagina_impressa_fim, Some(8));
    assert_eq!(leis.citacoes[0].pagina_pdf_inicio, Some(30));
    assert_eq!(leis.citacoes[0].pagina_pdf_fim, Some(32));
    assert_eq!(leis.citacoes[1].texto_original, "487–496");
    assert_eq!(leis.citacoes[1].pagina_impressa_inicio, Some(487));
    assert_eq!(leis.citacoes[1].pagina_impressa_fim, Some(496));
    assert_eq!(leis.citacoes[1].pagina_pdf_inicio, Some(511));
    assert_eq!(leis.citacoes[1].pagina_pdf_fim, Some(520));

    let trade_offs = mapa
        .conceitos
        .iter()
        .find(|c| c.conceito == "Análise de trade-offs")
        .expect("conceito Análise de trade-offs");
    assert_eq!(trade_offs.citacoes.len(), 1);
    assert_eq!(trade_offs.citacoes[0].pagina_pdf_inicio, Some(54));
    assert_eq!(trade_offs.citacoes[0].pagina_pdf_fim, Some(57));

    let granularidade = mapa
        .conceitos
        .iter()
        .find(|c| c.conceito == "Granularidade de serviços")
        .expect("conceito Granularidade de serviços");
    assert_eq!(granularidade.capitulos, vec!["14", "18"]);
    assert_eq!(granularidade.citacoes.len(), 2);
    assert_eq!(granularidade.citacoes[0].pagina_impressa_inicio, Some(213));
    assert_eq!(granularidade.citacoes[0].pagina_pdf_inicio, Some(237));
    assert_eq!(granularidade.citacoes[1].pagina_impressa_inicio, Some(332));
    assert_eq!(granularidade.citacoes[1].pagina_impressa_fim, Some(333));
    assert_eq!(granularidade.citacoes[1].pagina_pdf_inicio, Some(356));
    assert_eq!(granularidade.citacoes[1].pagina_pdf_fim, Some(357));

    let fitness = mapa
        .conceitos
        .iter()
        .find(|c| c.conceito == "Fitness functions")
        .expect("conceito Fitness functions");
    assert_eq!(fitness.citacoes[0].pagina_pdf_inicio, Some(110));
    assert_eq!(fitness.citacoes[0].pagina_pdf_fim, Some(118));

    assert!(mapa
        .proximo_passo
        .as_deref()
        .unwrap_or_default()
        .contains("Peça um relatório"));
}

#[test]
fn mapa_offset_variantes_e_campos_extras() {
    let md_mais = "# Mapa\n\nA página do PDF é a página impressa + 24.\n";
    assert_eq!(parse_mapa(md_mais).offset_pdf, Some(24));

    let md_menos = "# Mapa\n\nA página do PDF é a página impressa - 3.\n";
    assert_eq!(parse_mapa(md_menos).offset_pdf, Some(-3));

    let md_zero = "# Mapa\n\nAqui o deslocamento zero vale para tudo.\n";
    assert_eq!(parse_mapa(md_zero).offset_pdf, Some(0));

    let md_ausente = "# Mapa\n\nSem informação de deslocamento.\n";
    assert_eq!(parse_mapa(md_ausente).offset_pdf, None);

    let md = r#"# Mapa do livro — Livro Sintético

A página do PDF é a página impressa - 3.

## 1. Tese central

Tese sintética.

## 3. Classificação dos capítulos

### Parte A

| Cap. | Título | Páginas | Classe | Por quê | Arquivo | Status |
|---|---|---|---|---|---|---|
| 1 | Início | 4–10 | 🔴 | essencial | 01-inicio.md | Pronto |
| 2 | Meio | 11 | 🟡 | resumo | | Pendente |
| 3 | Fim | 12–13 | ⚪ | referência | 03-fim.md | |

## 5. Índice de conceitos

| Conceito | Cap. | Páginas |
|---|---|---|
| Alfa | 1, 3 | 1–2, 12 |
"#;

    let mapa = parse_mapa(md);
    assert_eq!(mapa.offset_pdf, Some(-3));
    assert_eq!(mapa.tese_central, "Tese sintética.");
    assert_eq!(mapa.capitulos.len(), 3);

    let cap1 = capitulo(&mapa, 1);
    assert_eq!(cap1.titulo, "Início");
    assert_eq!(cap1.prioridade, Prioridade::LerNoOriginal);
    assert_eq!((cap1.paginas_inicio, cap1.paginas_fim), (4, 10));
    assert_eq!(cap1.justificativa, "essencial");
    assert_eq!(cap1.arquivo.as_deref(), Some("01-inicio.md"));
    assert_eq!(cap1.status.as_deref(), Some("Pronto"));
    assert_eq!(cap1.secao.as_deref(), Some("Parte A"));

    let cap2 = capitulo(&mapa, 2);
    assert_eq!(cap2.prioridade, Prioridade::SoRelatorio);
    assert_eq!((cap2.paginas_inicio, cap2.paginas_fim), (11, 11));
    assert_eq!(cap2.arquivo, None);
    assert_eq!(cap2.status.as_deref(), Some("Pendente"));

    let cap3 = capitulo(&mapa, 3);
    assert_eq!(cap3.prioridade, Prioridade::Referencia);
    assert_eq!(cap3.arquivo.as_deref(), Some("03-fim.md"));
    assert_eq!(cap3.status, None);

    let alfa = mapa
        .conceitos
        .iter()
        .find(|c| c.conceito == "Alfa")
        .expect("conceito Alfa");
    assert_eq!(alfa.citacoes.len(), 2);
    assert_eq!(alfa.citacoes[0].pagina_impressa_inicio, Some(1));
    assert_eq!(alfa.citacoes[0].pagina_pdf_inicio, None);
    assert_eq!(alfa.citacoes[0].pagina_pdf_fim, None);
    assert_eq!(alfa.citacoes[1].pagina_impressa_inicio, Some(12));
    assert_eq!(alfa.citacoes[1].pagina_pdf_inicio, Some(9));
    assert_eq!(alfa.citacoes[1].pagina_pdf_fim, Some(9));
}

#[test]
fn citacoes_inline_e_offset() {
    let texto = "Veja p. 30–33, p. 47, PDF 54–57 e PDF 54.";
    let sem_offset = extrair_citacoes(texto, None);
    assert_eq!(sem_offset.len(), 4);

    assert_eq!(sem_offset[0].texto_original, "p. 30–33");
    assert_eq!(sem_offset[0].pagina_impressa_inicio, Some(30));
    assert_eq!(sem_offset[0].pagina_impressa_fim, Some(33));
    assert_eq!(sem_offset[0].pagina_pdf_inicio, None);
    assert_eq!(sem_offset[0].pagina_pdf_fim, None);
    assert!(!sem_offset[0].explicita_pdf);

    assert_eq!(sem_offset[1].texto_original, "p. 47");
    assert_eq!(sem_offset[1].pagina_impressa_inicio, Some(47));
    assert_eq!(sem_offset[1].pagina_impressa_fim, Some(47));
    assert_eq!(sem_offset[1].pagina_pdf_inicio, None);

    assert_eq!(sem_offset[2].texto_original, "PDF 54–57");
    assert_eq!(sem_offset[2].pagina_impressa_inicio, None);
    assert_eq!(sem_offset[2].pagina_pdf_inicio, Some(54));
    assert_eq!(sem_offset[2].pagina_pdf_fim, Some(57));
    assert!(sem_offset[2].explicita_pdf);

    assert_eq!(sem_offset[3].texto_original, "PDF 54");
    assert_eq!(sem_offset[3].pagina_pdf_inicio, Some(54));
    assert_eq!(sem_offset[3].pagina_pdf_fim, Some(54));
    assert!(sem_offset[3].explicita_pdf);

    let com_offset = extrair_citacoes(texto, Some(14));
    assert_eq!(com_offset[0].pagina_impressa_inicio, Some(30));
    assert_eq!(com_offset[0].pagina_pdf_inicio, Some(44));
    assert_eq!(com_offset[0].pagina_pdf_fim, Some(47));
    assert_eq!(com_offset[1].pagina_pdf_inicio, Some(61));
    assert_eq!(com_offset[1].pagina_pdf_fim, Some(61));
    assert_eq!(com_offset[2].pagina_pdf_inicio, Some(54));
    assert_eq!(com_offset[2].pagina_pdf_fim, Some(57));
    assert_eq!(com_offset[3].pagina_pdf_inicio, Some(54));

    let variantes = extrair_citacoes("p. 30-33 e p. 40—42", Some(0));
    assert_eq!(variantes.len(), 2);
    assert_eq!(variantes[0].pagina_impressa_inicio, Some(30));
    assert_eq!(variantes[0].pagina_impressa_fim, Some(33));
    assert_eq!(variantes[0].pagina_pdf_inicio, Some(30));
    assert_eq!(variantes[1].pagina_impressa_inicio, Some(40));
    assert_eq!(variantes[1].pagina_impressa_fim, Some(42));

    assert!(extrair_citacoes("cap. 6 e cap. 21 não são citações de página", None).is_empty());
}

#[test]
fn citacoes_tabela_multiplas() {
    assert!(eh_coluna_paginas("Páginas"));
    assert!(eh_coluna_paginas("Páginas do capítulo"));
    assert!(!eh_coluna_paginas("Ritmo"));

    let citacoes = extrair_citacoes_tabela("6–8, 487–496", Some(24));
    assert_eq!(citacoes.len(), 2);
    assert_eq!(citacoes[0].texto_original, "6–8");
    assert_eq!(citacoes[0].pagina_impressa_inicio, Some(6));
    assert_eq!(citacoes[0].pagina_impressa_fim, Some(8));
    assert_eq!(citacoes[0].pagina_pdf_inicio, Some(30));
    assert_eq!(citacoes[0].pagina_pdf_fim, Some(32));
    assert_eq!(citacoes[1].texto_original, "487–496");
    assert_eq!(citacoes[1].pagina_pdf_inicio, Some(511));
    assert_eq!(citacoes[1].pagina_pdf_fim, Some(520));

    let sem_offset = extrair_citacoes_tabela("30–33", None);
    assert_eq!(sem_offset.len(), 1);
    assert_eq!(sem_offset[0].pagina_impressa_inicio, Some(30));
    assert_eq!(sem_offset[0].pagina_impressa_fim, Some(33));
    assert_eq!(sem_offset[0].pagina_pdf_inicio, None);
    assert_eq!(sem_offset[0].pagina_pdf_fim, None);
    assert!(!sem_offset[0].explicita_pdf);

    let multiplas = extrair_citacoes_tabela("213, 332–333", Some(24));
    assert_eq!(multiplas.len(), 2);
    assert_eq!(multiplas[0].pagina_impressa_inicio, Some(213));
    assert_eq!(multiplas[0].pagina_impressa_fim, Some(213));
    assert_eq!(multiplas[1].pagina_impressa_inicio, Some(332));
    assert_eq!(multiplas[1].pagina_impressa_fim, Some(333));

    let negrito = extrair_citacoes_tabela("**17–20**", Some(14));
    assert_eq!(negrito.len(), 1);
    assert_eq!(negrito[0].pagina_impressa_inicio, Some(17));
    assert_eq!(negrito[0].pagina_pdf_inicio, Some(31));
    assert_eq!(negrito[0].pagina_pdf_fim, Some(34));
}

#[test]
fn citacoes_offset_negativo_sem_panico() {
    let citacoes = extrair_citacoes("p. 1–3", Some(-3));
    assert_eq!(citacoes.len(), 1);
    assert_eq!(citacoes[0].pagina_impressa_inicio, Some(1));
    assert_eq!(citacoes[0].pagina_impressa_fim, Some(3));
    assert_eq!(citacoes[0].pagina_pdf_inicio, None);
    assert_eq!(citacoes[0].pagina_pdf_fim, None);

    let parcial = extrair_citacoes("p. 1–3", Some(-2));
    assert_eq!(parcial[0].pagina_pdf_inicio, None);
    assert_eq!(parcial[0].pagina_pdf_fim, Some(1));

    let tabela = extrair_citacoes_tabela("1, 3–4", Some(-1));
    assert_eq!(tabela.len(), 2);
    assert_eq!(tabela[0].pagina_pdf_inicio, None);
    assert_eq!(tabela[1].pagina_pdf_inicio, Some(2));
    assert_eq!(tabela[1].pagina_pdf_fim, Some(3));

    let pdf_explicito = extrair_citacoes("PDF 1–3", Some(-100));
    assert_eq!(pdf_explicito[0].pagina_pdf_inicio, Some(1));
    assert_eq!(pdf_explicito[0].pagina_pdf_fim, Some(3));
}

fn achar_bloco<F: Fn(&BlocoRelatorio) -> bool>(
    relatorio: &RelatorioCapitulo,
    predicado: F,
) -> &BlocoRelatorio {
    relatorio
        .blocos
        .iter()
        .find(|bloco| predicado(bloco))
        .expect("bloco esperado não encontrado")
}

#[test]
fn relatorio_real_blocos_e_citacoes() {
    let md = ler_relatorio("02-architectural-thinking.md");
    let relatorio = parse_relatorio(&md, Some(14));

    assert_eq!(relatorio.titulo, "Cap. 2 — Architectural Thinking");
    assert_eq!(relatorio.numero, Some(2));
    assert_eq!(relatorio.prioridade, Some(Prioridade::LerNoOriginal));
    assert_eq!(relatorio.offset_pdf, Some(14));

    let heading = achar_bloco(&relatorio, |b| match b {
        BlocoRelatorio::Heading { nivel, texto, .. } => {
            *nivel == 3 && texto.contains("Arquitetura vs. design é um espectro")
        }
        _ => false,
    });
    match heading {
        BlocoRelatorio::Heading { citacoes, .. } => {
            let c = citacoes
                .iter()
                .find(|c| c.pagina_impressa_inicio == Some(17))
                .expect("citação p. 17–20 no heading");
            assert_eq!(c.pagina_impressa_fim, Some(20));
            assert_eq!(c.pagina_pdf_inicio, Some(31));
            assert_eq!(c.pagina_pdf_fim, Some(34));
            assert!(!c.explicita_pdf);
        }
        _ => unreachable!(),
    }

    let paragrafo_frozen = achar_bloco(&relatorio, |b| match b {
        BlocoRelatorio::Paragrafo { texto, citacoes } => {
            texto.contains("Frozen Caveman")
                && citacoes
                    .iter()
                    .any(|c| c.pagina_impressa_inicio == Some(24))
        }
        _ => false,
    });
    match paragrafo_frozen {
        BlocoRelatorio::Paragrafo { citacoes, .. } => {
            let c = citacoes
                .iter()
                .find(|c| c.pagina_impressa_inicio == Some(24))
                .unwrap();
            assert_eq!(c.pagina_pdf_inicio, Some(38));
            assert_eq!(c.pagina_pdf_fim, Some(38));
        }
        _ => unreachable!(),
    }

    let tabela_roteiro = achar_bloco(&relatorio, |b| match b {
        BlocoRelatorio::Tabela { cabecalho, .. } => {
            cabecalho.first().map(String::as_str) == Some("Páginas")
        }
        _ => false,
    });
    match tabela_roteiro {
        BlocoRelatorio::Tabela {
            cabecalho,
            linhas,
            citacoes,
        } => {
            assert_eq!(
                cabecalho,
                &vec!["Páginas", "O que ler com atenção", "Ritmo"]
            );
            assert_eq!(linhas.len(), 6);
            assert!(linhas[0][1].contains("três critérios"));
            assert_eq!(citacoes.len(), 6);
            assert_eq!(citacoes[0].pagina_impressa_inicio, Some(17));
            assert_eq!(citacoes[0].pagina_impressa_fim, Some(20));
            assert_eq!(citacoes[0].pagina_pdf_inicio, Some(31));
            assert_eq!(citacoes[0].pagina_pdf_fim, Some(34));
            assert_eq!(citacoes[3].pagina_impressa_inicio, Some(30));
            assert_eq!(citacoes[3].pagina_pdf_inicio, Some(44));
            assert_eq!(citacoes[5].pagina_impressa_inicio, Some(36));
            assert_eq!(citacoes[5].pagina_pdf_inicio, Some(50));
        }
        _ => unreachable!(),
    }

    let tabela_criterios = achar_bloco(&relatorio, |b| match b {
        BlocoRelatorio::Tabela { cabecalho, .. } => {
            cabecalho.first().map(String::as_str) == Some("Critério")
        }
        _ => false,
    });
    match tabela_criterios {
        BlocoRelatorio::Tabela {
            cabecalho, linhas, ..
        } => {
            assert_eq!(
                cabecalho,
                &vec!["Critério", "Mais arquitetura", "Mais design"]
            );
            assert_eq!(linhas.len(), 3);
            assert!(linhas[0][0].contains("Estratégico vs. tático"));
        }
        _ => unreachable!(),
    }

    let cabecalho_citacao = achar_bloco(&relatorio, |b| match b {
        BlocoRelatorio::Citacao { texto, citacoes } => {
            texto.contains("Essencial")
                && citacoes.iter().any(|c| {
                    c.explicita_pdf
                        && c.pagina_pdf_inicio == Some(41)
                        && c.pagina_pdf_fim == Some(60)
                })
        }
        _ => false,
    });
    match cabecalho_citacao {
        BlocoRelatorio::Citacao { citacoes, .. } => {
            assert!(citacoes.iter().any(|c| {
                !c.explicita_pdf
                    && c.pagina_impressa_inicio == Some(17)
                    && c.pagina_impressa_fim == Some(36)
                    && c.pagina_pdf_inicio == Some(31)
                    && c.pagina_pdf_fim == Some(50)
            }));
        }
        _ => unreachable!(),
    }

    let lista_expertise = achar_bloco(&relatorio, |b| match b {
        BlocoRelatorio::Lista { itens, .. } => {
            itens.iter().any(|item| item.contains("Expertise vencida"))
        }
        _ => false,
    });
    match lista_expertise {
        BlocoRelatorio::Lista { itens, .. } => {
            assert_eq!(itens.len(), 2);
            assert!(itens[0].contains("Tentar ser especialista em tudo"));
            assert!(itens[1].contains("Expertise vencida"));
        }
        _ => unreachable!(),
    }
}

#[test]
fn relatorio_real_offset_none_e_negativo() {
    let md = ler_relatorio("02-architectural-thinking.md");

    let sem_offset = parse_relatorio(&md, None);
    let heading = achar_bloco(&sem_offset, |b| match b {
        BlocoRelatorio::Heading { texto, .. } => texto.contains("exemplo do leilão"),
        _ => false,
    });
    match heading {
        BlocoRelatorio::Heading { citacoes, .. } => {
            let c = citacoes
                .iter()
                .find(|c| c.pagina_impressa_inicio == Some(30))
                .expect("citação p. 30–33");
            assert_eq!(c.pagina_impressa_fim, Some(33));
            assert_eq!(c.pagina_pdf_inicio, None);
            assert_eq!(c.pagina_pdf_fim, None);
        }
        _ => unreachable!(),
    }

    let tabela_roteiro = achar_bloco(&sem_offset, |b| match b {
        BlocoRelatorio::Tabela { cabecalho, .. } => {
            cabecalho.first().map(String::as_str) == Some("Páginas")
        }
        _ => false,
    });
    match tabela_roteiro {
        BlocoRelatorio::Tabela { citacoes, .. } => {
            assert_eq!(citacoes.len(), 6);
            assert!(citacoes.iter().all(|c| c.pagina_pdf_inicio.is_none()));
            assert!(citacoes.iter().all(|c| c.pagina_impressa_inicio.is_some()));
        }
        _ => unreachable!(),
    }

    let cabecalho_citacao = achar_bloco(&sem_offset, |b| match b {
        BlocoRelatorio::Citacao { citacoes, .. } => citacoes
            .iter()
            .any(|c| c.explicita_pdf && c.pagina_pdf_inicio == Some(41)),
        _ => false,
    });
    match cabecalho_citacao {
        BlocoRelatorio::Citacao { citacoes, .. } => {
            let pdf = citacoes.iter().find(|c| c.explicita_pdf).unwrap();
            assert_eq!(pdf.pagina_pdf_inicio, Some(41));
            assert_eq!(pdf.pagina_pdf_fim, Some(60));
            assert!(citacoes
                .iter()
                .filter(|c| !c.explicita_pdf)
                .all(|c| c.pagina_pdf_inicio.is_none()));
        }
        _ => unreachable!(),
    }

    let negativo = parse_relatorio(&md, Some(-100));
    let heading_neg = achar_bloco(&negativo, |b| match b {
        BlocoRelatorio::Heading { texto, .. } => texto.contains("espectro"),
        _ => false,
    });
    match heading_neg {
        BlocoRelatorio::Heading { citacoes, .. } => {
            assert!(citacoes
                .iter()
                .filter(|c| !c.explicita_pdf)
                .all(|c| c.pagina_pdf_inicio.is_none()));
        }
        _ => unreachable!(),
    }
}

#[test]
fn relatorio_real_perguntas_hash_e_gabarito() {
    let md = ler_relatorio("02-architectural-thinking.md");
    let relatorio = parse_relatorio(&md, Some(14));
    let segunda_parses = parse_relatorio(&md, Some(14));

    assert_eq!(relatorio.perguntas.len(), 3);
    for (i, pergunta) in relatorio.perguntas.iter().enumerate() {
        assert_eq!(pergunta.numero, i + 1);
        assert!(!pergunta.enunciado.is_empty());
        assert!(!pergunta.enunciado.contains("**"));
        assert_eq!(pergunta.enunciado, segunda_parses.perguntas[i].enunciado);
        assert_eq!(
            pergunta.hash_enunciado,
            segunda_parses.perguntas[i].hash_enunciado
        );
        assert!(!pergunta.hash_enunciado.is_empty());
        assert!(
            !pergunta.pontos_gabarito.is_empty(),
            "pergunta {i} sem pontos de gabarito"
        );
    }

    assert!(relatorio.perguntas[0]
        .enunciado
        .starts_with("Classifique no espectro arquitetura ↔ design, usando os três critérios"));
    assert!(relatorio.perguntas[1]
        .enunciado
        .starts_with("No exemplo do leilão"));
    assert!(relatorio.perguntas[2]
        .enunciado
        .starts_with("Qual é a diferença entre amplitude e expertise vencida?"));

    let gabarito1 = relatorio.perguntas[0]
        .pontos_gabarito
        .join(" ")
        .to_lowercase();
    assert!(gabarito1.contains("critério"));

    let gabarito2 = relatorio.perguntas[1]
        .pontos_gabarito
        .join(" ")
        .to_lowercase();
    assert!(gabarito2.contains("fila") || gabarito2.contains("sqs"));

    let gabarito3 = relatorio.perguntas[2]
        .pontos_gabarito
        .join(" ")
        .to_lowercase();
    assert!(gabarito3.contains("frozen") || gabarito3.contains("expertise"));
}

#[test]
fn relatorio_sintetico_blocos_citacoes_e_gabarito() {
    let md = r#"# Cap. 7 — Teste de Parsing

> 🔴 **Essencial** · p. 30–33 (PDF 54–57)

## Seção com p. 47

Veja a citação p. 47 e PDF 54–57.

| Páginas | Nota |
|---|---|
| 30–33 | faixa |
| 6–8, 487–496 | destinos múltiplos |

- item com **ênfase** e p. 30-33
- segundo item

```rust
let x = 1;
```

## Perguntas de fixação

1. O que é A? (p. 47)
   - Ponto A
   - Ponto B
2. O que é B? (PDF 54–57)
   - Ponto C
3. O que é C?

---

> **Próximo:** cap. 8.
"#;

    let com_offset = parse_relatorio(md, Some(14));
    assert_eq!(com_offset.titulo, "Cap. 7 — Teste de Parsing");
    assert_eq!(com_offset.numero, Some(7));
    assert_eq!(com_offset.prioridade, Some(Prioridade::LerNoOriginal));

    let bloco_citacao = achar_bloco(&com_offset, |b| matches!(b, BlocoRelatorio::Citacao { .. }));
    match bloco_citacao {
        BlocoRelatorio::Citacao { texto, citacoes } => {
            assert!(texto.contains("Essencial"));
            assert_eq!(citacoes.len(), 2);
            let impressa = citacoes.iter().find(|c| !c.explicita_pdf).unwrap();
            assert_eq!(impressa.pagina_impressa_inicio, Some(30));
            assert_eq!(impressa.pagina_impressa_fim, Some(33));
            assert_eq!(impressa.pagina_pdf_inicio, Some(44));
            assert_eq!(impressa.pagina_pdf_fim, Some(47));
            let pdf = citacoes.iter().find(|c| c.explicita_pdf).unwrap();
            assert_eq!(pdf.pagina_pdf_inicio, Some(54));
            assert_eq!(pdf.pagina_pdf_fim, Some(57));
            assert_eq!(pdf.pagina_impressa_inicio, None);
        }
        _ => unreachable!(),
    }

    let heading_p47 = achar_bloco(&com_offset, |b| match b {
        BlocoRelatorio::Heading { nivel, texto, .. } => *nivel == 2 && texto == "Seção com p. 47",
        _ => false,
    });
    match heading_p47 {
        BlocoRelatorio::Heading { citacoes, .. } => {
            assert_eq!(citacoes.len(), 1);
            assert_eq!(citacoes[0].pagina_impressa_inicio, Some(47));
            assert_eq!(citacoes[0].pagina_pdf_inicio, Some(61));
        }
        _ => unreachable!(),
    }

    let paragrafo_p47 = achar_bloco(&com_offset, |b| match b {
        BlocoRelatorio::Paragrafo { texto, .. } => texto.contains("Veja a citação p. 47"),
        _ => false,
    });
    match paragrafo_p47 {
        BlocoRelatorio::Paragrafo { citacoes, .. } => {
            assert_eq!(citacoes.len(), 2);
            let p47 = citacoes.iter().find(|c| !c.explicita_pdf).unwrap();
            assert_eq!(p47.pagina_pdf_inicio, Some(61));
            assert_eq!(p47.pagina_pdf_fim, Some(61));
            let pdf = citacoes.iter().find(|c| c.explicita_pdf).unwrap();
            assert_eq!(pdf.pagina_pdf_inicio, Some(54));
            assert_eq!(pdf.pagina_pdf_fim, Some(57));
        }
        _ => unreachable!(),
    }

    let tabela = achar_bloco(&com_offset, |b| match b {
        BlocoRelatorio::Tabela { cabecalho, .. } => {
            cabecalho.first().map(String::as_str) == Some("Páginas")
        }
        _ => false,
    });
    match tabela {
        BlocoRelatorio::Tabela {
            linhas, citacoes, ..
        } => {
            assert_eq!(linhas.len(), 2);
            assert_eq!(linhas[1][0], "6–8, 487–496");
            assert_eq!(citacoes.len(), 3);
            assert_eq!(citacoes[0].pagina_impressa_inicio, Some(30));
            assert_eq!(citacoes[0].pagina_pdf_inicio, Some(44));
            assert_eq!(citacoes[1].pagina_impressa_inicio, Some(6));
            assert_eq!(citacoes[1].pagina_pdf_inicio, Some(20));
            assert_eq!(citacoes[1].pagina_pdf_fim, Some(22));
            assert_eq!(citacoes[2].pagina_impressa_inicio, Some(487));
            assert_eq!(citacoes[2].pagina_pdf_inicio, Some(501));
            assert_eq!(citacoes[2].pagina_pdf_fim, Some(510));
        }
        _ => unreachable!(),
    }

    let lista = achar_bloco(&com_offset, |b| match b {
        BlocoRelatorio::Lista { itens, .. } => itens.iter().any(|i| i.contains("item com ênfase")),
        _ => false,
    });
    match lista {
        BlocoRelatorio::Lista {
            ordenada,
            itens,
            citacoes,
        } => {
            assert!(!ordenada);
            assert_eq!(itens.len(), 2);
            assert!(itens[0].contains("p. 30-33"));
            assert!(itens[0].contains("ênfase"));
            assert_eq!(citacoes.len(), 1);
            assert_eq!(citacoes[0].pagina_impressa_inicio, Some(30));
            assert_eq!(citacoes[0].pagina_pdf_inicio, Some(44));
        }
        _ => unreachable!(),
    }

    let codigo = achar_bloco(&com_offset, |b| matches!(b, BlocoRelatorio::Codigo { .. }));
    match codigo {
        BlocoRelatorio::Codigo {
            linguagem,
            conteudo,
        } => {
            assert_eq!(linguagem.as_deref(), Some("rust"));
            assert_eq!(conteudo.trim(), "let x = 1;");
        }
        _ => unreachable!(),
    }

    assert_eq!(com_offset.perguntas.len(), 3);
    let q1 = &com_offset.perguntas[0];
    assert_eq!(q1.numero, 1);
    assert_eq!(q1.enunciado, "O que é A?");
    assert_eq!(q1.pontos_gabarito, vec!["Ponto A", "Ponto B"]);
    let cit1 = q1.citacao.as_ref().expect("citação da pergunta 1");
    assert_eq!(cit1.pagina_impressa_inicio, Some(47));
    assert_eq!(cit1.pagina_impressa_fim, Some(47));
    assert_eq!(cit1.pagina_pdf_inicio, Some(61));
    assert_eq!(cit1.pagina_pdf_fim, Some(61));

    let q2 = &com_offset.perguntas[1];
    assert_eq!(q2.enunciado, "O que é B?");
    assert_eq!(q2.pontos_gabarito, vec!["Ponto C"]);
    let cit2 = q2.citacao.as_ref().expect("citação da pergunta 2");
    assert!(cit2.explicita_pdf);
    assert_eq!(cit2.pagina_impressa_inicio, None);
    assert_eq!(cit2.pagina_pdf_inicio, Some(54));
    assert_eq!(cit2.pagina_pdf_fim, Some(57));

    let q3 = &com_offset.perguntas[2];
    assert_eq!(q3.enunciado, "O que é C?");
    assert!(q3.citacao.is_none());

    let sem_offset = parse_relatorio(md, None);
    let citacao_sem =
        match achar_bloco(&sem_offset, |b| matches!(b, BlocoRelatorio::Citacao { .. })) {
            BlocoRelatorio::Citacao { citacoes, .. } => citacoes,
            _ => unreachable!(),
        };
    let impressa_sem = citacao_sem.iter().find(|c| !c.explicita_pdf).unwrap();
    assert_eq!(impressa_sem.pagina_impressa_inicio, Some(30));
    assert_eq!(impressa_sem.pagina_pdf_inicio, None);
    let pdf_sem = citacao_sem.iter().find(|c| c.explicita_pdf).unwrap();
    assert_eq!(pdf_sem.pagina_pdf_inicio, Some(54));
    assert_eq!(pdf_sem.pagina_pdf_fim, Some(57));

    let q1_sem = &sem_offset.perguntas[0];
    let cit1_sem = q1_sem.citacao.as_ref().unwrap();
    assert_eq!(cit1_sem.pagina_impressa_inicio, Some(47));
    assert_eq!(cit1_sem.pagina_pdf_inicio, None);
    let cit2_sem = sem_offset.perguntas[1].citacao.as_ref().unwrap();
    assert_eq!(cit2_sem.pagina_pdf_inicio, Some(54));
    assert_eq!(cit2_sem.pagina_pdf_fim, Some(57));

    let negativo = parse_relatorio(md, Some(-100));
    let citacao_neg = match achar_bloco(&negativo, |b| matches!(b, BlocoRelatorio::Citacao { .. }))
    {
        BlocoRelatorio::Citacao { citacoes, .. } => citacoes,
        _ => unreachable!(),
    };
    let impressa_neg = citacao_neg.iter().find(|c| !c.explicita_pdf).unwrap();
    assert_eq!(impressa_neg.pagina_pdf_inicio, None);
    assert_eq!(impressa_neg.pagina_pdf_fim, None);
}

#[test]
fn normalizacao_e_hash_do_enunciado() {
    assert_eq!(normalizar_enunciado("  Olá   MUNDO?! "), "olá mundo");
    assert_eq!(
        hash_enunciado("  Olá   MUNDO?! "),
        hash_enunciado("olá mundo")
    );
    assert_ne!(
        hash_enunciado("olá mundo"),
        hash_enunciado("olá outro mundo")
    );
    assert_eq!(hash_enunciado("olá mundo").len(), 16);
    assert!(hash_enunciado("olá mundo")
        .chars()
        .all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn captura_png_1440x900() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = dir
        .path()
        .join("subpasta")
        .join("fundo")
        .join("captura.png");

    let fundo = egui::Color32::from_rgb(0xF4, 0xF1, 0xEA);
    let destaque = egui::Color32::from_rgb(0xB8, 0x4A, 0x27);
    let texto = egui::Color32::from_rgb(0x1C, 0x19, 0x17);

    captura::capturar_para_png(&png, 1440, 900, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(ctx.screen_rect(), 0.0, fundo);
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(300.0, 200.0)),
            0.0,
            destaque,
        );
        painter.text(
            egui::pos2(100.0, 420.0),
            egui::Align2::LEFT_TOP,
            "Leitura just-in-time",
            egui::FontId::proportional(32.0),
            texto,
        );
    })
    .expect("captura deveria salvar o PNG");

    let imagem = image::open(&png)
        .expect("PNG salvo deveria abrir")
        .to_rgba8();
    assert_eq!(imagem.dimensions(), (1440, 900));

    let pixel_fundo = imagem.get_pixel(10, 10).0;
    assert_eq!(pixel_fundo, [0xF4, 0xF1, 0xEA, 0xFF]);

    let pixel_destaque = imagem.get_pixel(250, 200).0;
    assert_eq!(pixel_destaque, [0xB8, 0x4A, 0x27, 0xFF]);

    let mut pixels_fundo = 0usize;
    let mut pixels_destaque = 0usize;
    let mut pixels_texto = 0usize;

    for (x, y, pixel) in imagem.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        assert_eq!(a, 255, "pixel ({x},{y}) deveria ser opaco");
        if r == 0xF4 && g == 0xF1 && b == 0xEA {
            pixels_fundo += 1;
        }
        if r == 0xB8 && g == 0x4A && b == 0x27 {
            pixels_destaque += 1;
        }
        if (415..=480).contains(&y) && r < 100 && g < 100 && b < 100 {
            pixels_texto += 1;
        }
    }

    assert!(
        pixels_fundo > 1_000_000,
        "fundo #F4F1EA deveria cobrir a tela, achou {pixels_fundo}"
    );
    assert!(
        pixels_destaque > 50_000,
        "retângulo #B84A27 deveria estar visível, achou {pixels_destaque}"
    );
    assert!(
        pixels_texto > 100,
        "texto escuro deveria aparecer na região esperada, achou {pixels_texto}"
    );
}

#[test]
fn citacoes_pdf_explicitas_zero_nao_sao_navegaveis() {
    let zero = extrair_citacoes("PDF 0", None);
    assert_eq!(zero.len(), 1);
    assert!(zero[0].explicita_pdf);
    assert_eq!(zero[0].pagina_pdf_inicio, None);
    assert_eq!(zero[0].pagina_pdf_fim, None);

    let intervalo = extrair_citacoes("PDF 4-0", None);
    assert_eq!(intervalo.len(), 1);
    assert_eq!(intervalo[0].pagina_pdf_inicio, Some(4));
    assert_eq!(intervalo[0].pagina_pdf_fim, None);

    let com_inicio_zero = extrair_citacoes("PDF 0–5", None);
    assert_eq!(com_inicio_zero.len(), 1);
    assert_eq!(com_inicio_zero[0].pagina_pdf_inicio, None);
    assert_eq!(com_inicio_zero[0].pagina_pdf_fim, Some(5));

    for citacao in zero
        .iter()
        .chain(intervalo.iter())
        .chain(com_inicio_zero.iter())
    {
        assert_ne!(citacao.pagina_pdf_inicio, Some(0));
        assert_ne!(citacao.pagina_pdf_fim, Some(0));
    }
}

#[test]
fn mapa_aceita_tabelas_sem_barras_externas() {
    let md = r#"# Mapa do livro — Sem Barras

A página do PDF é a página impressa + 2.

## 3. Classificação dos capítulos

Cap. | Titulo | Paginas | Classe
--- | --- | --- | ---
1 | Inicio | 4-10 | vermelho
2 | Meio | 11 | 🟡

## 5. Índice de conceitos

Conceito | Cap. | Paginas
--- | --- | ---
Alfa | 1, 2 | 6-8, 12-13
"#;

    let mapa = parse_mapa(md);
    assert_eq!(mapa.offset_pdf, Some(2));
    assert_eq!(mapa.capitulos.len(), 2);

    let cap1 = capitulo(&mapa, 1);
    assert_eq!(cap1.titulo, "Inicio");
    assert_eq!((cap1.paginas_inicio, cap1.paginas_fim), (4, 10));
    assert_eq!(cap1.prioridade, Prioridade::LerNoOriginal);

    let cap2 = capitulo(&mapa, 2);
    assert_eq!(cap2.titulo, "Meio");
    assert_eq!(cap2.prioridade, Prioridade::SoRelatorio);

    assert_eq!(mapa.conceitos.len(), 1);
    let alfa = &mapa.conceitos[0];
    assert_eq!(alfa.conceito, "Alfa");
    assert_eq!(alfa.capitulos, vec!["1", "2"]);
    assert_eq!(alfa.citacoes.len(), 2);
    assert_eq!(alfa.citacoes[0].pagina_impressa_inicio, Some(6));
    assert_eq!(alfa.citacoes[0].pagina_pdf_inicio, Some(8));
    assert_eq!(alfa.citacoes[0].pagina_pdf_fim, Some(10));
    assert_eq!(alfa.citacoes[1].pagina_pdf_inicio, Some(14));
    assert_eq!(alfa.citacoes[1].pagina_pdf_fim, Some(15));
}

#[test]
fn relatorio_blockquote_com_lista_nao_quebra_item_externo() {
    let md = r#"# Cap. 9 — Lista e Citacao

- Antes
  > - Citado

  Depois

## Perguntas de fixação

1. Pergunta?
"#;

    let relatorio = parse_relatorio(md, None);
    let lista = relatorio
        .blocos
        .iter()
        .find_map(|bloco| match bloco {
            BlocoRelatorio::Lista { itens, .. } => Some(itens),
            _ => None,
        })
        .expect("lista externa deveria existir");
    assert!(
        lista
            .iter()
            .any(|item| item.contains("Antes") && item.contains("Depois")),
        "item externo perdeu o texto depois do blockquote: {lista:?}"
    );

    let citacao = relatorio.blocos.iter().find_map(|bloco| match bloco {
        BlocoRelatorio::Citacao { texto, .. } => Some(texto),
        _ => None,
    });
    assert!(
        citacao.map(String::as_str).unwrap_or("").contains("Citado"),
        "blockquote deveria preservar o texto citado"
    );
}

#[test]
fn relatorio_ignora_perguntas_em_bloco_codigo_backtick() {
    let md = r#"# Cap. 10 — Exemplo

```markdown
## Perguntas de fixação

1. Pergunta falsa? (p. 47)
   - Ponto falso
```
"#;

    let relatorio = parse_relatorio(md, Some(14));
    assert!(
        relatorio.perguntas.is_empty(),
        "heading dentro de bloco ``` não pode abrir a seção de fixação"
    );
}

#[test]
fn relatorio_ignora_perguntas_em_bloco_codigo_til() {
    let md = r#"# Cap. 11 — Exemplo

~~~markdown
## Perguntas de fixação

1. Pergunta falsa? (p. 48)
   - Ponto falso
~~~
"#;

    let relatorio = parse_relatorio(md, Some(14));
    assert!(
        relatorio.perguntas.is_empty(),
        "heading dentro de bloco ~~~ não pode abrir a seção de fixação"
    );
}

#[test]
fn relatorio_encontra_perguntas_reais_depois_de_bloco_codigo() {
    let md = r#"# Cap. 12 — Exemplo

```markdown
## Perguntas de fixação

1. Pergunta falsa? (p. 47)
```

## Perguntas de fixação

1. Pergunta verdadeira? (p. 50)
   - Ponto verdadeiro
"#;

    let relatorio = parse_relatorio(md, Some(14));
    assert_eq!(relatorio.perguntas.len(), 1);
    assert_eq!(relatorio.perguntas[0].enunciado, "Pergunta verdadeira?");
    assert_eq!(
        relatorio.perguntas[0].pontos_gabarito,
        vec!["Ponto verdadeiro"]
    );
}

#[test]
fn relatorio_pergunta_preserva_citacoes_internas_e_nao_colide_hash() {
    let md = r#"# Cap. 13 — Referencias

## Perguntas de fixação

1. Compare p. 40 com p. 50
2. Compare p. 60 com p. 70
"#;

    let relatorio = parse_relatorio(md, None);
    assert_eq!(relatorio.perguntas.len(), 2);
    let q1 = &relatorio.perguntas[0];
    let q2 = &relatorio.perguntas[1];
    assert!(
        q1.enunciado.contains("p. 40"),
        "referência interna da pergunta foi apagada: {:?}",
        q1.enunciado
    );
    assert!(
        q2.enunciado.contains("p. 60"),
        "referência interna da pergunta foi apagada: {:?}",
        q2.enunciado
    );
    assert_ne!(q1.enunciado, q2.enunciado);
    assert_ne!(q1.hash_enunciado, q2.hash_enunciado);
}

#[test]
fn relatorio_pergunta_escolhe_citacao_navegavel_quando_offset_none() {
    let md = r#"# Cap. 14 — Multiplas Citacoes

## Perguntas de fixação

1. O que muda? (p. 47, PDF 54)
2. Sem PDF? (p. 47, p. 50)
"#;

    let sem_offset = parse_relatorio(md, None);
    assert_eq!(sem_offset.perguntas.len(), 2);

    let q1 = &sem_offset.perguntas[0];
    assert_eq!(q1.enunciado, "O que muda?");
    let cit1 = q1.citacao.as_ref().expect("pergunta 1 deveria ter citação");
    assert!(cit1.explicita_pdf);
    assert_eq!(cit1.pagina_pdf_inicio, Some(54));
    assert_eq!(cit1.pagina_impressa_inicio, None);

    let q2 = &sem_offset.perguntas[1];
    assert_eq!(q2.enunciado, "Sem PDF?");
    let cit2 = q2.citacao.as_ref().expect("pergunta 2 deveria ter citação");
    assert_eq!(cit2.pagina_impressa_inicio, Some(47));
    assert_eq!(cit2.pagina_pdf_inicio, None);

    let com_offset = parse_relatorio(md, Some(14));
    let cit1_offset = com_offset.perguntas[0]
        .citacao
        .as_ref()
        .expect("pergunta 1 com offset deveria ter citação");
    assert!(!cit1_offset.explicita_pdf);
    assert_eq!(cit1_offset.pagina_impressa_inicio, Some(47));
    assert_eq!(cit1_offset.pagina_pdf_inicio, Some(61));
}

#[test]
fn captura_regra_top_left_nao_duplica_alfa_na_diagonal() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = dir.path().join("diagonal.png");
    let cor = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 128);

    captura::capturar_para_png(&png, 32, 32, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let mut mesh = egui::Mesh {
            texture_id: egui::TextureId::User(42),
            ..Default::default()
        };
        let uv = egui::pos2(0.0, 0.0);
        for pos in [
            egui::pos2(10.0, 10.0),
            egui::pos2(14.0, 10.0),
            egui::pos2(10.0, 14.0),
            egui::pos2(14.0, 14.0),
        ] {
            mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv,
                color: cor,
            });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 2, 1, 3]);
        painter.add(egui::Shape::mesh(mesh));
    })
    .expect("captura");

    let imagem = image::open(&png).expect("abrir png").to_rgba8();
    assert_eq!(imagem.dimensions(), (32, 32));
    for y in 10..14 {
        for x in 10..14 {
            let alpha = imagem.get_pixel(x, y).0[3];
            assert_eq!(
                alpha, 128,
                "pixel ({x},{y}) deveria ser pintado por exatamente um triângulo"
            );
        }
    }
    assert_eq!(imagem.get_pixel(9, 9).0[3], 0);
    assert_eq!(imagem.get_pixel(14, 14).0[3], 0);
}

#[test]
fn captura_respeita_filtro_nearest_da_textura() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = dir.path().join("nearest.png");
    let texels = [255u8, 0, 0, 255, 0, 0, 255, 255];

    captura::capturar_para_png(&png, 32, 32, |ctx| {
        let imagem = egui::ColorImage::from_rgba_unmultiplied([2, 1], &texels);
        let textura = ctx.load_texture("faixa", imagem, egui::TextureOptions::NEAREST);
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.image(
            textura.id(),
            egui::Rect::from_min_size(egui::pos2(8.0, 8.0), egui::vec2(4.0, 1.0)),
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    })
    .expect("captura");

    let imagem = image::open(&png).expect("abrir png").to_rgba8();
    assert_eq!(imagem.dimensions(), (32, 32));
    assert_eq!(imagem.get_pixel(8, 8).0, [255, 0, 0, 255]);
    assert_eq!(imagem.get_pixel(9, 8).0, [255, 0, 0, 255]);
    assert_eq!(imagem.get_pixel(10, 8).0, [0, 0, 255, 255]);
    assert_eq!(imagem.get_pixel(11, 8).0, [0, 0, 255, 255]);
}

#[test]
fn captura_clipes_adjacentes_use_intervalo_semi_aberto() {
    let dir = tempfile::tempdir().expect("tempdir");
    let png = dir.path().join("clipes.png");
    let cor = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 128);

    captura::capturar_para_png(&png, 32, 32, |ctx| {
        let base = ctx.layer_painter(egui::LayerId::background());
        let esquerdo = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(10.5, 32.0));
        let direito = egui::Rect::from_min_max(egui::pos2(10.5, 0.0), egui::pos2(32.0, 32.0));
        let forma = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(20.0, 10.0));
        base.with_clip_rect(esquerdo).rect_filled(forma, 0.0, cor);
        base.with_clip_rect(direito).rect_filled(forma, 0.0, cor);
    })
    .expect("captura");

    let imagem = image::open(&png).expect("abrir png").to_rgba8();
    assert_eq!(imagem.dimensions(), (32, 32));
    assert_eq!(imagem.get_pixel(5, 2).0[3], 128);
    assert_eq!(
        imagem.get_pixel(10, 2).0[3],
        128,
        "pixel com centro em x=10.5 deveria ser pintado por um único clipe"
    );
    assert_eq!(imagem.get_pixel(11, 2).0[3], 128);
    assert_eq!(imagem.get_pixel(20, 2).0[3], 0);
}
