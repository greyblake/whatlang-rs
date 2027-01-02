// Is it space, punctuation or digit?
// Stop character is a character that does not give any value for script
// or language detection.
#[inline]
pub const fn is_stop_char(ch: char) -> bool {
    matches!(ch, '\u{0000}'..='\u{0040}' | '\u{005B}'..='\u{0060}' | '\u{007B}'..='\u{007E}')
}

/// Decodes the UTF-8 character at `pos` and returns it with the position of the next one.
/// It is used only to build tables at compile time, so it accepts only what the tables have:
/// space, `a`-`z` and characters of 2 or 3 bytes.
///
/// `str::chars` cannot be used in `const fn`. Indices are used on purpose:
/// slice patterns make the crate compile noticeably slower.
pub const fn decode_char(bytes: &[u8], pos: usize) -> (char, usize) {
    let first = bytes[pos];
    if first < 0x80 {
        assert!(
            matches!(first, b' ' | b'a'..=b'z'),
            "unexpected ASCII character, or a trigram of a wrong length"
        );
        return (first as char, pos + 1);
    }

    let second = bytes[pos + 1] as u32 & 0x3F;
    if first < 0xE0 {
        let code = (first as u32 & 0x1F) << 6 | second;
        return (char::from_u32(code).unwrap(), pos + 2);
    }

    assert!(first < 0xF0, "4-byte characters are not supported");
    let third = bytes[pos + 2] as u32 & 0x3F;
    let code = (first as u32 & 0x0F) << 12 | second << 6 | third;
    (char::from_u32(code).unwrap(), pos + 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_top_char() {
        // stop chars
        assert!(is_stop_char(' '));
        assert!(is_stop_char(','));
        assert!(is_stop_char('-'));
        assert!(is_stop_char('-'));
        assert!(is_stop_char('9'));
        assert!(is_stop_char('0'));

        // non-stop chars
        assert!(!is_stop_char('a'));
        assert!(!is_stop_char('z'));
        assert!(!is_stop_char('A')); // latin A
        assert!(!is_stop_char('Z'));
        assert!(!is_stop_char('я'));
        assert!(!is_stop_char('А')); // cyrillic A
    }
}
