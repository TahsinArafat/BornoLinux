# Classic Avro Phonetic rule source

Borno for Linux uses classic phonetic rules published by
[Mehdi Hasan Khan](https://mehdikhan.dev/), the original author of Avro
Keyboard. His [libavrophonetic](https://github.com/mugli/libavrophonetic)
project publishes both a rule-based converter and a separate dictionary.
Borno uses the classic rule source only, under its [MIT license](LICENSE-MIT.txt).
Copyright (c) 2021 Mehdi Hasan Khan.

Pinned commit: [e068cc0ae6c691147e8322b53ae967cae154ac86](https://github.com/mugli/libavrophonetic/tree/e068cc0ae6c691147e8322b53ae967cae154ac86).
The upstream creator added the classic table in
[d7c70e1](https://github.com/mugli/libavrophonetic/commit/d7c70e1).
These files are copied byte-for-byte:

| Upstream path → local file | SHA-256 |
| --- | --- |
| `LICENSE` → `LICENSE-MIT.txt` | `40df57ad96bd9377a2c6c2ddd50e7c6b85cc7e669ad0d20cc4f6a2c3f45b4cb1` |
| `rulebasedconv/rules_source.go` → `rules_source.go` | `c2da76ec8a3a69f193efeadd37ccbaa123c5bf48672fad947c59623eb873b629` |
| `rulebasedconv/bn_character.go` → `bn_character.go` | `0f74c8ff8eaa1bef53e5c38a378a1b0df944975d0df016cd4771d44503635df8` |

Borno's compiler reads only the literal rules and three Bengali character
constants. It removes identical duplicates, preserves ordered exceptions,
and prepares first-byte buckets for its own Rust matcher. Borno preserves
periods and colons before digits (e.g., `12.3` → `১২.৩` and `12:30` →
`১২:৩০`). The derived Rust table carries the MIT notice. The Linux
source tree and package builder retain the exact raw rules and full MIT
text. The matcher and generator were carried from [BornoMac
`3c248ead`](https://github.com/TahsinArafat/BornoMac/commit/3c248eadbf6356bc091415633a25b634b13dd7af);
the raw files were independently checked against the author’s pinned
revision before use.

The Go runtime, the upstream dictionary, iAvro/MPL-1.1 rules, and Okkhor data
are not part of this build. Older revisions retain their own notices.
Avro is credited to its original creators; Borno is not an OmicronLab product.

Run `python3 tools/layouts/compile_avro.py --check` to verify offline.
Remove `--check` only to regenerate. Keep the full upstream MIT license with
the raw and generated rule data.

For a compatibility check, build the previous and current Borno
`borno-core` CLIs in separate checkouts, then run
`python3 tools/layouts/verify_avro_compat.py --reference /path/to/old/borno-core --candidate /path/to/new/borno-core --extended`.
The previous tool and rule files are test inputs only, never included in the
release. This covers public or generated input, not personal typing.
