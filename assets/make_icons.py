"""Makes the Workbench icons in this directory: l68ide.info and l68wb.info (the editor), l68paint.info, l68map.info,
l68win.info, program.icon (for the programs on the disks that the editor makes), Install.info, examples.info
(a drawer), disk.info (the floppy) and drawer.icon, which becomes the .info of the drawer L68KN is
installed in (it is not called .info: the Workbench would show a drawer that is not there). Plain Python.

Four colours, as every Workbench knows them. 1.3 has 0 blue, 1 white, 2 black, 3 orange;
2.0 and newer 0 grey, 1 black, 2 white, 3 blue: 1 and 2 are always far apart, 3 is the tile."""
import os, struct
HERE = os.path.dirname(os.path.abspath(__file__))
DISK, DRAWER, TOOL, PROJECT = 1, 2, 3, 4
FONT = {"L": "10000 10000 10000 10000 10000 10000 11111", "6": "01110 10000 10000 11110 10001 10001 01110",
        "8": "01110 10001 10001 01110 10001 10001 01110", "K": "10001 10010 10100 11000 10100 10010 10001",
        "N": "10001 11001 11001 10101 10011 10011 10001"}


class Picture:
    def __init__(self, w, h):
        self.w, self.h, self.p = w, h, [[0] * w for _ in range(h)]

    def box(self, x, y, w, h, c):
        for j in range(max(y, 0), min(y + h, self.h)):
            for i in range(max(x, 0), min(x + w, self.w)):
                self.p[j][i] = c

    def text(self, s, x, y, sx, sy, c):
        for k, ch in enumerate(s):
            for j, row in enumerate(FONT[ch].split()):
                for i, b in enumerate(row):
                    if b == "1":
                        self.box(x + (k * 6 + i) * sx, y + j * sy, sx, sy, c)

    def frame(self, x, y, w, h, light, dark):
        self.box(x, y, w, 1, light)
        self.box(x, y, 2, h, light)
        self.box(x, y + h - 1, w, 1, dark)
        self.box(x + w - 2, y, 2, h, dark)

    def stripes(self, x, y, w, h):
        """The slanted stripes of the logo; four of them, in two colours by turns."""
        for j in range(h):
            for i in range(4):
                self.box(x + i * w + (h - 1 - j) * 2, y + j, w - 2, 1, 1 + i % 2)

    def image(self):
        words = (self.w + 15) // 16
        planes = b""
        for d in range(2):
            for row in self.p:
                bits = "".join(str(c >> d & 1) for c in row).ljust(words * 16, "0")
                planes += int(bits, 2).to_bytes(words * 2, "big")
        return struct.pack(">5hI2BI", 0, 0, self.w, self.h, 2, 1, 3, 0, 0) + planes


def icon(name, kind, pic, tool=None, window=None, stack=4096, types=()):
    """A DiskObject: the gadget, the window of a drawer or disk, the picture, the default tool."""
    d = struct.pack(">2H", 0xE310, 1)
    d += struct.pack(">I4h3H5IHI", 0, 0, 0, pic.w, pic.h + 1, 5, 3, 1, 1, 0, 0, 0, 0, 0, 0)
    d += struct.pack(">2B2I2i3I", kind, 0, 1 if tool else 0, 1 if types else 0, -0x80000000, -0x80000000, 1 if window else 0, 0, stack)
    assert len(d) == 78
    if window:
        # NewWindow: place, pens, IDCMP, flags, five pointers, sizes, the Workbench screen; then the scroll place
        d += struct.pack(">4h2B2I5I4H", *window, 255, 255, 0, 0x0240027F, 0, 0, 0, 0, 0, 90, 40, 65535, 65535, )
        d += struct.pack(">H2i", 1, 0, 0)
        assert len(d) == 78 + 56
    d += pic.image()
    if tool:
        d += struct.pack(">I", len(tool) + 1) + tool.encode() + b"\0"
    if types:
        d += struct.pack(">I", len(types) * 4 + 4) + b"".join(struct.pack(">I", len(t) + 1) + t.encode() + b"\0" for t in types)
    open(os.path.join(HERE, name), "wb").write(d)


def tile(w=64, h=31):
    p = Picture(w, h)
    p.box(0, 0, w, h, 3)
    p.frame(0, 0, w, h, 2, 1)
    return p


# the editor: "68" on the tile, with the stripes
p = tile()
for x, y, c in [(12, 5, 1), (10, 4, 2)]:
    p.text("68", x, y, 4, 2, c)
p.stripes(9, 21, 11, 6)
icon("l68ide.info", TOOL, p)

