//! A fast way to find the main script of a text.
//!
//! Most texts are written in one script, with a few foreign words or none at all. If a script has more than half
//! of all letters, it is the main one, and it doesn't matter to which scripts the other letters belong.
//!
//! To check this, we don't have to decode the characters. In UTF-8 it is enough to compare bytes, and the compiler
//! can turn such loops into SIMD instructions, which check many bytes at once.

use super::chars::find_range;
use super::script::Script;

/// SIMD code is much faster with small counters. So the loops go through the text in chunks that are short enough
/// for a `u8` counter. The size is a multiple of 16, because SIMD instructions usually take 16 or 32 bytes.
const CHUNK_SIZE: usize = 240;

/// Returns the number of ASCII letters and the number of all characters that are not ASCII.
pub(crate) fn count_ascii_letters_and_non_ascii(text: &str) -> (usize, usize) {
    let (mut ascii_letters, mut non_ascii) = (0, 0);
    for chunk in text.as_bytes().chunks(CHUNK_SIZE) {
        let (mut chunk_ascii_letters, mut chunk_non_ascii) = (0u8, 0u8);
        for byte in chunk {
            chunk_ascii_letters += u8::from(byte.is_ascii_alphabetic());
            // Every character that is not ASCII has exactly one such byte: the first one.
            chunk_non_ascii += u8::from(*byte >= 0xC0);
        }
        ascii_letters += usize::from(chunk_ascii_letters);
        non_ascii += usize::from(chunk_non_ascii);
    }
    (ascii_letters, non_ascii)
}

/// Returns the script that has more than half of all letters.
///
/// `None` means that there is no such script, or that we can't tell. It is also the answer for Mandarin with
/// Hiragana or Katakana: the text can be Japanese, and to find out, the caller needs the exact counts.
///
/// `ascii_letters` and `non_ascii` come from `count_ascii_letters_and_non_ascii`. Some non-ASCII characters are
/// not letters, so the check is a bit stricter than necessary.
pub(crate) fn find_majority_script(
    text: &str,
    ascii_letters: usize,
    non_ascii: usize,
) -> Option<Script> {
    if ascii_letters > non_ascii {
        return Some(Script::Latin);
    }

    // Only one script can have the majority. Guess that it is the script of the first letter that is not Latin.
    // Skip fullwidth forms: they count as Hangul, but Chinese and Japanese texts have them as punctuation.
    // Don't search for long: some texts don't have such a letter at all, e.g. a list of Vietnamese names.
    let &(first, last, script) = text
        .chars()
        .filter(|ch| !ch.is_ascii())
        .take(10)
        .filter_map(find_range)
        .find(|&&(first, _, script)| script != Script::Latin && first != '\u{FF00}')?;

    // Hiragana and Katakana
    if script == Script::Mandarin && count_range(text, '\u{3040}', '\u{30FF}') > 0 {
        return None;
    }
    if 2 * count_range(text, first, last) > ascii_letters + non_ascii {
        Some(script)
    } else {
        None
    }
}

/// Counts the characters from `first` to `last`. They must not be ASCII.
///
/// It looks only at the first two bytes of every character. If the character has three bytes, they stand for
/// a block of 64 neighbouring characters. For example, all Thai characters start with `E0 B8` or `E0 B9`.
///
/// Blocks that are only partly in the range are not counted. So the result can be too small, but never too big.
fn count_range(text: &str, first: char, last: char) -> usize {
    let (mut first_buf, mut last_buf) = ([0; 4], [0; 4]);
    let first_bytes = first.encode_utf8(&mut first_buf).as_bytes();
    let last_bytes = last.encode_utf8(&mut last_buf).as_bytes();

    let mut min = u16::from_be_bytes([first_bytes[0], first_bytes[1]]);
    let mut max = u16::from_be_bytes([last_bytes[0], last_bytes[1]]);
    // Leave out the blocks that are only partly in the range. In a block, the other bytes go from 0x80 to 0xBF.
    if first_bytes[2..].iter().any(|&byte| byte != 0x80) {
        min += 1;
    }
    if last_bytes[2..].iter().any(|&byte| byte != 0xBF) {
        max -= 1;
    }
    if min > max {
        return 0;
    }

    // Check every pair of neighbouring bytes. Pairs that start with an ASCII character or in the middle of
    // a character are never counted: their first byte is less than 0xC0, so they are less than `min`.
    let bytes = text.as_bytes();
    let next_bytes = &bytes[1..];
    let mut count = 0;
    for (chunk, next_chunk) in bytes.chunks(CHUNK_SIZE).zip(next_bytes.chunks(CHUNK_SIZE)) {
        let mut chunk_count = 0u16;
        for (&byte, &next_byte) in chunk.iter().zip(next_chunk) {
            let pair = u16::from_be_bytes([byte, next_byte]);
            // The same as `min <= pair && pair <= max`, but faster.
            chunk_count += u16::from(pair.wrapping_sub(min) <= max - min);
        }
        count += usize::from(chunk_count);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn majority_script(text: &str) -> Option<Script> {
        let (ascii_letters, non_ascii) = count_ascii_letters_and_non_ascii(text);
        find_majority_script(text, ascii_letters, non_ascii)
    }

    #[test]
    fn test_find_majority_script() {
        assert_eq!(majority_script("Hello, мир!"), Some(Script::Latin));
        assert_eq!(majority_script("«Привет», hi!"), Some(Script::Cyrillic));
        assert_eq!(majority_script("สวัสดี"), Some(Script::Thai));
        assert_eq!(majority_script("안녕하세요 (hi)"), Some(Script::Hangul));
        assert_eq!(majority_script("（日本）中国"), Some(Script::Mandarin));

        // Exactly the half
        assert_eq!(majority_script("да hi"), None);
        // Can be Japanese
        assert_eq!(majority_script("日本中国の"), None);
        assert_eq!(majority_script("123"), None);
    }

    #[test]
    fn test_count_ascii_letters_and_non_ascii() {
        let text = "AZ az @[`{ 09 \u{7F} é я ก 日 😀";
        assert_eq!(count_ascii_letters_and_non_ascii(text), (4, 5));
        let text = text.repeat(1000);
        assert_eq!(count_ascii_letters_and_non_ascii(&text), (4000, 5000));
    }

    #[test]
    fn test_count_range() {
        let all: String = ('\0'..=char::MAX).collect();

        // Two bytes
        assert_eq!(count_range(&all, 'б', 'д'), 4);
        // Three bytes, whole blocks of 64 characters
        assert_eq!(count_range(&all, '\u{0E00}', '\u{0E7F}'), 128);
        assert_eq!(count_range(&all, '\u{AC00}', '\u{D7FF}'), 0xD800 - 0xAC00);
        // From two to three bytes
        assert_eq!(count_range(&all, '\u{07FF}', '\u{083F}'), 65);
        // Partial blocks are not counted
        assert_eq!(count_range(&all, '\u{4E00}', '\u{9FCC}'), 0x9FC0 - 0x4E00);
        assert_eq!(count_range(&all, '\u{2E9B}', '\u{2F3F}'), 0x2F40 - 0x2EC0);
        assert_eq!(count_range(&all, '\u{3021}', '\u{3029}'), 0);
        assert_eq!(count_range(&all, '\u{1EE00}', '\u{1EEFF}'), 0);
    }
}
