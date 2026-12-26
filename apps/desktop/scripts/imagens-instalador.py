"""Gera as imagens do instalador do Windows a partir dos sprites do Pingo.

    python scripts/imagens-instalador.py            grava em src-tauri/instalador/imagens
    python scripts/imagens-instalador.py --previa D:/pasta   grava também PNGs para conferir

O NSIS só lê BMP de 24 bits, sem transparência. Por isso o Pingo já sai colado no fundo, e o
fundo da parte de texto é uma cor lisa (PAGINA), a mesma usada em `instalador/tema.nsh`.
Tudo é desenhado em 1,5x e reduzido na hora pelo instalador, para ficar nítido em 100%, 125% e 150%.
Precisa do Pillow. Rode de novo se os sprites mudarem.
"""

import json
import math
import random
import struct
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

RAIZ = Path(__file__).resolve().parents[3]
SPRITES = RAIZ / "assets" / "sprites"
SAIDA = RAIZ / "apps" / "desktop" / "src-tauri" / "instalador" / "imagens"

FUNDO_ALTO = (49, 32, 89)
PAGINA = (24, 17, 46)  # FUNDO_BAIXO do Pingo
CONTORNO = (118, 82, 206)
ROXO = (124, 58, 237)
TEXTO = (245, 242, 255)
AZUL = (96, 205, 255)
LEDS = ((91, 140, 255), (53, 224, 255), (255, 79, 216))
CONFETES = ((250, 204, 21), (74, 222, 128), AZUL, (255, 79, 216), (167, 139, 250))

# Painel do Pingo nas páginas de boas-vindas e de fim: 135 x 193 unidades de diálogo.
PAINEL = (354, 543)
# Pedaço do painel que se mexe (x, y, largura, altura). Os mesmos números estão em `tema.nsh`.
JANELA = (12, 96, 318, 390)
CABECALHO = (1160, 132)

_ficha = json.loads((SPRITES / "sprites.json").read_text(encoding="utf-8"))
_folhas: dict[str, Image.Image] = {}


