# The L68KN manual

L68KN is a small language that looks like Lua and compiles to 68000 machine code. The same compiler runs on
a PC and on the Amiga. This manual is also the help of the editor on the Amiga: F1 on a word opens it at the
place where the word is explained. Every function of the library is described in [library.md](library.md).

## 1. Getting started

<!-- l68knc l68ide -->

**On the Amiga** start from the L68KN floppy. The editor opens; Ctrl O shows the programs on the disk,
Ctrl R compiles and runs the one in the editor. An Amiga 500 with Kickstart 1.3 and 1 MB of memory is enough.
In the file window Return opens a file or a directory, Backspace goes to the directory above and Tab to the
list of the drives; a letter jumps to the next name that begins with it, cursor left and right turn the page.

To have L68KN on a hard disk, start the Workbench, put in the L68KN floppy and double-click `Install`. It runs with the
Installer of AmigaOS.

The icon `l68wb` starts the same editor on a screen of the system, as big as the Workbench: its menus are on the right
mouse button, the Workbench and other programs go on beside it, Amiga M goes from screen to screen.

In the Shell, `l68knc prog.l68kn` writes the program `prog`. It is on the second disk, `L68KN2`, with the sources of L68KN.

The editor holds up to 6 texts: Ctrl O and Ctrl N add one, F4 or a click on the names at the top goes to another, Ctrl W closes one.
A click on the scroll bar at the right edge turns the page, its bright part can be pulled with the mouse; the help and the lists have one too.

**Tab finishes names.** Behind the first letters it writes the rest, or shows the names that begin like this, with what a function
wants: go through them with the cursor keys, take one with Return or Tab, or go on typing. It knows the library, your program with
its included files and the other open texts, and behind a point the fields and methods of the variable. Where no name is, Tab makes
spaces. Between the brackets of a function the last row shows what the function wants, the next part is marked.

Ctrl F finds, Ctrl E replaces, F2 lists the functions of the text; type a letter there to jump to a name. Ctrl L formats the code: every line stands
4 spaces in for each block it is in. The debugger, the paint program and disks of your own are in chapter 19.

**On a PC** `l68knc prog.l68kn` does the same, and `l68knc prog.l68kn --adf prog.adf` also makes a floppy image that
starts the program.

```lua
-- a first program
for i = 1, 10 do
    print(i, i * i)
end
```

`print` opens a screen when there is none: 320 x 256 pixels, 32 colours. When the program is through, it waits
for a key or a mouse click, so the result can be read. `exit(0)` ends a program at once.

A program that draws in every frame usually looks like this:

```lua
screen(320, 256, 4)
double_buffer()
long x = 0
while inkey() == 0 and mouse_clicks() == 0 do
    cls(0)
    fill_circle(x, 128, 10, YELLOW)
    flip()
    x = (x + 2) % 320
end
exit(0)
```

## 2. How a program is written

<!-- include -->

A program is a list of lines, run from the top to the bottom. `--` starts a comment that ends with the line.
Line ends have no special meaning: several statements may share a line, and a long one may go on in the next.

Names have letters, digits and `_`; capital and small letters are different. The language uses these words
itself: `and or not true false if then elseif else end while do for break return repeat until function const
struct class extends include asset chipset interrupt asm var` and the names of the types.

Numbers are written as `100`, `$ff` or `0xff` (hexadecimal), `1.5` (a fixed point number) or `'a'` (the
code of a character).

`include "lib/ball.l68kn"` takes in another source file at this place. The path starts at the directory of the file
it stands in, and every file is taken only once, even if several files include it. Functions, classes,
constants and variables of all the files are then known everywhere.

## 3. Types, variables, constants

<!-- bool byte sbyte word sword long fixed string var const true false round enum -->

| Type | Bytes | Values |
|---|---|---|
| `bool` | 1 | `true`, `false` |
| `byte` | 1 | 0 to 255 |
| `sbyte` | 1 | -128 to 127 |
| `word` | 2 | 0 to 65535 |
| `sword` | 2 | -32768 to 32767 |
| `long` | 4 | -2147483648 to 2147483647 |
| `fixed` | 4 | -32768 to 32767.9999, in steps of 1/65536 |
| `string` | 128 | a text of up to 127 characters |

```lua
long score = 0
fixed speed = 1.5
string name = "Amiga"
bool ready                      -- without a value: 0, false or ""
var step = 0.25                 -- var takes the type of the value: fixed
const LIVES = 3
const ALL = LIVES * 2 + 1       -- constants may use constants
```

A variable is known from its line on to the end of its block (`end`, `else`, `until`). One that stands outside all
blocks and functions is global: every function can use it. In a function a name may be used again for
something else.

**Use `long` when in doubt.** The 68000 calculates with it best. The small types are for big arrays.

A value that is too big for a small variable loses its upper bits: `byte(300)` is 44. The name of a type
converts: `long(2.7)` is 2, `fixed(3)` is 3.0, `word(-1)` is 65535. `round(2.7)` is 3. A `fixed` never goes into a whole
number by itself, you have to write `long` or `round`.

The library has constants for the first 16 colours: BLACK WHITE RED GREEN BLUE YELLOW CYAN MAGENTA GREY
DARK_RED DARK_GREEN DARK_BLUE ORANGE PINK BROWN LIGHT_GREY, and names for keys (KEY_ESC) and the joystick
(JOY_LEFT). A program may use such a name for something of its own.

