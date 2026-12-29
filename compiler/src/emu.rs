//! A test-only Amiga: a 68000 (the `m68k` crate), the few exec / dos / graphics
//! calls the runtime makes, the blitter, the copper and bitplanes, all just good
//! enough to run compiled programs and look at their screen. The real hardware
//! is tested with WinUAE (tools/uae.py).
use m68k::{AddressBus, CpuCore, CpuType, StepResult};
use std::collections::{HashMap, VecDeque};

const MEM: usize = 8 << 20;
const EXEC: u32 = 0x4000;
const DOS: u32 = 0x8000;
const GFX: u32 = 0xC000;
const DEV: u32 = 0x10000;
const HEAP: u32 = 0x20000;
const TASK: u32 = 0x12000;
const MAGIC: u32 = 0x14000;
/// The device list of AmigaDOS.
const DEVICES: u32 = 0x16000;
const TRACKDISK: u32 = 0x7d000;
const INTUI: u32 = 0x1A000;
const SCREEN: u32 = 0x1B000;
const WINDOW: u32 = 0x1B400;
const CLI: u32 = 0x1B800;
const MESSAGES: u32 = 0x1C000;

pub struct Bus {
    pub ram: Vec<u8>,
    regs: Vec<u16>,
    aga: bool,
    pub joy1: u16,
    pub fire: bool,
    /// What the keyboard sent last, as in the CIA.
    pub keycode: u8,
    pub audio: Vec<(u32, u16)>,
    pub wild: Option<u32>,
    /// Who has the blitter.
    pub owned: bool,
    /// A screen of Intuition with a window below its title bar.
    pub system: Option<System>,
}

/// What the graphics library draws on a screen of Intuition: a colour for each pixel, the letters by place too.
pub struct System {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub colours: Vec<[u8; 3]>,
    pub text: Vec<Vec<u8>>,
    pen: (u8, u8, u32),
    at: (i32, i32),
}

const BAR: usize = 11;

impl System {
    fn new(w: usize, h: usize) -> System {
        System { w, h, px: vec![0; w * h], colours: vec![[0; 3]; 256], text: vec![vec![b' '; w / 8]; h / 8], pen: (1, 0, 1), at: (0, 0) }
    }
    /// A place in the window.
    fn set(&mut self, x: i32, y: i32, c: u8) {
        if (0..self.w as i32).contains(&x) && (0..(self.h - BAR) as i32).contains(&y) {
            self.px[(y as usize + BAR) * self.w + x as usize] = c;
        }
    }
    fn letters(&mut self, s: &[u8]) {
        static FONT: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        let font = FONT.get_or_init(|| {
            let t = include_str!("../../runtime/tables.s");
            let t = &t[t.find("rt_font:").unwrap()..];
            t.split('$').skip(1).take(96 * 8).map(|b| u8::from_str_radix(&b[..2], 16).unwrap()).collect()
        });
        for c in s {
            let (x, y) = (self.at.0, self.at.1 - 6);
            for (j, b) in font[(*c as usize - 32).min(95) * 8..][..8].iter().enumerate() {
                for i in 0..8 {
                    if b >> (7 - i) & 1 != 0 {
                        self.set(x + i, y + j as i32, self.pen.0);
                    } else if self.pen.2 == 1 {
                        self.set(x + i, y + j as i32, self.pen.1);
                    }
                }
            }
            if let Some(p) = self.text.get_mut(y as usize / 8).and_then(|l| l.get_mut(x as usize / 8)) {
                *p = *c;
            }
            self.at.0 += 8;
        }
    }
    pub fn line(&self, row: usize) -> String {
        String::from_utf8_lossy(&self.text[row]).trim_end().to_string()
    }
}

