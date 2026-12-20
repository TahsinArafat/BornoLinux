# Borno for Linux

Borno is an offline Bangla keyboard for Linux. The Rust engine powers both
the command-line converter and the Direct GTK4 input module. Borno Guide is a separate
native GTK app for learning the layouts, practicing in a scratch field, and
changing suggestion preferences.

## What works

This repository contains source, not a new installer. The offline CLI and
Guide support six layouts. Direct GTK4 is an optional, application-local
input route. It was tested in the earlier Ubuntu 24.04 amd64 preview with
stock visible, editable single-line `GtkEntry` and `GtkText` controls.
Masked, private and password fields use native GTK input. This source
snapshot does not claim a fresh desktop or package test.

Installing a separately verified package does not activate Borno. The
[setup guide](docs/linux-guide.md) explains how to opt in from Borno Guide,
test an ordinary GTK4 field with `ami` followed by Space (**আমি**), and
restore the previous setting. Do not add Borno under GNOME Input Sources:
this tree contains no IBus engine or descriptor.

GTK3, multiline editors including GNOME Text Editor, Qt, browsers and
Electron are outside the desktop scope, as are unsupported GTK builds and
other Ubuntu versions. Guide practice is independent of desktop input.

| Layout | What it does |
| --- | --- |
| Borno Phonetic | Borno's desktop Roman-key layout. |
| Avro Phonetic | Avro-compatible Roman-key layout. |
| Khipro Classic | Pinned desktop Khipro rules, not Khipro Dark. |
| National/Jatiya (XKB) | Positional layout, not claimed as BSTI certification. |
| Probhat (XKB) | Positional layout with AltGr support. |
| Latin pass-through | Leaves the application and active character mapping alone. |

## Word and emoji suggestions

The three phonetic layouts offer offline suggestions using Borno's
60,000-word Bengali dictionary. In Borno Phonetic, `bhalo` types **ভাল**.
Use **Down**, then **Enter**, to pick **ভালো**, or use **Space** to keep
what you typed. `kanna` offers an optional 😢. Nothing is auto-corrected
or replaced by emoji. Fixed layouts and Latin do not use this popup.
[Candidate controls and privacy](docs/linux-guide.md#suggestions-and-emoji).

## Build the command line

Requires Rust 1.85 or newer. The Rust CLI has no external crate dependencies.

```sh
cargo build --release --locked --offline
./target/release/borno 'ami'
# আমি
printf 'bhalo\n' | ./target/release/borno --layout avro
# ভাল
./target/release/borno --layout national 'fhQVh'
./target/release/borno --layout probhat 'baLla'
# বাংলা (both, using different physical positions)
```

The command-line fixed layouts read **US ANSI key labels**, not physical Linux
events. It can also [replay synthetic composition events](HOST-CONTRACT.md),
without reading your keyboard or choosing a system input source.

## Verify and develop

```sh
make verify
python3 -B -m unittest discover -s packaging/debian
BORNO_TEST_CLI="$PWD/target/release/borno" python3 -B -m unittest discover -s companion/tests
# On a Linux development machine with GTK4/Pango/Fontconfig C headers:
make -C adapters/gtk4 check
```

`make verify` checks the original MIT Avro inputs and generated Rust table,
then runs the portable Rust tests and lints. The
[Ubuntu packaging and acceptance guide](packaging/debian/README.md) lists
the dependencies and required desktop tests before distributing an installer.
The former IBus implementation is not part of this source snapshot. A private
Rust/C interface still carries old symbol names; it does not load IBus.

## License

Borno's own source is [GPL-3.0-only](LICENSE). [Source and asset provenance](SOURCE-PROVENANCE.md)
lists the separately licensed Avro and Khipro rules, XKB maps, offline data
and Bornomala fonts. The Avro rule data comes directly from its original
author's MIT project; the previous Avro implementation and table are not
compiled or shipped from this tree. Older commits retain their own notices.
