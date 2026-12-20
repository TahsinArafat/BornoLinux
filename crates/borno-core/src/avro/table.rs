// SPDX-License-Identifier: MPL-1.1
// Derived 2026-12-19 from the Avro Keyboard for Mac rule data by OmicronLab.
// Source and derivation: ../../data/avro/NOTICE.md. Do not edit.
// The contents of these files are subject to the Mozilla Public License
// Version 1.1 (the "License"); you may not use them except in compliance
// with the License. You may obtain a copy of the License at
// https://www.mozilla.org/MPL/1.1/ or in ../../data/avro/MPL-1.1.txt.
//
// Software distributed under the License is distributed on an "AS IS"
// basis, WITHOUT WARRANTY OF ANY KIND, either express or implied. See the
// License for the specific language governing rights and limitations
// under the License.
//
// The Original Code is the Avro Keyboard for Mac phonetic rule data.
// The Initial Developer of the Original Code is OmicronLab.
// Portions created by OmicronLab are Copyright (C) 2014 OmicronLab,
// as stated in the original Avro Keyboard for Mac credits.
// All Rights Reserved.
//
// Contributor(s): Rifat-Un-Nabi, Sarim Khan, Mehdi Hasan Khan and the
// credited iAvro contributors; the ImRIzo/iAvro-arm64 maintainers; and
// Borno contributors (2026 indexed Rust rule table). This notice is
// specific to the covered data and derived rule table, not a project-wide
// license for independent Borno software.
use super::{Condition, Contextual, Pattern, Scope, Side};
const P0: Pattern = Pattern {
    key: b"$",
    text: "৳",
    contexts: &[],
};
const P1: Pattern = Pattern {
    key: b",,",
    text: "্‌",
    contexts: &[],
};
const P2: Pattern = Pattern {
    key: b",",
    text: ",",
    contexts: &[],
};
const P3: Pattern = Pattern {
    key: b"...",
    text: "...",
    contexts: &[],
};
const P4: Pattern = Pattern {
    key: b"..",
    text: "।।",
    contexts: &[],
};
const P5: Pattern = Pattern {
    key: b".`",
    text: ".",
    contexts: &[],
};
const P6: Pattern = Pattern {
    key: b".",
    text: "।",
    contexts: &[
        Contextual {
            text: ".",
            checks: &[
                Condition {
                    side: Side::After,
                    scope: Scope::Number,
                    invert: false,
                },
            ],
        },
    ],
};
const P7: Pattern = Pattern {
    key: b"0",
    text: "০",
    contexts: &[],
};
const P8: Pattern = Pattern {
    key: b"1",
    text: "১",
    contexts: &[],
};
const P9: Pattern = Pattern {
    key: b"2",
    text: "২",
    contexts: &[],
};
const P10: Pattern = Pattern {
    key: b"3",
    text: "৩",
    contexts: &[],
};
const P11: Pattern = Pattern {
    key: b"4",
    text: "৪",
    contexts: &[],
};
const P12: Pattern = Pattern {
    key: b"5",
    text: "৫",
    contexts: &[],
};
const P13: Pattern = Pattern {
    key: b"6",
    text: "৬",
    contexts: &[],
};
const P14: Pattern = Pattern {
    key: b"7",
    text: "৭",
    contexts: &[],
};
const P15: Pattern = Pattern {
    key: b"8",
    text: "৮",
    contexts: &[],
};
const P16: Pattern = Pattern {
    key: b"9",
    text: "৯",
    contexts: &[],
};
const P17: Pattern = Pattern {
    key: b":`",
    text: ":",
    contexts: &[],
};
const P18: Pattern = Pattern {
    key: b":",
    text: "ঃ",
    contexts: &[
        Contextual {
            text: ":",
            checks: &[
                Condition {
                    side: Side::After,
                    scope: Scope::Number,
                    invert: false,
                },
            ],
        },
    ],
};
const P19: Pattern = Pattern {
    key: b"AZ",
    text: "অ্যা",
    contexts: &[],
};
const P20: Pattern = Pattern {
    key: b"A`",
    text: "া",
    contexts: &[],
};
const P21: Pattern = Pattern {
    key: b"DD",
    text: "ড্ড",
    contexts: &[],
};
const P22: Pattern = Pattern {
    key: b"Dh",
    text: "ঢ",
    contexts: &[],
};
const P23: Pattern = Pattern {
    key: b"D",
    text: "ড",
    contexts: &[],
};
const P24: Pattern = Pattern {
    key: b"Gdh",
    text: "গ্ধ",
    contexts: &[],
};
const P25: Pattern = Pattern {
    key: b"Ghn",
    text: "ঘ্ন",
    contexts: &[],
};
const P26: Pattern = Pattern {
    key: b"GG",
    text: "জ্ঞ",
    contexts: &[],
};
const P27: Pattern = Pattern {
    key: b"GN",
    text: "গ্ণ",
    contexts: &[],
};
const P28: Pattern = Pattern {
    key: b"Gg",
    text: "জ্ঞ",
    contexts: &[],
};
const P29: Pattern = Pattern {
    key: b"Gh",
    text: "ঘ",
    contexts: &[],
};
const P30: Pattern = Pattern {
    key: b"Gl",
    text: "গ্ল",
    contexts: &[],
};
const P31: Pattern = Pattern {
    key: b"Gm",
    text: "গ্ম",
    contexts: &[],
};
const P32: Pattern = Pattern {
    key: b"Gn",
    text: "গ্ন",
    contexts: &[],
};
const P33: Pattern = Pattern {
    key: b"G",
    text: "গ",
    contexts: &[],
};
const P34: Pattern = Pattern {
    key: b"I`",
    text: "ী",
    contexts: &[],
};
const P35: Pattern = Pattern {
    key: b"I",
    text: "ী",
    contexts: &[
        Contextual {
            text: "ঈ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ঈ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P36: Pattern = Pattern {
    key: b"J",
    text: "জ",
    contexts: &[],
};
const P37: Pattern = Pattern {
    key: b"NgkSh",
    text: "ঙ্ক্ষ",
    contexts: &[],
};
const P38: Pattern = Pattern {
    key: b"Ngkkh",
    text: "ঙ্ক্ষ",
    contexts: &[],
};
const P39: Pattern = Pattern {
    key: b"NGch",
    text: "ঞ্ছ",
    contexts: &[],
};
const P40: Pattern = Pattern {
    key: b"NGjh",
    text: "ঞ্ঝ",
    contexts: &[],
};
const P41: Pattern = Pattern {
    key: b"Nggh",
    text: "ঙ্ঘ",
    contexts: &[],
};
const P42: Pattern = Pattern {
    key: b"Ngkh",
    text: "ঙ্খ",
    contexts: &[],
};
const P43: Pattern = Pattern {
    key: b"Ngkx",
    text: "ঙ্ক্ষ",
    contexts: &[],
};
const P44: Pattern = Pattern {
    key: b"NDh",
    text: "ণ্ঢ",
    contexts: &[],
};
const P45: Pattern = Pattern {
    key: b"NGc",
    text: "ঞ্চ",
    contexts: &[],
};
const P46: Pattern = Pattern {
    key: b"NGj",
    text: "ঞ্জ",
    contexts: &[],
};
const P47: Pattern = Pattern {
    key: b"NGr",
    text: "ঞর",
    contexts: &[],
};
const P48: Pattern = Pattern {
    key: b"NTh",
    text: "ণ্ঠ",
    contexts: &[],
};
const P49: Pattern = Pattern {
    key: b"Ngg",
    text: "ঙ্গ",
    contexts: &[],
};
const P50: Pattern = Pattern {
    key: b"Ngk",
    text: "ঙ্ক",
    contexts: &[],
};
const P51: Pattern = Pattern {
    key: b"Ngm",
    text: "ঙ্ম",
    contexts: &[],
};
const P52: Pattern = Pattern {
    key: b"Ngr",
    text: "ঙর",
    contexts: &[],
};
const P53: Pattern = Pattern {
    key: b"Ngx",
    text: "ঙ্ষ",
    contexts: &[],
};
const P54: Pattern = Pattern {
    key: b"ND",
    text: "ণ্ড",
    contexts: &[],
};
const P55: Pattern = Pattern {
    key: b"NG",
    text: "ঞ",
    contexts: &[],
};
const P56: Pattern = Pattern {
    key: b"NN",
    text: "ণ্ণ",
    contexts: &[],
};
const P57: Pattern = Pattern {
    key: b"NT",
    text: "ণ্ট",
    contexts: &[],
};
const P58: Pattern = Pattern {
    key: b"Ng",
    text: "ঙ",
    contexts: &[],
};
const P59: Pattern = Pattern {
    key: b"Nm",
    text: "ণ্ম",
    contexts: &[],
};
const P60: Pattern = Pattern {
    key: b"Nn",
    text: "ণ্ন",
    contexts: &[],
};
const P61: Pattern = Pattern {
    key: b"N",
    text: "ণ",
    contexts: &[],
};
const P62: Pattern = Pattern {
    key: b"OI`",
    text: "ৈ",
    contexts: &[],
};
const P63: Pattern = Pattern {
    key: b"OU`",
    text: "ৌ",
    contexts: &[],
};
const P64: Pattern = Pattern {
    key: b"OI",
    text: "ৈ",
    contexts: &[
        Contextual {
            text: "ঐ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ঐ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P65: Pattern = Pattern {
    key: b"OU",
    text: "ৌ",
    contexts: &[
        Contextual {
            text: "ঔ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ঔ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P66: Pattern = Pattern {
    key: b"O`",
    text: "ো",
    contexts: &[],
};
const P67: Pattern = Pattern {
    key: b"O",
    text: "ো",
    contexts: &[
        Contextual {
            text: "ও",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ও",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P68: Pattern = Pattern {
    key: b"Rg",
    text: "ড়্গ",
    contexts: &[],
};
const P69: Pattern = Pattern {
    key: b"Rh",
    text: "ঢ়",
    contexts: &[],
};
const P70: Pattern = Pattern {
    key: b"R",
    text: "ড়",
    contexts: &[],
};
const P71: Pattern = Pattern {
    key: b"ShTh",
    text: "ষ্ঠ",
    contexts: &[],
};
const P72: Pattern = Pattern {
    key: b"Shph",
    text: "ষ্ফ",
    contexts: &[],
};
const P73: Pattern = Pattern {
    key: b"Sch",
    text: "শ্ছ",
    contexts: &[],
};
const P74: Pattern = Pattern {
    key: b"ShN",
    text: "ষ্ণ",
    contexts: &[],
};
const P75: Pattern = Pattern {
    key: b"ShT",
    text: "ষ্ট",
    contexts: &[],
};
const P76: Pattern = Pattern {
    key: b"Shf",
    text: "ষ্ফ",
    contexts: &[],
};
const P77: Pattern = Pattern {
    key: b"Shk",
    text: "ষ্ক",
    contexts: &[],
};
const P78: Pattern = Pattern {
    key: b"Shm",
    text: "ষ্ম",
    contexts: &[],
};
const P79: Pattern = Pattern {
    key: b"Shp",
    text: "ষ্প",
    contexts: &[],
};
const P80: Pattern = Pattern {
    key: b"Sc",
    text: "শ্চ",
    contexts: &[],
};
const P81: Pattern = Pattern {
    key: b"Sh",
    text: "ষ",
    contexts: &[],
};
const P82: Pattern = Pattern {
    key: b"Sl",
    text: "শ্ল",
    contexts: &[],
};
const P83: Pattern = Pattern {
    key: b"Sm",
    text: "শ্ম",
    contexts: &[],
};
const P84: Pattern = Pattern {
    key: b"Sn",
    text: "শ্ন",
    contexts: &[],
};
const P85: Pattern = Pattern {
    key: b"St",
    text: "শ্ত",
    contexts: &[],
};
const P86: Pattern = Pattern {
    key: b"S",
    text: "শ",
    contexts: &[],
};
const P87: Pattern = Pattern {
    key: b"TT",
    text: "ট্ট",
    contexts: &[],
};
const P88: Pattern = Pattern {
    key: b"Th",
    text: "ঠ",
    contexts: &[],
};
const P89: Pattern = Pattern {
    key: b"Tm",
    text: "ট্ম",
    contexts: &[],
};
const P90: Pattern = Pattern {
    key: b"T",
    text: "ট",
    contexts: &[],
};
const P91: Pattern = Pattern {
    key: b"U`",
    text: "ূ",
    contexts: &[],
};
const P92: Pattern = Pattern {
    key: b"U",
    text: "ূ",
    contexts: &[
        Contextual {
            text: "ঊ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ঊ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P93: Pattern = Pattern {
    key: b"Y",
    text: "য়",
    contexts: &[],
};
const P94: Pattern = Pattern {
    key: b"Z",
    text: "্য",
    contexts: &[],
};
const P95: Pattern = Pattern {
    key: b"^`",
    text: "^",
    contexts: &[],
};
const P96: Pattern = Pattern {
    key: b"^",
    text: "ঁ",
    contexts: &[],
};
const P97: Pattern = Pattern {
    key: b"`",
    text: "",
    contexts: &[],
};
const P98: Pattern = Pattern {
    key: b"aZ",
    text: "অ্যা",
    contexts: &[],
};
const P99: Pattern = Pattern {
    key: b"a`",
    text: "া",
    contexts: &[],
};
const P100: Pattern = Pattern {
    key: b"a",
    text: "া",
    contexts: &[
        Contextual {
            text: "আ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "য়া",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"a"),
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "আ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"a"),
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P101: Pattern = Pattern {
    key: b"bdh",
    text: "ব্ধ",
    contexts: &[],
};
const P102: Pattern = Pattern {
    key: b"bhl",
    text: "ভ্ল",
    contexts: &[],
};
const P103: Pattern = Pattern {
    key: b"bb",
    text: "ব্ব",
    contexts: &[],
};
const P104: Pattern = Pattern {
    key: b"bd",
    text: "ব্দ",
    contexts: &[],
};
const P105: Pattern = Pattern {
    key: b"bh",
    text: "ভ",
    contexts: &[],
};
const P106: Pattern = Pattern {
    key: b"bj",
    text: "ব্জ",
    contexts: &[],
};
const P107: Pattern = Pattern {
    key: b"bl",
    text: "ব্ল",
    contexts: &[],
};
const P108: Pattern = Pattern {
    key: b"b",
    text: "ব",
    contexts: &[],
};
const P109: Pattern = Pattern {
    key: b"cNG",
    text: "চ্ঞ",
    contexts: &[],
};
const P110: Pattern = Pattern {
    key: b"cch",
    text: "চ্ছ",
    contexts: &[],
};
const P111: Pattern = Pattern {
    key: b"cc",
    text: "চ্চ",
    contexts: &[],
};
const P112: Pattern = Pattern {
    key: b"ch",
    text: "ছ",
    contexts: &[],
};
const P113: Pattern = Pattern {
    key: b"c",
    text: "চ",
    contexts: &[],
};
const P114: Pattern = Pattern {
    key: b"dbh",
    text: "দ্ভ",
    contexts: &[],
};
const P115: Pattern = Pattern {
    key: b"ddh",
    text: "দ্ধ",
    contexts: &[],
};
const P116: Pattern = Pattern {
    key: b"dgh",
    text: "দ্ঘ",
    contexts: &[],
};
const P117: Pattern = Pattern {
    key: b"dhm",
    text: "ধ্ম",
    contexts: &[],
};
const P118: Pattern = Pattern {
    key: b"dhn",
    text: "ধ্ন",
    contexts: &[],
};
const P119: Pattern = Pattern {
    key: b"dd",
    text: "দ্দ",
    contexts: &[],
};
const P120: Pattern = Pattern {
    key: b"dg",
    text: "দ্গ",
    contexts: &[],
};
const P121: Pattern = Pattern {
    key: b"dh",
    text: "ধ",
    contexts: &[],
};
const P122: Pattern = Pattern {
    key: b"dm",
    text: "দ্ম",
    contexts: &[],
};
const P123: Pattern = Pattern {
    key: b"dv",
    text: "দ্ভ",
    contexts: &[],
};
const P124: Pattern = Pattern {
    key: b"d",
    text: "দ",
    contexts: &[],
};
const P125: Pattern = Pattern {
    key: b"ee`",
    text: "ী",
    contexts: &[],
};
const P126: Pattern = Pattern {
    key: b"e`",
    text: "ে",
    contexts: &[],
};
const P127: Pattern = Pattern {
    key: b"ee",
    text: "ী",
    contexts: &[
        Contextual {
            text: "ঈ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ঈ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P128: Pattern = Pattern {
    key: b"e",
    text: "ে",
    contexts: &[
        Contextual {
            text: "এ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "এ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P129: Pattern = Pattern {
    key: b"fl",
    text: "ফ্ল",
    contexts: &[],
};
const P130: Pattern = Pattern {
    key: b"f",
    text: "ফ",
    contexts: &[],
};
const P131: Pattern = Pattern {
    key: b"gdh",
    text: "গ্ধ",
    contexts: &[],
};
const P132: Pattern = Pattern {
    key: b"ghn",
    text: "ঘ্ন",
    contexts: &[],
};
const P133: Pattern = Pattern {
    key: b"gG",
    text: "জ্ঞ",
    contexts: &[],
};
const P134: Pattern = Pattern {
    key: b"gN",
    text: "গ্ণ",
    contexts: &[],
};
const P135: Pattern = Pattern {
    key: b"gg",
    text: "জ্ঞ",
    contexts: &[],
};
const P136: Pattern = Pattern {
    key: b"gh",
    text: "ঘ",
    contexts: &[],
};
const P137: Pattern = Pattern {
    key: b"gl",
    text: "গ্ল",
    contexts: &[],
};
const P138: Pattern = Pattern {
    key: b"gm",
    text: "গ্ম",
    contexts: &[],
};
const P139: Pattern = Pattern {
    key: b"gn",
    text: "গ্ন",
    contexts: &[],
};
const P140: Pattern = Pattern {
    key: b"g",
    text: "গ",
    contexts: &[],
};
const P141: Pattern = Pattern {
    key: b"hN",
    text: "হ্ণ",
    contexts: &[],
};
const P142: Pattern = Pattern {
    key: b"hl",
    text: "হ্ল",
    contexts: &[],
};
const P143: Pattern = Pattern {
    key: b"hm",
    text: "হ্ম",
    contexts: &[],
};
const P144: Pattern = Pattern {
    key: b"hn",
    text: "হ্ন",
    contexts: &[],
};
const P145: Pattern = Pattern {
    key: b"h",
    text: "হ",
    contexts: &[],
};
const P146: Pattern = Pattern {
    key: b"i`",
    text: "ি",
    contexts: &[],
};
const P147: Pattern = Pattern {
    key: b"i",
    text: "ি",
    contexts: &[
        Contextual {
            text: "ই",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ই",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P148: Pattern = Pattern {
    key: b"jNG",
    text: "জ্ঞ",
    contexts: &[],
};
const P149: Pattern = Pattern {
    key: b"jjh",
    text: "জ্ঝ",
    contexts: &[],
};
const P150: Pattern = Pattern {
    key: b"jh",
    text: "ঝ",
    contexts: &[],
};
const P151: Pattern = Pattern {
    key: b"jj",
    text: "জ্জ",
    contexts: &[],
};
const P152: Pattern = Pattern {
    key: b"j",
    text: "জ",
    contexts: &[],
};
const P153: Pattern = Pattern {
    key: b"kShN",
    text: "ক্ষ্ণ",
    contexts: &[],
};
const P154: Pattern = Pattern {
    key: b"kShm",
    text: "ক্ষ্ম",
    contexts: &[],
};
const P155: Pattern = Pattern {
    key: b"kkhN",
    text: "ক্ষ্ণ",
    contexts: &[],
};
const P156: Pattern = Pattern {
    key: b"kkhm",
    text: "ক্ষ্ম",
    contexts: &[],
};
const P157: Pattern = Pattern {
    key: b"kSh",
    text: "ক্ষ",
    contexts: &[],
};
const P158: Pattern = Pattern {
    key: b"kkh",
    text: "ক্ষ",
    contexts: &[],
};
const P159: Pattern = Pattern {
    key: b"ksh",
    text: "কশ",
    contexts: &[],
};
const P160: Pattern = Pattern {
    key: b"kxN",
    text: "ক্ষ্ণ",
    contexts: &[],
};
const P161: Pattern = Pattern {
    key: b"kxm",
    text: "ক্ষ্ম",
    contexts: &[],
};
const P162: Pattern = Pattern {
    key: b"kT",
    text: "ক্ট",
    contexts: &[],
};
const P163: Pattern = Pattern {
    key: b"kh",
    text: "খ",
    contexts: &[],
};
const P164: Pattern = Pattern {
    key: b"kk",
    text: "ক্ক",
    contexts: &[],
};
const P165: Pattern = Pattern {
    key: b"kl",
    text: "ক্ল",
    contexts: &[],
};
const P166: Pattern = Pattern {
    key: b"ks",
    text: "ক্স",
    contexts: &[],
};
const P167: Pattern = Pattern {
    key: b"kt",
    text: "ক্ত",
    contexts: &[],
};
const P168: Pattern = Pattern {
    key: b"kx",
    text: "ক্ষ",
    contexts: &[],
};
const P169: Pattern = Pattern {
    key: b"k",
    text: "ক",
    contexts: &[],
};
const P170: Pattern = Pattern {
    key: b"lbh",
    text: "ল্ভ",
    contexts: &[],
};
const P171: Pattern = Pattern {
    key: b"ldh",
    text: "ল্ধ",
    contexts: &[],
};
const P172: Pattern = Pattern {
    key: b"lgh",
    text: "লঘ",
    contexts: &[],
};
const P173: Pattern = Pattern {
    key: b"lkh",
    text: "লখ",
    contexts: &[],
};
const P174: Pattern = Pattern {
    key: b"lph",
    text: "লফ",
    contexts: &[],
};
const P175: Pattern = Pattern {
    key: b"lD",
    text: "ল্ড",
    contexts: &[],
};
const P176: Pattern = Pattern {
    key: b"lT",
    text: "ল্ট",
    contexts: &[],
};
const P177: Pattern = Pattern {
    key: b"lb",
    text: "ল্ব",
    contexts: &[],
};
const P178: Pattern = Pattern {
    key: b"lg",
    text: "ল্গ",
    contexts: &[],
};
const P179: Pattern = Pattern {
    key: b"lk",
    text: "ল্ক",
    contexts: &[],
};
const P180: Pattern = Pattern {
    key: b"ll",
    text: "ল্ল",
    contexts: &[],
};
const P181: Pattern = Pattern {
    key: b"lm",
    text: "ল্ম",
    contexts: &[],
};
const P182: Pattern = Pattern {
    key: b"lp",
    text: "ল্প",
    contexts: &[],
};
const P183: Pattern = Pattern {
    key: b"lv",
    text: "ল্ভ",
    contexts: &[],
};
const P184: Pattern = Pattern {
    key: b"l",
    text: "ল",
    contexts: &[],
};
const P185: Pattern = Pattern {
    key: b"mbh",
    text: "ম্ভ",
    contexts: &[],
};
const P186: Pattern = Pattern {
    key: b"mph",
    text: "ম্ফ",
    contexts: &[],
};
const P187: Pattern = Pattern {
    key: b"mpl",
    text: "মপ্ল",
    contexts: &[],
};
const P188: Pattern = Pattern {
    key: b"mth",
    text: "ম্থ",
    contexts: &[],
};
const P189: Pattern = Pattern {
    key: b"mb",
    text: "ম্ব",
    contexts: &[],
};
const P190: Pattern = Pattern {
    key: b"mf",
    text: "ম্ফ",
    contexts: &[],
};
const P191: Pattern = Pattern {
    key: b"ml",
    text: "ম্ল",
    contexts: &[],
};
const P192: Pattern = Pattern {
    key: b"mm",
    text: "ম্ম",
    contexts: &[],
};
const P193: Pattern = Pattern {
    key: b"mn",
    text: "ম্ন",
    contexts: &[],
};
const P194: Pattern = Pattern {
    key: b"mp",
    text: "ম্প",
    contexts: &[],
};
const P195: Pattern = Pattern {
    key: b"mv",
    text: "ম্ভ",
    contexts: &[],
};
const P196: Pattern = Pattern {
    key: b"m",
    text: "ম",
    contexts: &[],
};
const P197: Pattern = Pattern {
    key: b"ngOI",
    text: "ঙ্গৈ",
    contexts: &[],
};
const P198: Pattern = Pattern {
    key: b"ngOU",
    text: "ঙ্গৌ",
    contexts: &[],
};
const P199: Pattern = Pattern {
    key: b"nTh",
    text: "ন্ঠ",
    contexts: &[],
};
const P200: Pattern = Pattern {
    key: b"nch",
    text: "ঞ্ছ",
    contexts: &[],
};
const P201: Pattern = Pattern {
    key: b"ndh",
    text: "ন্ধ",
    contexts: &[],
};
const P202: Pattern = Pattern {
    key: b"ngI",
    text: "ঙ্গী",
    contexts: &[],
};
const P203: Pattern = Pattern {
    key: b"ngO",
    text: "ঙ্গো",
    contexts: &[],
};
const P204: Pattern = Pattern {
    key: b"ngU",
    text: "ঙ্গূ",
    contexts: &[],
};
const P205: Pattern = Pattern {
    key: b"nga",
    text: "ঙ্গা",
    contexts: &[],
};
const P206: Pattern = Pattern {
    key: b"nge",
    text: "ঙ্গে",
    contexts: &[],
};
const P207: Pattern = Pattern {
    key: b"ngh",
    text: "ঙ্ঘ",
    contexts: &[],
};
const P208: Pattern = Pattern {
    key: b"ngi",
    text: "ঙ্গি",
    contexts: &[],
};
const P209: Pattern = Pattern {
    key: b"ngo",
    text: "ঙ্গ",
    contexts: &[],
};
const P210: Pattern = Pattern {
    key: b"ngr",
    text: "ংর",
    contexts: &[],
};
const P211: Pattern = Pattern {
    key: b"ngu",
    text: "ঙ্গু",
    contexts: &[],
};
const P212: Pattern = Pattern {
    key: b"njh",
    text: "ঞ্ঝ",
    contexts: &[],
};
const P213: Pattern = Pattern {
    key: b"nkh",
    text: "ঙ্খ",
    contexts: &[],
};
const P214: Pattern = Pattern {
    key: b"nsh",
    text: "নশ",
    contexts: &[],
};
const P215: Pattern = Pattern {
    key: b"nth",
    text: "ন্থ",
    contexts: &[],
};
const P216: Pattern = Pattern {
    key: b"nD",
    text: "ন্ড",
    contexts: &[],
};
const P217: Pattern = Pattern {
    key: b"nT",
    text: "ন্ট",
    contexts: &[],
};
const P218: Pattern = Pattern {
    key: b"nc",
    text: "ঞ্চ",
    contexts: &[],
};
const P219: Pattern = Pattern {
    key: b"nd",
    text: "ন্দ",
    contexts: &[],
};
const P220: Pattern = Pattern {
    key: b"ng",
    text: "ং",
    contexts: &[],
};
const P221: Pattern = Pattern {
    key: b"nj",
    text: "ঞ্জ",
    contexts: &[],
};
const P222: Pattern = Pattern {
    key: b"nk",
    text: "ঙ্ক",
    contexts: &[],
};
const P223: Pattern = Pattern {
    key: b"nm",
    text: "ন্ম",
    contexts: &[],
};
const P224: Pattern = Pattern {
    key: b"nn",
    text: "ন্ন",
    contexts: &[],
};
const P225: Pattern = Pattern {
    key: b"ns",
    text: "ন্স",
    contexts: &[],
};
const P226: Pattern = Pattern {
    key: b"nt",
    text: "ন্ত",
    contexts: &[],
};
const P227: Pattern = Pattern {
    key: b"n",
    text: "ন",
    contexts: &[],
};
const P228: Pattern = Pattern {
    key: b"oo`",
    text: "ু",
    contexts: &[],
};
const P229: Pattern = Pattern {
    key: b"oZ",
    text: "অ্য",
    contexts: &[],
};
const P230: Pattern = Pattern {
    key: b"o`",
    text: "",
    contexts: &[],
};
const P231: Pattern = Pattern {
    key: b"oo",
    text: "ু",
    contexts: &[
        Contextual {
            text: "উ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "উ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P232: Pattern = Pattern {
    key: b"o",
    text: "",
    contexts: &[
        Contextual {
            text: "ও",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Vowel,
                    invert: false,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"o"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "অ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Vowel,
                    invert: false,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"o"),
                    invert: false,
                },
            ],
        },
        Contextual {
            text: "অ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P233: Pattern = Pattern {
    key: b"phl",
    text: "ফ্ল",
    contexts: &[],
};
const P234: Pattern = Pattern {
    key: b"psh",
    text: "পশ",
    contexts: &[],
};
const P235: Pattern = Pattern {
    key: b"pT",
    text: "প্ট",
    contexts: &[],
};
const P236: Pattern = Pattern {
    key: b"ph",
    text: "ফ",
    contexts: &[],
};
const P237: Pattern = Pattern {
    key: b"pl",
    text: "প্ল",
    contexts: &[],
};
const P238: Pattern = Pattern {
    key: b"pn",
    text: "প্ন",
    contexts: &[],
};
const P239: Pattern = Pattern {
    key: b"pp",
    text: "প্প",
    contexts: &[],
};
const P240: Pattern = Pattern {
    key: b"ps",
    text: "প্স",
    contexts: &[],
};
const P241: Pattern = Pattern {
    key: b"pt",
    text: "প্ত",
    contexts: &[],
};
const P242: Pattern = Pattern {
    key: b"p",
    text: "প",
    contexts: &[],
};
const P243: Pattern = Pattern {
    key: b"q",
    text: "ক",
    contexts: &[],
};
const P244: Pattern = Pattern {
    key: b"rri`",
    text: "ৃ",
    contexts: &[],
};
const P245: Pattern = Pattern {
    key: b"rrZ",
    text: "রর‍্য",
    contexts: &[],
};
const P246: Pattern = Pattern {
    key: b"rri",
    text: "ৃ",
    contexts: &[
        Contextual {
            text: "ঋ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ঋ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P247: Pattern = Pattern {
    key: b"rry",
    text: "রর‍্য",
    contexts: &[],
};
const P248: Pattern = Pattern {
    key: b"rZ",
    text: "র‍্য",
    contexts: &[
        Contextual {
            text: "্র্য",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: false,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"r"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"y"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"w"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"x"),
                    invert: true,
                },
            ],
        },
    ],
};
const P249: Pattern = Pattern {
    key: b"rr",
    text: "রর",
    contexts: &[
        Contextual {
            text: "র্",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Vowel,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"r"),
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Boundary,
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "্রর",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: false,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"r"),
                    invert: true,
                },
            ],
        },
    ],
};
const P250: Pattern = Pattern {
    key: b"ry",
    text: "র‍্য",
    contexts: &[
        Contextual {
            text: "্র্য",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: false,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"r"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"y"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"w"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"x"),
                    invert: true,
                },
            ],
        },
    ],
};
const P251: Pattern = Pattern {
    key: b"r",
    text: "র",
    contexts: &[
        Contextual {
            text: "্র",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: false,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"r"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"y"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"w"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"x"),
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Exact(b"Z"),
                    invert: true,
                },
            ],
        },
    ],
};
const P252: Pattern = Pattern {
    key: b"shch",
    text: "শ্ছ",
    contexts: &[],
};
const P253: Pattern = Pattern {
    key: b"shc",
    text: "শ্চ",
    contexts: &[],
};
const P254: Pattern = Pattern {
    key: b"shl",
    text: "শ্ল",
    contexts: &[],
};
const P255: Pattern = Pattern {
    key: b"shm",
    text: "শ্ম",
    contexts: &[],
};
const P256: Pattern = Pattern {
    key: b"shn",
    text: "শ্ন",
    contexts: &[],
};
const P257: Pattern = Pattern {
    key: b"sht",
    text: "শ্ত",
    contexts: &[],
};
const P258: Pattern = Pattern {
    key: b"skh",
    text: "স্খ",
    contexts: &[],
};
const P259: Pattern = Pattern {
    key: b"skl",
    text: "স্ক্ল",
    contexts: &[],
};
const P260: Pattern = Pattern {
    key: b"sph",
    text: "স্ফ",
    contexts: &[],
};
const P261: Pattern = Pattern {
    key: b"spl",
    text: "স্প্ল",
    contexts: &[],
};
const P262: Pattern = Pattern {
    key: b"sth",
    text: "স্থ",
    contexts: &[],
};
const P263: Pattern = Pattern {
    key: b"sT",
    text: "স্ট",
    contexts: &[],
};
const P264: Pattern = Pattern {
    key: b"sf",
    text: "স্ফ",
    contexts: &[],
};
const P265: Pattern = Pattern {
    key: b"sh",
    text: "শ",
    contexts: &[],
};
const P266: Pattern = Pattern {
    key: b"sk",
    text: "স্ক",
    contexts: &[],
};
const P267: Pattern = Pattern {
    key: b"sl",
    text: "স্ল",
    contexts: &[],
};
const P268: Pattern = Pattern {
    key: b"sm",
    text: "স্ম",
    contexts: &[],
};
const P269: Pattern = Pattern {
    key: b"sn",
    text: "স্ন",
    contexts: &[],
};
const P270: Pattern = Pattern {
    key: b"sp",
    text: "স্প",
    contexts: &[],
};
const P271: Pattern = Pattern {
    key: b"st",
    text: "স্ত",
    contexts: &[],
};
const P272: Pattern = Pattern {
    key: b"s",
    text: "স",
    contexts: &[],
};
const P273: Pattern = Pattern {
    key: b"t``",
    text: "ৎ",
    contexts: &[],
};
const P274: Pattern = Pattern {
    key: b"tth",
    text: "ত্থ",
    contexts: &[],
};
const P275: Pattern = Pattern {
    key: b"th",
    text: "থ",
    contexts: &[],
};
const P276: Pattern = Pattern {
    key: b"tm",
    text: "ত্ম",
    contexts: &[],
};
const P277: Pattern = Pattern {
    key: b"tn",
    text: "ত্ন",
    contexts: &[],
};
const P278: Pattern = Pattern {
    key: b"tt",
    text: "ত্ত",
    contexts: &[],
};
const P279: Pattern = Pattern {
    key: b"t",
    text: "ত",
    contexts: &[],
};
const P280: Pattern = Pattern {
    key: b"u`",
    text: "ু",
    contexts: &[],
};
const P281: Pattern = Pattern {
    key: b"u",
    text: "ু",
    contexts: &[
        Contextual {
            text: "উ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "উ",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Exact(b"`"),
                    invert: true,
                },
            ],
        },
    ],
};
const P282: Pattern = Pattern {
    key: b"vl",
    text: "ভ্ল",
    contexts: &[],
};
const P283: Pattern = Pattern {
    key: b"v",
    text: "ভ",
    contexts: &[],
};
const P284: Pattern = Pattern {
    key: b"w",
    text: "ও",
    contexts: &[
        Contextual {
            text: "ওয়",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
                Condition {
                    side: Side::After,
                    scope: Scope::Vowel,
                    invert: false,
                },
            ],
        },
        Contextual {
            text: "্ব",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: false,
                },
            ],
        },
    ],
};
const P285: Pattern = Pattern {
    key: b"x",
    text: "ক্স",
    contexts: &[
        Contextual {
            text: "এক্স",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P286: Pattern = Pattern {
    key: b"y",
    text: "্য",
    contexts: &[
        Contextual {
            text: "য়",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Consonant,
                    invert: true,
                },
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: true,
                },
            ],
        },
        Contextual {
            text: "ইয়",
            checks: &[
                Condition {
                    side: Side::Before,
                    scope: Scope::Boundary,
                    invert: false,
                },
            ],
        },
    ],
};
const P287: Pattern = Pattern {
    key: b"z",
    text: "য",
    contexts: &[],
};
pub(super) const fn bucket(first: u8) -> &'static [Pattern] {
    match first {
        36 => &[P0],
        44 => &[P1, P2],
        46 => &[P3, P4, P5, P6],
        48 => &[P7],
        49 => &[P8],
        50 => &[P9],
        51 => &[P10],
        52 => &[P11],
        53 => &[P12],
        54 => &[P13],
        55 => &[P14],
        56 => &[P15],
        57 => &[P16],
        58 => &[P17, P18],
        65 => &[P19, P20],
        68 => &[P21, P22, P23],
        71 => &[P24, P25, P26, P27, P28, P29, P30, P31, P32, P33],
        73 => &[P34, P35],
        74 => &[P36],
        78 => &[P37, P38, P39, P40, P41, P42, P43, P44, P45, P46, P47, P48, P49, P50, P51, P52, P53, P54, P55, P56, P57, P58, P59, P60, P61],
        79 => &[P62, P63, P64, P65, P66, P67],
        82 => &[P68, P69, P70],
        83 => &[P71, P72, P73, P74, P75, P76, P77, P78, P79, P80, P81, P82, P83, P84, P85, P86],
        84 => &[P87, P88, P89, P90],
        85 => &[P91, P92],
        89 => &[P93],
        90 => &[P94],
        94 => &[P95, P96],
        96 => &[P97],
        97 => &[P98, P99, P100],
        98 => &[P101, P102, P103, P104, P105, P106, P107, P108],
        99 => &[P109, P110, P111, P112, P113],
        100 => &[P114, P115, P116, P117, P118, P119, P120, P121, P122, P123, P124],
        101 => &[P125, P126, P127, P128],
        102 => &[P129, P130],
        103 => &[P131, P132, P133, P134, P135, P136, P137, P138, P139, P140],
        104 => &[P141, P142, P143, P144, P145],
        105 => &[P146, P147],
        106 => &[P148, P149, P150, P151, P152],
        107 => &[P153, P154, P155, P156, P157, P158, P159, P160, P161, P162, P163, P164, P165, P166, P167, P168, P169],
        108 => &[P170, P171, P172, P173, P174, P175, P176, P177, P178, P179, P180, P181, P182, P183, P184],
        109 => &[P185, P186, P187, P188, P189, P190, P191, P192, P193, P194, P195, P196],
        110 => &[P197, P198, P199, P200, P201, P202, P203, P204, P205, P206, P207, P208, P209, P210, P211, P212, P213, P214, P215, P216, P217, P218, P219, P220, P221, P222, P223, P224, P225, P226, P227],
        111 => &[P228, P229, P230, P231, P232],
        112 => &[P233, P234, P235, P236, P237, P238, P239, P240, P241, P242],
        113 => &[P243],
        114 => &[P244, P245, P246, P247, P248, P249, P250, P251],
        115 => &[P252, P253, P254, P255, P256, P257, P258, P259, P260, P261, P262, P263, P264, P265, P266, P267, P268, P269, P270, P271, P272],
        116 => &[P273, P274, P275, P276, P277, P278, P279],
        117 => &[P280, P281],
        118 => &[P282, P283],
        119 => &[P284],
        120 => &[P285],
        121 => &[P286],
        122 => &[P287],
        _ => &[],
    }
}
