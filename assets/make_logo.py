"""Draws the logo in the style of LZ80N's: logo.png, emblem.png (tile with the name) and icon.png
(tile with "68"). Needs Pillow."""
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
H, SHEAR, GAP = 1000, 0.47, 50                       # letters: height, slant, distance, before scaling
ORANGE, BLACK = (255, 128, 0), (0, 0, 0)
STRIPE = [(232, 0, 24), (252, 212, 0), (0, 184, 16), (0, 136, 255)]
GLOW = [(255, 32, 80), (255, 210, 0), (32, 255, 0), (0, 190, 255)]


def glyph(c):
    """One upright letter as a mask, and its width."""
    w = {"L": 960, "6": 900, "8": 900, "K": 1000, "N": 1080}[c]
    m = Image.new("L", (w + 200, H + 200))
    d = ImageDraw.Draw(m)
    r = lambda x, y, x2, y2, k, f=255, **a: d.rounded_rectangle([x + 100, y + 100, x2 + 100, y2 + 100], k, f, **a)
    p = lambda *q: d.polygon([(x + 100, y + 100) for x, y in q], 255)
    if c == "L":
        p((0, 0), (340, 0), (340, 765), (w, 765), (w, H), (0, H))
    elif c == "6":
        r(0, 0, 900, H, 290)
        r(500, 0, 900, 300, 50)
        d.rectangle([400, 320, 1100, 480], 0)
        r(290, 220, 960, 385, 60, 0)
        d.rectangle([860, 480, 1100, 760], 0)
        r(300, 385, 900, H, 270)
        r(290, 600, 610, 785, 70, 0)
    elif c == "8":
        r(35, 0, 865, 560, 235)
        r(0, 440, 900, H, 260)
        r(310, 215, 600, 385, 75, 0)
        r(290, 600, 610, 785, 75, 0)
    elif c == "K":
        p((0, 0), (310, 0), (310, H), (0, H))
        p((590, 0), (980, 0), (590, 480), (1000, H), (610, H), (290, 640), (290, 370))
    elif c == "N":
        p((0, 0), (320, 0), (770, 560), (770, 0), (1080, 0), (1080, H), (780, H), (310, 430), (310, H), (0, H))
    # round every corner a little
    m = m.filter(ImageFilter.GaussianBlur(20)).point(lambda v: 255 if v > 127 else 0)
    return m, w


def word(text, height):
    """Slanted letters: a mask for each, on one canvas of the final size (drawn big, then reduced)."""
    x, places = 0, []
    for c in text:
        m, w = glyph(c)
        places.append((m, x))
        x += w + GAP
    size = (int(x - GAP + H * SHEAR) + 200, H + 200)
    out = []
    for m, px in places:
        full = Image.new("L", size)
        full.paste(m, (px, 0))
        full = full.transform(size, Image.AFFINE, (1, SHEAR, -SHEAR * (H + 100), 0, 1, 0), Image.BICUBIC)
        k = height / H
        out.append(full.resize((round(size[0] * k), round(size[1] * k)), Image.LANCZOS))
    return out


def flat(mask, colour):
    im = Image.new("RGBA", mask.size, colour + (0,))
    im.putalpha(mask)
    return im


def stripe(size, box, s=4):
    """The neon stripe: four fields, white edges, a glow in the colour of each field."""
    x, y, w, h = [v * s for v in box]
    big = (size[0] * s, size[1] * s)
    sl = h * 1.12
    quad = lambda a, b: [(x + sl + (w - sl) * a, y), (x + sl + (w - sl) * b, y), (x + (w - sl) * b, y + h), (x + (w - sl) * a, y + h)]
    cuts = [0, .226, .45, .69, 1]
    glow = Image.new("RGBA", big, (0, 0, 0, 0))
    body = Image.new("RGBA", big, (0, 0, 0, 0))
    edge = Image.new("L", big)
    for i in range(4):
        q = quad(cuts[i], cuts[i + 1])
        layer = Image.new("L", big)
        ImageDraw.Draw(layer).polygon(q, 255)
        layer = layer.filter(ImageFilter.GaussianBlur(h * .16)).point(lambda v: min(255, int(v * 1.5)))
        glow = Image.alpha_composite(glow, flat(layer, GLOW[i]))
        ImageDraw.Draw(body).polygon(q, STRIPE[i] + (255,))
        ImageDraw.Draw(edge).line(q + q[:1], 255, max(2, int(h * .055)), "curve")
    glow = glow.resize(size, Image.LANCZOS)
    body = Image.alpha_composite(body, flat(edge.filter(ImageFilter.GaussianBlur(h * .06)).point(lambda v: int(v * .5)), (255, 255, 255)))
    body = Image.alpha_composite(body, flat(edge, (255, 255, 255))).resize(size, Image.LANCZOS)
    return Image.alpha_composite(glow, body)


