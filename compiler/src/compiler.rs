//! The PC side of the compiler. `core.rs` is generated from
//! `selfhost/compiler.l68kn` by build.rs; this module supplies the platform
//! functions it calls and a safe interface.
use crate::asm::{self, Sym};
use crate::assets;
use crate::lib_file::{self, Library};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[allow(warnings, clippy::all)]
mod core {
    use super::{plat_asm_, plat_asset_, plat_chip_, plat_code_, plat_load_, plat_long_};
    include!(concat!(env!("OUT_DIR"), "/core.rs"));
}
use core::*;

pub struct Program {
    pub exe: Vec<u8>,
    pub code_size: usize,
    /// Bytes of the program itself, without the runtime library.
    pub own_size: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

struct Host {
    dir: PathBuf,
    /// A source text used instead of the main file.
    text: Option<Vec<u8>>,
    out: Vec<u8>,
}

/// The generated code works on global arrays: one compilation at a time.
static LOCK: Mutex<()> = Mutex::new(());
static mut HOST: Host = Host { dir: PathBuf::new(), text: None, out: Vec::new() };

fn host() -> &'static mut Host {
    // SAFETY: only used while LOCK is held (see `compile`)
    unsafe { &mut *(&raw mut HOST) }
}

pub fn library() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(|| lib_file::build().unwrap_or_else(|e| panic!("{e}")))
}

/// Read a file so that it ends at `end` in the source buffer.
unsafe fn plat_load_(name: &str, end: i32) -> i32 {
    let h = host();
    let data = match h.text.take() {
        Some(t) => t,
        None => match std::fs::read(h.dir.join(name)) {
            Ok(d) => d,
            Err(_) => return -1,
        },
    };
    if data.len() > end as usize {
        return -2;
    }
    for (i, b) in data.iter().enumerate() {
        unsafe { A_src[end as usize - data.len() + i] = *b };
    }
    data.len() as i32
}

unsafe fn plat_asset_(kind: i32, name: &str, at: i32) -> i32 {
    match assets::convert(kind, &host().dir.join(name)) {
        Ok(d) if at as usize + d.len() + 8 < C_MAXCHIP as usize => {
            for (i, b) in d.iter().enumerate() {
                unsafe { A_CHIP[at as usize + i] = *b };
            }
            d.len() as i32
        }
        Ok(_) => unsafe {
            err_("too much picture and sound data");
            0
        },
        Err(e) => unsafe {
            err_(&format!("{name}: {e}"));
            0
        },
    }
}
static mut A_CHIP: [u8; C_MAXCHIP as usize] = [0; C_MAXCHIP as usize];

/// `{name}` in an asm block stands for the operand of a variable or constant.
unsafe fn substitute(text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some((a, b)) = rest.split_once('{') {
        out += a;
        let (name, r) = b.split_once('}').ok_or("a { without }")?;
        rest = r;
        let name = name.trim();
        unsafe {
            let s = lookup_(lib_file::hash(name) as i32, name.len() as i32) as usize;
            if s == 0 {
                return Err(format!("{{{name}}} is not known"));
            }
            let v = A_sval[s];
            out += &match A_skind[s] as i32 {
                C_K_SMALL => format!("{v}(a4)"),
                C_K_LOCAL | C_K_REF => format!("{v}(a5)"),
                C_K_CONST => format!("{v}"),
                _ => return Err(format!("{{{name}}} cannot be used in asm (take its addr() into a variable)")),
            };
        }
    }
    Ok(out + rest)
}

unsafe fn plat_asm_(from: i32, to: i32) {
    unsafe {
        let bytes: Vec<u8> = (from..to).map(|i| A_src[i as usize]).collect();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let r = substitute(&text).map_err(|e| (1, e)).and_then(|t| {
            let predef: HashMap<String, Sym> = library().syms.clone();
            asm::assemble(&t, G_ncode as usize, &predef)
        });
        match r {
            Ok(o) => {
                for (p, h) in o.relocs {
                    A_rpos[G_nrel as usize] = p as i32;
                    A_rhunk[G_nrel as usize] = h;
                    G_nrel += 1;
                }
                for b in o.code {
                    A_code[G_ncode as usize] = b;
                    G_ncode += 1;
                }
                if G_ncode % 2 == 1 {
                    A_code[G_ncode as usize] = 0;
                    G_ncode += 1;
                }
            }
            Err((line, e)) => {
                // the place of the wrong line
                let skip: usize = text.split_inclusive('\n').take(line - 1).map(str::len).sum();
                G_tpos = from + skip as i32;
                err_(&e);
            }
        }
    }
}

unsafe fn plat_long_(v: i32) {
    host().out.extend_from_slice(&v.to_be_bytes());
}
unsafe fn plat_code_(n: i32) {
    (0..n as usize).for_each(|i| host().out.push(unsafe { A_code[i] }));
}
unsafe fn plat_chip_(n: i32) {
    (0..n as usize).for_each(|i| host().out.push(unsafe { A_CHIP[i] }));
}

/// Compile a file, or `text` as if it were the contents of that file.
pub fn compile(path: &Path, text: Option<&str>) -> Result<Program, Error> {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let lib = library();
    let h = host();
    h.dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
    h.text = text.map(|t| t.as_bytes().to_vec());
    h.out = vec![];
    let main = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    // SAFETY: the generated code only touches its own statics, and LOCK is held
    unsafe {
        for (i, b) in lib.bytes.iter().enumerate() {
            A_src[i] = *b;
        }
        (&raw mut A_CHIP).cast::<u8>().write_bytes(0, C_MAXCHIP as usize);
        if !compile_(lib.bytes.len() as i32, &main) {
            errorplace_();
            let mut file = main;
            if G_errfile > 0 {
                let s = A_fname[G_errfile as usize] as usize;
                file = (s..).map(|i| A_src[i]).take_while(|b| *b != 10).map(char::from).collect();
            }
            return Err(Error { file, line: G_errline as usize, col: G_errcol as usize, msg: (*&raw const G_errmsg).clone() });
        }
        let code = G_ncode as usize;
        writeprogram_();
        let runtime = u32::from_be_bytes(lib.bytes[4..8].try_into().unwrap()) as usize;
        Ok(Program { exe: std::mem::take(&mut host().out), code_size: code, own_size: code - runtime })
    }
}
