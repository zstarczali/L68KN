# L68KN

Lua-like language for the Amiga (OCS + AGA). Sister of ../LZ80N.

- `selfhost/compiler.l68kn`, `asm68k.l68kn` (asm blocks), `convert.l68kn` (PNG, WAV, MOD): the only compiler core,
  written in L68KN. `compiler/build.rs` translates it to Rust for the PC, so it may only use the subset build.rs knows. `amiga.l68kn` holds the platform hooks for
  the Amiga, `compiler/src/compiler.rs` those for the PC.
- `selfhost/ide.l68kn`, `l68knc.l68kn`: editor and Shell compiler. Table sizes: `limits.l68kn` (editor, must fit
  an Amiga with 1 MB) and `limits-big.l68kn`.
- The editor started with the name `l68wb` uses `system_screen` (`runtime/system.s`: an Intuition screen, drawn with graphics.library);
  `l68ide` has the display for itself. One program, because two do not fit on the floppy.
- `assets/Install`: the script for the Installer of AmigaOS. `assets/make_icons.py` draws the Workbench icons (`assets/*.info`).
- `runtime/*.s`: the library, assembled by `compiler/src/asm.rs` (asm blocks use asm68k.l68kn; a test compares the two). `export name,(signature)result`.
  a4 = small data, a5 = frame, the rest is scratch; arguments are longs, the last at 4(sp).
  `L68KN_RUNTIME=runtime` reads it from disk without a rebuild.
- `runtime/window.s`: windows on the Workbench (`open_window`, gadtools, asl, icons); a window is a "system screen" (`rt_sysscr`) with
  borders (`rt_wox`, `rt_woy`) and shared pens (`rt_wpen`). New library names are taken from every program: choose rare ones.
- `selfhost/paint.l68kn`, `map.l68kn`, `window.l68kn`: l68paint, l68map, l68win.
- `compiler/src/emu.rs`: the test Amiga (system calls are emulated in Rust; not a real Kickstart).
- `docs/language.md` is the manual; every ```lua block in it must be a whole program (the test `manual` compiles and
  runs them). `docs/library.txt` describes every library function. `tools/docs.py` makes the editor's help
  `l68kn.hlp` from both (`<!-- words -->` under a chapter title: what F1 finds there), `library.md` and the VS Code
  data, and fails if a function is missing.

Tests: `cd compiler && cargo test` (seconds). They include self-compilation with identical output and the editor.
For real Kickstarts: `sh tools/build.sh`, then `sh tools/both.sh name seconds` boots `build/name.adf` as A500 and
A1200 in WinUAE; the picture is `build/name.png`. WinUAE needs `gfx_api=directdraw` for window pictures.

The test Amiga is kinder than the real chips: look at new drawing code in WinUAE too.

Releases: raise the version in `compiler/Cargo.toml` (+ lock), `editors/vscode/package.json`, `langver` in `selfhost/ide.l68kn`, README and
CHANGELOG. The editor has its own version, `idever` there: raise it when the editor changes, and name it in the CHANGELOG. Then
push a tag `v…`; `.github/workflows` builds the archives (`tools/package.py`).

Commits carry only the owner's name, no co-author line.

Every new feature gets an example in `examples/` (the test `examples` runs them all).
