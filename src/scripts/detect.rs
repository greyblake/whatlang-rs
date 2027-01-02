use std::cmp::Reverse;

use super::chars::{LATIN_AND_CYRILLIC, find_range};
use super::majority::{count_ascii_letters_and_non_ascii, find_majority_script};
use super::script::{Script, VALUES};
use crate::utils::is_stop_char;

const SCRIPTS_COUNT: usize = VALUES.len();

/// Detect only a script by a given text.
/// Works much faster than a complete detection with `detect`.
///
/// # Example
/// ```
/// use whatlang::{detect_script, Script};
/// let script = detect_script("Благодаря Эсперанто вы обрётете друзей по всему миру!").unwrap();
/// assert_eq!(script, Script::Cyrillic);
/// ```
pub fn detect_script(text: &str) -> Option<Script> {
    detect_main_script(text).map(|main| main.script)
}

/// The script with the most characters, and what we need to tell Chinese from Japanese.
#[derive(Debug)]
pub(crate) struct MainScript {
    pub(crate) script: Script,
    /// See `calculate_jpn_pct`. It makes sense only if the script is Mandarin.
    pub(crate) jpn_pct: f64,
}

/// Finds the same main script as `raw_detect_script`, but faster.
///
/// There are three ways, from the fastest to the slowest one. Most texts need only the first.
pub(crate) fn detect_main_script(text: &str) -> Option<MainScript> {
    let (ascii_letters, non_ascii) = count_ascii_letters_and_non_ascii(text);
    if ascii_letters + non_ascii == 0 {
        return None;
    }

    // 1. One script has more than half of all letters.
    if let Some(script) = find_majority_script(text, ascii_letters, non_ascii) {
        // If it is Mandarin, there is no Hiragana and no Katakana.
        let jpn_pct = 0.0;
        return Some(MainScript { script, jpn_pct });
    }

    // 2. One script has more characters than any other.
    let counts = count_scripts(text);
    if let Some(script) = counts.most_frequent() {
        let jpn_pct = calculate_jpn_pct(|script| counts.get(script));
        return Some(MainScript { script, jpn_pct });
    }

    // 3. There is no clear winner, so the order of the scripts in `raw_detect_script` decides.
    let info = raw_detect_script(text);
    let script = info.main_script()?;
    let jpn_pct = info.jpn_pct();
    Some(MainScript { script, jpn_pct })
}

/// Returns the share of Hiragana and Katakana among the Chinese and Japanese characters, from 0.0 to 1.0.
/// If there are no such characters, it is NaN.
fn calculate_jpn_pct(count: impl Fn(Script) -> usize) -> f64 {
    let japanese = count(Script::Hiragana) + count(Script::Katakana);
    let total = japanese + count(Script::Mandarin);
    japanese as f64 / total as f64
}

struct ScriptCounts {
    /// Indexed by `script as usize`.
    counts: [usize; SCRIPTS_COUNT],
    /// Is there any character that is both Latin and Cyrillic? It is counted as Latin.
    has_latin_and_cyrillic: bool,
}

impl ScriptCounts {
    fn get(&self, script: Script) -> usize {
        self.counts[script as usize]
    }

    /// Returns `None` if several scripts have the same count, or if it is not clear where to count a character.
    fn most_frequent(&self) -> Option<Script> {
        let max = *self.counts.iter().max()?;
        let mut scripts = Script::all().iter().filter(|&&s| self.get(s) == max);
        match (scripts.next(), scripts.next()) {
            (Some(&script), None) if !self.has_latin_and_cyrillic => Some(script),
            _ => None,
        }
    }
}

fn count_scripts(text: &str) -> ScriptCounts {
    let mut counts = [0; SCRIPTS_COUNT];
    let mut has_latin_and_cyrillic = false;
    for ch in text.chars() {
        if let Some(&(_, _, script)) = find_range(ch) {
            counts[script as usize] += 1;
            has_latin_and_cyrillic |= script == Script::Latin && LATIN_AND_CYRILLIC.contains(&ch);
        }
    }
    ScriptCounts {
        counts,
        has_latin_and_cyrillic,
    }
}

#[derive(Debug)]
pub struct RawScriptInfo {
    pub counters: Vec<(Script, usize)>,
}

impl RawScriptInfo {
    fn new(mut counters: Vec<(Script, usize)>) -> Self {
        counters.sort_unstable_by_key(|(_, score)| Reverse(*score));
        Self { counters }
    }

