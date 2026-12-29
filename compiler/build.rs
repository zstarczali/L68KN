//! Translates the compiler, written in L68KN (`selfhost/`), to Rust.
//!
//! The subset it understands: `const` numbers, `long` / `bool` / `string`
//! variables, one-dimensional global arrays of numbers, functions (string
//! parameters are read only), if / while / for / repeat / break / return.
//! Every number is an `i32`; arrays wrap on store, as on the Amiga.
use std::collections::HashMap;
use std::{env, fs, path::Path};

#[derive(Clone, PartialEq, Debug)]
enum T {
    Int(i64),
    Str(String),
    Name(String),
    Op(String),
    Eof,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ty {
    Long,
    Bool,
    Text,
    Void,
}

struct Tr {
    t: Vec<(T, usize)>,
    p: usize,
    consts: HashMap<String, i64>,
    globals: HashMap<String, Ty>,
    arrays: HashMap<String, &'static str>,
    funcs: HashMap<String, (Vec<Ty>, Ty)>,
    locals: Vec<HashMap<String, Ty>>,
    out: String,
}

fn lex(s: &str) -> Vec<(T, usize)> {
    let b: Vec<char> = s.chars().collect();
    let (mut i, mut line, mut v) = (0, 1, vec![]);
    let esc = |c: char| match c {
        'n' => '\n',
        't' => '\t',
        '0' => '\0',
        c => c,
    };
    while i < b.len() {
        let c = b[i];
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '-' && b.get(i + 1) == Some(&'-') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c.is_ascii_digit() {
            let st = i;
            while i < b.len() && b[i].is_ascii_alphanumeric() {
                i += 1;
            }
            let w: String = b[st..i].iter().collect();
            let n = match w.strip_prefix("0x") {
                Some(h) => i64::from_str_radix(h, 16),
                None => w.parse(),
            };
            v.push((T::Int(n.unwrap_or_else(|_| panic!("line {line}: bad number {w}"))), line));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let st = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            v.push((T::Name(b[st..i].iter().collect()), line));
        } else if c == '\'' {
            i += 1;
            let mut x = b[i];
            if x == '\\' {
                i += 1;
                x = esc(b[i]);
            }
            i += 2;
            v.push((T::Int(x as i64), line));
        } else if c == '"' {
            i += 1;
            let mut t = String::new();
            while b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                    t.push(esc(b[i]));
                } else {
                    t.push(b[i]);
                }
                i += 1;
            }
            i += 1;
            v.push((T::Str(t), line));
        } else {
            let two: String = b[i..(i + 2).min(b.len())].iter().collect();
            if ["==", "~=", "<=", ">=", "<<", ">>", "..", "+=", "-=", "*=", "/=", "->"].contains(&two.as_str()) {
                v.push((T::Op(two), line));
                i += 2;
            } else {
                v.push((T::Op(c.to_string()), line));
                i += 1;
            }
        }
    }
    v.push((T::Eof, line));
    v
}

fn prec(op: &T) -> u8 {
    match op {
        T::Name(n) if n == "or" => 1,
        T::Name(n) if n == "and" => 2,
        T::Op(o) => match o.as_str() {
            "==" | "~=" | "<" | ">" | "<=" | ">=" => 3,
            "|" => 4,
            "~" => 5,
            "&" => 6,
            "<<" | ">>" => 7,
            ".." => 8,
            "+" | "-" => 9,
            "*" | "/" | "%" => 10,
            _ => 0,
        },
        _ => 0,
    }
}

impl Tr {
    fn fail(&self, m: &str) -> ! {
        panic!("line {} of compiler + asm68k + convert.l68kn: {m} (at {:?})", self.t[self.p].1, self.t[self.p].0)
    }
    fn is(&self, s: &str) -> bool {
        matches!(&self.t[self.p].0, T::Name(n) | T::Op(n) if n == s)
    }
    fn acc(&mut self, s: &str) -> bool {
        let y = self.is(s);
        if y {
            self.p += 1;
        }
        y
    }
    fn exp(&mut self, s: &str) {
        if !self.acc(s) {
            self.fail(&format!("`{s}` expected"))
        }
    }
    fn name(&mut self) -> String {
        match self.t[self.p].0.clone() {
            T::Name(n) => {
                self.p += 1;
                n
            }
            _ => self.fail("name expected"),
        }
    }
    fn ty(&mut self) -> Option<Ty> {
        let t = if self.is("long") {
            Ty::Long
        } else if self.is("bool") {
            Ty::Bool
        } else if self.is("string") {
            Ty::Text
        } else {
            return None;
        };
        self.p += 1;
        Some(t)
    }

