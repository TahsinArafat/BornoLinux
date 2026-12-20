# Khipro Classic desktop rules

The unchanged m17n data in `bn-khipro.mim` is Copyright (c) 2024
rank_coder, under the MIT license printed at its head. Source snapshot:
[BornoTSF 2a4c96f46d4558c70fa241ab5ce6e4f3b78922a5, layoutParsers/khipro-port/bn-khipro.mim](https://github.com/JayedAhsan/BornoTSF/blob/2a4c96f46d4558c70fa241ab5ce6e4f3b78922a5/layoutParsers/khipro-port/bn-khipro.mim);
upstream [Khipro Classic](https://github.com/rank-coder/khipro-m17n).
The local snapshot's SHA-256 is
`c96a964eae31be5b1e727454c417a8800a2359582db9f18c4dc15ec942d8c8ee`.
The full copyright and permission notice in the original file also covers
the generated rule tables. Preserve this file when distributing those
tables, including in binary distributions.

`python3 crates/borno-core/data/khipro/compile.py --check` verifies the
checked-in data/compiler output; omit `--check` only to regenerate. Rust
builds do not need Python or any m17n dependency. The Borno executor is
original, not a port of the BornoTSF C++ implementation; the latter is only
a read-only local comparison target.

Scope: the pinned desktop Classic map, not Khipro Dark, the separately
revised Android Classic data, or a generic m17n runtime. Host-level layout
switches, Backspace, commit and IME selection are controlled by Borno;
m17n commit actions are flattened inside the word-replay buffer. Actual
native Interprocess/AppKit lifecycle checks belong to the integration suite.

Verification: against a local build of the pinned BornoTSF desktop
executor with identical rules, 47,762 of 47,764 deterministic lower-case,
slicer, punctuation and number cases matched (all 1–3 key sequences over
a–z, slash and semicolon, plus 25,000 seeded mixed runs). Two differences
follow the actual multi-argument OR predicate in the rule data: e.g.
png/ → প্নগ, nng/ → ন্নগ. The comparator reads only its first
two arms. Backslash was excluded from that comparison: its older
quoting parser does not implement the checked Classic blinder reliably;
the original rule and our fixture preserve \Hello,;ami → Hello,আমি.
This is a scoped comparison, not exhaustive equivalence against native
m17n or current Linux/Android Khipro.
