#!/usr/bin/env python3
"""Build a staged Borno amd64 package from a clean, integrated Git checkout."""

import argparse
import email.utils
import gzip
import hashlib
import io
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import zipfile


PACKAGE = "borno-ibus"
OWNER = "Borno development builds <maintainer@borno.invalid>"
MODULE = "usr/lib/x86_64-linux-gnu/gtk-4.0/4.0.0/immodules/libim-borno-gtk4.so"
LEGACY_PATHS = {"usr/libexec/borno-ibus", "usr/share/ibus/component/borno.xml"}
GUIDE = "usr/bin/borno-guide"
DOC = f"usr/share/doc/{PACKAGE}"
DEPS = (
    "libc6 (>= 2.39), libgcc-s1, libglib2.0-0t64 (>= 2.80), "
    "libgtk-4-1 (>= 4.14), libpango-1.0-0, libpangocairo-1.0-0, libpangoft2-1.0-0, libfontconfig1, "
    "gsettings-desktop-schemas, python3, python3-gi, gir1.2-gtk-3.0, gir1.2-gtk-4.0"
)
GUI_DATA = (
    "usr/share/borno/guide/",
    "usr/share/icons/hicolor/scalable/apps/org.borno.Guide.svg",
    "usr/share/applications/org.borno.Guide.desktop",
)
AVRO_DATA = "crates/borno-core/data/avro"
# Exact original-author libavrophonetic bytes, not any legacy source.
AVRO_PINNED_FILES = {
    "LICENSE-MIT.txt": "40df57ad96bd9377a2c6c2ddd50e7c6b85cc7e669ad0d20cc4f6a2c3f45b4cb1",
    "rules_source.go": "c2da76ec8a3a69f193efeadd37ccbaa123c5bf48672fad947c59623eb873b629",
    "bn_character.go": "0f74c8ff8eaa1bef53e5c38a378a1b0df944975d0df016cd4771d44503635df8",
}
AVRO_ASSETS = frozenset((*AVRO_PINNED_FILES, "NOTICE.md"))
AVRO_TABLE = "crates/borno-core/src/avro/table.rs"
AVRO_TABLE_SHA = "422ac8fb7792ec4dac786727f6d3a83cd98085ede69451a94fc33d46a60f89c6"
LEGACY_AVRO_FILES = (
    f"{AVRO_DATA}/MPL-1.1.txt", f"{AVRO_DATA}/data.json",
    f"{AVRO_DATA}/UPSTREAM-LICENSE.md", f"{AVRO_DATA}/LICENSE-EXHIBIT-A.txt",
    f"{AVRO_DATA}/patterns.rs", f"{AVRO_DATA}/LICENSE-OKKHOR-MIT.txt",
)
LEGACY_IBUS_SOURCE = "adapters/ibus"
EXACT_FILES = {
    MODULE, GUIDE, "usr/libexec/borno/borno",
    GUI_DATA[1], GUI_DATA[2], "DEBIAN/control", "DEBIAN/md5sums",
}


def run(argv, *, cwd=None, env=None, capture=False):
    return subprocess.run(argv, cwd=cwd, env=env, check=True, stdout=subprocess.PIPE if capture else None)


def git(repo, *args):
    return run(["git", "-C", str(repo), *args], capture=True).stdout


def file_hash(path, algorithm):
    digest = algorithm()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def sha256(path):
    return file_hash(path, hashlib.sha256)


