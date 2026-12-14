"""Aponta trechos de um relatório copiados literalmente do livro.

Uso: python scripts/verificar_trechos.py <relatorio.md> <livro.txt> [--n 10]

Compara sequências de N palavras seguidas (padrão: 10). Toda sequência do
relatório que também aparece no texto do livro é listada. Sai com código 1
se encontrar alguma, 0 se não.
"""
import re
import sys
import unicodedata


def palavras(texto: str) -> list[str]:
    texto = unicodedata.normalize("NFKC", texto).lower()
    texto = texto.replace("‐", "-").replace("‑", "-")
    # junta palavras quebradas por hifenização de linha no PDF ("com‐ monly")
    texto = re.sub(r"[‐-]\s+", "", texto)
    return re.findall(r"[\w']+", texto)


def main() -> int:
    args = sys.argv[1:]
    n = 10
    if "--n" in args:
        i = args.index("--n")
        n = int(args[i + 1])
        del args[i : i + 2]
    if len(args) != 2:
        print(__doc__)
        return 2
    relatorio, livro = args
    rel = palavras(open(relatorio, encoding="utf-8").read())
    liv = palavras(open(livro, encoding="utf-8").read())
    ngramas = {tuple(liv[i : i + n]) for i in range(len(liv) - n + 1)}

    trechos = []
    i = 0
    while i <= len(rel) - n:
        if tuple(rel[i : i + n]) in ngramas:
            j = i + n
            while j < len(rel) and tuple(rel[j - n + 1 : j + 1]) in ngramas:
                j += 1
            trechos.append(" ".join(rel[i:j]))
            i = j
        else:
            i += 1

    if not trechos:
        print(f"OK: nenhum trecho de {n}+ palavras igual ao livro.")
        return 0
    print(f"{len(trechos)} trecho(s) de {n}+ palavras iguais ao livro:")
    for t in trechos:
        print(f"- ({len(t.split())} palavras) {t}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
