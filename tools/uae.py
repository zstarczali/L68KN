"""Run a floppy image in WinUAE and take pictures of its window.

  python tools/uae.py disk.adf [--aga] [--seconds 12[,20...]] [--out picture] [--warp] [--mem]

KICK13 (A500) and KICK31 (A1200) name the Kickstart ROM files, WINUAE the emulator: environment
variables, or a JSON object in tools/uae.local.json.
The emulator is started for this and stopped again.
"""
import argparse, ctypes, ctypes.wintypes as wt, json, os, shutil, subprocess, sys, tempfile, time

ap = argparse.ArgumentParser()
ap.add_argument("disk")
ap.add_argument("--aga", action="store_true")
ap.add_argument("--seconds", default="12")
ap.add_argument("--out", default="build/uae")
ap.add_argument("--warp", action="store_true")
ap.add_argument("--stay", action="store_true", help="leave the emulator open")
a = ap.parse_args()

exe = os.environ.get("WINUAE", r"C:\Program Files\WinUAE\winuae64.exe")
local = os.path.join(os.path.dirname(os.path.abspath(__file__)), "uae.local.json")
paths = {**(json.load(open(local, encoding="utf8")) if os.path.exists(local) else {}), **os.environ}
rom = "KICK31" if a.aga else "KICK13"
kick = paths.get(rom) or sys.exit(f"set {rom} to a Kickstart ROM file, in the environment or in tools/uae.local.json")
tmp = tempfile.mkdtemp(prefix="l68kn-")
disk = shutil.copy(a.disk, os.path.join(tmp, "disk.adf"))   # the Amiga may write on it
conf = {
    "use_gui": "no", "kickstart_rom_file": kick, "floppy0": disk, "nr_floppies": 1,
    "cpu_model": 68020 if a.aga else 68000, "cpu_24bit_addressing": "true", "chipset": "aga" if a.aga else "ocs",
    "cpu_speed": "real", "cycle_exact": "false" if a.aga else "true",
    "chipmem_size": 4 if a.aga else 1, "bogomem_size": 0 if a.aga else 2, "ntsc": "false",
    "sound_output": "none", "gfx_width_windowed": 720, "gfx_height_windowed": 568, "gfx_fullscreen_amiga": "false",
    "gfx_lores": "false", "gfx_resolution": "hires", "gfx_linemode": "double", "gfx_center_horizontal": "none",
    "gfx_api": "directdraw", "floppy_speed": 800, "warp": "true" if a.warp else "false", "joyport0": "mouse", "joyport1": "kbd1",
    "win32.start_not_captured": "yes", "win32.active_capture_automatically": "false",
}
cfg = os.path.join(tmp, "l68kn.uae")
open(cfg, "w").write("".join(f"{k}={v}\n" for k, v in conf.items()))
p = subprocess.Popen([exe, "-f", cfg])

user = ctypes.windll.user32
user.SetProcessDPIAware()
def window():
    found = []
    def each(h, _):
        pid = wt.DWORD()
        user.GetWindowThreadProcessId(h, ctypes.byref(pid))
        r = wt.RECT()
        user.GetClientRect(h, ctypes.byref(r))
        if pid.value == p.pid and user.IsWindowVisible(h) and r.right > 300:
            found.append(h)
        return True
    user.EnumWindows(ctypes.WINFUNCTYPE(ctypes.c_bool, wt.HWND, wt.LPARAM)(each), 0)
    return found[0] if found else None

from PIL import ImageGrab
start = time.time()
try:
    for i, s in enumerate(a.seconds.split(",")):
        while time.time() - start < float(s):
            if p.poll() is not None:
                sys.exit(f"WinUAE stopped with code {p.returncode}")
            time.sleep(0.1)
        h = window()
        if not h:
            sys.exit("no WinUAE window")
        name = f"{a.out}-{i}.png" if "," in a.seconds else f"{a.out}.png"
        ImageGrab.grab(window=h).save(name)
        print(name)
finally:
    if not a.stay:
        p.terminate()
        p.wait()
        shutil.rmtree(tmp, ignore_errors=True)
