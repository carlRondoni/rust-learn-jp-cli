#[derive(Debug, Clone)]
pub struct Kana {
    pub romaji: Vec<&'static str>,
    pub written: &'static str,
    pub character: &'static str,
}

impl Kana {
    pub fn new<I>(romaji: I, written: &'static str, character: &'static str) -> Self
    where
        I: IntoIterator<Item = &'static str>,
    {
        Self {
            romaji: romaji.into_iter().collect(),
            written,
            character,
        }
    }

    pub fn is_correct(&self, input: &str) -> bool {
        let input = input.trim().to_lowercase();
        self.romaji.iter().any(|r| *r == input) || input == self.written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wo() -> Kana {
        Kana::new(["o"], "wo", "を")
    }

    #[test]
    fn accepts_reading_and_typed_spelling() {
        assert!(wo().is_correct("o"));
        assert!(wo().is_correct("wo"));
    }

    #[test]
    fn ignores_case_and_surrounding_whitespace() {
        assert!(wo().is_correct(" WO\n"));
    }

    #[test]
    fn rejects_other_input() {
        assert!(!wo().is_correct("wa"));
        assert!(!wo().is_correct(""));
    }
}
