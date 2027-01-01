use crate::Lang;
use crate::alphabets;
use crate::core::{Info, InternalQuery, calculate_confidence};
use crate::trigrams;

#[derive(Debug)]
pub struct RawOutcome {
    pub scores: Vec<(Lang, f64)>,
    #[allow(dead_code)]
    pub alphabet_raw_outcome: alphabets::RawOutcome,
    pub trigram_raw_outcome: trigrams::RawOutcome,
}

pub fn detect(iquery: &InternalQuery) -> Option<Info> {
    let raw_outcome = combine(
        alphabets::raw_detect(iquery),
        trigrams::raw_detect_unsorted(iquery),
    );

    let count = raw_outcome.trigram_raw_outcome.trigrams_count;
    let mut normalized_scores_iter = raw_outcome.scores.into_iter();

    let opt_lang_score1 = normalized_scores_iter.next();
    let opt_lang_score2 = normalized_scores_iter.next();

    // TODO: Logic is duplicated in alphabets and trigrams. Consider refactoring
    opt_lang_score1.map(|(lang1, score1)| {
        let script = iquery.multi_lang_script.to_script();
        let confidence = if let Some((_, score2)) = opt_lang_score2 {
            calculate_confidence(score1, score2, count)
        } else {
            1.0
        };
        Info::new(script, lang1, confidence)
    })
}

/// The same as in `detect`, but the trigram scores are sorted too. Used only by the `dev` feature.
#[allow(dead_code)]
pub fn raw_detect(iquery: &InternalQuery) -> RawOutcome {
    combine(alphabets::raw_detect(iquery), trigrams::raw_detect(iquery))
}

// TODO: optimize!
//
// The order of the trigram scores does not matter here, because the languages are taken from the alphabet scores.
fn combine(
    alphabet_raw_outcome: alphabets::RawOutcome,
    trigram_raw_outcome: trigrams::RawOutcome,
) -> RawOutcome {
    let alphabet_scores: &Vec<(Lang, f64)> = &alphabet_raw_outcome.scores;
    let trigram_scores: &Vec<(Lang, f64)> = &trigram_raw_outcome.scores;

    let mut all_langs: Vec<Lang> = alphabet_scores.iter().map(|x| x.0).collect();
    for (lang, _) in trigram_scores.iter() {
        if !all_langs.contains(lang) {
            all_langs.push(*lang);
        }
    }

    let count = alphabet_raw_outcome.count;

    let alphabet_weight = calc_alphabet_weight(count);
    let trigram_weight = 1.0 - alphabet_weight;

    let mut scores = Vec::with_capacity(all_langs.len());

    for lang in all_langs {
        let a: f64 = alphabet_scores
            .iter()
            .find(|(l, _)| l == &lang)
            .map(|x| x.1)
            .unwrap_or(0.0);
        let t: f64 = trigram_scores
            .iter()
            .find(|(l, _)| l == &lang)
            .map(|x| x.1)
            .unwrap_or(0.0);

        debug_assert!(a >= 0.0);
        debug_assert!(a <= 1.0);
        debug_assert!(t >= 0.0);
        debug_assert!(t <= 1.0);

        let score = a * alphabet_weight + t * trigram_weight;

        debug_assert!(score >= 0.0);
        debug_assert!(score <= 1.0);

        scores.push((lang, score));
    }

    scores.sort_unstable_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Less));

    RawOutcome {
        scores,
        alphabet_raw_outcome,
        trigram_raw_outcome,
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
    use std::collections::HashSet;

    // `detect` relies on this. It would not be so, if the alphabets and the trigram profiles had different languages.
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
    fn test_calc_alphabet_weight() {
        assert_eq!(calc_alphabet_weight(0), 2.0 / 3.0);
        assert_eq!(calc_alphabet_weight(50), 0.5);
        assert_eq!(calc_alphabet_weight(100), 1.0 / 3.0);
        assert_eq!(calc_alphabet_weight(200), 1.0 / 3.0);
    }
}