impl Bus {
    fn w16(&self, a: u32) -> u16 {
        let a = a as usize & (MEM - 2);
        u16::from_be_bytes([self.ram[a], self.ram[a + 1]])
    }
    fn set16(&mut self, a: u32, v: u16) {
        let a = a as usize & (MEM - 2);
        self.ram[a..a + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn long(&self, a: u32) -> u32 {
        (self.w16(a) as u32) << 16 | self.w16(a + 2) as u32
    }
    fn put(&mut self, a: u32, v: u32) {
        self.set16(a, (v >> 16) as u16);
        self.set16(a + 2, v as u16);
    }
    fn reg(&self, r: usize) -> u16 {
        self.regs[r / 2]
    }
    fn rl(&self, r: usize) -> u32 {
        (self.reg(r) as u32) << 16 | self.reg(r + 2) as u32
    }
    fn custom(&mut self, r: u32, v: u16) {
        self.regs[r as usize / 2 & 0xff] = v;
        if r == 0x58 {
            assert!(self.owned, "a blit without OwnBlitter");
            if self.reg(0x42) & 1 != 0 { self.blit_line() } else { self.blit() }
        }
        if (0xa0..0xe0).contains(&r) {
            self.audio.push((r, v));
        }
    }

    fn minterm(lf: u16, a: u16, b: u16, c: u16) -> u16 {
        (0..8).filter(|i| lf >> i & 1 != 0).fold(0, |d, i| {
            d | (if i & 4 != 0 { a } else { !a }) & (if i & 2 != 0 { b } else { !b }) & (if i & 1 != 0 { c } else { !c })
        })
    }

    fn blit(&mut self) {
        let (con, con1) = (self.reg(0x40), self.reg(0x42));
        let (w, h) = ((self.reg(0x58) & 63) as u32, (self.reg(0x58) >> 6) as u32);
        let (w, h) = (if w == 0 { 64 } else { w }, if h == 0 { 1024 } else { h });
        let desc = con1 & 2 != 0;
        assert!(con1 & 0x1c == 0, "this blit is not emulated");
        let dir = |v: u32| if desc { v.wrapping_neg() } else { v };
        let mut p = [self.rl(0x50), self.rl(0x4c), self.rl(0x48), self.rl(0x54)];
        let m = [self.reg(0x64), self.reg(0x62), self.reg(0x60), self.reg(0x66)].map(|m| m as i16 as i32 as u32);
        let on = [0x800, 0x400, 0x200, 0x100].map(|b| con & b != 0);
        let (sa, sb) = (con >> 12, con1 >> 12);
        let (mut pa, mut pb) = (0u16, 0u16);
        for _ in 0..h {
            for x in 0..w {
                let mut a = if on[0] { self.w16(p[0]) } else { self.reg(0x74) };
                if x == 0 {
                    a &= self.reg(0x44);
                }
                if x == w - 1 {
                    a &= self.reg(0x46);
                }
                let b = if on[1] { self.w16(p[1]) } else { self.reg(0x72) };
                let c = if on[2] { self.w16(p[2]) } else { self.reg(0x70) };
                let sh = |old: u16, new: u16, s: u16| {
                    if desc { ((((new as u32) << 16 | old as u32) << s) >> 16) as u16 } else { (((old as u32) << 16 | new as u32) >> s) as u16 }
                };
                let d = Self::minterm(con, sh(pa, a, sa), if on[1] { sh(pb, b, sb) } else { b }, c);
                (pa, pb) = (a, b);
                if on[3] {
                    self.set16(p[3], d);
                }
                for i in 0..4 {
                    if on[i] {
                        p[i] = p[i].wrapping_add(dir(2));
                    }
                }
            }
            for i in 0..4 {
                if on[i] {
                    p[i] = p[i].wrapping_add(dir(m[i]));
                }
            }
        }
    }

    fn blit_line(&mut self) {
        let (con, con1) = (self.reg(0x40), self.reg(0x42));
        let mut x = con >> 12;
        let mut p = self.rl(0x48);
        let mut e = self.reg(0x52) as i16 as i32;
        let mut neg = con1 & 0x40 != 0;
        let (am, bm) = (self.reg(0x64) as i16 as i32, self.reg(0x62) as i16 as i32);
        let row = self.reg(0x60) as i16 as i32 as u32;
        for _ in 0..self.reg(0x58) >> 6 {
            let a = 0x8000 >> x;
            let d = Self::minterm(con, a, if self.reg(0x72) & 1 != 0 { 0xffff } else { 0 }, self.w16(p));
            self.set16(p, d);
            let mut right = |x: &mut u16, neg: bool| {
                if neg {
                    if *x == 0 { (*x, p) = (15, p.wrapping_sub(2)) } else { *x -= 1 }
                } else if *x == 15 {
                    (*x, p) = (0, p + 2)
                } else {
                    *x += 1
                }
            };
            let sometimes = !neg;
            let (sud, sul, aul) = (con1 & 16 != 0, con1 & 8 != 0, con1 & 4 != 0);
            if sud {
                right(&mut x, aul);
            } else if sometimes {
                right(&mut x, sul);
            }
            let down = if sud { sometimes.then_some(sul) } else { Some(aul) };
            if let Some(up) = down {
                p = if up { p.wrapping_sub(row) } else { p.wrapping_add(row) };
            }
            e += if neg { bm } else { am };
            neg = e < 0;
        }
        // the chip counts in its registers: they are not what they were
        self.regs[0x40 / 2] = con & 0xfff | x << 12;
        self.regs[0x42 / 2] = con1 & !0x40 | if neg { 0x40 } else { 0 };
        self.regs[0x52 / 2] = e as u16;
    }

    /// Run the copper list and draw the bitplanes: width, height, RGB pixels.
    pub fn render(&self) -> (usize, usize, Vec<[u8; 3]>) {
        if let Some(s) = &self.system {
            return (s.w, s.h, s.px.iter().map(|c| s.colours[*c as usize]).collect());
        }
        let mut r = vec![0u16; 256];
        let mut pal = vec![[0u8; 3]; 256];
        let mut pc = self.rl(0x80);
        let mut out = vec![];
        let mut wrapped = false;
        let (mut w, mut h) = (0, 0);
        let step = |r: &mut Vec<u16>, pal: &mut Vec<[u8; 3]>, pc: &mut u32, wrapped: &mut bool, line: usize| loop {
            let (a, b) = (self.w16(*pc), self.w16(*pc + 2));
            if a & 1 != 0 {
                if a == 0xffff {
                    return;
                }
                if a == 0xffdf {
                    *wrapped = true;
                    *pc += 4;
                    continue;
                }
                let l = (a >> 8) as usize + if *wrapped { 256 } else { 0 };
                if l > line {
                    return;
                }
            } else {
                let i = a as usize / 2;
                r[i] = b;
                if (0x180..0x1c0).contains(&a) {
                    let (bank, lo) = if self.aga { ((r[0x83] >> 13) as usize, r[0x83] & 0x200 != 0) } else { (0, false) };
                    let c = &mut pal[bank * 32 + (a as usize - 0x180) / 2];
                    let v = [b >> 8 & 15, b >> 4 & 15, b & 15].map(|x| x as u8);
                    for k in 0..3 {
                        c[k] = if lo { c[k] & 0xf0 | v[k] } else { v[k] * 17 };
                    }
                }
            }
            *pc += 4;
        };
        let mut y = 0;
        loop {
            step(&mut r, &mut pal, &mut pc, &mut wrapped, y + 0x2c);
            if y == 0 {
                w = if r[0x80] & 0x8000 != 0 { 640 } else { 320 };
                let stop = (r[0x48] >> 8) as usize;
                h = stop + if stop < 0x80 { 256 } else { 0 } - 0x2c;
            }
            if y == h || h > 256 {
                break;
            }
            let depth = (r[0x80] >> 12 & 7 | (r[0x80] & 16) >> 1) as usize;
            // what is fetched of a row, and where its first pixel is
            let (start, stop) = (r[0x49] as i32, r[0x4a] as i32);
            let unit = if self.aga { [1, 2, 2, 4][(r[0xfe] & 3) as usize] } else { 1 };
            let (first, words) = if w == 640 { (0, 40) } else { ((start - 0x38) * 2, ((stop - start) / (8 * unit) + 1) * unit) };
            let stride = [0x84, 0x85].map(|m| words * 2 + r[m] as i16 as i32);
            let delay = [0, 4].map(|k| ((r[0x81] >> k & 15) | if self.aga { (r[0x81] >> (10 + k) & 1) << 4 } else { 0 }) as i32);
            let dual = r[0x80] & 0x400 != 0;
            let sprites = ((start - 0x14) / 4).clamp(0, 8) as usize;
            let wide = if self.aga { [2, 4, 4, 8][(r[0xfe] >> 2 & 3) as usize] } else { 2u32 };
            for x in 0..w {
                let mut c = 0;
                for d in 0..depth {
                    let p = (r[0x70 + d * 2] as i32) << 16 | r[0x71 + d * 2] as i32;
                    let i = x as i32 - first - delay[d % 2];
                    if (0..words * 16).contains(&i) {
                        let b = self.ram[(p + y as i32 * stride[d % 2] + i / 8) as usize] as usize >> (7 - i % 8) & 1;
                        c |= b << if dual { d / 2 + d % 2 * 3 } else { d };
                    }
                }
                if dual {
                    c = if c & 7 != 0 { c & 7 } else if c != 0 { 8 + (c >> 3) } else { 0 };
                }
                let half = !self.aga && !dual && depth == 6 && c > 31;
                if half {
                    c -= 32;
                }
                let mut sprite = 0;
                // sprites, in front of everything, sprite 0 on top
                for s in (0..sprites).rev() {
                    let p = (r[0x90 + s * 2] as u32) << 16 | r[0x91 + s * 2] as u32;
                    let (pos, ctl) = (self.w16(p), self.w16(p + wide));
                    let top = (pos >> 8 | (ctl & 4) << 6) as usize;
                    let end = (ctl >> 8 | (ctl & 2) << 7) as usize;
                    let sx = ((pos & 255) << 1 | ctl & 1) as i32 - 0x80;
                    let (l, px) = (y + 0x2c, (x * 320 / w) as i32 - sx);
                    let mut v = 0;
                    if l >= top && l < end && (0..wide as i32 * 8).contains(&px) {
                        let q = p + (2 + 2 * (l - top) as u32) * wide + px as u32 / 8;
                        let bit = |a: u32| (self.ram[a as usize] >> (7 - px % 8) & 1) as usize;
                        v = bit(q) | bit(q + wide) << 1;
                    }
                    let other = (r[0x90 + (s | 1) * 2] as u32) << 16 | r[0x91 + (s | 1) * 2] as u32;
                    if self.w16(other + wide) & 0x80 != 0 && self.w16(other) != 0 {
                        // two sprites are one with 15 colours
                        if s % 2 == 1 {
                            sprite = sprite & 0xfff | (v << 2) << 12;
                        } else {
                            let both = v | sprite >> 12 & 15;
                            sprite = if both != 0 { 16 + both } else { sprite & 0xfff };
                        }
                    } else if v != 0 {
                        sprite = 16 + s / 2 * 4 + v;
                    }
                }
                if sprite & 0xfff != 0 {
                    c = sprite & 0xfff;
                } else if half {
                    out.push(pal[c].map(|v| (v >> 4) / 2 * 17));
                    continue;
                }
                out.push(pal[c]);
            }
            y += 1;
        }
        (w, h, out)
    }
}

impl AddressBus for Bus {
    fn read_byte(&mut self, a: u32) -> u8 {
        let a = a & 0xffffff;
        match a {
            0xbfec01 => self.keycode,
            0xbfe001 => if self.fire { 0x7f } else { 0xff },
            0xdff000..=0xdfffff => (self.read_word(a & !1) >> if a & 1 == 0 { 8 } else { 0 }) as u8,
            _ if (a as usize) < MEM => self.ram[a as usize],
            _ => {
                self.wild.get_or_insert(a);
                0
            }
        }
    }
    fn read_word(&mut self, a: u32) -> u16 {
        let a = a & 0xffffff;
        match a {
            0xdff006 => {
                self.regs[3] = self.regs[3].wrapping_add(0x41);
                self.regs[3]
            }
            0xdff00c => self.joy1,
            0xdff07c => if self.aga { 0xf8 } else { 0xffff },
            0xdff000..=0xdfffff => 0,
            _ if a as usize + 1 < MEM => self.w16(a),
            _ => {
                self.wild.get_or_insert(a);
                0
            }
        }
    }
    fn read_long(&mut self, a: u32) -> u32 {
        (self.read_word(a) as u32) << 16 | self.read_word(a + 2) as u32
    }
    fn write_byte(&mut self, a: u32, v: u8) {
        let a = a & 0xffffff;
        // nothing may write to the first page, where null pointers lead
        if (0x1000..MEM as u32).contains(&a) {
            self.ram[a as usize] = v;
        } else if a < 0xbfd000 {
            self.wild.get_or_insert(a);
        }
    }
    fn write_word(&mut self, a: u32, v: u16) {
        let a = a & 0xffffff;
        match a {
            0xdff000..=0xdff1ff => self.custom(a & 0x1fe, v),
            0x1000.. if (a as usize) < MEM => self.set16(a, v),
            _ => {
                self.wild.get_or_insert(a);
            }
        }
    }
    fn write_long(&mut self, a: u32, v: u32) {
        self.write_word(a, (v >> 16) as u16);
        self.write_word(a + 2, v as u16);
    }
}

pub struct Amiga {
    pub cpu: CpuCore,
    pub bus: Bus,
    pub files: HashMap<String, Vec<u8>>,
    pub output: String,
    heap: u32,
    freed: HashMap<u32, Vec<u32>>,
    pub allocated: HashMap<u32, u32>,
    open: HashMap<u32, (String, usize)>,
    /// Locks: the whole path, a directory ends with : or /
    locks: HashMap<u32, String>,
    /// The current directory; names of `files` without a disk are in it.
    pub cwd: String,
    /// Drives and the disks in them.
    pub drives: Vec<(String, String)>,
    /// Messages of the window: waiting, and not yet replied.
    messages: VecDeque<u32>,
    unreplied: u32,
    pub behind: bool,
    /// Kickstart 3 with a Workbench of this size and depth; otherwise 1.3.
    pub workbench: Option<(u16, u16, u32)>,
    menus: u32,
    open_fonts: i32,
    /// Name of the command.
    pub name: String,
    pub dirs: Vec<String>,
    /// The disks take only so many bytes in one file.
    pub disk_full: usize,
    next_handle: u32,
    vbl: u32,
    handler: u32,
    /// The disks in the drives for trackdisk.device; no bytes: no disk, one: write-protected.
    pub floppies: HashMap<u32, Vec<u8>>,
    pub bad_track: Option<usize>,
    /// What AmigaDOS should do.
    pub commands: Vec<String>,
    /// Raw key code and qualifier, one per frame; mouse events as (class 2 code, x, y).
    pub events: VecDeque<(u8, u16, u16, i16, i16)>,
    pub instructions: u64,
    /// Hunks of the program started first.
    pub start_hunks: usize,
    /// Memory for programs, to see what happens when there is little.
    pub limit: u32,
    pub frames: u32,
    dir: Vec<String>,
}

pub fn key_code(name: &str) -> (u16, u16) {
    const ROWS: [(u16, &str, &str); 5] = [
        (0x00, "`1234567890-=\\", "~!@#$%^&*()_+|"),
        (0x10, "qwertyuiop[]", "QWERTYUIOP{}"),
        (0x20, "asdfghjkl;'", "ASDFGHJKL:\""),
        (0x31, "zxcvbnm,./", "ZXCVBNM<>?"),
        (0x40, " ", ""),
    ];
    if name.chars().count() == 1 {
        for (b, l, u) in ROWS {
            if let Some(i) = l.find(name) {
                return (b + i as u16, 0);
            }
            if let Some(i) = u.find(name) {
                return (b + i as u16, 1);
            }
        }
    }
    let (n, q) = match name {
        n if n.starts_with("C-") => (&n[2..], 8),
        n if n.starts_with("S-") => (&n[2..], 1),
        n => (n, 0),
    };
    let c = match n {
        "ret" => 0x44,
        "esc" => 0x45,
        "tab" => 0x42,
        "bs" => 0x41,
        "del" => 0x46,
        "up" => 0x4c,
        "down" => 0x4d,
        "right" => 0x4e,
        "left" => 0x4f,
        "help" => 0x5f,
        n if n.starts_with('F') => 0x4f + n[1..].parse::<u16>().unwrap(),
        n => key_code(n).0,
    };
    (c, q)
}

fn key_char(code: u16, q: u16) -> u8 {
    match code {
        0x44 => return 13,
        0x45 => return 27,
        0x42 => return 9,
        0x41 => return 8,
        _ => {}
    }
    let c = (32u8..127).find(|c| key_code(&(*c as char).to_string()) == (code, q & 1)).unwrap_or(0);
    if q & 8 != 0 { c & 31 } else { c }
}

impl Amiga {
    pub fn new(aga: bool) -> Amiga {
        let mut bus = Bus { ram: vec![0; MEM], regs: vec![0; 256], aga, joy1: 0, fire: false, keycode: 0, audio: vec![], wild: None, owned: false, system: None };
        bus.put(4, EXEC);
        bus.put(TASK + 172, CLI / 4); // started from the CLI
        bus.put(CLI + 16, (CLI + 64) / 4);
        let mut cpu = CpuCore::new();
        cpu.set_cpu_type(if aga { CpuType::M68020 } else { CpuType::M68000 });
        Amiga {
            cpu,
            bus,
            files: HashMap::new(),
            output: String::new(),
            heap: HEAP,
            freed: HashMap::new(),
            allocated: HashMap::new(),
            open: HashMap::new(),
            locks: HashMap::new(),
            cwd: "disk:".into(),
            drives: vec![("DF0".into(), "disk".into()), ("RAM".into(), "Ram Disk".into())],
            messages: VecDeque::new(),
            unreplied: 0,
            behind: false,
            workbench: None,
            menus: 0,
            open_fonts: 0,
            name: "".into(),
            dirs: vec![],
            disk_full: usize::MAX,
            next_handle: 10,
            vbl: 0,
            handler: 0,
            events: VecDeque::new(),
            floppies: HashMap::new(),
            bad_track: None,
            commands: vec![],
            instructions: 0,
            start_hunks: 0,
            limit: MEM as u32,
            frames: 0,
            dir: vec![],
        }
    }

    fn alloc(&mut self, n: u32) -> u32 {
        let n = n.next_multiple_of(8);
        let a = self.freed.get_mut(&n).and_then(Vec::pop).unwrap_or_else(|| {
            self.heap += n;
            self.heap - n
        });
        assert!((self.heap as usize) < MEM, "out of memory");
        self.allocated.insert(a, n);
        // memory is dirty unless MEMF_CLEAR is asked for
        self.bus.ram[a as usize..(a + n) as usize].fill(0xdb);
        a
    }
    fn free(&mut self, a: u32, n: u32) {
        let n = n.next_multiple_of(8);
        assert_eq!(self.allocated.remove(&a), Some(n), "FreeMem({a:x}, {n}) does not match an AllocMem");
        self.freed.entry(n).or_default().push(a);
    }

    fn available(&self) -> u32 {
        self.limit.saturating_sub(self.allocated.values().sum())
    }

    /// LoadSeg: the address of the first hunk's code.
    fn load(&mut self, exe: &[u8]) -> Option<u32> {
        let l = |i: usize| exe.get(i * 4..i * 4 + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()));
        if l(0)? != 0x3f3 {
            return None;
        }
        let n = l(2)? as usize;
        let mut p = 5 + n;
        let sizes: Vec<u32> = (0..n).map(|i| (l(5 + i).unwrap() & 0x3fffffff) * 4).collect();
        if sizes.iter().map(|s| s + 16).sum::<u32>() > self.available() {
            return None;
        }
        let at: Vec<u32> = sizes.iter().map(|s| self.alloc(s + 8) + 8).collect();
        for i in 0..n {
            self.bus.put(at[i] - 8, sizes[i] + 8);
            self.bus.put(at[i] - 4, at.get(i + 1).map_or(0, |a| (a - 4) / 4));
            self.bus.ram[at[i] as usize..(at[i] + sizes[i]) as usize].fill(0);
            loop {
                let id = l(p)?;
                p += 1;
                match id {
                    0x3e9 | 0x3ea => {
                        let k = l(p)? as usize;
                        p += 1;
                        self.bus.ram[at[i] as usize..][..k * 4].copy_from_slice(&exe[p * 4..(p + k) * 4]);
                        p += k;
                    }
                    0x3eb => p += 1,
                    0x3ec => loop {
                        let k = l(p)? as usize;
                        p += 1;
                        if k == 0 {
                            break;
                        }
                        let h = l(p)? as usize;
                        for j in 1..=k {
                            let a = at[i] + l(p + j)?;
                            let v = self.bus.long(a).wrapping_add(at[h]);
                            self.bus.put(a, v);
                        }
                        p += 1 + k;
                    },
                    0x3f0 => {
                        while l(p)? != 0 {
                            p += l(p)? as usize + 2;
                        }
                        p += 1;
                    }
                    0x3f1 => p += 1 + l(p)? as usize,
                    0x3f2 => break,
                    x => panic!("unknown hunk {x:x}"),
                }
            }
        }
        assert_eq!(p * 4, exe.len(), "bytes left after the last hunk");
        Some(at[0])
    }
    fn unload(&mut self, first: u32) {
        let mut a = first;
        while a != 0 {
            let next = self.bus.long(a - 4) * 4;
            let n = self.bus.long(a - 8);
            self.free(a - 8, n);
            a = if next == 0 { 0 } else { next + 4 };
        }
    }

    fn cstr(&self, a: u32) -> String {
        self.bus.ram[a as usize..].iter().take_while(|c| **c != 0).map(|c| *c as char).collect()
    }
    /// The whole path of a name: `disk:dir/file`, in small letters.
    fn full(&self, name: &str) -> String {
        let n = name.to_ascii_lowercase();
        let (mut dir, mut rest) = (self.cwd.to_ascii_lowercase(), n.as_str());
        if let Some((d, r)) = n.split_once(':') {
            let v = self.drives.iter().find(|x| x.0.eq_ignore_ascii_case(d)).map_or(d.to_string(), |x| x.1.to_ascii_lowercase());
            (dir, rest) = (v + ":", r);
        }
        while let Some(r) = rest.strip_prefix('/') {
            let d = dir.trim_end_matches('/');
            dir = d[..d.rfind(['/', ':']).unwrap() + 1].to_string();
            rest = r;
        }
        dir + rest
    }
    pub fn file(&self, name: &str) -> Option<String> {
        let n = self.full(name);
        self.files.keys().find(|k| self.full(k) == n).cloned()
    }
    fn is_dir(&self, full: &str) -> bool {
        full == self.cwd.to_ascii_lowercase()
            || self.drives.iter().any(|d| !d.1.is_empty() && format!("{}:", d.1.to_ascii_lowercase()) == full)
            || full != ":" && self.files.keys().chain(&self.dirs).any(|k| self.full(k).starts_with(full))
    }
    fn lock(&mut self, path: String) -> u32 {
        self.next_handle += 1;
        self.locks.insert(self.next_handle, path);
        self.next_handle
    }
    /// What is in a directory: names, those of directories end with /
    fn list(&self, dir: &str) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        for k in self.files.keys().chain(&self.dirs) {
            let f = self.full(k);
            if let Some(r) = f.strip_prefix(dir).filter(|r| !r.is_empty()) {
                let own = if r.len() > k.len() { r } else { &k[k.len() - r.len()..] };
                v.push(own.split_inclusive('/').next().unwrap().to_string());
            }
        }
        v.sort();
        v.dedup();
        v
    }
    /// The device list: SER and CON are no disk drives.
    pub fn devices(&mut self) {
        self.bus.put(DOS + 34, DEVICES);
        self.bus.put(DEVICES + 24, (DEVICES + 32) / 4);
        let mut list = vec![("SER".to_string(), 0, 0, 0), ("CON".to_string(), 0, 0x777, 1)];
        for (i, (d, v)) in self.drives.iter().enumerate() {
            let task = 0x500 + i as u32 * 16;
            list.push((d.clone(), 0, task, if d == "RAM" { 0 } else { (DEVICES + 64) / 4 }));
            if !v.is_empty() {
                list.push((v.clone(), 2, task, 0));
            }
        }
        list.push(("AUX".into(), 0, 0x888, (DEVICES + 80) / 4));
        self.bus.ram[DEVICES as usize + 80] = 4; // a text, not a FileSysStartupMsg
        let at = |i: usize| DEVICES + 0x100 + i as u32 * 128;
        self.bus.put(DEVICES + 36, at(0) / 4);
        for (i, (name, kind, task, startup)) in list.iter().enumerate() {
            let p = at(i);
            self.bus.put(p, if i + 1 < list.len() { at(i + 1) / 4 } else { 0 });
            self.bus.put(p + 4, *kind);
            self.bus.put(p + 8, *task);
            self.bus.put(p + 28, *startup);
            self.bus.put(p + 40, (p + 64) / 4);
            self.bus.ram[p as usize + 64] = name.len() as u8;
            self.bus.ram[p as usize + 65..][..name.len()].copy_from_slice(name.as_bytes());
        }
    }