def license_policy(src):
    """Known combined-artifact guard; it does not infer legal compatibility."""
    first_party = src / "LICENSE"
    if not first_party.is_file():
        raise ValueError("Missing verified root LICENSE for the new distribution")
    if "GNU GENERAL PUBLIC LICENSE" not in first_party.read_text(encoding="utf-8").upper():
        raise ValueError("First-party GPL notice missing")
    if any((src / path).exists() or (src / path).is_symlink() for path in LEGACY_AVRO_FILES):
        raise ValueError("Retired Avro rule material cannot appear in this distribution")
    if (src / LEGACY_IBUS_SOURCE).exists() or (src / LEGACY_IBUS_SOURCE).is_symlink():
        raise ValueError("The retired IBus runtime is not part of the direct GTK4 source")
    avro = src / AVRO_DATA
    for name, expected in AVRO_PINNED_FILES.items():
        path = avro / name
        if not path.is_file() or path.is_symlink() or sha256(path) != expected:
            raise ValueError(f"Pinned MIT Avro source or license does not match: {name}")
    if avro.is_symlink() or {path.name for path in avro.iterdir()} != AVRO_ASSETS:
        raise ValueError("The Avro source directory must contain only approved MIT files and notice")
    notice = avro / "NOTICE.md"
    if not notice.is_file() or notice.is_symlink() or not notice.stat().st_size:
        raise ValueError("Missing Avro source attribution")
    table = src / AVRO_TABLE
    if not table.is_file() or table.is_symlink() or sha256(table) != AVRO_TABLE_SHA:
        raise ValueError("Generated Avro table does not match the verified MIT source")
    return first_party


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(data, bytes):
        path.write_bytes(data)
    else:
        path.write_text(data, encoding="utf-8")
    path.chmod(0o644)


def safe_git_member(name):
    path = PurePosixPath(name)
    # Reject escaping paths, repository metadata, unexpected persistent caches,
    # and raw customer data. The package needs the tracked corresponding source.
    if path.is_absolute() or ".." in path.parts or ".git" in path.parts:
        return False
    if not path.parts or path.parts[0] in {"target", "build", "node_modules", "macos"}:
        return False
    return not any(part in {".env", ".DS_Store"} or part.startswith(".env.") for part in path.parts)


def export_source(repo, commit, root):
    source = git(repo, "archive", "--format=tar", commit)
    with tarfile.open(fileobj=io.BytesIO(source), mode="r:") as archive:
        for member in archive:
            if not safe_git_member(member.name) or not (member.isfile() or member.isdir()):
                raise ValueError(f"Cannot package source member: {member.name}")
            out = root / member.name
            if member.isdir():
                out.mkdir(parents=True, exist_ok=True)
                continue
            content = archive.extractfile(member)
            if content is None:
                raise ValueError(f"Missing tracked bytes: {member.name}")
            write(out, content.read())
            out.chmod(0o755 if member.mode & 0o111 else 0o644)


def validate_elf(path):
    header = run(["readelf", "-hW", str(path)], capture=True).stdout.decode("utf-8")
    if "ELF64" not in header or "X86-64" not in header.upper():
        raise ValueError(f"Not an amd64 ELF executable: {path.name}")
    dynamic = run(["readelf", "-dW", str(path)], capture=True).stdout.decode("utf-8")
    if "(RPATH)" in dynamic or "(RUNPATH)" in dynamic:
        raise ValueError(f"Loader paths should not be embedded: {path.name}")
    versions = run(["readelf", "-VW", str(path)], capture=True).stdout.decode("utf-8")
    needed = {tuple(map(int, v.split("."))) for v in re.findall(r"\bGLIBC_(\d+(?:\.\d+)+)\b", versions)}
    if not needed or max(needed) > (2, 39) or "GLIBC_PRIVATE" in versions:
        raise ValueError(f"{path.name} cannot target the Ubuntu 24.04 glibc baseline")


def validate_module(path):
    validate_elf(path)
    header = run(["readelf", "-hW", str(path)], capture=True).stdout.decode("utf-8")
    dynamic = run(["readelf", "-dW", str(path)], capture=True).stdout.decode("utf-8")
    symbols = run(["readelf", "--dyn-syms", "-W", str(path)], capture=True).stdout.decode("utf-8")
    if not re.search(r"(?m)^\s*Type:\s*DYN\b", header) or "libgtk-4.so.1" not in dynamic:
        raise ValueError("Expected a native GTK4 shared library")
    if "libibus" in dynamic.lower():
        raise ValueError("The direct GTK4 module must not link to IBus")
    for export in ("g_io_module_load", "g_io_module_unload", "g_io_module_query"):
        if not re.search(rf"(?m)^\s*\d+:.*\bGLOBAL\s+DEFAULT\s+(?!UND\b)\S+\s+{export}$", symbols):
            raise ValueError(f"Missing GIO module export: {export}")


def approved_file(rel):
    return rel not in LEGACY_PATHS and (rel in EXACT_FILES or rel.startswith((GUI_DATA[0], f"{DOC}/")))


