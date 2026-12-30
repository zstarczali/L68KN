"""docs/language.md and docs/library.txt -> the editor's help, the library chapter of the manual and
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

# the manual as plain text, 78 characters wide. A chapter is a line "= title =", then come
# lines ": words". F1 finds a word in these lines or at the start of a line.
def plain(t):
    t = re.sub(r"\[(.*?)\]\(.*?\)", r"\1", t.replace("\\|", "|"))
    return re.sub(r"(?<![\w*])\*(\S[^*]*)\*(?!\w)", r"\1", t.replace("**", "").replace("`", ""))
def wrap(t, first=" ", rest=" "):
    return "\n".join(textwrap.wrap(plain(t), 78, initial_indent=first, subsequent_indent=rest, break_on_hyphens=False)) + "\n"
def table(rows):
    rows = [[plain(c).strip() for c in re.split(r"(?<!\\)\|", r)[1:-1]] for r in rows if not re.match(r"^\|[-|]+\|$", r)]
    rows = [r for r in rows if any(r)]
    n = len(rows[0])
    w = [min(max(len(r[i]) for r in rows), 38 if n == 2 else 30) for i in range(n - 1)]
    w.append(76 - sum(w) - 2 * (n - 1))
    out = ""
    for r in rows:
        cells = [textwrap.wrap(c, w[i], break_on_hyphens=False) or [""] for i, c in enumerate(r)]
        for k in range(max(map(len, cells))):
            out += " " + "  ".join((c[k] if k < len(c) else "").ljust(w[i]) for i, c in enumerate(cells)).rstrip() + "\n"
    return out
def manual(text):
    out, title = "", None
    for b in re.split(r"\n\n+", re.sub(r"(```\w*\n.*?```)", lambda m: m[1].replace("\n\n", "\n\0\n"), text, flags=re.S)):
        b = b.strip("\n")
        if b.startswith("## "):
            title = plain(b[3:])
            out += f"\n= {title} =\n"
        elif b.startswith("<!--"):
            out += "".join(": " + l + "\n" for l in textwrap.wrap(b[4:-3].strip(), 75))
        elif title is None: continue
        elif b.startswith("```"):
            out += "\n" + "".join("    " + l.replace("\0", "") + "\n" if l != "\0" else "\n" for l in b.split("\n")[1:-1])
        elif b.startswith("|"): out += "\n" + table(b.split("\n"))
        elif b.startswith("* "): out += "\n" + "".join(wrap(i, " * ", "   ") for i in re.split(r"\n?^\* ", b, flags=re.M)[1:])
        else: out += "\n" + wrap(b)
    return out
hlp = " L68KN help   F1 on a word opens the page about it.\n" + manual(open("docs/language.md", encoding="utf8").read())
md = "# The L68KN library\n\nMade by tools/docs.py from library.txt.\n"
last = ""
for sec, name, sig, text in entries:
    if sec != last:
        hlp += f"\n= {sec} =\n"
        md += f"\n## {sec}\n\n| Function | |\n|---|---|\n"
        last = sec
    hlp += "\n".join(textwrap.wrap(sig, 78)) + "\n" + "\n".join("    " + t for t in textwrap.wrap(text, 74)) + "\n"
    md += f"| `{sig}` | {text} |\n"
keys = re.findall(r"^\s*const (\w+),(\S+)", open("runtime/io.s").read() + "\n" + open("runtime/gfx.s").read() + "\n" + open("runtime/core.s").read() + "\n" + open("runtime/window.s").read(), re.M)
md += "\n## Constants\n\n" + ", ".join(f"`{k}`" for k, _ in keys) + "\n"
bad = [l for l in hlp.split("\n") if len(l) > 79 or not l.isascii()]
if bad: sys.exit("l68kn.hlp: these lines are too long or have strange characters:\n" + "\n".join(bad))
if len(re.findall("^= ", hlp, re.M)) > 31 or len(hlp) > 85000: sys.exit("l68kn.hlp is too big for the editor")
open("docs/l68kn.hlp", "w", newline="\n").write(hlp)
open("docs/library.md", "w", newline="\n", encoding="utf8").write(md)
json.dump({"functions": {n: [s, t] for _, n, s, t in entries}, "constants": dict(keys)}, open("editors/vscode/library.json", "w", newline="\n"), indent=1)
