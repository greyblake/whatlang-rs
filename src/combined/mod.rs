use crate::Lang;
use crate::alphabets;
use crate::core::{Info, InternalQuery, calculate_confidence};
use crate::trigrams;

#[derive(Debug)]
pub struct RawOutcome {
    pub scores: Vec<(Lang, f64)>,
    #[allow(dead_code)]
    pub alphabet_raw_outcome: alphabets::RawOutcome,
    #[allow(dead_code)]
    pub trigram_raw_outcome: trigrams::RawOutcome,
}

pub fn detect(iquery: &InternalQuery) -> Option<Info> {
    let alphabet_raw_outcome = alphabets::raw_detect_unsorted(iquery);
    let trigram_raw_outcome = trigrams::raw_detect_unsorted(iquery);
    let count = trigram_raw_outcome.trigrams_count;

    // Only the two best scores matter, so there is no need to sort the languages.
    let scores = calculate_scores(&alphabet_raw_outcome, &trigram_raw_outcome);
    let (mut lang1, score1, opt_score2) = find_two_best(&scores)?;

    // If several languages have the best score, the sorting decides which of them comes first.
    // This is rare, except for texts with only a few letters.
    if opt_score2 == Some(score1) {
        let raw_outcome = combine(alphabet_raw_outcome.sorted(), trigram_raw_outcome);
        lang1 = raw_outcome.scores[0].0;
    }

    // TODO: Logic is duplicated in alphabets and trigrams. Consider refactoring
    let script = iquery.multi_lang_script.to_script();
    let confidence = if let Some(score2) = opt_score2 {
        calculate_confidence(score1, score2, count)
    } else {
        1.0
    };
    Some(Info::new(script, lang1, confidence))
}

/// Returns the best language with its score, and the second best score.
/// Both scores can be equal, then the language is the first one of those that have it.
fn find_two_best(scores: &[(Lang, f64)]) -> Option<(Lang, f64, Option<f64>)> {
    let (&(mut best_lang, mut best), others) = scores.split_first()?;
    let mut second = None;
    for &(lang, score) in others {
        if score > best {
            second = Some(best);
            (best_lang, best) = (lang, score);
        } else if second.is_none_or(|second| score > second) {
            second = Some(score);
        }
    }
    Some((best_lang, best, second))
}

/// The same scores as in `detect`, but for all languages, the best one comes first. Used only by the `dev` feature.
#[allow(dead_code)]
pub fn raw_detect(iquery: &InternalQuery) -> RawOutcome {
    combine(alphabets::raw_detect(iquery), trigrams::raw_detect(iquery))
}

// The order of the alphabet scores matters if several languages have the same combined score.
// The order of the trigram scores does not matter.
fn combine(
    alphabet_raw_outcome: alphabets::RawOutcome,
    trigram_raw_outcome: trigrams::RawOutcome,
) -> RawOutcome {
    let mut scores = calculate_scores(&alphabet_raw_outcome, &trigram_raw_outcome);
    scores.sort_unstable_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Less));

    RawOutcome {
        scores,
        alphabet_raw_outcome,
        trigram_raw_outcome,
    }
}

/// Returns the combined scores in the order of the alphabet scores.
/// Both outcomes have the same languages, this is checked by a test.
fn calculate_scores(
    alphabet_raw_outcome: &alphabets::RawOutcome,
    trigram_raw_outcome: &trigrams::RawOutcome,
) -> Vec<(Lang, f64)> {
    // Indexed by `lang as usize`.
    let mut trigram_scores = [0.0; Lang::all().len()];
    for &(lang, score) in &trigram_raw_outcome.scores {
        trigram_scores[lang as usize] = score;
    }

    let alphabet_weight = calc_alphabet_weight(alphabet_raw_outcome.count);
    let trigram_weight = 1.0 - alphabet_weight;

    let combine_scores = |&(lang, a): &(Lang, f64)| {
        let t = trigram_scores[lang as usize];

        debug_assert!(a >= 0.0);
        debug_assert!(a <= 1.0);
        debug_assert!(t >= 0.0);
        debug_assert!(t <= 1.0);

        let score = a * alphabet_weight + t * trigram_weight;

        debug_assert!(score >= 0.0);
        debug_assert!(score <= 1.0);

        (lang, score)
    };
    alphabet_raw_outcome
        .scores
        .iter()
        .map(combine_scores)
        .collect()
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
    use crate::Script;
    use crate::core::{FilterList, Text};
    use crate::scripts::grouping::MultiLangScript as MLS;
    use std::collections::HashSet;

    // `calculate_scores` relies on this, and that both outcomes have the same languages.
    #[test]
    fn test_order_of_trigram_scores_does_not_matter() {
        for (multi_lang_script, text) in [
            (MLS::Latin, "Die Ordnung"),
            (MLS::Latin, "q"),
            (MLS::Cyrillic, "Та нічого"),
            (MLS::Arabic, "اللغة"),
            (MLS::Devanagari, "भाषा"),
            (MLS::Hebrew, "האקדמיה"),
        ] {
            let iquery = InternalQuery {
                text: Text::new(text),
                filter_list: &FilterList::All,
                multi_lang_script,
            };
            let alphabet_scores = alphabets::raw_detect(&iquery).scores;
            let trigram_outcome = trigrams::raw_detect_unsorted(&iquery);
            let alphabet_langs: HashSet<Lang> = alphabet_scores.iter().map(|x| x.0).collect();
            let trigram_langs: HashSet<Lang> = trigram_outcome.scores.iter().map(|x| x.0).collect();
            assert_eq!(alphabet_langs, trigram_langs);

            let unsorted = combine(alphabets::raw_detect(&iquery), trigram_outcome);
            assert_eq!(raw_detect(&iquery).scores, unsorted.scores, "{text}");
        }
    }

    #[test]
    fn test_detect_is_the_same_as_raw_detect() {
        let langs = Script::Latin.langs();

        // Texts with only a few letters often have several best languages.
        arbtest::builder().max_size(100).run(|u| {
            let mut text = String::new();
            for _ in 0..u.int_in_range(1..=6)? {
                text.push(*u.choose(&['a', 'e', 'q', 'w', 'é', 'ö', 'ß', 'ł', 'я', ' '])?);
            }
            if text.trim().is_empty() {
                // `detect` is called only if the text has letters.
                return Ok(());
            }

            let mut filter_list = FilterList::All;
            if u.arbitrary()? {
                let mut allowed = vec![];
                for _ in 0..u.int_in_range(0..=5)? {
                    allowed.push(*u.choose(langs)?);
                }
                filter_list = FilterList::Allow(allowed);
            }
            let iquery = InternalQuery {
                text: Text::new(&text),
                filter_list: &filter_list,
                multi_lang_script: MLS::Latin,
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
