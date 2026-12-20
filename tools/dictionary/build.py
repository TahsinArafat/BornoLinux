#!/usr/bin/env python3
"""Reproducible Borno phonetic suggestion pack from pinned CC0 Bangla sentences."""

import argparse
from collections import Counter
import csv
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
import unicodedata

SOURCE_VERSION = "cv-corpus-21.0-2025-03-14"
MIRROR_REVISION = "6516e5e8eef5f4dee99f431f502959ac78821909"
SOURCE_SHA256 = "6ac9cc2de1a15c845de32bf6b19f4b59da3527bc80a8369603e56b1c2f456b48"
SOURCE_SIZE = 131_400_847
SOURCE_URL = (f"https://huggingface.co/datasets/fsicoli/common_voice_21_0/resolve/"
              f"{MIRROR_REVISION}/transcript/bn/validated_sentences.tsv")
PACK_REVISION = 1
BASE_LIMIT = 60_000
EXTRA_LIMIT = 26_000
MIN_SENTENCES = 2
MAX_ROWS = 100_000
MAX_BYTES = 8 * 1024 * 1024
BANGLA_SPAN = re.compile(r"[\u0980-\u09ff\u200c\u200d]+")
ASCII_READING = re.compile(r"[A-Za-z]{1,48}\Z")
VOWELS = dict(zip("অআইঈউঊঋএঐওঔ", ("o", "a", "i", "I", "u", "U", "rri", "e", "OI", "O", "OU")))
SIGNS = dict(zip("ািীুূৃেৈোৌ", ("a", "i", "I", "u", "U", "rri", "e", "OI", "O", "OU")))
STEMS = dict(zip("কখগঘঙচছজঝঞটঠডঢণতথদধনপফবভমযরলশষসহড়ঢ়য়ৎ",
                 ("k", "kh", "g", "gh", "Ng", "c", "ch", "j", "jh", "NG",
                  "T", "Th", "D", "Dh", "N", "t", "th", "d", "dh", "n",
                  "p", "f", "b", "bh", "m", "z", "r", "l", "sh", "Sh",
                  "s", "h", "R", "Rh", "y", "X")))
MARKS = {"ঁ": "A", "ং": "ng", "ঃ": "ff"}
HASANTA = "্"
JOINERS = "\u200c\u200d"
CLUSTER_OVERRIDES = {"ক্ষ": "kkh", "জ্ঞ": "gg", "ঙ্ক": "Ngk", "ঙ্খ": "Ngkh",
                     "ঙ্গ": "Ngg", "ঙ্ঘ": "ngh", "ঞ্ছ": "nch", "ঞ্জ": "nj",
                     "ণ্ণ": "Nn", "অ্য": "oZ"}
FAMILIAR_ASCII = str.maketrans({"O": "o", "I": "i", "U": "u", "N": "n",
                               "R": "r", "D": "d", "T": "t", "X": "t",
                               "S": "s", "Z": "j"})
# Deliberately small approximate equivalence for explicit alternatives. It does not
# autocorrect the draft. In particular a spurious Latin character can never pass.
SOUND_EQUIV = str.maketrans({"শ": "স", "ষ": "স", "ণ": "ন", "ঞ": "ন",
                            "ড়": "র", "ঢ়": "র", "ট": "ত", "ঠ": "থ",
                            "ড": "দ", "ঢ": "ধ", "য": "জ", "য়": "য",
                            "ৎ": "ত", "ী": "ি", "ূ": "ু", "ঈ": "ই",
                            "ঊ": "উ", "ও": "অ", "ৈ": "ই", "ৌ": "উ",
                            **dict.fromkeys("ো্" + JOINERS)})


