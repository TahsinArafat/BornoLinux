# Borno's positional layouts

This folder accompanies the independent Rust mapping adapter in
crates/borno-core/src/fixed.rs. The Unicode output
assignments were transcribed from the XKeyboardConfig project
(version 2.48, unmodified upstream source carried by Debian 2.48-2), not
from the GPL Windows/Android reference implementations. The matching
upstream redistribution terms are included verbatim in XKB-COPYING.txt.
Retain these two files in distributed archives and app resources.

## Reference variants

- **National (Jatiya, XKB)**: Jamil Ahmed's National Bangla/Bengali
  Standard Keyboard Layout for Bangladesh, (2006), as carried by the symbols/bd 'basic' variant in the pinned release. The upstream file cites
  the Bangladesh Computer Council's original specification and explicitly
  documents missing conjunct shortcuts. This app does not claim
  BDS 1738:2018 compliance or reproduce Codepotro's separate Regular and
  Traditional composition modes. Right Option / Shift + Right Option
  expose defined XKB levels 3/4. Three explicitly excluded entries are
  Right Option + J (unassigned U+09BB), Shift + Right Option + 6
  (unassigned U+09B3), and Right Option + 7 (Devanagari U+0902).
- **Probhat (XKB)**: symbols/bd 'probhat' delegates to
  symbols/in 'ben_probhat', the Ankur-inspired layout. Our Rust table
  preserves the explicit extended levels, e.g. nukta on Right Option + Period
  and ₹ on Right Option + R. Older XKB builds with ₹ on Right Option + 4
  had a different extended layer; this version assigns ৷ to that key.
  This is specifically positional XKB Probhat, not Codepotro's variant
  with additional traditional ordering or vowel/reph shortcuts.

Both maps use the 47 printable physical ANSI keys identified by their
unshifted US-ANSI key names. Explicit punctuation, digits, dependent/independent
vowels, virama, and join-control keys retain the original Unicode outputs.
No pre-base vowel conversion, auto-reph, or inferred conjuncts are applied;
enter characters in Unicode logical order (e.g. consonant, virama, consonant).
Host controls (including Space, Tab, Backspace and Return), physical ISO/JIS
extra keys, and undefined alternate levels are intentionally not overridden.
Where XKB internally falls back to the base level when an alternate is not
defined, Borno returns no override and leaves that gesture to macOS.

## Exact reference bytes

Each file below is from
https://sources.debian.org/data/main/x/xkeyboard-config/2.48-2/ :

| Path | SHA-256 |
| --- | --- |
| symbols/bd | fc21d55bac4ef2fdb96f92f52aa9f3633653ebcadf907f785d0ab3c6d49a7b12 |
| symbols/in | 821d6d6253c5255eb317e31f9f8dbbc6a47db67a07e963f0da695956a5b19b48 |
| COPYING | fc03f6535d16b3fe9beece45b84214a37e6ca4b6550c03cadaed7e1b951fb294 |