    fn new_screen(&mut self, w: u16, h: u16) {
        self.bus.set16(SCREEN + 12, w);
        self.bus.set16(SCREEN + 14, h);
        self.bus.ram[SCREEN as usize + 30] = BAR as u8 - 1;
        self.bus.system = Some(System::new(w as usize, h as usize));
    }
    /// The item with a menu number, and its text.
    fn item(&self, number: u32) -> (u32, String) {
        let mut m = self.menus;
        for _ in 0..number & 31 {
            m = self.bus.long(m);
        }
        let mut i = self.bus.long(m + 18);
        for _ in 0..number >> 5 & 63 {
            i = self.bus.long(i);
        }
        assert_ne!(i, 0, "no such item");
        (i, self.cstr(self.bus.long(self.bus.long(i + 18) + 12)))
    }
    /// Choose from the menus of the system, as the right mouse button does.
    pub fn choose(&mut self, menu: u32, item: u32) -> String {
        let n = menu | item << 5 | 31 << 11;
        self.events.push_back((3, n as u16, 0, 0, 0));
        self.item(n).1
    }

    fn library_call(&mut self, base: u32, off: u32) {
        let d = |i| self.cpu.d(i);
        let a = |i| self.cpu.a(i);
        let mut r = 0;
        match (base, off) {
            (EXEC, 198) => {
                let (n, f) = (d(0), d(1));
                r = if n > self.available() { 0 } else { self.alloc(n) };
                if r != 0 && f & 0x10000 != 0 {
                    self.bus.ram[r as usize..(r + n) as usize].fill(0);
                }
            }
            (EXEC, 210) => self.free(a(1), d(0)),
            (EXEC, 216) => r = self.available(),
            (EXEC, 294) => r = TASK,
            (EXEC, 552) => {
                let n = self.cstr(a(1));
                r = match n.as_str() {
                    "dos.library" => DOS,
                    "graphics.library" => GFX,
                    "intuition.library" => INTUI,
                    _ => panic!("unknown library {n}"),
                }
            }
            (EXEC, 168) => {
                assert_eq!(self.vbl, 0);
                self.vbl = a(1)
            }
            (EXEC, 174) => {
                assert_eq!(self.vbl, a(1));
                self.vbl = 0
            }
            (EXEC, 330) => r = 20,
            (EXEC, 444) => {
                let io = a(1);
                self.bus.put(io + 20, DEV);
                self.bus.put(io + 24, 0);
                if self.cstr(a(0)) == "trackdisk.device" {
                    if self.floppies.contains_key(&d(0)) { self.bus.put(io + 24, TRACKDISK + d(0)) } else { r = 32 }
                }
            }
            (EXEC, 456) => {
                let io = a(1);
                let unit = self.bus.long(io + 24);
                match self.bus.w16(io + 28) {
                    c if unit >= TRACKDISK => {
                        assert!(!self.bus.owned, "the floppy driver needs the blitter");
                        let (n, data, at) = (self.bus.long(io + 36) as usize, self.bus.long(io + 40) as usize, self.bus.long(io + 44) as usize);
                        let disk = self.floppies.get_mut(&(unit - TRACKDISK)).unwrap();
                        let mut error = 0;
                        self.bus.put(io + 32, 0);
                        match c {
                            2..=4 | 11 if disk.is_empty() => error = 29,
                            3 | 11 if disk.len() == 1 => error = 28,
                            2 => {
                                self.bus.ram[data..][..n].copy_from_slice(&disk[at..][..n]);
                                // a bad place
                                if self.bad_track == Some(at / 5632) {
                                    self.bus.ram[data + 9] ^= 1;
                                }
                            }
                            3 | 11 => disk[at..][..n].copy_from_slice(&self.bus.ram[data..][..n]),
                            4 | 9 => {}
                            14 => self.bus.put(io + 32, disk.is_empty() as u32),
                            15 => self.bus.put(io + 32, (disk.len() == 1) as u32),
                            _ => panic!("trackdisk command {c}"),
                        }
                        self.bus.ram[io as usize + 31] = error;
                    }
                    9 => self.handler = self.bus.long(io + 40),
                    10 => self.handler = 0,
                    c => panic!("unknown input.device command {c}"),
                }
            }
            (EXEC, 132 | 138 | 336 | 414 | 450) => {}
            (GFX, 456) => {
                assert!(!self.bus.owned, "OwnBlitter twice");
                self.bus.owned = true;
                r = d(0);
            }
            (GFX, 462) => {
                assert!(self.bus.owned, "DisownBlitter without OwnBlitter");
                self.bus.owned = false;
                r = d(0);
            }
            (GFX, 222 | 228 | 270) => r = d(0),
            (GFX, 288 | 852) => {
                assert_eq!((a(0), off == 852), (SCREEN + 44, self.workbench.is_some()));
                let v = [d(1), d(2), d(3)].map(|v| if off == 852 { (v >> 24) as u8 } else { v as u8 * 17 });
                self.bus.system.as_mut().unwrap().colours[d(0) as usize] = v;
            }
            (GFX, 72) => {
                assert_eq!((self.cstr(self.bus.long(a(0))).as_str(), self.bus.long(a(0) + 4)), ("topaz.font", 0x80001));
                self.open_fonts += 1;
                r = SCREEN + 0x300;
            }
            (GFX, 78) => self.open_fonts -= 1,
            (GFX, 792) => r = 0x29000,
            (GFX, 960) => {
                assert_eq!(d(1), 4);
                r = self.workbench.unwrap().2;
            }
            (GFX, 66 | 342 | 348 | 354 | 240 | 246 | 306 | 396 | 60) => {
                assert_eq!(a(1), WINDOW + 0x100, "not the RastPort of the window");
                let text = if off == 60 { self.bus.ram[a(0) as usize..][..d(0) as usize].to_vec() } else { vec![] };
                let v: Vec<i32> = (0..6).map(|i| self.cpu.d(i) as i16 as i32).collect();
                let s = self.bus.system.as_mut().expect("no screen");
                match off {
                    342 => s.pen.0 = v[0] as u8,
                    348 => s.pen.1 = v[0] as u8,
                    354 => s.pen.2 = v[0] as u32,
                    240 => s.at = (v[0], v[1]),
                    246 => {
                        let (x0, y0) = s.at;
                        let n = (v[0] - x0).abs().max((v[1] - y0).abs()).max(1);
                        for i in 0..=n {
                            s.set(x0 + (v[0] - x0) * i / n, y0 + (v[1] - y0) * i / n, s.pen.0);
                        }
                        s.at = (v[0], v[1]);
                    }
                    306 => {
                        assert!(v[0] <= v[2] && v[1] <= v[3], "RectFill crashes");
                        for y in v[1]..=v[3] {
                            for x in v[0]..=v[2] {
                                s.set(x, y, s.pen.0);
                            }
                        }
                        for y in (v[1] + 7) / 8..(v[3] + 1) / 8 {
                            for x in (v[0] + 7) / 8..(v[2] + 1) / 8 {
                                if let Some(p) = s.text.get_mut(y as usize).and_then(|l| l.get_mut(x as usize)) {
                                    *p = b' ';
                                }
                            }
                        }
                    }
                    396 => {
                        assert_eq!((v[0], v[1] % 8, v[3] % 8, (v[5] + 1) % 8), (0, 0, 0, 0));
                        let (old, text) = (s.px.clone(), s.text.clone());
                        for y in v[3]..=v[5] {
                            let from = y + v[1];
                            for x in v[2]..=v[4] {
                                let c = if (v[3]..=v[5]).contains(&from) { old[(from as usize + BAR) * s.w + x as usize] } else { s.pen.1 };
                                s.set(x, y, c);
                            }
                            if y % 8 == 0 {
                                s.text[y as usize / 8] = if (v[3]..=v[5]).contains(&from) { text[from as usize / 8].clone() } else { vec![b' '; s.w / 8] };
                            }
                        }
                    }
                    60 => s.letters(&text),
                    _ => {}
                }
            }
            (INTUI, 198) => {
                let n = a(0);
                assert_eq!((self.bus.w16(n + 14), self.workbench), (15, None));
                (r, self.menus) = (SCREEN, 0);
                self.new_screen(self.bus.w16(n + 4), self.bus.w16(n + 6));
            }
            (INTUI, 510) => {
                let (w, h, _) = self.workbench.unwrap();
                r = SCREEN + 0x100;
                self.bus.set16(r + 12, w);
                self.bus.set16(r + 14, h);
            }
            (INTUI, 516) => {}
            (INTUI, 612) => {
                let (mut w, mut h, _) = self.workbench.unwrap();
                let (mut t, mut like, mut depth) = (a(1), false, self.workbench.unwrap().2);
                while self.bus.long(t) != 0 {
                    let v = self.bus.long(t + 4);
                    match self.bus.long(t) - 0x80000020 {
                        3 => w = v as u16,
                        4 => h = v as u16,
                        5 => depth = v,
                        18 => assert_eq!(v, 0x29000),
                        39 => like = v != 0,
                        8 | 11 | 26 => assert_ne!(v, 0),
                        x => panic!("unknown tag {x}"),
                    }
                    t += 8;
                }
                if like {
                    depth = self.workbench.unwrap().2; // whatever SA_Depth says
                }
                assert!(depth >= 3);
                r = SCREEN;
                self.new_screen(w, h);
            }
            (INTUI, 204) => {
                let s = self.bus.system.as_ref().unwrap();
                assert_eq!((self.bus.long(a(0) + 10), self.bus.long(a(0) + 30)), (0x508, SCREEN));
                assert_eq!((self.bus.w16(a(0) + 2) as usize, self.bus.w16(a(0) + 6) as usize), (BAR, s.h - BAR));
                self.bus.put(WINDOW + 86, WINDOW + 200);
                self.bus.put(WINDOW + 50, WINDOW + 0x100);
                self.bus.put(WINDOW + 12, 0);
                r = WINDOW;
            }
            (INTUI, 72) => {
                assert_eq!((a(0), self.unreplied, self.menus), (WINDOW, 0, 0));
                self.bus.put(WINDOW + 86, 0);
                self.messages.clear();
            }
            (INTUI, 66) => {
                assert_eq!((a(0), self.bus.long(WINDOW + 86)), (SCREEN, 0));
                self.bus.system = None;
            }
            (INTUI, 246) => self.behind = true,
            (INTUI, 264) => {
                self.menus = a(1);
                r = 1;
            }
            (INTUI, 54) => self.menus = 0,
            (INTUI, 144) => r = self.item(d(0)).0,
            (INTUI, 390) => {}
            (EXEC, 372) => {
                assert_eq!(a(0), WINDOW + 200);
                r = self.messages.pop_front().unwrap_or(0);
                self.unreplied += (r != 0) as u32;
            }
            (EXEC, 378) => self.unreplied -= 1,
            (DEV, 48) => {
                let (c, q) = (self.bus.w16(a(0) + 6), self.bus.w16(a(0) + 8));
                let ch = key_char(c, q);
                self.bus.ram[a(1) as usize] = ch;
                r = (ch != 0) as u32;
            }
            (DOS, 30) => {
                let n = self.cstr(d(1));
                if n == "NIL:" {
                    self.files.entry("nil:".into()).or_default();
                }
                let write = d(2) == 1006;
                let key = self.file(&n);
                let full = self.full(&n);
                let place = self.is_dir(&full[..full.rfind(['/', ':']).unwrap() + 1]);
                if write && place || key.is_some() {
                    let key = key.unwrap_or(n);
                    if write {
                        self.files.insert(key.clone(), vec![]);
                    }
                    self.next_handle += 1;
                    r = self.next_handle;
                    self.open.insert(r, (key, 0));
                }
            }
            (DOS, 36) => {
                assert!(self.open.remove(&d(1)).is_some(), "Close of a file that is not open");
            }
            (DOS, 222) => {
                assert!(!self.bus.owned);
                self.commands.push(self.cstr(d(1)));
                r = 1;
            }
            (DOS, 42) => {
                let (h, to, n) = (d(1), d(2) as usize, d(3) as usize);
                let (name, pos) = self.open.get_mut(&h).expect("Read: bad handle");
                let part = &self.files[name][*pos..];
                let n = n.min(part.len());
                self.bus.ram[to..to + n].copy_from_slice(&part[..n]);
                *pos += n;
                r = n as u32;
            }
            (DOS, 48) => {
                let (h, from, n) = (d(1), d(2) as usize, d(3) as usize);
                let data = self.bus.ram[from..from + n].to_vec();
                if h == 1 {
                    self.output.extend(data.iter().map(|c| *c as char));
                } else {
                    let name = self.open[&h].0.clone();
                    let pos = self.open[&h].1;
                    let n = n.min(self.disk_full.saturating_sub(pos));
                    let data = &data[..n];
                    r = n as u32;
                    let f = self.files.get_mut(&name).unwrap();
                    f.resize(f.len().max(pos + n), 0);
                    f[pos..pos + n].copy_from_slice(data);
                    self.open.get_mut(&h).unwrap().1 += n;
                }
                if h == 1 {
                    r = n as u32;
                }
            }
            (DOS, 66) => {
                let (h, to, mode) = (d(1), d(2) as i32, d(3) as i32);
                let len = self.files[&self.open[&h].0].len() as i32;
                let pos = &mut self.open.get_mut(&h).expect("Seek: bad handle").1;
                let new = to + [0, *pos as i32, len][(mode + 1) as usize];
                r = -1i32 as u32;
                if (0..=len).contains(&new) {
                    r = *pos as u32;
                    *pos = new as usize;
                }
            }
            (DOS, 60) => r = 1,
            (DOS, 72) => {
                let n = self.cstr(d(1));
                r = self.file(&n).and_then(|k| self.files.remove(&k)).is_some() as u32;
            }
            (DOS, 78) => {
                let (x, y) = (self.cstr(d(1)), self.cstr(d(2)));
                if let Some(v) = self.file(&x).and_then(|k| self.files.remove(&k)) {
                    self.files.insert(y, v);
                    r = 1;
                }
            }
            (DOS, 84) => {
                let n = self.cstr(d(1));
                let mut f = self.full(&n);
                if self.file(&n).is_some() {
                    r = self.lock(f);
                } else {
                    if !f.ends_with([':', '/']) {
                        f.push('/');
                    }
                    if self.is_dir(&f) {
                        r = self.lock(f);
                    }
                }
            }
            (DOS, 90) => {
                if d(1) != 0 {
                    assert!(self.locks.remove(&d(1)).is_some(), "UnLock of something else");
                }
            }
            (DOS, 120) => {
                let n = self.cstr(d(1));
                let f = self.full(&n) + "/";
                let parent = f[..f[..f.len() - 1].rfind(['/', ':']).unwrap() + 1].to_string();
                if !self.is_dir(&f) && self.file(&n).is_none() && self.is_dir(&parent) {
                    self.dirs.push(n + "/");
                    r = self.lock(f);
                }
            }
            (DOS, 210) => {
                let p = self.locks[&d(1)].trim_end_matches('/').to_string();
                if !p.ends_with(':') {
                    r = self.lock(p[..p.rfind(['/', ':']).unwrap() + 1].to_string());
                }
            }
            (DOS, 102 | 108) => {
                let (lock, fib) = (d(1), d(2));
                assert_eq!(fib % 4, 0);
                let path = self.locks[&lock].clone();
                let n = if off == 108 {
                    self.dir.pop()
                } else {
                    self.dir = if path.ends_with([':', '/']) { self.list(&path) } else { vec![] };
                    self.dir.reverse();
                    let end = path.trim_end_matches([':', '/']);
                    let name = &end[end.rfind(['/', ':']).map_or(0, |i| i + 1)..];
                    Some(format!("{name}{}", if path.ends_with([':', '/']) { "/" } else { "" }))
                };
                if let Some(n) = n {
                    let name = n.trim_end_matches('/');
                    self.bus.put(fib + 4, if n.ends_with('/') { 2 } else { -3i32 as u32 });
                    self.bus.ram[fib as usize + 8..][..name.len()].copy_from_slice(name.as_bytes());
                    self.bus.ram[fib as usize + 8 + name.len()] = 0;
                    let full = if off == 108 { path + name } else { path };
                    let size = self.file(&full).map_or(0, |k| self.files[&k].len()) as u32;
                    self.bus.put(fib + 124, size);
                    r = 1;
                }
            }
            (DOS, 150) => {
                let n = self.cstr(d(1));
                if let Some(x) = self.file(&n).map(|k| self.files[&k].clone()) {
                    r = self.load(&x).map_or(0, |a| (a - 4) / 4);
                }
            }
            (DOS, 156) => self.unload(d(1) * 4 + 4),
            _ => panic!("library call {base:x} -{off} is not emulated"),
        }
        self.cpu.set_d(0, r);
        // the calls may change these
        self.cpu.set_d(1, 0xdeadbeef);
        self.cpu.set_a(0, 0xdeadbeef);
        self.cpu.set_a(1, 0xdeadbeef);
    }

