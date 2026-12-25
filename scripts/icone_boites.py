#!/usr/bin/env python3
"""L'icône de l'APK d'essai des trois boîtes : celle du jeu, avec une pastille, une boîte et un petit
chronomètre (l'essai n° 7, le temps de la boîte dorée), pour la distinguer du jeu publié quand les deux sont installés.

Usage : icone_boites.py <dossier res du jeu> <dossier res de l'essai>

Le dossier du jeu (android/res) n'est que lu ; la copie modifiée va dans le second dossier (sous target/). Il
faut Pillow. Appelé par scripts/apk_boites_essai.sh.
"""
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

LILAS = (142, 112, 190, 255)  # distinct du bleu de l'essai de la croix et de l'orange de l'essai de musique
OR = (246, 190, 60, 255)
BRUN = (90, 70, 50, 255)  # le bord de la grille de l'icône
BLANC = (255, 255, 255, 255)
SUR = 4  # suréchantillonnage, pour des bords lisses


def boite(d: ImageDraw.ImageDraw, cx: float, cy: float, r: float, corps, ruban):
    """Une boîte à ruban, de face, dans la pastille de centre (cx, cy) et de rayon r."""
    def rect(x0, y0, x1, y1, a, couleur):
        d.rounded_rectangle([cx + x0 * r, cy + y0 * r, cx + x1 * r, cy + y1 * r], radius=a * r, fill=couleur)

    # Le nœud : deux boucles au-dessus du couvercle.
    for s in (-1, 1):
        x0, x1 = sorted((s * 0.02, s * 0.40))
        d.ellipse([cx + x0 * r, cy - 0.66 * r, cx + x1 * r, cy - 0.30 * r], fill=ruban)
    rect(-0.46, -0.08, 0.46, 0.58, 0.08, corps)
    rect(-0.56, -0.34, 0.56, -0.04, 0.08, corps)
    rect(-0.10, -0.34, 0.10, 0.58, 0.0, ruban)


def chrono(d: ImageDraw.ImageDraw, cx: float, cy: float, r: float, cadran, trait):
    """Un petit chronomètre de face : son bouton, son cadran cerclé et son aiguille."""
    d.rounded_rectangle([cx - 0.34 * r, cy - 1.62 * r, cx + 0.34 * r, cy - 1.30 * r], radius=0.1 * r, fill=trait)
    d.rectangle([cx - 0.15 * r, cy - 1.40 * r, cx + 0.15 * r, cy - 0.9 * r], fill=trait)
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=trait)
    d.ellipse([cx - 0.70 * r, cy - 0.70 * r, cx + 0.70 * r, cy + 0.70 * r], fill=cadran)
    d.line([cx, cy, cx, cy - 0.52 * r], fill=trait, width=round(0.24 * r))
    d.line([cx, cy, cx + 0.38 * r, cy], fill=trait, width=round(0.24 * r))


def pastille(im: Image.Image, fx: float, fy: float, fr: float, monochrome: bool) -> Image.Image:
    """La pastille à la boîte, au centre (fx, fy) et au rayon fr (en fraction du côté)."""
    w, h = im.size
    calque = Image.new("RGBA", (w * SUR, h * SUR), (0, 0, 0, 0))
    d = ImageDraw.Draw(calque)
    cx, cy, r = fx * w * SUR, fy * h * SUR, fr * w * SUR
    if monochrome:
        # Seule l'opacité compte (le système teinte) : un disque plein, la boîte découpée dedans, son ruban plein.
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=BLANC)
        boite(d, cx - 0.22 * r, cy - 0.06 * r, 0.80 * r, (0, 0, 0, 0), BLANC)
        # Un vide autour du chronomètre, pour le détacher de la boîte.
        d.ellipse([cx - 0.06 * r, cy - 0.12 * r, cx + 0.94 * r, cy + 0.88 * r], fill=BLANC)
        chrono(d, cx + 0.44 * r, cy + 0.38 * r, 0.40 * r, BLANC, (0, 0, 0, 0))
    else:
        bord = 0.12 * r
        d.ellipse([cx - r - bord, cy - r - bord, cx + r + bord, cy + r + bord], fill=BRUN)
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=LILAS)
        boite(d, cx - 0.22 * r, cy - 0.06 * r, 0.80 * r, BLANC, (232, 104, 120, 255))
        chrono(d, cx + 0.44 * r, cy + 0.38 * r, 0.42 * r, BLANC, OR)
    calque = calque.resize((w, h), Image.LANCZOS)
    sortie = im.convert("RGBA")
    if monochrome:
        # Le disque remplace ce qu'il couvre (la boîte découpée doit rester transparente).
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
    print(f"icône à la boîte : {n} images dans {dst}")


if __name__ == "__main__":
    main()
