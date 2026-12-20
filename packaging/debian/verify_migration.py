#!/usr/bin/env python3
"""Check an approved old→new Borno upgrade in a disposable dpkg root only."""
import argparse
import os
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tarfile
import tempfile

from build import DOC, GUIDE, LEGACY_PATHS, MODULE, PACKAGE, approved_file, sha256

PREVIEW1_SHA256 = "153d58bf9e69c351173a1cf0c4e50d41a46b11b084e2c96fac01371eafddfc0d"


def run(*argv, capture=False):
    return subprocess.run(argv, check=True, capture_output=capture, text=True).stdout


def inspect_tar(deb, arg, allowed_file):
    count = size = 0
    with subprocess.Popen(("dpkg-deb", arg, str(deb)), stdout=subprocess.PIPE) as proc:
        try:
            with tarfile.open(mode="r|*", fileobj=proc.stdout) as tar:
                for member in tar:
                    path = PurePosixPath(member.name)
                    if path.is_absolute() or ".." in path.parts or not (member.isfile() or member.isdir()):
                        raise ValueError("Archive contained a link, special file or escaping path")
                    count += 1
                    size += member.size
                    if count > 1000 or size > 100 * 1024 * 1024:
                        raise ValueError("Archive exceeded migration fixture limits")
                    if member.isfile() and not allowed_file(path.as_posix()):
                        raise ValueError(f"Unapproved archive file: {path}")
        finally:
            proc.stdout.close()
        if proc.wait() != 0:
            raise ValueError("Debian archive could not be read")


def inspect(deb, legacy):
    if not deb.is_file() or deb.is_symlink():
        raise ValueError("Select the exact local Debian archive, not a symlink")
    if legacy and sha256(deb) != PREVIEW1_SHA256:
        raise ValueError("The old archive is not the actually supplied preview1")
    name = run("dpkg-deb", "-f", str(deb), "Package", capture=True).strip()
    arch = run("dpkg-deb", "-f", str(deb), "Architecture", capture=True).strip()
    version = run("dpkg-deb", "-f", str(deb), "Version", capture=True).strip()
    if name != PACKAGE or arch != "amd64":
        raise ValueError("Not the expected Borno amd64 Debian package")
    inspect_tar(deb, "--ctrl-tarfile", lambda name: name in ("control", "md5sums"))
    old_paths = lambda name: name in LEGACY_PATHS or name.startswith(DOC + "/")
    inspect_tar(deb, "--fsys-tarfile", old_paths if legacy else approved_file)
    return version


def check(old, new):
    with tempfile.TemporaryDirectory(prefix="borno-package-upgrade-") as path:
        tmp = Path(path)
        first = inspect(old, legacy=True)
        later = inspect(new, legacy=False)
        run("dpkg", "--compare-versions", later, "gt", first)
        root = tmp / "disposable-root"
        admin = root / "var/lib/dpkg"
        admin.mkdir(parents=True)
        (admin / "status").touch()
        # Explicitly scoped dpkg sandbox. It never configures dependencies,
        # invokes package maintainer scripts or contacts the desktop.
        log = root / "var/log"
        log.mkdir(parents=True)
        invocation = ("dpkg", f"--root={root}", f"--log={log / 'dpkg.log'}")
        run(*invocation, "--unpack", str(old))
        for rel in LEGACY_PATHS:
            if not (root / rel).is_file():
                raise ValueError(f"Old package did not own expected file: {rel}")
        run(*invocation, "--unpack", str(new))
        for rel in LEGACY_PATHS:
            if (root / rel).exists():
                raise ValueError(f"Upgrade left unsafe legacy file: {rel}")
        for rel in (MODULE, GUIDE):
            if not (root / rel).is_file():
                raise ValueError(f"Upgrade omitted required direct GTK4 file: {rel}")
        run(*invocation, "--remove", PACKAGE)
        for rel in (MODULE, GUIDE, *LEGACY_PATHS):
            if (root / rel).exists():
                raise ValueError(f"Removal left package-owned file: {rel}")
        print(f"PASS: {first} → {later} removed legacy IBus files; new module and Guide cleanly uninstall")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--old", type=Path, required=True)
    parser.add_argument("--new", type=Path, required=True)
    args = parser.parse_args()
    if sys.platform != "linux":
        parser.exit(1, "Migration test needs Linux dpkg.\n")
    if os.geteuid() != 0:
        parser.exit(1, "Run this dpkg ownership test as root in a disposable Linux VM only.\n")
    try:
        check(args.old.absolute(), args.new.absolute())
    except (OSError, ValueError, subprocess.CalledProcessError, tarfile.TarError) as exc:
        parser.exit(1, f"Migration test failed: {exc}\n")


if __name__ == "__main__":
    main()