    /// Call a routine as an interrupt would.
    fn interrupt(&mut self, pc: u32, a0: u32, a1: u32) {
        let (dar, old, sr) = (self.cpu.dar, self.cpu.pc, self.cpu.get_sr());
        self.cpu.set_a(0, a0);
        self.cpu.set_a(1, a1);
        let sp = self.cpu.sp() - 4;
        self.cpu.set_sp(sp);
        self.bus.put(sp, MAGIC);
        self.cpu.jump(pc);
        self.cpu.invalidate_prefetch();
        while self.cpu.pc != MAGIC {
            self.step();
        }
        for i in (2..8).chain(10..16) {
            assert_eq!(self.cpu.dar[i], dar[i], "an interrupt changed register {i}");
        }
        self.cpu.dar = dar;
        self.cpu.jump(old);
        self.cpu.invalidate_prefetch();
        self.cpu.set_sr(sr);
    }

    fn step(&mut self) {
        let pc = self.cpu.pc;
        for b in [EXEC, DOS, GFX, DEV, INTUI] {
            if (b - 0x800..b).contains(&pc) {
                self.library_call(b, b - pc);
                let sp = self.cpu.sp();
                let back = self.bus.long(sp);
                self.cpu.jump(back);
                self.cpu.invalidate_prefetch();
                self.cpu.set_sp(sp + 4);
                return;
            }
        }
        self.instructions += 1;
        match self.cpu.step(&mut self.bus) {
            StepResult::Ok { .. } => {}
            r => panic!("{r:?} at {pc:x}; wrote {:?}", self.output),
        }
        if let Some(a) = self.bus.wild {
            panic!("access to {a:x} at {pc:x}; output so far: {}", self.output);
        }
    }