def lettering(size, text, x, y, height, outline=False):
    im = Image.new("RGBA", size)
    for i, m in enumerate(word(text, height)):
        full = Image.new("L", size)
        full.paste(m, (round(x - height * .1), round(y - height * .1)))
        black = text[i] == "L"
        if black and outline:                         # the black letter needs an edge on dark pages
            wide = full.filter(ImageFilter.GaussianBlur(1.6)).point(lambda v: min(255, v * 5))
            im = Image.alpha_composite(im, flat(wide, (150, 150, 165)))
        im = Image.alpha_composite(im, flat(full, BLACK if black else ORANGE))
    return im


def width(text, height):
    ms = word(text, height)
    return ms[0].width - .2 * height


def tile(n):
    """The glossy purple tile."""
    s = 1024
    g = Image.new("RGB", (s, s))
    px = g.load()
    for j in range(s):
        for i in range(s):
            t = (i + j) / (2 * s)                      # from the left top to the right bottom
            a, b = (72, 0, 136), (30, 0, 76)
            c = [a[k] + (b[k] - a[k]) * t for k in range(3)]
            e = (i * .87 + j) / s - .93                # the bright streak along the other diagonal
            if e < 0:
                f = max(0, 1 + e * 3.2) ** 3 * .75
                c = [c[k] + ((190, 0, 255)[k] - c[k]) * f for k in range(3)]
            px[i, j] = tuple(int(v) for v in c)
    mask = Image.new("L", (s * 2, s * 2))
    ImageDraw.Draw(mask).rounded_rectangle([4, 4, 2 * s - 5, 2 * s - 5], 280, 255)
    mask = mask.resize((s, s), Image.LANCZOS)
    inner = Image.new("L", (s, s))
    ImageDraw.Draw(inner).rounded_rectangle([9, 9, s - 10, s - 10], 132, 255)
    rim = ImageChops.subtract(mask, inner.filter(ImageFilter.GaussianBlur(7)))
    im = Image.alpha_composite(g.convert("RGBA"), flat(rim, (214, 40, 255)))
    im.putalpha(mask)
    return im.resize((n, n), Image.LANCZOS)


def logo():
    size, h = (1200, 367), 186
    x = (1200 - width("L68KN", h)) / 2
    w = width("L68KN", h)
    s = stripe(size, (x + w * .1, 260, w * .76, 74))
    return Image.alpha_composite(s, lettering(size, "L68KN", x, 34, h, True))


def emblem(text, part, n=1024):
    im = tile(n)
    h = 100
    h = h * n * part / width(text, h)
    w = width(text, h)
    x, y = (n - w) / 2, n * .47 - h * .72
    letters = lettering((n, n), text, x, y, h)
    shadow = flat(letters.getchannel("A").filter(ImageFilter.GaussianBlur(n * .018)), (0, 0, 0))
    im = Image.alpha_composite(im, shadow)
    im = Image.alpha_composite(im, stripe((n, n), (int(x + w * .1), int(y + h * 1.17), int(w * .76), int(h * .38)), 2))
    return Image.alpha_composite(im, letters)


logo().save(HERE / "logo.png", optimize=True)
emblem("L68KN", .87).save(HERE / "emblem.png", optimize=True)
emblem("68", .78).resize((256, 256), Image.LANCZOS).save(HERE / "icon.png", optimize=True)
