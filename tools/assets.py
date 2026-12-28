"""Draw the pictures and the sound of the examples (examples/assets)."""
import math, os, random, struct, wave
from PIL import Image, ImageDraw
out = os.path.join(os.path.dirname(__file__), "..", "examples", "assets")
os.makedirs(out, exist_ok=True)
random.seed(1)

def ball(size, base):
    im = Image.new("RGBA", (size, size))
    r = size / 2
    for y in range(size):
        for x in range(size):
            dx, dy = (x + .5 - r) / r, (y + .5 - r) / r
            d = dx * dx + dy * dy
            if d <= 1:
                l = max(0.15, (-dx - dy) * .45 + math.sqrt(1 - d) * .7)
                s = max(0, l - .85) * 4
                l = round(l * 8) / 8
                im.putpixel((x, y), tuple(min(255, int(c * l + 255 * s * .5)) for c in base) + (255,))
    return im
red = ball(32, (255, 70, 40))

# a ship in four frames of 16 x 16: only the flame moves
im = Image.new("RGBA", (64, 16))
d = ImageDraw.Draw(im)
for f in range(4):
    x = f * 16
    d.polygon([(x + 7, 0), (x + 8, 0), (x + 13, 11), (x + 2, 11)], (90, 150, 255, 255))
    d.rectangle((x + 7, 4, x + 8, 7), (255, 255, 255, 255))
    d.line((x + 7, 12, x + 7, 12 + f % 3 + 1), (255, 160, 0, 255))
    d.line((x + 8, 12, x + 8, 12 + (f + 1) % 3 + 1), (255, 160, 0, 255))
im.save(f"{out}/ship.png")

# a landscape of 320 x 256 for colours 0-31
im = Image.new("RGB", (320, 256))
px = im.load()
hills = [(150, 14, 47, (60, 50, 110)), (178, 18, 71, (40, 70, 80)), (210, 12, 37, (20, 60, 40))]
for x in range(320):
    for y in range(256):
        k = min(1, y / 170)
        k = round(k * 14) / 14
        c = (int(30 + 210 * k), int(30 + 90 * k), int(90 + 20 * k))
        if (x - 230) ** 2 + (y - 105) ** 2 < 26 ** 2:
            c = (255, 230, 130)
        for h, a, w, col in hills:
            if y > h + a * math.sin(x / w * 2) + a / 2 * math.sin(x / w * 5.3 + h):
                c = col
        px[x, y] = c
# the picture and the ball share a palette: 1-23 the landscape, 24-31 the ball
hq = im.quantize(23)
rq = red.convert("RGB").quantize(8)
pal = [0, 0, 0] + (hq.getpalette() + [0] * 69)[:69] + (rq.getpalette() + [0] * 24)[:24]
def indexed(q, first, name, mask=None):
    p = Image.new("P", q.size)
    p.putdata([v + first if mask is None or m >= 128 else 0
               for v, m in zip(q.getdata(), mask.getdata() if mask else q.getdata())])
    p.putpalette(pal)
    p.save(f"{out}/{name}.png", **({"transparency": 0} if mask else {}))
indexed(hq, 1, "hills")
indexed(rq, 24, "ball", red.getchannel("A"))

