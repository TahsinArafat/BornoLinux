#!/usr/bin/env python3
"""Compare two explicitly built Avro CLI revisions on generated text only."""
import argparse
from itertools import product
from pathlib import Path
import random
import string
import subprocess


def probes(count):
    groups = [
        (26, string.ascii_lowercase),
        (298521, string.ascii_letters + string.digits + ".:\x60,^ $"),
        (49983, string.ascii_letters + string.digits + string.punctuation + " "),
    ]
    for seed, alphabet in groups:
        rng = random.Random(seed)
        for _ in range(count):
            yield "".join(rng.choices(alphabet, k=rng.randrange(1, 55)))
    yield from ("12:30", "k:", "k:3", "3:4", "1::2", ":", ":a", "colonoscopy:123")


def render(path, payload):
    result = subprocess.run(
        [str(path.resolve()), "--layout", "avro"],
        input=payload, capture_output=True, encoding="utf-8", check=True,
    )
    if not result.stdout.endswith("\n"):
        raise ValueError("Avro CLI did not preserve the final line delimiter")
    # Remove only the framing delimiter, preserving legitimately empty lines.
    return result.stdout.removesuffix("\n").split("\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, required=True,
                        help="locally built earlier Borno borno-core CLI")
    parser.add_argument("--candidate", type=Path, required=True,
                        help="locally built new Borno borno-core CLI")
    parser.add_argument("--count", type=int, default=50_000, help="generated probes per group")
    parser.add_argument("--extended", action="store_true", help="also check all rule-key contexts and public lexicon readings")
    args = parser.parse_args()
    if not 1 <= args.count <= 100_000:
        parser.error("--count is outside 1…100000")
    groups = [("seeded inputs", list(probes(args.count)))]
    if args.extended:
        from compile_avro import rules

        contexts = ("", "a", "A", "o", "O", "I", "i", "u", "r", "t", "w", "y", "z",
                    "k", "S", "Z", "0", "7", "9", "hh", "ar", "ng", "ee", "aa", "ou",
                    "RR", "tt", "###", "@", ":", "::", ".", "...", "^", "$", chr(92),
                    chr(96), ",")
        keys = tuple(row["match"] for row in rules())
        groups.append(("all rule keys with stratified contexts", sorted({
            before + key + after for before, key, after in product(contexts, keys, contexts)
        })))
        root = Path(__file__).resolve().parents[2]
        pack = root / "data/bn/borno-bn-v1.tsv"
        groups.append(("public dictionary readings", sorted({
            line.split("\t", 1)[0] for line in pack.read_text(encoding="utf-8").splitlines()
            if line and not line.startswith("#")
        })))
    comparisons = 0
    matched = 0
    for label, samples in groups:
        payload = "\n".join(samples) + "\n"
        old, new = render(args.reference, payload), render(args.candidate, payload)
        if len(old) != len(samples) or len(new) != len(samples):
            raise SystemExit("Avro CLI changed the number of lines")
        mismatch = [(source, left, right) for source, left, right in zip(samples, old, new) if left != right]
        for source, left, right in mismatch[:8]:
            print(f"{source!r}: legacy={left!r}, candidate={right!r}")
        print(f"{label}: {len(samples) - len(mismatch)}/{len(samples)} exact")
        matched += len(samples) - len(mismatch)
        comparisons += len(samples)
    print(f"Avro compatibility: {matched}/{comparisons} exact; no personal text")
    return int(matched != comparisons)



if __name__ == "__main__":
    raise SystemExit(main())
