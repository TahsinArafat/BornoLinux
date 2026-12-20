# Build and audit the offline Bangla dictionary

`build.py` uses the installed Python 3.9+ standard library and a release
build of this repo's `borno-core` word converter. It never downloads or
installs anything itself. The only network step is obtaining the pinned
Mozilla Common Voice text file:

```sh
temp="$(mktemp -d)"
curl -fLS --proto '=https' --max-time 300 --retry 2 \
  'https://huggingface.co/datasets/fsicoli/common_voice_21_0/resolve/6516e5e8eef5f4dee99f431f502959ac78821909/transcript/bn/validated_sentences.tsv' \
  -o "$temp/validated_sentences.tsv"
cargo build --locked --offline --release -p borno-core --bin borno-core
python3 tools/dictionary/build.py --source "$temp/validated_sentences.tsv" \
  --core target/release/borno-core --out data/bn/borno-bn-v1.tsv --check
```

The source is about 131 MB, verified by length and SHA-256. Do not fetch the
audio archive. Omit `--check` to regenerate the pack and its manifest. For
byte-identical reproduction, build the Borno converter from the same source
revision used for the release; if phonetic rules change, compare the
regenerated output before promoting a different pack.

## What the numbers mean

Frequency means the number of different written sentences in the training
partition containing a spelling, not the number of audio clips or a count of
people who type it. Sentences are normalized, deduplicated, and assigned by a
fixed SHA-256 split (roughly 95% training and 5% held out). Mixed-script,
ill-formed, digit-containing, and one-off training tokens are excluded.
Held-out token coverage is frequency-weighted within this corpus; type
coverage counts all distinct eligible spellings once. This is not a test of
all Bengali genres, spellings, names or inflections. As a speech dataset
based on written prompts it is not representative of private conversations,
and it contains regional and register biases.

For each retained spelling, the inverse vocabulary builder proposes
case-sensitive Borno sequences and checks them against the same Rust engine
used for macOS input. Where exact letter-only spelling is impossible or an
everyday spelling variant gives the same recognized consonant/vowel pattern,
a narrowly allowed orthographic variant can be offered, never applied
automatically. The first row still shows what Borno actually typed, and
Space does not accept a suggestion. The authored `probes.tsv` set and corpus
holdout are not generation inputs. The app limits the lexicon and still has
independent curated fallback rows.

The data-only [notice](../../data/bn/NOTICE.md) and manifest are intended to
ship beside the TSV. They must not be removed in the release bundle.

## Measurements on Apple M4

The index ships **60,000 spellings and 86,000 reading/spelling rows** in
3,111,214 bytes (2.97 MiB). A fresh conversion with the pinned source matched
the checked-in TSV and manifest byte for byte. 59,419 spellings have an
ASCII Borno key verified to render the exact word; 581 are present as
explicit spelling alternatives only.

Across 28,466 held-out sentences, the pack contains 229,640 of 243,860
Bengali token occurrences (94.17%) and 27,548 of 38,375 distinct eligible
spellings (71.79%). This measures vocabulary membership, not a guarantee
that an arbitrary Roman input returns the wanted candidate. On the
independently authored, deliberately mixed-register Roman probes, the
literal alone matched 18/46, literal plus the old seed matched 19/46, and
literal plus the complete index matched 22/46. None of those samples is
used to generate the pack. Rare and informal romanizations still miss.

Build and run the benchmark with the same Rust index and curated seed
merge used by the app:

```sh
cargo build --locked --offline --release -p borno-lexicon -p borno-core
rustc --edition=2021 -O tools/dictionary/bench.rs \
  --extern borno_lexicon=target/release/libborno_lexicon.rlib \
  --extern borno_core=target/release/libborno_core.rlib \
  -o "$temp/borno-dict-bench"
/usr/bin/time -l "$temp/borno-dict-bench" \
  data/bn/borno-bn-v1.tsv tools/dictionary/probes.tsv
python3 -B tools/dictionary/test_build.py
```

One run took 70.7 ms to build the index. Across 47,022 warmed operations per
class, p95 was 1.17 µs for full readings, 0.58 µs for two-key prefixes, and
0.75 µs for Bengali written prefixes. The standalone benchmark's peak RSS
was 37.6 MiB, including source text and temporary index construction. This
is not the keyboard's steady-state footprint or time to show its panel.
