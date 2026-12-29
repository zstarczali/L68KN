//! l68knc: the L68KN compiler for the Commodore Amiga.
mod adf;
mod asm;
mod compiler;
#[cfg(test)]
mod emu;
mod lib_file;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "l68knc - the L68KN compiler for the Amiga (OCS and AGA)

  l68knc prog.l68kn [-o prog] [--adf prog.adf] [-g]
      compile to an Amiga executable; --adf also makes a floppy that starts it,
      -g adds the lines and the names of the functions for a debugger
  l68knc --check prog.l68kn
      only look for errors
  l68knc --lib l68kn.lib
      write the runtime library for the compiler that runs on the Amiga
  l68knc --convert image|sprite|sample|music file
      do in advance what the Amiga compiler does at the first use (file.png -> file.l68i,
      .l68s, .l68w or .l68m); sprite32 and sprite64 are wider, sprite16x15,
      sprite32x15 and sprite64x15 have 15 colours
  l68knc --functions
      list the library
  l68knc --disk out.adf [--label name] [--boot command] [name-on-disk=file]...
      make a floppy
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn compile(path: &Path, debug: bool) -> Result<compiler::Program, String> {
    let dir = path.parent().unwrap_or(Path::new(""));
    compiler::compile_for(path, None, debug as i32).map_err(|e| format!("{}:{}:{}: error: {}", dir.join(&e.file).display(), e.line, e.col, e.msg))
}

fn run(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        [] | ["-h" | "--help"] => {
            print!("{HELP}");
            Ok(())
        }
        ["--version"] => {
            println!("l68knc {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["--lib", out] => write(Path::new(out), &compiler::library().bytes),
        ["--functions"] => {
            let l = compiler::library();
            l.functions.iter().for_each(|(n, s)| println!("{n}{s}"));
            l.consts.iter().for_each(|(n, v)| println!("{n} = {v}"));
            Ok(())
        }
        ["--check", file] => compile(Path::new(file), false).map(|_| ()),
        ["--convert", kind, file] => {
            let k = match *kind {
                "image" => 1,
                "sprite" => 2,
                "sample" => 3,
                "music" => 4,
                "sprite32" => 10,
                "sprite64" => 18,
                "sprite16x15" => 26,
                "sprite32x15" => 34,
                "sprite64x15" => 42,
                _ => return Err("image, sprite, sprite32, sprite16x15 ..., sample or music is expected after --convert".into()),
            };
            let p = Path::new(file);
            let ext: String = match k {
                1 => "l68i".into(),
                2 => "l68s".into(),
                3 => "l68w".into(),
                4 => "l68m".into(),
                _ => format!("l68s{}", k >> 3),
            };
            let old = p.extension().unwrap_or_default().to_string_lossy();
            let to = if ["png", "wav", "mod"].contains(&&*old) { p.with_extension(ext) } else { format!("{file}.{ext}").into() };
            write(&to, &compiler::convert(k, p).map_err(|e| format!("{file}: {e}"))?)
        }
        ["--disk", out, rest @ ..] => {
            let (label, rest) = match rest {
                ["--label", l, r @ ..] => (*l, r),
                r => ("L68KN", r),
            };
            let mut d = adf::Disk::new(label);
            let mut it = rest.iter();
            while let Some(x) = it.next() {
                if *x == "--boot" {
                    let c = it.next().ok_or("--boot needs a command")?;
                    d.add("s/startup-sequence", format!("{c}\n").as_bytes())?;
                    continue;
                }
                let (name, file) = x.split_once('=').ok_or(format!("name=file is expected, not {x}"))?;
                d.add(name, &std::fs::read(file).map_err(|e| format!("{file}: {e}"))?)?;
            }
            write(Path::new(out), &d.finish())
        }
        [src, rest @ ..] => {
            let path = Path::new(src);
            let mut out: PathBuf = path.with_extension("");
            let mut disk = None;
            let mut it = rest.iter();
            let mut debug = false;
            while let Some(o) = it.next() {
                if *o == "-g" {
                    debug = true;
                    continue;
                }
                let v = it.next().ok_or(format!("{o}: a file name is missing"))?;
                match *o {
                    "-o" => out = v.into(),
                    "--adf" => disk = Some(PathBuf::from(v)),
                    _ => return Err(format!("unknown option {o}\n\n{HELP}")),
                }
            }
            if out == path {
                return Err("the output would overwrite the source".into());
            }
            let p = compile(path, debug)?;
            write(&out, &p.exe)?;
            println!("{}: {} bytes ({} of code: {} program + {} library)", out.display(), p.exe.len(), p.code_size, p.own_size, p.code_size - p.own_size);
            if let Some(f) = disk {
                let name = out.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let mut d = adf::Disk::new(&name);
                d.add(&name, &p.exe)?;
                d.add("s/startup-sequence", format!("{name}\n").as_bytes())?;
                write(&f, &d.finish())?;
                println!("{}", f.display());
            }
            Ok(())
        }
    }
}