    pub fn frame(&mut self) {
        self.frames += 1;
        // the serial register of the keyboard keeps the last code
        if let Some((1, code, ..)) = self.events.front() {
            self.bus.keycode = !(*code as u8).rotate_left(1);
        }
        if self.handler != 0 {
            if let Some((class, code, q, x, y)) = self.events.pop_front() {
                let e = 0x15000;
                self.bus.put(e, 0);
                self.bus.ram[e as usize + 4] = class;
                self.bus.set16(e + 6, code);
                self.bus.set16(e + 8, q);
                self.bus.set16(e + 10, x as u16);
                self.bus.set16(e + 12, y as u16);
                let h = self.handler;
                self.interrupt(self.bus.long(h + 18), e, self.bus.long(h + 14));
            }
        }
        // one at a time, so that no event waits when the program is through with them
        if self.bus.system.is_some() && self.bus.long(WINDOW + 86) != 0 && self.messages.is_empty() {
            if let Some((class, code, q, x, y)) = self.events.pop_front() {
                let (w, h) = self.bus.system.as_ref().map(|s| (s.w, s.h - BAR)).unwrap();
                let mx = (self.bus.w16(WINDOW + 14) as i32 + x as i32 * 2).clamp(0, w as i32 - 1);
                let my = (self.bus.w16(WINDOW + 12) as i32 + y as i32).clamp(0, h as i32 - 1);
                self.bus.set16(WINDOW + 14, mx as u16);
                self.bus.set16(WINDOW + 12, my as u16);
                if class != 2 || code != 0 {
                    let m = MESSAGES + self.frames % 128 * 64;
                    self.bus.put(m + 20, [0, 0x400, 8, 0x100][class as usize]);
                    self.bus.set16(m + 24, code);
                    self.bus.set16(m + 26, q);
                    self.bus.set16(m + 32, mx as u16);
                    self.bus.set16(m + 34, my as u16);
                    self.messages.push_back(m);
                }
            }
        }
        if self.vbl != 0 {
            let v = self.vbl;
            self.interrupt(self.bus.long(v + 18), 0, self.bus.long(v + 14));
        }
    }

