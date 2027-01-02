use super::{RawOutcome, Scores, cyrillic, latin};
use crate::Lang;
use crate::core::{Info, InternalQuery, calculate_confidence};

pub fn detect(iquery: &InternalQuery) -> Option<Info> {
    let raw_outcome = raw_detect(iquery);
    let RawOutcome { count, scores, .. } = raw_outcome;

    let mut normalized_scores_iter = scores.into_iter();
    let opt_lang_score1 = normalized_scores_iter.next();
    let opt_lang_score2 = normalized_scores_iter.next();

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

/// Calculates the scores of all allowed languages. The best language comes first.
pub fn raw_detect(iquery: &InternalQuery) -> RawOutcome {
    let script = iquery.multi_lang_script.to_script();
    let langs = iquery.filter_list.filter(script.langs());
    RawOutcome::new(&calculate_scores(iquery), &langs)
}

/// Calculates the scores of all languages of the script.
pub fn calculate_scores(iquery: &InternalQuery) -> Scores {
    use crate::scripts::grouping::MultiLangScript as MLS;

    match iquery.multi_lang_script {
        MLS::Cyrillic => cyrillic::calculate_scores(&iquery.text.lowercase()),
        MLS::Latin => latin::calculate_scores(&iquery.text.lowercase()),

        // TODO: implement alphabets for these scripts. Until then all their languages have the same score.
        MLS::Arabic | MLS::Devanagari | MLS::Hebrew => Scores {
            count: 1,
            raw_scores: [1; Lang::all().len()],
        },
    }
}
