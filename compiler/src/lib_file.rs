//! The runtime library: assembled from `runtime/*.s` and packed into the file
//! both compilers read (`readlib` in selfhost/compiler.l68kn).
//!
//! Big-endian longs: `L68K`, code size, code, number of relocations, (offset,
//! hunk)*, size of the small data, the addresses of [`ROUTINES`], number of
//! names, names. A name: kind.b type.b length.b parameters.b hash.l value.l and
//! for functions the types of up to 8 parameters.
use crate::asm::{self, Sym};
use std::collections::HashMap;

const SOURCES: [(&str, &str); 9] = [
    ("core.s", include_str!("../../runtime/core.s")),
    ("gfx.s", include_str!("../../runtime/gfx.s")),
    ("io.s", include_str!("../../runtime/io.s")),
    ("system.s", include_str!("../../runtime/system.s")),
    ("window.s", include_str!("../../runtime/window.s")),
    ("music.s", include_str!("../../runtime/music.s")),
    ("map.s", include_str!("../../runtime/map.s")),
    ("debug.s", include_str!("../../runtime/debug.s")),
    ("tables.s", include_str!("../../runtime/tables.s")),
];

const KEYWORDS: [&str; 29] = [
    "and", "or", "not", "true", "false", "if", "then", "elseif", "else", "end", "while", "do", "for", "break", "return",
    "function", "struct", "class", "extends", "interrupt", "asm", "const", "var", "asset", "repeat", "until", "chipset",
    "continue", "enum",
];
const TYPES: [&str; 8] = ["bool", "byte", "sbyte", "word", "sword", "long", "fixed", "string"];
const SPECIAL: [&str; 6] = ["print", "write", "len", "str", "addr", "round"];
/// The routines compiled code calls directly, in the order of `R_...`.
const ROUTINES: [&str; 23] = [
    "rt_mul", "rt_div", "rt_mod", "rt_fmul", "rt_fdiv", "rt_strcpy", "rt_cat_str", "rt_cat_int", "rt_cat_fixed", "rt_cat_bool",
    "rt_strcmp", "rt_print_str", "rt_print_int", "rt_print_fixed", "rt_print_bool", "rt_print_nl", "rt_print_sp", "rt_copy",
    "rt_clear", "rt_callmain", "rt_target", "rt_uservbl", "rt_step",
];

pub struct Library {
    pub bytes: Vec<u8>,
    /// For the editor: a line for each function as docs/library.txt describes it, each constant and keyword; its first
    /// letter is f, c or k. In order, whatever the case.
    pub names: String,
    /// name, parameters, result
    pub functions: Vec<(String, String)>,
    pub consts: Vec<(String, i64)>,
}

impl Library {
    /// l68kn.lib: the library, then the names, their length and `NAME`
    pub fn file(&self) -> Vec<u8> {
        let mut b = self.bytes.clone();
        b.extend_from_slice(self.names.as_bytes());
        b.resize((b.len() + 3) & !3, 10);
        let n = (b.len() - self.bytes.len()) as u32;
        b.extend_from_slice(&n.to_be_bytes());
        b.extend_from_slice(b"NAME");
        b
    }
}

pub fn hash(s: &str) -> u32 {
    s.bytes().fold(0u32, |h, c| (h << 8).wrapping_add(h << 3).wrapping_sub(h).wrapping_add(c as u32))
}

fn ty(c: char) -> u8 {
    match c {
        'v' => 0,
        'b' => 1,
        'l' => 6,
        'x' => 7,
        's' => 8,
        'p' => 9,
        'n' => 10,
        _ => panic!("bad type letter {c}"),
    }
}

