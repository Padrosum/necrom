"""Logo ve banner: Blender ham çekimlerini PS2 gibi işler ve yazıyı ekler.
Girdi renders/*_raw.png (blender/brand.py), çıktı brand/*.png.

Adrian Padros, Ablası için canını bile verir.
"""

import os

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONT = "/usr/share/fonts/noto/NotoSerifDisplay-Black.ttf"
SANS = os.path.join(ROOT, "assets", "fonts", "NotoSans-Bold.ttf")
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
BLOOD = (196, 18, 14)
BONE = (226, 206, 160)


def ps2(img, k):
    """1/k çözünürlüğe in, 5 bit renk + Bayer dither, sonra keskin büyüt."""
    w, h = img.size
    small = img.convert("RGB").resize((w // k, h // k), Image.BOX)
    px = small.load()
    for y in range(small.height):
        for x in range(small.width):
            b = BAYER[y % 4][x % 4] / 16 - 0.5
            px[x, y] = tuple(max(0, min(255, round((c / 255 * 31 + b)) * 255 // 31)) for c in px[x, y])
    return small.resize((w, h), Image.NEAREST)


def text_layer(size, items, k):
    """Yazıyı düşük çözünürlükte çizer (piksel kenar), gölge ve kan parıltısıyla."""
    w, h = size[0] // k, size[1] // k
    layer = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    for text, font_path, px, color, cy in items:
        font = ImageFont.truetype(font_path, px // k)
        d = ImageDraw.Draw(layer)
        box = d.textbbox((0, 0), text, font=font)
        x = (w - (box[2] - box[0])) // 2 - box[0]
        y = cy // k - (box[3] - box[1]) // 2 - box[1]
        glow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        ImageDraw.Draw(glow).text((x, y), text, font=font, fill=(150, 0, 0, 255))
        layer.alpha_composite(glow.filter(ImageFilter.GaussianBlur(max(1, px // k // 8))))
        d.text((x + 1, y + 1), text, font=font, fill=(0, 0, 0, 255))
        d.text((x, y), text, font=font, fill=color + (255,))
    return layer.resize(size, Image.NEAREST)


def fade_bottom(img, start):
    """Alt kısmı karartır: yazı okunsun."""
    w, h = img.size
    shade = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(shade)
    for y in range(start, h):
        d.line([(0, y), (w, y)], fill=int(235 * min(1.0, (y - start) / (h - start) * 1.6)))
    black = Image.new("RGB", (w, h), (3, 1, 2))
    return Image.composite(black, img, shade)


def main():
    os.makedirs(os.path.join(ROOT, "brand"), exist_ok=True)
    raw = Image.open(os.path.join(ROOT, "renders", "banner_raw.png")).convert("RGB")
    raw = fade_bottom(raw, 430)
    out = ps2(raw, 3).convert("RGBA")
    out.alpha_composite(text_layer(out.size, [
        ("PDDL", FONT, 150, BLOOD, 512),
        ("PADROS' DEMONIC DICE LAND", SANS, 33, BONE, 604),
    ], 3))
    out.convert("RGB").save(os.path.join(ROOT, "brand", "banner.png"))

    raw = Image.open(os.path.join(ROOT, "renders", "logo_raw.png")).convert("RGB")
    raw = fade_bottom(raw, 360)
    out = ps2(raw, 4).convert("RGBA")
    out.alpha_composite(text_layer(out.size, [("PDDL", FONT, 128, BLOOD, 446)], 4))
    out.convert("RGB").save(os.path.join(ROOT, "brand", "logo.png"))
    out.convert("RGB").resize((256, 256), Image.NEAREST).save(os.path.join(ROOT, "brand", "icon-256.png"))
    print("brand/ hazır")


if __name__ == "__main__":
    main()
