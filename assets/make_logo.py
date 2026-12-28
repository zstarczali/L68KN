"""Draws assets/logo.png, icon.png and social.png: pixel letters with a copper gradient. Needs Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
LETTERS = {
    "L": ["XX.....", "XX.....", "XX.....", "XX.....", "XX.....", "XX.....", "XX.....", "XXXXXXX", "XXXXXXX"],
    "6": [".XXXXX.", "XXXXXXX", "XX.....", "XXXXXX.", "XXXXXXX", "XX...XX", "XX...XX", "XXXXXXX", ".XXXXX."],
    "8": [".XXXXX.", "XXXXXXX", "XX...XX", "XXXXXXX", ".XXXXX.", "XX...XX", "XX...XX", "XXXXXXX", ".XXXXX."],
    "K": ["XX...XX", "XX..XX.", "XX.XX..", "XXXX...", "XXXX...", "XXXXX..", "XX.XXX.", "XX..XXX", "XX...XX"],
    "N": ["XX...XX", "XXX..XX", "XXXX.XX", "XXXXXXX", "XX.XXXX", "XX..XXX", "XX...XX", "XX...XX", "XX...XX"],
}
STOPS = [(0, (72, 92, 240)), (.3, (168, 72, 232)), (.55, (240, 64, 120)), (.8, (255, 128, 32)), (1, (255, 212, 48))]


def copper(t):
    for (a, c), (b, d) in zip(STOPS, STOPS[1:]):
        if t <= b:
            f = (t - a) / (b - a)
            return tuple(round(x + (y - x) * f) for x, y in zip(c, d))
    return STOPS[-1][1]


def word(text, p, bars=True):
    """`text` in pixels of p x p, every fourth of a pixel row with its own colour, like a copper list."""
    w, h = (len(text) * 8 - 1) * p, 9 * p
    im = Image.new("RGBA", (w, h + (3 * p if bars else 0)))
    d = ImageDraw.Draw(im)
    step = max(1, p // 4)
    for n, letter in enumerate(text):
        for y, row in enumerate(LETTERS[letter]):
            for x, c in enumerate(row):
                if c == "X":
                    l = (n * 8 + x) * p
                    for s in range(0, p, step):
                        top = y * p + s
                        d.rectangle([l, top, l + p - 1, min(top + step, (y + 1) * p) - 1], copper(top / h) + (255,))
    if bars:
        for i in range(p):                            # a copper bar under the letters
            d.line([0, h + p + i, w, h + p + i], copper(i / p) + (255,))
    return im


logo = word("L68KN", 28)
big = Image.new("RGBA", (1200, 367))
big.alpha_composite(logo, ((1200 - logo.width) // 2, (367 - logo.height) // 2))
big.save(HERE / "logo.png", optimize=True)

icon = Image.new("RGBA", (256, 256))
d = ImageDraw.Draw(icon)
d.rounded_rectangle([0, 0, 255, 255], 48, (18, 18, 36, 255))
t = word("68", 14)
icon.alpha_composite(t, ((256 - t.width) // 2, (256 - t.height) // 2))
icon.save(HERE / "icon.png", optimize=True)

social = Image.new("RGBA", (1200, 630), (16, 16, 32, 255))
glow = Image.new("RGBA", social.size)
glow.alpha_composite(logo, ((1200 - logo.width) // 2, 150))
social.alpha_composite(glow.filter(ImageFilter.GaussianBlur(40)))
social.alpha_composite(logo, ((1200 - logo.width) // 2, 150))
social.convert("RGB").save(HERE / "social.png", optimize=True)
