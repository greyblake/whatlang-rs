//! Counts how many letters of a text are in the alphabets of all languages of one script.
//! The explanation of the algorithm can be found in the parent module [crate::alphabets].
//!
//! Every letter has a row of numbers, one for each language: 1 if its alphabet has the letter, 0 if not.
//! The first number is for the letter itself, it is always 1:
//!
//! ```text
//!       letters  English  German  Spanish  ...
//!   e      1        1        1       1
//!   ö      1        0        1       0
//!   ñ      1        0        0       1
//! ```
//!
//! If we add up the rows of all letters of the text, we get the number of letters, and how many of them every
//! language has. In optimized builds many numbers are added with one SIMD instruction, so this is much faster than
//! to go through the languages of every letter.

use super::RawOutcome;
use crate::core::{FilterList, LowercaseText};
use crate::utils::{decode_char, is_stop_char};
use crate::{Lang, Script};

/// Spaces, digits, punctuation: all numbers in this row are 0.
const STOP_CHAR_ROW: u8 = 0;

/// Letters that are in no alphabet: only the first number is 1.
const UNKNOWN_LETTER_ROW: u8 = 1;

/// The rows of a script, built at compile time.
///
/// `ROWS` is the number of different letters in all alphabets, plus the two special rows above.
/// `COLUMNS` has to be greater than the number of languages. The additions are fastest if it is 8 or a multiple of 16.
pub struct AlphabetTable<const ROWS: usize, const COLUMNS: usize> {
    rows: [[u8; COLUMNS]; ROWS],
    /// Row of every character, see `find_slot`.
    row_numbers: [u8; SLOTS_COUNT],
    /// Column of every language, indexed by `lang as usize`.
    lang_columns: [u8; Lang::all().len()],
}

/// All characters that don't have their own slot. None of them is in an alphabet.
const OTHER_CHARS_SLOT: usize = 0x600;
const SLOTS_COUNT: usize = OTHER_CHARS_SLOT + 1;

/// Returns the place of the character in `AlphabetTable::row_numbers`.
#[inline]
const fn find_slot(ch: char) -> usize {
    match ch {
        '\0'..='\u{04FF}' => ch as usize,
        // Latin letters with several marks, mostly Vietnamese
        '\u{1E00}'..='\u{1EFF}' => ch as usize - 0x1E00 + 0x500,
        _ => OTHER_CHARS_SLOT,
    }
}

impl<const ROWS: usize, const COLUMNS: usize> AlphabetTable<ROWS, COLUMNS> {
    pub const fn new(alphabets: &[(Lang, &str)]) -> Self {
        assert!(alphabets.len() < COLUMNS, "COLUMNS is too small");
        assert!(ROWS <= 256, "row numbers must fit into u8");

        let mut rows = [[0; COLUMNS]; ROWS];
        let mut row = UNKNOWN_LETTER_ROW as usize;
        while row < ROWS {
            rows[row][0] = 1;
            row += 1;
        }

        let mut row_numbers = [UNKNOWN_LETTER_ROW; SLOTS_COUNT];
        let mut ascii = 0;
        while ascii < 128 {
            if is_stop_char(ascii as u8 as char) {
                row_numbers[ascii] = STOP_CHAR_ROW;
            }
            ascii += 1;
        }

        let mut lang_columns = [0; Lang::all().len()];
        let mut rows_count = UNKNOWN_LETTER_ROW as usize + 1;
        let mut i = 0;
        while i < alphabets.len() {
            let (lang, alphabet) = (alphabets[i].0, alphabets[i].1.as_bytes());
            let column = i + 1;
            lang_columns[lang as usize] = column as u8;

            let mut pos = 0;
            while pos < alphabet.len() {
                let letter;
                (letter, pos) = decode_char(alphabet, pos);
                let slot = find_slot(letter);
                assert!(slot != OTHER_CHARS_SLOT, "add this letter to `find_slot`");
                if row_numbers[slot] == UNKNOWN_LETTER_ROW {
                    assert!(rows_count < ROWS, "ROWS is too small");
                    row_numbers[slot] = rows_count as u8;
                    rows_count += 1;
                }
                rows[row_numbers[slot] as usize][column] = 1;
            }
            i += 1;
        }
        assert!(rows_count == ROWS, "ROWS is too big");

        Self {
            rows,
            row_numbers,
            lang_columns,
        }
    }