# a drum: a falling sine and some noise
rate = 11025
with wave.open(f"{out}/drum.wav", "wb") as w:
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(rate)
    ph, data = 0, b""
    for i in range(rate // 3):
        t = i / rate
        ph += 2 * math.pi * (50 + 130 * math.exp(-t * 25)) / rate
        v = math.sin(ph) * math.exp(-t * 9) + random.uniform(-.4, .4) * math.exp(-t * 60)
        data += struct.pack("<h", int(max(-1, min(1, v)) * 30000))
    w.writeframes(data)

# a tune in the ProTracker format: lead, bass, chords, drums
def period(n):  # 0 = C-1 of ProTracker
    return [856, 808, 762, 720, 678, 640, 604, 570, 538, 508, 480, 453, 428, 404, 381, 360, 339, 320, 302, 285, 269, 254, 240, 226,
            214, 202, 190, 180, 170, 160, 151, 143, 135, 127, 120, 113][n]
def tone(f, n=32):
    return bytes(int(max(-1, min(1, f(i / n))) * 110) & 255 for i in range(n))
def drum(n, f):
    return bytes(2) + bytes(int(max(-1, min(1, f(i / 8287))) * 120) & 255 for i in range(n - 2))
def kick():
    ph = [0]
    def f(t):
        ph[0] += 2 * math.pi * (45 + 160 * math.exp(-t * 30)) / 8287
        return math.sin(ph[0]) * math.exp(-t * 11)
    return drum(2400, f)
samples = [  # name, data, volume, loops
    ("lead", tone(lambda x: .75 if x < .25 else -.35), 40, True),
    ("bass", tone(lambda x: 1 - 2 * x), 56, True),
    ("chord", tone(lambda x: .6 * math.sin(2 * math.pi * x) + .3 * math.sin(6 * math.pi * x)), 34, True),
    ("kick", kick(), 64, False),
    ("snare", drum(2200, lambda t: random.uniform(-1, 1) * math.exp(-t * 16)), 48, False),
    ("hat", drum(700, lambda t: random.uniform(-1, 1) * math.exp(-t * 60)), 30, False)]
chords = [(9, 0x37), (5, 0x47), (0, 0x47), (7, 0x47)]  # Am F C G: root, arpeggio
lead1 = "e4 . a4 . c5 . b4 a4 | f4 . a4 . c5 . d5 c5 | g4 . c5 . e5 . d5 c5 | d5 . b4 . g4 . a4 b4"
lead2 = "a5 . g5 e5 . d5 e5 . | f5 . e5 c5 . a4 c5 . | e5 . d5 c5 . g4 c5 . | d5 . e5 d5 b4 . g4 ."
note = lambda s: {"c": 0, "d": 2, "e": 4, "f": 5, "g": 7, "a": 9, "b": 11}[s[0]] + 12 * (int(s[1]) - 3)
def pattern(lead, drums, bass):
    rows = [[(0, None, 0, 0)] * 4 for _ in range(64)]
    for bar, (root, arp) in enumerate(chords):
        r0 = bar * 16
        rows[r0][2] = (3, root + 12, 0, arp)
        for r in range(1, 16):
            rows[r0 + r][2] = (0, None, 0, arp) if r < 12 else (0, None, 0xA, 3)
        if bass:
            for r in range(0, 16, 2):
                rows[r0 + r][1] = (2, root + (12 if r % 8 == 6 else 0), 0, 0)
                rows[r0 + r + 1][1] = (0, None, 0xA, 8)
        if lead:
            for k, w in enumerate(lead.split("|")[bar].split()):
                if w != ".":
                    rows[r0 + k * 2][0] = (1, note(w), 0, 0)
                else:
                    rows[r0 + k * 2][0] = (0, None, 4, 0x54)
                rows[r0 + k * 2 + 1][0] = (0, None, 0xA, 2)
        if drums:
            for r in range(16):
                s = {0: 4, 10: 4, 4: 5, 12: 5}.get(r, 6 if r % 2 == 0 else 0)
                if s:
                    rows[r0 + r][3] = (s, 12, 0, 0)
    out = b""
    for row in rows:
        for s, n, fx, par in row:
            p = 0 if n is None else period(n)
            out += bytes([s & 0xf0 | p >> 8, p & 255, (s & 15) << 4 | fx, par])
    return out
patterns = [pattern(None, False, True), pattern(lead1, True, True), pattern(lead2, True, True)]
order = [0, 1, 1, 2, 1, 2]
mod = b"l68kn tune".ljust(20, b"\0")
for i in range(31):
    name, data, vol, loop = samples[i] if i < len(samples) else ("", b"", 0, False)
    mod += name.encode().ljust(22, b"\0") + struct.pack(">HBBHH", len(data) // 2, 0, vol, 0, len(data) // 2 if loop else 1)
mod += bytes([len(order), 127]) + bytes(order).ljust(128, b"\0") + b"M.K." + b"".join(patterns) + b"".join(s[1] for s in samples)
open(f"{out}/tune.mod", "wb").write(mod)

# a flying saucer of 32 x 20 in 4 frames with 15 colours: the lamps go round
im = Image.new("RGBA", (128, 20))
d = ImageDraw.Draw(im)
metal = [(60, 60, 90), (90, 90, 125), (125, 125, 160), (165, 165, 195), (205, 205, 230)]
for f in range(4):
    x = f * 32
    for k, c in enumerate([(20, 60, 110), (40, 110, 170), (90, 170, 220), (190, 235, 255)]):
        d.ellipse((x + 9 + k * 2, k, x + 22 - k, 12 - k), c + (255,))
    for k, c in enumerate(metal):
        d.ellipse((x + k * 2, 7 + k // 2, x + 31 - k * 2, 16 - k), c + (255,))
    for k in range(5):
        c = [(255, 60, 40), (255, 160, 0), (255, 240, 60), (60, 230, 90)][(k + f) % 4]
        d.rectangle((x + 4 + k * 5, 12, x + 5 + k * 5, 13), c + (255,))
    d.polygon([(x + 13, 17), (x + 18, 17), (x + 20, 19), (x + 11, 19)], (110, 40, 160, 255))
im.save(f"{out}/saucer.png")

# hardware sprites for the shooter: the player's ship of 32 x 32 in 3 frames, from its four pieces
# in ships.png, and a missile with 3 colours in 2 frames
sheet = Image.open(f"{out}/ships.png").convert("RGBA")
def piece(n):
    return sheet.crop((n % 8 * 16, n // 8 * 16, n % 8 * 16 + 16, n // 8 * 16 + 16))
im = Image.new("RGBA", (96, 32))
for n in range(12):
    im.paste(piece(n), (n // 4 * 32 + n % 2 * 16, n % 4 // 2 * 16))
im.save(f"{out}/fighter.png")
im = Image.new("RGBA", (32, 16))
colours = [(242, 252, 253), (112, 205, 246), (239, 129, 35)]
for n in range(2):
    p = piece(22 + n)
    p.putdata([min(colours, key=lambda c: sum((a - b) ** 2 for a, b in zip(c, q))) + (255,) if q[3] else (0, 0, 0, 0)
               for q in p.getdata()])
    im.paste(p, (n * 16, 0))
im.save(f"{out}/missile.png")

# a picture as Deluxe Paint writes it: a lake at night in 32 colours
from iff import chunk, ilbm
w, h = 320, 200
im = Image.new("RGB", (w, h))
px = im.load()
stars = {(random.randrange(w), random.randrange(90)) for _ in range(90)}
for y in range(h):
    for x in range(w):
        m = 2 * 118 - y if y > 118 else y           # the lake mirrors the sky
        k = m / 118
        c = (int(10 + 120 * k ** 3), int(10 + 50 * k * k), int(50 + 70 * k))
        if (x, m) in stars and y < 118: c = (255, 255, 220)
        sx = x + (round(2 * math.sin(y * 1.7)) if y > 118 else 0)
        if (sx - 235) ** 2 + (m - 42) ** 2 < 24 ** 2: c = (250, 240, 200) if (sx - 226) ** 2 + (m - 36) ** 2 > 6 ** 2 else (215, 200, 165)
        ridge = 88 - 26 * abs(math.sin(sx / 41)) - 9 * abs(math.sin(sx / 13 + 1))
        if m > ridge: c = (14, 20, 44) if m > ridge + 3 else (60, 70, 110)
        if y > 118: c = tuple(v * 3 // 4 for v in c[:2]) + (min(255, c[2] * 3 // 4 + 26),)
        px[x, y] = c
q = im.quantize(32, dither=Image.Dither.NONE)
p = (q.getpalette() + [0] * 96)[:96]
p = [tuple(p[i:i + 3]) for i in range(0, 96, 3)]
dark = sorted(range(32), key=lambda i: sum(p[i]))       # colour 0 is the border: the darkest one
ilbm(f"{out}/lake.iff", w, h, 5, [dark.index(v) for v in q.getdata()], [p[i] for i in dark])

# a bell as an 8SVX sound
rate = 11000
data = bytes(int(100 * sum(a * math.sin(2 * math.pi * f * i / rate) * math.exp(-i / rate * z) for f, a, z in
             [(523, .4, 3), (1254, .25, 5), (1568, .2, 6), (2813, .1, 9)])) & 255 for i in range(rate))
vhdr = struct.pack(">IIIHBBI", len(data), 0, 0, rate, 1, 0, 65536)
open(f"{out}/bell.8svx", "wb").write(chunk(b"FORM", b"8SVX" + chunk(b"VHDR", vhdr) + chunk(b"BODY", data)))
