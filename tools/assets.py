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
