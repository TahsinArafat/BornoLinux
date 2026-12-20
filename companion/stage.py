#!/usr/bin/env python3
"""Stage the Borno Guide into a newly isolated .deb filesystem, never the live OS."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import sys

sys.dont_write_bytecode = True
from engine import EngineError, generate_map


SOURCE = Path(__file__).resolve().parent
APP = "org.borno.Guide"
FONT_FILES = {
    "Bornomala-Regular.ttf": "81f51206d317a23ba9839b180972ed1a2d8ebeaffaa36c047bf5988455d4b747",
    "Bornomala-Bold.ttf": "a03c11658a8273dd579992435e5f9406ab866eb6e1a6520e32de0e382df154bb",
    "OFL-1.0.txt": "259882c7f6fb33dea36d0655c4f30a3e9aa360a87dd75b4905ae8cfc03c24b2f",
    "NOTICE.md": None,
}
GUIDE_FILES = ("guide.py", "engine.py", "gnome_route.py", "preferences.py", "style.css")


class StagingError(RuntimeError):
    pass


def verified_fonts():
    fontdir = SOURCE / "fonts"
    if set(p.name for p in fontdir.iterdir()) != set(FONT_FILES):
        raise StagingError("expected both exact Bornomala faces and their notices")
    for filename, expected in FONT_FILES.items():
        path = fontdir / filename
        if not path.is_file() or path.is_symlink():
            raise StagingError(f"invalid font asset: {filename}")
        data = path.read_bytes()
        if expected and hashlib.sha256(data).hexdigest() != expected:
            raise StagingError(f"pinned font hash differs: {filename}")
        if not expected and (len(data) > 8192 or b"Copyright" not in data or b"Codepotro" not in data):
            raise StagingError("missing Codepotro font attribution")
    return fontdir


def require_elf(engine: Path):
    with engine.open("rb") as source:
        header = source.read(64)
    if len(header) != 64 or not header.startswith(b"\x7fELF\x02\x01") or (
            int.from_bytes(header[18:20], "little") not in (62, 183)):
        raise StagingError("the packaged Rust CLI must be an amd64 or arm64 Linux ELF executable")


def stage(destdir: Path, engine: Path) -> None:
    destdir = destdir.absolute()
    if not destdir.is_dir() or destdir.is_symlink() or destdir in (Path("/"), Path("/usr")):
        raise StagingError("choose an existing disposable .deb staging root")
    # Running your native cargo-built CLI is part of validating a supplied
    # build, never use an executable received from an unverified source.
    engine = engine.absolute()
    require_elf(engine)
    fonts = verified_fonts()
    mapping = generate_map(engine)
    files = {
        "usr/bin/borno-guide": SOURCE / "borno-guide",
        "usr/libexec/borno/borno": engine,
        f"usr/share/applications/{APP}.desktop": SOURCE / f"{APP}.desktop",
        f"usr/share/icons/hicolor/scalable/apps/{APP}.svg": SOURCE / f"{APP}.svg",
        "usr/share/doc/borno-ibus/linux-guide.md": SOURCE.parent / "docs" / "linux-guide.md",
        "usr/share/doc/borno-ibus/Bornomala-NOTICE.md": fonts / "NOTICE.md",
        "usr/share/doc/borno-ibus/Bornomala-OFL-1.0.txt": fonts / "OFL-1.0.txt",
    }
    for name in GUIDE_FILES:
        files[f"usr/share/borno/guide/{name}"] = SOURCE / name
    for name in FONT_FILES:
        files[f"usr/share/borno/guide/fonts/{name}"] = fonts / name
    map_file = destdir / "usr/share/borno/guide/fixed-maps.json"
    for target in (*(destdir / name for name in files), map_file):
        if target.exists() or target.is_symlink():
            raise StagingError("staging would overwrite an existing file")
        if not target.resolve().is_relative_to(destdir.resolve()):
            raise StagingError("staging path escaped its disposable directory")
    for target, source in files.items():
        path = destdir / target
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, path)
        path.chmod(0o755 if target.startswith(("usr/bin/", "usr/libexec/")) else 0o644)
    map_file.write_text(json.dumps(mapping, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
    map_file.chmod(0o644)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--destdir", required=True, type=Path)
    parser.add_argument("--engine", required=True, type=Path, help="built Linux borno CLI, not borno-ibus")
    args = parser.parse_args()
    try:
        stage(args.destdir, args.engine)
    except (EngineError, OSError, ValueError, StagingError) as error:
        print(f"Borno Guide staging: {error}", file=sys.stderr)
        return 1
    print("Staged Borno Guide, six layouts, four positional layers, and exact Bornomala notices.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