`enum` gives names to numbers that count up from 0, or from a value you write:

```lua
enum UP, DOWN, LEFT, RIGHT end          -- 0 1 2 3
enum RED_KEY = 10, BLUE_KEY end         -- 10 11
long way = LEFT
if way == LEFT then print("left", BLUE_KEY) end
```

## 4. Arrays

<!-- len addr mem_copy mem_fill -->

```lua
long table[100]                         -- table[0] to table[99], all 0
byte map[20][32]                        -- 20 rows with 32 columns
byte prime[] = {2, 3, 5, 7}             -- the size comes from the list
byte glider[3][3] = {{0, 1, 0}, {0, 0, 1}, {1, 1, 1}}
string menu[] = {"Start", "Options", "Quit"}

for i = 0, len(prime) - 1 do table[i] = prime[i] * 10 end
map[2][5] = 1
mem_fill(map, 20 * 32, 0)               -- every byte of it
long copy[100]
mem_copy(table, copy, 100 * 4)          -- lengths are in bytes
print(menu[1], table[3])
```

The first element has the number 0. **An index is not checked while the program runs**: `table[100]`
is memory that belongs to something else. Constant indexes are checked by the compiler.

Lists of values are only possible for global arrays. An array in a function is new and empty in every
call; big ones (some thousand bytes) have to be global.

`len(a)` is the number of elements, `addr(a)` the address of the first one.

## 5. Calculating

<!-- and or not mod shift -->

From the weakest to the strongest:

| Operators | |
|---|---|
| `or` | one of two conditions |
| `and` | both conditions |
| `not` | the opposite of a condition |
| `== ~= < <= > >=` | equal, not equal, less ... ; texts too |
| `\|` | bits: or |
| `~` | bits: exclusive or |
| `&` | bits: and |
| `<< >>` | shift bits to the left, to the right |
| `..` | join texts |
| `+ -` | plus, minus |
| `* / %` | times, divided by, rest |
| `- ~` | in front of a value: the sign, all bits turned round |

```lua
long a = 7 / 2                  -- 3: whole numbers stay whole
fixed b = 7.0 / 2               -- 3.5: one fixed number is enough
long rest = -7 % 4              -- -3: the sign of the left one
long c = 5
c += 2                          -- also -= *= /= %= &= |= <<= >>=
if (c & 1) ~= 0 then print("c is odd") end
print(a, b, rest, c)
```

`x / 0` is -1 and `x % 0` is x; the program does not stop. A division by a constant 0 is an error of the compiler.

A condition is a `bool`, a number is none: write `if x ~= 0 then`, not `if x then`. `and` and `or` look at the
right side only if the left one does not decide: `if i < 10 and table[i] > 0 then` never looks behind
the end of the table.

**fixed.** Multiplying and dividing two of them takes much longer than adding. The result must stay
under 32768: `x * x` is too big from 182 on. `0.001` is stored as 66/65536, so many small steps add up to a
small error.

## 6. Decisions and loops

<!-- if then else elseif end while do for repeat until break continue -->

```lua
long x = 3
if x > 5 then
    print("big")
elseif x == 5 then
    print("five")
else
    print("small")
end

while x > 0 do x -= 1 end

for i = 1, 10 do write(i, " ") end          -- 1 to 10, both included
for i = 10, 0, -2 do write(i, " ") end      -- the step is a constant

repeat                                      -- at least once
    x += 1
until x == 5
```

The counter of a `for` is a new `long` that is known only in the loop. The end is calculated once, before the
loop. If it is already passed, the loop does not run at all: `for i = 3, 1 do`.

`break` leaves the innermost loop. `continue` goes on with its next round:

```lua
for i = 1, 20 do
    if i % 3 ~= 0 then continue end
    print(i)                                -- 3, 6, 9 ...
end
```

## 7. Functions

<!-- function return -->

```lua
function area(long w, long h) -> long
    return w * h
end

function clear(byte a[], long n)            -- any array of bytes
    for i = 0, n - 1 do a[i] = 0 end
end

function hanoi(long n) -> long              -- it may call itself
    if n == 0 then return 0 end
    return 2 * hanoi(n - 1) + 1
end

byte room[50]
clear(room, 50)
print(area(3, 4), hanoi(10))
```

Behind `->` stands the type of the result: a number, a `bool` or a `string`. A function without it returns nothing;
`return` alone leaves it.

Numbers are copied. **Strings, arrays, structs and objects are passed as the thing itself**: what the
function changes is changed for the caller too. An array parameter does not know its length, so give it along.

A function may stand behind the place where it is used. Functions cannot be defined in functions.

The stack has 64 KB. A function that calls itself some thousand times deep, or has large local arrays, can use it
up.

## 8. Structs and classes

<!-- struct class extends self super init virtual -->

A `struct` keeps several values together, a `class` also has functions of its own, its methods.

