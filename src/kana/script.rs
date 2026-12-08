use super::{Kana, hiragana::hiragana, katakana::katakana};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Hiragana,
    Katakana,
}

impl Script {
    pub fn from_input(input: &str) -> Option<Self> {
        match input.trim().to_lowercase().as_str() {
            "h" => Some(Self::Hiragana),
            "k" => Some(Self::Katakana),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Hiragana => "Hiragana",
            Self::Katakana => "Katakana",
        }
    }

    pub fn table(self) -> Vec<Kana> {
        match self {
            Self::Hiragana => hiragana(),
            Self::Katakana => katakana(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_script_from_input() {
        assert_eq!(Script::from_input("h\n"), Some(Script::Hiragana));
        assert_eq!(Script::from_input("H"), Some(Script::Hiragana));
        assert_eq!(Script::from_input("K"), Some(Script::Katakana));
        assert_eq!(Script::from_input(" k "), Some(Script::Katakana));
    }

    #[test]
    fn rejects_unknown_input() {
        assert_eq!(Script::from_input(""), None);
        assert_eq!(Script::from_input("x"), None);
        assert_eq!(Script::from_input("hk"), None);
    }

    #[test]
    fn each_script_returns_its_own_table() {
        assert_eq!(Script::Hiragana.table()[0].character, "あ");
        assert_eq!(Script::Katakana.table()[0].character, "ア");
    }
}
