//! Which characters belong to which script.

use super::Script::{self, *};

/// Neighbouring characters of the same script: the first one, the last one (inclusive) and the script.
pub(crate) type ScriptRange = (char, char, Script);

/// These two are in a Latin range of `RANGES`, but they are Cyrillic letters as well.
pub(crate) const LATIN_AND_CYRILLIC: [char; 2] = ['\u{1D2B}', '\u{1D78}'];

/// Characters of all scripts, sorted. What is not here (e.g. punctuation), does not belong to any script.
///
/// Based on:
/// * Arabic: <https://en.wikipedia.org/wiki/Arabic_script_in_Unicode>
/// * Armenian: <https://en.wikipedia.org/wiki/Armenian_alphabet>,
///   <https://www.unicode.org/charts/PDF/U0530.pdf>, <https://www.unicode.org/charts/PDF/UFB00.pdf>
/// * Devanagari: <https://en.wikipedia.org/wiki/Devanagari#Unicode>
/// * Ethiopic: <https://www.key-shortcut.com/en/writing-systems/ethiopian-script/>
/// * Greek: <https://en.wikipedia.org/wiki/Greek_and_Coptic>
/// * Gujarati: <https://en.wikipedia.org/wiki/Gujarati_(Unicode_block)>
/// * Gurmukhi (the script of the Punjabi language): <https://en.wikipedia.org/wiki/Gurmukhi_(Unicode_block)>
/// * Hangul (the Korean alphabet): <https://en.wikipedia.org/wiki/Hangul>
/// * Hebrew: <https://en.wikipedia.org/wiki/Hebrew_(Unicode_block)>
/// * Kannada: <https://en.wikipedia.org/wiki/Kannada_(Unicode_block)>
/// * Khmer: <https://en.wikipedia.org/wiki/Khmer_alphabet>
/// * Latin: <https://en.wikipedia.org/wiki/Latin_script_in_Unicode>
/// * Malayalam: <https://en.wikipedia.org/wiki/Malayalam_(Unicode_block)>
/// * Myanmar: <https://en.wikipedia.org/wiki/Myanmar_(Unicode_block)>
/// * Oriya: <https://en.wikipedia.org/wiki/Oriya_(Unicode_block)>
/// * Sinhala: <https://en.wikipedia.org/wiki/Sinhala_(Unicode_block)>
/// * Tamil: <https://en.wikipedia.org/wiki/Tamil_(Unicode_block)>
/// * Thai: <https://en.wikipedia.org/wiki/Thai_(Unicode_block)>
static RANGES: [ScriptRange; 64] = [
    ('A', 'Z', Latin),
    ('a', 'z', Latin),
    ('\u{0080}', '\u{02AF}', Latin),
    ('\u{0370}', '\u{03FF}', Greek),
    ('\u{0400}', '\u{0484}', Cyrillic),
    ('\u{0487}', '\u{052F}', Cyrillic),
    ('\u{0530}', '\u{058F}', Armenian),
    ('\u{0590}', '\u{05FF}', Hebrew),
    ('\u{0600}', '\u{06FF}', Arabic),
    ('\u{0750}', '\u{07FF}', Arabic),
    ('\u{08A0}', '\u{08FF}', Arabic),
    ('\u{0900}', '\u{097F}', Devanagari),
    ('\u{0980}', '\u{09FF}', Bengali),
    ('\u{0A00}', '\u{0A7F}', Gurmukhi),
    ('\u{0A80}', '\u{0AFF}', Gujarati),
    ('\u{0B00}', '\u{0B7F}', Oriya),
    ('\u{0B80}', '\u{0BFF}', Tamil),
    ('\u{0C00}', '\u{0C7F}', Telugu),
    ('\u{0C80}', '\u{0CFF}', Kannada),
    ('\u{0D00}', '\u{0D7F}', Malayalam),
    ('\u{0D80}', '\u{0DFF}', Sinhala),
    ('\u{0E00}', '\u{0E7F}', Thai),
    ('\u{1000}', '\u{109F}', Myanmar),
    ('\u{10A0}', '\u{10FF}', Georgian),
    ('\u{1100}', '\u{11FF}', Hangul),
    ('\u{1200}', '\u{139F}', Ethiopic),
    ('\u{1780}', '\u{17FF}', Khmer),
    ('\u{19E0}', '\u{19FF}', Khmer),
    ('\u{1CD0}', '\u{1CFF}', Devanagari),
    ('\u{1D00}', '\u{1DBF}', Latin),
    ('\u{1E00}', '\u{1EFF}', Latin),
    ('\u{2100}', '\u{214F}', Latin),
    ('\u{2C60}', '\u{2C7F}', Latin),
    ('\u{2D80}', '\u{2DDF}', Ethiopic),
    ('\u{2DE0}', '\u{2DFF}', Cyrillic),
    ('\u{2E80}', '\u{2E99}', Mandarin),
    ('\u{2E9B}', '\u{2EF3}', Mandarin),
    ('\u{2F00}', '\u{2FD5}', Mandarin),
    ('\u{3005}', '\u{3005}', Mandarin),
    ('\u{3007}', '\u{3007}', Mandarin),
    ('\u{3021}', '\u{3029}', Mandarin),
    ('\u{3038}', '\u{303B}', Mandarin),
    ('\u{3040}', '\u{309F}', Hiragana),
    ('\u{30A0}', '\u{30FF}', Katakana),
    ('\u{3130}', '\u{318F}', Hangul),
    ('\u{3200}', '\u{32FF}', Hangul),
    ('\u{3400}', '\u{4DB5}', Mandarin),
    ('\u{4E00}', '\u{9FCC}', Mandarin),
    ('\u{A640}', '\u{A69D}', Cyrillic),
    ('\u{A69F}', '\u{A69F}', Cyrillic),
    ('\u{A720}', '\u{A7FF}', Latin),
    ('\u{A8E0}', '\u{A8FF}', Devanagari),
    ('\u{A960}', '\u{A97F}', Hangul),
    ('\u{AB00}', '\u{AB2F}', Ethiopic),
    ('\u{AB30}', '\u{AB6F}', Latin),
    ('\u{AC00}', '\u{D7FF}', Hangul),
    ('\u{F900}', '\u{FA6D}', Mandarin),
    ('\u{FA70}', '\u{FAD9}', Mandarin),
    ('\u{FB13}', '\u{FB17}', Armenian),
    ('\u{FB50}', '\u{FDFF}', Arabic),
    ('\u{FE70}', '\u{FEFF}', Arabic),
    ('\u{FF00}', '\u{FFEF}', Hangul),
    ('\u{10E60}', '\u{10E7F}', Arabic),
    ('\u{1EE00}', '\u{1EEFF}', Arabic),
];