```lua
struct Point
    long x
    long y
end

class Shape
    Point pos                   -- a struct in a class
    long colour
    function init(long x, long y, long c)
        self.pos.x = x
        self.pos.y = y
        self.colour = c
    end
    function move(long dx, long dy)
        self.pos.x += dx
        self.pos.y += dy
    end
end

class Disc extends Shape        -- has all of Shape, and more
    long radius = 10            -- every new Disc begins with this
    function init(long x, long y, long c, long r)
        super.init(x, y, c)     -- the method of Shape
        self.radius = r
    end
    function draw()
        fill_circle(self.pos.x, self.pos.y, self.radius, self.colour)
    end
end

Disc d
Disc many[10]
d.init(100, 80, RED, 20)
d.move(5, 0)
d.draw()
for i = 0, 9 do
    many[i].init(20 + i * 30, 200, 2 + i, 10)
    many[i].draw()
end
```

`self` is the object the method was called for, and has to be written. `super` is the same object seen as
its parent class.

A field can have a starting value, a constant or a text in quotes; the others begin as 0, `false` or "". `init` is a method like
any other, call it yourself. `a = b` copies a whole struct. A function can take objects as parameters, also those of a child class, but
cannot return them.

**Methods that are replaced.** A child class may have a method with the same name, parameters and result as its
parent. Then every object uses its own one, also where the program only knows that it is some kind of `Shape`:

```lua
class Shape
    string name = "shape"
    function area() -> long return 0 end
    function tell() print(self.name, self.area()) end
end

class Square extends Shape
    long side = 5
    function area() -> long return self.side * self.side end
end

function show(Shape s) s.tell() end     -- takes every kind of Shape

Square q
q.name = "square"
show(q)                                 -- square 25
```

Such a call takes a little longer than a direct one. An array holds objects of one class only, and `a = b` copies what both
have: a `Shape` stays a `Shape`.

## 9. Texts

<!-- string find sub val chr asc str upper lower hex NOT_FOUND -->

```lua
string s = "Score: " .. 500             -- .. joins; numbers become text
s = s .. "!"
print(s, len(s))                        -- 11 characters
print(s[0] == 'S', chr(s[0]))           -- s[0]: the code of the first one
print(sub(s, 7, 3), find(s, "50"))      -- 500 7
if find(s, "xyz") == NOT_FOUND then print("no xyz") end
print(val("123") + 1, hex(255, 4), upper(s))
if "apple" < "pear" then print("in this order") end
```

A string has room for 127 characters; what is longer is cut off. In memory it is one byte with the length,
then the characters.

`..` makes a new text every time and takes a while. For output give `print` and `write` several values: `write("x = ",
x)` is faster than `write("x = " .. x)`.

## 10. Screens and colours

<!-- screen color rgb double_buffer flip cls OCS AGA -->

| | OCS: A500, A600, A2000 | AGA: A1200, A4000 |
|---|---|---|
| 320 wide | 5 planes, 32 colours; 6 planes, 64 half-brite | 8 planes, 256 colours |
| 640 wide | 4 planes, 16 colours | 8 planes, 256 colours |
| chosen from | 4096 | 16.7 million |

```lua
if not screen(320, 256, 8) then screen(320, 256, 5) end    -- AGA or OCS
color(1, $ff8000)                       -- red, green, blue
color(2, rgb(0, 128, 255))
fill_rect(10, 10, 100, 50, 1)
print(screen_width(), aga())
```

n planes give 2 to the power of n colours. Every plane more costs 10,240 bytes of chip memory and drawing time, so use
as few as you can: 3 or 4 planes are good for a game on an A500. `screen` returns `false` if this Amiga cannot do it.
Colour 0 is the background and the border around the picture. With 6 planes on OCS the colours 32 to 63
are 0 to 31 at half brightness; AGA has 64 real colours then.

**Drawing without flicker.** After `double_buffer()` everything is drawn on a hidden second screen, `flip()` shows it at the
next frame. Then the other screen is hidden, and it still has the picture of *two* frames ago. So either draw everything
again each time (`cls`, then the picture), or draw what moves with `bob` (chapter 11). `copy_screen()` makes both screens the
same.

`scroll_lines` and `scroll_pixels` move a part of the picture; the new lines or columns at the edge are yours to draw.

**Scrolling by hardware.** `big_screen` opens a screen that is bigger than what is seen. `scroll_to(x, y)` chooses the part, to the
pixel and without drawing anything.

```lua
if not big_screen(960, 512, 4) then exit(5) end
for i = 1, 60 do
    fill_circle(random(960), random(512), 20, 1 + random(15))
end
for x = 0, 640, 2 do
    vsync()
    scroll_to(x, x / 3)
end
exit(0)
```

A world without end needs only two screens' width: draw each new column at x and at x + 336, just outside the seen part, and go back to 0
after 336 pixels. `parallax.l68kn` does it.

**Two layers.** `dual_screen` gives two screens over each other, each with 8 colours and its own place:

```lua
if not dual_screen(640, 256) then exit(5) end
layer(2)                                -- behind: its colour 1 is number 9
color(9, $4060c0)
for i = 0, 20 do fill_circle(i * 32, 130, 15, 1) end
layer(1)                                -- in front; 0 is transparent
color(1, $40c040)
fill_rect(0, 200, 640, 56, 1)
for i = 0, 10 do fill_rect(i * 64, 60, 8, 140, 1) end
for x = 0, 320 do
    vsync()
    scroll_to(x, 0)
    layer(2)
    scroll_to(x / 2, 0)
    layer(1)
end
exit(0)
```

