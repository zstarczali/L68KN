"""Make the IFF files in compiler/testdata, each with a PNG or WAV of the same contents."""
import math, os, struct, wave
from PIL import Image
from iff import chunk, ilbm as picture
out = os.path.join(os.path.dirname(__file__), "..", "compiler", "testdata")

def ilbm(name, *a, **more):
    picture(f"{out}/{name}.iff", *a, **more)

def png(name, w, h, pixels, palette, **more):
    im = Image.new("P", (w, h))
    im.putpalette(sum(palette, ()))
    im.putdata(pixels)
    im.save(f"{out}/{name}.png", **more)

pal = [(i * 8, 255 - i * 7, i * 53 % 256) for i in range(32)]
w, h = 37, 20
pix = [(x // 5 + y * (x > 20)) % 32 for y in range(h) for x in range(w)]
ilbm("same1", w, h, 5, pix, pal)
png("same1", w, h, pix, pal)
clear = [3 if (x + y) % 9 == 0 else p for (p, (x, y)) in zip(pix, [(x, y) for y in range(h) for x in range(w)])]
ilbm("same2", w, h, 5, clear, pal, masking=2, clear=3, packed=False)
png("same2", w, h, clear, pal, transparency=3)
# a mask of its own: in the PNG the clear pixels have a colour more
keep = [int((x * y) % 7 != 0) for y in range(h) for x in range(w)]
ilbm("mask", w, h, 5, pix, pal, masking=1, mask=keep)
# half-brite: 64 colours from 32
ehb = [(x + y) % 64 for y in range(h) for x in range(w)]
ilbm("same3", w, h, 6, ehb, pal, camg=0x80)
png("same3", w, h, ehb, pal + [tuple(v // 2 for v in c) for c in pal])
# three frames of a sprite 32 wide with 16 colours, the first one is clear
w, h = 96, 12
spr = [(x // 4 + y) % 16 for y in range(h) for x in range(w)]
ilbm("sprite_iff", w, h, 4, spr, pal[:16])
png("sprite_same", w, h, spr, pal[:16], transparency=0)

steps = [-34, -21, -13, -8, -5, -3, -2, -1, 0, 1, 2, 3, 5, 8, 13, 21]
want = [round(math.sin(i / 7) * 90 + math.sin(i / 3) * 20) for i in range(1500)]
v, codes, sound = 0, [], []
for s in want:
    k = min(range(16), key=lambda k: abs(max(-1000, v + steps[k]) - s))
    v += steps[k]
    codes.append(k)
    sound.append(v)
def svx(name, body, packed):
    vhdr = struct.pack(">IIIHBBI", 1500, 0, 0, 8000, 1, packed, 65536)
    open(f"{out}/{name}.8svx", "wb").write(chunk(b"FORM", b"8SVX" + chunk(b"VHDR", vhdr) + chunk(b"BODY", body)))
svx("snd1", bytes(s & 255 for s in sound), 0)
svx("snd2", b"\0\0" + bytes(a << 4 | b for a, b in zip(codes[::2], codes[1::2])), 1)
with wave.open(f"{out}/snd.wav", "wb") as f:
    f.setparams((1, 1, 8000, 0, "NONE", ""))
    f.writeframes(bytes(s + 128 for s in sound))
