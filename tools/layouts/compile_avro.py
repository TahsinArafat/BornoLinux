#!/usr/bin/env python3
"""Compile the preserved MPL 1.1 Avro data into an offline Rust table.

Run from any directory with Python 3.9+: tools/layouts/compile_avro.py --check
does not modify any output; without --check regenerates the checked-in table.
"""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "crates/borno-core/data/avro"
OUT = ROOT / "crates/borno-core/src/avro/table.rs"
PIN = "64a1d21499abfe3dee29fcb53d0d2c32b288042a1f3b3b8041749b9b3e49fa97"

def literal(string):
    # JSON and Rust share these escapes for printable Unicode.
    if not isinstance(string, str) or any(ord(c) < 32 for c in string):
        raise ValueError("invalid table string")
    return json.dumps(string, ensure_ascii=False)

def ascii_literal(string):
    if not string.isascii():
        raise ValueError("rule key/surroundings must be ASCII")
    return "b" + literal(string)

def render():
    payload = (DATA / "data.json").read_bytes()
    if hashlib.sha256(payload).hexdigest() != PIN:
        raise ValueError("Avro source no longer matches the recorded artifact")
    parsed = json.loads(payload)
    scopes = {"vowel": "Vowel", "consonant": "Consonant", "number": "Number",
              "punctuation": "Boundary", "exact": "Exact"}
    order = {}
    for row in parsed["patterns"]:
        previous = order.setdefault(row["find"], row)
        if previous != row:
            raise ValueError(f"conflicting duplicate pattern: {row['find']}")
    rows = sorted(order.values(), key=lambda row: (row["find"][0], -len(row["find"]), row["find"]))
    if not rows or len(rows) >= 65536:
        raise ValueError("pattern table out of bounds")
    exhibit = (DATA / "LICENSE-EXHIBIT-A.txt").read_text(encoding="utf8").partition("\n\n")[2]
    if not exhibit.startswith("The contents"):
        raise ValueError("malformed adjacent MPL notice")
    exhibit = exhibit.replace("the neighboring MPL-1.1.txt", "../../data/avro/MPL-1.1.txt")
    out = [
        "// SPDX-License-Identifier: MPL-1.1",
        "// Derived 2026-12-19 from the Avro Keyboard for Mac rule data by OmicronLab.",
        "// Source and derivation: ../../data/avro/NOTICE.md. Do not edit.",
        *(("// " + line if line else "//") for line in exhibit.splitlines()),
        "use super::{Condition, Contextual, Pattern, Scope, Side};",
    ]
    first = {key: [] for key in range(128)}
    for at, row in enumerate(rows):
        raw = ascii_literal(row["find"])
        if len(row["find"]) > 12:
            raise ValueError("pattern exceeds the agreed bound")
        first[ord(row["find"][0])].append(at)
        out.append(f"const P{at}: Pattern = Pattern {{")
        out.append(f"    key: {raw},")
        out.append(f"    text: {literal(row['replace'])},")
        if not row["rules"]:
            out.append("    contexts: &[],")
        else:
            out.append("    contexts: &[")
            for rule in row["rules"]:
                out.append("        Contextual {")
                out.append(f"            text: {literal(rule['replace'])},")
                out.append("            checks: &[")
                for check in rule["matches"]:
                    neg = check.get("negative", "NO")
                    if neg not in ("YES", "NO", "TRUE", "FALSE"):
                        raise ValueError("unknown condition marker")
                    side = {"prefix": "Before", "suffix": "After"}[check["type"]]
                    scope = scopes[check["scope"]]
                    if scope == "Exact":
                        n = ascii_literal(check["value"])
                        scope = "Exact(" + n + ")"
                    elif check.get("value", ""):
                        raise ValueError("unexpected operand on a class test")
                    out.extend(["                Condition {", f"                    side: Side::{side},",
                                f"                    scope: Scope::{scope},",
                                f"                    invert: {str(neg in ('YES', 'TRUE')).lower()},",
                                "                },"])
                out.extend(["            ],", "        },"])
            out.append("    ],")
        out.append("};")
    out.append("pub(super) const fn bucket(first: u8) -> &'static [Pattern] {")
    out.append("    match first {")
    for key, ids in first.items():
        if not ids:
            continue
        out.append(f"        {key} => &[{', '.join('P'+str(i) for i in ids)}],")
    out.extend(["        _ => &[],", "    }", "}", ""])
    return "\n".join(out)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    if parser.parse_args().check:
        if OUT.read_text(encoding="utf8") != render():
            raise SystemExit("stale Avro table; regenerate with compile_avro.py")
    else:
        OUT.write_text(render(), encoding="utf8")
