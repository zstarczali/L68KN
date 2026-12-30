#!/bin/sh
# build.sh: the compiler, the Amiga programs and the floppy images, into dist/
set -e
cd "$(dirname "$0")/.."
(cd compiler && cargo build -q --release)
python tools/docs.py
c=compiler/target/release/l68knc
mkdir -p dist build
for x in $c $c.exe; do [ -f $x ] && cp $x dist/; done; rm -f dist/*.pdb
$c selfhost/ide.l68kn -o dist/l68ide
$c selfhost/l68knc.l68kn -o dist/l68knc-amiga
$c selfhost/paint.l68kn -o dist/l68paint
$c selfhost/map.l68kn -o dist/l68map
$c selfhost/window.l68kn -o dist/l68win
rm -f dist/l68win.info
$c --lib dist/l68kn.lib
cp docs/l68kn.hlp assets/l68ide.info assets/l68paint.info assets/l68map.info assets/l68win.info assets/program.icon assets/setup.icon assets/setup.script assets/Install assets/Install.info assets/examples.info assets/drawer.icon assets/l68wb.icon dist/
rm -f examples/assets/*.l68*
for f in ball:image hills:image ships:image tiles:image ship:sprite; do $c --convert ${f#*:} examples/assets/${f%:*}.png; done
for f in drum boom zap hum; do $c --convert sample examples/assets/$f.wav; done
$c --convert music examples/assets/tune.mod
$c --convert image examples/assets/lake.iff
$c --convert sample examples/assets/bell.8svx
$c --convert sprite16x15 examples/assets/saucer.png
$c --convert sprite16x15 examples/assets/fighter.png
$c --convert sprite examples/assets/missile.png
$c --convert sprite32x15 examples/assets/saucer.png
set -- 
for f in examples/*.l68kn; do set -- "$@" "$f=$f"; done
# (what the Amiga converts quickly at the first use is not there, for want of room)
for f in examples/lib/* examples/assets/*; do case $f in *lake.iff.l68i|*.l68w|*.l68m) ;; *) set -- "$@" "$f=$f";; esac; done
$c --disk dist/l68kn.adf --boot l68ide l68ide=dist/l68ide l68paint=dist/l68paint l68map=dist/l68map l68win=dist/l68win l68kn.lib=dist/l68kn.lib l68kn.hlp=dist/l68kn.hlp Install=assets/Install \
  l68ide.info=assets/l68ide.info l68paint.info=assets/l68paint.info l68map.info=assets/l68map.info l68win.info=assets/l68win.info program.icon=assets/program.icon setup.icon=assets/setup.icon setup.script=assets/setup.script Install.info=assets/Install.info examples.info=assets/examples.info drawer.icon=assets/drawer.icon l68wb=assets/l68wb.txt l68wb.info=assets/l68wb.info l68wb.icon=assets/l68wb.icon disk.info=assets/disk.info "$@"
# the second disk: what one can do without at the Amiga with one drive, and all sources
# (library.md is not there, for want of room: the help on the first disk has all of it)
set --
for f in selfhost/*.l68kn runtime/*.s; do set -- "$@" "source/$f=$f"; done
$c --disk dist/l68kn2.adf --label L68KN2 l68knc=dist/l68knc-amiga l68kn.lib=dist/l68kn.lib ReadMe=assets/disk2.txt disk.info=assets/disk.info \
  docs/language.md=docs/language.md docs/CHANGELOG.md=CHANGELOG.md docs/LICENSE=LICENSE "$@"
for f in examples/*.l68kn; do n=$(basename $f .l68kn); $c $f -o build/$n --adf build/$n.adf >/dev/null; done
python tools/vsix.py
ls -l dist
