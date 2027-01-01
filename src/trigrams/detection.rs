use super::index::{MAX_LANGS, TRIGRAM_INDEX};
use super::utils::rank_trigrams;
use super::{ARABIC_LANGS, CYRILLIC_LANGS, DEVANAGARI_LANGS, HEBREW_LANGS, LATIN_LANGS};
use super::{LangProfileList, MAX_TOTAL_DISTANCE, MAX_TRIGRAM_DISTANCE, Trigram};
use crate::Lang;
use crate::core::{Info, InternalQuery, calculate_confidence};
use crate::scripts::grouping::MultiLangScript;

#[derive(Debug)]
pub struct RawOutcome {
    pub trigrams_count: usize,
    #[allow(dead_code)]
    pub raw_distances: Vec<(Lang, u32)>,
    pub scores: Vec<(Lang, f64)>,
}

#[inline]
pub fn detect(iquery: &InternalQuery) -> Option<Info> {
    let raw_outcome = raw_detect(iquery);
    let RawOutcome {
        trigrams_count,
        scores,
        ..
    } = raw_outcome;

    let mut raw_scores_iter = scores.into_iter();

    let opt_lang_score1 = raw_scores_iter.next();
    let opt_lang_score2 = raw_scores_iter.next();

    // TODO: Logic is duplicated in alphabets. Consider refactoring
    opt_lang_score1.map(|(lang1, score1)| {
        let script = iquery.multi_lang_script.to_script();
        let confidence = if let Some((_, score2)) = opt_lang_score2 {
            calculate_confidence(score1, score2, trigrams_count)
        } else {
            1.0
        };
        Info::new(script, lang1, confidence)
    })
}

/// Calculates the scores of all allowed languages. The best language comes first.
pub fn raw_detect(iquery: &InternalQuery) -> RawOutcome {
    let (trigrams_count, mut lang_distances) = calculate_lang_distances(iquery);
    lang_distances.sort_unstable_by_key(|(_, dist)| *dist);
    distances_to_outcome(trigrams_count, lang_distances)
}

/// The same as `raw_detect`, but the languages are not sorted.
///
/// For short texts the sorting takes a noticeable part of the time, and `Method::Combined` does not need it:
/// it sorts the languages by the combined score.
pub fn raw_detect_unsorted(iquery: &InternalQuery) -> RawOutcome {
    let (trigrams_count, lang_distances) = calculate_lang_distances(iquery);
    distances_to_outcome(trigrams_count, lang_distances)
}

fn distances_to_outcome(trigrams_count: usize, raw_distances: Vec<(Lang, u32)>) -> RawOutcome {
    let max_dist = trigrams_count as u32 * MAX_TRIGRAM_DISTANCE;
    let scores = raw_distances
        .iter()
        .map(|&(lang, distance)| (lang, distance_to_raw_score(distance, max_dist)))
        .collect();

    RawOutcome {
        trigrams_count,
        raw_distances,
        scores,
    }
}

/// Returns the number of different trigrams (at most 600) and the distances of all allowed languages.
fn calculate_lang_distances(iquery: &InternalQuery) -> (usize, Vec<(Lang, u32)>) {
    let text_trigrams = rank_trigrams(&iquery.text.lowercase());
    let distances = calculate_distances(&text_trigrams);

    let langs = script_to_langs(iquery.multi_lang_script);
    let mut lang_distances = Vec::with_capacity(langs.len());
    for &lang in langs {
        if iquery.filter_list.is_allowed(lang) {
            lang_distances.push((lang, distances[lang as usize]));
        }
    }

    (text_trigrams.len(), lang_distances)
}

/// Calculates the distance between the text and every language. The result is indexed by `lang as usize`.
///
/// `text_trigrams` and the profiles are both sorted by frequency. The distance tells how different the two orders
/// are. It is a sum over the 300 trigrams of the profile:
/// * If the text has the trigram, add the absolute difference between its positions in the two lists.
/// * If not, add 300. But a text with only `n < 300` trigrams can't have all of them, so `300 - n` are forgiven.
///
/// The result is capped at 90,000 (300 * 300).
///
/// To do exactly this, we would look up every trigram of every profile in the text. This is 11,100 lookups
/// for the Latin script, even if the text is only a few words long.
///
/// So we go the other way around. At first we assume that no language has any trigram of the text.
/// Then we look up each trigram of the text in the index, and correct the distances of the languages that have it.
fn calculate_distances(text_trigrams: &[Trigram]) -> [u32; MAX_LANGS] {
    const MISSING: i32 = MAX_TRIGRAM_DISTANCE as i32;

    let nothing_matches = MISSING * MISSING.min(text_trigrams.len() as i32);
    let mut distances = [nothing_matches; MAX_LANGS];

    for (text_position, &trigram) in (0u32..).zip(text_trigrams) {
        for entry in TRIGRAM_INDEX.find(trigram) {
            // This can be more than 300, because `text_position` goes up to 599.
            let distance = text_position.abs_diff(entry.position()) as i32;
            distances[entry.lang_number()] += distance - MISSING;
        }
    }

    distances.map(|distance| (distance as u32).min(MAX_TOTAL_DISTANCE))
}