# the editor on a Workbench screen: the same in a window. l68wb.icon is for the hard disk, where l68wb is a
# program; on the floppy there is only room for a project that starts l68ide
p = Picture(64, 31)
p.box(0, 0, 64, 31, 3)
p.frame(0, 0, 64, 31, 2, 1)
p.box(2, 1, 60, 5, 2)
p.box(5, 2, 4, 3, 1)
p.box(13, 2, 34, 1, 1)
p.box(13, 4, 34, 1, 1)
p.box(51, 2, 4, 3, 1)
p.box(2, 6, 60, 1, 1)
for x, y, c in [(12, 10, 1), (10, 9, 2)]:
    p.text("68", x, y, 4, 2, c)
p.stripes(9, 25, 11, 4)
icon("l68wb.icon", TOOL, p)
icon("l68wb.info", PROJECT, p, tool=":l68ide")

# the paint program: big pixels and a pencil
p = tile()
for y, row in enumerate(["..11..", ".1221.", "112211", "1.22.1"]):
    for x, c in enumerate(row):
        if c != ".":
            p.box(9 + x * 5, 6 + y * 5, 4, 4, int(c))
for i in range(14):
    p.box(38 + i, 24 - i, 6, 1, 2 if i > 2 else 1)
    p.box(37 + i, 24 - i, 1, 1, 1)
    p.box(44 + i, 24 - i, 1, 1, 1)
icon("l68paint.info", TOOL, p, stack=8000)

# the map program: tiles
p = tile()
for y in range(4):
    for x in range(8):
        c = [2, 1, 2, 2, 1, 2, 2, 1][(x + y * 3) % 8]
        p.box(9 + x * 6, 5 + y * 6, 5, 5, c)
        if c == 2 and (x * y) % 3 == 1:
            p.box(10 + x * 6, 6 + y * 6, 3, 3, 1)
icon("l68map.info", TOOL, p, stack=8000)

# the window program: a window with a list, a check mark and a button
p = tile()
p.box(8, 4, 48, 23, 1)
p.box(10, 5, 44, 21, 0)
p.box(10, 5, 44, 4, 2)
p.box(12, 6, 4, 2, 1)
p.box(48, 6, 4, 2, 1)
p.box(14, 11, 18, 12, 1)
p.box(16, 12, 14, 10, 2)
for i in range(3):
    p.box(18, 13 + i * 3, 10 - i * 2, 1, 1)
p.box(36, 11, 4, 3, 1)
p.box(42, 12, 8, 1, 1)
p.box(36, 18, 14, 5, 1)
p.box(38, 19, 10, 3, 2)
icon("l68win.info", TOOL, p, stack=8000)

# a program made with L68KN: a joystick
p = tile()
p.box(18, 20, 28, 6, 1)
p.box(20, 21, 24, 4, 2)
p.box(30, 9, 4, 12, 1)
p.box(27, 4, 10, 7, 1)
p.box(28, 5, 8, 5, 2)
p.box(22, 18, 6, 3, 1)
icon("program.icon", TOOL, p, stack=8000)

# the script for the Installer of the system: an arrow into a hard disk
p = tile()
p.box(27, 3, 10, 8, 2)
for i in range(6):
    p.box(18 + i * 2, 11 + i, 28 - i * 4, 1, 2)
p.box(10, 19, 44, 8, 1)
p.box(12, 20, 40, 6, 2)
p.box(44, 22, 6, 2, 1)
icon("Install.info", PROJECT, p, tool="Installer", stack=10000, types=("APPNAME=L68KN", "MINUSER=NOVICE", "DEFUSER=AVERAGE"))
# the same for the disks that the editor and l68knc --setup make
icon("setup.icon", PROJECT, p, tool="Installer", stack=10000, types=("MINUSER=NOVICE", "DEFUSER=AVERAGE"))

# the drawers
def drawer(h=26):
    p = Picture(64, h)
    p.box(4, 0, 56, 6, 1)
    p.box(6, 1, 52, 5, 2)
    p.box(0, 6, 64, h - 6, 3)
    p.frame(0, 6, 64, h - 6, 2, 1)
    p.box(26, h - 5, 12, 2, 1)
    return p


p = drawer()
p.box(14, 10, 36, 10, 2)
p.text("L68KN", 18, 11, 1, 1, 1)
icon("examples.info", DRAWER, p, window=(40, 30, 420, 140))
p = drawer(31)
for x, y, c in [(10, 10, 1), (8, 9, 2)]:
    p.text("68", x, y, 2, 2, c)
p.stripes(33, 14, 7, 6)
icon("drawer.icon", DRAWER, p, window=(40, 30, 420, 140))

# the floppy
p = Picture(50, 27)
p.box(0, 0, 50, 27, 3)
p.frame(0, 0, 50, 27, 2, 1)
p.box(12, 1, 26, 8, 2)
p.box(28, 2, 6, 6, 1)
p.box(7, 12, 36, 14, 2)
p.text("L68KN", 11, 14, 1, 1, 1)
p.box(10, 23, 30, 1, 1)
icon("disk.info", DISK, p, tool="SYS:System/DiskCopy", window=(20, 20, 420, 140))
