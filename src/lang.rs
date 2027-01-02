use std::fmt;
use std::str::FromStr;

use crate::error::ParseError;

/// Generates the [`Lang`] enum and its lookup functions from a single list of languages.
macro_rules! define_langs {
    ($($variant:ident = $number:literal, $code:literal, $name:literal, $eng_name:literal;)+) => {
        /// Represents a language following [ISO 639-3](https://en.wikipedia.org/wiki/ISO_639-3) standard.
        #[cfg_attr(feature = "enum-map", derive(::enum_map::Enum))]
        #[cfg_attr(feature = "arbitrary", derive(::arbitrary::Arbitrary))]
        #[cfg_attr(
            feature = "serde",
            derive(::serde::Serialize, ::serde::Deserialize),
            serde(rename_all = "lowercase")
        )]
        #[derive(PartialEq, Eq, Debug, Hash, Clone, Copy)]
        pub enum Lang {
            $(
                #[doc = concat!(" ", $name, " (", $eng_name, ")")]
                $variant = $number,
            )+
        }

        const VALUES: &[Lang] = &[$(Lang::$variant),+];

        fn lang_from_code<S: Into<String>>(code: S) -> Option<Lang> {
            match code.into().to_lowercase().as_ref() {
                $($code => Some(Lang::$variant),)+
                _ => None,
            }
        }

        fn lang_to_code(lang: Lang) -> &'static str {
            match lang { $(Lang::$variant => $code,)+ }
        }

        fn lang_to_name(lang: Lang) -> &'static str {
            match lang { $(Lang::$variant => $name,)+ }
        }

        fn lang_to_eng_name(lang: Lang) -> &'static str {
            match lang { $(Lang::$variant => $eng_name,)+ }
        }
    };
}

// Columns: enum variant and its number, ISO 639-3 code, native name, English name.
//
// The numbers are public (`lang as usize`), so never change them.
// Append new languages to the end with the next number.
//
// To support a new language also update:
// * `src/scripts/lang_mapping.rs`
// * `src/trigrams/profiles.rs`, if other languages use the same script
// * `src/alphabets/`, if the script is Latin or Cyrillic
// * `tests/examples.json` and `SUPPORTED_LANGUAGES.md`
// * the number of languages in `README.md` and in `test_all` below
define_langs! {
    Epo = 0, "epo", "Esperanto", "Esperanto";
    Eng = 1, "eng", "English", "English";
    Rus = 2, "rus", "Русский", "Russian";
    Cmn = 3, "cmn", "普通话", "Mandarin";
    Spa = 4, "spa", "Español", "Spanish";
    Por = 5, "por", "Português", "Portuguese";
    Ita = 6, "ita", "Italiano", "Italian";
    Ben = 7, "ben", "বাংলা", "Bengali";
    Fra = 8, "fra", "Français", "French";
    Deu = 9, "deu", "Deutsch", "German";
    Ukr = 10, "ukr", "Українська", "Ukrainian";
    Kat = 11, "kat", "ქართული", "Georgian";
    Ara = 12, "ara", "العربية", "Arabic";
    Hin = 13, "hin", "हिन्दी", "Hindi";
    Jpn = 14, "jpn", "日本語", "Japanese";
    Heb = 15, "heb", "עברית", "Hebrew";
    Yid = 16, "yid", "ייִדיש", "Yiddish";
    Pol = 17, "pol", "Polski", "Polish";
    Amh = 18, "amh", "አማርኛ", "Amharic";
    Jav = 19, "jav", "Basa Jawa", "Javanese";
    Kor = 20, "kor", "한국어", "Korean";
    Nob = 21, "nob", "Bokmål", "Bokmal";
    Dan = 22, "dan", "Dansk", "Danish";
    Swe = 23, "swe", "Svenska", "Swedish";
    Fin = 24, "fin", "Suomi", "Finnish";
    Tur = 25, "tur", "Türkçe", "Turkish";
    Nld = 26, "nld", "Nederlands", "Dutch";
    Hun = 27, "hun", "Magyar", "Hungarian";
    Ces = 28, "ces", "Čeština", "Czech";
    Ell = 29, "ell", "Ελληνικά", "Greek";
    Bul = 30, "bul", "Български", "Bulgarian";
    Bel = 31, "bel", "Беларуская", "Belarusian";
    Mar = 32, "mar", "मराठी", "Marathi";
    Kan = 33, "kan", "ಕನ್ನಡ", "Kannada";
    Ron = 34, "ron", "Română", "Romanian";
    Slv = 35, "slv", "Slovenščina", "Slovene";
    Hrv = 36, "hrv", "Hrvatski", "Croatian";
    Srp = 37, "srp", "Српски", "Serbian";
    Mkd = 38, "mkd", "Македонски", "Macedonian";
    Lit = 39, "lit", "Lietuvių", "Lithuanian";
    Lav = 40, "lav", "Latviešu", "Latvian";
    Est = 41, "est", "Eesti", "Estonian";
    Tam = 42, "tam", "தமிழ்", "Tamil";
    Vie = 43, "vie", "Tiếng Việt", "Vietnamese";
    Urd = 44, "urd", "اُردُو", "Urdu";
    Tha = 45, "tha", "ภาษาไทย", "Thai";
    Guj = 46, "guj", "ગુજરાતી", "Gujarati";
    Uzb = 47, "uzb", "Oʻzbekcha", "Uzbek";
    Pan = 48, "pan", "ਪੰਜਾਬੀ", "Punjabi";
    Aze = 49, "aze", "Azərbaycanca", "Azerbaijani";
    Ind = 50, "ind", "Bahasa Indonesia", "Indonesian";
    Tel = 51, "tel", "తెలుగు", "Telugu";
    Pes = 52, "pes", "فارسی", "Persian";
    Mal = 53, "mal", "മലയാളം", "Malayalam";
    Ori = 54, "ori", "ଓଡ଼ିଆ", "Oriya";
    Mya = 55, "mya", "မြန်မာစာ", "Burmese";
    Nep = 56, "nep", "नेपाली", "Nepali";
    Sin = 57, "sin", "සිංහල", "Sinhalese";
    Khm = 58, "khm", "ភាសាខ្មែរ", "Khmer";
    Tuk = 59, "tuk", "Türkmençe", "Turkmen";
    Aka = 60, "aka", "Akan", "Akan";
    Zul = 61, "zul", "IsiZulu", "Zulu";
    Sna = 62, "sna", "ChiShona", "Shona";
    Afr = 63, "afr", "Afrikaans", "Afrikaans";
    Lat = 64, "lat", "Lingua Latina", "Latin";
    Slk = 65, "slk", "Slovenčina", "Slovak";
    Cat = 66, "cat", "Català", "Catalan";
    Tgl = 67, "tgl", "Tagalog", "Tagalog";
    Hye = 68, "hye", "Հայերեն", "Armenian";
    Cym = 69, "cym", "Cymraeg", "Welsh";
}