def sha_of(path):
    with path.open("rb") as inp:
        digest = sha256()
        for chunk in iter(lambda: inp.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def spelling(value):
    return (unicodedata.normalize("NFC", value)
            .replace("ড়", "ড়").replace("ঢ়", "ঢ়").replace("য়", "য়"))


def syllables(word):
    """Yield (orthographic consonant cluster or vowel, kar or '', tone or '')."""
    result = []
    index = 0
    while index < len(word):
        unit = word[index]
        index += 1
        if unit in STEMS or unit == "অ":
            while index + 1 < len(word) and word[index] == HASANTA:
                end = index + 1
                if word[end] in JOINERS:
                    end += 1
                if end >= len(word) or word[end] not in STEMS:
                    return ()
                unit += word[index:end + 1]
                index = end + 1
            if unit.startswith("অ") and unit not in ("অ", "অ্য"):
                return ()
        elif unit not in VOWELS:
            return ()
        sign = ""
        if index < len(word) and word[index] in SIGNS and unit not in VOWELS:
            sign = word[index]
            index += 1
        mark = ""
        if index < len(word) and word[index] in MARKS:
            mark = word[index]
            index += 1
        result.append((unit, sign, mark))
    return tuple(result)


def has_adjacent_foreign(text, bound):
    return 0 <= bound < len(text) and (
        text[bound].isalnum() or unicodedata.category(text[bound]).startswith("M"))


def tokens(sentence):
    # The scanner accepts only well-formed native-script tokens; mixed script,
    # currency, digits, arbitrary joiners and isolated marks are not suggestions.
    for match in BANGLA_SPAN.finditer(sentence):
        if has_adjacent_foreign(sentence, match.start() - 1) or has_adjacent_foreign(sentence, match.end()):
            continue
        token = spelling(match.group())
        if 0 < len(token) <= 64 and len(token.encode("utf-8")) <= 192 and syllables(token):
            yield token


def counts(source):
    train, holdout = Counter(), Counter()
    seen = set()
    dev_count = test_count = 0
    with source.open("r", encoding="utf-8-sig", newline="") as input_file:
        browser = csv.DictReader(input_file, delimiter="\t", quoting=csv.QUOTE_NONE)
        if not browser.fieldnames or "sentence" not in browser.fieldnames:
            raise ValueError("expected Common Voice validated sentences (sentence column)")
        for row in browser:
            s = " ".join((row.get("sentence") or "").split())
            if not s:
                continue
            digest = sha256(unicodedata.normalize("NFC", s).encode("utf-8")).digest()[:16]
            if digest in seen:
                continue
            seen.add(digest)
            words = list(tokens(s))
            if digest[0] < 13:
                holdout.update(words)
                test_count += 1
            else:
                # Frequency across distinct sentences, not repeats or readings.
                train.update(set(words))
                dev_count += 1
    return train, holdout, {"train_unique_sentences": dev_count, "held_out_unique_sentences": test_count}


def cluster_keys(cluster, alternate):
    if cluster in VOWELS:
        return VOWELS[cluster]
    if cluster in CLUSTER_OVERRIDES and not alternate:
        return CLUSTER_OVERRIDES[cluster]
    consonants = cluster.replace("\u200c", "").replace("\u200d", "").split(HASANTA)
    if len(consonants) == 1:
        return STEMS[cluster]
    keys = []
    for i, c in enumerate(consonants):
        if c == "অ":
            keys.append("o")
        elif c == "র" and i == 0:
            keys.append("rr" if not alternate else "r")
        elif c == "য" and i != 0:
            keys.append("y")
        elif c == "ব" and i != 0 and not alternate:
            keys.append("w")
        else:
            keys.append(STEMS[c])
    return "".join(keys)


def spell_keys(units, alternate=False, gaps="all", final=False, familiar=False):
    chunks = []
    for i, (cluster, sign, mark) in enumerate(units):
        c = cluster_keys(cluster, alternate)
        if familiar and cluster == "য":
            c = "j"
        gap = False
        if not sign and not mark and cluster not in VOWELS:
            if i + 1 < len(units) and units[i + 1][0] not in VOWELS:
                gap = gaps == "all" or (gaps == "link" and units[i + 1][0].startswith(("র", "য", "য়")))
            elif i + 1 == len(units):
                gap = final
        chunks.extend((c, SIGNS[sign] if sign else ("o" if gap else ""), MARKS[mark] if mark else ""))
    joined = "".join(chunks)
    return joined.translate(FAMILIAR_ASCII) if familiar else joined


def variants(word):
    units = syllables(word)
    if not units:
        return (), ()
    direct = []
    aliases = []
    for alt in (False, True):
        for gaps in ("all", "link", "none"):
            direct.append(spell_keys(units, alternate=alt, gaps=gaps))
            aliases.append(spell_keys(units, alternate=alt, gaps=gaps, familiar=True))
    for gaps in ("all", "none"):
        aliases.append(spell_keys(units, gaps=gaps, final=True))
        aliases.append(spell_keys(units, alternate=True, gaps=gaps, final=True, familiar=True))
    aliases.extend(k.replace("bh", "v") for k in tuple(direct) if "bh" in k)
    return tuple(dict.fromkeys(q for q in direct if ASCII_READING.fullmatch(q))), tuple(
        dict.fromkeys(q for q in aliases if ASCII_READING.fullmatch(q)))


def render(core, readings):
    out = {}
    # Process input written only by this generator; a line is one ASCII word,
    # with no shell, untrusted executable flags, or corpus strings passed in.
    ordered = sorted(set(readings))
    for left in range(0, len(ordered), 80_000):
        chunk = ordered[left:left + 80_000]
        run = subprocess.run([str(core)], input=("\n".join(chunk) + "\n").encode("ascii"),
                             check=True, stdout=subprocess.PIPE, timeout=45)
        results = run.stdout.decode("utf-8").splitlines()
        if len(results) != len(chunk):
            raise ValueError("Borno CLI failed the line-by-line validation contract")
        out.update(zip(chunk, map(spelling, results)))
    return out


def plausible(rendered, lexical):
    # Exact spellings are preferred; permit only explicit orthographic folds
    # of selected variants. No arbitrary edit-distance guesses.
    return (bool(syllables(rendered)) and
            rendered.translate(SOUND_EQUIV) == lexical.translate(SOUND_EQUIV))


def weight(count):
    # Monotonic integer approximation to log2(count): reproducible, nonzero
    # 16-bit rank. Thousands of repeats won't dominate candidate ties forever.
    shift = count.bit_length() - 1
    return min(48_000, 1 + 2048 * shift + 2048 * (count - (1 << shift)) // (1 << shift))


def make_pack(train, core):
    ordered = sorted(((w, f) for w, f in train.items() if f >= MIN_SENTENCES),
                     key=lambda item: (-item[1], item[0]))
    choice = []
    extras = []
    stats = Counter()
    # A second pass over remaining words lets rejected variants make room for
    # common spelling coverage, without unbounded generation or a giant cache.
    for left in range(0, len(ordered), 8500):
        batch = [(w, f, *variants(w)) for w, f in ordered[left:left + 8500]]
        lookup = render(core, (r for _, _, exact, alt in batch for r in (*exact, *alt)))
        for word, freq, direct, alternate in batch:
            stats["considered_types"] += 1
            matches = tuple(r for r in dict.fromkeys((*direct, *alternate)) if lookup[r] == word)
            # Allow a strictly equivalent visible pronunciation only when
            # there is no letter-only way to produce the original spelling.
            corrections = tuple(r for r in dict.fromkeys((*alternate, *direct))
                                if r not in matches and plausible(lookup[r], word))
            if matches:
                base, *other = matches
                stats["roundtrip_base"] += 1
            elif corrections:
                base, *remaining = corrections
                corrections = tuple(remaining)
                other = []
                stats["spelling_alternative_base"] += 1
            else:
                stats["unreachable_types"] += 1
                continue
            w = weight(freq)
            choice.append((base, word, w))
            # Alternate keys remain explicit, and do not outweigh primary
            # canonical entries for equally frequent words. Keep one common
            # colloquial reading first, then at most one additional strict key.
            if corrections:
                extras.append((corrections[0], word, w * 3 // 4 or 1))
            if other:
                extras.append((other[0], word, w * 7 // 8 or 1))
            if len(choice) == BASE_LIMIT:
                break
        if len(choice) == BASE_LIMIT:
            break
    extras = extras[:EXTRA_LIMIT]
    stats["additional_readings"] = len(extras)
    return sorted((*choice, *extras)), stats


def coverage(pack_words, corpus):
    return {
        "type_hits": sum(k in pack_words for k in corpus),
        "total_types": len(corpus),
        "token_hits": sum(n for k, n in corpus.items() if k in pack_words),
        "total_tokens": sum(corpus.values()),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--core", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--check", action="store_true", help="compare an existing pack and manifest; write nothing")
    args = parser.parse_args()
    if args.source.stat().st_size != SOURCE_SIZE or sha_of(args.source) != SOURCE_SHA256:
        parser.error("source size or SHA-256 differs from pinned Common Voice snapshot")
    train, held, split = counts(args.source)
    rows, report = make_pack(train, args.core.resolve())
    if len(rows) < 15_000 or len(rows) > MAX_ROWS:
        parser.error(f"unexpected lexicon size {len(rows)}")
    if len(set((r, w) for r, w, _ in rows)) != len(rows):
        parser.error("duplicate reading/spelling rows")
    header = ("# Borno Bengali offline lexicon v1 — CC0-1.0: https://creativecommons.org/publicdomain/zero/1.0/\n"
              f"# Adapted from Mozilla Common Voice Bengali {SOURCE_VERSION} validated sentence text only.\n"
              f"# Source mirror and SHA-256: {SOURCE_URL} {SOURCE_SHA256}\n"
              "# Generated by tools/dictionary/build.py; see data/bn/NOTICE.md for credits and methodology.\n"
              "# case-sensitive reading\tBengali spelling\tfrequency weight\n")
    contents = (header + "".join(f"{r}\t{w}\t{f}\n" for r, w, f in rows)).encode("utf-8")
    if len(contents) > MAX_BYTES:
        parser.error("generated pack exceeds runtime size limit")
    pack_words = {w for _, w, _ in rows}
    stats = {
        "revision": PACK_REVISION, "license": "CC0-1.0",
        "source": {"url": SOURCE_URL, "sha256": SOURCE_SHA256, "bytes": SOURCE_SIZE},
        "pack_bytes": len(contents), "pack_sha256": sha256(contents).hexdigest(),
        "rows": len(rows), "unique_spellings": len(pack_words),
        "train_unique_spellings": len(train), **split, **report,
        "held_out_lexical_coverage": coverage(pack_words, held),
        "held_out_unseen_in_training": coverage(pack_words, {w: n for w, n in held.items() if w not in train}),
    }
    manifest = args.out.with_suffix(".json")
    report_bytes = (json.dumps(stats, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode()
    if args.check:
        if args.out.read_bytes() != contents or manifest.read_bytes() != report_bytes:
            parser.exit(2, "generated assets differ from checked-in bytes\n")
    else:
        args.out.write_bytes(contents)
        manifest.write_bytes(report_bytes)
    sys.stdout.write(report_bytes.decode())


if __name__ == "__main__":
    main()
