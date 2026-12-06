"""Regenerates binary assets committed to the repo.

    py -m pip install fonttools brotli pillow
    py tools/gen_assets.py

- assets/fonts/*.ttf : static instances cut from the Inter / Manrope variable fonts
  (egui cannot use variable fonts). Source: fontsource latin subset (OFL licensed).
- assets/app.ico     : multi-size application icon (same orb as the tray icon, light theme).
"""

import io
import urllib.request
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
FONTS = ROOT / "assets" / "fonts"

SOURCES = {
    "Inter": "https://cdn.jsdelivr.net/fontsource/fonts/inter:vf@latest/latin-wght-normal.woff2",
    "Manrope": "https://cdn.jsdelivr.net/fontsource/fonts/manrope:vf@latest/latin-wght-normal.woff2",
}
INSTANCES = [("Inter", 400, "Inter-Regular"), ("Inter", 500, "Inter-Medium"),
             ("Manrope", 500, "Manrope-Medium"), ("Manrope", 600, "Manrope-SemiBold")]


def build_fonts() -> None:
    FONTS.mkdir(parents=True, exist_ok=True)
    cache = {}
    for family, url in SOURCES.items():
        cache[family] = urllib.request.urlopen(url).read()
    for family, weight, name in INSTANCES:
        font = TTFont(io.BytesIO(cache[family]))
        inst = instancer.instantiateVariableFont(font, {"wght": weight})
        inst.flavor = None
        inst.save(FONTS / f"{name}.ttf")
        print("font", name)


# Light-theme orb, same geometry as src/icons.rs
CANVAS, RING, CORE, SPOT = (5, 6, 15), (194, 204, 255), (152, 192, 239), (216, 236, 248)


def orb(size: int) -> Image.Image:
    s = 512
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    c = s / 2
    d.ellipse([12, 12, s - 12, s - 12], fill=CANVAS + (255,))
    d.ellipse([12, 12, s - 12, s - 12], outline=RING + (255,), width=52)
    r = s * 0.325
    d.ellipse([c - r, c - r, c + r, c + r], fill=CORE + (255,))
    rs, sx, sy = s * 0.105, c - r * 0.38, c - r * 0.42
    d.ellipse([sx - rs, sy - rs, sx + rs, sy + rs], fill=SPOT + (255,))
    return img.resize((size, size), Image.LANCZOS)


def build_icon() -> None:
    sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
    frames = [orb(n) for n in sizes]
    out = ROOT / "assets" / "app.ico"
    frames[-1].save(out, format="ICO", sizes=[(n, n) for n in sizes], append_images=frames[:-1])
    print("icon", out)


if __name__ == "__main__":
    build_fonts()
    build_icon()
