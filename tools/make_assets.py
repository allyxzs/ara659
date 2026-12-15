#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (880x500) com PIL.

Cena: fichário catalográfico de biblioteca — móvel de madeira com
gavetinhas e placas de latão (uma por etiqueta da demo), uma gaveta
aberta com a ficha pautada carimbada deslizando para fora.
Dados reais da demo: 6 arquivos, 6 etiquetas, 1 sem etiqueta,
1 termo aprendido.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 880, 500


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


GAVETAS = ["financas", "trabalho", "viagem", "projeto-ara", "saude", "tecnologia"]


def gaveta(dr, x, y, w, h, rotulo, aberta=False):
    corpo = (93, 63, 32) if aberta else (138, 98, 56)
    dr.rounded_rectangle([x, y, x + w, y + h], 5, fill=corpo,
                         outline=(51, 34, 15), width=3)
    dr.line([(x + 4, y + 4), (x + w - 4, y + 4)], fill=(185, 140, 88), width=3)
    # placa de latão com a etiqueta
    dr.rounded_rectangle([x + 14, y + 12, x + w - 14, y + 38], 3,
                         fill=(232, 217, 174), outline=(138, 109, 53), width=2)
    dr.text((x + w // 2, y + 17), rotulo, font=fonte(15, True),
            fill=(58, 42, 20), anchor="ma")
    # puxador de latão
    cx = x + w // 2
    dr.arc([cx - 24, y + h - 34, cx + 24, y + h - 2], 0, 180,
           fill=(176, 141, 79), width=5)


def cena(t):
    """t em 0..1: a ficha sai da gaveta aberta e recebe o carimbo."""
    img = Image.new("RGB", (L, A), (74, 52, 33))
    dr = ImageDraw.Draw(img)
    for x in range(0, L, 92):  # tábuas da parede
        dr.line([(x, 0), (x, A)], fill=(67, 48, 30), width=3)
    dr.text((34, 22), "ARA 659 — Etiquetador Automático",
            font=fonte(29, True), fill=(244, 236, 217))
    dr.text((34, 60), "fichário catalográfico · etiqueta pelo conteúdo, não pelo nome",
            font=fonte(16), fill=(216, 196, 154))
    # móvel
    dr.rounded_rectangle([34, 96, 846, 330], 8, fill=(122, 85, 47),
                         outline=(51, 34, 15), width=6)
    gw, gh, gx, gy, gap = 122, 96, 52, 114, 12
    for i, rotulo in enumerate(GAVETAS):
        x = gx + (i % 6) * (gw + gap)
        gaveta(dr, x, gy, gw, gh, rotulo, aberta=(i == 0))
    for i in range(6):  # fileira de baixo, gavetas sem placa
        x = gx + i * (gw + gap)
        gaveta(dr, x, gy + gh + gap, gw, gh, "· · ·" if i else "sem etiqueta")
    # gaveta aberta (financas) com a ficha deslizando
    deslize = int(120 * t)
    fx, fy = 70, 300 + deslize // 3
    dr.rounded_rectangle([52, 300, 250, 344], 5, fill=(76, 51, 25),
                         outline=(51, 34, 15), width=3)
    dr.rounded_rectangle([fx, fy - 66, fx + 300, fy + 66], 4,
                         fill=(255, 253, 242), outline=(201, 191, 164), width=2)
    for ly in range(fy - 40, fy + 60, 24):  # pauta da ficha
        dr.line([(fx + 34, ly), (fx + 288, ly)], fill=(217, 226, 238), width=2)
    dr.ellipse([fx + 10, fy - 9, fx + 28, fy + 9], fill=(74, 52, 33),
               outline=(160, 140, 110), width=2)  # furo da argola
    dr.text((fx + 38, fy - 58), "documento1.txt", font=fonte(19, True),
            fill=(46, 33, 24))
    dr.text((fx + 38, fy - 30), "boleto ×2 · fatura · vencimento · pix",
            font=fonte(14), fill=(106, 90, 64))
    if t > 0.45:  # carimbo da etiqueta
        dr.rounded_rectangle([fx + 38, fy + 6, fx + 238, fy + 42], 5,
                             outline=(138, 59, 46), width=4)
        dr.text((fx + 138, fy + 12), "FINANCAS · 98%", font=fonte(19, True),
                fill=(138, 59, 46), anchor="ma")
    # placar da demo
    dr.text((430, 372), "demo: 6 arquivos · 6 etiquetas propostas",
            font=fonte(19, True), fill=(244, 236, 217))
    dr.text((430, 402), "1 sem etiqueta · 1 termo aprendido do glossário",
            font=fonte(16), fill=(216, 196, 154))
    dr.text((430, 430), "justificativa termo a termo em cada ficha",
            font=fonte(16), fill=(216, 196, 154))
    dr.text((34, 466), "127.0.0.1:6590 · nada sai da máquina",
            font=fonte(14), fill=(216, 196, 154))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("print.png e demo.gif gerados (880x500, 12 quadros)")


if __name__ == "__main__":
    main()
