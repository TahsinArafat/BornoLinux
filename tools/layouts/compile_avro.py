#!/usr/bin/env python3
"""Generate and check the static Avro table from the original author's MIT Go literal.

No Go toolchain, dependency, network, or generator is used at runtime.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "crates/borno-core/data/avro"
OUT = ROOT / "crates/borno-core/src/avro/table.rs"
PINS = {
    "LICENSE-MIT.txt": "40df57ad96bd9377a2c6c2ddd50e7c6b85cc7e669ad0d20cc4f6a2c3f45b4cb1",
    "rules_source.go": "c2da76ec8a3a69f193efeadd37ccbaa123c5bf48672fad947c59623eb873b629",
    "bn_character.go": "0f74c8ff8eaa1bef53e5c38a378a1b0df944975d0df016cd4771d44503635df8",
}
FILES = {*PINS, "NOTICE.md"}
TOKEN = re.compile(
    r'\s+|//[^\n]*|/\*[\s\S]*?\*/|"(?:\\.|[^"\\\n])*"|[A-Za-z_][A-Za-z_0-9]*|[][{}:+,]'
)
SCOPES = {
    "vowel": ("Vowel", False), "notVowel": ("Vowel", True),
    "consonant": ("Consonant", False), "notConsonant": ("Consonant", True),
    "punctuation": ("Boundary", False), "notPunctuation": ("Boundary", True),
    "exactly": ("Exact", False), "notExactly": ("Exact", True),
}


class GoLiteral:
    """Only the frozen rule-literal syntax, never arbitrary Go code."""

    def __init__(self, value: str, characters: dict[str, str]):
        pos, self.tokens, self.characters = 0, [], characters
        while pos < len(value):
            hit = TOKEN.match(value, pos)
            if hit is None:
                raise ValueError(f"unexpected Go token at byte/char index {pos}")
            token = hit[0]
            if not (token.isspace() or token.startswith(("//", "/*"))):
                self.tokens.append(token)
            pos = hit.end()
        self.pos = 0

    def peek(self) -> str:
        return self.tokens[self.pos] if self.pos < len(self.tokens) else ""

    def pop(self, expected: str = "") -> str:
        token = self.peek()
        if not token or (expected and expected != token):
            raise ValueError(f"expected {expected!r}, got {token!r} after {self.pos} tokens")
        self.pos += 1
        return token

    def term(self, token: str) -> str:
        if token.startswith('"'):
            return json.loads(token)
        return self.characters.get(token, token)

    def value(self):
        if self.peek() == "[":
            for token in ("[", "]"):
                self.pop(token)
            name = self.pop()
            if name not in ("exception", "matchCondition"):
                raise ValueError(f"unexpected list type: {name}")
            return self.array()
        value = self.term(self.pop())
        while self.peek() == "+":
            self.pop("+")
            value += self.term(self.pop())
        return value

    def array(self):
        self.pop("{")
        entries = []
        while self.peek() != "}":
            self.pop("{")
            fields = {}
            while self.peek() != "}":
                key = self.pop()
                self.pop(":")
                if key in fields:
                    raise ValueError(f"duplicate field {key}")
                fields[key] = self.value()
                self.pop(",")
            self.pop("}")
            self.pop(",")
            entries.append(fields)
        self.pop("}")
        return entries


def check_sources(bundle: Path | None = None):
    if {entry.name for entry in DATA.iterdir()} != FILES:
        raise ValueError("only the pinned MIT source files and notice may be in the Avro source directory")
    for name, expected in PINS.items():
        source = DATA / name
        if source.is_symlink() or hashlib.sha256(source.read_bytes()).hexdigest() != expected:
            raise ValueError(f"{name} does not match the original author's published MIT revision")
    if bundle is not None:
        if bundle.is_symlink() or {entry.name for entry in bundle.iterdir()} != FILES:
            raise ValueError("bundle must contain only the verified classic Avro sources and notices")
        for name in FILES:
            actual, expected = bundle / name, DATA / name
            if actual.is_symlink() or actual.read_bytes() != expected.read_bytes():
                raise ValueError(f"bundle Avro {name} does not match its source")


def literal(value: str, ascii_only: bool = False) -> str:
    if (not isinstance(value, str) or any(ord(char) < 32 for char in value)
            or (ascii_only and not value.isascii())):
        raise ValueError("unexpected character in Avro table field")
    return ("b" if ascii_only else "") + json.dumps(value, ensure_ascii=False)


def rules():
    chars = re.findall(r'^const (bn[A-Z]+) = ("[^"\n]+")', (DATA / "bn_character.go").read_text(encoding="utf-8"), re.M)
    chars = {key: json.loads(value) for key, value in chars}
    if set(chars) != {"bnRRA", "bnRHA", "bnYYA"}:
        raise ValueError("missing published Bengali rune constants")
    field = "var avroClassicPhoneticRules = []rule"
    before, marker, content = (DATA / "rules_source.go").read_text(encoding="utf-8").partition(field)
    if not marker or not before.startswith("package rulebasedconv"):
        raise ValueError("missing classic rule literal")
    parser = GoLiteral(content, chars)
    entries = parser.array()
    if parser.peek() or not 0 < len(entries) < 512:
        raise ValueError("unexpected trailing material or invalid rule count")
    unique = {}
    for item in entries:
        if set(item) - {"match", "replace", "exceptions"} or not 0 < len(item["match"]) <= 12:
            raise ValueError("invalid Avro rule fields")
        old = unique.setdefault(item["match"], item)
        if old != item:
            raise ValueError(f"conflicting duplicate Avro rule {item['match']!r}")
    return sorted(unique.values(), key=lambda row: (row["match"][0], -len(row["match"]), row["match"]))


def render() -> str:
    out = [
        "// SPDX-License-Identifier: MIT",
        "// Rule data Copyright (c) 2021 Mehdi Hasan Khan.",
        "// Generated solely from the pinned libavrophonetic classic MIT source.",
        "// See ../../data/avro/LICENSE-MIT.txt and NOTICE.md; do not edit.",
        "use super::{Condition, Contextual, Pattern, Scope, Side};",
    ]
    buckets: dict[int, list[int]] = {}
    for idx, row in enumerate(rules()):
        key = row["match"]
        buckets.setdefault(ord(key[0]), []).append(idx)
        out.extend([f"const P{idx}: Pattern = Pattern {{",
                    f"    key: {literal(key, True)},",
                    f"    text: {literal(row['replace'])},"])
        contexts = row.get("exceptions", ())
        if not contexts:
            out.append("    contexts: &[],")
        else:
            out.append("    contexts: &[")
            for entry in contexts:
                if set(entry) != {"thenReplace", "ifAllMatch"} or not entry["ifAllMatch"]:
                    raise ValueError("invalid contextual exception")
                out.extend(["        Contextual {",
                            f"            text: {literal(entry['thenReplace'])},",
                            "            checks: &["])
                for check in entry["ifAllMatch"]:
                    side = {"prefix": "Before", "suffix": "After"}[check["when"]]
                    scope, inverted = SCOPES[check["is"]]
                    fields = {"when", "is"}
                    if scope == "Exact":
                        scope = f"Exact({literal(check['value'], True)})"
                        fields.add("value")
                    if set(check) != fields:
                        raise ValueError("invalid context condition")
                    out.extend(["                Condition {", f"                    side: Side::{side},",
                                f"                    scope: Scope::{scope},",
                                f"                    invert: {str(inverted).lower()},", "                },"])
                out.extend(["            ],", "        },"])
            out.append("    ],")
        out.append("};")
    out.extend(["pub(super) const fn bucket(first: u8) -> &'static [Pattern] {", "    match first {"])
    for key, ids in sorted(buckets.items()):
        out.append(f"        {key} => &[{', '.join('P'+str(i) for i in ids)}],")
    out.extend(["        _ => &[],", "    }", "}", ""])
    return "\n".join(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--bundle", type=Path)
    args = parser.parse_args()
    check_sources(args.bundle)
    expected = render()
    if args.check or args.bundle:
        if OUT.read_text(encoding="utf8") != expected:
            raise SystemExit("stale Avro table; regenerate with tools/layouts/compile_avro.py")
        print("PASS original MIT Avro source, generated rule table and notices")
    else:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_text(expected, encoding="utf8")
