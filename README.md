# L68KN

A small Lua-like language for the Commodore Amiga that compiles to 68000 machine code, with an editor that
runs on the Amiga itself. It is the sister of LZ80N (ZX Spectrum Next). One program runs on an A500 (OCS,
Kickstart 1.3) and on an A1200 (AGA).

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

## On the Amiga

Start from the floppy `dist/l68kn.adf`, which `sh tools/build.sh` makes (see below). It needs 1 MB of memory. The editor opens by itself.

| Key | |
|---|---|
| Ctrl O, S, N, A, Q | open, save, new, save as, quit |
| Ctrl R or F5 | save, compile and run; a key or click ends a finished program |
| Ctrl B or F7 | save and compile; an error puts the cursor on its place |
| Ctrl X, C, V, Z | cut, copy, paste, undo; without a selection X and C take the line |
| Shift + cursor keys, mouse | select |
| Ctrl + cursor keys | page up and down, start and end of the line |
| Ctrl F, F3, Ctrl G | find, find next, go to line |
| F1 or Help | the manual at the word under the cursor; C: contents, N P: pages, F: find |
| F10 or mouse | menus |

`l68knc prog.l68kn [output]` is the same compiler for the Shell. It has bigger tables, needs about 1 MB of
free memory, and can compile itself.

## On the PC

```
sh tools/build.sh                                  # everything into dist/
dist/l68knc prog.l68kn                             # an Amiga program: prog
dist/l68knc prog.l68kn --adf prog.adf              # and a floppy that starts it
dist/l68knc --convert image ship.png               # optional: saves the Amiga compiler the work
python tools/uae.py prog.adf [--aga]               # run in WinUAE, picture in build/uae.png
```

`tools/build.sh` needs Rust and Python 3. The VS Code extension is `dist/l68kn-1.0.0.vsix`: highlighting,
errors, help, and F5 / Shift+F5 to run on an A1200 / A500 in WinUAE.

## More

- [The manual](docs/language.md), [the library](docs/library.md)
- `examples/`: 33 programs, from `hello` to a little space `shooter`
- [CLAUDE.md](CLAUDE.md): how the parts fit together

## License

MIT, see [LICENSE](LICENSE). Kickstart ROMs are not part of this project.