You draw with 0 to 7 in both layers; for `color` the back one has 8 to 15. While a screen scrolls there is less time
for sprites: number 7 cannot be used, on AGA with 7 or 8 planes 5 to 7.

## 11. Pictures and sprites

<!-- asset image sprite draw_image sprite_set FLIP_X FLIP_Y PNG IFF ILBM bob TRANSPARENT -->

An `asset` puts a file into the program when it is compiled. The path starts at the directory of the program.

```lua
asset ball = image("assets/ball.png")
asset ship = sprite("assets/ship.png")
screen(320, 256, 5)
image_palette(ball)                     -- take over its colours
draw_image(ball, 100, 50)
draw_image_part(ball, 200, 50, 0, 0, 16, 32)            -- its left half
draw_image_flip(ball, 100, 150, FLIP_X | FLIP_Y)
sprite_set(2, ship, 0)                  -- sprite 2, frame 0 of the picture
sprite_move(2, 160, 128)
```

**image** takes a PNG (not interlaced) or an IFF ILBM picture, as Deluxe Paint writes it, of up to 1024 x 1024 pixels. HAM pictures cannot be used. With a palette it keeps its colour numbers, so several pictures
can share one palette. Other pictures get up to 31 colours from number 1 on. Transparent pixels are not drawn.
The blitter draws pictures anywhere and clips them at the edges.

**bob** draws a picture and remembers what was behind it. `bobs_restore()` puts that back, so objects can move over
any background:

```lua
asset hills = image("assets/hills.png")
asset ball = image("assets/ball.png")
screen(320, 256, 5)
image_palette(hills)
double_buffer()
draw_image(hills, 0, 0)
flip()
copy_screen()                           -- both screens show the hills
for x = 0, 280, 2 do
    bobs_restore()                      -- first take all away
    bob(ball, x, 100)                   -- then draw all again
    bob(ball, 280 - x, 150)
    flip()
end
exit(0)
```

If you draw something else into the background, do it after `bobs_restore` and before the first `bob`.

**sprite** is for hardware sprites: a row of frames, each 16 pixels wide, with 3 colours and transparent. There are 8, they
move over the picture without drawing anything. Sprites 0 and 1 share colours 17 to 19, 2 and 3 have 21 to 23,
4 and 5 have 25 to 27, 6 and 7 have 29 to 31. Sprite 0 is also the mouse pointer. `sprite_collision(a, b)`
looks at the pixels.

`sprite("x.png", 16, 15)` makes sprites with 15 colours, 17 to 31. Each one takes a pair: use the numbers 0, 2, 4 and 6. On AGA sprites can be
wider: `sprite("x.png", 32)` or `64`, with 3 or 15 colours. Call `sprite_width(32)` before; it returns `false` on
OCS. An IFF picture without a mask is transparent where it has colour 0.

```lua
asset wide = sprite("assets/saucer.png", 32, 15)
screen(320, 256, 3)
if sprite_width(32) then
    sprite_set(0, wide, 0)
    sprite_move(0, 100, 80)
else
    print("this needs AGA")
end
```

The compiler on the Amiga converts the files itself. A picture that fills the screen takes about a minute on a 68000, but only once: the
result is kept beside it (`ball.l68i`, `ship.l68s`, `.l68s1` to `.l68s5` for wide sprites or 15 colours, for sounds `.l68w`, for music `.l68m`) until the source changes.

## 12. Letters and input

<!-- print write at ink paper inkey wait_key key joy KEY JOY mouse -->

```lua
at(5, 10)                               -- row 5, column 10
ink(YELLOW)
paper(TRANSPARENT)                      -- do not paint behind the letters
write("Lives: ", 3)                     -- print also ends the line
long c = wait_key()                     -- 'a', 13 for Return, 27 for Esc
while not key(KEY_ESC) do               -- is it held down now?
    vsync()
    long j = joy(1)                     -- the joystick in port 1
    if (j & JOY_LEFT) ~= 0 or key(KEY_LEFT) then write("<") end
    if (j & JOY_FIRE) ~= 0 then write("*") end
end
```

Letters are 8 x 8 pixels. `inkey()` gives the next key typed or 0 and does not wait. Keys without a character give 256 +
their raw code: `256 + KEY_F1`. For movement use `key()`, for texts and menus `inkey()`.

Only what is asked for takes part: `mouse_show(true)` shows the pointer, `mouse_x()`, `mouse_y()`, `mouse_button(0)` and
`mouse_clicks()` tell the rest.

## 13. Sound and music

<!-- play beep tone noise sample music sample_play music_play MOD WAV 8SVX -->

Paula has four channels, 0 to 3; 0 and 3 are on the left, 1 and 2 on the right. Volumes go from 0 to 64. All sounds go on by
themselves while the program runs.

```lua
asset boom = sample("assets/boom.wav")
asset tune = music("assets/tune.mod")
play(0, "o4 l10 c d e8 r >c< v40 g20")  -- notes as text
play_loop(1, "o2 l20 c g")
beep(2, 57, 25)                         -- 440 Hz for half a second
sample_play(3, boom, 64)
pause(100)
sound_reset()
music_channels(7)                       -- channels 0, 1 and 2
music_play(tune)
sample_play(3, boom, 64)                -- over the music
wait_key()
```

