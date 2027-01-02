use crate::Lang;
use crate::alphabets;
use crate::core::{Info, InternalQuery, calculate_confidence};
use crate::trigrams;

/// Used only by the `dev` feature.
#[allow(dead_code)]
#[derive(Debug)]
pub struct RawOutcome {
    pub scores: Vec<(Lang, f64)>,
    pub alphabet_raw_outcome: alphabets::RawOutcome,
    pub trigram_raw_outcome: trigrams::RawOutcome,
}

pub fn detect(iquery: &InternalQuery) -> Option<Info> {
    let script = iquery.multi_lang_script.to_script();
    let langs = iquery.filter_list.filter(script.langs());
    match langs[..] {
        [] => return None,
        // There is nothing to compare.
        [lang] => return Some(Info::new(script, lang, 1.0)),
        _ => {}
    }

    // Only the two best scores matter, so there is no need to sort the languages.
    let scores = Scores::new(iquery);
    let mut lang_scores = [0.0; Lang::all().len()]; // in the order of `langs`
    let (mut best, mut second) = (0.0, 0.0);
    for (lang_score, &lang) in lang_scores.iter_mut().zip(langs.iter()) {
        let score = scores.get(lang);
        *lang_score = score;
        second = max(second, min(best, score));
        best = max(best, score);
    }

    let lang = if best == second {
        // Several languages have the best score. The sorting decides which of them comes first.
        // This is rare, except for texts with only a few letters.
        let alphabet_raw_outcome = alphabets::RawOutcome::new(&scores.alphabet, &langs);
        scores.sort_langs(&alphabet_raw_outcome)[0].0
    } else {
        langs[lang_scores.iter().position(|&score| score == best)?]
    };
    let confidence = calculate_confidence(best, second, scores.trigram.trigrams_count);
    Some(Info::new(script, lang, confidence))
}

/// Scores of all languages of the script, also of those that the filter list does not allow.
struct Scores {
    alphabet: alphabets::Scores,
    trigram: trigrams::Scores,
    alphabet_weight: f64,
}

impl Scores {
    fn new(iquery: &InternalQuery) -> Self {
        let alphabet = alphabets::calculate_scores(iquery);
        Self {
            alphabet_weight: calc_alphabet_weight(alphabet.count),
            alphabet,
            trigram: trigrams::calculate_scores(iquery),
        }
    }

    /// Returns a number from 0 to 1.
    #[inline]
    fn get(&self, lang: Lang) -> f64 {
        let a = self.alphabet.get(lang);
        let t = self.trigram.get(lang);

        debug_assert!(a >= 0.0);
        debug_assert!(a <= 1.0);
        debug_assert!(t >= 0.0);
        debug_assert!(t <= 1.0);

        let score = a * self.alphabet_weight + t * (1.0 - self.alphabet_weight);

        debug_assert!(score >= 0.0);
        debug_assert!(score <= 1.0);

        score
    }

    /// Returns the scores of all allowed languages, the best one comes first.
    ///
    /// If languages have the same score, their order depends on the order of the alphabet scores.
    fn sort_langs(&self, alphabet_raw_outcome: &alphabets::RawOutcome) -> Vec<(Lang, f64)> {
        let mut scores: Vec<(Lang, f64)> = alphabet_raw_outcome
            .scores
            .iter()
            .map(|&(lang, _)| (lang, self.get(lang)))
            .collect();
        scores.sort_unstable_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Less));
        scores
    }
}

// With `if score > best { ... }` in `detect`, the CPU would often guess wrong which way to go, and this is slow.
// On x86-64, `max` and `min` are single instructions without a jump. `f64::max` needs more of them, because it
// has to handle NaN. Here the scores are never NaN: `detect` is called only if the text has letters.
#[inline]
fn max(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}

#[inline]
fn min(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}

/// The same scores as in `detect`, but for all allowed languages, the best one comes first.
/// Used only by the `dev` feature.
#[allow(dead_code)]
pub fn raw_detect(iquery: &InternalQuery) -> RawOutcome {
    let scores = Scores::new(iquery);
    let alphabet_raw_outcome = alphabets::raw_detect(iquery);

    RawOutcome {
        scores: scores.sort_langs(&alphabet_raw_outcome),
        alphabet_raw_outcome,
        trigram_raw_outcome: trigrams::raw_detect(iquery),
    }
}

// Function that calculates weight of alphabet score depending on number of characters in the given
// text. The longer text the less significant alphabet weight is (and the more significant is
// trigram weight).
//
// y = -(x/300) + 2/3
// where:
//   x - number of characters
//   y = alphabet weight
//
//
//          alphabet weight
//          ^
//          |
//     2/3 -* (0; 2/3)
//          | \_
//          |   \_
//          |     \_
//          |       \_
//          |         \  (100; 1/3)
//     1/3 -|          *------------
//          |
//          +----------|------------> count
//         0          100
//
fn calc_alphabet_weight(count: usize) -> f64 {
    let weight = -(count as f64 / 300.0) + 2.0 / 3.0;
    weight.clamp(1.0 / 3.0, 2.0 / 3.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{FilterList, Text};
    use crate::scripts::grouping::MultiLangScript as MLS;

    #[test]
    fn test_detect_is_the_same_as_raw_detect() {
        // Texts with only a few letters often have several best languages.
        arbtest::builder().max_size(100).run(|u| {
            let multi_lang_script = *u.choose(&[MLS::Latin, MLS::Cyrillic, MLS::Hebrew])?;
            let script = multi_lang_script.to_script();

            let mut text = String::new();
            for _ in 0..u.int_in_range(1..=6)? {
                text.push(*u.choose(&[
                    'a', 'e', 'q', 'w', 'é', 'ö', 'ß', 'ł', 'я', 'ї', 'ж', 'ש', ' ',
                ])?);
            }
            if text.trim().is_empty() {
                // `detect` is called only if the text has letters.
                return Ok(());
            }

            let mut some_langs = vec![];
            for _ in 0..u.int_in_range(0..=5)? {
                some_langs.push(*u.choose(script.langs())?);
            }
            let filter_list = match u.int_in_range(0..=2)? {
                0 => FilterList::All,
                1 => FilterList::Allow(some_langs),
                _ => FilterList::Deny(some_langs),
            };
            let iquery = InternalQuery {
                text: Text::new(&text),
                filter_list: &filter_list,
                multi_lang_script,
            };

            let info = detect(&iquery).map(|info| (info.lang(), info.confidence()));
            let raw_outcome = raw_detect(&iquery);
            let count = raw_outcome.trigram_raw_outcome.trigrams_count;
            let expected = match raw_outcome.scores[..] {
                [] => None,
                [(lang, _)] => Some((lang, 1.0)),
                [(lang, score1), (_, score2), ..] => {
                    Some((lang, calculate_confidence(score1, score2, count)))
                }
            };
            assert_eq!(info, expected, "{text:?}, {filter_list:?}");
            Ok(())
        });
    }

    #[test]
    fn test_calc_alphabet_weight() {
        assert_eq!(calc_alphabet_weight(0), 2.0 / 3.0);
        assert_eq!(calc_alphabet_weight(50), 0.5);
        assert_eq!(calc_alphabet_weight(100), 1.0 / 3.0);
        assert_eq!(calc_alphabet_weight(200), 1.0 / 3.0);
    }
}