def validate_payload(root, with_control):
    expected = set(EXACT_FILES) - (set() if with_control else {"DEBIAN/control", "DEBIAN/md5sums"})
    found = set()
    for path in root.rglob("*"):
        rel = path.relative_to(root).as_posix()
        if path.is_symlink() or not (path.is_file() or path.is_dir()):
            raise ValueError(f"Unapproved package entry: {rel}")
        if path.is_dir():
            if not any(f.startswith(rel + "/") for f in expected) and not any(
                prefix.startswith(rel + "/") or rel.startswith(prefix)
                for prefix in (GUI_DATA[0], f"{DOC}/")
            ):
                raise ValueError(f"Unapproved package directory: {rel}")
            path.chmod(0o755)
            continue
        if not approved_file(rel) or (rel.startswith("DEBIAN/") and not with_control):
            raise ValueError(f"Unapproved package file: {rel}")
        if path.stat().st_mode & (stat.S_ISUID | stat.S_ISGID | stat.S_ISVTX):
            raise ValueError(f"Special permission bits in package: {rel}")
        found.add(rel)
        mode = 0o755 if rel in {GUIDE, "usr/libexec/borno/borno"} else 0o644
        path.chmod(mode)
    if missing := (expected - found):
        raise ValueError(f"Missing required package files: {sorted(missing)}")
    for asset in ("Bornomala-OFL-1.0.txt", "Bornomala-NOTICE.md", "linux-guide.md", "README.Debian", "BUILD-SOURCE", "FIRST-PARTY-LICENSE", "corresponding-source.zip"):
        if not (root / DOC / asset).is_file():
            raise ValueError(f"Missing package document: {asset}")
    for name, expected_hash in AVRO_PINNED_FILES.items():
        path = root / DOC / "upstream" / "avro" / name
        if not path.is_file() or sha256(path) != expected_hash:
            raise ValueError(f"Missing exact packaged MIT Avro source or license: {name}")
    if not (root / DOC / "upstream" / "avro" / "NOTICE.md").is_file():
        raise ValueError("Missing packaged Avro source attribution")
    validate_module(root / MODULE)
    validate_elf(root / "usr/libexec/borno/borno")


