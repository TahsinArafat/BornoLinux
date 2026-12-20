# Borno for Linux

An offline Bangla input engine in Rust. It runs as a command-line tool or
library without any third-party Cargo dependencies, device permissions, or
network connection. There is a separate **[IBus adapter preview](adapters/ibus/README.md)**;
the default Rust build doesn't require, install or start IBus. Build with
Rust 1.85 or newer.

## Try it

```sh
cargo build --release --locked --offline
./target/release/borno 'ami'
# আমি

printf 'bhalo\n' | ./target/release/borno --layout avro
# ভাল

./target/release/borno --layout national 'fhQVh'
./target/release/borno --layout probhat 'baLla'
# বাংলা (both times, using different key positions)
```

Layouts: **Borno Phonetic**, **Avro Phonetic**, **Khipro Classic**,
**National/Jatiya (XKB)**, **Probhat (XKB)** and **Latin**. To use the command
as a filter, send UTF-8 to stdin. For fixed layouts the filter interprets
ASCII as US ANSI key labels; uppercase means Shift. It doesn't read your
physical keyboard or change the layout of your system.

## Test live composition without installing a keyboard

```sh
printf 'focus\teditable\ntext\ta\ntext\tm\ntext\ti\ncommit\n' | ./target/release/borno replay
```

This shows the unfinished word changing through আ, আম, and আমি before one
commit. To replay physical fixed-layout keys, use
`press<TAB>evdev-number<TAB>modifiers<TAB>optional-host-text`, e.g.
`press<TAB>19<TAB>level3` emits ₹ in Probhat. This is a **synthetic test input**,
not a key logger; it operates only on the events you give it explicitly.
See [the event and host contract](HOST-CONTRACT.md) for the full syntax.

## Verify

```sh
cargo fmt --all --check
cargo clippy --locked --offline --workspace --all-targets -- -D warnings
cargo test --locked --offline --workspace
```

Tests cover all six layouts, all 376 ANSI key/layer cells for the two fixed
layouts, editing, modifiers/shortcuts, protected input, and independent
editor sessions. [Source pins and notices](SOURCE-PROVENANCE.md) record the
reused portable engine and exact layout variants. National is the pinned XKB
Jatiya variant, not a claim of BDS 1738:2018 certification.

**Next:** test the IBus adapter in real GTK apps on Wayland and X11 before
packaging it. Fcitx5, suggestions and settings are still separate milestones.

## License

Borno’s first-party source code is licensed under the [GNU General Public
License, version 3 only](LICENSE) (`GPL-3.0-only`). This grant does not
relicense material from other authors.

The [Khipro rules](crates/borno-core/data/khipro/NOTICE.md) and
[XKB mappings](crates/borno-core/data/fixed/PROVENANCE.md) retain their
original notices.

The [Avro rule data and generated Rust table](crates/borno-core/data/avro/NOTICE.md)
are licensed under MPL 1.1, not GPL. The current build compiles the table into
the keyboard; the upstream notice does not offer a GPL alternative.
Do not assume this repository’s GPL grant authorizes redistribution of the
combined binary under GPL alone. See [Mozilla’s MPL 1.1 compatibility
FAQ](https://www.mozilla.org/en-US/MPL/1.1/FAQ/).
