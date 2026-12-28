"""After tools/build.sh: the archives for a release, into dist/: a zip for this PC's system and the Amiga files alone."""
import os, platform, re, sys, zipfile
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
ver = re.search(r'^version = "(.*?)"', open("compiler/Cargo.toml").read(), re.M)[1]
arch = {"amd64": "x64", "x86_64": "x64", "aarch64": "arm64"}.get(platform.machine().lower(), platform.machine().lower())
system = {"win32": "windows", "darwin": "macos"}.get(sys.platform, "linux")
exe = "l68knc.exe" if os.name == "nt" else "l68knc"
amiga = [("dist/l68kn.adf", "l68kn.adf")] + [(f"dist/{f}", f"amiga/{n}") for f, n in
    [("l68ide", "l68ide"), ("l68knc-amiga", "l68knc"), ("l68kn.lib", "l68kn.lib"), ("l68kn.hlp", "l68kn.hlp")]]
docs = [(f, f) for f in ["README.md", "CHANGELOG.md", "LICENSE", "docs/language.md", "docs/library.md"]]
tracked = os.popen("git ls-files examples").read().split()
examples = [(f, f) for f in tracked]
def pack(name, files):
    root = f"l68kn-{ver}"
    with zipfile.ZipFile(f"dist/{name}.zip", "w", zipfile.ZIP_DEFLATED) as z:
        for src, dst in files:
            i = zipfile.ZipInfo.from_file(src, f"{root}/{dst}")
            i.external_attr = (0o755 if dst == exe else 0o644) << 16
            i.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(i, open(src, "rb").read())
    print(f"dist/{name}.zip", os.path.getsize(f"dist/{name}.zip"))
pack(f"l68kn-{ver}-{system}-{arch}", [(f"dist/{exe}", exe), (f"dist/l68kn-{ver}.vsix", f"l68kn-{ver}.vsix")] + amiga + docs + examples)
pack(f"l68kn-{ver}-amiga", amiga + docs + examples)
