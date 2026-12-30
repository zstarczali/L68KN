<p align="center">
  <img src="assets/logo.png" alt="L68KN logo" width="500">
</p>

<h1 align="center">L68KN - A Lua-like language for the Amiga</h1>

<p align="center"><em>The simplicity of Lua. The power of the 68000.</em></p>

<p align="center">
  <a href="https://github.com/zstarczali/L68KN"><img alt="version: 1.5.1" src="https://img.shields.io/badge/version-1.5.1-brightgreen"></a>
  <a href="https://github.com/zstarczali/L68KN/actions/workflows/ci.yml"><img alt="build" src="https://img.shields.io/github/actions/workflow/status/zstarczali/L68KN/ci.yml?label=build"></a>
  <a href="https://github.com/zstarczali/L68KN/blob/main/LICENSE"><img alt="license" src="https://img.shields.io/github/license/zstarczali/L68KN?color=blue"></a>
</p>

<p align="center">
  <a href="selfhost/"><img alt="compiler: L68KN + Rust" src="https://img.shields.io/badge/compiler-L68KN%20%2B%20Rust-b7410e?logo=rust&logoColor=white"></a>
  <a href="docs/language.md#15-the-copper-the-frame-interrupt-chip-sets"><img alt="target: 68000, OCS + AGA" src="https://img.shields.io/badge/target-68000%2C%20OCS%20%2B%20AGA-6f42c1"></a>
  <a href="#build-and-run"><img alt="output: Amiga program or .adf" src="https://img.shields.io/badge/output-Amiga%20program%20%7C%20.adf-6f42c1"></a>
  <a href="#on-the-amiga"><img alt="runs on: the Amiga too" src="https://img.shields.io/badge/runs%20on-the%20Amiga%20too-6f42c1"></a>
</p>

<p align="center">
  <a href="https://github.com/zstarczali/L68KN/commits"><img alt="last commit" src="https://img.shields.io/github/last-commit/zstarczali/L68KN"></a>
  <a href="https://github.com/zstarczali/L68KN/commits"><img alt="commit activity" src="https://img.shields.io/github/commit-activity/m/zstarczali/L68KN"></a>
  <a href="https://github.com/zstarczali/L68KN/issues"><img alt="issues" src="https://img.shields.io/github/issues/zstarczali/L68KN"></a>
  <a href="https://github.com/zstarczali/L68KN/stargazers"><img alt="stars" src="https://img.shields.io/github/stars/zstarczali/L68KN?style=flat"></a>
</p>

<p align="center">
  <a href="docs/language.md"><img alt="manual: English" src="https://img.shields.io/badge/manual-English-0a7bbb"></a>
  <a href="docs/library.md"><img alt="library: all functions" src="https://img.shields.io/badge/library-all%20functions-0a7bbb"></a>
  <a href="examples/"><img alt="examples: 43 programs" src="https://img.shields.io/badge/examples-43%20programs-2ea44f"></a>
</p>

A statically typed, Lua-like language that compiles to native 68000 machine code for the Commodore Amiga.
No VM, no garbage collector. One program runs on an A500 (OCS, Kickstart 1.3) and on an A1200 (AGA).

Status: **1.5.1** — a complete compiler for the PC, and the same compiler with an editor on the Amiga itself:
32-bit `long`, 16.16 `fixed`, strings, multi-dimensional arrays with initialisers, structs and classes with
inheritance and virtual methods, screens with up to 32 colours on OCS and 256 on AGA, hardware scrolling in one or two
layers, blitter graphics (lines, circles, ellipses,
triangles, PNG and IFF pictures, moving objects over a background), hardware sprites with 3 or 15 colours, copper colours, a frame interrupt, samples and
ProTracker music, files, inline `asm`, and a test suite that runs the compiled programs and the editor in a
built-in Amiga emulator. The compiler is written in L68KN and compiles itself. See the [changelog](CHANGELOG.md).