def folha(nome: str) -> Image.Image:
    """A folha do sprite com as luzes do fone já acesas."""
    if nome not in _folhas:
        base = Image.open(SPRITES / f"{nome}.webp").convert("RGBA")
        luz = Image.open(SPRITES / f"{nome}.led.webp").convert("RGB").resize(base.size)
        soma = base.convert("RGB")
        for canal, cor in zip(luz.split(), LEDS):
            soma = ImageChops.add(
                soma, Image.merge("RGB", [canal.point(lambda v, c=c: v * c // 255) for c in cor])
            )
        soma.putalpha(base.getchannel("A"))
        _folhas[nome] = soma
    return _folhas[nome]


def pingo(nome: str, quadro: int, escala: float) -> tuple[Image.Image, float, float]:
    """Um quadro na escala pedida (1.0 = o tamanho do arquivo) e o ponto dos pés nele."""
    f = _ficha[nome]
    w, h = int(f["largura"] * 2), int(f["altura"] * 2)
    x, y = quadro % f["colunas"] * w, quadro // f["colunas"] * h
    corte = folha(nome).crop((x, y, x + w, y + h))
    corte = corte.resize((round(w * escala), round(h * escala)), Image.LANCZOS)
    return corte, f["ancora"]["x"] * 2 * escala, f["ancora"]["y"] * 2 * escala


def fonte(tamanho: int, arquivo: str = "consolab.ttf") -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(f"C:/Windows/Fonts/{arquivo}", tamanho)


def degrade(tam: tuple[int, int], alto: tuple, baixo: tuple) -> Image.Image:
    coluna = Image.new("RGB", (1, tam[1]))
    for y in range(tam[1]):
        t = y / max(1, tam[1] - 1)
        coluna.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(alto, baixo)))
    return coluna.resize(tam)


def brilho(img: Image.Image, centro: tuple[int, int], raio: int, cor: tuple, forca: float) -> Image.Image:
    mancha = Image.radial_gradient("L").resize((raio * 2, raio * 2), Image.BICUBIC)
    # O degradê do Pillow vale 181 na beirada do círculo; dali para fora a luz já é zero.
    mancha = mancha.point(lambda v: round(max(0.0, 1 - v / 181) ** 1.4 * 255 * forca))
    mascara = Image.new("L", img.size, 0)
    mascara.paste(mancha, (centro[0] - raio, centro[1] - raio))
    return Image.composite(Image.new("RGB", img.size, cor), img, mascara)


def simbolos(img: Image.Image, lista: list, forca: int) -> Image.Image:
    camada = Image.new("RGBA", img.size, (0, 0, 0, 0))
    for texto, x, y, tam, giro, cor in lista:
        letra = Image.new("RGBA", (tam * 4, tam * 2), (0, 0, 0, 0))
        ImageDraw.Draw(letra).text((tam * 2, tam), texto, font=fonte(tam), fill=(*cor, forca), anchor="mm")
        letra = letra.rotate(giro, Image.BICUBIC)
        camada.alpha_composite(letra, (max(0, x - tam * 2), max(0, y - tam)))
    return Image.alpha_composite(img.convert("RGBA"), camada).convert("RGB")


def sombra(img: Image.Image, x: float, y: float, largura: float, forca: int = 120) -> Image.Image:
    camada = Image.new("RGBA", img.size, (0, 0, 0, 0))
    ImageDraw.Draw(camada).ellipse((x - largura, y - largura * 0.16, x + largura, y + largura * 0.16), fill=(8, 4, 20, forca))
    return Image.alpha_composite(img.convert("RGBA"), camada.filter(ImageFilter.GaussianBlur(7))).convert("RGB")


def colar(img: Image.Image, nome: str, quadro: int, escala: float, x: float, y: float) -> None:
    corte, ax, ay = pingo(nome, quadro, escala)
    img.paste(corte, (round(x - ax), round(y - ay)), corte)


def painel(luz: tuple, forca: float, triste: bool = False) -> Image.Image:
    """O fundo do Pingo: uma onda roxa que termina na cor lisa da página."""
    w, h = PAINEL
    alto, baixo = ((40, 44, 78), (22, 20, 44)) if triste else ((70, 42, 132), (36, 23, 70))
    cena = degrade(PAINEL, alto, baixo)
    cena = brilho(cena, (w // 2 - 8, 250), 250, luz, forca)
    marcas = [("</>", 62, 52, 30, 14, TEXTO), ("{ }", 236, 46, 28, -12, TEXTO), (";", 154, 74, 30, 0, AZUL),
              ("01", 40, 506, 22, 10, TEXTO), ("=>", 268, 512, 24, -8, TEXTO)]
    cena = simbolos(cena, marcas, 34 if triste else 58)
    # O chão de gelo
    gelo = Image.new("RGBA", PAINEL, (0, 0, 0, 0))
    d = ImageDraw.Draw(gelo)
    d.ellipse((14, 432, 326, 494), fill=(*((92, 104, 150) if triste else CONTORNO), 110))
    d.ellipse((14, 427, 326, 487), fill=(*((128, 146, 190) if triste else (170, 146, 246)), 120))
    cena = Image.alpha_composite(cena.convert("RGBA"), gelo.filter(ImageFilter.GaussianBlur(1))).convert("RGB")
    # A onda da borda direita, desenhada em 4x para não serrilhar
    k = 4
    onda = [((w - 14 + 9 * math.sin(y / h * math.pi * 2.6 + 0.6)) * k, y * k) for y in range(0, h + 4, 4)]
    mascara = Image.new("L", (w * k, h * k), 0)
    ImageDraw.Draw(mascara).polygon([(0, 0), *onda, (0, h * k)], fill=255)
    linha = Image.new("L", (w * k, h * k), 0)
    ImageDraw.Draw(linha).line(onda, fill=255, width=3 * k)
    pronto = Image.composite(cena, Image.new("RGB", PAINEL, PAGINA), mascara.resize(PAINEL, Image.LANCZOS))
    cor = (96, 108, 158) if triste else CONTORNO
    return Image.composite(Image.new("RGB", PAINEL, cor), pronto, linha.resize(PAINEL, Image.LANCZOS))


def tira(quadros: list[Image.Image]) -> Image.Image:
    """Os quadros lado a lado, só com o pedaço que se mexe."""
    x, y, w, h = JANELA
    saida = Image.new("RGB", (w * len(quadros), h))
    for i, q in enumerate(quadros):
        saida.paste(q.crop((x, y, x + w, y + h)), (i * w, 0))
    return saida


def boas_vindas() -> tuple[Image.Image, Image.Image]:
    fundo = sombra(painel(ROXO, 0.75), 166, 458, 84)
    quadros = []
    for q in range(9, 35, 2):
        c = fundo.copy()
        colar(c, "acenar", q, 1.06, 152, 458)
        quadros.append(c)
    return quadros[0], tira(quadros)


def festa() -> tuple[Image.Image, Image.Image]:
    fundo = painel((236, 72, 200), 0.5)
    camada = Image.new("RGBA", fundo.size, (0, 0, 0, 0))
    sorte = random.Random(7)
    for _ in range(70):
        x, y, t = sorte.randint(6, 322), sorte.randint(4, 530), sorte.randint(4, 8)
        a = sorte.random() * math.pi
        cantos = [(x + t * math.cos(a + i * math.pi / 2 + s), y + t * 0.7 * math.sin(a + i * math.pi / 2 + s)) for i, s in ((0, 0), (1, .5), (2, 0), (3, .5))]
        ImageDraw.Draw(camada).polygon(cantos, fill=(*sorte.choice(CONFETES), 190))
    fundo = Image.alpha_composite(fundo.convert("RGBA"), camada).convert("RGB")
    fundo = sombra(fundo, 166, 458, 80)
    quadros = []
    for q in range(0, 60, 3):
        c = fundo.copy()
        colar(c, "festa", q, 0.84, 176, 458)
        quadros.append(c)
    return quadros[0], tira(quadros)


def nuvem(w: int) -> Image.Image:
    k = 3
    img = Image.new("RGBA", (w * k, w * k * 6 // 10), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    for desvio, cor in ((0.035, (74, 84, 122, 255)), (0.0, (150, 162, 200, 255))):
        for cx, cy, r in ((.2, .62, .16), (.4, .42, .23), (.64, .46, .2), (.82, .64, .15), (.5, .66, .2)):
            y = (cy * .6 + desvio) * w * k
            d.ellipse(((cx - r) * w * k, y - r * w * k * .8, (cx + r) * w * k, y + r * w * k * .8), fill=cor)
    return img.resize((w, w * 6 // 10), Image.LANCZOS)


def gota(img: Image.Image, x: float, y: float, r: float, cor=AZUL) -> None:
    k = 4
    lado = int(r * 5)
    g = Image.new("RGBA", (lado * k, lado * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(g)
    c, rr = lado * k / 2, r * k
    d.polygon([(c, c - rr * 2.1), (c - rr * .92, c - rr * .3), (c + rr * .92, c - rr * .3)], fill=(*cor, 255))
    d.ellipse((c - rr, c - rr, c + rr, c + rr), fill=(*cor, 255))
    d.ellipse((c - rr * .5, c - rr * .3, c - rr * .05, c + rr * .25), fill=(255, 255, 255, 220))
    g = g.resize((lado, lado), Image.LANCZOS)
    img.paste(g, (round(x - lado / 2), round(y - lado / 2)), g)


def chuva(img: Image.Image, x0: int, x1: int, y0: int, y1: int, fase: float, n: int = 16) -> None:
    camada = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(camada)
    sorte = random.Random(3)
    for i in range(n):
        x = x0 + (x1 - x0) * (i + sorte.random() * .8) / n
        y = y0 + ((sorte.random() + fase) % 1) * (y1 - y0)
        d.line((x, y, x - 2, y + 15), fill=(*AZUL, 170), width=3)
    img.paste(camada.convert("RGB"), (0, 0), camada.getchannel("A"))


def triste() -> tuple[Image.Image, Image.Image]:
    fundo = sombra(painel((92, 110, 180), 0.5, triste=True), 166, 456, 100)
    nublado = nuvem(168)
    quadros = []
    for i in range(12):
        c = fundo.copy()
        colar(c, "recuperar", 27, 0.95, 166, 456)
        chuva(c, 86, 250, 176, 420, i / 12)
        c.paste(nublado, (84, 100 + round(3 * math.sin(i / 12 * math.tau))), nublado)
        gota(c, 130, 318 + (i / 12) * 62, 6.5 if i < 10 else 4)
        quadros.append(c)
    return quadros[0], tira(quadros)


def cabecalho(sad: bool) -> Image.Image:
    w, h = CABECALHO
    img = Image.new("RGB", CABECALHO, PAGINA)  # liso à esquerda: o título fica por cima
    img = brilho(img, (w - 150, h), 330, (92, 110, 180) if sad else ROXO, 0.8)
    img = simbolos(img, [("</>", w - 330, 44, 30, 12, TEXTO), ("{ }", w - 400, 96, 24, -10, TEXTO), ("01", w - 44, 40, 24, -10, AZUL)], 52)
    if sad:
        n = nuvem(120)
        colar(img, "recuperar", 27, 0.82, w - 160, h + 74)
        gota(img, w - 192, 96, 6)
        img.paste(n, (w - 330, 22), n)
    else:
        colar(img, "parado-dir", 0, 0.86, w - 160, h + 138)
    ImageDraw.Draw(img).rectangle((0, h - 3, w, h), fill=(80, 90, 140) if sad else CONTORNO)
    return img


def digitando(escala: float) -> list[Image.Image]:
    """O filme da página de instalação: fundo liso, o Pingo no notebook e código subindo."""
    w, h = round(340 * escala), round(176 * escala)
    letras = [("</>", 226, 0.0, 17), ("{ }", 262, .35, 16), ("npm", 300, .6, 14), (";", 246, .75, 20), ("01", 286, .15, 15), ("git", 318, .9, 14)]
    quadros = []
    for i in range(20):
        c = Image.new("RGB", (w, h), PAGINA)
        for texto, x, fase, tam in letras:
            t = (fase + i / 20) % 1
            forca = round(210 * math.sin(math.pi * t))
            c = simbolos(c, [(texto, round((x + 6 * math.sin(t * 6)) * escala), round((128 - 108 * t) * escala), round(tam * escala), 0, AZUL if len(texto) < 3 else (190, 170, 255))], forca)
        colar(c, "digitar-dir", i * 3, 0.6 * escala, 132 * escala, 162 * escala)
        quadros.append(c)
    return quadros


def indo_embora(escala: float) -> list[Image.Image]:
    """O filme da desinstalação: ele vai embora de mochila, com a nuvenzinha atrás."""
    w, h = round(340 * escala), round(176 * escala)
    n = nuvem(round(76 * escala))
    quadros = []
    for i in range(17):
        c = Image.new("RGB", (w, h), PAGINA)
        d = ImageDraw.Draw(c)
        for k in range(9):  # o chão passa por baixo, um passo inteiro a cada volta
            x = ((k + i / 17) * 44 - 30) * escala
            d.line((x, 166 * escala, x + 18 * escala, 166 * escala), fill=(74, 66, 112), width=max(1, round(2 * escala)))
        colar(c, "andar-esq", i * 3, 0.43 * escala, 172 * escala, 164 * escala)
        chuva(c, round(142 * escala), round(206 * escala), round(36 * escala), round(150 * escala), (i * 2 / 17) % 1, 8)
        c.paste(n, (round(134 * escala), 0), n)
        quadros.append(c)
    return quadros


def gravar_avi(caminho: Path, quadros: list[Image.Image], fps: int) -> None:
    """AVI sem compressão, 24 bits: o formato que o controle de animação do Windows toca."""
    w, h = quadros[0].size
    w -= w % 4  # linhas múltiplas de 4 bytes
    dados = [q.crop((0, 0, w, h)).transpose(Image.FLIP_TOP_BOTTOM).tobytes("raw", "BGR") for q in quadros]
    tam, n = len(dados[0]), len(dados)

    def bloco(nome: bytes, corpo: bytes) -> bytes:
        return nome + struct.pack("<I", len(corpo)) + corpo + b"\0" * (len(corpo) % 2)

    def lista(nome: bytes, corpo: bytes) -> bytes:
        return bloco(b"LIST", nome + corpo)

    avih = struct.pack("<14I", 1_000_000 // fps, tam * fps, 0, 0x10, n, 0, 1, tam, w, h, 0, 0, 0, 0)
    strh = b"vids" + b"DIB " + struct.pack("<IHHIIIIIIII4H", 0, 0, 0, 0, 1, fps, 0, n, tam, 0xFFFFFFFF, 0, 0, 0, w, h)
    strf = struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, tam, 0, 0, 0, 0)
    cabeca = lista(b"hdrl", bloco(b"avih", avih) + lista(b"strl", bloco(b"strh", strh) + bloco(b"strf", strf)))
    filme = b"".join(bloco(b"00db", d) for d in dados)
    indice = b"".join(struct.pack("<4sIII", b"00db", 0x10, 4 + i * (tam + 8), tam) for i in range(n))
    corpo = b"AVI " + cabeca + lista(b"movi", filme) + bloco(b"idx1", indice)
    caminho.write_bytes(b"RIFF" + struct.pack("<I", len(corpo)) + corpo)


def icone(sad: bool) -> Image.Image:
    lado = 1024
    fundo = degrade((lado, lado), (96, 108, 160) if sad else (150, 92, 255), (34, 34, 66) if sad else (66, 30, 150))
    fundo = brilho(fundo, (lado // 2, 420), 560, (150, 170, 220) if sad else (190, 150, 255), 0.6)
    mascara = Image.new("L", (lado, lado), 0)
    ImageDraw.Draw(mascara).rounded_rectangle((16, 16, lado - 16, lado - 16), 230, fill=255)
    rosto = Image.open(RAIZ / "assets" / "icone.png").convert("RGBA").resize((960, 960), Image.LANCZOS)
    cena = fundo.convert("RGBA")
    cena.alpha_composite(rosto, (10, 64))
    if sad:
        cinza = cena.convert("L").convert("RGBA")
        cena = Image.blend(cena, cinza, 0.45)
        cena.putalpha(255)
        gota(cena, 330, 760, 52)
        gota(cena, 660, 700, 40)
    cena.putalpha(mascara)
    # O selo: seta para baixo (instalar) ou xis (tirar)
    d = ImageDraw.Draw(cena)
    cx, cy, r = 780, 780, 212
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=PAGINA)
    d.ellipse((cx - r + 30, cy - r + 30, cx + r - 30, cy + r - 30), fill=(244, 96, 108) if sad else AZUL)
    if sad:
        d.line((cx - 74, cy - 74, cx + 74, cy + 74), fill=TEXTO, width=56)
        d.line((cx - 74, cy + 74, cx + 74, cy - 74), fill=TEXTO, width=56)
    else:
        d.rectangle((cx - 32, cy - 108, cx + 32, cy + 10), fill=PAGINA)
        d.polygon([(cx - 102, cy - 4), (cx + 102, cy - 4), (cx, cy + 112)], fill=PAGINA)
    return cena


def main() -> None:
    SAIDA.mkdir(parents=True, exist_ok=True)
    fotos: dict[str, Image.Image] = {}
    for nome, (base, quadros) in {"boas-vindas": boas_vindas(), "festa": festa(), "triste": triste()}.items():
        fotos[nome] = base
        fotos[f"{nome}-tira"] = quadros
    fotos["cabecalho"] = cabecalho(False)
    fotos["cabecalho-triste"] = cabecalho(True)
    for nome, img in fotos.items():
        img.convert("RGB").save(SAIDA / f"{nome}.bmp")
    for nome, filme, fps in (("instalando", digitando, 10), ("saindo", indo_embora, 14)):
        for sufixo, escala in (("", 1.0), ("-grande", 1.5)):
            gravar_avi(SAIDA / f"{nome}{sufixo}.avi", filme(escala), fps)
        fotos[nome] = filme(1.5)[4]
    for nome, sad in (("instalar", False), ("desinstalar", True)):
        fotos[f"{nome}-icone"] = icone(sad)
        fotos[f"{nome}-icone"].save(SAIDA / f"{nome}.ico", sizes=[(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
    if "--previa" in sys.argv:
        pasta = Path(sys.argv[sys.argv.index("--previa") + 1])
        pasta.mkdir(parents=True, exist_ok=True)
        for nome, img in fotos.items():
            img.save(pasta / f"{nome}.png")
    for arquivo in sorted(SAIDA.iterdir()):
        print(f"{arquivo.stat().st_size / 1e6:6.2f} MB  {arquivo.name}")


if __name__ == "__main__":
    main()