In a text of notes `c d e f g a b` are notes, `+` or `#` behind one is sharp, `-` flat, a number is its length in frames
(1/50 second), `r` a rest, `o4` the octave, `>` and `<` one octave up and down, `l10` the usual length, `v64` the volume.

**sample** takes `.wav` files with 8 or 16 bit PCM; they become 8 bit mono with at most 28 kHz. It takes IFF 8SVX sounds too, also packed ones. **music** takes ProTracker modules
with 4 channels. The player knows all the usual effects: arpeggio, slides, vibrato, tremolo, sample offset,
jumps, volume, speed and tempo, and of the E effects fine slides, loops, retrigger, cut and delay.

## 14. Files and memory

<!-- file_load file_save file_open dir_open dir_drives dir_path alloc peek poke run_program args -->

```lua
byte data[200]
data[0] = 65
if not file_save("test.dat", data, 200) then print("cannot write") end
print(file_size("test.dat"), file_load("test.dat", data, 200))

long f = file_open("test.dat", false)   -- true: a new file
if f ~= 0 then
    file_seek(f, 0)
    print(file_getc(f), file_pos(f))
    file_close(f)
end

if dir_open("") then                    -- the current directory
    string n = dir_next()
    while n ~= "" do
        print(n)
        n = dir_next()
    end
    dir_close()
end

long p = alloc(1000)                    -- 0 if there is not enough
if p ~= 0 then
    pokew(p + 2, 1234)
    print(peekw(p + 2))
end
```

The system stays alive under a program, so files work at any time, also while a screen is open and music plays. Names
may have a path: `df0:data/level1`. `dir_drives()` lists the drives instead of a directory, and `dir_path("")` is the whole
path of the current directory:

```lua
dir_drives()
string d = dir_next()
while d ~= "" do
    print(d)                            -- DF0:, DH0:, RAM: ...
    d = dir_next()
end
print(dir_path(""))                     -- such as Work:games/
```

Memory from `alloc` is given back at the end of the program, `alloc_chip` is for things the chips have to read.

`run_program("other")` runs another L68KN program and comes back. `args()` is what stands behind the program's
name in the Shell; `console()` at the start sends `print` to the Shell window.

## 15. The copper, the frame interrupt, chip sets

<!-- interrupt frame copper_color copper_clear chipset aga vsync -->

```lua
long ticks = 0
interrupt frame                         -- 50 times a second
    ticks += 1
end

screen(320, 256, 2)
for i = 0, 63 do copper_color(i * 4, 0, rgb(0, i * 2, 60 + i * 3)) end
while inkey() == 0 do
    vsync()
    at(0, 0)
    write(ticks / 50, " seconds")
end
```

`copper_color(line, number, colour)` changes a colour from this line of the screen on. So two planes can show hundreds of
colours. Call it with rising lines. `copper_clear()` starts a new list.

A program has one `interrupt frame`. It runs whatever the main program is doing. Keep it short, and do not use texts, files or
drawing in it: it may come in the middle of the same thing. Variables of up to 4 bytes are safe to share.

`chipset aga` as a line of its own says that the program needs AGA; on another Amiga it ends with a message. Without it ask
`aga()` and choose.

## 16. Assembler

<!-- asm jsr dc.b -->

```lua
long sum = 0
asm
        moveq   #0,d0
        moveq   #100,d1
.loop:  add.l   d1,d0           ; comments as usual
        subq.l  #1,d1
        bne.s   .loop
        move.l  d0,{sum}
end
print(sum)
```

`asm` takes 68000 instructions, `dc.b dc.w dc.l`, `even` and labels with `:` behind them. Labels that begin with a point are
only known up to the next normal label. `{name}` is a variable or a constant of the program, a plain name can be a label, a constant or a
function (`jsr name`). For an array take its address into a variable first: `long table = addr(wave)`.

**Keep a4, a5 and a7.** All other registers are free. Function arguments are pushed as longs, the first one
first; the result is in d0.

## 17. Fast programs

An A500 executes about 700,000 instructions a second, 14,000 in a frame. An A1200 is three to four times as
fast.

* The blitter draws large areas quickly, but the start of each drawing costs time. One `fill_rect` of 100 x 100 is
  faster than 100 calls of `plot`. For many single points there is `plot_list`.
* Use few planes and draw only what changes. A `cls` of 5 planes takes a little more than a
  frame on an A500.
* Take things out of loops: `table[i].pos.x` is worked out again each time it is written; a local `long` is not.
* A multiplication or division by a constant is faster than one by a variable, fastest by a power of two. Everything
  `fixed` except `+` and `-` is slow. Make tables of `sin` and `cos` results if you need many.
* Hardware sprites, the copper and music cost next to nothing. Let the player of a game be a sprite, as in
  `shooter.l68kn`.
* A program that needs more than a frame for a picture runs slower on the A500. Count with `frames()` instead of loop
  rounds if speeds have to be equal everywhere.

```lua
long t = frames()
long x = 0
for i = 1, 100000 do x += i & 7 end
print("frames:", frames() - t)
```

## 18. Programs for the Workbench

<!-- workbench window dialog open_window open_dialog close_dialog add_button add_checkbox add_field add_number add_slider add_choice add_radio add_scrollbar add_list ask_user ask_file icon_files icon_setting gadget_value gadget_text gadget_height ruler WINDOW_CLOSE WINDOW_SIZE l68win win icon gadget requester -->

