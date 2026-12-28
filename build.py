"""Build the native Windows x64 game, with no crates and no network access."""
from pathlib import Path
import subprocess as sp
import sys
import os
ROOT=Path(__file__).resolve().parent
os.chdir(ROOT)
def cmd(*args):
    return sp.check_output(args,text=True).strip()
def build(lab=False,full=False,out=None,opt=None,rows=15,packet=True,silent_probe=False,hd=None):
    if hd is None:
        hd = not lab
    if opt is None:
        # -Os keeps the HD renderer close to -O3 speed without its larger code pages.
        opt = "s" if hd else "z"
    ext='.dll' if lab else '.exe'
    if lab:
        prefix = ('hdref' if full else 'hd') if hd else ('full' if full else 'game')
    else:
        prefix = 'game' if hd else 'lite'
    dest = Path(out) if out else ROOT/(prefix+ext)
    if hd:
        rows=270
        packet=False
    if full:rows=270;packet=False
    libs=Path(cmd('rustc','+stable-x86_64-pc-windows-gnu','--print','target-libdir'))/'self-contained'
    assert (libs/'libkernel32.a').exists()
    flags=['--edition=2021','-Cpanic=abort','-Copt-level='+opt,'-Clto=fat','-Ccodegen-units=1',
        '-Clinker=rust-lld','-Clink-arg=/entry:'+('dll_start' if lab else 'start'),
        '-Clink-arg=/nodefaultlib','-Clink-arg=/opt:ref,icf','-Clink-arg=/subsystem:windows',
        '-Cstrip=symbols','-Cdebuginfo=0','-Clink-arg=/debug:none','-Clink-arg=/Brepro']
    for lib in ('kernel32','user32','gdi32','msvcrt'):
        flags.append('-Clink-arg='+str(libs/f'lib{lib}.a'))
    if hd: flags+=['--cfg','hd']
    if full: flags+=['--cfg','full_depth']
    if rows!=270:flags+=['--cfg','rows'+str(rows)]
    if packet: flags+=['--cfg','packet']
    if silent_probe:flags+=['--cfg','silent_probe']
    if lab: flags+=['--cfg','lab','--crate-type=cdylib']
    if not lab and (ROOT/'src'/'icon.res').exists():
        flags+=['-Clink-arg='+str(ROOT/'src'/'icon.res')]
    sp.run(['rustc','+stable-x86_64-pc-windows-msvc','src/main.rs',*flags,'-o',dest],check=True)
    print(dest.name,dest.stat().st_size,'bytes')
if __name__=='__main__':
    lab='--lab' in sys.argv
    if '--hd' in sys.argv and '--lite' in sys.argv:
        raise SystemExit("Choose --hd or --lite")
    high = '--hd' in sys.argv or (not lab and '--lite' not in sys.argv)
    build(lab,'--full' in sys.argv,hd=high,silent_probe='--silent-probe' in sys.argv)
