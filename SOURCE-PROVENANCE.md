# Source provenance

Borno Linux is the separate Linux workspace for the Borno keyboard.
Borno’s first-party source is [GPL-3.0-only](LICENSE). Third-party layout
data and derived files retain the licenses described below. See the
[README licensing notes](README.md#license) before redistributing binaries.

## Pinned portable engine

- Sibling Borno macOS source revision: `ffaf42c8740c1044be80fdad7343c628c948d63e`.
- Git tree for `crates/borno-core`: `8744c350b3432431926c24bc536fa5e9772b4019`.
- The initial portable crate came from a Git archive of that pin, not a
  generated binary or uncommitted working tree. The current Avro matcher,
  generator and rule source are ported from the [public Borno Mac revision
  `3c248ead`](https://github.com/TahsinArafat/BornoMac/commit/3c248eadbf6356bc091415633a25b634b13dd7af),
  which adopted the original author's MIT rule data. The raw files also
  match the pinned canonical upstream bytes directly.
- This is the existing independently written Rust engine. BornoTSF for Windows
  is a behavior reference, not a source dependency. macOS InputMethodKit, Swift,
  Windows TSF, or their installers are not runtime dependencies.

## Included layout data and accompanying terms

| Layout | Data/source notices in this tree |
| --- | --- |
| Borno Phonetic | First-party Rust rules and authored probes in the core. |
| Avro | [Original author's pinned libavrophonetic rule source](crates/borno-core/data/avro/NOTICE.md), [verbatim MIT license](crates/borno-core/data/avro/LICENSE-MIT.txt); only the rule literal and three character constants, not Go runtime or upstream dictionary. |
| Khipro Classic | [Pinned m17n rules, MIT notice and conversion details](crates/borno-core/data/khipro/NOTICE.md); original MIT header is kept in the data. |
| National/Jatiya and Probhat | [Pinned XKB mappings and variant limits](crates/borno-core/data/fixed/PROVENANCE.md), [upstream notices](crates/borno-core/data/fixed/XKB-COPYING.txt). National is not a claim of BSTI certification. |
| Latin | Pass-through; no layout data. |

Regeneration checks (Python 3.10+):

```sh
python3 -B tools/layouts/compile_avro.py --check
python3 -B crates/borno-core/data/khipro/compile.py --check
```

## Offline suggestions

- The ranking index and seed under `crates/borno-lexicon` are Borno's portable
  Rust code from Mac source `ffaf42c8740c1044be80fdad7343c628c948d63e`.
  Linux adds a shared, asynchronously initialized immutable index and an
  GTK4 editor/popup bridge. The retired IBus engine and descriptor are not
  built, packaged, or included here. The transport-neutral FFI uses
  historical symbol names, but does not require IBus. Suggestions do not use
  Avro's dictionary.
- The **unmodified** 3,111,214-byte `data/bn/borno-bn-v1.tsv` comes from
  Mac dictionary commit `e8529ec6e3432463b77b0b0390a77d17ab25ca8f`.
  SHA-256: `60bd5638558cbc8b84c2159a2c149802d4e2e425cff3fe8c0b05a0f4edc0359c`.
  The [CC0 data notice](data/bn/NOTICE.md),
  [manifest](data/bn/borno-bn-v1.json) and
  [source/generator instructions](tools/dictionary/README.md) accompany it.
  No source sentences, audio, identifiers or conversation data are bundled.
- The optional exact-word emoji map is a Rust port of Borno's authored
  `macos/InputMethod/BornoEmoji.swift` at
  `1922b0eac6250a553ab952fe1817b1f97ff46170`. Emoji glyphs are system text,
  not redistributed artwork or a copied emoji dataset.

## Guide font

- Borno Guide bundles [Bornomala](companion/fonts/NOTICE.md) by Codepotro and
  Jayed Ahsan Saad, with the [SIL OFL 1.0 text](companion/fonts/OFL-1.0.txt).
  The Guide registers it in its own process; the Direct GTK4 candidate
  popup uses a private font map. No system font is installed and the
  host application’s text font is unchanged.


## Historical source and current distribution

Older source snapshots preserve the upstream notices and corresponding
sources that applied at those revisions, including separately licensed
MPL 1.1 Avro data and its derived table. They are not part of the current
build or relicensed. The current tree includes the original-author MIT
Avro sources and generated table instead. This is a source snapshot; no
new binary release is implied.
