"""docs/library.txt -> the editor's help, the library chapter of the manual and
the VS Code data. Fails when a library function is not described."""
import json, os, re, subprocess, sys, textwrap
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
entries, section = [], ""
for l in open("docs/library.txt", encoding="utf8"):
    if l.startswith("# "): section = l[2:].strip()
    elif "|" in l:
        sig, text = l.strip().split(" | ", 1)
        entries.append((section, re.match(r"\w+", sig)[0], sig, text))
exported = set(re.findall(r"^\s*export (\w+),", "".join(open(f"runtime/{f}", encoding="utf8").read() for f in os.listdir("runtime") if f.endswith(".s")), re.M))
names = {e[1] for e in entries}
special = {"len", "str", "addr", "round", "print", "write"}
if exported - names or names - exported - special:
    sys.exit(f"docs/library.txt: missing {sorted(exported - names)}, unknown {sorted(names - exported - special)}")
hlp = open("docs/language.txt", encoding="utf8").read()
md = "# The L68KN library\n\nMade by tools/docs.py from library.txt.\n"
last = ""
for sec, name, sig, text in entries:
    if sec != last:
        hlp += f"\n= {sec} =\n"
        md += f"\n## {sec}\n\n| Function | |\n|---|---|\n"
        last = sec
    hlp += "\n".join(textwrap.wrap(sig, 78)) + "\n" + "\n".join("    " + t for t in textwrap.wrap(text, 74)) + "\n"
    md += f"| `{sig}` | {text} |\n"
keys = re.findall(r"^\s*const ((?:KEY|JOY)_\w+|NOT_FOUND|TRANSPARENT),(\S+)", open("runtime/io.s").read() + open("runtime/gfx.s").read() + open("runtime/core.s").read(), re.M)
md += "\n## Constants\n\n" + ", ".join(f"`{k}`" for k, _ in keys) + "\n"
open("docs/l68kn.hlp", "w", newline="\n").write(hlp)
open("docs/library.md", "w", newline="\n", encoding="utf8").write(md)
json.dump({"functions": {n: [s, t] for _, n, s, t in entries}, "constants": dict(keys)}, open("editors/vscode/library.json", "w", newline="\n"), indent=1)
