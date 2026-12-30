#!/bin/sh
# check.sh: compile every L68KN source with the release compiler, show the errors
cd "$(dirname "$0")/.."
for f in selfhost/l68knc.l68kn selfhost/ide.l68kn selfhost/paint.l68kn selfhost/map.l68kn selfhost/window.l68kn examples/*.l68kn; do
  [ -f "$f" ] && { compiler/target/release/l68knc --check "$f" || r=1; }
done
exit ${r:-0}
