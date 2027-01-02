use std::cell::{Ref, RefCell};
use std::ops::Deref;

#[derive(Debug)]
pub struct LowercaseText {
    inner: String,
}

impl LowercaseText {
    pub fn new(original_text: &str) -> Self {
        let inner = to_lowercase(original_text);
        Self { inner }
    }
}

/// The same as `str::to_lowercase`, but usually faster if the text has non-ASCII characters.
///
/// The standard library is fast only until the first non-ASCII character. The rest of the text is converted
/// character by character, even though most characters are lowercase already or don't have a lowercase at all.
///
/// So we search only for the characters that change, and copy everything between them as it is.
fn to_lowercase(text: &str) -> String {
    // Skip ASCII at the beginning. It is much faster to check it in chunks than character by character.
    const CHUNK_SIZE: usize = 64;
    let chunks = text.as_bytes().chunks(CHUNK_SIZE);
    let start = CHUNK_SIZE * chunks.take_while(|chunk| chunk.is_ascii()).count();
    if start >= text.len() {
        // The whole text is ASCII.
        return text.to_ascii_lowercase();
    }

    let mut lowercase = String::with_capacity(text.len());
    // Everything before this position is already in `lowercase`.
    let mut copied = 0;

    for (i, ch) in text[start..].char_indices() {
        // ASCII letters are converted at the end, all at once.
        if ch.is_ascii() {
            continue;
        }
        let lowercase_ch = char_to_lowercase(ch);
        if lowercase_ch == ch {
            continue;
        }
        // The lowercase of `Σ` depends on its position in the word, so leave the text to the standard library.
        // This is rare: Greek texts don't get here, because their script has only one language.
        if ch == 'Σ' {
            drop(lowercase); // free the memory before the standard library allocates the same amount
            return text.to_lowercase();
        }
        let position = start + i;
        lowercase.push_str(&text[copied..position]);
        if ch == 'İ' {
            // The only character that becomes two: `i` and a separate dot above it.
            lowercase.push_str("i\u{307}");
        } else {
            lowercase.push(lowercase_ch);
        }
        copied = position + ch.len_utf8();
    }

    lowercase.push_str(&text[copied..]);
    lowercase.make_ascii_lowercase();
    lowercase
}

/// Returns the lowercase of a non-ASCII character. `İ` is not supported, see `to_lowercase`.
///
/// The standard library has to search for most characters in a table, so the frequent ones have shortcuts here.
fn char_to_lowercase(ch: char) -> char {
    let lowercase = match ch {
        // Already lowercase
        'ß'..='ÿ' | 'а'..='џ' => return ch,
        // No lowercase: Latin-1 symbols; Hebrew, Arabic, Hindi and their neighbours; punctuation
        '\u{0080}'..='\u{00BF}' | '\u{0590}'..='\u{0FFF}' | '\u{2000}'..='\u{206F}' => return ch,
        'À'..='Ö' | 'Ø'..='Þ' | 'А'..='Я' => ch as u32 + 32,
        // Pairs like `Ā` and `ā`: the code of the uppercase letter is even, the lowercase one is the next
        'Ā'..='ķ' | 'Ŋ'..='ŷ' | 'Ạ'..='ỿ' => ch as u32 | 1,
        // Pairs like `Ł` and `ł`: here the code of the uppercase letter is odd
        'Ĺ'..='ň' | 'Ź'..='ž' => (ch as u32 + 1) & !1,
        _ => return ch.to_lowercase().next().unwrap_or(ch),
    };
    char::from_u32(lowercase).unwrap_or(ch)
}

impl Deref for LowercaseText {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

#[derive(Debug)]
pub struct Text<'a> {
    original: &'a str,
    lowercase: RefCell<Option<LowercaseText>>,
}

impl<'a> Text<'a> {
    pub fn new(original_text: &'a str) -> Self {
        Self {
            original: original_text,
            lowercase: RefCell::new(None),
        }
    }

    pub fn lowercase(&self) -> Ref<'_, LowercaseText> {
        if self.lowercase.borrow().is_none() {
            let lowercase_text = LowercaseText::new(self.original);
            self.lowercase.replace(Some(lowercase_text));
        }

        let ref_opt_lowercase = self.lowercase.borrow();
        Ref::map(ref_opt_lowercase, |r| r.as_ref().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text() {
        let text = Text::new("Hello THERE");
        assert_eq!(text.lowercase().deref().deref(), "hello there");
    }

    #[test]
    fn test_to_lowercase_is_the_same_as_std() {
        for text in [
            "",
            "Hello",
            "ÉÉcole à PARIS É",
            "ЩО, Їжак і Ёлка? ДА",
            "Łódź, ŻÓŁĆ, Đỗ Thị MỸ",
            "اللغة ABC हिन्दी",
            // `Σ` at the end of a word is `ς`, otherwise `σ`
            "É ΣΑΣ ΣΑΣ.",
            "İyi günler, İSTANBUL! Işık İ",
            // The lowercase has a different number of bytes
            "ȺȾ ẞ \u{212A}\u{212B}",
            "😀 Ok 👍",
        ] {
            assert_eq!(to_lowercase(text), text.to_lowercase());

            // ASCII at the beginning is skipped in chunks of 64 bytes.
            for length in [63, 64, 65, 128] {
                let text = "A".repeat(length) + text;
                assert_eq!(to_lowercase(&text), text.to_lowercase());
            }
        }

        for ch in '\0'..=char::MAX {
            let text = ch.to_string();
            assert_eq!(to_lowercase(&text), text.to_lowercase(), "{ch:?}");
        }
    }

    #[test]
    fn test_to_lowercase_with_random_texts() {
        // `İ`, the first and the last characters of the shortcuts, their neighbours, and letters with a lowercase
        // of another length. Without this list, they would be very rare in random texts.
        let special: Vec<char> = "İıÀÖ×ØÞßÿĀķĸĹňŉŊŷŸŹžſẠỿἀЏАЯаџѠȺẞ\u{212A}".chars().collect();

        // Short texts, because one `Σ` is enough to leave the whole text to the standard library.
        arbtest::builder().max_size(1000).run(|u| {
            let mut text = "A".repeat(u.int_in_range(0..=200)?);
            while !u.is_empty() {
                text.push(match u.int_in_range(0..=3)? {
                    0 => char::from(u.int_in_range(b' '..=b'~')?),
                    1 => *u.choose(&special)?,
                    2 => char::from_u32(u.int_in_range(0x80..=0x2FFF)?).unwrap(),
                    _ => u.arbitrary()?,
                });
            }
            assert_eq!(to_lowercase(&text), text.to_lowercase());
            Ok(())
        });
    }
}
