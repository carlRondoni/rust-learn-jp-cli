pub mod hiragana;
pub mod kana_mode;
mod kana_struct;
pub mod katakana;
mod script;
mod session;

#[cfg(test)]
mod test_utils;

pub use kana_struct::Kana;
pub use script::Script;

#[cfg(test)]
mod tests {
    use super::{hiragana::hiragana, katakana::katakana, test_utils};

    #[test]
    fn every_hiragana_has_a_matching_katakana() {
        let katakana = katakana();
        for hira in hiragana() {
            let character = test_utils::to_katakana(hira.character);
            let kata = test_utils::find(&katakana, &character);
            assert_eq!(hira.romaji, kata.romaji, "{character}");
            assert_eq!(hira.written, kata.written, "{character}");
        }
    }
}
