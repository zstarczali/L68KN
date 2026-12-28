//! A small two-pass 68000 assembler (Motorola syntax). It assembles the runtime
//! library and the `asm ... end` blocks.
//!
//! Directives: `equ`, `dc.b/w/l`, `ds.b/w/l`, `even`, and three of its own:
//! `var name,size` (a variable in the small data hunk, used as `name(a4)`),
//! `export name,(params)ret` (a function of the language) and
//! `const NAME,value` (a constant of the language).
use std::collections::HashMap;

pub const HUNK_CODE: u8 = 0;
pub const HUNK_SMALL: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sym {
    Abs(i64),
    Code(i64),
    /// An address in the small data hunk, relocated when used as an address.
    Small(i64),
}

pub struct Export {
    pub name: String,
    pub sig: String,
}

#[derive(Default)]
pub struct Output {
    pub code: Vec<u8>,
    pub relocs: Vec<(u32, u8)>,
    pub syms: HashMap<String, Sym>,
    pub exports: Vec<Export>,
    pub consts: Vec<(String, i64)>,
    pub vars_size: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Rel {
    None,
    Hunk(u8),
}

#[derive(Clone, Debug)]
struct Ea {
    mode: u16,
    reg: u16,
    val: i64,
    rel: Rel,
    idx: u16,
}

impl Ea {
    fn bits(&self) -> u16 {
        self.mode << 3 | self.reg
    }
    fn is_d(&self) -> bool {
        self.mode == 0
    }
    fn is_a(&self) -> bool {
        self.mode == 1
    }
    fn is_imm(&self) -> bool {
        self.mode == 7 && self.reg == 4
    }
}

struct Asm {
    out: Output,
    base: usize,
    pass: u8,
    scope: String,
}

type R<T> = Result<T, String>;

pub fn assemble(src: &str, base: usize, predef: &HashMap<String, Sym>) -> Result<Output, (usize, String)> {
    let mut a = Asm { out: Output { syms: predef.clone(), ..Default::default() }, base, pass: 1, scope: String::new() };
    for pass in 1..=2 {
        a.pass = pass;
        a.out.code.clear();
        a.out.relocs.clear();
        a.out.exports.clear();
        a.out.consts.clear();
        a.out.vars_size = 0;
        a.scope.clear();
        for (n, line) in src.lines().enumerate() {
            a.line(line).map_err(|e| (n + 1, format!("{e} in `{}`", line.trim())))?;
        }
    }
    Ok(a.out)
}

fn strip_comment(s: &str) -> &str {
    let mut q = None;
    for (i, c) in s.char_indices() {
        match q {
            Some(x) if c == x => q = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => q = Some(c),
            None if c == ';' => return &s[..i],
            None => {}
        }
    }
    s
}

fn split_ops(s: &str) -> Vec<String> {
    let mut v = vec![];
    let (mut depth, mut q, mut cur) = (0, None, String::new());
    for c in s.chars() {
        if let Some(x) = q {
            cur.push(c);
            if c == x {
                q = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => q = Some(c),
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                v.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

fn reg(s: &str) -> Option<(u16, u16)> {
    let s = s.to_ascii_lowercase();
    if s == "sp" {
        return Some((1, 7));
    }
    let b = s.as_bytes();
    if b.len() == 2 && (b'0'..=b'7').contains(&b[1]) {
        match b[0] {
            b'd' => return Some((0, (b[1] - b'0') as u16)),
            b'a' => return Some((1, (b[1] - b'0') as u16)),
            _ => {}
        }
    }
    None
}

fn cond(s: &str) -> Option<u16> {
    Some(match s {
        "t" => 0,
        "f" => 1,
        "hi" => 2,
        "ls" => 3,
        "cc" | "hs" => 4,
        "cs" | "lo" => 5,
        "ne" => 6,
        "eq" => 7,
        "vc" => 8,
        "vs" => 9,
        "pl" => 10,
        "mi" => 11,
        "ge" => 12,
        "lt" => 13,
        "gt" => 14,
        "le" => 15,
        _ => return None,
    })
}

impl Asm {
    fn pc(&self) -> i64 {
        (self.base + self.out.code.len()) as i64
    }
    fn w(&mut self, v: u16) {
        self.out.code.extend_from_slice(&v.to_be_bytes());
    }
    fn long(&mut self, v: i64, rel: Rel) {
        if let Rel::Hunk(h) = rel {
            self.out.relocs.push((self.pc() as u32, h));
        }
        self.out.code.extend_from_slice(&(v as u32).to_be_bytes());
    }

    fn full(&self, name: &str) -> String {
        if name.starts_with('.') { format!("{}{}", self.scope, name) } else { name.to_string() }
    }

    fn define(&mut self, name: &str, v: Sym) -> R<()> {
        if !name.starts_with('.') && matches!(v, Sym::Code(_)) {
            self.scope = name.to_string();
        }
        let key = self.full(name);
        if self.pass == 1 {
            if self.out.syms.insert(key, v).is_some() {
                return Err(format!("`{name}` is already defined"));
            }
        } else if self.out.syms.get(&key) != Some(&v) {
            return Err(format!("phase error at `{name}`"));
        }
        Ok(())
    }

    // ---- expressions ----
    fn expr(&self, s: &str) -> R<(i64, Rel)> {
        let b: Vec<char> = s.chars().collect();
        let mut p = 0;
        let v = self.sum(&b, &mut p)?;
        if p != b.len() {
            return Err(format!("bad expression `{s}`"));
        }
        Ok(v)
    }
    fn sum(&self, b: &[char], p: &mut usize) -> R<(i64, Rel)> {
        let mut l = self.product(b, p)?;
        while *p < b.len() {
            let c = b[*p];
            if !"+-|&".contains(c) {
                break;
            }
            *p += 1;
            let r = self.product(b, p)?;
            l = match c {
                '+' => (l.0 + r.0, if l.1 == Rel::None { r.1 } else { l.1 }),
                '-' if r.1 != Rel::None => (l.0 - r.0, Rel::None),
                '-' => (l.0 - r.0, l.1),
                '|' => (l.0 | r.0, Rel::None),
                _ => (l.0 & r.0, Rel::None),
            };
        }
        Ok(l)
    }
    fn product(&self, b: &[char], p: &mut usize) -> R<(i64, Rel)> {
        let mut l = self.atom(b, p)?;
        while *p < b.len() {
            let c = b[*p];
            if c == '*' || c == '/' {
                *p += 1;
                let r = self.atom(b, p)?;
                l = (if c == '*' { l.0 * r.0 } else { l.0 / r.0.max(1) }, Rel::None);
            } else if c == '<' && b.get(*p + 1) == Some(&'<') {
                *p += 2;
                let r = self.atom(b, p)?;
                l = (l.0 << r.0, Rel::None);
            } else {
                break;
            }
        }
        Ok(l)
    }
    fn atom(&self, b: &[char], p: &mut usize) -> R<(i64, Rel)> {
        let bad = || "bad expression".to_string();
        let c = *b.get(*p).ok_or_else(bad)?;
        let start = *p;
        if c == '-' {
            *p += 1;
            return Ok((-self.atom(b, p)?.0, Rel::None));
        }
        if c == '~' {
            *p += 1;
            return Ok((!self.atom(b, p)?.0, Rel::None));
        }
        if c == '(' {
            *p += 1;
            let v = self.sum(b, p)?;
            if b.get(*p) != Some(&')') {
                return Err(bad());
            }
            *p += 1;
            return Ok(v);
        }
        if c == '\'' {
            let mut v = 0i64;
            *p += 1;
            while *p < b.len() && b[*p] != '\'' {
                v = v << 8 | b[*p] as i64;
                *p += 1;
            }
            *p += 1;
            return Ok((v, Rel::None));
        }
        if c == '$' || c == '%' || c.is_ascii_digit() {
            let radix = match c {
                '$' => 16,
                '%' => 2,
                _ => 10,
            };
            if radix != 10 {
                *p += 1;
            }
            let s = *p;
            while *p < b.len() && b[*p].is_digit(radix) {
                *p += 1;
            }
            let t: String = b[s..*p].iter().collect();
            return i64::from_str_radix(&t, radix).map(|v| (v, Rel::None)).map_err(|_| bad());
        }
        while *p < b.len() && (b[*p].is_ascii_alphanumeric() || b[*p] == '_' || (b[*p] == '.' && *p == start)) {
            *p += 1;
        }
        let name: String = b[start..*p].iter().collect();
        if name.is_empty() {
            return Err(bad());
        }
        match self.out.syms.get(&self.full(&name)) {
            Some(Sym::Abs(v)) => Ok((*v, Rel::None)),
            Some(Sym::Code(v)) => Ok((*v, Rel::Hunk(HUNK_CODE))),
            Some(Sym::Small(v)) => Ok((*v, Rel::Hunk(HUNK_SMALL))),
            None if self.pass == 1 => Ok((0, Rel::Hunk(HUNK_CODE))),
            None => Err(format!("unknown name `{name}`")),
        }
    }

    // ---- operands ----
    fn ea(&self, s: &str) -> R<Ea> {
        let mk = |mode, reg, val, rel, idx| Ok(Ea { mode, reg, val, rel, idx });
        if let Some((m, r)) = reg(s) {
            return mk(m, r, 0, Rel::None, 0);
        }
        if let Some(x) = s.strip_prefix('#') {
            let (v, r) = self.expr(x)?;
            return mk(7, 4, v, r, 0);
        }
        if let Some(x) = s.strip_prefix("-(").and_then(|x| x.strip_suffix(')')) {
            if let Some((1, r)) = reg(x) {
                return mk(4, r, 0, Rel::None, 0);
            }
        }
        if let Some(x) = s.strip_prefix('(').and_then(|x| x.strip_suffix(")+")) {
            if let Some((1, r)) = reg(x) {
                return mk(3, r, 0, Rel::None, 0);
            }
        }
        if s.ends_with(')') {
            // the last group of parentheses
            let mut depth = 0;
            let mut open = 0;
            for (i, c) in s.char_indices().rev() {
                if c == ')' {
                    depth += 1
                } else if c == '(' {
                    depth -= 1;
                    if depth == 0 {
                        open = i;
                        break;
                    }
                }
            }
            let disp = s[..open].trim();
            let parts: Vec<&str> = s[open + 1..s.len() - 1].split(',').map(str::trim).collect();
            let base = parts[0].to_ascii_lowercase();
            let b = reg(&base);
            if base == "pc" || matches!(b, Some((1, _))) {
                let (v, rel) = if disp.is_empty() { (0, Rel::None) } else { self.expr(disp)? };
                let mut idx = 0;
                if parts.len() == 2 {
                    let (n, sz) = parts[1].split_once('.').unwrap_or((parts[1], "w"));
                    let (m, r) = reg(n).ok_or("bad index register")?;
                    idx = m << 15 | r << 12 | if sz.eq_ignore_ascii_case("l") { 0x800 } else { 0 };
                }
                return match (b, parts.len()) {
                    (None, 1) => mk(7, 2, v, rel, 0),
                    (None, _) => mk(7, 3, v, rel, idx),
                    (Some((_, r)), 1) if disp.is_empty() => mk(2, r, 0, Rel::None, 0),
                    (Some((_, r)), 1) => mk(5, r, v, Rel::None, 0),
                    (Some((_, r)), _) => mk(6, r, v, Rel::None, idx),
                };
            }
        }
        let l = s.to_ascii_lowercase();
        if l.ends_with(".w") {
            let (v, r) = self.expr(&s[..s.len() - 2])?;
            return mk(7, 0, v, r, 0);
        }
        let t = if l.ends_with(".l") { &s[..s.len() - 2] } else { s };
        let (v, r) = self.expr(t)?;
        mk(7, 1, v, r, 0)
    }

    /// Write the extension words of an operand. `size`: 0 byte, 1 word, 2 long.
    fn ext(&mut self, e: &Ea, size: u16) -> R<()> {
        let range = |v: i64, lo: i64, hi: i64, pass: u8| {
            if pass == 2 && !(lo..=hi).contains(&v) { Err(format!("value {v} out of range")) } else { Ok(()) }
        };
        match (e.mode, e.reg) {
            (5, _) => {
                range(e.val, -32768, 32767, self.pass)?;
                self.w(e.val as u16)
            }
            (6, _) => {
                range(e.val, -128, 127, self.pass)?;
                self.w(e.idx | (e.val as u16 & 255))
            }
            (7, 0) => self.w(e.val as u16),
            (7, 1) => self.long(e.val, e.rel),
            (7, 2) => {
                let d = e.val - self.pc();
                range(d, -32768, 32767, self.pass)?;
                self.w(d as u16)
            }
            (7, 3) => {
                let d = e.val - self.pc();
                range(d, -128, 127, self.pass)?;
                self.w(e.idx | (d as u16 & 255))
            }
            (7, 4) => match size {
                0 => {
                    range(e.val, -128, 255, self.pass)?;
                    self.w(e.val as u16 & 255)
                }
                1 => {
                    range(e.val, -32768, 65535, self.pass)?;
                    self.w(e.val as u16)
                }
                _ => self.long(e.val, e.rel),
            },
            _ => {}
        }
        Ok(())
    }

    fn reglist(&self, s: &str) -> R<u16> {
        let mut m = 0u16;
        for part in s.split('/') {
            let n = |x: &str| reg(x).map(|(m, r)| m * 8 + r).ok_or(format!("bad register list `{s}`"));
            match part.split_once('-') {
                Some((a, b)) => (n(a)?..=n(b)?).for_each(|i| m |= 1 << i),
                None => m |= 1 << n(part)?,
            }
        }
        Ok(m)
    }

    fn line(&mut self, line: &str) -> R<()> {
        let s = strip_comment(line);
        if s.trim().is_empty() || s.starts_with('*') {
            return Ok(());
        }
        let mut rest = s;
        let first = s.split_whitespace().next().unwrap();
        if !s.starts_with([' ', '\t']) || first.ends_with(':') {
            let name = first.trim_end_matches(':');
            rest = s.trim_start()[first.len()..].trim_start();
            let mut it = rest.splitn(2, char::is_whitespace);
            if it.next() == Some("equ") {
                let v = self.expr(it.next().unwrap_or("").trim())?.0;
                return self.define(name, Sym::Abs(v));
            }
            self.define(name, Sym::Code(self.pc()))?;
        }
        let rest = rest.trim();
        if rest.is_empty() {
            return Ok(());
        }
        let (op, args) = match rest.split_once(char::is_whitespace) {
            Some((a, b)) => (a.to_ascii_lowercase(), b.trim()),
            None => (rest.to_ascii_lowercase(), ""),
        };
        self.instr(&op, args)
    }

    fn instr(&mut self, op: &str, args: &str) -> R<()> {
        let (m, sz) = op.split_once('.').unwrap_or((op, ""));
        let size: u16 = match sz {
            "b" => 0,
            "l" => 2,
            _ => 1,
        };
        let ops = split_ops(args);
        let sbits = size << 6;
        match m {
            "var" => {
                let n = self.expr(&ops[1])?.0 as u32;
                let al = if n >= 4 { 3 } else if n > 1 { 1 } else { 0 };
                let at = (self.out.vars_size + al) & !al;
                self.out.vars_size = at + n;
                return self.define(&ops[0], Sym::Abs(at as i64));
            }
            "export" => {
                self.out.exports.push(Export { name: ops[0].clone(), sig: ops[1].clone() });
                return Ok(());
            }
            "const" => {
                let v = self.expr(&ops[1])?.0;
                self.out.consts.push((ops[0].clone(), v));
                return Ok(());
            }
            "even" => {
                if self.out.code.len() % 2 == 1 {
                    self.out.code.push(0);
                }
                return Ok(());
            }
            "ds" => {
                let n = self.expr(&ops[0])?.0 as usize * [1, 2, 4][size as usize];
                self.out.code.resize(self.out.code.len() + n, 0);
                return Ok(());
            }
            "dc" => {
                for o in &ops {
                    if let Some(t) = o.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
                        self.out.code.extend_from_slice(t.as_bytes());
                        continue;
                    }
                    let (v, r) = self.expr(o)?;
                    match size {
                        0 => self.out.code.push(v as u8),
                        1 => self.w(v as u16),
                        _ => self.long(v, r),
                    }
                }
                return Ok(());
            }
            _ => {}
        }
        if self.out.code.len() % 2 == 1 {
            return Err("odd address".into());
        }
        let fixed = match m {
            "nop" => 0x4E71,
            "rts" => 0x4E75,
            "rte" => 0x4E73,
            "rtr" => 0x4E77,
            "illegal" => 0x4AFC,
            "reset" => 0x4E70,
            _ => 0,
        };
        if fixed != 0 {
            self.w(fixed);
            return Ok(());
        }
        // branches
        let bcc = match m {
            "bra" => Some(0),
            "bsr" => Some(1),
            _ => m.strip_prefix('b').and_then(cond).filter(|c| *c > 1),
        };
        if let Some(c) = bcc {
            let (t, _) = self.expr(ops.first().ok_or("missing target")?)?;
            let d = t - (self.pc() + 2);
            if sz == "s" {
                if self.pass == 2 && (d == 0 || !(-128..=127).contains(&d)) {
                    return Err(format!("short branch out of range ({d})"));
                }
                self.w(0x6000 | c << 8 | (d as u16 & 255));
            } else {
                if self.pass == 2 && !(-32768..=32767).contains(&d) {
                    return Err("branch out of range".into());
                }
                self.w(0x6000 | c << 8);
                self.w(d as u16);
            }
            return Ok(());
        }
        if m.starts_with("db") {
            let c = if m == "dbra" { 1 } else { cond(&m[2..]).ok_or("unknown instruction")? };
            let r = reg(&ops[0]).filter(|r| r.0 == 0).ok_or("a data register is expected")?.1;
            let (t, _) = self.expr(ops.get(1).ok_or("missing target")?)?;
            self.w(0x50C8 | c << 8 | r);
            let d = t - self.pc();
            self.w(d as u16);
            return Ok(());
        }
        if m == "movem" {
            let sb = if size == 2 { 0x40 } else { 0 };
            let is_list = |s: &str| s.split(['/', '-']).all(|x| reg(x).is_some());
            if is_list(&ops[0]) {
                let mut l = self.reglist(&ops[0])?;
                let e = self.ea(&ops[1])?;
                if e.mode == 4 {
                    l = l.reverse_bits();
                }
                self.w(0x4880 | sb | e.bits());
                self.w(l);
                return self.ext(&e, size);
            }
            let l = self.reglist(&ops[1])?;
            let e = self.ea(&ops[0])?;
            self.w(0x4C80 | sb | e.bits());
            self.w(l);
            return self.ext(&e, size);
        }
        // `move sr/ccr`
        if m == "move" && ops.len() == 2 {
            let (a, b) = (ops[0].to_ascii_lowercase(), ops[1].to_ascii_lowercase());
            if a == "sr" {
                let e = self.ea(&ops[1])?;
                self.w(0x40C0 | e.bits());
                return self.ext(&e, 1);
            }
            if b == "sr" || b == "ccr" {
                let e = self.ea(&ops[0])?;
                self.w(if b == "sr" { 0x46C0 } else { 0x44C0 } | e.bits());
                return self.ext(&e, 1);
            }
        }
        let mut e = vec![];
        for o in &ops {
            e.push(self.ea(o)?);
        }
        let need = |n: usize| if e.len() == n { Ok(()) } else { Err("wrong number of operands".to_string()) };
        let unknown = || Err(format!("unknown instruction or operands `{op}`"));
        // one operand
        let one = match m {
            "clr" => 0x4200 | sbits,
            "neg" => 0x4400 | sbits,
            "negx" => 0x4000 | sbits,
            "not" => 0x4600 | sbits,
            "tst" => 0x4A00 | sbits,
            "jmp" => 0x4EC0,
            "jsr" => 0x4E80,
            "pea" => 0x4840,
            "tas" => 0x4AC0,
            _ => m.strip_prefix('s').filter(|_| m != "sub").and_then(cond).map_or(0, |c| 0x50C0 | c << 8),
        };
        if one != 0 && e.len() == 1 {
            self.w(one | e[0].bits());
            return self.ext(&e[0], size);
        }
        match m {
            "swap" => {
                need(1)?;
                self.w(0x4840 | e[0].reg)
            }
            "ext" => {
                need(1)?;
                self.w(if size == 2 { 0x48C0 } else { 0x4880 } | e[0].reg)
            }
            "unlk" => {
                need(1)?;
                self.w(0x4E58 | e[0].reg)
            }
            "trap" => {
                need(1)?;
                self.w(0x4E40 | e[0].val as u16 & 15)
            }
            "link" => {
                need(2)?;
                self.w(0x4E50 | e[0].reg);
                self.w(e[1].val as u16)
            }
            "exg" => {
                need(2)?;
                let (a, b) = (&e[0], &e[1]);
                self.w(match (a.is_a(), b.is_a()) {
                    (false, false) => 0xC140 | a.reg << 9 | b.reg,
                    (true, true) => 0xC148 | a.reg << 9 | b.reg,
                    (false, true) => 0xC188 | a.reg << 9 | b.reg,
                    (true, false) => 0xC188 | b.reg << 9 | a.reg,
                })
            }
            "moveq" => {
                need(2)?;
                if self.pass == 2 && !(-128..=127).contains(&e[0].val) {
                    return Err("moveq value out of range".into());
                }
                self.w(0x7000 | e[1].reg << 9 | (e[0].val as u16 & 255))
            }
            "move" | "movea" => {
                need(2)?;
                let sb = [0x1000, 0x3000, 0x2000][size as usize];
                self.w(sb | e[1].reg << 9 | e[1].mode << 6 | e[0].bits());
                self.ext(&e[0], size)?;
                self.ext(&e[1], size)?;
            }
            "lea" => {
                need(2)?;
                self.w(0x41C0 | e[1].reg << 9 | e[0].bits());
                self.ext(&e[0], 2)?;
            }
            "addq" | "subq" => {
                need(2)?;
                if self.pass == 2 && !(1..=8).contains(&e[0].val) {
                    return Err("value out of range".into());
                }
                let d = if m == "subq" { 0x100 } else { 0 };
                self.w(0x5000 | (e[0].val as u16 & 7) << 9 | d | sbits | e[1].bits());
                self.ext(&e[1], size)?;
            }
            "add" | "sub" | "adda" | "suba" | "cmp" | "cmpa" | "and" | "or" | "eor" | "addi" | "subi" | "cmpi" | "andi" | "ori"
            | "eori" => {
                need(2)?;
                let k = m.trim_end_matches(['a', 'i']);
                let (b, im) = match k {
                    "add" => (0xD000, 0x0600),
                    "sub" => (0x9000, 0x0400),
                    "cmp" => (0xB000, 0x0C00),
                    "and" => (0xC000, 0x0200),
                    "or" => (0x8000, 0x0000),
                    _ => (0xB000, 0x0A00),
                };
                if k == "cmp" && e[0].mode == 3 && e[1].mode == 3 {
                    self.w(0xB108 | e[1].reg << 9 | sbits | e[0].reg);
                } else if e[1].is_a() {
                    if !matches!(k, "add" | "sub" | "cmp") {
                        return unknown();
                    }
                    self.w(b | e[1].reg << 9 | if size == 2 { 0x1C0 } else { 0xC0 } | e[0].bits());
                    self.ext(&e[0], size)?;
                } else if e[0].is_imm() {
                    self.w(im | sbits | e[1].bits());
                    self.ext(&e[0], size)?;
                    self.ext(&e[1], size)?;
                } else if e[1].is_d() && k != "eor" {
                    self.w(b | e[1].reg << 9 | sbits | e[0].bits());
                    self.ext(&e[0], size)?;
                } else if e[0].is_d() && k != "cmp" {
                    self.w(b | e[0].reg << 9 | 0x100 | sbits | e[1].bits());
                    self.ext(&e[1], size)?;
                } else {
                    return unknown();
                }
            }
            "addx" | "subx" => {
                need(2)?;
                let b = if m == "addx" { 0xD100 } else { 0x9100 };
                let mem = if e[0].mode == 4 { 8 } else { 0 };
                self.w(b | e[1].reg << 9 | sbits | mem | e[0].reg)
            }
            "mulu" | "muls" | "divu" | "divs" => {
                need(2)?;
                let b = match m {
                    "mulu" => 0xC0C0,
                    "muls" => 0xC1C0,
                    "divu" => 0x80C0,
                    _ => 0x81C0,
                };
                if size == 2 {
                    return Err("32-bit multiply/divide needs a 68020".into());
                }
                self.w(b | e[1].reg << 9 | e[0].bits());
                self.ext(&e[0], 1)?;
            }
            "btst" | "bchg" | "bclr" | "bset" => {
                need(2)?;
                let t = match m {
                    "btst" => 0,
                    "bchg" => 0x40,
                    "bclr" => 0x80,
                    _ => 0xC0,
                };
                if e[0].is_imm() {
                    self.w(0x0800 | t | e[1].bits());
                    self.w(e[0].val as u16);
                } else {
                    self.w(0x0100 | e[0].reg << 9 | t | e[1].bits());
                }
                self.ext(&e[1], 0)?;
            }
            "asl" | "asr" | "lsl" | "lsr" | "rol" | "ror" | "roxl" | "roxr" => {
                let l = if m.ends_with('l') { 0x100 } else { 0 };
                let t = match &m[..m.len() - 1] {
                    "as" => 0,
                    "ls" => 1,
                    "rox" => 2,
                    _ => 3,
                };
                if e.len() == 1 && !e[0].is_d() {
                    self.w(0xE0C0 | t << 9 | l | e[0].bits());
                    return self.ext(&e[0], 1);
                }
                need(2)?;
                if e[0].is_imm() {
                    if self.pass == 2 && !(1..=8).contains(&e[0].val) {
                        return Err("shift count out of range".into());
                    }
                    self.w(0xE000 | (e[0].val as u16 & 7) << 9 | l | sbits | t << 3 | e[1].reg)
                } else {
                    self.w(0xE020 | e[0].reg << 9 | l | sbits | t << 3 | e[1].reg)
                }
            }
            _ => return unknown(),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> String {
        let o = assemble(s, 0, &HashMap::new()).map_err(|e| e.1).unwrap();
        o.code.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Encodings checked against the M68000 Programmer's Reference Manual.
    #[test]
    fn encodings() {
        for (s, h) in [
            ("moveq #-1,d3", "76ff"),
            ("move.l 4.w,a6", "2c780004"),
            ("move.w d1,8(a5)", "3b410008"),
            ("move.b (a0)+,-(a1)", "1318"),
            ("lea 4(a0,d1.l),a2", "45f01804"),
            ("movem.l d2-d7/a2-a6,-(sp)", "48e73f3e"),
            ("movem.l (sp)+,d2-d7/a2-a6", "4cdf7cfc"),
            ("add.l d1,d0", "d081"),
            ("adda.w #4,a0", "d0fc0004"),
            ("add.l #100000,d0", "0680000186a0"),
            ("cmp.w (a0),d2", "b450"),
            ("eor.b d3,d4", "b704"),
            ("asr.l #8,d0", "e080"),
            ("lsl.w d1,d2", "e36a"),
            ("ror.w #1,d0", "e258"),
            ("btst #6,$bfe001", "0839000600bfe001"),
            ("divs #10,d0", "81fc000a"),
            ("link a5,#-8", "4e55fff8"),
            ("swap d2", "4842"),
            ("seq d0", "57c0"),
            ("subq.l #1,a0", "5388"),
            ("jsr -552(a6)", "4eaefdd8"),
            ("exg d0,a1", "c189"),
        ] {
            assert_eq!(hex(&format!(" {s}")), h, "{s}");
        }
        assert_eq!(hex("a: nop\n dbra d0,a\n bra.s a"), "4e7151c8fffc60f8");
    }

    #[test]
    fn errors() {
        assert!(assemble(" move.q d0,d1\n foo d0", 0, &HashMap::new()).is_err());
        assert!(assemble(" bra nowhere", 0, &HashMap::new()).is_err());
    }
}