    fn expr(&mut self, least: u8) -> (String, Ty) {
        let (mut a, mut t) = self.unary();
        loop {
            let op = self.t[self.p].0.clone();
            let p = prec(&op);
            if p < least || p == 0 {
                return (a, t);
            }
            self.p += 1;
            let (b, _) = self.expr(p + 1);
            let o = match &op {
                T::Name(n) if n == "or" => "||",
                T::Name(_) => "&&",
                T::Op(o) if o == "~=" => "!=",
                T::Op(o) if o == "~" => "^",
                T::Op(o) => o.as_str(),
                _ => "",
            };
            if o == ".." {
                a = format!("format!(\"{{}}{{}}\", {a}, {b})");
                t = Ty::Text;
            } else {
                a = format!("({a} {o} {b})");
                if p <= 3 {
                    t = Ty::Bool;
                }
            }
        }
    }

    fn unary(&mut self) -> (String, Ty) {
        if self.acc("-") {
            return (format!("(-{})", self.unary().0), Ty::Long);
        }
        if self.acc("~") {
            return (format!("(!{})", self.unary().0), Ty::Long);
        }
        if self.acc("not") {
            return (format!("(!{})", self.unary().0), Ty::Bool);
        }
        match self.t[self.p].0.clone() {
            T::Int(v) => {
                self.p += 1;
                (format!("({}i32)", v as i32), Ty::Long)
            }
            T::Str(s) => {
                self.p += 1;
                (format!("{s:?}"), Ty::Text)
            }
            T::Op(o) if o == "(" => {
                self.p += 1;
                let (e, t) = self.expr(1);
                self.exp(")");
                (e, t)
            }
            T::Name(n) => {
                self.p += 1;
                self.named(&n)
            }
            _ => self.fail("value expected"),
        }
    }

    fn named(&mut self, n: &str) -> (String, Ty) {
        if n == "true" || n == "false" {
            return (n.into(), Ty::Bool);
        }
        if n == "len" || n == "asc" {
            self.exp("(");
            let (e, _) = self.expr(1);
            let v = if n == "asc" {
                self.exp(",");
                let i = self.expr(1).0;
                format!("(({e}).as_bytes()[({i}) as usize] as i32)")
            } else {
                format!("(({e}).len() as i32)")
            };
            self.exp(")");
            return (v, Ty::Long);
        }
        if n == "chr" {
            self.exp("(");
            let e = self.expr(1).0;
            self.exp(")");
            return (format!("char::from({e} as u8)"), Ty::Text);
        }
        if let Some(t) = self.locals.iter().rev().find_map(|l| l.get(n)) {
            return (format!("{n}_"), *t);
        }
        if self.is("(") {
            let Some((params, ret)) = self.funcs.get(n).cloned() else { self.fail(&format!("unknown function {n}")) };
            self.p += 1;
            let mut a = vec![];
            while !self.acc(")") {
                let (e, t) = self.expr(1);
                a.push(if t == Ty::Text { format!("&*({e}).to_string()") } else { e });
                self.acc(",");
            }
            if a.len() != params.len() {
                self.fail(&format!("{n}: wrong number of arguments"));
            }
            return (format!("{n}_({})", a.join(", ")), ret);
        }
        if self.arrays.contains_key(n) {
            self.exp("[");
            let i = self.expr(1).0;
            self.exp("]");
            return (format!("(A_{n}[{i} as usize] as i32)"), Ty::Long);
        }
        if self.consts.contains_key(n) {
            return (format!("C_{n}"), Ty::Long);
        }
        match self.globals.get(n) {
            Some(Ty::Text) => (format!("(*&raw const G_{n}).as_str()"), Ty::Text),
            Some(t) => (format!("G_{n}"), *t),
            None => self.fail(&format!("unknown name {n}")),
        }
    }

    fn block(&mut self) {
        self.locals.push(HashMap::new());
        self.out.push_str("{\n");
        while !(self.is("end") || self.is("else") || self.is("elseif") || self.is("until")) {
            self.stmt();
        }
        self.out.push_str("}\n");
        self.locals.pop();
    }

