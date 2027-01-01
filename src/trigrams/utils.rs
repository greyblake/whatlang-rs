use std::cmp::Reverse;

use hashbrown::HashMap;

use super::TEXT_TRIGRAMS_SIZE;
use super::Trigram;
use crate::core::LowercaseText;
use crate::utils::is_stop_char;

/// Texts up to this length (in bytes) are ranked by sorting, longer ones with a hash map.
///
/// Both ways give the same result. Sorting is faster for short texts. Long texts repeat the same trigrams
/// again and again, so a hash map with one counter per trigram is faster for them, and it takes less memory.
/// In benchmarks with natural texts both are equally fast somewhere between 1500 and 4000 bytes.
const MAX_LEN_TO_SORT: usize = 2048;

/// Returns the different trigrams of the text, the most frequent ones first.
/// Trigrams with the same number of occurrences are in descending order.
///
/// We're interested only in the first 600 (2 * MAX_TRIGRAM_DISTANCE).
pub fn rank_trigrams(text: &LowercaseText) -> Vec<Trigram> {
    if text.len() <= MAX_LEN_TO_SORT {
        rank_by_sorting(text)
    } else {
        rank_by_counting(text)
    }
}

fn rank_by_sorting(text: &str) -> Vec<Trigram> {
    let mut trigrams = Vec::with_capacity(text.len() + 1);
    for_each_trigram(text, |trigram| trigrams.push(trigram));
    trigrams.sort_unstable();

    // Equal trigrams are neighbours now, so it is easy to count them.
    //
    // Most trigrams of a short text occur only once. They are already in the right order, so we keep them
    // separately and sort only the others by count.
    //
    // Every step writes to both lists, but makes only the right one longer. For most texts this is faster than
    // an `if`, which the CPU often guesses wrong. `repeated` has a spare place for a write that is not kept.
    let mut once = vec![Trigram::new(' ', ' ', ' '); trigrams.len()];
    let mut repeated = vec![(0, Trigram::new(' ', ' ', ' ')); trigrams.len() / 2 + 1];
    let mut once_len = 0;
    let mut repeated_len = 0;
    let mut count = 1;
    for (i, &trigram) in trigrams.iter().enumerate() {
        let is_last = trigrams.get(i + 1) != Some(&trigram);
        once[once_len] = trigram;
        once_len += usize::from(is_last & (count == 1));
        repeated[repeated_len] = (count, trigram);
        repeated_len += usize::from(is_last & (count > 1));
        count = if is_last { 1 } else { count + 1 };
    }
    once.truncate(once_len);
    repeated.truncate(repeated_len);

    // This sort is stable: trigrams with the same count stay in ascending order.
    repeated.sort_by_key(|&(count, _): &(u32, _)| count);

    // Everything is in ascending order, so read it from the end.
    let repeated = repeated.into_iter().map(|(_, trigram)| trigram);
    once.into_iter()
        .chain(repeated)
        .rev()
        .take(TEXT_TRIGRAMS_SIZE)
        .collect()
}

fn rank_by_counting(text: &str) -> Vec<Trigram> {
    // `Reverse` puts the largest count and the largest trigram first.
    let mut ranked: Vec<_> = count(text)
        .into_iter()
        .map(|(trigram, count)| Reverse((count, trigram)))
        .collect();

    // Move the first 600 to the front and drop the rest, so that we do not sort what we do not need.
    if ranked.len() > TEXT_TRIGRAMS_SIZE {
        ranked.select_nth_unstable(TEXT_TRIGRAMS_SIZE);
        ranked.truncate(TEXT_TRIGRAMS_SIZE);
    }
    ranked.sort_unstable();

    ranked
        .into_iter()
        .map(|Reverse((_, trigram))| trigram)
        .collect()
}

fn count(text: &str) -> HashMap<Trigram, u32> {
    const INITIAL_HASH_CAPACITY: usize = 2048;

    let mut trigram_occurances = HashMap::with_capacity(INITIAL_HASH_CAPACITY);
    for_each_trigram(text, |trigram| {
        *trigram_occurances.entry(trigram).or_insert(0) += 1;
    });
    trigram_occurances
}