def docs(src, root, repo, version, commit, tree, epoch, report):
    destination = root / DOC
    package_source = destination / "corresponding-source.zip"
    write(package_source, git(repo, "archive", "--format=zip", "--prefix=BornoLinux/", commit))
    with zipfile.ZipFile(package_source) as archive:
        if archive.testzip() is not None:
            raise ValueError("Invalid corresponding source archive")
        if not all(safe_git_member(name.removeprefix("BornoLinux/")) or name == "BornoLinux/" for name in archive.namelist()):
            raise ValueError("Invalid corresponding source filenames")
    write(destination / "FIRST-PARTY-LICENSE", license_policy(src).read_bytes())
    avro_data = src / AVRO_DATA
    for name in sorted(AVRO_ASSETS):
        write(destination / "upstream" / "avro" / name, (avro_data / name).read_bytes())
    notices = {
        "Khipro-NOTICE.md": "crates/borno-core/data/khipro/NOTICE.md",
        "Khipro-bn-khipro.mim": "crates/borno-core/data/khipro/bn-khipro.mim",
        "XKB-COPYING.txt": "crates/borno-core/data/fixed/XKB-COPYING.txt",
        "XKB-PROVENANCE.md": "crates/borno-core/data/fixed/PROVENANCE.md",
        "dictionary-NOTICE.md": "data/bn/NOTICE.md",
        "dictionary-manifest.json": "data/bn/borno-bn-v1.json",
    }
    for dst, origin in notices.items():
        write(destination / "upstream" / dst, (src / origin).read_bytes())
    write(destination / "SOURCE-PROVENANCE.md", (src / "SOURCE-PROVENANCE.md").read_bytes())
    write(destination / "GTK4-Input-Guide.md", (src / "adapters/gtk4/README.md").read_bytes())
    write(destination / "README.Debian", f"""Borno {version} (amd64) — direct GTK4 module and Guide for Ubuntu 24.04

This package keeps the legacy Debian package ID borno-ibus solely for
upgrades. It no longer installs an IBus process or source descriptor.
It does not modify desktop settings, select a keyboard, or start a service.

If you used an older IBus Borno preview, select another system input
source and remove any old Borno entries from Settings → Keyboard → Input
Sources. After installing this upgrade, save your work and sign out and
back in to unload any old IBus process. Do not add the old sources again.

Open Borno Guide → Set Up to explicitly enable or undo the direct GTK4
module, and choose a layout in the Guide. Restart affected GTK4 apps.
Supported GTK editors and privacy limits are described in linux-guide.md.
This package does not set up non-GTK4 apps or arbitrary GNOME input sources.

Exact build source and binary hashes: BUILD-SOURCE.
Corresponding source and third-party terms: corresponding-source.zip and upstream/.
There are no maintainer scripts in this package.
""")
    write(destination / "copyright", """See FIRST-PARTY-LICENSE for Borno's first-party terms; third-party terms are retained separately.

Bundled or derived third-party works and their corresponding source:
* Avro: see upstream/avro/ and corresponding-source.zip for the specific backend and terms.
* Khipro Classic: MIT rule-data notice.
* National/Jatiya and Probhat: attributed XKB source and terms.
* Dictionary: pinned Bengali text package, CC0; see manifest and notice.
* Bornomala: SIL OFL 1.0, with exact Codepotro attribution.

See upstream/, the separately bundled Bornomala notices, and corresponding-source.zip.
""")
    write(destination / "BUILD-SOURCE", "\n".join([
        f"Commit: {commit}",
        f"Git tree: {tree}",
        f"Verification: {report}",
        f"{sha256(package_source)}  corresponding-source.zip",
        f"{sha256(root / MODULE)}  /{MODULE}",
        f"{sha256(root / 'usr/libexec/borno/borno')}  /usr/libexec/borno/borno",
        "",
    ]))
    changelog = f"""{PACKAGE} ({version}) unstable; urgency=medium

  * Replace the withdrawn Borno IBus preview with the direct GTK4 module and Guide.
  * See BUILD-SOURCE and README.Debian for verification and supported routes.

 -- {OWNER}  {email.utils.formatdate(epoch, usegmt=False)}
"""
    write(destination / "changelog.Debian.gz", gzip.compress(changelog.encode("utf-8"), mtime=epoch))


def controls(root, version):
    files = sorted(f for f in root.rglob("*") if f.is_file() and not f.is_symlink())
    installed = (sum(f.stat().st_size for f in files) + 1023) // 1024
    write(root / "DEBIAN/control", f"""Package: {PACKAGE}
Version: {version}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: {OWNER}
Installed-Size: {installed}
Depends: {DEPS}
Description: Offline Bengali GTK4 input module and Borno Guide
 Direct GTK4 input with an opt-in Guide. Retains the borno-ibus package
 name for upgrades, but no longer ships an IBus engine or input source.
 No user settings are changed and no service is started on installation.
""")
    rows = []
    for path in files:
        with path.open("rb") as data:
            digest = hashlib.md5(usedforsecurity=False)
            for chunk in iter(lambda: data.read(1024 * 1024), b""):
                digest.update(chunk)
        digest = digest.hexdigest()
        rows.append(f"{digest}  {path.relative_to(root).as_posix()}")
    write(root / "DEBIAN/md5sums", "\n".join(rows) + "\n")