    fn stmt(&mut self) {
        if let Some(t) = self.ty() {
            let n = self.name();
            let v = if self.acc("=") { self.expr(1).0 } else { String::new() };
            let (rt, d) = match t {
                Ty::Bool => ("bool", "false".to_string()),
                Ty::Text => ("String", "String::new()".into()),
                _ => ("i32", "0".into()),
            };
            let v = if v.is_empty() {
                d
            } else if t == Ty::Text {
                format!("({v}).to_string()")
            } else {
                v
            };
            self.out += &format!("let mut {n}_: {rt} = {v};\n");
            self.locals.last_mut().unwrap().insert(n, t);
            return;
        }
        let n = self.name();
        match n.as_str() {
            "if" => {
                let c = self.expr(1).0;
                self.exp("then");
                self.out += &format!("if {c} ");
                self.block();
                loop {
                    if self.acc("elseif") {
                        let c = self.expr(1).0;
                        self.exp("then");
                        self.out += &format!("else if {c} ");
                        self.block();
                    } else if self.acc("else") {
                        self.out += "else ";
                        self.block();
                    } else {
                        self.exp("end");
                        break;
                    }
                }
            }
            "while" => {
                let c = self.expr(1).0;
                self.exp("do");
                self.out += &format!("while {c} ");
                self.block();
                self.exp("end");
            }
            "repeat" => {
                self.out += "loop { ";
                self.block();
                self.exp("until");
                let c = self.expr(1).0;
                self.out += &format!("if {c} {{ break; }} }}\n");
            }
            "for" => {
                let v = self.name();
                self.exp("=");
                let a = self.expr(1).0;
                self.exp(",");
                let b = self.expr(1).0;
                self.exp("do");
                self.out += &format!("for {v}_ in {a}..=({b}) ");
                self.locals.push(HashMap::from([(v, Ty::Long)]));
                self.block();
                self.locals.pop();
                self.exp("end");
            }
            "break" => self.out += "break;\n",
            "return" => {
                if ["end", "else", "elseif", "until"].iter().any(|s| self.is(s)) {
                    self.out += "return;\n";
                } else {
                    let e = self.expr(1).0;
                    self.out += &format!("return {e};\n");
                }
            }
            _ => {
                let start = self.p;
                if self.arrays.contains_key(&n) {
                    let ty = self.arrays[&n];
                    self.exp("[");
                    let i = self.expr(1).0;
                    self.exp("]");
                    self.exp("=");
                    let e = self.expr(1).0;
                    self.out += &format!("{{ let value = {e}; let index = {i} as usize; A_{n}[index] = value as {ty}; }}\n");
                    return;
                }
                if self.is("(") {
                    let c = self.named(&n).0;
                    self.out += &format!("{c};\n");
                    return;
                }
                let (lv, t) = self.named(&n);
                let _ = start;
                for (op, r) in [("=", "="), ("+=", "+="), ("-=", "-=")] {
                    if self.acc(op) {
                        let e = self.expr(1).0;
                        if t == Ty::Text {
                            let lv = if lv.starts_with('(') { format!("G_{n}") } else { lv };
                            self.out += &format!("{lv} = ({e}).to_string();\n");
                        } else {
                            self.out += &format!("{lv} {r} {e};\n");
                        }
                        return;
                    }
                }
                self.fail("statement not understood");
            }
        }
    }

    fn skip_body(&mut self) {
        let mut d = 1;
        while d > 0 {
            if self.is("if") || self.is("while") || self.is("for") {
                d += 1;
            }
            if self.is("end") {
                d -= 1;
            }
            self.p += 1;
        }
    }

    fn params(&mut self) -> (Vec<(String, Ty)>, Ty) {
        self.exp("(");
        let mut v = vec![];
        while !self.acc(")") {
            let t = self.ty().unwrap_or_else(|| self.fail("type expected"));
            v.push((self.name(), t));
            self.acc(",");
        }
        let r = if self.acc("->") { self.ty().unwrap() } else { Ty::Void };
        (v, r)
    }

