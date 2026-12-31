"""The archives of a release, after tools/build.sh; into dist/.

package.py                       l68kn-<version>-amiga.lha: the floppies, the Amiga programs, examples, manual
package.py linux-x64 l68knc      l68kn-<version>-linux-x64.tar.gz: the same with this compiler for the PC
                                 (.zip for windows-*)

dist/manual.pdf goes in when it is there (.github/workflows/release.yml makes it)."""
import io, os, re, subprocess, sys, tarfile, zipfile
import lha
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
ver = re.search(r'^version = "(.*?)"', open("compiler/Cargo.toml").read(), re.M)[1]
platform, exe = sys.argv[1:] or ("amiga", None)
root = f"l68kn-{ver}-{platform}"
files = {"l68kn.adf": "dist/l68kn.adf", "l68kn2.adf": "dist/l68kn2.adf", "amiga/l68ide": "dist/l68ide", "amiga/l68knc": "dist/l68knc-amiga",
         "amiga/l68paint": "dist/l68paint", "amiga/l68map": "dist/l68map", "amiga/l68win": "dist/l68win", "amiga/l68kn.lib": "dist/l68kn.lib", "amiga/l68kn.hlp": "dist/l68kn.hlp",
         "amiga/Install": "assets/Install"}
for f in ["l68ide.info", "l68paint.info", "l68map.info", "l68win.info", "program.icon", "setup.icon", "setup.script", "Install.info", "examples.info"]:
    files["amiga/" + f] = "assets/" + f
files["amiga/l68wb"] = "dist/l68ide"
files["amiga/l68wb.info"] = files["amiga/l68wb.icon"] = "assets/l68wb.icon"
files["amiga/drawer.icon"] = files["amiga.info"] = "assets/drawer.icon"
files["examples.info"] = "assets/examples.info"
for f in ["CHANGELOG.md", "LICENSE", "docs/language.md", "docs/library.md"]:
    files[f] = f
for f in subprocess.check_output(["git", "ls-files", "examples"], text=True).split():
    files[f] = f
if os.path.exists("dist/manual.pdf"):
    files["docs/manual.pdf"] = "dist/manual.pdf"
if exe:
    files[os.path.basename(exe)] = exe
    files[f"l68kn-{ver}.vsix"] = f"dist/l68kn-{ver}.vsix"
data = {n: open(f, "rb").read() for n, f in files.items()}
readme = open("tools/README.txt", encoding="utf8").read().replace("@VERSION@", ver).replace("@PLATFORM@", platform)
data["README.txt"] = readme.encode()
mode = lambda n: 0o755 if exe and n == os.path.basename(exe) else 0o644
if not exe:
    # a drawer that can be used as it is, wherever it is unpacked: the programs are not in one of their own
    out = f"dist/{root}.lha"
    files = {"L68KN.info": data.pop("amiga.info")}
    for n, d in sorted(data.items(), key=lambda f: f[0].lower()):
        files["L68KN/" + n.removeprefix("amiga/")] = d
    lha.write(out, files, os.path.getmtime("dist/l68kn.adf"))
elif not platform.startswith("windows"):
    out = f"dist/{root}.tar.gz"
    with tarfile.open(out, "w:gz") as t:
        for n, d in sorted(data.items()):
            i = tarfile.TarInfo(f"{root}/{n}")
            i.size, i.mode, i.mtime = len(d), mode(n), int(os.path.getmtime("dist/l68kn.adf"))
            t.addfile(i, io.BytesIO(d))
else:
    out = f"dist/{root}.zip"
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for n, d in sorted(data.items()):
            z.writestr(f"{root}/{n}", d)
print(out, os.path.getsize(out))