def build(args):
    if sys.platform != "linux" or platform.machine() != "x86_64":
        raise ValueError("Build this amd64 package on a Linux x86_64 computer")
    for name in ("git", "cargo", "make", "dpkg-deb", "dpkg", "readelf"):
        if not shutil.which(name):
            raise ValueError(f"Missing build tool: {name}")
    if not re.fullmatch(r"[0-9][0-9A-Za-z.+~-]*", args.version):
        raise ValueError("Invalid Debian package version")
    run(["dpkg", "--validate-version", args.version])
    run(["dpkg", "--compare-versions", args.version, "gt", "0.2.0~preview3"])
    if args.qa_only and "~qa" not in args.version:
        raise ValueError("A migration fixture needs ~qa in its version and is not for distribution")
    repo = args.repository.resolve()
    if Path(git(repo, "rev-parse", "--show-toplevel").decode().strip()).resolve() != repo:
        raise ValueError("--repository must be the Git checkout root")
    if git(repo, "status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("Commit or move local edits before building an exact release")
    commit = git(repo, "rev-parse", "HEAD").decode().strip()
    tree = git(repo, "rev-parse", "HEAD^{tree}").decode().strip()
    epoch = int(git(repo, "show", "-s", "--format=%ct", commit))
    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    target = output / f"{PACKAGE}_{args.version}_amd64.deb"
    if target.exists() or target.is_symlink():
        raise ValueError(f"Will not replace an existing package: {target.name}")
    env = dict(os.environ, SOURCE_DATE_EPOCH=str(epoch), CARGO_NET_OFFLINE="true", LC_ALL="C.UTF-8")

    with tempfile.TemporaryDirectory(prefix="borno-deb-") as directory:
        temp = Path(directory)
        src = temp / "source"
        native = temp / "native"
        payload = temp / "payload"
        payload.mkdir()
        export_source(repo, commit, src)
        license_policy(src)
        required = [
            "companion/stage.py", "adapters/gtk4/borno_gtk4.c",
            "adapters/gtk4/borno_gtk4_config.c", "adapters/gtk4/borno_gtk4_lookup.c",
            "data/bn/borno-bn-v1.tsv",
        ]
        if args.qa_only:
            required = required[:2]
        for expected in required:
            if not (src / expected).is_file():
                raise ValueError(f"Integrated feature required before packaging: {expected}")
        env["CARGO_TARGET_DIR"] = str(native / "cargo")
        run(["make", "verify"], cwd=src, env=env)
        run(["make", "-C", "adapters/gtk4", "check", f"BUILD={native / 'gtk4'}"], cwd=src, env=env)
        run([
            "cargo", "build", "--locked", "--offline", "--release",
            "--target-dir", str(native / "cargo"), "-p", "borno-linux", "--bin", "borno"
        ], cwd=src, env=env)
        borno = native / "cargo/release/borno"
        if run([str(borno), "ami"], capture=True, env=env).stdout.decode().strip() != "আমি":
            raise ValueError("Native CLI composition smoke failed")
        module = native / "gtk4/libim-borno-gtk4.so"
        write(payload / MODULE, module.read_bytes())
        run([
            sys.executable, "companion/stage.py", "--destdir", str(payload), "--engine", str(borno)
        ], cwd=src, env=env)
        docs(src, payload, repo, args.version, commit, tree, epoch, "make verify; GTK4 GIO load; native CLI; archive extraction" + ("; QA migration fixture, DO NOT DISTRIBUTE" if args.qa_only else ""))
        validate_payload(payload, with_control=False)
        controls(payload, args.version)
        validate_payload(payload, with_control=True)
        for path in [payload, *payload.rglob("*")]:
            os.utime(path, (epoch, epoch))
        built = temp / target.name
        run(["dpkg-deb", "--root-owner-group", "--build", str(payload), str(built)], env=env)
        run(["dpkg-deb", "--info", str(built)], env=env)
        extracted = temp / "unpacked"
        run(["dpkg-deb", "-x", str(built), str(extracted)], env=env)
        if any((extracted / path).exists() for path in LEGACY_PATHS):
            raise ValueError("A legacy IBus file was included")
        archived = (MODULE, GUIDE, f"{DOC}/corresponding-source.zip",
                    *(f"{DOC}/upstream/avro/{name}" for name in sorted(AVRO_ASSETS)))
        for expected in archived:
            if sha256(extracted / expected) != sha256(payload / expected):
                raise ValueError(f"Archive round-trip mismatch: {expected}")
        # Don't overwrite a previous release, even if another build has
        # created it while this one was compiling.
        with target.open("xb") as result, built.open("rb") as source:
            shutil.copyfileobj(source, result)
        print(f"{sha256(target)}  {target}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--version", required=True, help="Debian version newer than the withdrawn 0.2.0~preview3")
    parser.add_argument("--output-dir", required=True, type=Path)
    parser.add_argument("--qa-only", action="store_true", help="build a clearly versioned incomplete migration fixture; never distribute")
    try:
        build(parser.parse_args())
    except (OSError, ValueError, subprocess.CalledProcessError, zipfile.BadZipFile) as exc:
        print(f"Borno package not completed: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
