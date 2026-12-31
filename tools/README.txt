L68KN @VERSION@  --  a Lua-like language for the Amiga (OCS and AGA)
Package: @PLATFORM@

Home page:    https://www.c64va.pro/l68kn.html
Source code:  https://github.com/zstarczali/L68KN

WHAT IS IN THE PACKAGES

  l68knc / l68knc.exe   the compiler for this PC (not in the amiga package)
  l68kn.adf             the floppy for the Amiga: editor, paint program, manual
                        and the examples. It starts by itself; 1 MB of
                        memory, Kickstart 1.3 or newer.
  l68kn2.adf            the second floppy: the compiler for the Shell, the
                        sources of L68KN
  amiga/                the same Amiga programs as files, for a hard disk:
                        l68ide (editor), l68knc (compiler for the Shell),
                        l68paint (sprites and pictures), l68map (maps made
                        of tiles), l68win (windows for the Workbench), l68kn.lib and
                        l68kn.hlp. Keep them in one drawer,
                        or let Install put them on your hard disk.
                        (In the Amiga package they are in the drawer L68KN
                        itself: unpack it, and start l68ide or l68wb.)
  examples/             46 programs with their pictures and sounds
  docs/                 the manual (manual.pdf, language.md) and all library
                        functions (library.md)
  l68kn-@VERSION@.vsix      the VS Code extension: Extensions -> ... ->
                        Install from VSIX (not in the amiga package)

FIRST PROGRAM ON THE AMIGA

  Start from l68kn.adf (a real floppy, a Gotek, or DF0 of an emulator).
  Ctrl O opens an example, Ctrl R compiles and runs it, F1 opens the manual
  at the word under the cursor. Ctrl D debugs it, F6 opens the picture,
  map or window in this line, F8 writes the program to a floppy of its own.

ON A HARD DISK

  Start your Workbench, put in the floppy and double-click Install. It runs
  with the Installer of AmigaOS and needs Kickstart 2.04 or newer.

FIRST PROGRAM ON THE PC

  l68knc examples/hello.l68kn                   the Amiga program examples/hello
  l68knc examples/hello.l68kn --adf hello.adf   and a floppy that starts it

  macOS: the program is not notarised; once, in this directory:
         xattr -dr com.apple.quarantine .
  Windows: if SmartScreen warns: More info -> Run anyway.
  Linux: glibc 2.35 or newer.

LICENCE

  MIT, see LICENSE. The programs you write are yours. Kickstart ROMs are not
  part of this package.
