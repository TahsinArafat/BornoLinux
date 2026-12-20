# Source provenance

Borno Linux is the separate Linux workspace for the Borno keyboard.
Borno’s first-party source is [GPL-3.0-only](LICENSE). Third-party layout
data and derived files retain the licenses described below. See the
[README licensing notes](README.md#license) before redistributing binaries.

## Pinned portable engine

- Sibling Borno macOS source revision: `ffaf42c8740c1044be80fdad7343c628c948d63e`.
- Git tree for `crates/borno-core`: `8744c350b3432431926c24bc536fa5e9772b4019`.
- The whole crate and `tools/layouts/compile_avro.py` came from a Git archive
  of that pin, not from generated binaries or an uncommitted working tree.
- This is the existing independently written Rust engine. BornoTSF for Windows
  is a behavior reference, not a source dependency. macOS InputMethodKit, Swift,
  Windows TSF, their installers, dictionaries, and fonts are not copied.

## Included layout data and accompanying terms

| Layout | Data/source notices in this tree |
| --- | --- |
| Borno Phonetic | First-party Rust rules and authored probes in the core. |
| Avro | [Pinned rule data and source notice](crates/borno-core/data/avro/NOTICE.md), [MPL 1.1](crates/borno-core/data/avro/MPL-1.1.txt), upstream notice and Exhibit A beside the data; the generated Rust table and its generator are included. |
| Khipro Classic | [Pinned m17n rules, MIT notice and conversion details](crates/borno-core/data/khipro/NOTICE.md); original MIT header is kept in the data. |
| National/Jatiya and Probhat | [Pinned XKB mappings and variant limits](crates/borno-core/data/fixed/PROVENANCE.md), [upstream notices](crates/borno-core/data/fixed/XKB-COPYING.txt). National is not a claim of BSTI certification. |
| Latin | Pass-through; no layout data. |

Regeneration checks (Python 3.10+):

```sh
python3 tools/layouts/compile_avro.py --check
python3 crates/borno-core/data/khipro/compile.py --check
```
