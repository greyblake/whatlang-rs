use super::common::AlphabetTable;
use super::{RawOutcome, Scores};
use crate::core::{FilterList, LowercaseText};
use crate::{Lang, Script};
const BUL: &str = "абвгдежзийклмнопрстуфхцчшщъьюя";
const RUS: &str = "абвгдежзийклмнопрстуфхцчшщъыьэюяё";
const UKR: &str = "абвгдежзийклмнопрстуфхцчшщьюяєіїґ";
const BEL: &str = "абвгдежзйклмнопрстуфхцчшыьэюяёіў";
const SRP: &str = "абвгдежзиклмнопрстуфхцчшђјљњћџ";
const MKD: &str = "абвгдежзиклмнопрстуфхцчшѓѕјљњќџ";

const CYRILLIC_ALPHABETS: &[(Lang, &str)] = &[
    (Lang::Bul, BUL),
    (Lang::Rus, RUS),
    (Lang::Ukr, UKR),
    (Lang::Bel, BEL),
    (Lang::Srp, SRP),
    (Lang::Mkd, MKD),
];

static TABLE: AlphabetTable<49, 8> = AlphabetTable::new(CYRILLIC_ALPHABETS);

pub fn calculate_scores(text: &LowercaseText) -> Scores {
    TABLE.calculate_scores(Script::Cyrillic, text)
}

/// The best language comes first. Used only by the `dev` feature and tests.
#[allow(dead_code)]
pub fn alphabet_calculate_scores(text: &LowercaseText, filter_list: &FilterList) -> RawOutcome {
    let langs = filter_list.filter(Script::Cyrillic.langs());
    RawOutcome::new(&calculate_scores(text), &langs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fetch<T: Copy>(lang: &Lang, scores: &[(Lang, T)]) -> T {
        scores.iter().find(|(l, _)| l == lang).unwrap().1
    }

    #[test]
    fn test_when_ukrainian_specific_chars_given() {
        let text = LowercaseText::new("Дуже цікаво");
        let RawOutcome {
            count,
            raw_scores,
            scores,
        } = alphabet_calculate_scores(&text, &FilterList::default());

        assert_eq!(count, 10);

        assert_eq!(fetch(&Lang::Ukr, &raw_scores), 10);
        assert_eq!(fetch(&Lang::Rus, &raw_scores), 8);

        assert_eq!(fetch(&Lang::Ukr, &scores), 1.0);
        assert_eq!(fetch(&Lang::Rus, &scores), 0.8);
    }

    #[test]
    fn test_alphabets_are_valid() {
        crate::alphabets::common::assert_valid_alphabets(Script::Cyrillic, CYRILLIC_ALPHABETS);
        crate::alphabets::common::assert_table_matches_alphabets(&TABLE, CYRILLIC_ALPHABETS);
    }
}
