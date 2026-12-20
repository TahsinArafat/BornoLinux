//! Fixed-position ANSI layers. See data/fixed/PROVENANCE.md and XKB-COPYING.txt.
//! National is the XKB Jatiya variant, not a BDS 1738:2018 compliance claim.

type Layers = [&'static str; 4];
const NONE: Layers = [""; 4];

/// Look up the unshifted ASCII identity of a physical US-ANSI key. Layer order
/// is base, Shift, Right Option, Shift + Right Option. Unsupported levels and
/// nonprintable/control keys return None for the caller's native pass-through.
pub(crate) fn map(key: u8, shifted: bool, alt: bool, probhat: bool) -> Option<&'static str> {
    let layers = if probhat {
        probhat_layers(key)
    } else {
        national_layers(key)
    };
    let value = layers[usize::from(shifted) | (usize::from(alt) << 1)];
    (!value.is_empty()).then_some(value)
}

fn national_layers(key: u8) -> Layers {
    match key {
        b'\'' => ["'", "\"", "", ""],
        b',' => [",", "<", "", ""],
        b'-' => ["-", "_", "\u{200c}", ""],
        b'.' => [".", ">", "়", ""],
        b'/' => ["/", "?", "", ""],
        b'0' => ["০", ")", "৹", ""],
        b'1' => ["১", "!", "৴", ""],
        b'2' => ["২", "@", "৵", ""],
        b'3' => ["৩", "#", "৶", ""],
        b'4' => ["৪", "$", "৳", "৲"],
        b'5' => ["৫", "%", "৷", ""],
        b'6' => ["৬", "^", "৸", ""],
        b'7' => ["৭", "&", "", ""],
        b'8' => ["৮", "*", "", ""],
        b'9' => ["৯", "(", "", ""],
        b';' => [";", ":", "", ""],
        b'=' => ["=", "+", "\u{200d}", ""],
        b'[' => ["[", "{", "", ""],
        b'\\' => ["\\", "|", "", ""],
        b']' => ["]", "}", "", ""],
        b'`' => ["`", "~", "", ""],
        b'a' => ["ৃ", "ৗ", "ঋ", "ৠ"],
        b'b' => ["ন", "ণ", "", ""],
        b'c' => ["ে", "ৈ", "এ", "ঐ"],
        b'd' => ["ি", "ী", "ই", "ঈ"],
        b'e' => ["ড", "ঢ", "ৄ", ""],
        b'f' => ["ব", "ভ", "ৰ", "ৱ"],
        b'g' => ["্", "।", "॥", ""],
        b'h' => ["া", "অ", "আ", ""],
        b'i' => ["হ", "ঞ", "ঽ", ""],
        b'j' => ["ক", "খ", "", ""],
        b'k' => ["ত", "থ", "ৎ", ""],
        b'l' => ["দ", "ধ", "ঌ", "ৡ"],
        b'm' => ["ম", "শ", "", ""],
        b'n' => ["স", "ষ", "", ""],
        b'o' => ["গ", "ঘ", "", ""],
        b'p' => ["ড়", "ঢ়", "", ""],
        b'q' => ["ঙ", "ং", "ৢ", "ৣ"],
        b'r' => ["প", "ফ", "", ""],
        b's' => ["ু", "ূ", "উ", "ঊ"],
        b't' => ["ট", "ঠ", "", ""],
        b'u' => ["জ", "ঝ", "", ""],
        b'v' => ["র", "ল", "", ""],
        b'w' => ["য", "য়", "", ""],
        b'x' => ["ো", "ৌ", "ও", "ঔ"],
        b'y' => ["চ", "ছ", "", ""],
        b'z' => ["ঁ", "ঃ", "৺", ""],
        _ => NONE,
    }
}

