//! Index of the trigram profiles.
//!
//! A profile tells which trigrams a language has. The index tells the opposite: which languages have a trigram,
//! and at which positions of their profiles. For example:
//!
//! ```text
//! "sch" -> German: 11, Dutch: 61
//! ```
//!
//! One index serves all scripts. It is built at compile time, and it replaces the profiles in the binary.

use super::{
    ARABIC_LANGS, CYRILLIC_LANGS, DEVANAGARI_LANGS, HEBREW_LANGS, LATIN_LANGS, LangProfile,
    LangProfileList, PROFILE_SIZE, Trigram,
};
use crate::Lang;

const POSITION_BITS: u32 = 9;

/// `Entry::lang_number` is always less than this.
pub const MAX_LANGS: usize = 1 << (u16::BITS - POSITION_BITS);

/// A language that has the trigram, and the position of the trigram in the profile of this language.
///
/// Both are packed into one number to save memory: there are 300 entries for every language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry(u16);

impl Entry {
    const fn new(lang: Lang, position: usize) -> Self {
        assert!((lang as usize) < MAX_LANGS);
        assert!(position < 1 << POSITION_BITS);
        Self((lang as u16) << POSITION_BITS | position as u16)
    }

    /// The same number as `lang as usize`.
    #[inline]
    pub fn lang_number(self) -> usize {
        (self.0 >> POSITION_BITS) as usize
    }

    #[inline]
    pub fn position(self) -> u32 {
        (self.0 & ((1 << POSITION_BITS) - 1)) as u32
    }
}

/// Every trigram gets a number, from 0 to `TRIGRAMS_COUNT - 1`.
pub struct TrigramIndex {
    /// Hash table to find the number of a trigram, see `find_slot`.
    slots: [u16; SLOTS_COUNT],
    /// Trigrams by their numbers.
    trigrams: [Trigram; TRIGRAMS_COUNT],
    /// The entries of the trigram `n` are `entries[starts[n]..starts[n + 1]]`.
    starts: [u16; TRIGRAMS_COUNT + 1],
    entries: [Entry; ENTRIES_COUNT],
}

pub static TRIGRAM_INDEX: TrigramIndex = TrigramIndex::new();

impl TrigramIndex {
    /// Finds all languages that have the trigram in their profiles.
    #[inline]
    pub fn find(&self, trigram: Trigram) -> &[Entry] {
        let slot = find_slot(&self.slots, &self.trigrams, trigram);
        if self.slots[slot] == EMPTY_SLOT {
            return &[];
        }
        let n = self.slots[slot] as usize;
        &self.entries[self.starts[n] as usize..self.starts[n + 1] as usize]
    }

    const fn new() -> Self {
        let numbered = &NUMBERED_TRIGRAMS;

        let mut trigrams = [Trigram::new(' ', ' ', ' '); TRIGRAMS_COUNT];
        let mut n = 0;
        while n < TRIGRAMS_COUNT {
            trigrams[n] = numbered.trigrams[n];
            n += 1;
        }

        // Count the entries of every trigram, then add up the counts.
        // Now `starts[n]` is the end of the entries of the trigram `n`.
        let mut starts = [0; TRIGRAMS_COUNT + 1];
        let mut i = 0;
        while i < ENTRIES_COUNT {
            starts[numbered.numbers[i] as usize] += 1;
            i += 1;
        }
        let mut n = 0;
        while n < TRIGRAMS_COUNT {
            starts[n + 1] += starts[n];
            n += 1;
        }

        // Put every entry before the previous one of the same trigram. This moves `starts[n]` from the end to the start.
        let mut entries = [Entry(0); ENTRIES_COUNT];
        let mut i = 0;
        while i < ENTRIES_COUNT {
            let n = numbered.numbers[i] as usize;
            let (lang, _) = PROFILES[i / PROFILE_SIZE];
            starts[n] -= 1;
            entries[starts[n] as usize] = Entry::new(lang, i % PROFILE_SIZE);
            i += 1;
        }

        Self {
            slots: numbered.slots,
            trigrams,
            starts,
            entries,
        }
    }
}

const PROFILE_LISTS: [LangProfileList; 5] = [
    LATIN_LANGS,
    CYRILLIC_LANGS,
    ARABIC_LANGS,
    DEVANAGARI_LANGS,
    HEBREW_LANGS,
];

const PROFILES_COUNT: usize = {
    let mut count = 0;
    let mut list = 0;
    while list < PROFILE_LISTS.len() {
        count += PROFILE_LISTS[list].len();
        list += 1;
    }
    count
};