pub fn build() -> Result<Library, String> {
    // L68KN_RUNTIME=directory: use the files there, to work on the runtime without a rebuild
    let sources = SOURCES.map(|(f, s)| match std::env::var_os("L68KN_RUNTIME") {
        Some(d) => (f, std::fs::read_to_string(std::path::Path::new(&d).join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))),
        None => (f, s.replace('\r', "")),
    });
    let text: String = sources.iter().map(|s| format!("{}\n\teven\n", s.1.trim_end())).collect();
    let predef = HashMap::from([("rt_data".to_string(), Sym::Small(0))]);
    let o = asm::assemble(&text, 0, &predef).map_err(|(mut n, e)| {
        for (f, s) in &sources {
            let k = s.trim_end().lines().count() + 1;
            if n <= k {
                return format!("runtime/{f}:{n}: {e}");
            }
            n -= k;
        }
        e
    })?;
    let addr = |n: &str| match o.syms.get(n) {
        Some(Sym::Code(v) | Sym::Abs(v) | Sym::Small(v)) => Ok(*v as u32),
        None => Err(format!("runtime: `{n}` is missing")),
    };
    let mut b = b"L68K".to_vec();
    let l = |b: &mut Vec<u8>, v: u32| b.extend_from_slice(&v.to_be_bytes());
    l(&mut b, o.code.len() as u32);
    b.extend_from_slice(&o.code);
    l(&mut b, o.relocs.len() as u32);
    for (p, h) in &o.relocs {
        l(&mut b, *p);
        l(&mut b, *h as u32);
    }
    l(&mut b, (o.vars_size + 7) & !7);
    for r in ROUTINES {
        l(&mut b, addr(r)?);
    }
    let mut names: Vec<(u8, u8, String, u32, String)> = vec![];
    for (i, k) in KEYWORDS.iter().enumerate() {
        names.push((1, 0, k.to_string(), 160 + i as u32, String::new()));
    }
    for (i, k) in TYPES.iter().enumerate() {
        names.push((10, 1 + i as u8, k.to_string(), 0, String::new()));
    }
    for (i, k) in SPECIAL.iter().enumerate() {
        names.push((13, 0, k.to_string(), 1 + i as u32, String::new()));
    }
    for (n, v) in &o.consts {
        names.push((2, 6, n.clone(), *v as u32, String::new()));
    }
    let mut functions = vec![];
    for e in &o.exports {
        let (p, r) = e.sig.strip_prefix('(').and_then(|s| s.split_once(')')).ok_or(format!("bad signature of {}", e.name))?;
        names.push((9, ty(r.chars().next().unwrap()), e.name.clone(), addr(&e.name)?, p.to_string()));
        functions.push((e.name.clone(), e.sig.clone()));
    }
    l(&mut b, names.len() as u32);
    for (kind, t, name, v, params) in names {
        b.extend_from_slice(&[kind, t, name.len() as u8, params.len() as u8]);
        l(&mut b, hash(&name));
        l(&mut b, v);
        if kind == 9 {
            let mut p: Vec<u8> = params.chars().map(ty).collect();
            p.resize(8, 0);
            b.extend_from_slice(&p);
        }
    }
    let docs = include_str!("../../docs/library.txt").replace('\r', "");
    let mut lines: Vec<String> = docs.lines().filter_map(|l| l.split_once(" | ")).map(|(sig, _)| format!("f{sig}")).collect();
    lines.extend(o.consts.iter().map(|(n, _)| format!("c{n}")));
    lines.extend(KEYWORDS.iter().chain(&TYPES).map(|k| format!("k{k}")));
    lines.sort_by_key(|l| l[1..].split('(').next().unwrap().to_lowercase());
    Ok(Library { bytes: b, names: lines.join("\n") + "\n", functions, consts: o.consts })
}

#[cfg(test)]
mod tests {
    #[test]
    fn library_is_consistent() {
        let l = super::build().unwrap_or_else(|e| panic!("{e}"));
        assert!(l.bytes.len() % 2 == 0);
        let mut seen = std::collections::HashSet::new();
        for (n, _) in &l.functions {
            assert!(seen.insert(super::hash(n)), "hash collision: {n}");
        }
    }
}
