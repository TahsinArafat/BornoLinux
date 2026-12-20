# Avro phonetic rule data

- Rule source: [iAvro-arm64 data.json](https://github.com/ImRIzo/iAvro-arm64/blob/59a849d88010c86dd1efe437c7c6dbc539e29af1/data.json), pinned revision `59a849d88010c86dd1efe437c7c6dbc539e29af1` (data last changed in `dff647c90545ac8e7ac5a329d75ada9e836d68e8`).
- Original Avro Keyboard: OmicronLab. iAvro: Rifat Nabi, Sarim Khan, Mehdi Hasan and contributors, as credited by the pinned fork. [Upstream project license](https://github.com/ImRIzo/iAvro-arm64/blob/59a849d88010c86dd1efe437c7c6dbc539e29af1/LICENSE.md): Mozilla Public License 1.1. The upstream notice is reproduced unchanged as `UPSTREAM-LICENSE.md` and the full license as `MPL-1.1.txt`.
- Local `data.json` is unchanged. SHA-256 `64a1d21499abfe3dee29fcb53d0d2c32b288042a1f3b3b8041749b9b3e49fa97`.
- Borno uses an independently implemented Rust matcher, not the upstream Swift, Javascript or Windows implementation. `tools/layouts/compile_avro.py` generates a first-byte table for the approved data, retaining rule precedence and coalescing identical duplicates. The generated rule table remains MPL-1.1. The development bundle contains the unmodified data, derived table, generator, and the license under Resources/Notices/Avro.
- This is the pinned iAvro/Mac classic rule behavior, not the Windows dictionary mode; no upstream dictionary, logos, keyboard installer, or UI code is included. Branding and licensing for public distribution need a separate review.

## Dated Covered Code changes (MPL 1.1 §§3.3 and 3.5)

**The indexed Rust rule table is derived from the original Avro Keyboard
for Mac by OmicronLab**, through the pinned iAvro-arm64 data listed above.
The upstream credits state © 2014 OmicronLab. The [Exhibit A notice](LICENSE-EXHIBIT-A.txt)
applies to both the unchanged JSON (adjacent notice because JSON cannot
contain comments) and the derived Rust rule table. The table also carries
that notice as a source header.

- **2026-12-19 (+06:00):** Borno created the derived Rust rule table by
  compiling the unmodified original JSON into per-first-byte rule buckets.
  The compiler retains replacements, conditional predicates and precedence
  and removes only identical duplicate rules. Borno did not modify the
  rule strings, ship upstream host/installer code, or bundle outside
  dictionaries. Re-run the included generator with the pinned JSON to
  reproduce the derived table.
