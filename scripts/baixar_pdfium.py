"""Baixa e instala o PDFium 7543 para páginas reais do PDF.

Uso: python scripts/baixar_pdfium.py

Baixa o pacote oficial pdfium-binaries para Windows AMD64, confere os hashes
SHA-256 do arquivo e da DLL, e grava em assets/pdfium/:
  pdfium.dll
  LICENSE-pdfium.txt
  LICENSE-pacote.txt

Se a DLL de destino já tiver o hash esperado, não baixa nada.
Rode uma vez por cópia do repositório; assets/pdfium/ fica fora do git.
"""
import hashlib
import io
import os
import platform
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path

URL_PACOTE = "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7543/pdfium-win-x64.tgz"
SHA256_PACOTE = "0b08b606792a6cc593426efdefc6622611bce446d9e0270743846956ea1554ca"
SHA256_DLL = "6b963c2be9cacbaa0c0c7f4bf6d20d2fd16729ebdaa9989978b0f7b119c1c1cb"
TIMEOUT_SEGUNDOS = 60
LIMITE_PACOTE = 10 * 1024 * 1024

RAIZ = Path(__file__).resolve().parent.parent
PASTA_DESTINO = RAIZ / "assets" / "pdfium"
CAMINHO_DLL = PASTA_DESTINO / "pdfium.dll"
CAMINHO_LICENCA_PDFIUM = PASTA_DESTINO / "LICENSE-pdfium.txt"
CAMINHO_LICENCA_PACOTE = PASTA_DESTINO / "LICENSE-pacote.txt"

MEMBRO_DLL = "bin/pdfium.dll"
MEMBRO_LICENCA_PDFIUM = "licenses/pdfium.txt"
MEMBRO_LICENCA_PACOTE = "LICENSE"


class ErroDownload(Exception):
    """Erro que deve ser mostrado no stderr com saída 1."""


def sha256(conteudo: bytes) -> str:
    return hashlib.sha256(conteudo).hexdigest().lower()


def verificar_plataforma() -> None:
    if sys.platform != "win32":
        raise ErroDownload(
            "este script só funciona no Windows AMD64 "
            f"(sistema detectado: {sys.platform})"
        )
    maquina = platform.machine().lower()
    if maquina not in ("amd64", "x86_64"):
        raise ErroDownload(
            "este script só funciona no Windows AMD64 "
            f"(arquitetura detectada: {platform.machine()})"
        )


def dll_ja_instalada() -> bool:
    if not CAMINHO_DLL.is_file():
        return False
    return sha256(CAMINHO_DLL.read_bytes()) == SHA256_DLL


def baixar_pacote() -> bytes:
    requisicao = urllib.request.Request(
        URL_PACOTE,
        headers={"User-Agent": "leitura-just-in-time-baixar-pdfium/1.0"},
    )
    try:
        with urllib.request.urlopen(requisicao, timeout=TIMEOUT_SEGUNDOS) as resposta:
            return resposta.read(LIMITE_PACOTE)
    except Exception as erro:
        raise ErroDownload(f"falha ao baixar o pacote do PDFium: {erro}") from erro


def nome_normalizado(nome: str) -> str:
    nome = nome.replace("\\", "/")
    while nome.startswith("./"):
        nome = nome[2:]
    return nome


def ler_membro(tar: tarfile.TarFile, nome_procurado: str) -> bytes:
    for membro in tar.getmembers():
        if nome_normalizado(membro.name) != nome_procurado or not membro.isfile():
            continue
        arquivo = tar.extractfile(membro)
        if arquivo is None:
            break
        with arquivo:
            return arquivo.read()
    raise ErroDownload(f"membro {nome_procurado} não encontrado no pacote PDFium")


def gravar_temporario(destino: Path, conteudo: bytes) -> Path:
    descritor, nome = tempfile.mkstemp(
        prefix=f".{destino.name}.",
        suffix=".tmp",
        dir=str(destino.parent),
    )
    caminho = Path(nome)
    try:
        with os.fdopen(descritor, "wb") as arquivo:
            arquivo.write(conteudo)
            arquivo.flush()
            os.fsync(arquivo.fileno())
    except BaseException:
        try:
            caminho.unlink()
        except OSError:
            pass
        raise
    return caminho


def gravar_arquivos(arquivos: list[tuple[Path, bytes]]) -> None:
    PASTA_DESTINO.mkdir(parents=True, exist_ok=True)
    temporarios: list[tuple[Path, Path]] = []
    try:
        for destino, conteudo in arquivos:
            temporario = gravar_temporario(destino, conteudo)
            temporarios.append((temporario, destino))
        for temporario, destino in temporarios:
            os.replace(temporario, destino)
        temporarios.clear()
    finally:
        for temporario, _ in temporarios:
            try:
                temporario.unlink()
            except OSError:
                pass


def executar() -> int:
    verificar_plataforma()

    if dll_ja_instalada():
        print("PDFium já está instalado com o hash esperado em assets/pdfium/pdfium.dll; nada a baixar.")
        return 0

    pacote = baixar_pacote()
    hash_pacote = sha256(pacote)
    if hash_pacote != SHA256_PACOTE:
        raise ErroDownload(
            "SHA-256 do pacote PDFium não confere: "
            f"esperado {SHA256_PACOTE}, obtido {hash_pacote}"
        )

    try:
        with tarfile.open(fileobj=io.BytesIO(pacote), mode="r:gz") as tar:
            dll = ler_membro(tar, MEMBRO_DLL)
            licenca_pdfium = ler_membro(tar, MEMBRO_LICENCA_PDFIUM)
            licenca_pacote = ler_membro(tar, MEMBRO_LICENCA_PACOTE)
    except tarfile.TarError as erro:
        raise ErroDownload(f"pacote PDFium inválido: {erro}") from erro

    hash_dll = sha256(dll)
    if hash_dll != SHA256_DLL:
        raise ErroDownload(
            "SHA-256 da DLL PDFium não confere: "
            f"esperado {SHA256_DLL}, obtido {hash_dll}"
        )

    gravar_arquivos(
        [
            # A DLL vem primeiro: se estiver em uso, a troca falha antes de mudar o resto.
            (CAMINHO_DLL, dll),
            (CAMINHO_LICENCA_PDFIUM, licenca_pdfium),
            (CAMINHO_LICENCA_PACOTE, licenca_pacote),
        ]
    )
    print("PDFium instalado em assets/pdfium/pdfium.dll.")
    return 0


def main() -> int:
    try:
        return executar()
    except KeyboardInterrupt:
        print("erro: download do PDFium interrompido", file=sys.stderr)
        return 1
    except Exception as erro:
        print(f"erro: {erro}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