impl Lang {
    /// Get enum by ISO 639-3 code as a string.
    ///
    /// # Example
    /// ```
    /// use whatlang::Lang;
    /// assert_eq!(Lang::from_code("ukr"), Some(Lang::Ukr));
    /// ```
    pub fn from_code<S: Into<String>>(code: S) -> Option<Lang> {
        lang_from_code(code)
    }

    /// Convert enum into ISO 639-3 code as a string.
    ///
    /// # Example
    /// ```
    /// use whatlang::Lang;
    /// assert_eq!(Lang::Ukr.code(), "ukr");
    /// ```
    pub fn code(&self) -> &'static str {
        lang_to_code(*self)
    }

    /// Get a language name in the language itself.
    ///
    /// # Example
    /// ```
    /// use whatlang::Lang;
    /// assert_eq!(Lang::Ukr.name(), "Українська");
    /// ```
    pub fn name(self) -> &'static str {
        lang_to_name(self)
    }

    /// Get a human readable name of the language in English.
    ///
    /// # Example
    /// ```
    /// use whatlang::Lang;
    /// assert_eq!(Lang::Deu.eng_name(), "German");
    /// ```
    pub fn eng_name(self) -> &'static str {
        lang_to_eng_name(self)
    }

    /// Get all existing languages.
    ///
    /// # Example
    /// ```
    /// use whatlang::Lang;
    /// for lang in Lang::all() {
    ///     println!("{}", lang);
    /// }
    /// ```
    pub const fn all() -> &'static [Lang] {
        VALUES
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl FromStr for Lang {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Lang::from_code(s).ok_or_else(|| ParseError::Lang(s.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_code() {
        assert_eq!(Lang::from_code("rus".to_string()), Some(Lang::Rus));
        assert_eq!(Lang::from_code("ukr"), Some(Lang::Ukr));
        assert_eq!(Lang::from_code("ENG"), Some(Lang::Eng));
        assert_eq!(Lang::from_code("oops"), None);
    }

    #[test]
    fn test_code() {
        assert_eq!(Lang::Spa.code(), "spa");
    }

    // `serde` derives its representation from the variant name, so the name must match the code.
    #[test]
    fn test_code_matches_variant_name() {
        for lang in Lang::all() {
            assert_eq!(format!("{lang:?}").to_lowercase(), lang.code());
        }
    }

    #[test]
    fn test_name() {
        assert_eq!(Lang::Rus.name(), "Русский");
        assert_eq!(Lang::Spa.name(), "Español");
        assert_eq!(Lang::Epo.name(), "Esperanto");
    }

    #[test]
    fn test_eng_name() {
        assert_eq!(Lang::Spa.eng_name(), "Spanish");
        assert_eq!(Lang::Epo.eng_name(), "Esperanto");
        assert_eq!(Lang::Rus.eng_name(), "Russian");
    }

    #[test]
    fn test_all() {
        assert_eq!(Lang::all().len(), 70);
        let all = Lang::all();
        assert!(all.contains(&Lang::Ukr));
        assert!(all.contains(&Lang::Swe));
    }

    // `alphabets::common` uses `lang as usize` as an index.
    #[test]
    fn test_numbers_match_order() {
        for (index, &lang) in Lang::all().iter().enumerate() {
            assert_eq!(lang as usize, index);
        }
    }

    #[test]
    fn test_from_str() {
        for &lang in Lang::all() {
            let s = lang.code();
            assert_eq!(s.parse::<Lang>().unwrap(), lang);
            assert_eq!(s.to_lowercase().parse::<Lang>().unwrap(), lang);
            assert_eq!(s.to_uppercase().parse::<Lang>().unwrap(), lang);
        }

        let result = "xyz".parse::<Lang>();
        assert!(matches!(result, Err(ParseError::Lang(_))));
    }

    #[test]
    fn test_lang_display() {
        assert_eq!(Lang::Epo.to_string(), "Esperanto");
        assert_eq!(Lang::Ukr.to_string(), "Українська");
        assert_eq!(Lang::Deu.to_string(), "Deutsch");
        assert_eq!(Lang::Eng.to_string(), "English");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_serialize_and_deserialize() {
        let langs = vec![Lang::Epo, Lang::Ukr, Lang::Spa];
        let json_langs = serde_json::to_string(&langs).unwrap();
        assert_eq!(json_langs, r#"["epo","ukr","spa"]"#);
        let parsed_langs: Vec<Lang> = serde_json::from_str(&json_langs).unwrap();
        assert_eq!(parsed_langs, langs);
    }
}
