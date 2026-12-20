"""Guide previews are bounded, ephemeral calls to Borno's Linux Rust CLI."""
from __future__ import annotations

import json
from pathlib import Path
import subprocess


LAYOUTS = {
    "borno": ("Borno Phonetic", "Type Roman keys the way the word sounds. This is Borno's desktop phonetic layout."),
    "avro": ("Avro Phonetic", "Practice our Avro-compatible renderer. Capital letters can change the result."),
    "khipro": ("Khipro Classic", "Practice the desktop Khipro key sequences, including conjuncts and dependent vowels."),
    "national": ("National (XKB Jatiya)", "A physical-key layout based on the XKB Jatiya variant, not a certification claim."),
    "probhat": ("Probhat (XKB)", "A physical-key layout based on the XKB Probhat variant."),
    "latin": ("Latin pass-through", "Leaves text unchanged. Use it when you want to type Roman text."),
}
LAYERS = ("Base", "Shift", "Right Alt", "Shift + Right Alt")
REPLAY_LAYERS = ("-", "shift", "level3", "shift+level3")
FIXED = ("national", "probhat")
KEY_ROWS = (
    ((41, "\u0060"),) + tuple(zip(range(2, 14), "1234567890-=")),
    tuple(zip(range(16, 28), "qwertyuiop[]")) + ((43, "\\"),),
    tuple(zip(range(30, 41), "asdfghjkl;'")),
    tuple(zip(range(44, 54), "zxcvbnm,./")),
)
ALL_CODES = tuple(code for row in KEY_ROWS for code, _ in row)
FIXED_SAMPLES = {
    "national": ("f h Shift+Q Shift+V h", ((33, 0), (35, 0), (16, 1), (47, 1), (35, 0))),
    "probhat": ("b a Shift+L l a", ((48, 0), (30, 0), (38, 1), (38, 0), (30, 0))),
}
EXAMPLES = {
    "borno": (
        ("Everyday", ("ami", "bangla", "salam", "bhalo", "kanna", "dhonnobad")),
        ("Vowels", ("a", "aa", "i", "u", "e", "oi", "ou")),
        ("Consonants", ("b", "bh", "k", "kh", "g", "gh", "sh")),
        ("Conjuncts", ("kt", "nt", "nd", "st", "rkk")),
    ),
    "avro": (
        ("Everyday", ("ami", "bangla", "valo", "kemon", "sokal", "dhonnobad")),
        ("Vowels", ("a", "a" + chr(96), "i", "I", "u", "U", "oi", "ou")),
        ("Consonants", ("b", "bh", "k", "kh", "T", "D", "Sh")),
        ("Conjuncts", ("kkh", "ngk", "nT", "st", "kSh")),
    ),
    "khipro": (
        ("Everyday", ("ami", "baMla", "salam", "valo", "sokal", "dhonnobad")),
        ("Vowels", ("a", "i", "I", "u", "U", "e")),
        ("Consonants", ("b", "bh", "k", "kh", "g", "gh", "sh")),
        ("Conjuncts", ("kt", "nt", "nd", "st", "kkh")),
    ),
}
MAX_PREVIEW_CHARS = 240


class EngineError(RuntimeError):
    pass


def _request(binary: Path, command: str, layout: str, data: str, timeout: float) -> str:
    if layout not in LAYOUTS:
        raise EngineError("Unknown Borno layout.")
    try:
        result = subprocess.run(
            [str(binary), command, "--layout", layout],
            input=data, encoding="utf-8", stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
            timeout=timeout, check=True,
        )
        return result.stdout
    except (OSError, UnicodeError, subprocess.SubprocessError) as error:
        raise EngineError("The local Borno practice engine is unavailable.") from error


def convert(binary: Path, layout: str, value: str) -> str:
    if len(value) > MAX_PREVIEW_CHARS or "\x00" in value:
        raise EngineError("This practice field accepts up to 240 characters and no NUL.")
    return _request(binary, "convert", layout, value, 1)


def generate_map(binary: Path) -> dict:
    """Enumerate every key/layer from the exact packaged CLI, never a second key table."""
    maps = {}
    for layout in FIXED:
        entries = [f"press\t{code}\t{modifier}"
                   for code in ALL_CODES for modifier in REPLAY_LAYERS]
        result = _request(binary, "replay", layout, "focus\teditable\n" + "\n".join(entries) + "\n", 8)
        lines = result.splitlines()
        if len(lines) != len(entries) + 1:
            raise EngineError("The layout engine returned an incomplete guide.")
        keys = {}
        index = 1
        for code in ALL_CODES:
            levels = []
            for _ in LAYERS:
                cells = lines[index].split("\t", 3)
                index += 1
                if len(cells) != 4 or cells[2] not in ("commit", "none"):
                    raise EngineError("The layout engine returned an invalid guide event.")
                levels.append(json.loads(cells[3]) if cells[2] == "commit" else "")
            keys[str(code)] = levels
        maps[layout] = keys
    validate_map(maps)
    return maps


def validate_map(maps: dict) -> None:
    if not isinstance(maps, dict) or set(maps) != set(FIXED):
        raise EngineError("The Borno positional guide needs both National and Probhat maps.")
    for layout, mapping in maps.items():
        if not isinstance(mapping, dict) or set(mapping) != {str(code) for code in ALL_CODES}:
            raise EngineError("The Borno positional guide needs all 47 expected keys.")
        for levels in mapping.values():
            if (not isinstance(levels, list) or len(levels) != len(LAYERS) or
                any(not isinstance(text, str) or len(text) > 8 or
                    any(not ch.isprintable() and ch not in "\u200c\u200d" for ch in text)
                    for text in levels)):
                raise EngineError("A Borno positional guide key has an invalid value.")
        sample = "".join(mapping[str(code)][level] for code, level in FIXED_SAMPLES[layout][1])
        if sample != "বাংলা":
            raise EngineError("The Borno positional guide did not pass its Bangla sample.")


def key_legend(text: str) -> str:
    if text == "\u200c":
        return "ZWNJ"
    if text == "\u200d":
        return "ZWJ"
    if text and (0x09BC <= ord(text[0]) <= 0x09CD or ord(text[0]) in (0x09D7, 0x09E2, 0x09E3)):
        return "◌" + text
    return text or "–"