    pub fn start(&mut self, exe: &[u8], args: &str) {
        self.devices();
        for b in [INTUI, GFX] {
            self.bus.set16(b + 20, if self.workbench.is_some() { 47 } else { 34 });
        }
        let name = self.name.clone();
        self.bus.ram[CLI as usize + 64] = name.len() as u8;
        self.bus.ram[CLI as usize + 65..][..name.len()].copy_from_slice(name.as_bytes());
        let pc = self.load(exe).expect("not an executable");
        self.start_hunks = self.allocated.len();
        self.cpu.reset(&mut self.bus);
        self.cpu.set_sr(0x2000);
        self.bus.ram[0x13000..][..args.len()].copy_from_slice(args.as_bytes());
        self.cpu.set_a(0, 0x13000);
        self.cpu.set_d(0, args.len() as u32);
        // a small stack like the CLI's
        self.cpu.set_sp(0x11ff0);
        self.bus.put(0x11ff0, MAGIC);
        self.cpu.jump(pc);
        self.cpu.invalidate_prefetch();
    }

    /// Run for some frames, or to the end: then the exit code.
    pub fn run(&mut self, frames: u32) -> Option<u32> {
        for _ in 0..frames {
            for _ in 0..15_000 {
                if self.cpu.pc == MAGIC {
                    return Some(self.cpu.d(0));
                }
                self.step();
            }
            self.frame();
        }
        None
    }

    /// Press and release keys: `a`, `F1`, `C-s` (Ctrl), `S-up` (Shift), `ret`...
    pub fn keys(&mut self, list: &str) {
        for k in list.split_whitespace() {
            let (c, q) = key_code(k);
            self.events.push_back((1, c, q, 0, 0));
            self.events.push_back((1, c | 0x80, q, 0, 0));
        }
    }
    pub fn text(&mut self, s: &str) {
        for c in s.chars() {
            let (c, q) = key_code(&if c == '\n' { "ret".to_string() } else { c.to_string() });
            self.events.push_back((1, c, q, 0, 0));
            self.events.push_back((1, c | 0x80, q, 0, 0));
        }
    }

    pub fn save_png(&self, path: &str) {
        let (w, h, px) = self.bus.render();
        let k = if w == 640 { 2 } else { 1 };
        let mut data = vec![];
        for row in px.chunks(w) {
            for _ in 0..k {
                data.extend(row.iter().flatten());
            }
        }
        if let Some(d) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(d).unwrap();
        }
        let f = std::fs::File::create(path).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), w as u32, (h * k) as u32);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&data).unwrap();
    }
}
