"""Gera leitor.html, o leitor de todos os mapas e relatórios do projeto.

Uso: python scripts/gerar_leitor.py

Descobre sozinho cada livro em relatorios/<livro>/ e monta um único HTML,
sem dependências externas, que abre direto no navegador (inclusive no
celular). Rode de novo sempre que criar ou alterar um .md.

Convenções esperadas em cada pasta de livro:
  objetivo.md     título do livro no primeiro "# ", objetivo de aprendizado e o
                  caminho do PDF entre crases (`livros/<slug>.pdf`)
  00-mapa.md      o mapa do livro, com o deslocamento entre página impressa e
                  página do PDF: "página impressa + N", "página impressa - N"
                  ou "deslocamento zero"
  NN-*.md         um relatório por capítulo (NN = número com 2 dígitos)
Outros .md da pasta entram no fim, em ordem alfabética.

O leitor.html abre o PDF original ao lado do relatório. O total de páginas vem
da contagem de form feeds ("\f") no .txt de mesmo nome do PDF, se existir.
"""
import json
import re
from datetime import datetime
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
TEMPLATE = RAIZ / "leitor" / "template.html"
SAIDA = RAIZ / "leitor.html"
CLASSES = ("🔴", "🟡", "⚪")


def titulo(md: str, padrao: str) -> str:
    m = re.search(r"^#\s+(.+)$", md, re.M)
    return m.group(1).strip() if m else padrao


def classe(md: str) -> str:
    """Classe do capítulo, lida no cabeçalho (primeiros 400 caracteres)."""
    inicio = md[:400]
    achadas = [(inicio.find(c), c) for c in CLASSES if c in inicio]
    return min(achadas)[1] if achadas else ""


def doc(caminho: Path, tipo: str, padrao: str | None = None) -> dict:
    md = caminho.read_text(encoding="utf-8")
    return {
        "id": caminho.stem,
        "arquivo": caminho.name,
        "caminho": caminho.relative_to(RAIZ).as_posix(),
        "titulo": titulo(md, padrao or caminho.stem) if padrao is None else padrao,
        "tipo": tipo,
        "classe": classe(md) if tipo == "capitulo" else "",
        "md": md,
    }


def pdf(pasta: Path) -> dict | None:
    """PDF original do livro, lido das convenções da pasta.

    Caminho em objetivo.md, entre crases (`livros/<slug>.pdf`).
    Deslocamento em 00-mapa.md: "impressa + N" => +N, "impressa - N" => -N
    ou "deslocamento zero" => 0. Sem deslocamento confiável, devolve None.
    Total = número de form feeds no .txt de mesmo nome, se existir.
    """
    objetivo = pasta / "objetivo.md"
    caminho = None
    if objetivo.exists():
        m = re.search(r"`(livros/[^`]+\.pdf)`", objetivo.read_text(encoding="utf-8"))
        if m:
            caminho = m.group(1)
    if not caminho:
        return None
    if not (RAIZ / caminho).exists():
        print(f"aviso: {pasta.name}: PDF declarado não existe: {caminho}")
        return None
    mapa = pasta / "00-mapa.md"
    md = mapa.read_text(encoding="utf-8") if mapa.exists() else ""
    m = re.search(r"impressa\s*\+\s*(\d+)", md)
    if m:
        deslocamento = int(m.group(1))
    elif (m := re.search(r"impressa\s*[-−–]\s*(\d+)", md)):
        deslocamento = -int(m.group(1))
    elif re.search(r"deslocamento\s+zero", md, re.I):
        deslocamento = 0
    else:
        print(f"aviso: {pasta.name}: deslocamento não encontrado em 00-mapa.md; PDF desativado.")
        return None
    txt = (RAIZ / caminho).with_suffix(".txt")
    total = txt.read_text(encoding="utf-8").count("\f") if txt.exists() else None
    return {"caminho": caminho, "deslocamento": deslocamento, "total": total}


def livro(pasta: Path) -> dict:
    docs = []
    objetivo = pasta / "objetivo.md"
    nome = pasta.name
    if objetivo.exists():
        nome = titulo(objetivo.read_text(encoding="utf-8"), pasta.name)
        docs.append(doc(objetivo, "objetivo", "Objetivo"))
    mapa = pasta / "00-mapa.md"
    if mapa.exists():
        docs.append(doc(mapa, "mapa", "Mapa do livro"))
    usados = {objetivo, mapa}
    capitulos = sorted(p for p in pasta.glob("[0-9][0-9]-*.md") if p not in usados)
    docs += [doc(p, "capitulo") for p in capitulos]
    usados |= set(capitulos)
    docs += [doc(p, "outro") for p in sorted(pasta.glob("*.md")) if p not in usados]
    return {"id": pasta.name, "titulo": nome, "docs": docs, "pdf": pdf(pasta)}


def main() -> None:
    pastas = sorted(p for p in (RAIZ / "relatorios").iterdir() if p.is_dir())
    livros = [livro(p) for p in pastas]
    projeto = [
        doc(RAIZ / arq, "projeto", rotulo)
        for arq, rotulo in (("README.md", "Sobre o projeto"), ("CLAUDE.md", "Regras dos relatórios"))
        if (RAIZ / arq).exists()
    ]
    dados = {
        "gerado": datetime.now().strftime("%d/%m/%Y %H:%M"),
        "livros": livros,
        "projeto": projeto,
    }
    js = json.dumps(dados, ensure_ascii=False).replace("</", "<\\/")
    html = TEMPLATE.read_text(encoding="utf-8").replace("__DADOS__", js, 1)
    SAIDA.write_text(html, encoding="utf-8")
    total = sum(len(l["docs"]) for l in livros)
    print(f"leitor.html gerado: {len(livros)} livro(s), {total} documento(s).")


if __name__ == "__main__":
    main()
