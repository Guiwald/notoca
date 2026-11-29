#!/usr/bin/env python3
"""Génère l'icône de lancement Android du jeu (python3 + Pillow).

Un hérisson assis sur une petite grille de régions colorées (3×3), sur un fond de pré. Le script écrit,
dans android/res/ :

- mipmap-<densité>/ic_launcher.png           icône classique (carré arrondi)
- mipmap-<densité>/ic_launcher_round.png     variante ronde
- mipmap-<densité>/ic_launcher_foreground.png  calque avant de l'icône adaptative
- mipmap-<densité>/ic_launcher_background.png  calque de fond de l'icône adaptative
- mipmap-<densité>/ic_launcher_monochrome.png  calque monochrome (icônes à thème, Android 13+)
- mipmap-anydpi-v26/ic_launcher.xml et ic_launcher_round.xml (icône adaptative)

Usage : python3 android/make_icon.py   (depuis n'importe où ; idempotent)
Le dossier android/res/ ne doit contenir que des ressources : aapt2 refuse les fichiers parasites, d'où ce
script rangé à côté et pas dedans. Le même dessin sert aux icônes web (scripts/make_web_icons.py).
"""

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

RES = Path(__file__).resolve().parent / "res"

DENSITIES = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}
LEGACY_DP = 48
ADAPTIVE_DP = 108
SS = 4

SKY_TOP = (226, 244, 210)
SKY_BOTTOM = (170, 214, 150)
BORDER = (92, 74, 54)
REGIONS = [(186, 224, 140), (250, 222, 132), (244, 184, 160)]
# Régions de la petite grille 3×3.
LAYOUT = [[0, 0, 1], [2, 0, 1], [2, 2, 1]]
SPINES = (122, 86, 58)
SPINES_DARK = (98, 68, 46)
BODY = (236, 206, 160)
FACE = (248, 226, 190)
INK = (46, 36, 32)
WHITE = (255, 255, 255)


def sky(size):
    img = Image.new("RGBA", (size, size))
    px = img.load()
    for y in range(size):
        t = y / max(1, size - 1)
        row = tuple(round(a + (b - a) * t) for a, b in zip(SKY_TOP, SKY_BOTTOM))
        for x in range(size):
            px[x, y] = row + (255,)
    halo = Image.new("L", (size, size), 0)
    ImageDraw.Draw(halo).ellipse((-0.25 * size, -0.35 * size, 0.75 * size, 0.55 * size), fill=80)
    halo = halo.filter(ImageFilter.GaussianBlur(size * 0.12))
    img.paste(Image.new("RGBA", (size, size), WHITE + (255,)), (0, 0), halo)
    return img