`open_window` opens a window on the Workbench instead of a screen of your own. The other programs go on beside it:

```lua
menu_add("Project")                     -- before the window
menu_item("About...", 500)
menu_item("Quit", 501)
if not open_window("Greetings", 240, 64) then exit(20) end
add_field(510, 8, 16, 160, "World", 40)
add_button(511, 176, 16, 56, "Greet")
long e = 0
repeat
    e = wait_key()                      -- sleeps until something happens
    if e == 510 or e == 511 then
        at(5, 1)
        write("Hello ", gadget_text(510), "!      ")
    end
    if e == 500 then ask_user("Greetings 1.0", "OK") end
until e == 501 or e == WINDOW_CLOSE
```

Everything comes from `inkey()` or `wait_key()`: keys as always, the numbers of menus and of the things in the window, `WINDOW_CLOSE`
when the user clicks on the close gadget. **You choose the numbers, from 402 on.** What the program does then is its own
business: without the last line above the close gadget would do nothing. `wait_key` lets the Amiga work for others; a
program that moves something uses `inkey` and `vsync`.

**Drawing.** `print`, `line`, `fill_rect`, `circle`, `draw_image` and so on draw into the window; 0, 0 is the point under
the title, and what would be outside stays away. `text_at_pixel(x, y, text)` writes beside a button at the right height. What other windows cover comes back by itself. There are no
`bob`s, no sprites, no second buffer and no copper: these need the whole display.

**Colours.** The Workbench belongs to all programs, so its colours stay as they are. 0 is the background, 1 the colour of
texts, 2 the light and 3 the dark or coloured one, whatever the user has set. `color(5, $ff8000)` finds the colour of the
Workbench that comes nearest, with Kickstart 3.0 it takes a free one if there is any. So call `color` or `image_palette`
before you draw: what is drawn already does not change.

**Things in the window** have a number, a place and a width. They look as the user's Kickstart draws them:

| | High | `wait_key` returns its number | then |
|---|---|---|---|
| `add_button(n, x, y, width, text)` | 14 | when it is pressed | |
| `add_checkbox(n, x, y, text, on)` | 11 | at each change | `gadget_value(n)` is 0 or 1 |
| `add_field(n, x, y, width, text, letters)` | 14 | after Return | `gadget_text(n)`, at any time |
| `add_number(n, x, y, width, value, digits)` | 14 | after Return | `gadget_value(n)`, at any time |
| `add_slider(n, x, y, width, low, high, value)` | 12 | while it moves | `gadget_value(n)`; the number stands on its right |
| `add_choice(n, x, y, width, texts, which)` | 14 | at each change | `gadget_value(n)`, 0 is the first; `gadget_text(n)` |
| `add_radio(n, x, y, texts, which)` | 12 each | at each change | the same, but all texts are seen |
| `add_scrollbar(n, x, y, width, height, total, seen, first)` | | while it moves | `gadget_value(n)`: the first that is seen |
| `add_list(n, x, y, width, height)` | | when a line is clicked | `gadget_value(n)`, -1: none; `gadget_text(n)` |

The texts of a choice and of radio buttons have a `|` between them: `"One|Two|Three"`. `gadget_add_line(n, text)` and `gadget_clear_lines(n)` fill a list. `gadget_set` and `gadget_set_text` change what is shown,
`gadget_enable(n, false)` makes it grey, `gadget_select(n)` puts the cursor into a field. `gadgets_clear()` and `cls(0)` make room for another
page. `gadget_height(24)` before an `add_...` makes this one higher (not a checkbox or radio buttons).
All `add_...` need Kickstart 2.0; with an older one they return `false`, the window itself, menus and drawing work with 1.3 too.

**The size.** `window_sizes(200, 80, 600, 400)` before `open_window` lets the user change it. Then `wait_key` returns
`WINDOW_SIZE`: the inside is empty but for the gadgets, `screen_width()` and `screen_height()` are the new ones, and the program draws again.

**Dialogs.** `open_dialog` opens a small window in front of the first, for settings or questions of your own. The one behind it stays
as it is and waits. Everything belongs to the dialog now: drawing, `add_...`, the events; its numbers may be the same as those of the
window. `close_dialog()` goes back. Read what is in the fields before that:

```lua
const NAME = 510
const LOUD = 511
const OK = 512
string name = "Player 1"
long loud = 40

function settings()
    if not open_dialog("Settings", 240, 60) then return end
    add_field(NAME, 8, 6, 200, name, 20)
    add_slider(LOUD, 8, 24, 160, 0, 64, loud)
    add_button(OK, 8, 42, 80, "OK")
    long e = 0
    repeat
        e = wait_key()
    until e == OK or e == WINDOW_CLOSE
    if e == OK then
        name = gadget_text(NAME)
        loud = gadget_value(LOUD)
    end
    close_dialog()
end

if not open_window("Sound", 300, 100) then exit(20) end
add_button(500, 8, 80, 96, "Settings...")
long e = 0
repeat
    at(1, 1)
    write(name, ", ", loud, "      ")
    e = wait_key()
    if e == 500 then settings() end
until e == WINDOW_CLOSE
```

