"""Compile the pinned Khipro Classic m17n subset into static Rust tables."""
import argparse
import hashlib
import json
from pathlib import Path
import re

DATA = Path(__file__).parent
SOURCE = DATA / "bn-khipro.mim"
DIGEST = "c96a964eae31be5b1e727454c417a8800a2359582db9f18c4dc15ec942d8c8ee"
DEST = DATA.parent.parent / "src/khipro/tables.rs"
TOKEN = re.compile(r'\s+|;[^\n]*|"(?:\\.|[^"\\])*"|\?(?:\\.|.)|\(|\)|[^\s();"]+', re.S)


def tree(text):
    levels = [[]]
    at = 0
    while at < len(text):
        match = TOKEN.match(text, at)
        if match is None:
            raise ValueError(f"unknown token at byte {at}")
        at = match.end()
        t = match[0]
        if t.isspace() or t.startswith(";"):
            continue
        if t == "(":
            nested = []
            levels[-1].append(nested)
            levels.append(nested)
        elif t == ")":
            if len(levels) == 1:
                raise ValueError("unbalanced end")
            levels.pop()
        else:
            levels[-1].append(t)
    if len(levels) != 1:
        raise ValueError("unbalanced start")
    return levels[0]


def quoted(t):
    if not t.startswith('"'):
        raise ValueError(t)
    return re.sub(r'\\(["\\])|\\(.)', lambda m: m[1] if m[1] else unsupported(m[2]), t[1:-1])


def unsupported(t):
    raise ValueError(f"unsupported escape {t}")


def rust(s):
    return json.dumps(s, ensure_ascii=False)


def require(condition, value):
    if not condition:
        raise ValueError(value)


def generate(blob):
    require(hashlib.sha256(blob).hexdigest() == DIGEST, "Unexpected Khipro rules digest")
    parsed = tree(blob.decode())
    roots = {x[0]: x[1:] for x in parsed}
    require(set(roots) == {"input-method", "description", "title", "map", "state"}, roots.keys())
    maps = {x[0]: x[1:] for x in roots["map"]}
    states = {x[0]: x[1:] for x in roots["state"]}
    require(next(iter(states)) == "init", states.keys())
    names = {n: i for i, n in enumerate(states)}
    vars = {}

    def variable(name):
        require(re.fullmatch("[A-Za-z][A-Za-z0-9]*", name) is not None, name)
        return vars.setdefault(name, len(vars))

    def value(v):
        if re.fullmatch(r"-?[0-9]+", v):
            return f"Val::Number({v})"
        return f"Val::Register({variable(v)})"

    def test(x):
        if x == "1":
            return "Test::True"
        op, *args = x
        if op == "=":
            require(len(args) == 2, x)
            return f"Test::Equal({value(args[0])}, {value(args[1])})"
        require(op in {"&", "|"} and len(args) >= 2, x)
        return f"Test::{'And' if op == '&' else 'Or'}(&[{', '.join(map(test, args))}])"

    def actions(rows):
        return "&[" + ", ".join(action(x) for x in rows) + "]"

    def action(x):
        if isinstance(x, str):
            require(x.startswith(('"', '?')), x)
            word = x[1:] if x.startswith("?") else quoted(x)
            return f"Op::Add({rust(word)})"
        op, *args = x
        if op == "set":
            dest, v = args
            return f"Op::Store({variable(dest)}, {value(v)})"
        if op == "insert":
            a, = args
            return action(a)
        if op == "shift":
            a, = args
            return f"Op::State({names[a]})"
        if op == "delete":
            a, = args
            require(re.fullmatch("@-[0-9]*", a), a)
            return f"Op::Cut({a[2:] or 1})"
        if op == "move":
            a, = args
            if a == "@>":
                return "Op::End"
            require(re.fullmatch("@-[0-9]*", a), a)
            return f"Op::Backward({a[2:] or 1})"
        if op == "commit":
            require(not args, x)
            return "Op::JoinOutput"
        if op == "cond":
            branches = ", ".join(f"({test(t)}, {actions(ops)})" for t, *ops in args)
            return f"Op::If(&[{branches}])"
        raise ValueError(x)

    programs = {}
    def intern(rows):
        program = actions(rows)
        if program == "&[]":
            return program
        return programs.setdefault(program, f"P{len(programs)}")

    blocks = []
    for name, rows in states.items():
        entry = "&[]"
        keys = {}
        for branch, *ops in rows:
            if branch == "t":
                entry = intern(ops)
                continue
            require(branch in maps, branch)
            if branch == "backspace":
                require(maps[branch] == [[["BackSpace"], ["undo"]]], maps[branch])
                continue  # Rust Session handles raw key rollback.
            for k, *run in maps[branch]:
                key = quoted(k)
                require(key and key.isascii() and key.isprintable() and " " not in key, key)
                keys.setdefault(key, (intern(run), intern(ops)))
        # Longest first, with state branch order deciding equal keys.
        rules = sorted(keys, key=lambda v: (v[0], -len(v), v))
        offsets = [0]
        for byte in range(32, 128):
            offsets.append(offsets[-1] + sum(ord(k[0]) == byte for k in rules))
        blocks.append((name,entry,offsets,rules,keys))
    out = [
        "// @generated by data/khipro/compile.py; see MIT notice in data/khipro.",
        f"const REGISTERS: usize = {len(vars)};",
        *(f"const {n}: &[Op] = {program};" for program, n in programs.items()),
        "const STATES: &[State] = &["
    ]
    for name,entry,offsets,rules,keys in blocks:
        out.extend([f"    // {name}", "    State {", f"        enter: {entry},",
                    f"        offsets: &{offsets},", "        rules: &["])
        for key in rules:
            # quoted ASCII strings are valid Rust byte strings.
            m, h = keys[key]
            out.append(f"            Rule {{ key: b{rust(key)}, map: {m}, branch: {h} }},")
        out.extend(["        ],", "    },"])
    out.append("];")
    return "\n".join(out) + "\n"


def main():
    options = argparse.ArgumentParser()
    options.add_argument("--check", action="store_true")
    args = options.parse_args()
    expected = generate(SOURCE.read_bytes())
    if args.check:
        require(DEST.read_text() == expected, "stale Khipro tables")
    else:
        DEST.write_text(expected)


if __name__ == "__main__":
    main()
