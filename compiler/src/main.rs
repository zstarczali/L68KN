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

  l68knc prog.l68kn [-o prog] [--adf prog.adf | --setup prog.adf] [-g]
      compile to an Amiga executable, with an icon if it opens a window on the Workbench
      and has none yet; --adf also makes a floppy that starts it, with its icon
      and all that is in the directory `disk` beside the source; --setup puts an installer
      for hard disks on it too (it uses the Installer of AmigaOS);
      without the ending .adf --setup makes a directory with the same files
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

/// Everything below a directory: (path on the disk, contents).
fn tree(dir: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    let Ok(list) = std::fs::read_dir(dir) else { return Ok(()) };
    let mut list: Vec<_> = list.flatten().map(|e| e.path()).collect();
    list.sort();
    for p in list {
        let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // .DS_Store and the like are not for the Amiga
        if n.starts_with('.') || n == "Thumbs.db" || n == "desktop.ini" {
            continue;
        }
        if p.is_dir() {
            tree(&p, &format!("{prefix}{n}/"), out)?;
        } else {
            out.push((format!("{prefix}{n}"), std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?));
        }
    }
    Ok(())
}

/// The files on the floppy of a program, the same that the editor on the Amiga makes: `name` starts it, the files of the
/// directory `disk` beside it are there and, for `setup`, an installer.
fn game_files(name: &str, exe: &[u8], dir: &Path, setup: bool) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut files = vec![];
    tree(&dir.join("disk"), "", &mut files)?;
    let has = |files: &[(String, Vec<u8>)], n: &str| files.iter().any(|f| f.0.eq_ignore_ascii_case(n));
    if has(&files, name) {
        return Err(format!("there is another {name} in the directory disk"));
    }
    files.push((name.into(), exe.to_vec()));
    let info = format!("{name}.info");
    if !has(&files, &info) {
        let own = std::fs::read(dir.join(&info));
        files.push((info, own.unwrap_or_else(|_| include_bytes!("../../assets/program.icon").to_vec())));
    }
    if setup && !has(&files, "Install") {
        let mut lines = vec![];
        for (n, _) in &files {
            let line = match n.split_once('/') {
                Some((d, _)) if d.eq_ignore_ascii_case("s") => continue,
                Some((d, _)) => format!("(copyfiles (source \"{d}\") (dest (tackon #to \"{d}\")) (all))\n"),
                None if n.eq_ignore_ascii_case("disk.info") => continue,
                None => format!("(copyfiles (source \"{n}\") (dest #to))\n"),
            };
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        let text = include_str!("../../assets/setup.script").replace('\r', "").replace("@FILES@\n", &lines.concat()).replace("@NAME@", name);
        files.push(("Install".into(), text.into_bytes()));
        files.push(("Install.info".into(), include_bytes!("../../assets/setup.icon").to_vec()));
    }
    if !has(&files, "s/startup-sequence") {
        files.push(("s/startup-sequence".into(), format!("\"{name}\"\n").into_bytes()));
    }
    Ok(files)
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
        ["--lib", out] => write(Path::new(out), &compiler::library().file()),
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
            let mut setup = false;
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
                    "--setup" => {
                        setup = true;
                        disk = Some(PathBuf::from(v));
                    }
                    _ => return Err(format!("unknown option {o}\n\n{HELP}")),
                }
            }
            if out == path {
                return Err("the output would overwrite the source".into());
            }
            let p = compile(path, debug)?;
            write(&out, &p.exe)?;
            // a program for the Workbench is started by its icon
            let icon = PathBuf::from(format!("{}.info", out.display()));
            if p.window && !icon.exists() {
                write(&icon, include_bytes!("../../assets/program.icon"))?;
            }
            println!("{}: {} bytes ({} of code: {} program + {} library)", out.display(), p.exe.len(), p.code_size, p.own_size, p.code_size - p.own_size);
            if let Some(f) = disk {
                let name = out.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let files = game_files(&name, &p.exe, path.parent().unwrap_or(Path::new("")), setup)?;
                if setup && !f.extension().is_some_and(|e| e.eq_ignore_ascii_case("adf")) {
                    // a directory, to pack it or to copy it to the Amiga
                    for (n, c) in files.iter().filter(|n| n.0 != "s/startup-sequence") {
                        let to = f.join(n);
                        std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| format!("{}: {e}", to.display()))?;
                        write(&to, c)?;
                    }
                } else {
                    let mut d = adf::Disk::new(&name);
                    for (n, c) in &files {
                        d.add(n, c)?;
                    }
                    write(&f, &d.finish())?;
                }
                println!("{}", f.display());
            }
            Ok(())
        }
    }
}
