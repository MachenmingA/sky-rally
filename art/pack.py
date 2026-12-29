"""Pack original Sprite Forge sheets into transparent per-row runs for Rust.

Rebuild with Python, Pillow, numpy, resvg-py and agent-sprite-forge at the
commit listed in art/README.md. No build tool is needed at game runtime.
"""
from pathlib import Path
import argparse
import hashlib
import json
import subprocess
import sys
from PIL import Image

HERE = Path(__file__).resolve().parent
SRC = HERE.parent / "src"
EFFECTS = ["cannon", "blast", "chain", "cryo", "razor", "pulse", "repair", "shatter", "link", "awaken"]
ITEMS = "cannon missiles arc blades escort frost magazine shell tractor armor detonate engine echo signal reactor clone stasis phoenix medkit rage energy".split()
ADMIRALS = ["ironwing", "twins", "stormeye", "hunter", "dawn", "vortex", "glacier", "starfire", "sovereign", "pod_on", "pod_off"]
# Match existing fixed material ramps. The flight palette also reserves 20
# previously unused sky entries for the precise baked effect colours.
ICON_COLORS = dict(k=1,K=0,n=2,t=3,g=4,w=5,W=6,y=7,o=8,r=9,m=10,c=11,p=12,C=13,v=14,R=15,
                   a=164,b=168,G=187,d=192,D=188,l=184,B=208,J=200,q=196,M=195,s=211,
                   i=209,f=205,h=165,z=185,L=179)
FX_COLORS = list(range(96, 116))
SCENERY = list(range(212,236)) + list(range(153,161))


def read(path):
    return json.loads(path.read_text(encoding="utf8"))


def checked(run, spec):
    meta = read(run / "codeart-meta.json")
    if meta["art_source"] != "code" or meta["placeholder"]:
        raise ValueError(f"Unexpected art source in {run}")
    if meta["spec_sha256"] != hashlib.sha256(spec.read_bytes()).hexdigest():
        raise ValueError(f"Stale bake for {spec.name}")
    if meta["qa"]["status"] != "pass":
        raise RuntimeError(meta["qa"]["checks"])


def bake(tool, out):
    scripts = tool.resolve() / "skills" / "codeart2d" / "scripts"
    for script, spec, name, flags in [
        ("fx_build", "sky.fx.json", "fx", ["--backend", "resvg_py", "--build-clips"]),
        ("render_pixelspec", "armory.pixelspec.json", "icons", ["--preview-scale", "4"]),
        ("render_pixelspec", "isles.pixelspec.json", "isles", ["--preview-scale", "4"]),
        ("render_pixelspec", "admirals.pixelspec.json", "admirals", ["--preview-scale", "4"]),
    ]:
        subprocess.run([sys.executable, "-B", str(scripts/(script+".py")), "--spec", str(HERE/spec),
                        "--output-dir", str(out/name), "--strict-qc", *flags], check=True)


def runs(path, colors, side):
    with Image.open(path) as src:
        if src.size != (side, side):
            raise ValueError(f"Unexpected frame size for {path}")
        src = src.convert("RGBA")
    lookup = {bytes.fromhex(k.lstrip('#')):v for k,v in colors.items()}
    packed = bytearray()
    for y in range(side):
        x = 0
        while x < side:
            color = src.getpixel((x,y))
            start = x
            while x < side and src.getpixel((x,y)) == color:
                x += 1
            if color[3] not in (0, 255):
                raise ValueError(f"Partial transparency at {path} ({start}, {y})")
            if color[3] != 0:
                packed.extend((start,y,x-start,lookup[bytes(color[:3])]))
    if not packed:
        raise ValueError(f"Empty sprite {path}")
    return packed


def pack(fx, icons, isles, admirals):
    scenery = HERE/'isles.pixelspec.json'
    checked(isles,scenery)
    specs = read(scenery)
    colors = list(specs['palette'].values())
    scene_map = dict(zip(colors, SCENERY, strict=True))
    fx_path = HERE / "sky.fx.json"
    icon_path = HERE / "armory.pixelspec.json"
    admiral_path = HERE / "admirals.pixelspec.json"
    checked(fx,fx_path)
    checked(icons,icon_path)
    checked(admirals,admiral_path)
    palette = read(fx_path)["palette"]
    fx_map = dict(zip(palette.values(), FX_COLORS, strict=True))
    icon_map = {v:ICON_COLORS[k] for k,v in read(icon_path)["palette"].items()}
    admiral_map = {v:ICON_COLORS[k] for k,v in read(admiral_path)["palette"].items()}
    clips = read(fx/"clips.json")["clips"]
    if list(clips) != EFFECTS:
        raise ValueError("Unexpected animation order")
    frames = [runs(icons/"base"/"frames"/(key+".png"),icon_map,32) for key in ITEMS]
    meta = []
    times = []
    for key in EFFECTS:
        clip = clips[key]
        at = len(frames)
        durations = clip["duration_ms"]
        total = sum(durations)
        if not durations or min(durations) <= 0 or total > 65535:
            raise ValueError(f"Invalid timeline for {key}")
        end = 0
        for frame,ms in zip(clip["frames"],clip["duration_ms"],strict=True):
            end += ms
            times.append(end)
            frames.append(runs(fx/"frames"/(frame+".png"),fx_map,72))
        hit = next(e["data"]["impactMs"] for e in clip["events"] if e["name"]=="hit")
        if not 0 <= hit < total:
            raise ValueError(f"Impact outside the timeline for {key}")
        meta.append((at, len(frames), total, hit))
    landmark_base = len(frames)
    props = ["beacon","mill","station","harbor","caldera","ruins","iceberg","tower","obelisk"]
    frames += [runs(isles/"base"/"frames"/(key+".png"),scene_map,48) for key in props]
    admiral_base = len(frames)
    frames += [runs(admirals/"base"/"frames"/(key+".png"),admiral_map,32) for key in ADMIRALS]
    # All runs are four bytes. No JSON parsing or file I/O during play.
    data = bytearray()
    offsets = [0]
    for frame in frames:
        data.extend(frame)
        offsets.append(len(data))
    source = [
        "// Generated by art/pack.py. Offsets refer to x, y, width, ink runs.",
        "const ART: &[u8] = include_bytes!(\"sprites.bin\");",
        "const COLORS: [u32; 20] = [" + ",".join("0x"+v[1:] for v in palette.values()) + "];",
        "const SCENERY: [u32; 32] = [" + ",".join("0x"+v[1:] for v in colors) + "];",
        "const LANDMARK_BASE: usize = %d;" % landmark_base,
        "const ADMIRAL_BASE: usize = %d;" % admiral_base,
        "const OFF: [usize; %d] = %s;" % (len(offsets),offsets),
        "const FX: [(usize,usize,u16,u16); %d] = %s;" % (len(meta),meta),
        "const END_MS: [u16; %d] = %s;" % (len(times),times),
    ]
    SRC.mkdir(exist_ok=True)
    (SRC/"sprites.bin").write_bytes(data)
    (SRC/"atlas.rs").write_bytes(("\n".join(source)+"\n").encode())
    print("Packed",len(frames),"frames,",len(data),"bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("forge",type=Path)
    parser.add_argument("output",type=Path,help="New directory inside the workspace")
    args = parser.parse_args()
    bake(args.forge,args.output)
    pack(args.output/"fx",args.output/"icons",args.output/"isles",args.output/"admirals")