const BLOCK_SIZE: usize = 64;

const BLOCKS_COUNT: usize = RANGES[RANGES.len() - 1].1 as usize / BLOCK_SIZE + 1;

/// Tells where to start the search in `RANGES`: for every block of 64 characters, the first range that ends
/// in this block or after it.
static SEARCH_STARTS: [u8; BLOCKS_COUNT] = {
    let mut starts = [0; BLOCKS_COUNT];
    let mut i = 0;
    let mut block = 0;
    while block < BLOCKS_COUNT {
        while (RANGES[i].1 as usize) < block * BLOCK_SIZE {
            assert!(RANGES[i].1 < RANGES[i + 1].0, "RANGES must be sorted");
            i += 1;
        }
        starts[block] = i as u8;
        block += 1;
    }
    starts
};

/// Returns the range that contains the character. `None` means that it does not belong to any script.
#[inline]
pub(crate) fn find_range(ch: char) -> Option<&'static ScriptRange> {
    let start = *SEARCH_STARTS.get(ch as usize / BLOCK_SIZE)?;
    RANGES[start as usize..]
        .iter()
        .find(|&&(_, last, _)| ch <= last)
        .filter(|&&(first, _, _)| first <= ch)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn script_of(ch: char) -> Option<Script> {
        find_range(ch).map(|&(_, _, script)| script)
    }

    #[test]
    fn test_ranges_are_sorted_and_do_not_overlap() {
        for range in &RANGES {
            assert!(range.0 <= range.1, "{range:?} ends before it starts");
        }
        for pair in RANGES.windows(2) {
            let (range, next) = (pair[0], pair[1]);
            assert!(range.1 < next.0, "{range:?} must end before {next:?}");
        }
    }

    #[test]
    fn test_find_range() {
        for (script, chars) in [
            (Latin, "zAčšĴ"),
            (Cyrillic, "аЯҐїꙕ"),
            (Ethiopic, "ፚᎀ"),
            (Georgian, "რ"),
            (Bengali, "ই"),
            (Katakana, "カ"),
            (Hiragana, "ひ"),
            (Hangul, "ᄁ한"),
            (Greek, "φ"),
            (Kannada, "ಡ"),
            (Tamil, "ஐ"),
            (Thai, "ก๛"),
            (Gujarati, "ઁ૱"),
            (Gurmukhi, "ਁੴ"),
            (Telugu, "ఁ౿"),
            (Oriya, "ଐ୷"),
            (Armenian, "աԱՓև"),
            (Mandarin, "県々龻\u{9FCC}"),
            (Arabic, "ع\u{1EE00}"),
        ] {
            for ch in chars.chars() {
                assert_eq!(script_of(ch), Some(script), "{ch}");
            }
        }

        for ch in "\0 1-@[`{\u{7F}\u{9FCD}。\u{1F600}\u{10FFFF}".chars() {
            assert_eq!(script_of(ch), None, "{ch:?}");
        }
    }

    #[test]
    fn test_gaps_between_ranges_of_the_same_script() {
        for (last, next, script) in [
            ('\u{0484}', '\u{0487}', Cyrillic),
            ('\u{A69D}', '\u{A69F}', Cyrillic),
            ('\u{06FF}', '\u{0750}', Arabic),
            ('\u{2E99}', '\u{2E9B}', Mandarin),
            ('\u{2EF3}', '\u{2F00}', Mandarin),
            ('\u{3005}', '\u{3007}', Mandarin),
            ('\u{3029}', '\u{3038}', Mandarin),
            ('\u{4DB5}', '\u{4E00}', Mandarin),
            ('\u{FA6D}', '\u{FA70}', Mandarin),
        ] {
            assert_eq!(script_of(last), Some(script), "{last:?}");
            assert_eq!(script_of(next), Some(script), "{next:?}");
            for ch in (last..next).skip(1) {
                assert_eq!(script_of(ch), None, "{ch:?}");
            }
        }
    }

    #[test]
    fn test_find_range_is_the_same_as_search_from_the_beginning() {
        for ch in '\0'..='\u{20000}' {
            let expected = RANGES.iter().find(|r| r.0 <= ch && ch <= r.1);
            assert_eq!(find_range(ch), expected, "{ch:?}");
        }
    }
}