    fn run(&mut self) {
        // headers, constants, globals
        while self.t[self.p].0 != T::Eof {
            if self.acc("const") {
                let n = self.name();
                self.exp("=");
                let T::Int(v) = self.t[self.p].0 else { self.fail("number expected") };
                self.p += 1;
                self.out += &format!("pub const C_{n}: i32 = {v};\n");
                self.consts.insert(n, v);
            } else if self.acc("function") {
                let n = self.name();
                let (a, r) = self.params();
                self.funcs.insert(n, (a.into_iter().map(|x| x.1).collect(), r));
                self.skip_body();
            } else {
                let tn = self.name();
                let n = self.name();
                if self.acc("[") {
                    let size = match self.t[self.p].0.clone() {
                        T::Int(v) => v,
                        T::Name(c) => self.consts[&c],
                        _ => self.fail("size expected"),
                    };
                    self.p += 1;
                    self.exp("]");
                    let r = match tn.as_str() {
                        "byte" => "u8",
                        "word" => "u16",
                        _ => "i32",
                    };
                    self.out += &format!("pub static mut A_{n}: [{r}; {size}] = [0; {size}];\n");
                    self.arrays.insert(n, r);
                } else {
                    let (r, v, t) = match tn.as_str() {
                        "long" => ("i32", "0", Ty::Long),
                        "bool" => ("bool", "false", Ty::Bool),
                        "string" => ("String", "String::new()", Ty::Text),
                        _ => self.fail("type expected"),
                    };
                    self.out += &format!("pub static mut G_{n}: {r} = {v};\n");
                    self.globals.insert(n, t);
                }
            }
        }
        // functions
        self.p = 0;
        while self.t[self.p].0 != T::Eof {
            if !self.acc("function") {
                self.p += 1;
                continue;
            }
            let n = self.name();
            let (a, r) = self.params();
            let ps: Vec<String> = a
                .iter()
                .map(|(n, t)| match t {
                    Ty::Text => format!("{n}_: &str"),
                    Ty::Bool => format!("mut {n}_: bool"),
                    _ => format!("mut {n}_: i32"),
                })
                .collect();
            let ret = match r {
                Ty::Long => "-> i32",
                Ty::Bool => "-> bool",
                _ => "",
            };
            self.out += &format!("pub unsafe fn {n}_({}) {ret} ", ps.join(", "));
            self.locals = vec![a.into_iter().collect()];
            self.block();
            self.exp("end");
        }
    }
}

fn main() {
    let files = ["compiler", "asm68k", "convert"].map(|f| format!("../selfhost/{f}.l68kn"));
    files.iter().for_each(|f| println!("cargo:rerun-if-changed={f}"));
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../runtime");
    let src = files.map(|f| fs::read_to_string(f).unwrap()).concat();
    let f = |a: &[Ty], r| (a.to_vec(), r);
    use Ty::*;
    let funcs = HashMap::from([
        ("plat_load".to_string(), f(&[Text, Long], Long)),
        ("plat_asset".to_string(), f(&[Long, Text, Long, Long], Long)),
        ("plat_open".to_string(), f(&[Text], Bool)),
        ("plat_read".to_string(), f(&[], Long)),
        ("plat_out".to_string(), f(&[Long], Bool)),
        ("plat_put".to_string(), f(&[Long, Long], Void)),
        ("plat_long".to_string(), f(&[Long], Void)),
        ("plat_stage".to_string(), f(&[Long], Void)),
        ("plat_code".to_string(), f(&[Long], Void)),
        ("plat_chip".to_string(), f(&[Long], Void)),
    ]);
    let mut tr = Tr {
        t: lex(&src),
        p: 0,
        consts: HashMap::new(),
        globals: HashMap::new(),
        arrays: HashMap::new(),
        funcs,
        locals: vec![],
        out: String::new(),
    };
    // a PC has more memory than the Amiga files limits*.l68kn allow
    let limits = [
        ("MAXSRC", 2_000_000),
        ("MAXCODE", 2_000_000),
        ("MAXREL", 200_000),
        ("MAXSYM", 20_000),
        ("MAXNODE", 20_000),
        ("MAXLIT", 60_000),
        ("MAXFIX", 40_000),
        ("MAXCALL", 100_000),
        ("MAXLAB", 40_000),
        ("MAXFUNC", 10_000),
    ];
    for (n, v) in limits {
        tr.out += &format!("pub const C_{n}: i32 = {v};\n");
        tr.consts.insert(n.to_string(), v);
    }
    tr.run();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("core.rs"), tr.out).unwrap();
}
