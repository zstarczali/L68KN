//! The PC side of the compiler. `core.rs` is generated from
//! `selfhost/compiler.l68kn` by build.rs; this module supplies the platform
//! functions it calls and a safe interface.
use crate::lib_file::{self, Library};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[allow(warnings, clippy::all)]
mod core {
    use super::{plat_asset_, plat_chip_, plat_code_, plat_load_, plat_long_, plat_open_, plat_out_, plat_put_, plat_read_, plat_stage_};
    include!(concat!(env!("OUT_DIR"), "/core.rs"));
}
use core::*;

pub struct Program {
    pub exe: Vec<u8>,
    pub code_size: usize,
    /// Bytes of the program itself, without the runtime library.
    pub own_size: usize,
    /// It opens a window on the Workbench.
    pub window: bool,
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
    /// The converted pictures and sounds.
    chip: Vec<u8>,
}

/// The generated code works on global arrays: one compilation at a time.
static LOCK: Mutex<()> = Mutex::new(());
static mut HOST: Host = Host { dir: PathBuf::new(), text: None, out: Vec::new(), chip: Vec::new() };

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

/// Files being converted: the input, read in pieces, and the result.
struct Conversion {
    input: Vec<u8>,
    pos: usize,
    out: Vec<u8>,
}
static mut CONV: Conversion = Conversion { input: vec![], pos: 0, out: vec![] };
fn conv() -> &'static mut Conversion {
    // SAFETY: only used while LOCK is held
    unsafe { &mut *(&raw mut CONV) }
}
unsafe fn plat_open_(name: &str) -> bool {
    let c = conv();
    c.pos = 0;
    match std::fs::read(host().dir.join(name)) {
        Ok(d) => c.input = d,
        Err(_) => return false,
    }
    true
}
unsafe fn plat_read_() -> i32 {
    let c = conv();
    let n = (c.input.len() - c.pos).min(1024);
    for i in 0..n {
        unsafe { A_inbuf[i] = c.input[c.pos + i] };
    }
    c.pos += n;
    n as i32
}
unsafe fn plat_out_(size: i32) -> bool {
    conv().out = vec![0; size as usize];
    true
}
unsafe fn plat_put_(at: i32, v: i32) {
    conv().out[at as usize] = v as u8;
}
unsafe fn plat_asset_(kind: i32, name: &str, _to: i32, _at: i32) -> i32 {
    let n = unsafe { convert_(kind, name) };
    if n > 0 {
        host().chip.append(&mut conv().out);
        let l = host().chip.len().next_multiple_of(8);
        host().chip.resize(l, 0);
    }
    n
}

/// Convert a picture or sound (kind 1 image, 2 sprite, 3 sample, 4 music, see convert()) to the file the
/// compiler on the Amiga keeps beside it.
pub fn convert(kind: i32, path: &Path) -> Result<Vec<u8>, String> {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    host().dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
    // SAFETY: as in `compile`
    unsafe {
        G_failed = false;
        G_ncode = 0;
        G_codetop = C_MAXCODE;
        if convert_(kind, &name) == 0 {
            return Err((*&raw const G_errmsg).clone());
        }
        let out = std::mem::take(&mut conv().out);
        let mut f = b"L68B".to_vec();
        for v in [kind, conv().input.len() as i32, filesum_(&name)] {
            f.extend(v.to_be_bytes());
        }
        f.extend(out);
        Ok(f)
    }
}

unsafe fn plat_long_(v: i32) {
    host().out.extend_from_slice(&v.to_be_bytes());
}
/// The editor on the Amiga shows the steps.
unsafe fn plat_stage_(_n: i32) {}
unsafe fn plat_code_(n: i32) {
    (0..n as usize).for_each(|i| host().out.push(unsafe { A_code[i] }));
}
unsafe fn plat_chip_(n: i32) {
    let h = host();
    h.chip.resize(n as usize, 0);
    h.out.extend_from_slice(&h.chip);
}

/// Compile a file, or `text` as if it were the contents of that file.
pub fn compile(path: &Path, text: Option<&str>) -> Result<Program, Error> {
    compile_for(path, text, 0)
}

/// The same; `debug` 1: with the lines and names for debuggers, 2: for the debugger of the editor.
pub fn compile_for(path: &Path, text: Option<&str>, debug: i32) -> Result<Program, Error> {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let lib = library();
    let h = host();
    h.dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
    h.text = text.map(|t| t.as_bytes().to_vec());
    h.out = vec![];
    h.chip = vec![];
    let main = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    // SAFETY: the generated code only touches its own statics, and LOCK is held
    unsafe {
        for (i, b) in lib.bytes.iter().enumerate() {
            A_src[i] = *b;
        }
        G_debugging = debug;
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
        Ok(Program { exe: std::mem::take(&mut host().out), code_size: code, own_size: code - runtime, window: G_usewin })
    }
}

/// Assemble the text of an `asm` block at address 0.
#[cfg(test)]
pub fn assemble_block(text: &str) -> Result<Vec<u8>, String> {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: as in `compile`
    unsafe {
        let t = format!("{text}\nend\n");
        t.bytes().chain([0; 4]).enumerate().for_each(|(i, b)| A_src[i] = b);
        (G_failed, G_ncode, G_nrel, G_ncall, G_codetop) = (false, 0, 0, 0, C_MAXCODE);
        (&raw mut A_heads).cast::<u8>().write_bytes(0, 1024);
        asmblock_(0, text.len() as i32 + 1);
        if G_failed { Err((*&raw const G_errmsg).clone()) } else { Ok(A_code[..G_ncode as usize].to_vec()) }
    }
}
