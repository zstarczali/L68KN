//! The language, tested by running compiled programs in the emulated Amiga.
use crate::compiler::{compile, library};
use crate::emu::Amiga;
use std::path::Path;

fn build(src: &str) -> Vec<u8> {
    compile(Path::new("test.l68kn"), Some(src)).unwrap_or_else(|e| panic!("{}:{}: {}", e.line, e.col, e.msg)).exe
}

/// Run with the output on the console, on both machines; nothing may leak.
fn out(src: &str) -> String {
    let exe = build(&format!("console()\n{src}"));
    let r = [false, true].map(|aga| {
        let mut a = Amiga::new(aga);
        a.start(&exe, "\n");
        assert_eq!(a.run(2000), Some(0), "the program did not end; output: {}", a.output);
        assert_eq!(a.allocated.len(), a.start_hunks, "only the program's own hunks may stay allocated");
        a.output
    });
    assert_eq!(r[0], r[1]);
    r[0].clone()
}

fn error(src: &str) -> (usize, String) {
    let e = compile(Path::new("test.l68kn"), Some(src)).err().unwrap_or_else(|| panic!("no error in: {src}"));
    (e.line, e.msg)
}

#[test]
fn arithmetic() {
    let o = out("
long a = 1000000
word w = 60000
sword s = -1234
byte b = 200
sbyte c = -5
print(a * 3, a / 7, a % 7, -a / 7, -a % 7)
print(w * w / 1000, w + b, s * c, s / 10, s % 10)
print(b * 4, b / 3, b % 16, b >> 3, s >> 2, b << 20)
print(a & 0xff, a | 7, a ~ a, ~b, -c)
b += 100
print(b, 7 - b, 2 + 3 * 4 - 10 / 5)
b = 300
w = -1
print(b, w, byte(511), sbyte(200), word(-1), sword(40000))
long z = 0
print(a / z, a % z, 0x7fffffff + 1, -2147483647 / 65537, a / 100000, 123456789 % 1000)
print(1 << a % 7, w / 300, w % 300, c / 2, c * 1000 / 7)
");
    assert_eq!(
        o,
        "3000000 142857 1 -142857 -1\n-694967 60200 6170 -123 -4\n800 66 8 25 -309 209715200\n64 1000007 0 -201 5\n44 -37 12\n44 65535 255 -56 65535 -25536\n-1 1000000 -2147483648 -32767 10 789\n2 218 135 -2 -714\n"
    );
}

#[test]
fn deep_expressions_and_calls() {
    let o = out("
function f(long x) -> long return x * 2 end
long a = 1  long b = 2  long c = 3
print(a+(b+(c+(a+(b+(c+(a+(b+(c+(a+(b+c)))))))))))
print(((a+b)*(b+c))-((a-b)*(c-a))+((a|b)&(c+a)))
print(f(a) + f(b) * f(c) - f(f(f(a)) + b))
print(a - f(b - f(c)), (a + b) << f(a), max(f(a), min(b, 9)), abs(a - 10))
");
    assert_eq!(o, "24\n17\n14\n9 12 2 9\n");
}

#[test]
fn fixed_point() {
    let o = out("
fixed x = 1.5
fixed y = -0.25
print(x, y, x * y, x / y, x + 1, 2 * x, x / 2, 1 / x)
print(long(x), round(x), long(y), round(-1.75), fixed(7) / 2)
print(sin(64), cos(64), sin(32), sin(192), 0.1, 100.0625)
x += 1
x *= 2.5
print(x, x > 6, x < 6.25, -x, abs(-2.5), min(1, 0.5))
print(1.99999, 12345.6789)
");
    assert_eq!(
        o,
        "1.5 -0.25 -0.375 -6 2.5 3 0.75 0.6667\n1 2 -1 -2 3.5\n1 0 0.7071 -1 0.1 100.0625\n6.25 true false -6.25 2.5 0.5\n1.9999 12345.6789\n"
    );
}

#[test]
fn conditions_and_loops() {
    let o = out("
byte b = 200  sbyte s = -1  word w = 40000  sword q = -3  long l = -70000  bool t = true
print(b > 100, s < 0, w > 32767, q >= -3, l < -65536, s == -1, b < 256)
print(t and b == 200, not t or s > 0, t == false, (b > 1) == (w > 1))
for i = 1, 3 do write(i, \" \") end
for i = 10, 1, -4 do write(i, \" \") end
for i = 5, 4 do write(\"never\") end
long n = 0
while true do
    n += 1
    if n == 2 then write(\"two \") elseif n == 4 then break else write(n, \" \") end
end
repeat n -= 1 until n < 2
print(n)
for y = 0, 2 do for x = 0, y do write(y * 10 + x, \",\") end end
print(\"\")
");
    assert_eq!(o, "true true true true true true true\ntrue false false true\n1 2 3 10 6 2 1 two 3 1\n0,10,11,20,21,22,\n");
}

#[test]
fn text() {
    let o = out("
const NAME = \"Amiga\"
string s = \"Hello, \" .. NAME .. \"! \" .. 42 .. ' ' .. 1.5 .. true
print(s, len(s))
string t = sub(s, 7, 5)
print(t, find(s, \"miga\"), find(s, \"x\"), upper(t), lower(t), val(\"-45x\"), val(\"\"))
print(t == NAME, t < \"B\", t > \"Amig\", t ~= \"amiga\", t[0], t[4] == 'a')
t[0] = 'O'
t = t .. \"-\" .. t
print(t, chr(65) .. chr(66), hex(48879, 4), asc(t, 1), str(7) .. str(false))
function twice(string a) -> string return a .. a end
function rec(string a, long n) -> string
    if n == 0 then return a end
    return rec(a .. n, n - 1) .. \".\"
end
print(twice(twice(\"ab\")) .. twice(\"c\"), rec(\"x\", 3))
string long1 = twice(twice(twice(\"0123456789012345678901234567890\")))
print(len(long1), sub(\"abc\", 1, 99), sub(\"abc\", 5, 1) == \"\", \"q\\\"\\\\\")
");
    assert_eq!(
        o,
        "Hello, Amiga! 42321.5true 25\nAmiga 8 -1 AMIGA amiga -45 0\ntrue true true true 65 true\nOmiga-Omiga AB BEEF 109 7false\nababababcc x321...\n127 bc true q\"\\\n"
    );
}

#[test]
fn arrays_and_structs() {
    let o = out("
word t[] = {10, 20, 30}
byte m[3][4] = {{1, 2}, {5, 6, 7, 8}, {9}}
string names[] = {\"one\", \"two\"}
long big[1000]
fixed fx[2] = {0.5, 2}
struct P  byte tag  word x  long y  string name  byte arr[3] end
P ps[5]
P one
function fill(long a[], long n) for i = 0, n - 1 do a[i] = i * i end end
function touch(P p, long v) p.x = v  p.arr[1] = v  p.name = \"n\" .. v end
print(t[1], m[1][3], m[0][3], names[1], fx[1] + fx[0], len(t), len(m), len(m[0]))
fill(big, 1000)
long k = 3
print(big[999], big[k * k], big[big[k]])
for i = 0, 4 do touch(ps[i], i * 60) end
one = ps[4]
ps[k].y -= 5
ps[k].x += 1
ps[k].arr[k - 2] += 100
print(one.x, one.name, one.arr[1], ps[k].x, ps[k].y, ps[k].arr[1], ps[2].name)
m[k - 1][k] = 77
print(m[2][3], m[2][0])
function local2() -> long
    byte a[10]
    P q
    long s = 0
    for i = 0, 9 do s += a[i] end
    q.y = 5
    a[k] = 9
    return s + q.y + a[3] + q.x
end
print(local2(), local2())
");
    assert_eq!(o, "20 8 0 two 2.5 3 3 4\n998001 81 81\n240 n240 240 181 -5 24 n120\n77 9\n14 14\n");
}

#[test]
fn classes() {
    let o = out("
class Animal
    byte legs
    word age
    function init(byte l) self.legs = l  self.age = 1 end
    function older() -> long
        self.age += 1
        return self.age
    end
    function what() -> string return \"animal \" .. self.legs end
end
class Dog extends Animal
    long bones
    function what() -> string return \"dog \" .. self.legs .. \"/\" .. self.bones end
    function dig() self.bones += self.older() end
end
function age(Animal a) -> long return a.age end
Dog d
Dog pack[3]
d.init(4)
d.dig()  d.dig()
print(d.what(), age(d))
for i = 0, 2 do pack[i].init(i) pack[i].dig() end
print(pack[2].what(), pack[0].bones, age(pack[1]))
");
    assert_eq!(o, "dog 4/5 3\ndog 2/2 2 2\n");
}

#[test]
fn recursion_asm_and_interrupt() {
    let o = out("
long ticks = 0
interrupt frame
    ticks += 1
end
function fib(long n) -> long
    if n < 2 then return n end
    return fib(n - 1) + fib(n - 2)
end
print(fib(15))
long v = 5
word r = 0
const TEN = 10
function f(long a) -> long
    long x = 3
    asm
        move.l {a},d0
        add.l {x},d0
        moveq #{TEN},d1
.loop:  addq.l #1,d0
        dbra d1,.loop
        move.w d0,{r}
        add.l d0,{v}
    end
    return x
end
print(f(100), r, v)
vsync() vsync() vsync()
print(ticks >= 3, frames() >= 3)
exit(0)
print(\"not reached\")
");
    assert_eq!(o, "610\n3 114 119\ntrue true\n");
}

#[test]
fn random_and_square_root() {
    let o = out("
seed(1)
bool ok = true
for i = 1, 500 do
    long r = random(10)
    if r < 0 or r > 9 then ok = false end
end
print(ok, sqrt(144), sqrt(143), sqrt(2000000000), sqrt(1), sqrt(0), clamp(50, 1, 9))
");
    assert_eq!(o, "true 12 11 44721 1 0 9\n");
}

#[test]
fn files() {
    let o = out("
byte buf[100]
for i = 0, 99 do buf[i] = i end
print(file_save(\"ram.bin\", buf, 100), file_size(\"ram.bin\"), file_size(\"none\"))
mem_fill(buf, 100, 0)
print(file_load(\"RAM.bin\", addr(buf) + 10, 50), buf[9], buf[10], buf[59], buf[60])
long f = file_open(\"two\", true)
print(f ~= 0, file_write(f, buf, 3), file_write(f, buf, 4))
file_close(f)
print(file_size(\"two\"), file_rename(\"two\", \"three\"), dir_open(\"\"))
print(dir_next(), dir_next(), dir_next() == \"\")
print(file_delete(\"three\"), file_delete(\"three\"), file_load(\"three\", buf, 1))
long p = alloc(100)
pokel(p, 0x12345678)
print(hex(peekw(p + 2), 4), peek(p), peekl(p) == 0x12345678)
free(p)
");
    assert_eq!(o, "true 100 -1\n50 0 0 49 0\ntrue true true\n7 true true\nram.bin three true\ntrue false -1\n5678 18 true\n");
}

/// Drives and whole paths; a directory above the current one.
#[test]
fn drives_and_paths() {
    let src = "
dir_drives()
string s = dir_next()
while s ~= \"\" do
    write(s, dir_is_dir(), \" \")
    s = dir_next()
end
print(dir_next() == \"\", dir_path(\"\"), dir_path(\"/\"), dir_path(\"sub\"), dir_path(\"ram:\"), dir_path(\"none\") == \"\", dir_path(\"df1:\") == \"\")
print(dir_open(\"/\"), dir_next(), dir_is_dir(), dir_next(), dir_is_dir(), dir_next() == \"\")
print(make_dir(\"ram:x\"), make_dir(\"ram:x\"), file_exists(\"RAM:x\"), make_dir(\"ram:a/b\"), file_open(\"ram:a/c\", true))
exit(0)";
    let mut a = Amiga::new(false);
    a.cwd = "disk:work/".into();
    a.drives.insert(1, ("DF1".into(), "".into()));
    a.files.insert("sub/x".into(), vec![1]);
    a.files.insert("disk:top".into(), vec![1]);
    a.start(&build(&format!("console()\n{src}")), "\n");
    assert_eq!(a.run(100), Some(0));
    assert_eq!(a.output, "DF0:true DF1:true RAM:true true disk:work/ disk: disk:work/sub/ ram disk: true true\n\
        true top false work true true\ntrue false true false 0\n");
}

#[test]
fn errors() {
    for (src, line, msg) in [
        ("print(1)\nx = 3", 2, "this name is not known"),
        ("long a = 1\nlong a = 2", 2, "already used"),
        ("long plot = 1", 1, "library"),
        ("if 1 then end", 1, "condition"),
        ("string s = 5", 1, "text is expected"),
        ("byte b[3]\nb[3] = 1", 2, "outside"),
        ("function f(long a) end\nf()", 2, "too few"),
        ("function f(long a) end\nf(1, 2)", 2, "too many arg"),
        ("while true do\nprint(1)\n", 3, "end is expected"),
        ("function f()\nprint(1)\n", 3, "end is missing"),
        ("print(\"abc", 1, "closing"),
        ("long x = 5 / 0", 1, "division by zero"),
        ("break", 1, "loop"),
        ("fixed f = 1.5\nlong x = f", 2, "fixed"),
        ("asm\n nop\n bogus d0\nend", 3, "unknown instruction"),
        ("include \"nofile\"", 1, "cannot read nofile"),
        ("asset a = image(\"no.png\")", 1, "no.png"),
        ("chipset ntsc", 1, "chipset aga"),
        ("long a[3]\na = 5", 2, "mem_copy"),
        ("sprite_move(1,2)", 1, "too few"),
        ("struct S long a end\nS s\ns.b = 1", 3, "no such field"),
    ] {
        let (l, m) = error(src);
        assert!(l == line && m.contains(msg), "{src:?}: {l}: {m}");
    }
}

/// What LZ80N can do too: the direction, files with a place, the parent's methods.
#[test]
fn files_directions_and_super() {
    let o = out("
print(atan2(0, 5), atan2(5, 5), atan2(7, 0), atan2(5, -5), atan2(0, -3), atan2(-9, 0), atan2(-100000, 100000), atan2(0, 0))
long bad = 0
for i = 0, 255 do
    long d = (atan2(long(sin(i) * 500), long(cos(i) * 500)) - i) & 255
    if d > 1 and d < 255 then bad += 1 end
end
print(bad, note_hertz(57))
long f = file_open(\"a\", true)
print(file_write(f, \"xhello\", 7))
file_close(f)
f = file_append(\"a\")
byte bang[1]
bang[0] = '!'
print(file_write(f, bang, 1), file_pos(f), file_seek(f, 3), file_getc(f), file_pos(f), file_seek(f, 99))
file_seek(f, 7)
print(file_getc(f), file_getc(f))
file_close(f)
f = file_append(\"new\")
file_write(f, addr(bad), 4)
file_close(f)
print(file_exists(\"new\"), file_exists(\"old\"), file_size(\"new\"))
class A
    long n
    function init(long x) self.n = x end
    function name() -> string return \"A\" .. self.n end
end
class B extends A
    function init(long x) super.init(x * 2) super.n += 1 end
    function name() -> string return super.name() .. \"B\" end
end
class C extends B
    function name() -> string return super.name() .. \"C\" end
end
C c
c.init(4)
print(c.name())
");
    assert_eq!(o, "0 32 64 96 128 192 224 0\n0 440\ntrue\ntrue 8 true 101 4 false\n33 -1\ntrue false 4\nA9BC\n");
}

/// continue, enum, starting values of fields, and methods that are chosen by the object's class.
#[test]
fn classes_enums_and_continue() {
    let o = out("
enum UP, DOWN, LEFT = 10, RIGHT, end
enum ALPHA = RIGHT * 2, BETA end
class Shape
    long x = 5
    string name = \"shape\"
    byte kind = 200
    fixed f = 1.5
    bool on = true
    function area() -> long return 0 end
    function set(long v) self.x = v end
    function tell() print(self.name, self.area(), self.x) end
end
class Square extends Shape
    long side = 3
    function area() -> long return self.side * self.side end
end
class Box extends Square
    function area() -> long return super.area() * 6 end
    function set(long v, long w) self.x = v + w end
end
struct Pair
    long before
    Shape s
    Box many[3]
    long after = 77
end
function show(Shape s, long n) s.tell() end
function late() -> long return g.area() end
Shape a
Square b
Box c
Box g
Pair p
Shape list[4]
print(late())
show(a, 1) show(b, 1) show(c, 1)
c.set(9, 0)
c.tell()
c.set(4, 4)
a = c                           -- the fields of Shape, but it stays a Shape
a.tell()
print(a.kind, a.f, a.on, p.after, p.before, list[3].x)
p.many[2].tell() p.s.tell()
function locals()
    Box z
    Box zz[2]
    Shape y = z
    Pair q
    show(z, 0) show(zz[1], 0) show(y, 0) show(q.many[1], 0)
    print(q.after)
end
locals()
long n = 0
for i = 1, 10 do
    if i % 2 == 0 then continue end
    n += i
end
long k = 0
while k < 10 do
    k += 1
    if k > 5 then continue end
    n += 100
end
repeat
    k -= 1
    if k > 2 then continue end
    n += 1000
until k == 0
for i = 0, 3 do
    enum IN, OUT end
    for j = 0, 3 do
        if j == OUT then continue end
        n += 1
    end
end
print(n, UP, DOWN, LEFT, RIGHT, ALPHA, BETA)
");
    assert_eq!(o, "54\nshape 0 5\nshape 9 5\nshape 54 5\nshape 54 9\nshape 0 8\n200 1.5 true 77 0 5\nshape 54 5\nshape 0 5\n\
        shape 54 5\nshape 54 5\nshape 0 5\nshape 54 5\n77\n3537 0 1 10 11 22 23\n");
}

/// Every program in the manual compiles, and the ones that end by themselves run.
#[test]
fn manual() {
    let text = std::fs::read_to_string("../docs/language.md").unwrap().replace('\r', "");
    let blocks: Vec<&str> = text.split("```lua\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
    assert!(blocks.len() >= 15);
    for b in blocks {
        let exe = compile(Path::new("../examples/manual.l68kn"), Some(b)).unwrap_or_else(|e| panic!("{e:?} in\n{b}")).exe;
        let mut a = Amiga::new(true);
        if b.contains("open_window") || b.contains("ask_") {
            a.workbench = WORKBENCH;
        }
        a.start(&exe, "\n");
        for _ in 0..20 {
            if a.has_window() { a.close_window() } else { a.keys("esc") }
            if let Some(r) = a.run(60) {
                assert_eq!(r, 0, "{b}");
                break;
            }
        }
        assert_eq!(a.allocated.len(), a.start_hunks, "this does not end or leaks:\n{b}");
    }
}

/// Shapes, mirrored pictures and touching sprites, checked by the programs themselves.
#[test]
fn shapes_flips_and_collisions() {
    let dir = Path::new("target/flips");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::copy("testdata/rgb.png", dir.join("p.png")).unwrap();
    std::fs::copy("testdata/sprite.png", dir.join("s.png")).unwrap();
    let src = "
asset p = image(\"p.png\")
asset s = sprite(\"s.png\")
const RED = 7                   -- a name of the library, used otherwise
screen(320, 200, 5)
long w = image_width(p)
long h = image_height(p)
if w > 100 then w = 100 end
if h > 60 then h = 60 end
long bad = 0
function compare(long x, long y, long sx, long sy, long pw, long ph, long f)
    cls(0)
    draw_image_part(p, 5, 3, sx, sy, pw, ph)
    draw_image_part_flip(p, x, y, sx, sy, pw, ph, f)
    for j = 0, ph - 1 do
        for i = 0, pw - 1 do
            long a = x + i
            long b = y + j
            if (f & FLIP_X) ~= 0 then a = x + pw - 1 - i end
            if (f & FLIP_Y) ~= 0 then b = y + ph - 1 - j end
            if a >= 0 and a < 320 and b >= 0 and b < 200 then
                if point(a, b) ~= point(5 + i, 3 + j) then bad += 1 end
            end
        end
    end
    if point(x - 1, y) ~= 0 or point(x + pw, y) ~= 0 or point(x, y - 1) ~= 0 or point(x, y + ph) ~= 0 then bad += 1000 end
end
long got = 0
for f = 0, 3 do
    compare(130, 80, 0, 0, w, h, f)
    compare(137, 90, 3, 2, 7, 5, f)
    compare(141, 70, 1, 0, w - 2, 3, f)
    compare(-3, 190, 0, 0, w, h, f)
    compare(319 - w / 2, -4, 0, 0, w, h, f)
end
cls(0)
draw_image(p, 0, 0)
draw_image_flip(p, 130, 80, FLIP_X | FLIP_Y)
if point(130 + image_width(p) - 1, 80 + image_height(p) - 1) ~= point(0, 0) then bad += 1 end
cls(0)
fill_circle(60, 60, 20, 1)
circle(60, 60, 20, 3)
fill_ellipse(160, 60, 20, 20, 1)
fill_ellipse(60, 140, 50, 10, 2)
ellipse(160, 140, 50, 10, 4)
fill_triangle(220, 10, 300, 20, 230, 90, 5)
triangle(220, 110, 300, 120, 230, 190, 6)
fill_ellipse(-10, 100, 15, 0, RED)
long n = 0
for y = 30, 90 do
    for x = 30, 90 do
        if (point(x, y) ~= 0) ~= (point(x + 100, y) ~= 0) then n += 1 end
    end
end
print(\"\", bad, n)
long want = 0
if point(10, 140) == 2 and point(109, 140) == 2 and point(9, 140) == 0 and point(60, 130) == 2 and point(60, 150) == 2 and point(60, 151) == 0 then want += 1 end
if point(110, 140) == 4 or point(210, 140) == 4 then want += 2 end
if point(160, 130) == 4 and point(160, 140) == 0 and point(160, 150) == 4 then want += 4 end
if point(220, 10) == 5 and point(300, 20) == 5 and point(230, 90) == 5 and point(240, 30) == 5 and point(300, 60) == 0 then want += 8 end
if point(220, 110) == 6 and point(300, 120) == 6 and point(230, 190) == 6 and point(240, 130) == 0 then want += 16 end
if point(5, 100) == RED and point(6, 100) == 0 then want += 32 end
scroll_pixels(0, 100, 5)
if point(295, 20) == 5 and point(296, 20) ~= 5 and point(300, 120) == 6 then want += 64 end
scroll_pixels(0, 200, -15)
if point(310, 20) == 5 and point(315, 120) == 6 and point(314, 120) == 6 then want += 128 end
if want ~= 255 then bad += 100000 * (256 + want) end
sprite_set(2, s, 0)
sprite_set(3, s, 0)
sprite_move(2, 100, 100)
n = 0
for x = 80, 120 do
    sprite_move(3, x, 100)
    if sprite_collision(2, 3) then n += 1 end
end
sprite_move(3, 100, 180)
print(n, sprite_collision(3, 2), any_key())
if n < 20 or n > 31 or sprite_collision(3, 2) or any_key() then bad += 1000000000 end
file_save(\"done\", addr(bad), 4)
";
    let exe = compile(&dir.join("t.l68kn"), Some(src)).unwrap_or_else(|e| panic!("{e:?}")).exe;
    for aga in [false, true] {
        let mut a = Amiga::new(aga);
        a.start(&exe, "\n");
        for _ in 0..60 {
            assert_eq!(a.run(100), None);
            if a.files.contains_key("done") {
                break;
            }
        }
        a.run(10);
        a.save_png(&format!("target/flips-{aga}.png"));
        assert_eq!(a.files["done"], [0; 4], "wrong pixels");
        a.keys("esc");
        assert_eq!(a.run(60), Some(0));
        assert_eq!(a.allocated.len(), a.start_hunks);
    }
}

/// One L68KN program debugs another one: steps, breakpoints, registers, the end.
#[test]
fn debugging() {
    let child = "
long total = 5
screen(320, 100, 2)
function more(long n)
    long twice = n * 2
    total += twice
end
for i = 1, 3 do
    more(i)
end
interrupt frame
    total += 0
end
file_save(\"end\", \"x\", 1)
exit(7)";
    let dir = Path::new("test.l68kn");
    let exe = crate::compiler::compile_for(dir, Some(child), 2).unwrap_or_else(|e| panic!("{e:?}")).exe;
    // the lines are in the file for other debuggers too
    let at = exe.windows(4).position(|w| w == b"LINE").unwrap();
    let l = |i: usize| u32::from_be_bytes(exe[at + i * 4..][..4].try_into().unwrap());
    assert_eq!((l(1), &exe[at + 8..at + 20], (l(5), l(7), l(9), l(11))), (3, &b"test.l68kn\0\0"[..], (5, 6, 12, 2)));
    let line = |n: u32| (5..).step_by(2).find(|i| l(*i) == n).map(|i| l(i + 1)).unwrap();
    let parent = format!("
console()
long r
long code
long d = debug_info()
function show(string s)
    print(s, r, peekl(d + 20) - code - 6)
end
screen(640, 200, 1)
pokel(d + 36, 0)
r = debug_program(\"child\")
code = peekl(d + 80) + 4
show(\"start\")
r = debug_go(1)
show(\"step\")
pokel(d + 36, 1)
pokel(d + 40, code + {} + 6)
r = debug_go(0)
show(\"stop\")
r = debug_go(1)
show(\"in add\")
r = debug_go(3)
show(\"out\")
r = debug_go(2)
show(\"over\")
pokel(d + 36, 0)
r = debug_go(5)
show(\"picture\")
r = debug_go({{}})
print(\"end\", r)
exit(0)", line(9));
    for (how, end) in [(0, "end 7\n"), (4, "end 0\n")] {
        let mut a = Amiga::new(false);
        a.files.insert("child".into(), exe.clone());
        a.start(&build(&parent.replace("{}", &how.to_string())), "\n");
        a.run(150);
        a.keys("a");
        assert_eq!(a.run(400), Some(0), "{}", a.output);
        let n = |k: u32| line(k);
        assert_eq!(a.output, format!(
            "start -2 {}\nstep -2 {}\nstop -2 {}\nin add -2 {}\nout -2 {}\nover -2 {}\npicture -2 {5}\n{end}",
            n(2), n(3), n(9), n(5), n(9), n(9)));
        assert_eq!(a.files.contains_key("end"), how == 0);
        assert_eq!(a.allocated.len(), a.start_hunks);
    }
}

/// A small module made here: notes, volume, a loop, speed and the end.
#[test]
fn modules() {
    let mut m = vec![0u8; 1084 + 2 * 1024 + 64];
    m[42..50].copy_from_slice(&[0, 32, 0, 40, 0, 8, 0, 8]); // 32 words, volume 40, loop 8 + 8
    m[950] = 2;
    m[953] = 1;
    m[1080..1084].copy_from_slice(b"M.K.");
    let mut cell = |pat: usize, row: usize, ch: usize, c: [u8; 4]| m[1084 + pat * 1024 + row * 16 + ch * 4..][..4].copy_from_slice(&c);
    cell(0, 0, 0, [0x01, 0xac, 0x10, 0x00]); // C-2
    cell(0, 0, 1, [0x00, 0x00, 0x0f, 0x03]); // speed 3
    cell(0, 1, 0, [0x00, 0x00, 0x0c, 0x10]); // volume 16
    cell(0, 2, 3, [0x00, 0xd6, 0x1c, 0x20]); // C-3, volume 32
    cell(0, 3, 0, [0x01, 0x1d, 0x03, 0x20]); // slide to G-2
    cell(0, 4, 0, [0x00, 0x00, 0x0d, 0x00]); // the next pattern
    cell(1, 1, 0, [0x00, 0x00, 0x0a, 0x08]); // down
    cell(1, 3, 0, [0x00, 0x00, 0x0d, 0x00]);
    std::fs::create_dir_all("target/mod").unwrap();
    std::fs::write("target/mod/t.mod", &m).unwrap();
    let dir = Path::new("target/mod/t.l68kn");
    let src = "console()\nasset t = music(\"t.mod\")\nmusic_once(t)\nlong n = frames()\nwhile music_playing() do vsync() end\nprint(frames() - n)";
    let exe = compile(dir, Some(src)).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(false);
    a.start(&exe, "\n");
    let end = a.run(300);
    assert_eq!(end, Some(0));
    let n: i32 = a.output.trim().parse().unwrap();
    assert!((26..=28).contains(&n), "9 rows of 3 frames took {n}");
    let of = |r: u32| a.bus.audio.iter().filter(|x| x.0 == r).map(|x| x.1).collect::<Vec<_>>();
    let dedup = |mut v: Vec<u16>| { v.dedup(); v };
    assert_eq!(dedup(of(0xa6)), [428, 396, 364]); // 32 less in two ticks
    assert_eq!(dedup(of(0xa8)), [40, 16, 8, 0]);
    assert_eq!(dedup(of(0xd6)), [214]);
    assert_eq!(dedup(of(0xd8)), [32, 0]);
    assert_eq!(of(0xa4)[of(0xa4).len() - 2..], [32, 8]);
    assert_eq!(a.allocated.len(), a.start_hunks);
    let bad = compile(dir, Some("asset t = music(\"../../testdata/rgb.png\")"));
    assert!(format!("{:?}", bad.err().unwrap()).contains("ProTracker"));
}

fn pixel(a: &Amiga, x: usize, y: usize) -> [u8; 3] {
    let (w, _, p) = a.bus.render();
    p[y * w + x]
}

#[test]
fn drawing() {
    let exe = build("
screen(320, 256, 5)
color(1, 0xff0000) color(2, 0x00ff00) color(31, 0x1234ff)
fill_rect(10, 10, 100, 20, 1)
fill_rect(33, 12, 3, 3, 2)
fill_rect(-5, 250, 10, 50, 31)
rect(200, 10, 20, 20, 2)
line(0, 40, 319, 200, 1)
line(300, 40, 290, 240, 2)
line(5, 60, 0, 60, 2)
line(-50, 100, 50, 150, 31)
circle(160, 128, 20, 2)
fill_circle(60, 200, 10, 1)
plot(319, 255, 31)
copper_color(100, 0, 0x0000ff)
copper_color(240, 0, 0xffff00)
if point(34, 13) == 2 and point(32, 13) == 1 and point(400, 0) == 0 then plot(0, 0, 2) end
");
    for aga in [false, true] {
        let mut a = Amiga::new(aga);
        a.start(&exe, "\n");
        a.run(60);
        a.save_png(&format!("target/drawing-{aga}.png"));
        let (r, g, bl) = ([255, 0, 0], [0, 255, 0], if aga { [0x12, 0x34, 255] } else { [0x11, 0x33, 255] });
        for (x, y, c) in [
            (0, 0, g), (10, 10, r), (109, 29, r), (110, 29, [0, 0, 0]), (9, 10, [0, 0, 0]), (32, 12, r), (33, 12, g), (35, 14, g),
            (36, 14, r), (0, 255, bl), (4, 250, bl), (200, 10, g), (219, 29, g), (201, 11, [0, 0, 0]), (0, 40, r), (319, 200, r),
            (300, 40, g), (290, 240, g), (5, 60, g), (0, 60, g), (0, 125, bl), (50, 150, bl), (180, 128, g), (140, 128, g), (160, 108, g),
            (60, 190, r), (70, 200, r), (71, 200, [0, 0, 255]), (319, 255, bl), (310, 99, [0, 0, 0]), (310, 100, [0, 0, 255]), (310, 245, [255, 255, 0]),
        ] {
            assert_eq!(pixel(&a, x, y), c, "pixel {x},{y} aga={aga}");
        }
        // any key ends the program and everything is given back
        a.keys("a");
        assert_eq!(a.run(60), Some(0));
        assert_eq!(a.allocated.len(), 4);
    }
}

/// Screens bigger than what is seen: the right pixels at every place, in one and in two layers.
#[test]
fn big_screens() {
    let run = |aga: bool, src: &str| {
        let mut a = Amiga::new(aga);
        a.start(&build(src), "\n");
        a.run(250);
        assert_eq!(a.bus.wild, None);
        a.bus.render()
    };
    let pattern = "function pattern(long c)
    for i = 0, screen_width() / 7 do fill_rect(i * 7, 0, 7, screen_height(), i % 3 + c) end
    for j = 0, screen_height() / 11 do fill_rect(0, j * 11, screen_width(), 1, 0) end
end
";
    let cols = "for i = 0, 15 do color(i, i * 0x111111) end\n";
    let want = |x: usize, y: usize, c: usize| if y % 11 == 0 { 0 } else { x / 7 % 3 + c };
    for (aga, planes) in [(false, 5), (true, 5), (true, 8)] {
        for (x, y, buffers) in [(0, 0, false), (1, 0, false), (15, 3, false), (16, 9, true), (17, 1, false), (31, 0, true), (47, 100, false), (640, 144, false)] {
            let b = if buffers { "double_buffer()" } else { "" };
            let go = if buffers { "copy_screen() flip()" } else { "" };
            let first = if buffers { "flip()" } else { "" };
            let (w, h, p) = run(aga, &format!("{pattern}big_screen(960, 400, {planes})\n{cols}{b}\npattern(1)\n{first} {go}\nscroll_to({x}, {y}) {go}\nwhile true do end"));
            assert_eq!((w, h), (320, 256));
            for i in (0..w * h).step_by(3) {
                assert_eq!(p[i][0] as usize, want(i % w + x, i / w + y, 1) * 17, "{aga} {planes} {x},{y} at {},{}", i % w, i / w);
            }
        }
    }
    for aga in [false, true] {
        for (x, y, x2, y2) in [(0, 0, 0, 0), (5, 10, 77, 3), (320, 100, 16, 44)] {
            let (w, h, p) = run(aga, &format!("{pattern}dual_screen(640, 356)\n{cols}pattern(1)\nfill_rect(100, 0, 200, 356, 0)
layer(2) pattern(4) scroll_to({x2}, {y2}) layer(1) scroll_to({x}, {y})\nwhile true do end"));
            for i in 0..w * h {
                let (px, py) = (i % w, i / w);
                let front = if (100..300).contains(&(px + x)) { 0 } else { want(px + x, py + y, 1) };
                let back = want(px + x2, py + y2, 4);
                let c = if front != 0 { front } else if back != 0 { back + 8 } else { 0 };
                assert_eq!(p[i][0] as usize, c * 17, "{aga} {x},{y} {x2},{y2} at {px},{py}");
            }
        }
    }
}

/// Constants get shorter code than variables: the results must be those of 32-bit arithmetic.
#[test]
fn arithmetic_with_constants() {
    let values = [0, 1, -1, 7, -8, 255, 4095, 32767, 32768, -32768, 65535, 65536, -65537, 1000000, -7654321, 305419896, i32::MAX, i32::MIN];
    let consts = [2, 3, 4, 5, 7, 10, 15, 24, 37, 40, 96, 127, 128, 129, 320, 1000, 4097, 32767, 32768, 40000, 65535, 65536, 65537, 100000, 1 << 30, -1, -2, -3, -10, -40, -300, -65535, -70000];
    let init: String = values.iter().enumerate().map(|(i, v)| format!("v[{i}] = {}\n", if *v == i32::MIN { "1 << 31".into() } else { v.to_string() })).collect();
    let body: String = consts.iter().map(|c| format!("    print(a * {c}, {c} * a, a / {c}, a % {c}, a + 1 - (a - 3) * {c})\n")).collect();
    let mut want = String::new();
    for a in values {
        for c in consts {
            let m = a.wrapping_mul(c);
            let e = a.wrapping_add(1).wrapping_sub(a.wrapping_sub(3).wrapping_mul(c));
            want += &format!("{m} {m} {} {} {e}\n", a.wrapping_div(c), a.wrapping_rem(c));
        }
    }
    let src = format!("long v[{}]\n{init}for i = 0, {} do\n    long a = v[i]\n{body}end\n", values.len(), values.len() - 1);
    let check = |o: String| for (i, (x, y)) in o.lines().zip(want.lines()).enumerate() {
        assert_eq!(x, y, "{} and {}", values[i / consts.len()], consts[i % consts.len()]);
    };
    let o = out(&src);
    assert_eq!(o.lines().count(), want.lines().count());
    check(o);
    let mut a = Amiga::new(true);
    a.start(&build(&format!("chipset aga\nconsole()\n{src}")), "\n");
    assert_eq!(a.run(2000), Some(0));
    assert_eq!(a.output.lines().count(), want.lines().count());
    check(a.output);
}

/// Rows are drawn by the processor, whole words without reading the screen, texts in one go:
/// the picture must be the one of single pixels and single letters.
#[test]
fn fast_drawing_is_exact() {
    let run = |src: String| {
        let mut a = Amiga::new(false);
        a.start(&build(&format!("screen(320, 256, 5)\nfor i = 0, 31 do color(i, i * 0x080808) end\n{src}\nwhile true do end")), "\n");
        a.run(1500);
        assert_eq!(a.bus.wild, None);
        a.bus.render()
    };
    let mut seed = 1u32;
    let mut rnd = |n: u32| { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); (seed >> 16) % n };
    let (mut fast, mut slow) = ("cls(9)\n".to_string(), "cls(9)\n".to_string());
    slow += "function box(long x, long y, long w, long h, long c)\n    for j = y, y + h - 1 do for i = x, x + w - 1 do plot(i, j, c) end end\nend\n";
    for y in 0..120 {
        let (x, w) = match y % 4 { 0 => (rnd(20) * 16, rnd(8) * 16 + 16), 1 => (rnd(300), rnd(16) + 1), 2 => (rnd(200), rnd(90) + 1), _ => (290, 60) };
        let (h, c) = (if y % 10 == 0 { 2 } else { 1 }, rnd(32));
        fast += &format!("fill_rect({x}, {}, {w}, {h}, {c})\n", y * 2);
        slow += &format!("box({x}, {}, {w}, {h}, {c})\n", y * 2);
    }
    assert!(run(fast) == run(slow), "rows");

    // points, some of them outside
    let (mut set, mut slow) = (String::new(), "cls(9)\n".to_string());
    for i in 0..90 {
        let (x, y) = (rnd(400) as i32 - 40, rnd(330) as i32 - 40);
        set += &format!("x[{i}] = {x}\ny[{i}] = {y}\n");
        slow += &format!("plot({x}, {y}, {})\n", [0, 21, 31][i / 30]);
    }
    let fast = format!("word x[90]\nword y[90]\n{set}cls(9)\nplot_list(addr(x), addr(y), 30, 0)\nplot_list(addr(x[30]), addr(y[30]), 30, 21)
plot_list(addr(x[60]), addr(y[60]), 30, 31)\nplot_list(addr(x), addr(y), 0, 5)");
    assert!(run(fast) == run(slow), "points");

    let text = "Hello, World! 0123456789 {|}~ and the rest of a long line that wraps";
    for (ink, paper) in [(31, 0), (0, 31), (5, 26), (21, 21), (12, -1), (0, -1)] {
        let head = format!("cls(9)\nink({ink})\npaper({paper})\n");
        let (mut a, mut b) = (head.clone(), head);
        for (row, col, n) in [(0, 0, 68), (3, 1, 5), (4, 2, 6), (5, 3, 7), (6, 37, 9), (9, 0, 40), (12, 39, 2), (30, 5, 68)] {
            a += &format!("at({row}, {col})\nwrite(\"{}\")\n", &text[..n]);
            b += &format!("at({row}, {col})\n");
            for c in text[..n].chars() { b += &format!("write(\"{c}\")\n"); }
        }
        let (a, b) = (run(a), run(b));
        assert!(a == b, "text {ink} on {paper}");
    }
    let picture = |ink, paper| run(format!("cls({})\nink({ink})\npaper({paper})\nat(2, 1)\nwrite(\"{}\")", if paper < 0 { 6 } else { paper }, &text[..30])).2;
    let plain = picture(31, 0);
    assert!(plain.iter().any(|p| p[0] > 0));
    for (ink, paper) in [(0, 31), (5, 26), (12, -1), (0, -1)] {
        let (i, back) = (ink as usize, if paper < 0 { 6 } else { paper as usize });
        let p = picture(ink, paper);
        let level = |c: usize| p.iter().zip(&plain).find(|(_, q)| (q[0] > 0) == (c == 1)).unwrap().0[0];
        assert!(level(1) as usize / 8 == i / 2 * 2 || level(1) as usize / 17 == i / 2, "ink {ink} on {back}");
        for (x, q) in p.iter().zip(&plain) { assert_eq!(x[0], level((q[0] > 0) as usize)); }
    }
}

/// Moving objects leave the picture as it was; sprites with 15 colours and wide ones.
#[test]
fn objects_and_wide_sprites() {
    let dir = Path::new("target/objects");
    std::fs::create_dir_all(dir).unwrap();
    for f in ["sprite_same.png", "same2.png"] {
        std::fs::copy(Path::new("testdata").join(f), dir.join(f)).unwrap();
    }
    let run = |aga: bool, src: &str| {
        let exe = compile(&dir.join("p.l68kn"), Some(src)).unwrap_or_else(|e| panic!("{e:?}")).exe;
        let mut a = Amiga::new(aga);
        a.start(&exe, "\n");
        a.run(300);
        assert_eq!(a.bus.wild, None);
        a.bus.render()
    };
    let back = "asset p = image(\"same2.png\")
screen(320, 256, 5)
image_palette(p)
double_buffer()
for i = 0, 40 do fill_circle(random(320), random(256), 20, i % 31 + 1) end
copy_screen()
";
    let clean = run(false, &format!("{back}flip()\nwhile true do end"));
    let moved = "for f = 0, 20 do
    bobs_restore()
    for i = 0, 15 do bob(p, i * 21 + f * 3 - 20, i * 17 - 10) end
    bob_part(p, 300, 100 + f, 5, 3, 20, 10, FLIP_X)
    flip()
end
";
    let dirty = run(false, &format!("{back}{moved}while true do end"));
    let after = run(false, &format!("{back}{moved}bobs_restore() flip() bobs_restore() flip()\nwhile true do end"));
    assert!(clean.2 != dirty.2);
    assert!(clean.2 == after.2);
    let after = run(false, &format!("{back}{moved}bobs_restore() flip() bobs_restore()\nwhile true do end"));
    assert!(clean.2 == after.2);

    let spr = "asset s = sprite(\"sprite_same.png\", 16, 15)
asset w = sprite(\"sprite_same.png\", 32, 15)
asset n = sprite(\"sprite_same.png\")
screen(320, 256, 5)
";
    let (w, _, p) = run(false, &format!("{spr}sprite_set(4, n, 0) sprite_set(6, n, 0)
sprite_set(2, s, 1) sprite_move(2, 100, 50) sprite_set(0, w, 0) sprite_move(4, 10, 10) sprite_move(6, 24, 20)
if not sprite_width(32) and sprite_collision(4, 6) and not sprite_collision(2, 4) then fill_rect(0, 0, 4, 4, 1) end\nwhile true do end"));
    let colour = |x: usize, y: usize| (x / 4 + y) % 16;
    let pal = |i: usize, aga: bool| [i * 8, 255 - i * 7, i * 53 % 256].map(|v| if aga { v as u8 } else { (v >> 4) as u8 * 17 });
    for y in 0..12 {
        for x in 0..16 {
            let c = colour(x + 16, y);
            // the colours are sorted when a sprite is made, so only they themselves are the same
            assert_eq!(p[(50 + y) * w + 100 + x], if c == 0 { [0; 3] } else { pal(c, false) }, "{x},{y}");
        }
    }
    assert_ne!(p[0], [0; 3], "collisions");
    let (w, _, p) = run(true, &format!("{spr}if sprite_width(32) and sprite_set(0, w, 2) and sprite_set(2, s, 0) then fill_rect(0, 0, 4, 4, 1) end
sprite_move(0, 201, 101) sprite_move(2, 240, 30)
if sprite_collision(0, 2) then cls(1) end sprite_move(2, 230, 105) if not sprite_collision(0, 2) then cls(1) end
sprite_move(2, 240, 30)\nwhile true do end"));
    assert_ne!(p[0], [0; 3]);
    assert_eq!(p[20], [0; 3]);
    for y in 0..12 {
        for x in 0..32 {
            let c = colour(x + 64, y);
            assert_eq!(p[(101 + y) * w + 201 + x], if c == 0 { [0; 3] } else { pal(c, true) }, "{x},{y}");
            let c = if x < 16 { colour(x, y) } else { 0 };
            assert_eq!(p[(30 + y) * w + 240 + x], if c == 0 { [0; 3] } else { pal(c, true) }, "small {x},{y}");
        }
    }
}

#[test]
fn screens_by_chipset() {
    let exe = build("
bool deep = screen(640, 256, 8)
if not deep then deep = screen(640, 200, 4) color(3, 0xff0000) else color(3, 0x00ff00) end
double_buffer()
cls(3)
flip()
while true do end
");
    for (aga, h, c) in [(false, 200, [255, 0, 0]), (true, 256, [0, 255, 0])] {
        let mut a = Amiga::new(aga);
        a.start(&exe, "\n");
        a.run(60);
        let (w, hh, p) = a.bus.render();
        assert_eq!((w, hh, p[0], p[w * hh - 1]), (640, h, c, c));
    }
    // an AGA program does not start on an old machine
    let mut a = Amiga::new(false);
    a.start(&build("chipset aga\nlong a = 70000\nprint(a * a)"), "\n");
    assert_eq!(a.run(10), Some(20));
    assert!(a.output.contains("AGA"));
    assert_eq!(a.allocated.len(), 4);
    let mut a = Amiga::new(true);
    a.start(&build("chipset aga\nconsole()\nlong a = 70000\nprint(a * a / 3)"), "\n");
    assert_eq!(a.run(10), Some(0));
    assert_eq!(a.output, format!("{}\n", (70000i64 * 70000) as i32 / 3));
}

#[test]
fn runtime_library_loads() {
    assert!(library().functions.len() > 80);
}

// ---------------------------------------------------------------- the compiler and the IDE on the Amiga

fn file(p: &str) -> Vec<u8> {
    std::fs::read(Path::new("..").join(p)).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn native(files: &[(&str, Vec<u8>)], args: &str) -> Amiga {
    let exe = compile(Path::new("../selfhost/l68knc.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(false);
    a.files.insert("l68kn.lib".into(), library().file());
    for (n, d) in files {
        a.files.insert(n.to_string(), d.clone());
    }
    a.start(&exe, &format!("{args}\n"));
    assert!(a.run(40_000).is_some(), "the compiler did not end");
    a
}

/// The compiler running on the Amiga compiles itself to the same bytes as the
/// compiler on the PC does.
#[test]
fn selfhost_same_program() {
    let names = ["l68knc.l68kn", "limits-big.l68kn", "compiler.l68kn", "asm68k.l68kn", "convert.l68kn", "amiga.l68kn"];
    let files: Vec<_> = names.iter().map(|n| (*n, file(&format!("selfhost/{n}")))).collect();
    let a = native(&files, "l68knc.l68kn out");
    println!("{} instructions\n{}", a.instructions, a.output);
    let want = compile(Path::new("../selfhost/l68knc.l68kn"), None).unwrap().exe;
    assert!(a.files["out"] == want, "different programs");
}

/// It is big enough for the editor and l68paint too, as the second disk says.
#[test]
fn selfhost_editor() {
    let files: Vec<_> = std::fs::read_dir("../selfhost").unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".l68kn")).collect();
    let files: Vec<_> = files.iter().map(|n| (n.as_str(), file(&format!("selfhost/{n}")))).collect();
    for n in ["ide.l68kn", "paint.l68kn", "map.l68kn", "window.l68kn"] {
        let a = native(&files, &format!("{n} out"));
        assert!(a.files.contains_key("out"), "{}", a.output);
        assert!(a.files["out"] == compile(&Path::new("../selfhost").join(n), None).unwrap().exe, "different programs");
    }
}

#[test]
fn selfhost_errors() {
    let a = native(&[("a.l68kn", b"include \"b.l68kn\"\nprint(1)\n".to_vec()), ("b.l68kn", b"\nlong x = \n  y\n".to_vec())], "a.l68kn");
    assert_eq!(a.output, "b.l68kn:3:3: error: this name is not known\n");
    let a = native(&[("a.l68kn", b"include \"c\"\nprint(z)\n".to_vec()), ("c", b"long x\n".to_vec())], "a.l68kn");
    assert_eq!(a.output, "a.l68kn:2:7: error: this name is not known\n");
}

fn ide(aga: bool, files: &[(&str, &str)], arg: &str) -> Amiga {
    ide_on(aga, None, files, arg)
}
/// l68wb on a screen of the system if there is a size for the Workbench
fn ide_on(aga: bool, workbench: Option<(u16, u16, u32)>, files: &[(&str, &str)], arg: &str) -> Amiga {
    let exe = compile(Path::new("../selfhost/ide.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(aga);
    if workbench.is_some() {
        a.name = "DH0:L68KN/l68wb".into();
        a.workbench = workbench;
    }
    a.files.insert("l68kn.lib".into(), library().file());
    a.files.insert("l68kn.hlp".into(), file("docs/l68kn.hlp"));
    for (n, d) in files {
        a.files.insert(n.to_string(), d.as_bytes().to_vec());
    }
    a.start(&exe, &format!("{arg}\n"));
    a.run(100);
    // the splash screen
    a.save_png("target/ide-splash.png");
    a.keys("esc");
    a.run(100);
    a
}

/// Run until the editor has nothing left to do.
fn settle(a: &mut Amiga) {
    for _ in 0..2000 {
        if a.events.is_empty() || a.run(5).is_some() {
            break;
        }
    }
    a.run(150);
}

#[test]
fn ide_edits_builds_and_runs() {
    let mut a = ide(false, &[], "t.l68kn");
    a.text("for i = 1, 3 do\nprint(i * 7)\n");
    a.keys("bs bs bs bs");
    a.text("end\nfile_save(\"done\", \"ok\", 3)\nx");
    a.keys("bs C-z C-z C-s");
    settle(&mut a);
    a.save_png("target/ide-save.png");
    let text = String::from_utf8_lossy(&a.files["t.l68kn"]).into_owned();
    assert_eq!(text, "for i = 1, 3 do\n    print(i * 7)\nend\nfile_save(\"done\", \"ok\", 3)\n");
    a.save_png("target/ide.png");
    a.keys("C-r");
    settle(&mut a);
    a.run(600);
    a.save_png("target/ide-run.png");
    assert_eq!(a.files["done"], b"\x02ok");
    let want = compile(Path::new("t.l68kn"), Some(&text)).unwrap().exe;
    assert!(a.files["t"] == want);
    println!("the program ran");
    // a key ends the program, then the editor is back
    a.keys("a");
    settle(&mut a);
    a.save_png("target/ide-back.png");
    println!("back");
    a.keys("C-q");
    settle(&mut a);
    assert_eq!(a.run(200), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks, "memory was not given back");
}

/// The debugger: a place to stop, steps, variables, a new value, the end.
#[test]
fn ide_debugs() {
    let main = "include \"part.l68kn\"\nstruct place\n    word x\n    byte y[2]\nend\nlong n = 5\nstring s = \"abc\"\nplace q\nbyte big[300]\nlong list[] = {4, 5, 6}\nfixed f = -1.5\nscreen(320, 256, 2)\nq.x = 77\nbig[2] = 9\nn = twice(n)\nwhile not key(KEY_ESC) do vsync() end\nfile_save(\"n\", str(n), 9)\n";
    let part = "function twice(long v) -> long\n    long w = v\n    for i = 1, 2 do\n        w += v\n    end\n    return w\nend\n";
    for workbench in [None, Some((640, 256, 2))] {
        let w = workbench.is_some();
        let mut a = ide_on(false, workbench, &[("d.l68kn", main), ("part.l68kn", part)], "d.l68kn");
        a.keys("C-o down down ret");
        settle(&mut a);
        a.keys("down down down F9 up up ret bs F4 C-d");
        settle(&mut a);
        a.run(100);
        a.save_png(&format!("target/ide-debug-start-{w}.png"));
        a.text("  ");
        settle(&mut a);
        a.text("r");
        settle(&mut a);
        a.run(50);
        a.save_png(&format!("target/ide-debug-{w}.png"));
        a.keys("tab ret");
        a.text("100\n");
        a.keys("tab");
        settle(&mut a);
        a.save_png(&format!("target/ide-debug-change-{w}.png"));
        a.text("u");
        settle(&mut a);
        a.run(50);
        a.text("o");
        settle(&mut a);
        a.run(50);
        a.save_png(&format!("target/ide-debug-out-{w}.png"));
        a.text("r");
        settle(&mut a);
        // the program waits in a loop: F10 stops it there
        a.keys("F10");
        settle(&mut a);
        a.run(50);
        a.save_png(&format!("target/ide-debug-f10-{w}.png"));
        a.text("r");
        settle(&mut a);
        a.keys("esc");
        settle(&mut a);
        // i became 100, so the loop ended after 5 + 5
        assert_eq!(&a.files["n"][..3], b"\x0210");
        a.keys("a");
        settle(&mut a);
        a.run(100);
        a.save_png(&format!("target/ide-debug-end-{w}.png"));
        assert!(!a.files.contains_key("d.debug"));
        a.keys("C-q");
        settle(&mut a);
        assert_eq!(a.run(200), Some(0));
        assert_eq!(a.allocated.len(), a.start_hunks);
        assert_eq!(a.bus.wild, None);
    }
}

/// A file on a floppy image, found as the system does it.
fn on_disk(d: &[u8], path: &str) -> Option<Vec<u8>> {
    let l = |b: usize, at: usize| u32::from_be_bytes(d[b * 512 + at..][..4].try_into().unwrap()) as usize;
    let sum = |b: usize| (0..128).fold(0u32, |s, i| s.wrapping_add(l(b, i * 4) as u32));
    let free = |b: usize| l(881, 4 + (b - 2) / 32 * 4) >> ((b - 2) % 32) & 1 == 1;
    assert_eq!((sum(880), sum(881), l(880, 316)), (0, 0, 881));
    let mut b = 880;
    for p in path.split('/') {
        let h = p.bytes().fold(p.len(), |h, c| (h * 13 + c.to_ascii_uppercase() as usize) & 0x7ff) % 72;
        let dir = b;
        b = l(b, 24 + h * 4);
        while b != 0 {
            assert!((sum(b), l(b, 4), l(b, 500)) == (0, b, dir) && !free(b), "header of {p}");
            if d[b * 512 + 433..][..d[b * 512 + 432] as usize].eq_ignore_ascii_case(p.as_bytes()) {
                break;
            }
            b = l(b, 496);
        }
        if b == 0 {
            return None;
        }
    }
    let (head, mut data, mut table, mut n) = (b, vec![], b, 0);
    b = l(head, 16);
    while b != 0 {
        if n == 72 {
            table = l(table, 504);
            assert!(sum(table) == 0 && l(table, 0) == 16 && l(table, 500) == head && !free(table));
            n = 0;
        }
        assert_eq!(l(table, 308 - n * 4), b);
        n += 1;
        assert!(sum(b) == 0 && l(b, 4) == head && !free(b));
        data.extend_from_slice(&d[b * 512 + 24..][..l(b, 12)]);
        b = l(b, 16);
    }
    assert_eq!((data.len(), l(table, 8), l(table, 504)), (l(head, 324), n, 0));
    Some(data)
}

/// Make disk: to a floppy, bad and protected ones, to a file; the drawer `disk`, an icon.
#[test]
fn ide_makes_disks() {
    let src = "asset hum = sample(\"hum.wav\")\nlong n[] = {1, 2, 3}\nprint(n[1])\n";
    let mut a = ide(false, &[("game.l68kn", src), ("program.icon", "icon"), ("disk/readme", "read me")], "game.l68kn");
    a.files.insert("hum.wav".into(), std::fs::read("../examples/assets/boom.wav").unwrap());
    let big: Vec<u8> = (0..200_000u32).map(|i| (i * 7 / 3) as u8).collect();
    a.files.insert("disk/levels/one".into(), big.clone());
    a.floppies.insert(0, vec![]);
    a.floppies.insert(1, vec![0xaa; 901120]);
    let check = |a: &Amiga, d: &[u8]| {
        assert_eq!(on_disk(d, "game").unwrap(), a.files["game"]);
        assert_eq!(on_disk(d, "s/startup-sequence").unwrap(), b"\"game\"\n");
        assert_eq!(on_disk(d, "GAME.info").unwrap(), b"icon");
        assert_eq!(on_disk(d, "readme").unwrap(), b"read me");
        assert!(on_disk(d, "levels/one").unwrap() == big);
        assert_eq!(on_disk(d, "levels/two"), None);
        let boot = d[..1024].chunks(4).fold(0u32, |s, v| { let (v, c) = s.overflowing_add(u32::from_be_bytes(v.try_into().unwrap())); v + c as u32 });
        assert_eq!(boot, !0);
    };
    a.keys("F8");
    settle(&mut a);
    a.run(400);
    a.save_png("target/ide-disk.png");
    // the program is on the disk in DF0, so this one is never written; the next drive has another
    a.keys("ret esc tab ret");
    settle(&mut a);
    a.run(2500);
    a.save_png("target/ide-disk-done.png");
    check(&a, &a.floppies[&1]);
    a.keys("esc F8");
    settle(&mut a);
    a.run(400);
    a.text("f");
    settle(&mut a);
    a.run(2500);
    assert!(a.files["game.adf"] == a.floppies[&1]);
    // with an installer: the same script as the compiler on the PC writes
    let dir = Path::new("target/setup");
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("disk/levels")).unwrap();
    std::fs::write(dir.join("disk/readme"), "read me").unwrap();
    std::fs::write(dir.join("disk/levels/one"), &big).unwrap();
    let pc = crate::game_files("game", &a.files["game"], dir, true).unwrap();
    let pc = |n: &str| pc.iter().find(|f| f.0 == n).unwrap().1.clone();
    a.files.insert("setup.script".into(), file("assets/setup.script"));
    a.files.insert("setup.icon".into(), file("assets/setup.icon"));
    a.keys("esc F8");
    settle(&mut a);
    a.run(400);
    a.text("s");
    settle(&mut a);
    a.run(300);
    a.save_png("target/ide-setup.png");
    a.text("f");
    settle(&mut a);
    a.run(2500);
    let d = a.files["game.adf"].clone();
    let lines = |t: Vec<u8>| {
        let mut l: Vec<String> = String::from_utf8(t).unwrap().lines().map(String::from).collect();
        l.sort(); // the files come in another order
        l
    };
    assert_eq!(lines(on_disk(&d, "Install").unwrap()), lines(pc("Install")));
    assert!(lines(pc("Install")).contains(&"(copyfiles (source \"levels\") (dest (tackon #to \"levels\")) (all))".to_string()));
    assert_eq!(on_disk(&d, "install.info").unwrap(), pc("Install.info"));
    check(&a, &d);
    a.keys("esc F8");
    settle(&mut a);
    a.run(400);
    a.text("s");
    settle(&mut a);
    a.keys("esc");
    settle(&mut a);
    // a bad track, then a write-protected disk
    a.bad_track = Some(3);
    a.keys("esc F8");
    settle(&mut a);
    a.run(400);
    a.keys("tab ret");
    settle(&mut a);
    a.run(500);
    a.save_png("target/ide-disk-bad.png");
    a.floppies.insert(1, vec![0]);
    a.keys("esc F8");
    settle(&mut a);
    a.run(400);
    a.keys("tab ret");
    settle(&mut a);
    a.run(500);
    a.save_png("target/ide-disk-protected.png");
    a.keys("esc C-q");
    settle(&mut a);
    assert_eq!(a.run(300), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
    assert_eq!(a.bus.wild, None);
}

fn click(a: &mut Amiga, x: i16, y: i16) {
    drag(a, x, y, 0, 0, 0);
}
/// Press a button at a place, move and release it.
fn drag(a: &mut Amiga, x: i16, y: i16, dx: i16, dy: i16, button: u16) {
    a.events.push_back((2, 0, 0, -9000, -9000));
    a.events.push_back((2, 0, 0, x, y));
    a.events.push_back((2, 0x68 + button, 0, 0, 0));
    for i in 0..4 {
        a.events.push_back((2, 0, 0, dx * (i + 1) / 4 - dx * i / 4, dy * (i + 1) / 4 - dy * i / 4));
        a.events.push_back((2, 0, 0, 0, 0));
        a.events.push_back((2, 0, 0, 0, 0));
    }
    a.events.push_back((2, 0xe8 + button, 0, 0, 0));
    settle(a);
    a.run(50);
}

/// l68paint: draw, fill, frames, mirror, colours, save; the picture is what the compiler reads.
#[test]
fn paint() {
    let exe = compile(Path::new("../selfhost/paint.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(false);
    a.start(&exe, "x.iff|16|3\n");
    a.run(200);
    a.save_png("target/paint-new.png");
    // big pixels of 12 x 12 from 4, 10 on
    let at = |x: i16, y: i16| (4 + x * 12 + 5, 10 + y * 12 + 5);
    let (x, y) = at(2, 3);
    drag(&mut a, x, y, 12 * 5, 0, 0);
    a.keys("b ]");
    settle(&mut a);
    let (x, y) = at(4, 6);
    drag(&mut a, x, y, 12 * 6, 12 * 4, 0);
    let (x, y) = at(6, 8);
    a.keys("d");
    settle(&mut a);
    drag(&mut a, x, y, 0, 0, 1);
    a.save_png("target/paint-drawn.png");
    a.keys(". r");
    settle(&mut a);
    let (x, y) = at(1, 1);
    drag(&mut a, x, y, 12 * 8, 12 * 8, 0);
    a.keys("f ]");
    settle(&mut a);
    let (x, y) = at(3, 3);
    click(&mut a, x, y);
    a.keys("right x");
    settle(&mut a);
    a.run(50);
    a.save_png("target/paint-second.png");
    a.keys("o");
    settle(&mut a);
    a.run(20);
    a.save_png("target/paint-colour.png");
    a.keys("left left ret h");
    settle(&mut a);
    a.save_png("target/paint-help.png");
    a.keys("a s");
    settle(&mut a);
    a.run(200);
    a.save_png("target/paint-saved.png");
    a.keys("esc");
    settle(&mut a);
    assert_eq!(a.run(200), Some(1));
    assert_eq!(a.allocated.len(), a.start_hunks);
    assert_eq!(a.bus.wild, None);
    std::fs::create_dir_all("target/paint").unwrap();
    std::fs::write("target/paint/x.iff", &a.files["x.iff"]).unwrap();
    let s = crate::compiler::convert(2, Path::new("target/paint/x.iff")).unwrap()[16..].to_vec();
    assert_eq!(s[..8], [0, 16, 0, 4, 0, 2, 0, 3]);
    // the compiler gives a sprite's colours other numbers: white, red and green are 1, 2 and 3 here
    let number = |c: u8| if c == 0 { 0 } else { match s[4 + c as usize * 4..][1..4] { [0xff, 0xff, 0xff] => 1, [_, 0x22, 0x22] => 2, _ => 3u8 } };
    let row = |f: usize, y: usize| -> Vec<u8> {
        let at = 68 + (f * 16 + y) * 4;
        let w = |i: usize| (s[at + i] as u16) << 8 | s[at + i + 1] as u16;
        (0..16).map(|x| (w(0) >> (15 - x) & 1) as u8 | ((w(2) >> (15 - x) & 1) as u8) << 1).map(number).collect()
    };
    assert_eq!(row(0, 3), [0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(row(0, 8), [0, 0, 0, 0, 2, 2, 0, 2, 2, 2, 2, 0, 0, 0, 0, 0]);
    // moved to the right by one and mirrored
    assert_eq!(row(1, 4), [0, 0, 0, 0, 0, 2, 3, 3, 3, 3, 3, 3, 3, 2, 0, 0]);
}

/// A map file of 5 x 3 cells with tiles of 16 x 16, as l68map writes it.
fn small_map() -> Vec<u8> {
    let mut m = b"L68T\0\0\0\x01\0\0\0\0\0\0\0\0\0\x05\0\x03\0\x10\0\x10".to_vec();
    m.resize(16 + 320, 0);
    m[16 + 64 + 3] = 0x81;
    m.extend([1, 2, 3, 4, 5, 0, 0, 9, 0, 0, 16, 15, 14, 13, 12]);
    m
}

#[test]
fn maps() {
    std::fs::create_dir_all("target/map").unwrap();
    std::fs::write("target/map/a.map", small_map()).unwrap();
    std::fs::copy("../examples/assets/tiles.png", "target/map/tiles.png").unwrap();
    let src = "
asset m = map(\"a.map\")
asset t = image(\"tiles.png\")
print(map_width(m), map_height(m), map_get(m, 2, 0), map_get(m, 4, 2), map_get(m, 5, 0), map_get(m, -1, 0), map_get(m, 0, 3))
print(map_flags(m, 2, 0), map_flags(m, 3, 0), map_flags(m, 9, 9))
map_set(m, 5, 5, 7)
map_set(m, 0, 1, 16)
print(map_get(m, 0, 1))
screen(320, 256, 5)
image_palette(t)
cls(7)
draw_map(m, t, 10, 20, 0, 0, 5, 3)
draw_map(m, t, 200, 30, 3, 1, 9, 9)
bool same = true
for y = 0, 2 do
    for x = 0, 4 do
        long n = map_get(m, x, y) - 1
        if n >= 0 then draw_image_part(t, 10 + x * 16, 120 + y * 16, n % 8 * 16, n / 8 * 16, 16, 16) end
    end
end
for y = 0, 63 do
    for x = 0, 127 do
        if point(x, 16 + y) ~= point(x, 116 + y) then same = false end
    end
end
print(same)
file_save(\"r\", \"x\", 1)";
    for aga in [false, true] {
        let exe = compile(Path::new("target/map/t.l68kn"), Some(&format!("console()\n{src}\nexit(0)"))).unwrap_or_else(|e| panic!("{e:?}")).exe;
        let mut a = Amiga::new(aga);
        a.start(&exe, "\n");
        assert_eq!(a.run(1500), Some(0));
        assert_eq!(a.output, "5 3 3 12 0 0 0\n129 0 0\n16\ntrue\n");
        assert_eq!(a.bus.wild, None);
    }
    let bad = compile(Path::new("target/map/t.l68kn"), Some("asset m = map(\"tiles.png\")"));
    assert_eq!(bad.err().unwrap().msg, "this is not a map of l68map");
}

/// l68map from the editor, then a project: saved, closed, opened again.
#[test]
fn ide_maps_and_projects() {
    let main = "asset tiles = image(\"tiles.png\")\nasset level = map(\"one.map\")\ninclude \"part.l68kn\"\nprint(map_get(level, 1, 1))\nfile_save(\"n\", str(map_get(level, 1, 1)), 3)\nexit(0)\n";
    let mut a = ide(false, &[("game/main.l68kn", main), ("game/part.l68kn", "function f()\n    f()\nend\n"), ("other.l68kn", "exit(1)\n")], "game/main.l68kn");
    a.files.insert("game/tiles.png".into(), std::fs::read("../examples/assets/tiles.png").unwrap());
    a.files.insert("l68map".into(), compile(Path::new("../selfhost/map.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe);
    a.keys("down F6 ret");
    settle(&mut a);
    a.run(500);
    a.save_png("target/map-new.png");
    // the twelfth tile, cells 1, 1 to 4, 1
    click(&mut a, 3 * 16 + 5, 210 + 16 + 5);
    drag(&mut a, 24, 8 + 24, 48, 0, 0);
    a.keys("b ] ] ]");
    settle(&mut a);
    drag(&mut a, 8 + 7 * 16, 8 + 40, 64, 48, 0);
    a.keys("p");
    settle(&mut a);
    a.save_png("target/map-drawn.png");
    click(&mut a, 24, 8 + 24);
    a.keys("g 1 3 ret");
    settle(&mut a);
    a.keys("f");
    settle(&mut a);
    drag(&mut a, 8 + 9 * 16, 8 + 60, 0, 0, 0);
    a.keys("t");
    settle(&mut a);
    a.save_png("target/map-all.png");
    a.keys("esc h");
    settle(&mut a);
    a.save_png("target/map-help.png");
    a.keys("ret s");
    settle(&mut a);
    a.run(100);
    a.save_png("target/map-saved.png");
    a.keys("esc");
    settle(&mut a);
    a.run(300);
    let m = a.files["game/one.map"][16..].to_vec();
    assert_eq!((&m[..8], &m[8..18], m[64 + 12]), (&[0u8, 40, 0, 12, 0, 16, 0, 16][..], &b"\x09tiles.png"[..], 5));
    assert_eq!(m[320 + 40..][..6], [0, 12, 12, 12, 12, 0]);
    assert!(m[320 + 2 * 40 + 7..][..5] == [12; 5], "{:?}", &m[320 + 80..][..40]);
    // the map knows its picture now; then the project with two texts and a place to stop
    a.keys("F6");
    settle(&mut a);
    a.run(300);
    a.keys("esc down F6");
    settle(&mut a);
    a.run(300);
    a.keys("down F9 F4 C-p ret");
    settle(&mut a);
    a.save_png("target/project.png");
    assert_eq!(String::from_utf8_lossy(&a.files["game/main.l68prj"]), "main=main.l68kn\ntext=main.l68kn|3\ntext=part.l68kn|2\nstop=part.l68kn|2\nfront=main.l68kn\n");
    a.keys("F10 down down down down down down down ret");
    settle(&mut a);
    a.save_png("target/project-closed.png");
    a.keys("C-q");
    settle(&mut a);
    assert_eq!(a.run(300), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
    let mut b = Amiga::new(false);
    b.files.extend(a.files.iter().map(|(n, d)| (n.clone(), d.clone())));
    b.start(&compile(Path::new("../selfhost/ide.l68kn"), None).unwrap().exe, "game/main.l68prj\n");
    b.run(400);
    b.keys("esc F4");
    settle(&mut b);
    b.save_png("target/project-again.png");
    b.keys("C-r");
    settle(&mut b);
    b.run(1500);
    assert_eq!(b.files["n"][..3], *b"\x0212");
    b.keys("C-q");
    settle(&mut b);
    assert_eq!(b.run(300), Some(0));
    assert_eq!(b.bus.wild, None);
    assert_eq!(String::from_utf8_lossy(&b.files["l68ide.prefs"]), "project=disk:game/main.l68prj\n");
}

/// F6 opens what a line names: our own paint program, another one, a text; the main program
/// and the open texts are there again the next time.
#[test]
fn ide_opens_files_and_remembers() {
    let main = "asset s = sprite(\"s.png\")\nasset t = sprite(\"new.iff\", 32, 15)\ninclude \"part.l68kn\"\nfile_save(\"ran\", \"x\", 1)\nexit(0)\n";
    for workbench in [None, Some((640, 256, 2))] {
        let mut a = ide_on(false, workbench, &[("main.l68kn", main), ("part.l68kn", "function f()\nend\n")], "main.l68kn");
        a.files.insert("s.png".into(), std::fs::read("testdata/sprite.png").unwrap());
        a.files.insert("l68paint".into(), compile(Path::new("../selfhost/paint.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe);
        a.keys("F6");
        settle(&mut a);
        a.run(300);
        a.save_png("target/ide-paint.png");
        a.keys("x s esc");
        settle(&mut a);
        a.run(300);
        a.save_png("target/ide-paint-back.png");
        a.text("y");
        settle(&mut a);
        a.keys("C-s");
        settle(&mut a);
        assert!(a.files["main.l68kn"].starts_with(b"asset s = sprite(\"s.iff\")\n"), "{}", String::from_utf8_lossy(&a.files["main.l68kn"]));
        a.keys("down F6");
        settle(&mut a);
        a.run(200);
        a.save_png("target/ide-paint-new.png");
        a.keys("s esc");
        settle(&mut a);
        a.run(300);
        assert_eq!(a.files["new.iff"][20..24], [0, 128, 0, 32]);
        // the program for pictures
        a.keys("F10 right right down down down down down down down ret");
        settle(&mut a);
        a.text("Work:DPaint\n");
        a.keys("F6");
        settle(&mut a);
        assert_eq!(a.commands.last().unwrap(), if workbench.is_some() { "Run >NIL: Work:DPaint \"new.iff\"" } else { "Work:DPaint \"new.iff\"" });
        // main.l68kn stays the program when another text is in front
        a.keys("C-k down F6 C-r");
        settle(&mut a);
        a.run(1500);
        assert!(a.files.contains_key("ran"));
        a.save_png("target/ide-main.png");
        a.keys("C-q");
        settle(&mut a);
        assert_eq!(a.run(300), Some(0));
        assert_eq!(a.allocated.len(), a.start_hunks);
        assert_eq!(a.bus.wild, None);
        println!("{}", String::from_utf8_lossy(&a.files["l68ide.prefs"]));
        let files: Vec<_> = a.files.iter().map(|(n, d)| (n.clone(), d.clone())).collect();
        let mut b = Amiga::new(false);
        b.files.extend(files);
        b.files.remove("ran");
        b.start(&compile(Path::new("../selfhost/ide.l68kn"), None).unwrap().exe, "\n");
        b.run(400);
        b.keys("esc C-r");
        settle(&mut b);
        b.run(1500);
        b.save_png("target/ide-again.png");
        assert!(b.files.contains_key("ran"));
        b.keys("C-q");
        settle(&mut b);
        assert_eq!(b.run(300), Some(0));
    }
}

/// F1 on a keyword, a library function and an unknown word; contents, pages, search.
#[test]
fn ide_help() {
    let mut a = ide(false, &[], "t.l68kn");
    let mut n = 0;
    let mut shot = |a: &mut Amiga| {
        settle(a);
        n += 1;
        a.save_png(&format!("target/help-{n}.png"));
        a.bus.render().2
    };
    a.text("repeat");
    a.keys("F1");
    let page = shot(&mut a);
    a.text(" pnp");
    assert!(shot(&mut a) == page, "Space, P, N, P come back to the page");
    a.keys("up down");
    assert!(shot(&mut a) == page);
    a.keys("esc ret");
    a.text("sprite_move");
    a.keys("F1");
    let function = shot(&mut a);
    a.keys("esc ret");
    a.text("zzz");
    a.keys("F1");
    let contents = shot(&mut a);
    a.keys("down down down ret");
    let types = shot(&mut a);
    a.text("f");
    a.text("Sprite_Move(");
    a.keys("ret");
    shot(&mut a);
    a.text("c");
    a.keys("esc");
    settle(&mut a);
    a.text("ok");
    a.keys("C-s");
    settle(&mut a);
    a.save_png("target/help-after.png");
    assert_eq!(a.files["t.l68kn"], b"repeat\n    sprite_move\n    zzzok");
    assert!(page != function && function != contents && contents != types);
}

#[test]
fn ide_shows_the_error() {
    let mut a = ide(true, &[("e.l68kn", "long a = 1\n\nprint(a, b)\n")], "e.l68kn");
    a.keys("C-b");
    settle(&mut a);
    a.run(150);
    a.text("a");
    a.keys("del C-s");
    settle(&mut a);
    assert_eq!(a.files["e.l68kn"], b"long a = 1\n\nprint(a, a)\n");
    a.keys("F10 right right down");
    settle(&mut a);
    a.save_png("target/ide-menu.png");
}

#[test]
fn ide_clipboard_find_and_scroll() {
    let text: String = (1..=100).map(|i| format!("print({i}) -- line {i}\n")).collect();
    let mut a = ide(false, &[("s.l68kn", &text)], "s.l68kn");
    a.keys("C-f");
    a.text("line 77\n");
    a.keys("C-x up up up C-v");
    settle(&mut a);
    a.keys(&"down ".repeat(40));
    a.keys(&"up ".repeat(60));
    a.keys("S-down S-down C-x C-s");
    settle(&mut a);
    a.save_png("target/ide-scroll.png");
    let got = String::from_utf8_lossy(&a.files["s.l68kn"]).into_owned();
    let mut want: Vec<String> = text.lines().map(str::to_string).collect();
    let cut = want.remove(76);
    want.insert(73, cut);
    assert_eq!(got.lines().count(), 98, "{got}");
    assert_eq!(got.lines().filter(|l| l.contains("line 77")).count(), 1);
    // what incremental drawing left on the screen is what a full redraw shows
    let before = a.bus.render().2;
    a.keys("F1 esc");
    settle(&mut a);
    let after = a.bus.render().2;
    assert!(before[640 * 8..640 * 240] == after[640 * 8..640 * 240], "the screen is not up to date");
}

/// Replace, several texts at once and the list of functions.
#[test]
fn ide_replace_tabs_and_functions() {
    let one = "print(1) Print(2)\nfunction alpha()\n    print(3)\nend\nclass Two\n    function beta() end\nend\nprint(4)\n";
    let mut a = ide(false, &[("one.l68kn", one)], "one.l68kn");
    // from the second line on, round the end: yes, no, all; then undo it and do it all at once
    a.keys("down C-e");
    a.text("print\nwrite\n");
    a.text("yna");
    a.keys("C-s");
    settle(&mut a);
    let got = |a: &Amiga, n: &str| String::from_utf8_lossy(&a.files[n]).into_owned();
    assert_eq!(got(&a, "one.l68kn"), one.replace("print(3)", "write(3)").replace("print(1)", "write(1)").replace("Print(2)", "write(2)"));
    a.keys("C-z C-z C-z C-z C-s");
    settle(&mut a);
    assert_eq!(got(&a, "one.l68kn"), one);
    a.keys("C-e");
    a.text("PRINT(\n");
    a.keys("esc C-s");
    settle(&mut a);
    assert_eq!(got(&a, "one.l68kn"), one);
    // the list: b jumps to beta
    a.keys("F2");
    settle(&mut a);
    a.save_png("target/ide-functions.png");
    a.text("b\nzz");
    a.keys("C-s");
    settle(&mut a);
    assert_eq!(got(&a, "one.l68kn"), one.replace("    function beta", "zz    function beta"));
    // a second text; the first one keeps its place and its undo
    a.keys("C-n");
    a.text("print(\"two\")\n");
    a.keys("C-a");
    a.text("two.l68kn\n");
    a.keys("F4 C-z C-z up");
    a.text("yy");
    a.keys("F4");
    a.text("-- end");
    settle(&mut a);
    a.save_png("target/ide-tabs.png");
    // building saves both
    a.keys("C-b");
    settle(&mut a);
    a.run(2500);
    assert_eq!(got(&a, "two.l68kn"), "print(\"two\")\n-- end");
    assert_eq!(got(&a, "one.l68kn"), one.replace("class Two", "yyclass Two"));
    assert!(a.files.contains_key("two"));
    // close one, the other one is there; then leave
    a.keys("F4");
    a.text("x");
    a.keys("C-w n C-w y");
    a.text("three");
    a.keys("C-s");
    settle(&mut a);
    assert_eq!(got(&a, "two.l68kn"), "print(\"two\")\n-- endthree");
    let before = a.bus.render().2;
    a.keys("F1 esc");
    settle(&mut a);
    assert!(before[640 * 8..640 * 240] == a.bus.render().2[640 * 8..640 * 240], "the screen is not up to date");
    a.keys("C-q");
    assert_eq!(a.run(300), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
}

#[test]
fn no_file() {
    assert_eq!(out("byte b[4]\nprint(file_write(0, b, 4), file_read(0, b, 4), file_getc(0), file_seek(0, 1), file_pos(0))\nfile_close(0)"), "false 0 -1 false 0\n");
}

/// An Amiga with little memory: the editor makes room for the program, and nothing is drawn into nowhere.
#[test]
fn little_memory() {
    let src = "print(\"x\")\nlong n = free_memory()\nfile_save(\"n\", str(n), 9)\nexit(7)\n";
    let mut a = ide(false, &[("m.l68kn", src), ("w.l68kn", "exit(3)\n")], "m.l68kn");
    let used: u32 = a.allocated.values().sum();
    a.limit = used + 60000;
    for name in ["m", "w"] {
        a.keys("C-r");
        settle(&mut a);
        a.run(1500);
        assert_eq!(a.allocated.values().sum::<u32>(), used, "{name}");
        a.keys("C-o");
        a.keys("down ret");
        settle(&mut a);
        a.keys("C-w");
        settle(&mut a);
    }
    let n = String::from_utf8_lossy(&a.files["n"][1..][..a.files["n"][0] as usize]).parse::<u32>().unwrap();
    assert!((20_000..100_000).contains(&n), "{n}");
    a.keys("C-q");
    assert_eq!(a.run(300), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);

    let mut a = Amiga::new(false);
    a.limit = 100_000;
    a.start(&build("double_buffer()\nfill_circle(100, 100, 50, 1)\nbig_screen(960, 1000, 5)\nplot(1, 1, 1)"), "\n");
    assert_eq!(a.run(100), Some(103));
    assert!(a.output.contains("Not enough"));
    assert_eq!(a.allocated.len(), a.start_hunks);
    assert_eq!(a.bus.wild, None);
}

/// The file window: up from the current directory, the drives, an empty drive, sorted names.
#[test]
fn ide_file_window() {
    let mut a = ide(false, &[("b.l68kn", "bb"), ("A.l68kn", "aa"), ("b.l68kn.info", "x"), ("sub/s.l68kn", "ss")], "");
    a.cwd = "disk:work/".into();
    a.drives.insert(1, ("DF1".into(), "".into()));
    a.drives.push(("DH0".into(), "Hard".into()));
    a.devices();
    a.files.insert("disk:up.l68kn".into(), b"up".to_vec());
    for i in 0..45 {
        a.files.insert(format!("Hard:many/f{i:02}.l68kn"), format!("{i}").into_bytes());
    }
    let shot = |a: &mut Amiga, n: &str| {
        settle(a);
        a.save_png(&format!("target/open-{n}.png"));
    };
    // types x in front of the text that was opened and saves it: which one was it?
    let mark = |a: &mut Amiga, n: &str| {
        settle(a);
        a.text("x");
        a.keys("C-s");
        settle(a);
        assert_eq!(a.files[n][0], b'x', "{n}");
    };
    a.keys("C-o");
    shot(&mut a, "current");
    a.keys("down ret"); // sub/, A, b
    mark(&mut a, "A.l68kn");
    a.keys("C-o s ret down ret");
    settle(&mut a);
    a.keys("C-o");
    settle(&mut a);
    a.keys("esc");
    mark(&mut a, "sub/s.l68kn");
    // sub -> work -> disk:
    a.keys("C-o bs bs");
    shot(&mut a, "up");
    a.keys("down ret");
    mark(&mut a, "disk:up.l68kn");
    // above the disk are the drives: DF0, DF1 (empty), DH0, RAM
    a.keys("C-o bs");
    shot(&mut a, "drives");
    a.keys("down ret");
    shot(&mut a, "empty");
    a.keys("down ret ret");
    shot(&mut a, "many");
    a.keys("right right");
    shot(&mut a, "last");
    a.keys("ret");
    mark(&mut a, "Hard:many/f34.l68kn");
    // the mouse: Drives, then DF0:, then A.l68kn through work/
    a.keys("C-o");
    settle(&mut a);
    let click = |a: &mut Amiga, col: i16, row: i16| {
        a.events.push_back((2, 0, 0, -2000, -2000));
        a.events.push_back((2, 0, 0, col * 4, row * 8));
        a.events.push_back((2, 0x68, 0, 0, 0));
        a.events.push_back((2, 0xe8, 0, 0, 0));
        settle(a);
    };
    click(&mut a, 40, 24);
    shot(&mut a, "mouse");
    let clicked = a.bus.render().2;
    a.keys("esc C-o tab");
    settle(&mut a);
    assert!(clicked[..640 * 240] == a.bus.render().2[..640 * 240], "a click on Drives is the same as Tab");
    // a click on DF0:, the first line, on work/ in it and on Parent
    click(&mut a, 24, 6);
    click(&mut a, 24, 7);
    click(&mut a, 24, 24);
    a.keys("u ret");
    mark(&mut a, "disk:up.l68kn");
    // DF0: is the disk of the current directory: the text that is open already, not a second one
    assert_eq!(a.files["disk:up.l68kn"], b"xxup");
    shot(&mut a, "same");
    a.keys("esc C-q y y");
    assert_eq!(a.run(600), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
}

/// Scroll bars: pulled and clicked in the text, the help, the list of functions; names of texts at the right edge.
#[test]
fn ide_scroll_bars() {
    let text: String = (1..=200).map(|i| format!("function f{i}() end\n")).collect();
    let mut a = ide(false, &[("s.l68kn", &text), ("t.l68kn", "x\n")], "s.l68kn");
    let point = |a: &mut Amiga, x: i16, y: i16| {
        // twice as far in x: the screen has 640 pixels
        a.events.push_back((2, 0, 0, -2000, -2000));
        a.events.push_back((2, 0, 0, x / 2, y));
    };
    let button = |a: &mut Amiga, down: bool| a.events.push_back((2, if down { 0x68 } else { 0xe8 }, 0, 0, 0));
    let shot = |a: &mut Amiga, n: &str| {
        settle(a);
        a.save_png(&format!("target/bar-{n}.png"));
        a.bus.render().2
    };
    // what is on the screen after pulling is what a full redraw shows
    let same = |a: &mut Amiga, n: &str| {
        let before = shot(a, n);
        a.keys("F1 esc");
        settle(a);
        assert!(before[640 * 8..640 * 240] == a.bus.render().2[640 * 8..640 * 240], "{n}");
        before
    };
    let start = shot(&mut a, "text");
    point(&mut a, 636, 12);
    button(&mut a, true);
    settle(&mut a);
    for y in [3, 2, 1] {
        a.events.push_back((2, 0, 0, 0, y));
        settle(&mut a);
    }
    shot(&mut a, "slow");
    a.events.push_back((2, 0, 0, 0, 80));
    settle(&mut a);
    button(&mut a, false);
    let middle = same(&mut a, "middle");
    assert!(start != middle);
    // all the way down: the last line is seen; type there
    button(&mut a, true);
    settle(&mut a);
    a.events.push_back((2, 0, 0, 0, 200));
    settle(&mut a);
    button(&mut a, false);
    same(&mut a, "end");
    a.text("--x");
    a.keys("C-s");
    settle(&mut a);
    let got = String::from_utf8_lossy(&a.files["s.l68kn"]).into_owned();
    let line = got.lines().position(|l| l.starts_with("--x")).unwrap();
    assert!((165..175).contains(&line), "the cursor went to line {line}");
    // clicks above the thumb: pages
    for _ in 0..8 {
        point(&mut a, 636, 10);
        button(&mut a, true);
        button(&mut a, false);
        settle(&mut a);
    }
    same(&mut a, "top");
    a.text("--y");
    a.keys("C-s");
    settle(&mut a);
    let got = String::from_utf8_lossy(&a.files["s.l68kn"]).into_owned();
    assert!(got.lines().position(|l| l.contains("--y")).unwrap() < 30);
    // the help
    a.keys("F10 right right right down ret");
    a.keys("ret");
    // without the bar and the pointer
    let left = |p: Vec<[u8; 3]>| p.chunks(640).flat_map(|r| r[..600].to_vec()).collect::<Vec<_>>();
    let page = left(shot(&mut a, "help"));
    point(&mut a, 636, 200);
    button(&mut a, true);
    button(&mut a, false);
    assert!(page != left(shot(&mut a, "help-page")));
    point(&mut a, 636, 10);
    button(&mut a, true);
    button(&mut a, false);
    assert!(page == left(shot(&mut a, "help-back")));
    point(&mut a, 636, 9);
    button(&mut a, true);
    settle(&mut a);
    a.events.push_back((2, 0, 0, 0, 120));
    let pulled = left(shot(&mut a, "help-pulled"));
    button(&mut a, false);
    assert!(pulled != page && pulled == left(shot(&mut a, "help-pulled")));
    a.keys("esc F2");
    // functions: the bar, then a line
    let list = shot(&mut a, "functions");
    point(&mut a, 524, 205);
    button(&mut a, true);
    button(&mut a, false);
    assert!(left(list) != left(shot(&mut a, "functions-page")));
    a.keys("esc C-o t ret");
    settle(&mut a);
    // the second text, with its name at the right edge; a click on the first one
    point(&mut a, 640 - 32 * 8 + 20, 3);
    let two = shot(&mut a, "tabs");
    button(&mut a, true);
    button(&mut a, false);
    assert!(two[640 * 8..640 * 240] != shot(&mut a, "tab-1")[640 * 8..640 * 240]);
    a.keys("C-q y y");
    assert_eq!(a.run(600), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
}

/// Format code: the blocks, brackets, asm left alone; undone in one step; the examples are as they should be.
#[test]
fn ide_formats() {
    let text = "function f(long x) -> long   \nif x > 2 then\n  return x -- a comment (with a bracket\n      elseif x == 1 then\nreturn 1\n        else\n\
        while x < 9 do x += 1 end\nrepeat x += 1\n x -= 2\nuntil x < 0 or x > 9\nend\n   return 0\n end\n   \nbyte t[] = {\n1, 2,\n3 }\n   asm\n\
        label:  nop\n        rts ; end\n      end\nenum\nRED1, BLUE1\nend\nclass A\nlong end1 = 1\nfunction g()\nend\nend\nprint(\"do (\", 'x')";
    let want = "function f(long x) -> long\n    if x > 2 then\n        return x -- a comment (with a bracket\n    elseif x == 1 then\n        return 1\n    else\n        \
        while x < 9 do x += 1 end\n        repeat x += 1\n            x -= 2\n        until x < 0 or x > 9\n    end\n    return 0\nend\n\nbyte t[] = {\n    1, 2,\n    3 }\nasm\n\
        label:  nop\n        rts ; end\nend\nenum\n    RED1, BLUE1\nend\nclass A\n    long end1 = 1\n    function g()\n    end\nend\nprint(\"do (\", 'x')";
    let mut a = ide(false, &[("t.l68kn", text)], "t.l68kn");
    let got = |a: &Amiga, n: &str| String::from_utf8_lossy(&a.files[n]).into_owned();
    a.keys("down down down down C-l C-s");
    settle(&mut a);
    a.save_png("target/ide-format.png");
    assert_eq!(got(&a, "t.l68kn"), want);
    a.keys("C-l X C-s bs");
    settle(&mut a);
    assert_eq!(got(&a, "t.l68kn"), want.replace("return 1", "Xreturn 1"), "the cursor is where it was, nothing more to do");
    a.keys("C-z C-z C-z C-s");
    settle(&mut a);
    assert_eq!(got(&a, "t.l68kn"), text);
    for n in ["classes", "shooter", "virtual", "asm", "tables", "drives", "screens", "life"] {
        let src = String::from_utf8(file(&format!("examples/{n}.l68kn"))).unwrap().replace('\r', "");
        let mut a = ide(false, &[("e.l68kn", &src)], "e.l68kn");
        a.keys("C-l");
        settle(&mut a);
        a.run(1000);
        a.keys("C-s");
        settle(&mut a);
        let now = got(&a, "e.l68kn");
        for (i, (x, y)) in now.lines().zip(src.lines()).enumerate() {
            assert_eq!(x, y, "{n}, line {}", i + 1);
        }
    }
}

/// No room for another text, a missing file, too little memory: a window says so, nothing is lost.
#[test]
fn ide_says_what_is_wrong() {
    let names: Vec<String> = (1..=8).map(|i| format!("{i}.l68kn")).collect();
    let texts: Vec<String> = (1..=8).map(|i| format!("text {i}\n")).collect();
    let files: Vec<(&str, &str)> = names.iter().zip(&texts).map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let mut a = ide(false, &files, "1.l68kn");
    for i in 2..=6 {
        a.keys(&format!("C-o {i} ret"));
        settle(&mut a);
    }
    let before = a.bus.render().2;
    a.keys("C-o 7 ret");
    settle(&mut a);
    a.save_png("target/ide-full.png");
    assert!(before != a.bus.render().2);
    a.keys("esc");
    settle(&mut a);
    assert!(before[640 * 8..640 * 240] == a.bus.render().2[640 * 8..640 * 240], "the sixth text is still there");
    // after closing one there is room
    a.keys("C-w C-o 7 ret");
    settle(&mut a);
    a.text("x");
    a.keys("C-s");
    settle(&mut a);
    assert_eq!(a.files["7.l68kn"], b"xtext 7\n");
    // little memory
    a.keys("C-w");
    settle(&mut a);
    a.limit = a.allocated.values().sum::<u32>();
    a.keys("C-o 8 ret");
    settle(&mut a);
    a.save_png("target/ide-memory.png");
    a.keys("esc C-q");
    assert_eq!(a.run(600), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
}

/// The window of the compiler and the splash screen of Help -> About.
#[test]
fn ide_windows() {
    let png = file("examples/assets/ball.png");
    let mut a = ide(false, &[("t.l68kn", "asset b = image(\"ball.png\")\nprint(1)\n")], "t.l68kn");
    a.files.insert("ball.png".into(), png);
    a.keys("C-b");
    settle(&mut a);
    a.run(3000);
    a.save_png("target/ide-build.png");
    let window = a.bus.render().2;
    a.keys("esc");
    settle(&mut a);
    a.text("z");
    a.keys("bs");
    settle(&mut a);
    a.save_png("target/ide-build-after.png");
    let text = a.bus.render().2;
    assert!(window != text);
    // About leaves nothing behind
    a.keys("F10 right right right down down ret");
    settle(&mut a);
    a.save_png("target/ide-about.png");
    a.keys("ret F1 esc");
    settle(&mut a);
    assert!(text[640 * 8..640 * 240] == a.bus.render().2[640 * 8..640 * 240]);
    a.keys("C-q y");
    assert_eq!(a.run(600), Some(0));
    assert_eq!(a.allocated.len(), a.start_hunks);
}

/// The editor as l68wb: a screen like the Workbench's, its menus, clicks everywhere.
#[test]
fn ide_on_a_system_screen() {
    for workbench in [None, Some((640, 256, 2)), Some((1280, 720, 8)), Some((2560, 1440, 24)), Some((640, 200, 2))] {
        system_screen(workbench);
    }
}
fn system_screen(workbench: Option<(u16, u16, u32)>) {
    println!("{workbench:?}");
    let exe = compile(Path::new("../selfhost/ide.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(false);
    a.name = "DH0:L68KN/l68wb".into();
    a.workbench = workbench;
    a.files.insert("l68kn.lib".into(), library().file());
    a.files.insert("l68kn.hlp".into(), file("docs/l68kn.hlp"));
    let text: String = (1..=300).map(|i| format!("-- line {i} {}\n", "wide ".repeat(i % 60))).collect();
    a.files.insert("t.l68kn".into(), text.into_bytes());
    a.start(&exe, "t.l68kn\n");
    let w = workbench.map_or(640, |b| b.0);
    let picture = |a: &Amiga, n: &str| a.save_png(&format!("target/wb-{w}-{n}.png"));
    let settle = |a: &mut Amiga| {
        settle(a);
        a.run(if w > 640 { 500 } else { 100 });
    };
    a.run(150);
    picture(&a, "splash");
    a.keys("esc");
    settle(&mut a);
    let line = |a: &Amiga, n: usize| a.bus.system.as_ref().unwrap().line(n);
    let rows = |a: &Amiga| ((a.bus.system.as_ref().unwrap().h - 11) / 8).min(150) - 1;
    assert_eq!(line(&a, 0).trim(), "t.l68kn");
    assert_eq!(line(&a, 1), "-- line 1 wide");
    assert!(line(&a, rows(&a)).contains("Welcome"), "{:?}", line(&a, rows(&a)));
    assert!(!a.bus.owned, "the blitter belongs to the system");
    // what stays of the pictures after some work is what a full redraw shows
    let same = |a: &mut Amiga| {
        let before = a.bus.render().2;
        a.keys("F1 esc");
        settle(a);
        let after = a.bus.render();
        let wrong: Vec<_> = (0..before.len()).filter(|i| before[*i] != after.2[*i]).map(|i| (i % after.0, i / after.0)).collect();
        assert!(wrong.is_empty(), "{:?} to {:?}", wrong.first(), wrong.last());
    };
    let click = |a: &mut Amiga, x: i16, y: i16| {
        a.events.push_back((2, 0, 0, -9000, -9000));
        a.events.push_back((2, 0, 0, x / 2, y));
        a.events.push_back((2, 0x68, 0, 0, 0));
        a.events.push_back((2, 0xe8, 0, 0, 0));
        settle(a);
    };
    // the scroll bar: right at the edge, half of the text is some pages down
    let (sw, sh) = a.bus.system.as_ref().map(|s| (s.text[0].len() as i16 * 8, s.h as i16)).unwrap();
    let bar = sw.min(240 * 8) - 4;
    click(&mut a, bar, sh.min(1200) - 60);
    assert_ne!(line(&a, 1), "-- line 1 wide");
    same(&mut a);
    picture(&a, "text");
    a.keys(&"down ".repeat(90));
    a.keys(&"up ".repeat(120));
    settle(&mut a);
    same(&mut a);
    // type where the mouse clicks
    click(&mut a, 100, 20);
    a.text("X");
    settle(&mut a);
    assert_eq!(&line(&a, 2)[12..13], "X");
    // the menus: every item has its text; the list of functions, a new text, the first one by its name
    assert_eq!(a.choose(1, 8), "Functions    F2");
    settle(&mut a);
    picture(&a, "functions");
    a.keys("esc");
    a.choose(0, 0);
    settle(&mut a);
    a.text("print(1) file_save(\"done\", \"ok\", 3)\nfunction f() end\n");
    settle(&mut a);
    click(&mut a, 20, 3);
    assert_ne!(line(&a, 1), "print(1) file_save(\"done\", \"ok\", 3)");
    a.keys("F4 C-a");
    a.text("p.l68kn\n");
    assert_eq!(a.choose(1, 8), "Functions    F2");
    settle(&mut a);
    picture(&a, "functions");
    a.keys("esc C-o");
    settle(&mut a);
    picture(&a, "open");
    a.keys("esc");
    assert_eq!(a.choose(2, 0), "Build        Ctrl B");
    settle(&mut a);
    a.run(600);
    picture(&a, "build");
    a.keys("esc C-r");
    settle(&mut a);
    a.run(900);
    assert!(a.bus.system.is_none(), "the program has the display");
    assert_eq!(a.files["done"], b"\x02ok");
    a.keys("a");
    settle(&mut a);
    assert!(line(&a, rows(&a)).contains("ended with code 0"));
    assert_eq!(a.choose(3, 0), "Help         F1");
    settle(&mut a);
    picture(&a, "help");
    a.keys("esc");
    a.choose(0, 8);
    a.keys("y y");
    assert_eq!(a.run(900), Some(0));
    assert!(a.bus.system.is_none());
    assert_eq!(a.allocated.len(), a.start_hunks);
}

/// Big arrays in several hunks do not run into each other.
#[test]
fn many_big_arrays() {
    let o = out("byte a[40000]\nlong b[9000]\nbyte c[60000]\nstring d[300]\nlong i = 0
        mem_fill(a, 40000, 1) mem_fill(b, 36000, 2) mem_fill(c, 60000, 3) d[299] = \"end\" d[0] = \"x\"
        print(a[0], a[39999], b[0] & 255, b[8999] & 255, c[i], c[59999], d[299], d[i], addr(b[2]) - addr(b))");
    assert_eq!(o, "1 1 2 2 3 3 end x 8\n");
}

/// Every example compiles, runs on both machines and ends without a leak.
#[test]
fn examples() {
    let mut list: Vec<_> = std::fs::read_dir("../examples").unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "l68kn")).collect();
    list.sort();
    assert!(list.len() > 30);
    // compiled one after the other, run on four threads
    let list: Vec<_> = list.iter().map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), compile(p, None).unwrap_or_else(|e| panic!("{e:?}")).exe)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| while let Some((name, exe)) = list.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                example(name, exe);
            });
        }
    });
}

fn example(name: &str, exe: &[u8]) {
    for aga in [false, true] {
        let mut a = Amiga::new(aga);
        a.start(exe, "\n");
        assert_eq!(a.run(400), None, "{name} ended by itself");
        a.save_png(&format!("target/example-{name}-{aga}.png"));
        // Esc, held for a fifth of a second as a person does
        a.events.push_back((1, 0x45, 0, 0, 0));
        let mut end = a.run(10);
        if end.is_none() {
            a.events.push_back((1, 0xc5, 0, 0, 0));
            end = a.run(290);
        }
        assert_eq!(end, Some(0), "{name} does not end");
        assert_eq!(a.allocated.len(), a.start_hunks, "{name} leaks");
        assert_eq!(a.bus.wild, None, "{name} touches foreign memory");
    }
}

// ---------------------------------------------------------------- asm and assets, on both machines

/// The assembler for `asm` blocks agrees with the one that builds the library.
#[test]
fn asm_blocks_match_the_runtime_assembler() {
    let ea = ["d3", "a2", "(a1)", "(a1)+", "-(a6)", "12(a5)", "-4(a0,d1.w)", "8(a0,a3.l)", "$1234.w", "$dff180", "lab(pc)", "lab(pc,d2.w)", "#5"];
    let mut lines: Vec<String> = vec![];
    let alterable = |e: &&&str| !e.contains("pc") && !e.starts_with('#');
    let memory = |e: &&&str| !matches!(**e, "d3" | "a2" | "#5");
    for sz in ["b", "w", "l"] {
        for a in ea.iter().filter(|e| sz != "b" || **e != "a2") {
            ea.iter().filter(alterable).filter(|e| **e != "a2").for_each(|b| lines.push(format!("move.{sz} {a},{b}")));
            for op in ["add", "sub", "cmp", "and", "or"] {
                if !(matches!(op, "and" | "or") && *a == "a2") {
                    lines.push(format!("{op}.{sz} {a},d6"));
                }
            }
        }
        for b in ea.iter().filter(alterable).filter(|e| **e != "a2") {
            for op in ["addq", "subq", "addi", "subi", "cmpi", "andi", "ori", "eori"] {
                lines.push(format!("{op}.{sz} #7,{b}"));
            }
            for op in ["clr", "neg", "negx", "not", "tst"] {
                lines.push(format!("{op}.{sz} {b}"));
            }
            lines.push(format!("eor.{sz} d5,{b}"));
            if *b != "d3" {
                ["add", "sub", "and", "or"].iter().for_each(|op| lines.push(format!("{op}.{sz} d5,{b}")));
            }
        }
        for op in ["asl", "asr", "lsl", "lsr", "rol", "ror", "roxl", "roxr"] {
            lines.push(format!("{op}.{sz} #8,d1"));
            lines.push(format!("{op}.{sz} d2,d1"));
        }
        lines.extend(["addx", "subx"].iter().flat_map(|o| [format!("{o}.{sz} d1,d2"), format!("{o}.{sz} -(a1),-(a2)")]));
        lines.push(format!("cmp.{sz} (a1)+,(a2)+"));
    }
    for e in ea.iter().filter(memory) {
        ["lsl.w", "asr", "roxr"].iter().filter(|_| !e.contains("pc")).for_each(|o| lines.push(format!("{o} {e}")));
        if !e.contains('+') && !e.contains("-(") {
            ["lea", "pea", "jmp", "jsr"].iter().for_each(|o| lines.push(format!("{o} {e}{}", if *o == "lea" { ",a4" } else { "" })));
        }
        if !e.contains('+') {
            lines.push(format!("movem.l {},{e}", "d0-d3/a2/a5"));
        }
        if !e.contains("-(") {
            lines.push(format!("movem.w {e},d7/a0-a2"));
        }
    }
    for a in ea.iter().filter(|e| **e != "a2") {
        ["mulu", "muls", "divu", "divs"].iter().for_each(|o| lines.push(format!("{o} {a},d4")));
        lines.push(format!("move {a},sr"));
        lines.push(format!("move {a},ccr"));
    }
    for b in ea.iter().filter(alterable).filter(|e| **e != "a2") {
        for op in ["btst", "bchg", "bclr", "bset"] {
            lines.push(format!("{op} #3,{b}"));
            lines.push(format!("{op} d1,{b}"));
        }
        ["st", "sf", "shi", "sne", "sle", "tas"].iter().for_each(|o| lines.push(format!("{o} {b}")));
        lines.push(format!("move sr,{b}"));
    }
    for c in ["ra", "sr", "hi", "ls", "cc", "cs", "ne", "eq", "vc", "vs", "pl", "mi", "ge", "lt", "gt", "le", "hs", "lo"] {
        lines.push(format!("b{c}.s lab"));
        lines.push(format!("b{c} far"));
        lines.push(format!("b{c}.w lab"));
    }
    for l in "nop|rts|rte|rtr|illegal|reset|swap d3|ext.w d1|ext.l d1|unlk a5|trap #15|link a5,#-20|exg d1,d2|exg a1,a2|exg d1,a2|exg a2,d1|moveq #-128,d0|moveq #%101,d1
dbra d0,lab|dbf d1,lab|dbne d2,lab|move.l #'ABCD',d0|move.w #$ff&~3,d0|move.w #(1<<4)+2*3-4/2,d1|move.l #lab+4,a0|dc.b \"a;b\",0,1,-1|even|dc.w 1,$ffff|dc.l lab,far-lab|ds.b 3|even|ds.w 2
move.l usp1,d0|adda.l d1,a1|suba.w (a1),a1|cmpa.l #lab,a1|movea.l 4.w,a6|move.l a0,-(sp)|MOVE.L D0,(A0)+ ; note"
        .split(['|', '\n'])
    {
        lines.push(l.to_string());
    }
    for l in &lines {
        let t = format!("usp1 equ 4\n nop\nlab: {l}\n even\n.x: nop\nfar: nop\n bra.s far");
        let want = crate::asm::assemble(&t, 0, &Default::default()).map(|o| o.code).map_err(|e| e.1);
        let got = crate::compiler::assemble_block(&t);
        assert!(want.is_ok(), "{l}: {want:?}");
        assert_eq!(got, want.map_err(|_| String::new()), "{l}");
    }
    assert!(lines.len() > 600);
    for l in ["move.q d0,d1", "foo d0", "bra nowhere", "moveq #200,d0", "move.l d0", "add.l (a0),(a1)", "mulu.l d0,d1", "move.b 200(a0,d0.w),d1", "rts d0", "move.l d0,d1,d2", "{zz}"] {
        assert!(crate::compiler::assemble_block(&format!(" {l}")).is_err(), "{l}");
    }
}

#[test]
fn asm_uses_functions_and_constants() {
    let src = "
const N = 5
long v[3]
long r = 0
function early(long a) -> long
    return a * 2
end
long p = addr(v)
asm
        move.l {p},a0
        move.l #N*2,4(a0)
        move.l #21,-(sp)
        jsr early
        move.l d0,{r}
        jsr later
        addq.l #4,sp
end
print(v[1], r)
function later(long a)
    print(\"later\", a)
end
";
    assert_eq!(out(src), "later 21\n10 42\n");
}

/// An IFF file gives the same as a PNG or WAV with the same contents.
#[test]
fn iff_files() {
    let get = |k, n: &str| crate::compiler::convert(k, &Path::new("testdata").join(n)).unwrap_or_else(|e| panic!("{n}: {e}"))[16..].to_vec();
    for i in 1..4 {
        assert!(get(1, &format!("same{i}.iff")) == get(1, &format!("same{i}.png")), "picture {i}");
    }
    assert!(get(1, "mask.iff") != get(1, "same1.iff"));
    for k in [10, 18 - 8 + 24] {
        assert!(get(k, "sprite_iff.iff") == get(k, "sprite_same.png"), "sprite {k}");
    }
    assert!(get(3, "snd1.8svx") == get(3, "snd.wav"));
    assert!(get(3, "snd2.8svx") == get(3, "snd.wav"));
}

/// Pictures of every kind, converted by the PC and by the compiler on the Amiga.
#[test]
fn assets_on_both_machines() {
    let mut files = vec![];
    let mut src = String::from("console()\n");
    for e in std::fs::read_dir("testdata").unwrap() {
        let p = e.unwrap().path();
        let n = p.file_name().unwrap().to_string_lossy().into_owned();
        let kind = if n.ends_with("wav") || n.ends_with("svx") { "sample" } else if n.starts_with("sprite") { "sprite" } else { "image" };
        let more = if n.starts_with("sprite_") { ", 32, 15" } else { "" };
        src += &format!("asset a{} = {kind}(\"{n}\"{more})\nprint(peekl(a{}))\n", files.len(), files.len());
        files.push((n, std::fs::read(&p).unwrap()));
    }
    std::fs::create_dir_all("target/assets").unwrap();
    files.iter().for_each(|(n, d)| std::fs::write(format!("target/assets/{n}"), d).unwrap());
    let want = compile(Path::new("target/assets/p.l68kn"), Some(&src)).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut on_disk: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    on_disk.push(("p.l68kn", src.clone().into_bytes()));
    let a = native(&on_disk, "p.l68kn out");
    println!("{} instructions\n{}", a.instructions, a.output);
    for (n, _) in &files {
        let (k, x) = if n.ends_with("wav") || n.ends_with("svx") { (3, "l68w") } else if n.starts_with("sprite_") { (34, "l68s4") } else if n.starts_with("sprite") { (2, "l68s") } else { (1, "l68i") };
        let pc = crate::compiler::convert(k, &Path::new("testdata").join(n)).unwrap();
        let stem = n.trim_end_matches(".png").trim_end_matches(".wav");
        let am = &a.files[&format!("{stem}.{x}")];
        let at = pc.iter().zip(am).position(|(a, b)| a != b);
        assert!(&pc == am, "{n}: {} and {} bytes, first difference at {at:?}", pc.len(), am.len());
    }
    assert!(a.files.get("out") == Some(&want), "different programs: {}", a.output);
    // again, from the converted files
    let kept: Vec<(&str, Vec<u8>)> = a.files.iter().filter(|f| f.0 != "out").map(|(n, d)| (n.as_str(), d.clone())).collect();
    let b = native(&kept, "p.l68kn out");
    println!("{} instructions with the converted files", b.instructions);
    assert!(b.files.get("out") == Some(&want));
    assert!(b.instructions < a.instructions / 3);
    // a changed source is converted again
    let mut changed = kept.clone();
    let i = changed.iter().position(|f| f.0 == "gray.png").unwrap();
    changed[i].1 = files.iter().find(|f| f.0 == "rgb.png").unwrap().1.clone();
    let c = native(&changed, "p.l68kn out");
    assert!(c.files["gray.l68i"] != a.files["gray.l68i"]);
    // the PC writes the same file in advance
    let pc = crate::compiler::convert(1, Path::new("testdata/rgb.png")).unwrap();
    assert!(pc == a.files["rgb.l68i"]);
}

/// How long a full screen picture takes: `cargo test speed -- --ignored --nocapture`.
#[test]
#[ignore]
fn speed_of_conversion() {
    let names = ["examples/assets/hills.png", "examples/assets/ball.png"];
    for n in names {
        let s = "chipset ocs\nasset a = image(\"p.png\")\n".to_string();
        let a = native(&[("p.png", file(n)), ("p.l68kn", s.into_bytes())], "p.l68kn out");
        let b = native(&[("p.l68kn", b"chipset ocs\n".to_vec())], "p.l68kn out");
        println!("{n}: {} instructions", a.instructions - b.instructions);
    }
}

/// One example after some frames: NAME=shooter KEYS="40" FRAMES=600 cargo test pictures -- --ignored
/// KEYS are raw codes, one event per frame. The picture is target/picture-NAME-FRAMES.png.
#[test]
#[ignore]
fn pictures() {
    let v = |n: &str, d: &str| std::env::var(n).unwrap_or(d.into());
    let name = v("NAME", "shooter");
    let exe = compile(Path::new(&format!("../examples/{name}.l68kn")), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(false);
    a.start(&exe, "\n");
    a.run(20);
    for k in v("KEYS", "").split_whitespace() {
        a.events.push_back((1, u16::from_str_radix(k, 16).unwrap(), 0, 0, 0));
    }
    let n = a.instructions;
    let f: u32 = v("FRAMES", "600").parse().unwrap();
    println!("{:?}, {} instructions a frame", a.run(f), (a.instructions - n) / f as u64);
    a.save_png(&format!("target/picture-{name}-{f}.png"));
}

/// Pictures of the editor for the web page: cargo test site_pictures -- --ignored; target/site-*.png
#[test]
#[ignore]
fn site_pictures() {
    let mut files = Vec::new();
    for n in ["classes", "cube", "files", "hello", "layers", "life", "music", "planets", "recursion", "shooter", "tiles"] {
        files.push((format!("{n}.l68kn"), String::from_utf8(file(&format!("examples/{n}.l68kn"))).unwrap()));
    }
    let wrong = files[8].1.replace("print(\"Recursion\")", "prnt(\"Recursion\")");
    files.push(("tree.l68kn".into(), wrong));
    let refs: Vec<(&str, &str)> = files.iter().map(|(n, d)| (n.as_str(), d.as_str())).collect();
    let shot = |a: &mut Amiga, n: &str| {
        settle(a);
        a.save_png(&format!("target/site-{n}.png"));
    };
    let mut a = ide(true, &refs, "shooter.l68kn");
    a.keys("down down");
    shot(&mut a, "editor");
    a.keys("C-o");
    shot(&mut a, "open");
    a.keys("esc F10 right right down");
    shot(&mut a, "menu");
    a.keys("esc C-f");
    a.text("draw_image_part");
    a.keys("ret F1");
    shot(&mut a, "manual");
    a.text("c");
    shot(&mut a, "contents");
    let mut a = ide(true, &refs, "shooter.l68kn");
    a.keys("C-down C-down C-down C-right ret");
    a.text("fill");
    a.keys("tab down");
    shot(&mut a, "complete");
    let mut a = ide(true, &refs, "cube.l68kn");
    a.keys("C-o down down down down ret");
    settle(&mut a);
    a.keys("C-o down down down down down down down down down ret");
    settle(&mut a);
    a.keys("F2 down");
    shot(&mut a, "functions");
    let mut a = ide(true, &refs, "tree.l68kn");
    a.keys("C-b");
    settle(&mut a);
    a.run(500);
    shot(&mut a, "error");
}

// ---------------------------------------------------------------- programs for the Workbench

const WORKBENCH: Option<(u16, u16, u32)> = Some((640, 256, 2));

fn app(source: &str, setup: impl Fn(&mut Amiga)) -> Amiga {
    let exe = compile_text(source);
    let mut a = Amiga::new(false);
    a.workbench = WORKBENCH;
    setup(&mut a);
    a.start(&exe, "\n");
    a
}
fn compile_text(source: &str) -> Vec<u8> {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let p = std::env::temp_dir().join(format!("l68kn-{}-{}.l68kn", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::write(&p, source).unwrap();
    let exe = compile(&p, None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    std::fs::remove_file(p).unwrap();
    exe
}
fn row(a: &Amiga, n: usize) -> String {
    a.bus.system.as_ref().expect("no window").line(n)
}
fn ended(a: &mut Amiga, code: u32) {
    assert_eq!(a.run(300), Some(code));
    assert_eq!(a.allocated.len(), a.start_hunks, "it leaks");
    assert_eq!((a.bus.wild, a.libraries_open()), (None, 0));
}

#[test]
fn window_with_gadgets() {
    let mut a = app(
        r#"
menu_add("Project")
menu_item("Quit", 600)
window_sizes(200, 100, 400, 200)
print(open_window("A window", 320, 150))
add_button(700, 8, 100, 80, "OK")
add_checkbox(701, 100, 100, "Loud", true)
add_field(702, 8, 80, 120, "Zsolt", 20)
add_slider(703, 8, 120, 120, 0, 64, 20)
add_choice(704, 136, 80, 100, "Red|Green|Blue", 1)
add_list(705, 210, 4, 104, 60)
for i = 1, 12 do gadget_add_line(705, "Line " .. i) end
long e = 0
repeat
    e = wait_key()
    if e == 706 then
        gadget_clear_lines(705)
        gadget_add_line(705, "one")
        gadget_set(705, 0)
        gadget_set(701, 1)
        gadget_set(703, 7)
        gadget_set(704, 0)
        gadget_set_text(702, "new")
        gadget_enable(700, false)
        gadget_select(702)
    end
    if e == 700 then add_button(706, 100, 116, 40, "More") end
    if e == 707 then gadgets_clear() end
    if e == WINDOW_SIZE then add_button(707, 0, 0, 40, "None") end
    at(2, 0)
    write(e, " ", gadget_value(e), " ", gadget_text(702), " ", gadget_text(704), " ", gadget_text(705), " ", gadget_value(705), " ", gadget_value(703), " ", gadget_value(701), "                    ")
    at(3, 0)
    write(screen_width(), " ", screen_height(), " ", text_columns(), "  ")
until e == 600
exit(3)
"#,
        |_| {},
    );
    a.run(60);
    assert_eq!(row(&a, 0), "true");
    a.save_png("target/window-gadgets.png");
    let mut step = |what: &dyn Fn(&mut Amiga), want: &str| {
        what(&mut a);
        a.run(60);
        assert_eq!(row(&a, 2), want);
    };
    step(&|a| a.keys("a"), "97 0 Zsolt Green  -1 20 1");
    step(&|a| a.use_gadget("Loud", 0), "701 0 Zsolt Green  -1 20 0");
    step(&|a| a.use_gadget("5", 2), "704 2 Zsolt Blue  -1 20 0");
    step(&|a| a.use_gadget("6", 11), "705 11 Zsolt Blue Line 12 11 20 0");
    step(&|a| a.use_gadget("4", 33), "703 33 Zsolt Blue Line 12 11 33 0");
    step(&|a| a.fill_field(3, "somebody else"), "702 0 somebody else Blue Line 12 11 33 0");
    step(&|a| a.use_gadget("OK", 0), "700 0 somebody else Blue Line 12 11 33 0");
    step(&|a| a.use_gadget("More", 0), "706 0 new Red one 0 7 1");
    step(&|a| a.close_window(), "400 0 new Red one 0 7 1");
    step(&|a| a.size_window(400, 180), "401 0 new Red one 0 7 1");
    assert_eq!(row(&a, 3), "400 180 50");
    a.save_png("target/window-size.png");
    a.use_gadget("None", 0);
    a.run(60);
    assert_eq!((row(&a, 2).as_str(), a.gadgets.len()), ("707 0    0 0 0", 0));
    assert_eq!(a.choose(0, 0), "Quit");
    ended(&mut a, 3);
}

/// All that draws stays inside the window (the test Amiga looks at the border) and has the colours it should.
#[test]
fn window_drawing() {
    let mut a = app(
        r#"
open_window("Drawing", 160, 96)
color(5, $ff0000)
color(6, $00ff00)
cls(5)
for i = 0, 40 do
    line(-30 + i * 7, -20, 200 - i * 5, 130, 1 + i % 3)
    circle(i * 5, i * 3, 20, 6)
    fill_circle(160 - i * 5, i * 3, 9, 2)
    plot(i * 5 - 9, i * 4 - 8, 1)
end
fill_ellipse(80, 48, 200, 20, 3)
fill_triangle(-20, 50, 90, -30, 200, 150, 6)
rect(-5, -5, 170, 106, 1)
word xs[3]
word ys[3]
for i = 0, 2 do xs[i] = i * 100 ys[i] = i * 60 end
plot_list(addr(xs), addr(ys), 3, 2)
color(6, $0000ff)
fill_rect(150, 90, 50, 50, 6)
at(11, 15) print("abcdefghijkl")
scroll_lines(0, 96, 8)
fill_rect(0, 0, 40, 20, 5)
plot(3, 4, 6)
at(20, 0)
console()
print(point(3, 4), point(9, 9), point(-1, 0), point(500, 0), screen_width(), screen_height())
wait_key()
"#,
        |_| {},
    );
    a.run(200);
    a.save_png("target/window-drawing.png");
    assert_eq!(a.output, "6 5 0 0 160 96\n");
    let (w, _, px) = a.bus.render();
    let at = |x: usize, y: usize| px[(y + 11) * w + x + 4];
    assert_eq!((at(3, 4), at(9, 9)), ([0, 0, 255], [255, 0, 0]));
    a.keys("esc");
    ended(&mut a, 0);
}

/// Pictures in a window look like those on a screen of our own, clipped and mirrored too.
#[test]
fn window_pictures() {
    let dir = std::path::Path::new("../examples").canonicalize().unwrap();
    let picture = dir.join("assets/ball.png");
    let body = r#"
draw_image(p, 20, 10)
draw_image(p, -5, -3)
draw_image(p, 150, 90)
draw_image_flip(p, 60, 10, FLIP_X)
draw_image_flip(p, 100, 10, FLIP_X | FLIP_Y)
draw_image_part(p, 20, 50, 3, 2, 9, 7)
draw_image_part(p, 40, 50, -3, 2, 90, 7)
draw_image_part_flip(p, 60, 60, 3, 2, 9, 7, FLIP_Y)
ink(3)
text_at_pixel(3, 41, "Letters")
text_at_pixel(97, 77, "97,77")
wait_key()
exit(0)
"#;
    let text = |open: &str| format!("asset p = image(\"{}\")\n{open}\nimage_palette(p)\ncls(1)\n{body}", picture.display());
    let render = |open: &str| {
        let mut a = app(&text(open), |_| {});
        a.run(300);
        a.save_png(&format!("target/window-pictures-{}.png", open.contains("window")));
        let (w, _, px) = a.bus.render();
        let (x0, y0) = if open.contains("window") { (4, 11) } else { (0, 0) };
        let v: Vec<[u8; 3]> = (0..96).flat_map(|y| (0..160).map(move |x| (x, y))).map(|(x, y)| px[(y + y0) * w + x + x0].map(|c| c >> 4)).collect();
        a.keys("esc");
        ended(&mut a, 0);
        v
    };
    let (own, window) = (render("screen(320, 256, 5)"), render("open_window(\"P\", 160, 96)"));
    let wrong = (0..own.len()).filter(|i| own[*i] != window[*i]).map(|i| (i % 160, i / 160)).collect::<Vec<_>>();
    assert!(wrong.is_empty(), "{} points, the first is {:?}", wrong.len(), wrong[0]);
}

#[test]
fn window_requesters_and_icons() {
    let mut a = app(
        r#"
console()
print(ask_user("50% of it?", "Yes|Maybe|No"))        -- without a window
open_window("Ask", 200, 80)
print(ask_user("a\nb", "Yes|Maybe|No"), ask_user("c", "OK"))
print(ask_file("Which?", "Work:games/one", false) .. "!")
print(ask_file("Where?", "name", true) .. "!")
print(icon_files(), icon_file(1), icon_file(2), icon_file(3) .. "!")
print(icon_setting("SPEED"), icon_setting("quiet"), icon_setting("nothing") .. "!")
print(program_name())
"#,
        |a| {
            a.answers.extend([1, 0, 0]);
            a.chosen = Some(("Work:tunes".into(), "a.mod".into()));
            a.files.insert("disk:docs/letter".into(), vec![1]);
            a.files.insert("disk:tools/app".into(), vec![1]);
            a.icons.insert("app".into(), vec!["Speed=12".into(), "QUIET".into()]);
            a.icon_args = vec![("disk:tools/".into(), "app".into()), ("disk:docs/".into(), "letter".into()), ("disk:".into(), "x".into())];
        },
    );
    a.run(200);
    assert_eq!(a.output, "1\n3 1\nWork:tunes/a.mod!\n!\n2 disk:docs/letter disk:x !\n12 yes !\nx\n");
}

#[test]
fn example_window() {
    let mut a = app(&std::fs::read_to_string("../examples/window.l68kn").unwrap(), |a| {
        a.files.insert("disk:old".into(), b"first\nsecond\n".to_vec());
        a.icon_args = vec![("disk:".into(), "window".into()), ("disk:".into(), "old".into())];
    });
    a.run(100);
    a.save_png("target/example-window-app.png");
    assert_eq!(row(&a, 1), " 2 notes");
    a.fill_field(2, "third");
    a.run(60);
    a.use_gadget("4", 1);
    a.run(20);
    a.fill_field(2, "top");
    a.run(60);
    assert_eq!(row(&a, 1), " 4 notes");
    a.use_gadget("1", 1);
    a.run(20);
    a.use_gadget("Remove", 0);
    a.run(60);
    assert_eq!(a.gadgets.iter().find(|g| g.id == 1).unwrap().labels, ["top", "second", "third"]);
    a.answers.push_back(0);
    a.close_window();
    a.run(60);
    a.answers.push_back(1);
    a.chosen = Some(("disk:".into(), "new".into()));
    a.keys("esc");
    ended(&mut a, 0);
    assert_eq!(a.files["disk:new"], b"top\nsecond\nthird\n");
    assert_eq!(a.asked, ["The notes are not saved. [Save|Forget them|Cancel]", "The notes are not saved. [Save|Forget them|Cancel]", "Save the notes as|old|disk:|32|"]);
}

/// A place in the window (even x) and what the left button does there.
fn point_at(a: &mut Amiga, x: i16, y: i16) {
    a.events.push_back((2, 0, 0, -9000, -9000));
    a.events.push_back((2, 0, 0, (x + 4) / 2, y + 11));
}
fn press(a: &mut Amiga, x: i16, y: i16) {
    point_at(a, x, y);
    a.events.push_back((2, 0x68, 0, 0, 0));
    a.events.push_back((2, 0xe8, 0, 0, 0));
    settle(a);
}

/// l68win: rulers, lines, things that go to them, sizes in all directions, Shift for single pixels.
#[test]
fn window_editor_lines() {
    let win = compile(Path::new("../selfhost/window.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(false);
    a.workbench = WORKBENCH;
    a.start(&win, "disk:w.win\n");
    a.run(200);
    // from one place of the design to another; shift: from the beginning
    fn drag(a: &mut Amiga, from: (i16, i16), to: (i16, i16), shift: bool) {
        point_at(a, from.0 + 32, from.1 + 14);
        a.events.push_back((2, 0x68, 0, 0, 0));
        if shift {
            a.events.push_back((1, 0x60, 1, 0, 0));
        }
        a.events.push_back((2, 0, 0, (to.0 - from.0) / 2, to.1 - from.1));
        a.events.push_back((2, 0, 0, 0, 0));
        settle(a);
        a.save_png("target/window-editor-drag.png");
        a.events.push_back((2, 0xe8, 0, 0, 0));
        if shift {
            a.events.push_back((1, 0xe0, 0, 0, 0));
        }
        settle(a);
    }
    fn line(a: &mut Amiga, start: &str) -> String {
        a.keys("s");
        settle(a);
        let t = String::from_utf8(a.files["disk:w.win"].clone()).unwrap();
        t.lines().filter(|l| l.contains(start)).map(|l| l.trim()).collect::<Vec<_>>().join(";")
    }
    a.choose(1, 0);
    settle(&mut a);
    press(&mut a, 40 + 32, 40 + 14);
    assert_eq!(line(&mut a, "add_button"), "add_button(BUTTON1, 40, 40, 80, \"Button\")");
    // down, at the lower side; then the lower right corner
    drag(&mut a, (80, 53), (80, 63), false);
    assert_eq!(line(&mut a, "BUTTON1,"), "add_button(BUTTON1, 40, 40, 80, \"Button\")");
    assert_eq!(line(&mut a, "gadget_height"), "gadget_height(24)");
    drag(&mut a, (119, 63), (139, 73), false);
    assert_eq!((line(&mut a, "BUTTON1,"), line(&mut a, "gadget_height")), ("add_button(BUTTON1, 40, 40, 100, \"Button\")".into(), "gadget_height(34)".into()));
    // the left upper corner: the other one stays
    drag(&mut a, (40, 40), (60, 50), false);
    assert_eq!((line(&mut a, "BUTTON1,"), line(&mut a, "gadget_height")), ("add_button(BUTTON1, 60, 50, 80, \"Button\")".into(), "gadget_height(24)".into()));
    // Shift: single pixels (the mouse of the test makes two)
    drag(&mut a, (100, 60), (106, 63), true);
    assert_eq!(line(&mut a, "BUTTON1,"), "add_button(BUTTON1, 66, 53, 80, \"Button\")");
    // lines: by a click in a ruler, or pulled out of the upper one
    press(&mut a, 32 + 30, 4);
    drag(&mut a, (200, -8), (200, 99), false);
    assert_eq!(line(&mut a, "-- line"), "-- line at x 30;-- line at y 99");
    // the button goes to them when it comes near
    drag(&mut a, (100, 60), (66, 104), false);
    assert_eq!(line(&mut a, "BUTTON1,"), "add_button(BUTTON1, 30, 99, 80, \"Button\")");
    a.save_png("target/window-editor-lines.png");
    // a label beside it: the letters on one line
    a.choose(1, 9);
    settle(&mut a);
    press(&mut a, 160 + 32, 40 + 14);
    drag(&mut a, (170, 44), (170, 110), false);
    assert_eq!(line(&mut a, "Label"), "text_at_pixel(160, 107, \"Label\")");
    a.save_png("target/window-editor-lines.png");
    // read again it is the same; the upright line goes away by a click, the other one into the ruler
    let text = a.files["disk:w.win"].clone();
    let mut b = Amiga::new(false);
    b.workbench = WORKBENCH;
    b.files.insert("disk:w.win".into(), text.clone());
    b.start(&win, "disk:w.win\n");
    b.run(200);
    b.keys("s");
    settle(&mut b);
    assert_eq!(String::from_utf8_lossy(&b.files["disk:w.win"]), String::from_utf8_lossy(&text));
    press(&mut b, 32 + 30, 4);
    assert_eq!(line(&mut b, "-- line"), "-- line at y 99");
    drag(&mut b, (280, 99), (280, -6), false);
    assert_eq!(line(&mut b, "-- line"), "");
    // the button as the program shows it
    b.keys("t");
    settle(&mut b);
    b.save_png("target/window-editor-lines-try.png");
    assert_eq!(b.gadgets.iter().find(|g| g.kind == 1).unwrap().place[2..], [80, 24]);
    b.close_window();
    b.run(100);
    press(&mut b, 32 + 60, 14 + 110);
    b.keys("C-down C-right S-left");
    settle(&mut b);
    assert_eq!((line(&mut b, "BUTTON1,"), line(&mut b, "gadget_height")), ("add_button(BUTTON1, 29, 99, 84, \"Button\")".into(), "gadget_height(26)".into()));
    b.keys("r");
    settle(&mut b);
    assert_eq!(b.bus.system.as_ref().unwrap().w, 328);
    b.keys("q");
    ended(&mut b, 1);
}

/// l68win, started by the editor: everything put into a window, saved, compiled, opened again.
#[test]
fn window_editor() {
    let main = "include \"game.win\"\nif not game_open() then exit(5) end\nlong e = wait_key()\nfile_save(\"n\", str(e), 5)\nexit(0)\n";
    let win = compile(Path::new("../selfhost/window.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = ide_on(false, WORKBENCH, &[("main.l68kn", main)], "main.l68kn");
    a.files.insert("l68win".into(), win.clone());
    a.keys("F6");
    settle(&mut a);
    a.run(200);
    assert_eq!((a.window_title().as_str(), a.bus.system.as_ref().unwrap().w), ("My window", 328 + 32));
    // one of each kind, and a second button
    for (k, x, y) in [(0, 8, 100), (0, 100, 100), (1, 8, 8), (2, 8, 24), (3, 8, 44), (4, 8, 62), (5, 150, 8), (9, 150, 72), (10, 140, 70), (6, 8, 80), (7, 230, 76), (8, 150, 116)] {
        a.choose(1, k);
        settle(&mut a);
        press(&mut a, x + 32, y + 14);
    }
    a.save_png("target/window-editor.png");
    // the second button is moved by the mouse, then made wider at its corner, moved by keys, copied, undone
    point_at(&mut a, 110 + 32, 106 + 14);
    a.events.push_back((2, 0x68, 0, 0, 0));
    a.events.push_back((2, 0, 0, 10, 4));
    a.events.push_back((2, 0, 0, 10, 0));
    a.events.push_back((2, 0xe8, 0, 0, 0));
    settle(&mut a);
    a.save_png("target/window-editor-moved.png");
    point_at(&mut a, 140 + 80 + 32, 104 + 14 + 14);
    a.events.push_back((2, 0x68, 0, 0, 0));
    a.events.push_back((2, 0, 0, 20, 0));
    a.events.push_back((2, 0xe8, 0, 0, 0));
    settle(&mut a);
    a.keys("left up c u");
    settle(&mut a);
    // two clicks on the field: its window
    press(&mut a, 20 + 32, 30 + 14);
    a.run(60);
    point_at(&mut a, 20 + 32, 30 + 14);
    for _ in 0..2 {
        a.events.push_back((2, 0x68, 0, 0, 0));
        a.events.push_back((2, 0xe8, 0, 0, 0));
    }
    settle(&mut a);
    a.save_png("target/window-editor-form.png");
    assert_eq!(a.window_title(), "Field");
    let id = |a: &Amiga, name: &str| a.gadgets.iter().find(|g| g.kind == 12 && a.field(g) == name).unwrap_or_else(|| panic!("no field with {name}")).id;
    let (name, letters) = (id(&a, "FIELD1"), id(&a, "60"));
    a.fill_field(name, "Your name");
    a.fill_field(letters, "20");
    a.fill_field(id(&a, ""), "say \"hi\"");
    a.run(30);
    a.use_gadget("OK", 0);
    a.run(100);
    // the title and the size
    a.keys("w");
    settle(&mut a);
    a.fill_field(id(&a, "My window"), "The game");
    a.save_png("target/window-editor-window.png");
    let how = a.gadgets.iter().find(|g| g.kind == 5).unwrap().id.to_string();
    a.use_gadget(&how, 1);
    a.run(30);
    a.use_gadget("OK", 0);
    a.run(100);
    assert_eq!(a.window_title(), "The game");
    a.keys("t");
    settle(&mut a);
    assert_eq!(a.gadgets.iter().filter(|g| g.kind != 0).count(), 10);
    a.save_png("target/window-editor-try.png");
    a.close_window();
    a.run(100);
    a.keys("s q");
    settle(&mut a);
    a.run(300);
    let text = String::from_utf8(a.files["game.win"].clone()).unwrap();
    println!("{text}");
    for line in [
        "const BUTTON2 = 601",
        "function game_open() -> bool",
        "    window_sizes(320, 128, 9999, 9999)",
        "    if not open_window(\"The game\", 320, 128) then return false end",
        "    add_button(BUTTON2, 136, 102, 120, \"Button\")",
        "    add_checkbox(CHECKBOX1, 8, 8, \"Checkbox\", false)",
        "    add_field(Yourname, 8, 24, 120, \"say 'hi'\", 20)",
        "    add_slider(SLIDER1, 8, 44, 120, 0, 100, 50)",
        "    add_choice(CHOICE1, 8, 62, 120, \"One|Two|Three\", 0)",
        "    add_list(LIST1, 148, 8, 160, 56)",
        "    add_number(NUMBER1, 8, 80, 80, 0, 6)",
        "    add_radio(RADIO1, 228, 76, \"One|Two|Three\", 0)",
        "    add_scrollbar(SCROLLBAR1, 148, 116, 160, 11, 100, 20, 0)",
        "    at(9, 18) write(\"Label\")",
        "    rect(140, 70, 120, 48, 1)",
    ] {
        assert!(text.lines().any(|l| l == line), "{line}");
    }
    // the editor compiles and runs the program
    a.keys("C-r");
    settle(&mut a);
    a.run(1500);
    assert_eq!(a.window_title(), "The game");
    let list = a.gadgets.iter().find(|g| g.kind == 4).unwrap().id.to_string();
    a.use_gadget(&list, 0);
    a.run(300);
    assert_eq!(a.files["n"][0..4], *b"\x03606");
    // l68win alone, from an icon: what it reads it writes again, with the user's own lines
    let mut b = Amiga::new(false);
    b.workbench = WORKBENCH;
    let own = format!("{text}function mine()\n    print(\"{}\")\nend\n", "x".repeat(300));
    b.files.insert("disk:game.win".into(), own.clone().into_bytes());
    b.icon_args = vec![("disk:".into(), "l68win".into()), ("disk:".into(), "game.win".into())];
    b.start(&win, "\n");
    b.run(200);
    b.save_png("target/window-editor-again.png");
    b.keys("s");
    b.run(100);
    b.close_window();
    ended(&mut b, 1);
    assert_eq!(String::from_utf8_lossy(&b.files["disk:game.win"]), own);
}


#[test]
fn example_degrees() {
    let exe = compile(Path::new("../examples/degrees.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(exe.window && !compile(Path::new("../examples/hello.l68kn"), None).unwrap().window);
    let mut a = Amiga::new(false);
    a.workbench = WORKBENCH;
    a.start(&exe.exe, "\n");
    a.run(100);
    let field = |a: &Amiga, id: u16| a.field(a.gadgets.iter().find(|g| g.id == id).unwrap());
    a.use_gadget("1", 33);
    a.run(60);
    assert_eq!((field(&a, 2).as_str(), field(&a, 3).as_str()), ("33", "91"));
    a.use_gadget("Steps of 5", 1);
    a.use_gadget("1", -12);
    a.run(60);
    assert_eq!((field(&a, 2).as_str(), field(&a, 3).as_str()), ("-10", "14"));
    a.fill_field(3, "212");
    a.run(60);
    assert_eq!((field(&a, 2).as_str(), field(&a, 3).as_str()), ("50", "122"));
    a.use_gadget("5", 2);
    a.use_gadget("Note it", 0);
    a.run(60);
    assert_eq!(a.gadgets.iter().find(|g| g.kind == 4).unwrap().labels, ["Evening: 50 degrees"]);
    a.save_png("target/example-degrees-app.png");
    a.close_window();
    ended(&mut a, 0);
    // l68win reads such files and writes the same again
    for file in ["degrees", "star"] {
        let text = std::fs::read(format!("../examples/lib/{file}.win")).unwrap();
        let name = format!("disk:{file}.win");
        let mut b = Amiga::new(false);
        b.workbench = WORKBENCH;
        b.files.insert(name.clone(), text.clone());
        b.start(&compile(Path::new("../selfhost/window.l68kn"), None).unwrap().exe, &format!("{name}\n"));
        b.run(200);
        b.save_png(&format!("target/window-editor-{file}.png"));
        b.keys("s q");
        ended(&mut b, 1);
        assert_eq!(String::from_utf8_lossy(&b.files[&name]).lines().collect::<Vec<_>>(), String::from_utf8_lossy(&text).lines().collect::<Vec<_>>());
    }
}

/// A dialog in front of a window, and one in front of that; the window goes on as it was.
#[test]
fn window_dialogs() {
    for workbench in [WORKBENCH, None] {
        let exe = compile_text(
            r#"
menu_add("Project")
menu_item("Set", 600)
window_sizes(200, 80, 400, 200)
open_window("Main", 320, 120)
color(6, $ff0000)
fill_rect(0, 60, 40, 20, 6)
at(1, 1)
write("before")
bool full = add_button(700, 8, 100, 80, "OK")
add_slider(701, 100, 100, 100, 0, 9, 4)
long e = 0
long r = 0
repeat
    e = wait_key()
    if e == 600 then
        ink(3)
        if not open_dialog("Settings", 240, 100) then exit(9) end
        ink(1)
        add_field(700, 8, 4, 100, "a", 9)
        add_number(701, 8, 20, 100, -12, 6)
        add_checkbox(702, 8, 36, "On", true)
        add_slider(703, 8, 50, 100, -5, 5, 1)
        add_choice(704, 8, 64, 100, "x|y|z", 2)
        add_radio(705, 120, 4, "one|two|three", 1)
        add_scrollbar(706, 120, 60, 100, 10, 100, 10, 20)
        add_scrollbar(707, 224, 4, 14, 50, 100, 10, 0)
        add_list(708, 120, 72, 80, 26)
        gadget_add_line(708, "L")
        add_button(709, 8, 84, 60, "Close")
        add_button(710, 70, 84, 40, "More")
        repeat
            e = wait_key()
            at(5, 0) write(e, " ", gadget_text(700), " ", gadget_value(701), " ", gadget_text(701), " ", gadget_value(702), gadget_value(703), gadget_value(704), gadget_value(705), " ", gadget_text(705), " ", gadget_value(706), " ", gadget_value(707), "      ")
            if e == 710 then
                open_dialog("Third", 100, 40)
                add_button(700, 8, 8, 60, "Deep")
                r = wait_key()
                close_dialog()
                at(7, 0) write("deep ", r, " ", gadget_text(700))
                gadget_set(701, 77)
                gadget_set(705, 0)
                gadget_set(706, 50)
                gadget_set_total(706, 60, 5)
                gadget_select(701)
            end
        until e == 709 or e == WINDOW_CLOSE or e == 'x'
        r = gadget_value(705)
        close_dialog()
        write("+", r)
    end
    if e == WINDOW_SIZE then
        at(0, 0)
        write("size ", screen_width(), " ", screen_height())
    end
    if e == 700 or e == 701 then
        at(3, 1)
        write("main ", e, " ", gadget_value(701))
    end
until e == 'q'
open_dialog("The end", 100, 30)
if e ~= 0 then add_button(1, 1, 1, 50, "b") end
exit(4)
"#,
        );
        let mut a = Amiga::new(false);
        a.workbench = workbench;
        a.start(&exe, "\n");
        a.run(60);
        let main = a.bus.render();
        assert_eq!(a.choose(0, 0), "Set");
        a.run(60);
        assert_eq!((a.dialogs(), a.window_title().as_str(), a.bus.system.as_ref().unwrap().w), (1, "Settings", 248));
        if workbench.is_some() {
            a.save_png("target/window-dialog.png");
            let step = |a: &mut Amiga, what: &dyn Fn(&mut Amiga), want: &str| {
                what(a);
                a.run(60);
                assert_eq!(row(a, 5), want);
            };
            step(&mut a, &|a| a.keys("b"), "98 a -12 -12 1121 two 20 0");
            step(&mut a, &|a| a.use_gadget("8", 2), "705 a -12 -12 1122 three 20 0");
            step(&mut a, &|a| a.use_gadget("9", 33), "706 a -12 -12 1122 three 33 0");
            step(&mut a, &|a| a.use_gadget("10", 7), "707 a -12 -12 1122 three 33 7");
            step(&mut a, &|a| a.fill_field(4, "123"), "701 a 123 123 1122 three 33 7");
            step(&mut a, &|a| a.use_gadget("6", -3), "703 a 123 123 1-322 three 33 7");
            a.use_gadget("More", 0);
            a.run(60);
            assert_eq!((a.dialogs(), a.window_title().as_str()), (2, "Third"));
            a.use_gadget("Deep", 0);
            a.run(60);
            assert_eq!((a.dialogs(), a.window_title().as_str(), row(&a, 7).as_str()), (1, "Settings", "deep 700 a"));
            step(&mut a, &|a| a.keys("c"), "99 a 77 77 1-320 one 50 7");
            a.use_gadget("Close", 0);
        } else {
            a.keys("x");
        }
        a.run(60);
        assert_eq!((a.dialogs(), a.window_title().as_str()), (0, "Main"));
        assert!(row(&a, 1).starts_with(" before+"));
        if workbench.is_some() {
            // nothing else has changed, the button behind works
            let after = a.bus.render();
            let differ = |r: std::ops::Range<usize>| r.filter(|i| main.2[*i] != after.2[*i]).count();
            assert_eq!((differ(0..main.0 * 18), differ(main.0 * 28..main.2.len())), (0, 0));
            a.use_gadget("OK", 0);
            a.run(60);
            assert_eq!(row(&a, 3), " main 700 4");
            a.choose(0, 0);
            a.run(60);
            a.size_behind(400, 160);
            a.close_window();
            a.run(60);
            assert_eq!(row(&a, 0), "size 400 160");
        }
        a.keys("q");
        ended(&mut a, 4);
    }
    // a program that is only a dialog
    let mut a = app("open_dialog(\"Only\", 100, 40)\nadd_button(5, 1, 1, 50, \"b\")\nwait_key()\nclose_dialog()\nconsole()\nprint(\"end\")\n", |_| {});
    a.run(60);
    assert_eq!((a.dialogs(), a.window_title().as_str()), (0, "Only"));
    a.use_gadget("b", 0);
    ended(&mut a, 0);
    assert_eq!(a.output, "end\n");
}

#[test]
fn example_dialog() {
    let mut a = Amiga::new(false);
    a.workbench = WORKBENCH;
    a.start(&compile(Path::new("../examples/dialog.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe, "\n");
    a.run(100);
    let settings = |a: &mut Amiga| {
        assert_eq!(a.choose(0, 0), "Settings...");
        a.run(60);
        assert_eq!(a.window_title(), "Settings");
    };
    // the n-th thing in the window that is in front
    let nth = |a: &Amiga, n: usize| a.gadgets[n].id;
    let before = a.bus.render().2;
    settings(&mut a);
    a.use_gadget(&nth(&a, 2).to_string(), 9);
    a.use_gadget("Cancel", 0);
    a.run(60);
    assert!(a.bus.render().2 == before, "Cancel changes nothing");
    settings(&mut a);
    a.fill_field(nth(&a, 1), "Nine");
    a.use_gadget(&nth(&a, 2).to_string(), 9);
    a.use_gadget(&nth(&a, 4).to_string(), 1);
    a.fill_field(nth(&a, 3), "99");
    a.answers.push_back(0);
    a.use_gadget("OK", 0);
    a.run(60);
    assert_eq!((a.asked.len(), a.dialogs()), (1, 1));
    a.fill_field(nth(&a, 3), "40");
    a.use_gadget("OK", 0);
    a.run(60);
    assert_eq!(a.dialogs(), 0);
    a.use_gadget(&nth(&a, 1).to_string(), 100);
    a.run(60);
    a.save_png("target/example-dialog-app.png");
    settings(&mut a);
    assert_eq!(a.gadgets.iter().filter(|g| g.kind == 3 || g.kind == 12).map(|g| a.field(g)).collect::<Vec<_>>(), ["Nine", "40"]);
    a.keys("esc");
    a.run(60);
    a.close_window();
    ended(&mut a, 0);
}

/// The menus leave nothing behind; a name without an ending gets one, and the program runs.
#[test]
fn ide_menus_and_names() {
    for workbench in [None, WORKBENCH] {
        let mut a = ide_on(false, workbench, &[("t.l68kn", "print(1)\n")], "t.l68kn");
        settle(&mut a);
        let look = |a: &mut Amiga| {
            settle(a);
            a.save_png("target/ide-menu.png");
            std::fs::read("target/ide-menu.png").unwrap()
        };
        let before = look(&mut a);
        for keys in ["F10 esc", "F10 right esc", "F10 right right esc", "F10 left esc", "F10 right left esc"] {
            a.keys(keys);
            assert!(look(&mut a) == before, "{keys}, {}", workbench.is_some());
        }
        a.keys("C-n");
        a.text("print(\"seven\")\n");
        a.keys("C-r");
        a.text("two\n");
        settle(&mut a);
        assert!(a.files.contains_key("two.l68kn") && a.files.contains_key("two"), "{:?}", a.files.keys());
        a.save_png("target/ide-names.png");
    }
}

/// Tab finishes a name: from the library, the text, an included file, the fields behind a point.
#[test]
fn ide_completion() {
    let main = "include \"part.l68kn\"\nstruct Player\n    fixed xpos, ypos\n    long lives\nend\nclass Ship extends Player\n    Player partner\n    function shoot(long how) end\nend\n\nfunction fly_away(long speed, string why) -> bool\n    return true\nend\nPlayer hero\nShip ship[3]\n-- fly_in_comment\n\n";
    let part = "const FLY_HIGH = 5\nfunction flying(long a)\nend\n";
    for workbench in [None, WORKBENCH] {
        let mut a = ide_on(false, workbench, &[("t.l68kn", main), ("part.l68kn", part)], "t.l68kn");
        a.keys("C-down C-down");
        let line = |a: &mut Amiga, text: &str, keys: &str| -> String {
            a.text(text);
            settle(a);
            a.keys(keys);
            settle(a);
            a.keys("ret C-s");
            settle(a);
            let t = String::from_utf8(a.files["t.l68kn"].clone()).unwrap();
            t.trim_end().lines().last().unwrap().trim_start().to_string()
        };
        // one name only; with ( and, when the function wants nothing, )
        assert_eq!(line(&mut a, "add_butt", "tab"), "add_button(");
        assert_eq!(line(&mut a, "vsy", "tab"), "vsync()");
        assert_eq!(line(&mut a, "KEY_UP", "tab"), "KEY_UP");
        assert_eq!(line(&mut a, "window_c", "tab"), "WINDOW_CLOSE");
        // a list: fly_away, FLY_HIGH, flying
        assert_eq!(line(&mut a, "fly", "tab ret"), "fly_away(");
        assert_eq!(line(&mut a, "fly", "tab down ret"), "FLY_HIGH");
        assert_eq!(line(&mut a, "fly", "tab up tab"), "flying(");
        assert_eq!(line(&mut a, "fl", "tab y i ret"), "flying(");
        assert_eq!(line(&mut a, "fly", "tab esc"), "fly");
        // behind a point
        assert_eq!(line(&mut a, "hero.x", "tab"), "hero.xpos");
        assert_eq!(line(&mut a, "hero.", "tab down ret"), "hero.xpos");
        assert_eq!(line(&mut a, "ship[1].", "tab up up up up ret"), "ship[1].partner");
        assert_eq!(line(&mut a, "ship[1].partner.y", "tab"), "ship[1].partner.ypos");
        assert_eq!(line(&mut a, "ship[2].sh", "tab"), "ship[2].shoot(");
        // no name: spaces as always
        assert_eq!(line(&mut a, "x=5", "tab 6"), "x=5 6");
        assert_eq!(line(&mut a, "zzq", "tab x"), "zzq x");
        assert_eq!(line(&mut a, "--add_butt", "tab x"), "--add_butt  x");
    }
    // pictures: the list, the last row
    let mut a = ide(false, &[("t.l68kn", main), ("part.l68kn", part)], "t.l68kn");
    a.keys("C-down C-down f i l");
    settle(&mut a);
    a.save_png("target/ide-complete-hint.png");
    a.keys("tab");
    settle(&mut a);
    a.save_png("target/ide-complete-list.png");
    a.keys("ret");
    a.text("1, 2, ");
    settle(&mut a);
    a.save_png("target/ide-complete-call.png");
    a.keys("ret f l y _ a tab");
    settle(&mut a);
    a.save_png("target/ide-complete-own.png");
}

/// How long does Tab take on an A500, with a long program? cargo test --release speed_of_completion -- --ignored --nocapture
#[test]
#[ignore]
fn speed_of_completion() {
    for (name, copies) in [("shooter", 1), ("long", 4)] {
        let src = std::fs::read_to_string("../examples/shooter.l68kn").unwrap().replace('\r', "").repeat(copies);
        let mut a = ide(false, &[("t.l68kn", &src)], "t.l68kn");
        for _ in 0..70 * copies {
            a.keys("C-down");
            a.run(20);
        }
        settle(&mut a);
        a.keys("s");
        settle(&mut a);
        for keys in ["h", "tab", "esc", "i"] {
            a.save_png("target/speed.png");
            let mut before = std::fs::read("target/speed.png").unwrap();
            a.keys(keys);
            let mut last = 0;
            for f in 1..200 {
                a.run(1);
                a.save_png("target/speed.png");
                let now = std::fs::read("target/speed.png").unwrap();
                if now != before {
                    last = f;
                    before = now;
                }
            }
            println!("{name} {} bytes, {keys}: {} ms", src.len(), last * 20);
        }
    }
}