**Windows of the system.** `ask_user(text, "Save|Forget it|Cancel")` asks a question and returns 1, 2 or 3; `\n` begins a new line.
`ask_file(title, name, save)` lets the user choose a file and returns its path, or `""`. It needs `asl.library`, which is
on every disk of Workbench 2.0 or newer, but not on a floppy that starts only your program.

**The icon.** A program is started by its icon. The compiler puts one beside every program that opens a window, unless there is one:
change it with `IconEdit` or put your own there. `icon_files()` tells how many files were dropped on it, `icon_file(1)` is the first path.
`icon_setting("SPEED")` reads the tool type `SPEED=...` that the user can write into the icon (*Icons, Information* of the Workbench):

```lua
string name = "ram:text"
if icon_files() > 0 then
    name = icon_file(1)
else
    name = ask_file("Which text?", name, false)
end
long lines = 0
if icon_setting("SHORT") ~= "" then lines = 5 end
```

**A window made with the mouse.** `l68win` is an editor for windows. Write a line `include "main.win"` and press F6 in it (or start
`l68win` by its icon). *Add* puts something where you click next; drag it, or one of its sides or corners to change its size; two clicks, or Return, change its
text and its name. The window has the size your program will show, without the rulers (R takes them away). T tries it out, S saves it.

What you drag goes to the sides of other things when it comes near, a line shows it. **With Shift** nothing pulls: it goes pixel by
pixel. The cursor keys move the marked thing, with Shift by one pixel, with Ctrl they change its size. For lines of your own
click in a ruler: the upper one makes an upright line, the left one a level one; or pull a level line down out of the upper ruler, an upright one out of the
left. A second click at its place in the ruler, or dropping it there, takes it away. They are only for you: the program does not show them.

The file is a piece of L68KN: the names as constants, `main_open()` that opens the window with everything in it, and `main_draw()` for texts and frames.
So the program is short:

```lua
const OK = 600                          -- this part would be in main.win
function main_open() -> bool
    if not open_window("Mine", 200, 60) then return false end
    add_button(OK, 8, 8, 80, "OK")
    return true
end

if not main_open() then exit(20) end
long e = 0
repeat
    e = wait_key()
until e == OK or e == WINDOW_CLOSE
```

You may add functions of your own at the end of the `.win` file; `l68win` keeps what is below its last line. *Window...* makes a dialog of it: then
`main_open()` opens it in front of the window that is there. The examples `window.l68kn`, `degrees.l68kn` and `dialog.l68kn` are whole programs.

## 19. Debugger, pictures, disks: the tools of the editor

<!-- debugger debug breakpoint l68paint paint l68map map draw_map project disk floppy shell debug_program debug_go debug_info program_args -->

**The debugger.** Ctrl D compiles the program for the debugger and starts it; it stops at its first statement. The source
is at the top, with a `>` at the statement that comes next, below it are the variables: first those of the function, then the
global ones. The first line names the functions that called each other.

| Key | |
|---|---|
| Space | one statement |
| O | one statement, but a function that it calls runs to its end |
| U | run until this function has ended |
| R | run to the next place to stop |
| C | run to the line of the cursor |
| B, or a click at the left edge | the program stops here, or no longer |
| P | the picture of the program, until a key is pressed |
| Tab | to the variables and back; Return gives the marked one another value |
| Esc | end the program |

F9 in the editor marks a line to stop at too, up to 8 of them. **F10 stops a program that is running**, wherever it is. In
`interrupt frame` nothing stops. A program for the debugger is about twice as slow and is thrown away afterwards: Ctrl R
makes the real one. `l68knc -g prog.l68kn` writes the lines and the names of the functions into the program for other
debuggers that know them, such as MonAm; the program does not get slower by that.

**The main program.** With several files Ctrl K makes the text in front the main program: from then on Ctrl R, Ctrl B and
Ctrl D take this one, whichever text is in front. Its name has a `*`. An error in an included file opens that file. When it is
started without a name, the editor opens the texts of the last time again; it keeps this in `l68ide.prefs`.

**Projects.** Ctrl P writes a project file, `game.l68prj`: the main program, the open texts with the lines you were at, and
the places where the debugger stops. Ctrl O opens it again, all at once, and asks before unsaved texts are lost; the
editor keeps it up to date when you quit or open another one. So each game has its own project. It can be moved
together with its files.

**Pictures and sounds.** F6 opens the file that the line at the cursor names. For a picture this is `l68paint`, a program
for sprites and small pictures with up to 16 colours: a row of frames that can be seen moving. If there is no such
file yet, it begins a new one, as wide and with as many colours as the `sprite` in the line says. It writes IFF files; a
PNG is read, too, and saved as IFF. *Build, Paint program* sets another program instead, for example
`Work:DPaint/DPaint`, *Sound program* one for sounds. In `l68wb` they run beside the editor. For an `include` F6
opens the text, for one of a `.win` file `l68win` (chapter 18).

**Maps.** `asset level = map("level.map")` puts a map made of tiles into the program. F6 in this line opens it in `l68map`:
choose a tile below, draw above. The first time it asks for the picture with the tiles, all of the same size, one beside
the other. A tile can have flags, 1 to 8 (key G), that your program looks at, for example 1 for "in the way":

