# Package direct GTK4 Borno on Ubuntu

Build on Ubuntu 24.04 **amd64** using Rust 1.85+ with Clippy and rustfmt,
Python 3.10+, git, C compiler, pkg-config, GTK4 development headers, pinning
the relevant GTK/Pango/Fontconfig dependencies for the final module, binutils,
and dpkg build tools.

```sh
python3 -B -m unittest discover -s packaging/debian -p 'test_*.py'
python3 -B packaging/debian/build.py --qa-only --version '0.2.1~qa1' --output-dir /tmp/borno-packages
```

The command above builds a disposable **QA-only** package and is not a
release. Use a new version and an exact clean commit for any future release.
The builder exports only tracked files, runs standalone Rust and GTK4 checks, and
checks the direct module's ABI, GIO entry points, placement and separate source
notices. It bundles the Guide, CLI, original licensed Bornomala fonts, and
corresponding source. The module is built as a shared library in GTK4’s
multiarch input-module directory; no GTK cache, preferences, system fonts,
session profile, IBus engine/descriptor or installation scripts are installed.

## Upgrade contract

The package name deliberately stays **borno-ibus**, so installing a newer
file upgrades an earlier version instead of installing alongside it. The
new package does **not** install or start IBus and does not depend on it. It
removes the old package-owned binary and descriptor through dpkg’s normal
upgrade rules. It does not edit input-source or account preferences. If old
sources still appear, switch to another input source, remove the old Borno
entries in Settings, then save work and sign out/in once. Use Borno Guide
to opt in to GTK4 rather than re-adding an IBus source.

In a disposable Ubuntu verification VM only, test upgrade and removal with
these explicitly supplied local artifacts:

```sh
sudo python3 -B packaging/debian/verify_migration.py --old OLD.deb --new NEW.deb
```

The verifier only unpacks Borno packages without control scripts into a fresh
temporary dpkg root and writes the dpkg log there. Root is needed to
apply the archive’s file ownership. It checks that the legacy executable and descriptor were
present before upgrade, are absent afterwards, and that the new module and
Guide are removed by uninstall. This is not configuration or system install.

Use `--qa-only` with a distinct version containing `~qa` to exercise migration
while native layout, lookup, or Guide integration is unfinished. Do not
distribute such a fixture. Before distributing a candidate, install **the
exact checksummed package** on disposable Noble. Verify no-default activation,
user opt-in and restore, real native composition and candidates, masked fields
even when they become hidden while focused, explicit password/PIN/private
controls, and supported toolkit coverage. A successful GIO load alone is not
a successful desktop test.

## Source licensing

The builder requires the first-party license and exact [original-author MIT
rule, license and table checks](../../crates/borno-core/data/avro/NOTICE.md).
It rejects retired rule data and the old IBus implementation. Packages carry
the verbatim MIT Avro inputs and notice and their matching source archive.
Khipro, XKB, dictionary data and Bornomala terms are included separately.
The package build does not change upstream licenses.
