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
    a.files.insert("l68kn.lib".into(), library().bytes.clone());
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
    let names = ["l68knc.l68kn", "limits-big.l68kn", "compiler.l68kn", "amiga.l68kn"];
    let files: Vec<_> = names.iter().map(|n| (*n, file(&format!("selfhost/{n}")))).collect();
    let a = native(&files, "l68knc.l68kn out");
    println!("{} instructions\n{}", a.instructions, a.output);
    let want = compile(Path::new("../selfhost/l68knc.l68kn"), None).unwrap().exe;
    assert!(a.files["out"] == want, "different programs");
}

#[test]
fn selfhost_errors() {
    let a = native(&[("a.l68kn", b"include \"b.l68kn\"\nprint(1)\n".to_vec()), ("b.l68kn", b"\nlong x = \n  y\n".to_vec())], "a.l68kn");
    assert_eq!(a.output, "b.l68kn:3:3: error: this name is not known\n");
    let a = native(&[("a.l68kn", b"include \"c\"\nprint(z)\n".to_vec()), ("c", b"long x\n".to_vec())], "a.l68kn");
    assert_eq!(a.output, "a.l68kn:2:7: error: this name is not known\n");
}

fn ide(aga: bool, files: &[(&str, &str)], arg: &str) -> Amiga {
    let exe = compile(Path::new("../selfhost/ide.l68kn"), None).unwrap_or_else(|e| panic!("{e:?}")).exe;
    let mut a = Amiga::new(aga);
    a.files.insert("l68kn.lib".into(), library().bytes.clone());
    a.files.insert("l68kn.hlp".into(), file("docs/l68kn.hlp"));
    for (n, d) in files {
        a.files.insert(n.to_string(), d.as_bytes().to_vec());
    }
    a.start(&exe, &format!("{arg}\n"));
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

#[test]
fn ide_shows_the_error() {
    let mut a = ide(true, &[("e.l68kn", "long a = 1\n\nprint(a, b)\n")], "e.l68kn");
    a.keys("C-b");
    settle(&mut a);
    a.run(300);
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
    for e in std::fs::read_dir("../examples").unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "l68kn") {
            continue;
        }
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        let exe = compile(&p, None).unwrap_or_else(|e| panic!("{e:?}")).exe;
        for aga in [false, true] {
            let mut a = Amiga::new(aga);
            a.start(&exe, "\n");
            assert_eq!(a.run(400), None, "{name} ended by itself");
            a.save_png(&format!("target/example-{name}-{aga}.png"));
            a.keys("esc");
            assert_eq!(a.run(300), Some(0), "{name} does not end");
            assert_eq!(a.allocated.len(), a.start_hunks, "{name} leaks");
        }
    }
}