```lua
asset tiles = image("assets/tiles.png")
asset village = map("assets/village.map")
screen(320, 256, 5)
image_palette(tiles)
draw_map(village, tiles, 0, 0, 5, 2, 20, 16)   -- 20 x 16 cells from 5, 2
if (map_flags(village, 9, 4) & 1) ~= 0 then print("a wall") end
map_set(village, 9, 4, 0)                       -- nothing there any more
```

`map_flags` takes the column and row of a cell: with tiles of 16 pixels a figure at `x`, `y` is in the cell `x / 16`, `y / 16`.
Tile 1 is the first one of the picture, 0 is nothing. A map can also be read while the program runs, for a game with many
levels: `file_load` it into an array and give `addr(array) + 16` to these functions.

**A disk of your own.** F8 writes the program to a floppy that starts it, with pictures and sounds, since they are a part
of the program. All that is in a drawer named `disk` beside the source goes onto it as well: files that the program
reads itself, a text to read, or a `s/startup-sequence` of your own. Everything that was on the floppy is lost.
F in this window writes a file for an emulator instead, `prog.adf`.

**An installer for hard disks.** S in the same window puts one on the disk, too. The disk still starts the program, but on the
Workbench it has an icon `Install`: with the Installer of AmigaOS (Kickstart 2.04 or newer) it asks where to, makes a
drawer there and copies the program, its icon and everything from the drawer `disk`. On a PC
`l68knc prog.l68kn --setup prog.adf` makes the same disk, and `--setup directory` the same files to pack them.
An icon of your own is `prog.info` beside the source.

A program can do some of this itself. `floppy` reads and writes whole tracks, `shell` gives AmigaDOS a command:

```lua
long buf = alloc_chip(512)
if floppy(0, 14, 0, 0, 0) == 0 and floppy(0, 2, buf, 512, 0) >= 0 then
    if peekl(buf) >> 8 == 0x444F53 then print("a disk of AmigaDOS") end
end
floppy(0, 9, 0, 0, 0)                   -- the motor off
```

## 20. When something goes wrong

The compiler stops at the first error and says where it is; in the editor the cursor goes there.

| Message | What to do |
|---|---|
| a condition (true or false) is expected | write `x ~= 0` instead of `x` |
| a fixed number does not fit here | write `long(...)` or `round(...)` |
| a text is expected: use str(...) | the function wants a text, not a number |
| arrays are copied with mem_copy | `a = b` works for structs and strings, not for arrays |
| end is missing at the end of the program | an `if`, `for`, `while` or `function` was not closed; look at the indents |
| the local variables are too big | put the array outside the function |
| the length of an array parameter is not known | give the length as another parameter |
| this does nothing | a value stands alone; perhaps `=` or `()` is missing |
| this name is already used | also by a function of the library; choose another one |
| this name is not known | a spelling mistake, or a variable of a block that has ended |
| a sprite picture is a row of frames as wide as a sprite ... | its width must be a multiple of 16, 32 or 64 pixels |
| save this picture without interlacing | an option in the paint program |

If a program **crashes or shows rubbish**, look first for an index outside its array, then for a wrong length in `mem_copy`,
`file_load` and the like, a drawing in `interrupt frame`, or a changed a4 or a5 in `asm`.

If **nothing is seen**, the colour may be 0 or black, or `flip()` is missing after `double_buffer()`.

## 21. Limits, and what LZ80N does differently

| | |
|---|---|
| string | 127 characters |
| parameters of a function | 8 |
| structs and classes | 62 |
| include | 6 files deep, 38 files |
| program in the editor (1 MB) | 90,000 characters with all files, 90,000 bytes of code |
| program for `l68knc` in the Shell | 390,000 characters, 240,000 bytes of code |
| picture | 1024 x 1024; sample 131,070 bytes |
| screen | seen: 640 x 256; `big_screen` 960 x 1000 |
| texts in the editor | 6, each up to 59,000 characters |

Programs for LZ80N, the sister on the ZX Spectrum Next, need these changes:

| LZ80N | L68KN |
|---|---|
| `layer2_visible`, `layer2_mode` | `screen(width, height, planes)` |
| `layer2_clear`, `layer2_flip` | `cls`, `double_buffer` once and `flip` |
| `layer2_copy` | `scroll_lines`, `scroll_pixels` |
| `palette(...)`, `rgb(0-7, ...)` | `color(n, rgb(0-255, ...))` |
| a colour value in `plot` | the number of a colour |
| `border(c)` | `color(0, ...)`: the border has colour 0 |
| `draw_image(p, x, y, FLIP_X)` | `draw_image_flip(p, x, y, FLIP_X)` |
| `sprite[n].position(x, y)`, `show`, `hide` | `sprite_move`, `sprite_set`, `sprite_hide` |
| `kempston()` | `joy(1)` |
| `sample_play(s)` | `sample_play(channel, s, volume)` |
| `tone(channel, period)` | `tone(channel, hertz, volume)`; `note_hertz(n)` |
| `.pt3` music | `music("tune.mod")`: ProTracker modules |
| `interrupt raster(line)` | `copper_color` for colours |
| `Vec(1, 2)`, struct results | set the fields, or a method `init` |
| `byte + byte` in 8 or 16 bits | everything is calculated with 32 bits |
| `fixed` 8.8, `fixed16` | `fixed` is 16.16 |
| `cpu_speed`, `nextreg`, `port`, `ay_write`, `far` | not needed or not there |