L68KN is the sister of [LZ80N](https://github.com/zstarczali/LZ80N) for the ZX Spectrum Next.

## Layout

```
selfhost/        the compiler, the assembler, the PNG/IFF/WAV/MOD converter and the editor, all in L68KN
compiler/        l68knc for the PC: Rust around the same compiler source; the linker, the test Amiga, the tests
runtime/         the library in 68000 assembly
docs/            the manual and the list of library functions; the editor's help is made from them
examples/        sample .l68kn programs
editors/vscode   VS Code extension: highlighting, errors on save, help, build + run in WinUAE
tools/           build, package and WinUAE scripts
```

## Documentation

* [Manual](docs/language.md): the language, chapter by chapter, with a small program for everything
* [Library](docs/library.md): every function
* [Changelog](CHANGELOG.md)
* [VS Code extension](editors/vscode/README.md)

The editor on the Amiga has all of the manual built in: F1.

## On the Amiga

Start from the floppy `l68kn.adf`, in a [release](https://github.com/zstarczali/L68KN/releases) or made by
`tools/build.sh`. It needs 1 MB of memory. The editor opens by itself.

For a hard disk, start your Workbench, put in the floppy and double-click `Install`: a script for the Installer that is part
of AmigaOS (Kickstart 2.04 or newer).

The editor has two icons. `l68ide` takes the whole display. `l68wb` is the same editor on a screen of the system, as big as
your Workbench, on graphics cards too: its menus are on the right mouse button, the Workbench and other programs go on
beside it, and Amiga M goes from screen to screen.

| Key | |
|---|---|
| Ctrl O, S, N, A, Q | open, save, new, save as, quit |
| in the file window | Return: open, Backspace: the directory above, Tab: drives, a letter: the next name with it |
| F4, Ctrl W | the next of up to 6 texts, close this one |
| F2 | list of functions |
| Tab behind the first letters of a name | finish it, or choose from a list: cursor keys, Return; behind a point the fields and methods |
| Ctrl L | format the code |
| Ctrl R or F5 | save, compile and run; a key or click ends a finished program |
| Ctrl B or F7 | save and compile; an error puts the cursor on its place |
| Ctrl D | debugger: steps, places to stop, variables; F10 stops a running program |
| F9 | the debugger stops at this line |
| Ctrl K | main program: Ctrl R, B and D take this text, whichever is in front |
| Ctrl P | save the project: main program, open texts, places to stop; Ctrl O opens it again |
| F6 | open the file the line names: windows in `l68win`, maps in `l68map`, pictures in `l68paint` or a program of your choice, sounds, included texts |
| F8 | write the program to a floppy that starts it, or to an `.adf` file; with an installer for hard disks if you like |
| Ctrl X, C, V, Z | cut, copy, paste, undo; without a selection X and C take the line |
| Shift + cursor keys, mouse | select |
| Ctrl + cursor keys | page up and down, start and end of the line |
| Ctrl F, F3, Ctrl E, Ctrl G | find, find next, replace, go to line |
| F1 or Help | the manual at the word under the cursor; C: contents, N P: pages, F: find |
| F10 or mouse | menus |

With these keys nothing needs a PC. `l68paint` is a small program for sprites and pictures of up to 16 colours, with frames
that can be seen moving; it reads and writes IFF ILBM. `l68map` makes maps from the tiles of a picture, `l68win` windows for programs that run on the Workbench. The [manual](docs/language.md) has a chapter about all of this.

`l68knc prog.l68kn [output]`, on the second floppy `l68kn2.adf` with all sources, is the same compiler for the Shell, `-g` in front adds lines and names for debuggers such as
MonAm. It has bigger tables, needs about 1 MB of
free memory, and can compile itself.

## Build and run

You need [Rust](https://rustup.rs) and Python 3.

```sh
sh tools/build.sh                                  # everything into dist/, with the floppies l68kn.adf, l68kn2.adf
cd compiler && cargo test                          # all tests, some seconds
dist/l68knc prog.l68kn                             # an Amiga program: prog
dist/l68knc prog.l68kn --adf prog.adf              # and a floppy that starts it
dist/l68knc prog.l68kn --setup prog.adf            # that also installs it on a hard disk
dist/l68knc --convert image ship.png               # optional: saves the Amiga compiler the work
python tools/uae.py prog.adf [--aga]               # run in WinUAE, picture in build/uae.png
```

`--convert` knows `image` and `sprite` (PNG, IFF ILBM; `sprite32`, `sprite16x15` ... for wide ones and 15 colours), `sample` (WAV, IFF 8SVX) and `music` (ProTracker .mod). The VS Code extension is
`dist/l68kn-1.5.1.vsix`: F5 runs a program on an A1200, Shift+F5 on an A500 in WinUAE.

## Examples

| File | Shows |
|------|-------|
| `hello.l68kn` | the first program |
| `move.l68kn` | a first game: keyboard and joystick |
| `numbers.l68kn` | `long` and `fixed` |
| `strings.l68kn` | texts: joining, cutting, searching |
| `tables.l68kn` | arrays that start with values: a menu and a bar chart |
| `classes.l68kn` | structs, classes, inheritance |
| `inherit.l68kn` | `class B extends A`, `super`, objects in fields |
| `virtual.l68kn` | `enum`, `continue`, starting values, methods that are replaced |
| `recursion.l68kn` | a fractal tree, the Towers of Hanoi |
| `modules.l68kn` | a program in several files with `include` |
| `math.l68kn` | `sin`, `cos`, `atan2` and `fixed` speeds |
| `shapes.l68kn` | lines, circles and copper bars |
| `planets.l68kn` | circles and ellipses, clipped at the edges of the screen |
| `cube.l68kn` | a turning cube: `fill_triangle`, `sin`, `cos`, two screens in turn |
| `text.l68kn` | letters: the character set, inks and papers |
| `hires.l68kn` | 320 and 640 pixels across |
| `palette.l68kn` | 256 colours of 16 million on AGA, 32 of 4096 on OCS |
| `raster.l68kn` | colours by screen line with the copper, `interrupt frame` |
| `layers.l68kn` | hardware sprites, bitplanes and copper colours over each other |
| `images.l68kn` | PNG pictures drawn by the blitter on two screens in turn |
| `iff.l68kn` | a Deluxe Paint picture and an 8SVX sound |
| `objects.l68kn` | balls over a picture: `bob`, `bobs_restore` |
| `flip.l68kn` | mirrored pictures (`draw_image_flip` with `FLIP_X`, `FLIP_Y`) |
| `tiles.l68kn` | a map drawn from the tiles of one picture (`draw_image_part`) |
| `village.l68kn` | a map made with `l68map`: `draw_map`, `map_flags` |
| `bigmap.l68kn` | a big array: a cave of 720 x 22 cells made by chance |
| `window.l68kn` | a program for the Workbench: a window, menus, buttons, a list, files |
| `degrees.l68kn` | a window made with `l68win`: sliders, fields, a choice |
| `dialog.l68kn` | settings in a dialog in front of the window, with all kinds of buttons |
| `scroll.l68kn` | a landscape that scrolls 2 pixels in every frame |
| `world.l68kn` | a world of 640 x 512 pixels: `big_screen`, `scroll_to` |
| `parallax.l68kn` | two layers that scroll without end: `dual_screen` |
| `sprites.l68kn` | hardware sprites, moved with the joystick |
| `saucers.l68kn` | sprites with 15 colours, 32 pixels wide on AGA |
| `shooter.l68kn` | a little space shooter |
| `sound.l68kn` | a tune on two channels and a sampled drum |
| `samples.l68kn` | `.wav` samples on four channels |
| `piano.l68kn` | Paula's channels: a tune, a piano, a laser and noise |
| `music.l68kn` | a ProTracker module with level meters |
| `life.l68kn` | Conway's Game of Life |
| `files.l68kn` | a high score table that is kept on the disk |
| `logfile.l68kn` | files read and written piece by piece |
| `drives.l68kn` | the drives of the Amiga and what is on them: `dir_drives`, `dir_path` |
| `blocks.l68kn` | a map of the used blocks of a disk: `floppy` |
| `screens.l68kn` | a screen among those of the system: `system_screen`, `menu_add`, `menu_item` |
| `asm.l68kn` | 68000 assembler blocks inside a program: a plasma-like colour wash |

`NAME=shooter FRAMES=600 cargo test pictures -- --ignored` in `compiler/` renders an example's display to
`compiler/target/picture-shooter-600.png` using the test Amiga.

## Example

```lua
asset ball = image("ball.png")

if not screen(320, 256, 5) then exit(20) end
image_palette(ball)
double_buffer()
long t = 0
while inkey() == 0 do
    cls(0)
    draw_image(ball, 144 + round(cos(t) * 100), 112 + round(sin(t * 2) * 80))
    flip()
    t += 1
end
exit(0)
```

## Actions

* **build**: every push; the tests on Windows and Linux, the floppy as an artifact
* **amiga**: by hand; only the Amiga package
* **release**: a tag `v1.2.3`, or by hand; the archives for Windows, macOS and Linux (x64 and ARM64) and the Amiga
* **publish**: by hand; uploads the archives of a release run to the web site

## License

L68KN is released under the [MIT License](LICENSE). Kickstart ROMs are not part of this project.