/// The profiles of all scripts in one list.
static PROFILES: [(Lang, LangProfile); PROFILES_COUNT] = {
    let mut profiles = [LATIN_LANGS[0]; PROFILES_COUNT];
    let mut count = 0;
    let mut list = 0;
    while list < PROFILE_LISTS.len() {
        let mut i = 0;
        while i < PROFILE_LISTS[list].len() {
            profiles[count] = PROFILE_LISTS[list][i];
            count += 1;
            i += 1;
        }
        list += 1;
    }
    profiles
};

/// Every trigram of every profile makes one entry. The entry `i` is made from the trigram
/// `i % PROFILE_SIZE` of the profile `i / PROFILE_SIZE`.
const ENTRIES_COUNT: usize = PROFILES_COUNT * PROFILE_SIZE;

/// First step of building the index: number the trigrams. It is a separate step, because the size of the index
/// depends on how many different trigrams there are.
struct NumberedTrigrams {
    slots: [u16; SLOTS_COUNT],
    /// Trigrams by their numbers. Only the first `count` are set.
    trigrams: [Trigram; ENTRIES_COUNT],
    count: usize,
    /// The number of the trigram for every entry.
    numbers: [u16; ENTRIES_COUNT],
}

static NUMBERED_TRIGRAMS: NumberedTrigrams = {
    let mut slots = [EMPTY_SLOT; SLOTS_COUNT];
    let mut trigrams = [Trigram::new(' ', ' ', ' '); ENTRIES_COUNT];
    let mut count = 0;
    let mut numbers = [0; ENTRIES_COUNT];

    // Trigram numbers are `u16`, and one value is reserved for the empty slot.
    assert!(ENTRIES_COUNT < EMPTY_SLOT as usize);

    let mut i = 0;
    while i < ENTRIES_COUNT {
        let (_, profile) = PROFILES[i / PROFILE_SIZE];
        let trigram = profile[i % PROFILE_SIZE];
        let slot = find_slot(&slots, &trigrams, trigram);
        if slots[slot] == EMPTY_SLOT {
            slots[slot] = count as u16;
            trigrams[count] = trigram;
            count += 1;
        }
        numbers[i] = slots[slot];
        i += 1;
    }

    NumberedTrigrams {
        slots,
        trigrams,
        count,
        numbers,
    }
};

const TRIGRAMS_COUNT: usize = NUMBERED_TRIGRAMS.count;

/// Must be a power of two. More than half of the slots stay empty, because many trigrams are in several profiles.
/// This keeps the search in `find_slot` short.
const SLOTS_COUNT: usize = ENTRIES_COUNT.next_power_of_two();
const EMPTY_SLOT: u16 = u16::MAX;

/// Leaves as many bits of a hash as a slot number has.
const HASH_SHIFT: u32 = u64::BITS - SLOTS_COUNT.ilog2();

/// Returns the slot with the number of the trigram, or an empty slot if the trigram is not there.
///
/// The hash gives the first slot to look at. If another trigram has taken it, look at the next one, and so on.
#[inline]
const fn find_slot(slots: &[u16; SLOTS_COUNT], trigrams: &[Trigram], trigram: Trigram) -> usize {
    // Multiply by a large odd number and take the highest bits: they depend on all three characters.
    let hash = trigram.0.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut slot = (hash >> HASH_SHIFT) as usize;
    while slots[slot] != EMPTY_SLOT && trigrams[slots[slot] as usize].0 != trigram.0 {
        slot = (slot + 1) % SLOTS_COUNT;
    }
    slot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_returns_all_profile_entries() {
        let mut found = 0;
        for trigram in TRIGRAM_INDEX.trigrams {
            found += TRIGRAM_INDEX.find(trigram).len();
        }
        assert_eq!(found, ENTRIES_COUNT);

        for (lang, profile) in &PROFILES {
            for (position, &trigram) in profile.iter().enumerate() {
                let entry = Entry::new(*lang, position);
                assert_eq!(entry.lang_number(), *lang as usize);
                assert_eq!(entry.position(), position as u32);
                assert!(TRIGRAM_INDEX.find(trigram).contains(&entry));
            }
        }
    }

    #[test]
    fn test_find_unknown_trigram() {
        for ch in '\u{1F300}'..='\u{1F5FF}' {
            assert!(TRIGRAM_INDEX.find(Trigram::new(ch, ch, ch)).is_empty());
        }
    }
}
