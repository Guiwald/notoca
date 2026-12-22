#!/usr/bin/env python3
"""L'icône de l'APK d'essai du son de la croix : celle du jeu, avec une pastille et une croix, pour la distinguer du
jeu publié quand les deux sont installés côte à côte.

Usage : icone_croix.py <dossier res du jeu> <dossier res de l'essai>

Le dossier du jeu (android/res) n'est que lu ; la copie modifiée va dans le second dossier (sous target/). Il
faut Pillow. Appelé par scripts/apk_croix_essai.sh.
"""
import math
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

BLEU = (64, 138, 156, 255)  # doux, et distinct de l'orange de l'essai de musique
BRUN = (90, 70, 50, 255)  # le bord de la grille de l'icône
BLANC = (255, 255, 255, 255)
SUR = 4  # suréchantillonnage, pour des bords lisses


def croix(d: ImageDraw.ImageDraw, cx: float, cy: float, r: float, couleur):
    """Une croix aux bouts ronds, comme celles de la grille, dans la pastille de centre (cx, cy) et de rayon r."""
    b, e = 0.40 * r, 0.13 * r
    for sx in (-1, 1):
        x0, y0, x1, y1 = cx - sx * b, cy - b, cx + sx * b, cy + b
        n = e / math.sqrt(2)
        d.polygon([(x0 - sx * n, y0 + n), (x0 + sx * n, y0 - n), (x1 + sx * n, y1 - n), (x1 - sx * n, y1 + n)], fill=couleur)
        for x, y in ((x0, y0), (x1, y1)):
            d.ellipse([x - e, y - e, x + e, y + e], fill=couleur)


def pastille(im: Image.Image, fx: float, fy: float, fr: float, monochrome: bool) -> Image.Image:
    """La pastille à la croix, au centre (fx, fy) et au rayon fr (en fraction du côté)."""
    w, h = im.size
    calque = Image.new("RGBA", (w * SUR, h * SUR), (0, 0, 0, 0))
    d = ImageDraw.Draw(calque)
    cx, cy, r = fx * w * SUR, fy * h * SUR, fr * w * SUR
    if monochrome:
        # Seule l'opacité compte (le système teinte) : un disque plein, la croix découpée dedans.
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=BLANC)
        croix(d, cx, cy, r, (0, 0, 0, 0))
    else:
        bord = 0.12 * r
        d.ellipse([cx - r - bord, cy - r - bord, cx + r + bord, cy + r + bord], fill=BRUN)
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=BLEU)
        croix(d, cx, cy, r, BLANC)
    calque = calque.resize((w, h), Image.LANCZOS)
    sortie = im.convert("RGBA")
    if monochrome:
        # Le disque remplace ce qu'il couvre (la croix découpée doit rester transparente).
        masque = Image.new("L", (w * SUR, h * SUR), 0)
        ImageDraw.Draw(masque).ellipse([cx - r, cy - r, cx + r, cy + r], fill=255)
        masque = masque.resize((w, h), Image.LANCZOS)
        sortie.paste((0, 0, 0, 0), (0, 0), masque)
    sortie.alpha_composite(calque)
    return sortie


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src, dst)
    n = 0
    for f in sorted(dst.glob("mipmap-*/*.png")):
        nom = f.stem
        if nom == "ic_launcher_background":
            continue
        if nom in ("ic_launcher_foreground", "ic_launcher_monochrome"):
            # Icône adaptative (108 dp, dont un cercle sûr de 33 dp de rayon) : en haut à droite de la grille.
            im = pastille(Image.open(f), 0.66, 0.35, 0.10, nom.endswith("monochrome"))
        else:
            # Ancienne icône (48 dp, montrée entière) : dans le coin en haut à droite.
            im = pastille(Image.open(f), 0.72, 0.28, 0.17, False)
        im.save(f)
        n += 1
    print(f"icône à la croix : {n} images dans {dst}")


if __name__ == "__main__":
    main()
