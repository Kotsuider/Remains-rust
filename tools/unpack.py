"""Local research export. Run from anywhere with Python 3.12 and FFDec."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import xml.etree.ElementTree as ET
import zlib

ROOT = Path(__file__).resolve().parents[1]
NAMES = "pfe pfe60 sprite sprite1 texture texture1 sound sound_unit sound_weapon".split()
TAGS = {2:"shape", 22:"shape", 32:"shape", 83:"shape", 6:"image", 20:"image",
        21:"image", 35:"image", 36:"image", 90:"image", 39:"sprite", 14:"sound",
        46:"morph", 84:"morph", 87:"binary", 82:"abc", 76:"symbols", 75:"font",
        10:"font", 48:"font", 91:"font4", 11:"text", 33:"text", 37:"editText"}


def digest(path):
    with path.open("rb") as src:
        return hashlib.file_digest(src, "sha256").hexdigest()


def inventory(path, folder):
    b = path.read_bytes()
    signature, version, size = struct.unpack_from("<3sBI", b)
    if signature == b"CWS":
        b = b"FWS" + b[3:8] + zlib.decompress(b[8:])
    if b[:3] != b"FWS" or len(b) != size:
        raise ValueError(f"Unsupported SWF or size mismatch: {path}")
    pos = 8 + (5 + 4 * (b[8] >> 3) + 7) // 8
    fps, frames = struct.unpack_from("<HH", b, pos)
    pos += 4
    counts = Counter()
    ids = {k: set() for k in ("sound", "image", "sprite")}
    timeline = folder / "DefineSprite"
    while pos < len(b):
        header, = struct.unpack_from("<H", b, pos)
        pos += 2
        kind, length = header >> 6, header & 63
        if length == 63:
            length, = struct.unpack_from("<I", b, pos)
            pos += 4
        if pos + length > len(b):
            raise ValueError(f"Truncated tag in {path}")
        counts[TAGS.get(kind, str(kind))] += 1
        if TAGS.get(kind) in ids:
            ids[TAGS[kind]].add(struct.unpack_from("<H", b, pos)[0])
        if kind == 39:
            timeline.mkdir(exist_ok=True)
            symbol, = struct.unpack_from("<H", b, pos)
            (timeline / f"{symbol}.bin").write_bytes(b[pos:pos+length])
        pos += length
        if kind == 0:
            break
    if not counts["0"]:
        raise ValueError(f"Missing End tag: {path}")
    for kind, sub in [("image","images"), ("sound","sounds"), ("sprite","DefineSprite")]:
        files = [p for p in (folder/sub).glob("*") if p.is_file()]
        # FFDec also emits a header-only WAV for SoundStreamHead2.
        actual = [int(p.stem.split("_")[0]) for p in files
                  if not (p.name == "-1.wav" and p.stat().st_size == 44)]
        if set(actual) != ids[kind] or len(actual) != counts[kind]:
            raise ValueError(f"Check {folder}/{sub} against {counts[kind]} tags")
    return dict(version=version, fps=fps/256, frames=frames, tags=counts)


def tables(folder, path):
    raw = path.read_bytes()
    out = folder / "tables"
    out.mkdir(exist_ok=True)
    counts = {}
    for src in sorted((folder / "scripts/fe").rglob("*.as")):
        code = src.read_text(encoding="utf-8-sig")
        for name, xml, _ in re.findall(r"(\w+):XML = (<(\w+)>.*?</\3>)\s*;", code, re.S):
            if src.stem == "Ctr":
                # Retain symbolic keyboard constants, never evaluate E4X.
                xml = re.sub(r"Keyboard\s+\.", "Keyboard.", xml)
                xml = re.sub(r"=\{(Keyboard\.\w+)\}", r'="\1"', xml)
            elif xml.encode() not in raw and xml.replace("\n", "\r\n").encode() not in raw:
                raise ValueError(f"XML literal mismatch: {src}/{name}")
            root = ET.fromstring(xml)
            key = f"{src.stem}.{name}"
            (out / f"{key}.xml").write_text(xml, encoding="utf8")
            counts[key] = Counter(child.tag for child in root)
    for key in ("AllData.d", "GameData.d", "Snd.d"):
        if not counts.get(key):
            raise ValueError(f"Missing {key}")
    return counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--game", type=Path, default=os.environ.get("REMAINS_GAME"),
                        help="Path to the game installation (defaults to REMAINS_GAME)")
    parser.add_argument("--ffdec", type=Path, default=Path(r"C:\Program Files (x86)\FFDec\ffdec-cli.jar"))
    parser.add_argument("--out", type=Path, default=ROOT / "extracted")
    parser.add_argument("--index-only", action="store_true", help="Use an existing matching FFDec export")
    args = parser.parse_args()
    if not args.game:
        parser.error("Supply --game or set REMAINS_GAME to the game directory")
    game, out = args.game.resolve(), args.out.resolve()
    if out.is_relative_to(game):
        parser.error("Choose an output folder outside the installation")
    out.mkdir(parents=True, exist_ok=True)
    if not args.index_only and any(out.iterdir()):
        parser.error("Use a fresh --out directory for a new export")
    report = {"swf": {}, "external": {}, "rooms": {}}
    for name in NAMES:
        path = game / (name + ".swf")
        folder = out / name
        if not args.index_only:
            types = "image,binaryData,symbolClass,font,sound,shape,morphshape,script,text"
            with (out / f"{name}.log").open("wb") as log:
                subprocess.run(["java", "-Xmx4g", "-jar", str(args.ffdec), "-export",
                                types, str(folder), str(path)], stdout=log,
                               stderr=subprocess.STDOUT, check=True)
        if not folder.is_dir():
            raise FileNotFoundError(folder)
        entry = inventory(path, folder)
        entry["sha256"] = digest(path)
        if name.startswith("pfe"):
            entry["tables"] = tables(folder, path)
        entry["files"] = Counter(p.suffix for p in folder.rglob("*") if p.is_file())
        report["swf"][name] = entry
        print(name, entry["files"])
    for pattern in ("Rooms/*.xml", "Music/**/*.mp3", "text_*.xml", "lang.xml", "application.xml"):
        for path in sorted(game.glob(pattern)):
            rel = path.relative_to(game)
            dest = out / "external" / rel
            dest.parent.mkdir(exist_ok=True, parents=True)
            shutil.copyfile(path, dest)
            report["external"][rel.as_posix()] = digest(dest)
            if rel.parts[0] == "Rooms":
                rooms = ET.parse(dest).findall("room")
                report["rooms"][path.stem] = len(rooms)
    lands = ET.parse(out / "pfe/tables/GameData.d.xml").findall("land")
    report["lands"] = [[land.get("id"), land.get("file")] for land in lands]
    report["missing_rooms"] = sorted({v for _, v in report["lands"] if v} - report["rooms"].keys())
    (out / "index.json").write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf8")
    print(len(lands), "lands,", sum(report["rooms"].values()), "room entries, missing:", report["missing_rooms"])


if __name__ == "__main__":
    main()
