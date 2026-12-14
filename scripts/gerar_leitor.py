"""Gera leitor.html, o leitor de todos os mapas e relatórios do projeto.

Uso: python scripts/gerar_leitor.py

Descobre sozinho cada livro em relatorios/<livro>/ e monta um único HTML,
sem dependências externas, que abre direto no navegador (inclusive no
celular). Rode de novo sempre que criar ou alterar um .md.

Convenções esperadas em cada pasta de livro:
  objetivo.md     título do livro no primeiro "# " e objetivo de aprendizado
  00-mapa.md      o mapa do livro
  NN-*.md         um relatório por capítulo (NN = número com 2 dígitos)
Outros .md da pasta entram no fim, em ordem alfabética.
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
    return {"id": pasta.name, "titulo": nome, "docs": docs}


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