/// Calls `f` for every trigram of the text. Trigrams that have a space next to another space are skipped.
#[inline]
fn for_each_trigram(text: &str, mut f: impl FnMut(Trigram)) {
    let mut c1 = ' ';
    let mut c2 = ' ';
    for c3 in text.chars().map(to_trigram_char).chain(Some(' ')) {
        if !(c2 == ' ' && (c1 == ' ' || c3 == ' ')) {
            f(Trigram::new(c1, c2, c3));
        }
        c1 = c2;
        c2 = c3;
    }
}

// Convert punctuations and digits to a space.
#[inline]
fn to_trigram_char(ch: char) -> char {
    if is_stop_char(ch) { ' ' } else { ch }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valuable_trigram_chars(chars: &[char]) {
        for &ch in chars.iter() {
            assert_eq!(to_trigram_char(ch), ch);
        }
    }

    fn assert_not_valuable_trigram_chars(chars: &[char]) {
        for &ch in chars.iter() {
            assert_eq!(to_trigram_char(ch), ' ');
        }
    }

    #[test]
    fn test_to_trigram_char() {
        // valuable chars, that matters
        assert_valuable_trigram_chars(&['a', 'z', 'A', 'Z', 'Ж', 'ß']);

        // punctuations, digits, etc..
        //
        // 0x00 - 0x40
        assert_not_valuable_trigram_chars(&['\t', '\n', ' ', '.', '0', '9', ',', '@']);
        // 0x5B - 0x60
        assert_not_valuable_trigram_chars(&['[', ']', '^', '\\', '`']);
        // 0x7B - 0x7E
        assert_not_valuable_trigram_chars(&['[', '|', '{', '}', '~']);
    }

    fn assert_count(text: &str, pairs: &[(&str, u32)]) {
        let lowercase_text = LowercaseText::new(text);
        let trigram_occurances = count(&lowercase_text);
        for &(trigram_str, expected_n) in pairs.iter() {
            let chars: Vec<char> = trigram_str.chars().collect();
            let trigram = Trigram::new(chars[0], chars[1], chars[2]);
            let actual_n = trigram_occurances[&trigram];
            assert_eq!(
                actual_n, expected_n,
                "trigram '{:?}' expected to occur {} times, got {}",
                trigram, expected_n, actual_n
            );
        }
        assert_eq!(trigram_occurances.len(), pairs.len());
    }

    #[test]
    fn test_count() {
        assert_count("", &[]);
        assert_count(",", &[]);
        assert_count("a", &[(" a ", 1)]);
        assert_count("-a-", &[(" a ", 1)]);
        assert_count("yes", &[(" ye", 1), ("yes", 1), ("es ", 1)]);
        assert_count(
            "Give - IT...",
            &[
                (" gi", 1),
                ("giv", 1),
                ("ive", 1),
                ("ve ", 1),
                (" it", 1),
                ("it ", 1),
            ],
        );
    }

    #[test]
    fn test_rank_trigrams() {
        let lowercase_text = LowercaseText::new("xaaaaabbbb    d");
        let trigrams = [
            Trigram::new('a', 'a', 'a'), // 3 times
            Trigram::new('b', 'b', 'b'), // 2 times
            Trigram::new('x', 'a', 'a'),
            Trigram::new('b', 'b', ' '),
            Trigram::new('a', 'b', 'b'),
            Trigram::new('a', 'a', 'b'),
            Trigram::new(' ', 'x', 'a'),
            Trigram::new(' ', 'd', ' '),
        ];
        assert_eq!(rank_trigrams(&lowercase_text), trigrams);
    }

    #[test]
    fn test_rank_by_sorting_and_by_counting() {
        // Simple random numbers, the same ones in every run.
        let mut seed = 1u64;
        let mut random = |max: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) % max
        };

        // Few letters give many repeated trigrams, many letters give more than 600 different ones.
        for letters_count in [1, 2, 5, 26] {
            for len in (0..100).chain([500, 2000, 10_000]) {
                let text: String = (0..len)
                    .map(|_| match random(6) {
                        0 => ' ',
                        _ => char::from(b'a' + random(letters_count) as u8),
                    })
                    .collect();

                let mut counted: Vec<(Trigram, u32)> = count(&text).into_iter().collect();
                counted.sort_by_key(|&(trigram, count)| Reverse((count, trigram)));
                let expected: Vec<Trigram> = counted.iter().map(|x| x.0).take(600).collect();

                assert_eq!(rank_by_sorting(&text), expected, "{text}");
                assert_eq!(rank_by_counting(&text), expected, "{text}");
            }
        }
    }
}
