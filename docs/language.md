# The L68KN language

A program is a list of lines, run from the top. `--` starts a comment. Newlines mean nothing special:
several statements may share a line.

## Types

| Type | Values |
|---|---|
| `bool` | `true`, `false` |
| `byte`, `sbyte` | 0 to 255, -128 to 127 |
| `word`, `sword` | 0 to 65535, -32768 to 32767 |
| `long` | 32 bits with a sign |
| `fixed` | 16.16 bits: -32768 to 32767 with four decimals |
| `string` | up to 127 characters |

Whole numbers are calculated with 32 bits and cut off when stored in a smaller variable. `x / 0` is -1 and
`x % 0` is `x`. `$ff` and `0xff` are hexadecimal; `'a'` is the code of a character. `round(x)` makes a whole
number of a `fixed`.

```lua
long score = 0
const LIVES = 3
byte map[20][32]                    -- arrays start at 0
byte prime[] = {2, 3, 5, 7}         -- values only for global arrays
string name = "Amiga " .. 500       -- .. joins, numbers become text
```

`name[0]` is the first character of a string. Indexes are **not** checked.

Operators, weakest first: `or`, `and`, `not`, comparisons `== ~= < <= > >=`, then the bit operators `|`,
`~` (exclusive or), `&`, the shifts `<< >>`, the joining `..`, `+ -`, `* / %`, and the signs `-` and `~`. When in doubt use
parentheses. `+= -= *= /=` and so on change a variable.

## Flow

```lua
if x > 5 then ... elseif x == 5 then ... else ... end
while x < 10 do ... end
for i = 10, 0, -2 do ... end        -- i is new here; the step must be a constant
repeat ... until x == 0
```

`break` leaves the innermost loop.

## Functions

```lua
function area(long w, long h) -> long
    return w * h
end
function clear(byte a[], long n)    -- any byte array
    mem_fill(a, n, 0)
end
```

Numbers are copied. Strings, arrays, structs and objects are passed as the thing itself, so the function
can change them. Functions may call themselves and may stand after their use. Large arrays have to be
global: the stack has 64 KB.

## Structs and classes

```lua
class Shape
    long x
    function move(long dx)
        self.x += dx
    end
end
class Disc extends Shape
    long radius
    function draw()
        fill_circle(self.x, 100, self.radius, 1)
    end
end
Disc d
d.radius = 9
d.move(5)
```

A `struct` has only fields. New variables are full of zeros. Which function a call reaches is decided by
the declared type. Not in this version: constructors, `super`, starting values for fields, functions that
return structs.

## Other lines

| | |
|---|---|
| `include "file.l68kn"` | another source file |
| `asset x = image("a.png")` | a picture; also `sprite` (16-pixel wide frames side by side, 3 colours) and `sample` (`.wav`) |
| `chipset aga` | the program says so and ends on a machine without AGA |
| `interrupt frame ... end` | runs 50 times a second; keep it short and do not use files or strings in it |
| `asm ... end` | 68000 assembler, `{x}` is a variable or constant; labels end with `:`, `.x` is a local one, `jsr name` calls a function. Keep a4, a5 and a7 |

The compiler on the Amiga reads the same files. The first time it needs up to a minute for a full screen on a
68000, then it keeps the result beside the source (`ship.l68i`, `.l68s` or `.l68w`) until the source changes.
PNG files must not be interlaced.

A PNG with a palette keeps its colour numbers. Other pictures get up to 31 colours from number 1 on.

## Screens

| | OCS | AGA |
|---|---|---|
| 320 wide | 32 colours, 64 half-brite | 256 |
| 640 wide | 16 | 256 |
| out of | 4096 | 16.7 million |

`print` opens a 320 x 256 screen with 32 colours if there is none. When the program is through and a screen
is open, it waits for a key or click; `exit(0)` ends at once. The system stays alive under the program, so
files work at any time.
