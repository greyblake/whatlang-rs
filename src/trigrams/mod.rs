use std::fmt;

pub mod detection;
mod index;
mod profiles;
pub mod utils;

pub use profiles::*;

pub use detection::{RawOutcome, Scores, calculate_scores, detect, raw_detect};

/// Three characters packed into one number, 21 bits each.
///
/// One number is faster to hash and compare than three characters, and it takes less memory.
/// The first character is in the highest bits, so trigrams are ordered by their characters.
#[derive(Eq, PartialEq, Hash, Ord, PartialOrd, Clone, Copy)]
pub struct Trigram(u64);

impl Trigram {
    pub const fn new(a: char, b: char, c: char) -> Self {
        Self((a as u64) << 42 | (b as u64) << 21 | c as u64)
    }
}

impl fmt::Debug for Trigram {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let char_at = |shift: u32| char::from_u32((self.0 >> shift) as u32 & 0x1F_FFFF).unwrap();
        f.debug_tuple("Trigram")
            .field(&char_at(42))
            .field(&char_at(21))
            .field(&char_at(0))
            .finish()
    }
}

// Maximum distance(difference) for a trigram in a language profile and text profile.
pub const MAX_TRIGRAM_DISTANCE: u32 = 300;

// 300 trigrams where each has MAX_TOTAL_DISTANCE=300, gives us 90_000.
pub const MAX_TOTAL_DISTANCE: u32 = MAX_TRIGRAM_DISTANCE * MAX_TRIGRAM_DISTANCE;

// Double MAX_TRIGRAM_DISTANCE
pub const TEXT_TRIGRAMS_SIZE: usize = 600;

#[cfg(test)]
mod tests {
    use super::*;

    // It also proves that different characters never give equal trigrams.
    #[test]
    fn test_trigrams_are_ordered_by_characters() {
        // The smallest and the largest `char`, and those around the 7, 11 and 16 bit boundaries.
        let chars = [
            '\0',
            'a',
            '\u{7F}',
            '\u{80}',
            '\u{7FF}',
            '\u{FFFF}',
            '\u{10000}',
            char::MAX,
        ];
        let mut triples = vec![];
        for a in chars {
            for b in chars {
                for c in chars {
                    triples.push((a, b, c));
                }
            }
        }

        for &(a1, b1, c1) in &triples {
            for &(a2, b2, c2) in &triples {
                assert_eq!(
                    Trigram::new(a1, b1, c1).cmp(&Trigram::new(a2, b2, c2)),
                    (a1, b1, c1).cmp(&(a2, b2, c2)),
                );
            }
        }
    }

    #[test]
    fn test_trigram_debug() {
        let trigram = Trigram::new('a', ' ', char::MAX);
        assert_eq!(format!("{trigram:?}"), r"Trigram('a', ' ', '\u{10ffff}')");
    }
}