def motif(size, scale, mono=False):
    """La grille et le hérisson, centrés dans un carré de `size` px. `scale` : px par unité (le dessin
    fait 100 unités de large)."""
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    cx, cy = size / 2, size / 2

    def P(x, y):
        return (cx + (x - 50) * scale, cy + (y - 50) * scale)

    def col(c):
        return WHITE + (255,) if mono else c + (255,)

    # Ombre portée de la grille.
    if not mono:
        sh = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        ImageDraw.Draw(sh).rounded_rectangle((*P(8, 12), *P(96, 100)), radius=10 * scale, fill=(40, 40, 20, 70))
        img.alpha_composite(sh.filter(ImageFilter.GaussianBlur(3 * scale)))
    # Grille 3×3 : cadre, régions, frontières.
    d.rounded_rectangle((*P(4, 6), *P(96, 98)), radius=10 * scale, fill=col(BORDER))
    cell = 28.0
    x0, y0 = 8.0, 10.0
    for r in range(3):
        for c in range(3):
            fill = (255, 255, 255, 110) if mono else REGIONS[LAYOUT[r][c]] + (255,)
            d.rectangle((*P(x0 + c * cell, y0 + r * cell), *P(x0 + (c + 1) * cell, y0 + (r + 1) * cell)), fill=fill)
    if mono:
        # En monochrome : seul le contour compte ; on évide les cases.
        pass
    th = max(1, round(2.2 * scale))
    for r in range(3):
        for c in range(3):
            if c < 2 and LAYOUT[r][c] != LAYOUT[r][c + 1]:
                x = x0 + (c + 1) * cell
                d.line((*P(x, y0 + r * cell), *P(x, y0 + (r + 1) * cell)), fill=col(BORDER), width=th)
            if r < 2 and LAYOUT[r][c] != LAYOUT[r + 1][c]:
                y = y0 + (r + 1) * cell
                d.line((*P(x0 + c * cell, y), *P(x0 + (c + 1) * cell, y)), fill=col(BORDER), width=th)
    # Deux croix.
    for (gx, gy) in [(0, 0), (2, 2)]:
        mx, my = x0 + gx * cell + cell / 2, y0 + gy * cell + cell / 2
        k = 6
        w = max(1, round(3 * scale))
        xc = (90, 74, 56, 200) if not mono else (255, 255, 255, 160)
        d.line((*P(mx - k, my - k), *P(mx + k, my + k)), fill=xc, width=w)
        d.line((*P(mx - k, my + k), *P(mx + k, my - k)), fill=xc, width=w)
    # Le hérisson, sur la case centrale, plus grand que la case.
    hx, hy, hr = 50.0, 52.0, 23.0
    back = (hx - 0.12 * hr, hy + 0.12 * hr)
    n = 15
    for i in range(n):
        a = math.pi * (0.98 + 0.9 * i / (n - 1))
        dx, dy = math.cos(a), math.sin(a)
        ln = hr * (0.95 + 0.06 * ((i * 7) % 3))
        tip = (back[0] + dx * ln, back[1] + dy * ln)
        sx, sy = -dy * hr * 0.17, dx * hr * 0.17
        base = (back[0] + dx * hr * 0.45, back[1] + dy * hr * 0.45)
        c = SPINES if i % 2 == 0 else SPINES_DARK
        d.polygon([P(base[0] - sx, base[1] - sy), P(base[0] + sx, base[1] + sy), P(*tip)], fill=col(c))
    def ell(x, y, rx, ry, c):
        d.ellipse((*P(x - rx, y - ry), *P(x + rx, y + ry)), fill=col(c))
    ell(back[0], back[1], 0.62 * hr, 0.5 * hr, SPINES)
    ell(hx + 0.08 * hr, hy + 0.22 * hr, 0.62 * hr, 0.36 * hr, BODY)
    head = (hx + 0.42 * hr, hy + 0.05 * hr)
    ell(head[0], head[1], 0.36 * hr, 0.3 * hr, FACE)
    tip = (hx + 0.98 * hr, hy + 0.16 * hr)
    d.polygon([P(head[0] + 0.05 * hr, head[1] - 0.22 * hr), P(head[0] + 0.05 * hr, head[1] + 0.27 * hr), P(*tip)], fill=col(FACE))
    if not mono:
        ell(tip[0], tip[1], 0.09 * hr, 0.09 * hr, INK)
        ell(head[0] + 0.16 * hr, head[1] - 0.06 * hr, 0.075 * hr, 0.075 * hr, INK)
        ell(head[0] + 0.185 * hr, head[1] - 0.085 * hr, 0.025 * hr, 0.025 * hr, WHITE)
        d.ellipse((*P(head[0] - 0.02 * hr, head[1] + 0.05 * hr), *P(head[0] + 0.12 * hr, head[1] + 0.19 * hr)), fill=(240, 140, 140, 150))
        ell(hx - 0.35 * hr, hy + 0.52 * hr, 0.16 * hr, 0.1 * hr, INK)
        ell(hx + 0.25 * hr, hy + 0.52 * hr, 0.16 * hr, 0.1 * hr, INK)
    return img


def rounded_mask(size, radius_ratio, circle=False):
    mask = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(mask)
    if circle:
        d.ellipse((0, 0, size - 1, size - 1), fill=255)
    else:
        d.rounded_rectangle((0, 0, size - 1, size - 1), radius_ratio * size, fill=255)
    return mask


def legacy(px, circle=False):
    """Icône classique : fond de pré arrondi (ou rond) avec la grille et le hérisson."""
    size = px * SS
    margin = round(size * 2 / 48)  # 2 dp de marge, comme les gabarits Android
    inner = size - 2 * margin
    bg = sky(inner)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(bg, (margin, margin), rounded_mask(inner, 0.24, circle))
    out.alpha_composite(motif(inner, inner * 0.78 / 100), (margin, margin))
    return out.resize((px, px), Image.LANCZOS)


def adaptive_layers(px):
    """Calques 108 dp : la grille tient dans la zone sûre (cercle de 66 dp)."""
    size = px * SS
    unit = size / ADAPTIVE_DP
    scale = unit * 0.6  # 100 unités → 60 dp : dans le cercle sûr de 66 dp
    fg = motif(size, scale).resize((px, px), Image.LANCZOS)
    bg = sky(size).resize((px, px), Image.LANCZOS)
    mono = motif(size, scale, mono=True).resize((px, px), Image.LANCZOS)
    return fg, bg, mono


ADAPTIVE_XML = """<?xml version="1.0" encoding="utf-8"?>
<!-- Généré par android/make_icon.py -->
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
"""


def main():
    for name, factor in DENSITIES.items():
        folder = RES / f"mipmap-{name}"
        folder.mkdir(parents=True, exist_ok=True)
        lp = round(LEGACY_DP * factor)
        legacy(lp).save(folder / "ic_launcher.png", optimize=True)
        legacy(lp, circle=True).save(folder / "ic_launcher_round.png", optimize=True)
        fg, bg, mono = adaptive_layers(round(ADAPTIVE_DP * factor))
        fg.save(folder / "ic_launcher_foreground.png", optimize=True)
        bg.convert("RGB").save(folder / "ic_launcher_background.png", optimize=True)
        mono.save(folder / "ic_launcher_monochrome.png", optimize=True)
    anydpi = RES / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    for name in ("ic_launcher.xml", "ic_launcher_round.xml"):
        (anydpi / name).write_text(ADAPTIVE_XML, encoding="utf-8")
    print(f"Icônes écrites dans {RES}")


if __name__ == "__main__":
    main()