fn probhat_layers(key: u8) -> Layers {
    match key {
        b'\'' => ["'", "\"", "", ""],
        b',' => [",", "ৃ", "", ""],
        b'-' => ["-", "_", "", ""],
        b'.' => ["।", "ঁ", "়", ""],
        b'/' => ["্", "?", "", ""],
        b'0' => ["০", ")", "৸", "৹"],
        b'1' => ["১", "!", "৴", ""],
        b'2' => ["২", "@", "৵", ""],
        b'3' => ["৩", "#", "৶", ""],
        b'4' => ["৪", "৳", "৷", "৲"],
        b'5' => ["৫", "%", "", ""],
        b'6' => ["৬", "^", "", ""],
        b'7' => ["৭", "ঞ", "৺", ""],
        b'8' => ["৮", "ৎ", "", ""],
        b'9' => ["৯", "(", "", ""],
        b';' => [";", ":", "", ""],
        b'=' => ["=", "+", "", ""],
        b'[' => ["ে", "ৈ", "", ""],
        b'\\' => ["\u{200c}", "॥", "", ""],
        b']' => ["ো", "ৌ", "ৗ", ""],
        b'`' => ["\u{200d}", "~", "", ""],
        b'a' => ["া", "অ", "ঌ", "ৠ"],
        b'b' => ["ব", "ভ", "", ""],
        b'c' => ["চ", "ছ", "", ""],
        b'd' => ["ড", "ঢ", "ৄ", "ৢ"],
        b'e' => ["ী", "ঈ", "", ""],
        b'f' => ["ত", "থ", "", ""],
        b'g' => ["গ", "ঘ", "", ""],
        b'h' => ["হ", "ঃ", "ঽ", ""],
        b'i' => ["ি", "ই", "", ""],
        b'j' => ["জ", "ঝ", "", ""],
        b'k' => ["ক", "খ", "", ""],
        b'l' => ["ল", "ং", "", ""],
        b'm' => ["ম", "ঙ", "", ""],
        b'n' => ["ন", "ণ", "", ""],
        b'o' => ["ও", "ঔ", "", ""],
        b'p' => ["প", "ফ", "", ""],
        b'q' => ["দ", "ধ", "", ""],
        b'r' => ["র", "ড়", "₹", ""],
        b's' => ["স", "ষ", "ৡ", "ৣ"],
        b't' => ["ট", "ঠ", "", ""],
        b'u' => ["ু", "উ", "", ""],
        b'v' => ["আ", "ঋ", "", ""],
        b'w' => ["ূ", "ঊ", "", ""],
        b'x' => ["শ", "ঢ়", "", ""],
        b'y' => ["এ", "ঐ", "", ""],
        b'z' => ["য়", "য", "", ""],
        _ => NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::map;

    fn compose(keys: &[(u8, bool, bool)], probhat: bool) -> String {
        keys.iter()
            .map(|&(key, shift, alt)| map(key, shift, alt, probhat).unwrap())
            .collect()
    }

    #[test]
    fn national_bangla_and_a_conjunct_are_positional() {
        let bangla = [
            (b'f', false, false),
            (b'h', false, false),
            (b'q', true, false),
            (b'v', true, false),
            (b'h', false, false),
        ];
        let conjunct = [
            (b'j', false, false),
            (b'g', false, false),
            (b'k', false, false),
        ];
        assert_eq!(compose(&bangla, false), "বাংলা");
        assert_eq!(compose(&conjunct, false), "ক্ত");
    }

    #[test]
    fn probhat_bangla_and_a_conjunct_are_positional() {
        let bangla = [
            (b'b', false, false),
            (b'a', false, false),
            (b'l', true, false),
            (b'l', false, false),
            (b'a', false, false),
        ];
        let conjunct = [
            (b'k', false, false),
            (b'/', false, false),
            (b'f', false, false),
        ];
        assert_eq!(compose(&bangla, true), "বাংলা");
        assert_eq!(compose(&conjunct, true), "ক্ত");
    }

    #[test]
    fn option_levels_and_join_controls_follow_the_chosen_variant() {
        assert_eq!(map(b'4', false, true, false), Some("৳"));
        assert_eq!(map(b'4', true, true, false), Some("৲"));
        assert_eq!(map(b'4', false, true, true), Some("৷"));
        assert_eq!(map(b'r', false, true, true), Some("₹"));
        assert_eq!(map(b'.', false, true, true), Some("়"));
        assert_eq!(map(b'4', true, false, true), Some("৳"));
        assert_eq!(map(b'A', false, false, true), None);
        assert_eq!(map(b'-', false, true, false), Some("\u{200c}"));
        assert_eq!(map(b'=', false, true, false), Some("\u{200d}"));
        assert_eq!(map(b'\\', false, false, true), Some("\u{200c}"));
        assert_eq!(map(0x60, false, false, true), Some("\u{200d}"));
        assert_eq!(map(b'7', false, true, false), None);
        assert_eq!(map(b'j', false, true, false), None);
        assert_eq!(map(b'6', true, true, false), None);
        assert_eq!(map(b'a', false, true, true), Some("ঌ"));
        assert_eq!(map(b'a', true, true, true), Some("ৠ"));
        assert_eq!(map(b'q', false, true, true), None);
        assert_eq!(map(b' ', false, false, false), None);
        assert_eq!(map(0x1b, false, false, true), None);
    }

    #[test]
    fn both_number_rows_cover_zero_through_nine() {
        for probhat in [false, true] {
            let digits: String = (b'0'..=b'9')
                .map(|key| map(key, false, false, probhat).unwrap())
                .collect();
            assert_eq!(digits, "০১২৩৪৫৬৭৮৯");
        }
    }
}