    pub(crate) fn main_script(&self) -> Option<Script> {
        // expect - is safe because self.counters is never expected to be empty
        // See raw_detect_script().
        let pair = self.counters.first().expect("counters must not be empty");
        if pair.1 > 0 { Some(pair.0) } else { None }
    }

    pub(crate) fn jpn_pct(&self) -> f64 {
        calculate_jpn_pct(|script| self.count(script))
    }

    fn count(&self, script: Script) -> usize {
        // expect - is safe because self.counters always have all scripts
        // See raw_detect_script().
        self.counters
            .iter()
            .find(|(s, _count)| *s == script)
            .expect("count() failed because script is not found")
            .1
    }
}

/// Counts the characters of every script.
///
/// Every time a script is found, it moves one place closer to the front. This order decides which script wins
/// if several have the same count, and where a character is counted if it is both Latin and Cyrillic.
pub fn raw_detect_script(text: &str) -> RawScriptInfo {
    let mut counters: [(Script, usize); SCRIPTS_COUNT] = [
        (Script::Latin, 0),
        (Script::Cyrillic, 0),
        (Script::Arabic, 0),
        (Script::Mandarin, 0),
        (Script::Devanagari, 0),
        (Script::Hebrew, 0),
        (Script::Ethiopic, 0),
        (Script::Georgian, 0),
        (Script::Bengali, 0),
        (Script::Hangul, 0),
        (Script::Hiragana, 0),
        (Script::Katakana, 0),
        (Script::Greek, 0),
        (Script::Kannada, 0),
        (Script::Tamil, 0),
        (Script::Thai, 0),
        (Script::Gujarati, 0),
        (Script::Gurmukhi, 0),
        (Script::Telugu, 0),
        (Script::Malayalam, 0),
        (Script::Oriya, 0),
        (Script::Myanmar, 0),
        (Script::Sinhala, 0),
        (Script::Khmer, 0),
        (Script::Armenian, 0),
    ];

    for ch in text.chars() {
        if is_stop_char(ch) {
            continue;
        }
        let Some(&(_, _, script)) = find_range(ch) else {
            continue;
        };
        let is_cyrillic_too = LATIN_AND_CYRILLIC.contains(&ch);
        let position = counters
            .iter()
            .position(|&(s, _)| s == script || (is_cyrillic_too && s == Script::Cyrillic))
            // expect - is safe because counters always have all scripts
            .expect("script is not found in counters");
        counters[position].1 += 1;
        if position > 0 {
            counters.swap(position - 1, position);
        }
    }

    RawScriptInfo::new(counters.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_script_name() {
        assert_eq!(Script::Cyrillic.name(), "Cyrillic");
        assert_eq!(Script::Katakana.name(), "Katakana");
    }

    #[test]
    fn test_detect_script() {
        assert_eq!(detect_script("1234567890-,;!"), None);

        // One script
        assert_eq!(detect_script("Hello!"), Some(Script::Latin));
        assert_eq!(detect_script("Привет всем!"), Some(Script::Cyrillic));
        assert_eq!(
            detect_script("ქართული ენა მსოფლიო "),
            Some(Script::Georgian)
        );
        assert_eq!(
            detect_script("県見夜上温国阪題富販"),
            Some(Script::Mandarin)
        );
        assert_eq!(
            detect_script(" ككل حوالي 1.6، ومعظم الناس "),
            Some(Script::Arabic)
        );
        assert_eq!(
            detect_script("हिमालयी वन चिड़िया (जूथेरा सालिमअली) चिड़िया की एक प्रजाति है"),
            Some(Script::Devanagari)
        );
        assert_eq!(
            detect_script("היסטוריה והתפתחות של האלפבית העברי"),
            Some(Script::Hebrew)
        );
        assert_eq!(
            detect_script("የኢትዮጵያ ፌዴራላዊ ዴሞክራሲያዊሪፐብሊክ"),
            Some(Script::Ethiopic)
        );

        // Mixed scripts
        assert_eq!(
            detect_script("Привет! Текст на русском with some English."),
            Some(Script::Cyrillic)
        );
        assert_eq!(
            detect_script("Russian word любовь means love."),
            Some(Script::Latin)
        );
    }
    #[test]
    fn test_order_of_raw_counters() {
        use Script::*;
        let others = [
            Devanagari, Hebrew, Ethiopic, Georgian, Bengali, Hangul, Hiragana, Katakana, Greek,
            Kannada, Tamil, Thai, Gujarati, Gurmukhi, Telugu, Malayalam, Oriya, Myanmar, Sinhala,
            Khmer, Armenian,
        ];
        for (text, first_counters) in [
            ("", [(Latin, 0), (Cyrillic, 0), (Arabic, 0), (Mandarin, 0)]),
            ("я", [(Cyrillic, 1), (Latin, 0), (Arabic, 0), (Mandarin, 0)]),
            (
                "яa",
                [(Latin, 1), (Cyrillic, 1), (Arabic, 0), (Mandarin, 0)],
            ),
            (
                "日",
                [(Latin, 0), (Cyrillic, 0), (Mandarin, 1), (Arabic, 0)],
            ),
            (
                "日 日, 日",
                [(Mandarin, 3), (Latin, 0), (Cyrillic, 0), (Arabic, 0)],
            ),
            (
                "عя日",
                [(Latin, 0), (Cyrillic, 1), (Mandarin, 1), (Arabic, 1)],
            ),
            // Latin and Cyrillic at the same time
            (
                "\u{1D2B}",
                [(Latin, 1), (Cyrillic, 0), (Arabic, 0), (Mandarin, 0)],
            ),
            (
                "я\u{1D2B}",
                [(Cyrillic, 2), (Latin, 0), (Arabic, 0), (Mandarin, 0)],
            ),
            (
                "яa\u{1D78}",
                [(Latin, 2), (Cyrillic, 1), (Arabic, 0), (Mandarin, 0)],
            ),
        ] {
            let mut expected = first_counters.to_vec();
            expected.extend(others.map(|script| (script, 0)));
            // The counters are in this order before they are sorted by count.
            let expected = RawScriptInfo::new(expected);
            assert_eq!(
                raw_detect_script(text).counters,
                expected.counters,
                "{text:?}"
            );
        }
    }

    #[test]
    fn test_jpn_pct() {
        let jpn_pct = |text| detect_main_script(text).unwrap().jpn_pct;
        assert_eq!(jpn_pct("日本中国"), 0.0);
        assert_eq!(jpn_pct("日本中国の"), 0.2);
        // Hangul and Latin do not count
        assert_eq!(jpn_pct("日本中国日本のカ 한국 ab"), 0.25);
    }

    // `raw_detect_script` always counts everything, so it knows the right answer.
    fn assert_same_as_raw(text: &str) {
        let info = raw_detect_script(text);
        let main = detect_main_script(text);
        assert_eq!(
            main.as_ref().map(|m| m.script),
            info.main_script(),
            "{text:?}"
        );
        if info.main_script() == Some(Script::Mandarin) {
            assert_eq!(main.unwrap().jpn_pct, info.jpn_pct(), "{text:?}");
        }
    }

    #[test]
    fn test_detect_main_script_is_the_same_as_raw() {
        for text in [
            "",
            "\u{7F}",
            "。。。",
            // Chinese and Japanese
            "日本",
            "（日本）",
            "日本のカナ",
            "日本日本日本日本の",
            "日本ひら",
            // Latin wins, but only together with the letters that are not ASCII
            "日日日aaéé",
            "ひひひaaéé",
            // Only a part of the block of 64 characters is Mandarin
            "\u{9FCC}\u{9FCD}\u{9FCE}",
            "々〇日",
            // Latin and Cyrillic at the same time
            "\u{1D2B}",
            "я\u{1D2B}\u{1D78}a",
            "a\u{1D2B}\u{1D78}я",
            "ααα\u{1D2B}\u{1D78}я",
            // The only letters that are not Latin come late
            "éééééééééééééяяя",
            "ééяяяяяяяяяяяя",
            // Four bytes
            "\u{1EE00}\u{1EE01}",
            "😀😀я",
        ] {
            assert_same_as_raw(text);
            // Longer than one chunk of the fast loops
            assert_same_as_raw(&text.repeat(300));
        }
    }

    #[test]
    fn test_detect_main_script_is_the_same_as_raw_for_two_scripts() {
        let letters = [
            'a', 'é', 'я', 'ع', '日', 'अ', 'א', 'ሀ', 'ა', 'অ', '한', 'ひ', 'カ', 'α', 'ಕ', 'அ',
            'ก', 'અ', 'ਅ', 'అ', 'അ', 'ଅ', 'က', 'අ', 'ក', 'ա', '。',
        ];
        for a in letters {
            for b in letters {
                for (a_count, b_count) in [(1, 1), (1, 2), (2, 1), (20, 1), (20, 2), (20, 6)] {
                    let (a, b) = (a.to_string(), b.to_string());
                    assert_same_as_raw(&(a.repeat(a_count) + &b.repeat(b_count)));
                    assert_same_as_raw(&(a + &b).repeat(a_count));
                }
            }
        }
    }
}