/// Returns the languages in the order of the profiles. This order matters when languages have equal distances.
fn script_to_langs(script: MultiLangScript) -> &'static [Lang] {
    // Copies, because using the profile lists here would bring all profiles into the binary.
    static LATIN: [Lang; LATIN_LANGS.len()] = langs(LATIN_LANGS);
    static CYRILLIC: [Lang; CYRILLIC_LANGS.len()] = langs(CYRILLIC_LANGS);
    static ARABIC: [Lang; ARABIC_LANGS.len()] = langs(ARABIC_LANGS);
    static DEVANAGARI: [Lang; DEVANAGARI_LANGS.len()] = langs(DEVANAGARI_LANGS);
    static HEBREW: [Lang; HEBREW_LANGS.len()] = langs(HEBREW_LANGS);

    use MultiLangScript as MLS;
    match script {
        MLS::Latin => &LATIN,
        MLS::Cyrillic => &CYRILLIC,
        MLS::Arabic => &ARABIC,
        MLS::Devanagari => &DEVANAGARI,
        MLS::Hebrew => &HEBREW,
    }
}

const fn langs<const N: usize>(profiles: LangProfileList) -> [Lang; N] {
    let mut langs = [Lang::Eng; N];
    let mut i = 0;
    while i < N {
        langs[i] = profiles[i].0;
        i += 1;
    }
    langs
}

#[inline]
fn distance_to_raw_score(distance: u32, max_distance: u32) -> f64 {
    let similarity = max_distance - distance;
    similarity as f64 / max_distance as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{FilterList, Text};
    use crate::trigrams::LangProfile;
    use hashbrown::HashMap;

    // Old implementation: slow, but it follows the definition of the distance.
    fn naive_calculate_distance(
        lang_trigrams: LangProfile,
        text_trigrams: &HashMap<Trigram, usize>,
    ) -> u32 {
        let mut total_dist = 0;

        for (i, trigram) in lang_trigrams.iter().enumerate() {
            total_dist += match text_trigrams.get(trigram) {
                Some(n) => n.abs_diff(i) as u32,
                None => MAX_TRIGRAM_DISTANCE,
            };
        }

        let forgiven = MAX_TRIGRAM_DISTANCE.saturating_sub(text_trigrams.len() as u32);
        total_dist -= forgiven * MAX_TRIGRAM_DISTANCE;

        total_dist.min(MAX_TOTAL_DISTANCE)
    }

    #[test]
    fn test_calculate_distances() {
        for profiles in [
            LATIN_LANGS,
            CYRILLIC_LANGS,
            ARABIC_LANGS,
            DEVANAGARI_LANGS,
            HEBREW_LANGS,
        ] {
            // Different texts: each has the trigrams of one language in the reversed order,
            // then those of the next language, and some that no language has.
            for (i, (_, profile)) in profiles.iter().enumerate() {
                let (_, next_profile) = profiles[(i + 1) % profiles.len()];
                let unknown = ('a'..='z').map(|ch| Trigram::new('🦀', ch, ' '));
                let mut trigrams: Vec<Trigram> = profile.iter().rev().copied().collect();
                trigrams.splice(100..100, unknown);
                for trigram in next_profile {
                    if !trigrams.contains(trigram) {
                        trigrams.push(*trigram);
                    }
                }

                for size in [0, 1, 2, 50, 299, 300, 301, 400, 599, 600] {
                    let text_trigrams = &trigrams[..size.min(trigrams.len())];
                    let positions = text_trigrams.iter().copied().zip(0..).collect();
                    let distances = calculate_distances(text_trigrams);
                    for &(lang, profile) in profiles {
                        assert_eq!(
                            distances[lang as usize],
                            naive_calculate_distance(profile, &positions),
                            "{lang}, {size} trigrams"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_when_german_is_given() {
        let text = "Die Ordnung muss für immer in diesem Codebase bleiben";
        let iq = InternalQuery {
            text: Text::new(text),
            filter_list: &FilterList::default(),
            multi_lang_script: MultiLangScript::Latin,
        };
        let raw_outcome = raw_detect(&iq);

        assert_eq!(raw_outcome.trigrams_count, 50);
        assert!(raw_outcome.raw_distances.is_sorted_by_key(|x| x.1));
        assert!(raw_outcome.scores.is_sorted_by(|a, b| a.1 >= b.1));

        let &(first_lang, first_score) = raw_outcome.scores.first().unwrap();
        let &(_last_lang, last_score) = raw_outcome.scores.last().unwrap();

        assert_eq!(first_lang, Lang::Deu);

        assert!(first_score >= 0.0);
        assert!(first_score <= 1.0);

        assert!(last_score >= 0.0);
        assert!(last_score <= 1.0);
    }
}
