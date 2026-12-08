use super::Kana;
use std::{collections::HashSet, ops::RangeInclusive};

pub const BASE_READINGS: &str = "
    あ:a い:i う:u え:e お:o
    か:ka き:ki く:ku け:ke こ:ko
    さ:sa し:shi す:su せ:se そ:so
    た:ta ち:chi つ:tsu て:te と:to
    な:na に:ni ぬ:nu ね:ne の:no
    は:ha ひ:hi ふ:hu,fu へ:he ほ:ho
    ま:ma み:mi む:mu め:me も:mo
    や:ya ゆ:yu よ:yo
    ら:ra り:ri る:ru れ:re ろ:ro
    わ:wa を:o ん:n
    が:ga ぎ:gi ぐ:gu げ:ge ご:go
    ざ:za じ:ji ず:zu ぜ:ze ぞ:zo
    だ:da ぢ:ji づ:zu で:de ど:do
    ば:ba び:bi ぶ:bu べ:be ぼ:bo
    ぱ:pa ぴ:pi ぷ:pu ぺ:pe ぽ:po
";

const COMBINATION_HEADS: &str = "きしちにひみりぎじぢびぴ";
const COMBINATION_TAILS: &str = "ゃゅょ";

pub fn to_katakana(hiragana: &str) -> String {
    hiragana
        .chars()
        .map(|c| char::from_u32(c as u32 + 0x60).unwrap())
        .collect()
}

pub fn find<'a>(table: &'a [Kana], character: &str) -> &'a Kana {
    table
        .iter()
        .find(|k| k.character == character)
        .unwrap_or_else(|| panic!("missing {character}"))
}

pub fn check_characters(table: &[Kana], letters: RangeInclusive<char>) {
    let mut seen = HashSet::new();
    for kana in table {
        assert!(seen.insert(kana.character), "repeated {}", kana.character);
        assert!(
            kana.character.chars().all(|c| letters.contains(&c)),
            "unexpected code point in {}",
            kana.character
        );
    }
}

pub fn check_format(table: &[Kana]) {
    let mut seen = HashSet::new();
    for kana in table {
        assert!(!kana.romaji.is_empty(), "no reading: {}", kana.character);
        for value in kana.romaji.iter().chain([&kana.written]) {
            assert!(
                !value.is_empty() && value.chars().all(|c| c.is_ascii_lowercase()),
                "bad value {value:?} in {}",
                kana.character
            );
        }
        assert!(seen.insert(kana.written), "repeated {}", kana.written);
    }
}

pub fn check_base_readings(table: &[Kana], script: fn(&str) -> String) {
    for pair in BASE_READINGS.split_whitespace() {
        let (character, readings) = pair.split_once(':').unwrap();
        let character = script(character);
        let kana = find(table, &character);
        assert_eq!(kana.romaji.join(","), readings, "{character}");
    }
}

pub fn check_combinations(table: &[Kana], script: fn(&str) -> String) {
    for head in COMBINATION_HEADS.chars() {
        for tail in COMBINATION_TAILS.chars() {
            find(table, &script(&format!("{head}{tail}")));
        }
    }
}

pub fn check_ja_ju_jo(table: &[Kana], script: fn(&str) -> String) {
    for head in ["じ", "ぢ"] {
        for (tail, vowel) in [("ゃ", "a"), ("ゅ", "u"), ("ょ", "o")] {
            let character = script(&format!("{head}{tail}"));
            let kana = find(table, &character);
            assert!(kana.is_correct(&format!("j{vowel}")), "{character}");
            assert!(kana.is_correct(&format!("jy{vowel}")), "{character}");
        }
    }
}
