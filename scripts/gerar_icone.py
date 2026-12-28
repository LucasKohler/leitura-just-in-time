"""Desenha o ícone do app e grava em assets/icone/.

icone.png é o ícone da janela e icone.res vai embutido no executável (build.rs).

Uso: python scripts/gerar_icone.py
"""
import math
import struct
import zlib
from pathlib import Path

DESTINO = Path(__file__).resolve().parent.parent / "assets" / "icone"
TAMANHOS = (16, 24, 32, 48, 64, 128, 256)

FUNDO = (0xB8, 0x4A, 0x27)
PAPEL = (0xFA, 0xF8, 0xF5)
MARCA = (0xF2, 0xB8, 0x3B)
RAIO = 52

RT_ICON = 3
RT_GROUP_ICON = 14


def no_fundo(x, y):
    dx = max(RAIO - x, x - (256 - RAIO), 0)
    dy = max(RAIO - y, y - (256 - RAIO), 0)
    return dx * dx + dy * dy <= RAIO * RAIO


def cor(x, y, vao):
    """Cor no ponto (x, y) do desenho de 256x256, ou None fora do ícone."""
    if not no_fundo(x, y):
        return None
    distancia = abs(x - 128)
    if vao <= distancia <= 92:
        t = (92 - distancia) / (92 - vao)
        topo = 72 - 14 * math.sin(math.pi * t) + 14 * t
        if topo <= y <= topo + 106:
            marcado = x > 128 and 24 <= distancia <= 76 and 42 <= y - topo <= 64
            return MARCA if marcado else PAPEL
    return FUNDO


def desenhar(lado):
    """Pixels RGBA, linha a linha, com suavização por amostragem."""
    amostras = 4 if lado >= 128 else 8
    # O vão entre as páginas ocupa sempre pelo menos dois pixels inteiros.
    vao = max(5, 256 / lado)
    pixels = bytearray()
    for py in range(lado):
        for px in range(lado):
            soma = [0, 0, 0]
            dentro = 0
            for sy in range(amostras):
                y = (py + (sy + 0.5) / amostras) * 256 / lado
                for sx in range(amostras):
                    c = cor((px + (sx + 0.5) / amostras) * 256 / lado, y, vao)
                    if c:
                        dentro += 1
                        for i in range(3):
                            soma[i] += c[i]
            n = max(dentro, 1)
            pixels += bytes(round(s / n) for s in soma)
            pixels.append(round(255 * dentro / amostras**2))
    return bytes(pixels)


def png(lado, rgba):
    def bloco(tipo, dados):
        return (
            struct.pack(">I", len(dados))
            + tipo
            + dados
            + struct.pack(">I", zlib.crc32(tipo + dados))
        )

    linhas = b"".join(b"\0" + rgba[i : i + lado * 4] for i in range(0, len(rgba), lado * 4))
    return (
        b"\x89PNG\r\n\x1a\n"
        + bloco(b"IHDR", struct.pack(">IIBBBBB", lado, lado, 8, 6, 0, 0, 0))
        + bloco(b"IDAT", zlib.compress(linhas, 9))
        + bloco(b"IEND", b"")
    )


def bmp(lado, rgba):
    """Imagem BMP de 32 bits para ícone: linhas de baixo para cima, em BGRA."""
    cabecalho = struct.pack("<IiiHHIIiiII", 40, lado, lado * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    corpo = bytearray()
    for linha in reversed(range(lado)):
        for i in range(linha * lado * 4, (linha + 1) * lado * 4, 4):
            r, g, b, a = rgba[i : i + 4]
            corpo += bytes((b, g, r, a))
    mascara = bytes(((lado + 31) // 32) * 4 * lado)
    return cabecalho + bytes(corpo) + mascara


def recurso(tipo, nome, dados):
    """Um recurso do .res, alinhado em 4 bytes."""
    cabecalho = struct.pack(
        "<IIHHHHIHHII", len(dados), 32, 0xFFFF, tipo, 0xFFFF, nome, 0, 0x1010, 0, 0, 0
    )
    return cabecalho + dados + bytes(-len(dados) % 4)


def res(imagens):
    icones = b""
    grupo = struct.pack("<HHH", 0, 1, len(imagens))
    for numero, (lado, imagem) in enumerate(imagens, start=1):
        icones += recurso(RT_ICON, numero, imagem)
        grupo += struct.pack(
            "<BBBBHHIH", lado % 256, lado % 256, 0, 0, 1, 32, len(imagem), numero
        )
    return recurso(0, 0, b"") + icones + recurso(RT_GROUP_ICON, 1, grupo)


def main():
    DESTINO.mkdir(parents=True, exist_ok=True)
    imagens = []
    for lado in TAMANHOS:
        rgba = desenhar(lado)
        imagens.append((lado, png(lado, rgba) if lado == 256 else bmp(lado, rgba)))
    (DESTINO / "icone.png").write_bytes(imagens[-1][1])
    (DESTINO / "icone.res").write_bytes(res(imagens))
    print(f"Ícone gravado em {DESTINO}")


if __name__ == "__main__":
    main()