    /// Adds up the rows of all characters.
    fn count(&self, text: &str) -> [usize; COLUMNS] {
        let mut counts = [0; COLUMNS];
        let mut rest = text;
        while !rest.is_empty() {
            // SIMD code is much faster with small counters. A chunk has at most 255 characters, so `u8` is enough.
            let chunk;
            (chunk, rest) = split_chunk(rest, 255);

            let mut chunk_counts = [0u8; COLUMNS];
            for ch in chunk.chars() {
                let row = &self.rows[self.row_numbers[find_slot(ch)] as usize];
                for (count, number) in chunk_counts.iter_mut().zip(row) {
                    *count += number;
                }
            }
            for (count, chunk_count) in counts.iter_mut().zip(chunk_counts) {
                *count += usize::from(chunk_count);
            }

            // Long runs of digits or spaces, like in tables, are skipped here. To check every character
            // in the loop above would make ordinary texts slower.
            rest = rest.trim_start_matches(is_stop_char);
        }
        counts
    }

    /// Calculates the scores of all allowed languages, in the order of `script.langs()`.
    pub fn calculate_unsorted_scores(
        &self,
        script: Script,
        text: &LowercaseText,
        filter_list: &FilterList,
    ) -> RawOutcome {
        let counts = self.count(text);
        let letters_count = counts[0];

        let mut raw_scores = Vec::with_capacity(script.langs().len());
        for &lang in script.langs() {
            if filter_list.is_allowed(lang) {
                let known_letters = counts[self.lang_columns[lang as usize] as usize];
                // Known letters minus unknown letters, but at least 0.
                let raw_score = (2 * known_letters).saturating_sub(letters_count);
                raw_scores.push((lang, raw_score));
            }
        }
        RawOutcome::new(letters_count, raw_scores)
    }
}

/// Splits the text into the first `max_len` bytes and the rest. The first part can be up to 3 bytes shorter,
/// so that no character is cut.
fn split_chunk(text: &str, max_len: usize) -> (&str, &str) {
    let mut len = text.len().min(max_len);
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    text.split_at(len)
}

#[cfg(test)]
pub fn assert_valid_alphabets(script: Script, alphabets: &[(Lang, &str)]) {
    use std::collections::HashSet;

    let alphabet_langs: HashSet<Lang> = alphabets.iter().map(|&(lang, _)| lang).collect();
    let script_langs: HashSet<Lang> = script.langs().iter().copied().collect();
    assert_eq!(alphabet_langs, script_langs, "{script}");
    assert_eq!(
        alphabets.len(),
        script_langs.len(),
        "duplicates in {script}"
    );

    for (lang, alphabet) in alphabets {
        let unique: HashSet<char> = alphabet.chars().collect();
        assert_eq!(
            unique.len(),
            alphabet.chars().count(),
            "{lang} has repeated characters"
        );
        assert_eq!(
            *alphabet,
            alphabet.to_lowercase(),
            "{lang} is not lowercase"
        );
        assert!(
            !alphabet.chars().any(is_stop_char),
            "{lang} has spaces, digits or punctuation"
        );
    }
}

#[cfg(test)]
pub fn assert_table_matches_alphabets<const ROWS: usize, const COLUMNS: usize>(
    table: &AlphabetTable<ROWS, COLUMNS>,
    alphabets: &[(Lang, &str)],
) {
    for ch in '\0'..='\u{2FFF}' {
        let counts = table.count(&ch.to_string());
        assert_eq!(counts[0], usize::from(!is_stop_char(ch)), "{ch:?}");
        for &(lang, alphabet) in alphabets {
            let count = counts[table.lang_columns[lang as usize] as usize];
            assert_eq!(count, usize::from(alphabet.contains(ch)), "{lang}, {ch:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count() {
        let alphabets = [(Lang::Eng, "ab"), (Lang::Deu, "abö"), (Lang::Vie, "aạ")];
        let table: AlphabetTable<6, 8> = AlphabetTable::new(&alphabets);

        // Random texts. Letters are repeated, so that `u8` would overflow without chunks.
        arbtest::builder().max_size(200).run(|u| {
            let mut text = String::new();
            while !u.is_empty() {
                let ch =
                    *u.choose(&['a', 'b', 'ö', 'ạ', 'x', 'я', '語', '🦀', ' ', '1', '\u{7F}'])?;
                let times = u.int_in_range(1..=300)?;
                text.extend(std::iter::repeat_n(ch, times));
            }

            let mut expected = [0; 8];
            expected[0] = text.chars().filter(|&ch| !is_stop_char(ch)).count();
            for (i, (_, alphabet)) in alphabets.iter().enumerate() {
                expected[i + 1] = text.chars().filter(|&ch| alphabet.contains(ch)).count();
            }
            assert_eq!(table.count(&text), expected);
            Ok(())
        });
    }
}
