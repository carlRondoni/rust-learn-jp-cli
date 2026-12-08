use super::Kana;
use crate::score;
use rand::seq::{IndexedRandom, SliceRandom};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Endless,
    Full,
}

impl Mode {
    pub fn from_input(input: &str) -> Option<Self> {
        match input.trim().to_lowercase().as_str() {
            "e" => Some(Self::Endless),
            "f" => Some(Self::Full),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Endless => "Endless",
            Self::Full => "Full",
        }
    }
}

pub struct Session {
    mode: Mode,
    kana: Vec<Kana>,
    answered: u32,
    successes: u32,
}

impl Session {
    pub fn new(mode: Mode, mut kana: Vec<Kana>) -> Self {
        if mode == Mode::Full {
            kana.shuffle(&mut rand::rng());
        }
        Self {
            mode,
            kana,
            answered: 0,
            successes: 0,
        }
    }

    /// The kana to ask now, or `None` once a full session is complete.
    pub fn next_kana(&self) -> Option<Kana> {
        match self.mode {
            Mode::Endless => self.kana.choose(&mut rand::rng()).cloned(),
            Mode::Full => self.kana.get(self.answered as usize).cloned(),
        }
    }

    pub fn answer(&mut self, kana: &Kana, input: &str) -> bool {
        let correct = kana.is_correct(input);
        self.answered += 1;
        self.successes += u32::from(correct);
        correct
    }

    pub fn size(&self) -> u32 {
        self.kana.len() as u32
    }

    pub fn answered(&self) -> u32 {
        self.answered
    }

    pub fn successes(&self) -> u32 {
        self.successes
    }

    pub fn errors(&self) -> u32 {
        self.answered - self.successes
    }

    /// A full session is scored over the whole table, an endless one over what was answered.
    pub fn percentage(&self) -> f64 {
        let total = match self.mode {
            Mode::Endless => self.answered,
            Mode::Full => self.size(),
        };
        score::percentage(self.successes, total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<Kana> {
        vec![
            Kana::new(["a"], "a", "あ"),
            Kana::new(["i"], "i", "い"),
            Kana::new(["u"], "u", "う"),
            Kana::new(["e"], "e", "え"),
        ]
    }

    #[test]
    fn selects_mode_from_input() {
        assert_eq!(Mode::from_input("e\n"), Some(Mode::Endless));
        assert_eq!(Mode::from_input(" F "), Some(Mode::Full));
        assert_eq!(Mode::from_input("x"), None);
    }

    #[test]
    fn full_asks_every_kana_once_and_ends() {
        let mut session = Session::new(Mode::Full, table());
        let mut asked = Vec::new();
        while let Some(kana) = session.next_kana() {
            asked.push(kana.character);
            session.answer(&kana, "wrong");
        }

        asked.sort_unstable();
        assert_eq!(asked, ["あ", "い", "う", "え"]);
        assert_eq!(session.errors(), 4);
    }

    #[test]
    fn endless_does_not_end() {
        let mut session = Session::new(Mode::Endless, table());
        for _ in 0..20 {
            let kana = session.next_kana().unwrap();
            session.answer(&kana, kana.written);
        }
        assert!(session.next_kana().is_some());
        assert_eq!(session.successes(), 20);
    }

    #[test]
    fn counts_successes_and_errors() {
        let mut session = Session::new(Mode::Endless, table());
        let kana = Kana::new(["a"], "a", "あ");

        assert!(session.answer(&kana, "a"));
        assert!(!session.answer(&kana, "i"));
        assert_eq!(session.answered(), 2);
        assert_eq!(session.successes(), 1);
        assert_eq!(session.errors(), 1);
    }

    #[test]
    fn full_is_scored_over_the_whole_table() {
        let mut full = Session::new(Mode::Full, table());
        let mut endless = Session::new(Mode::Endless, table());
        for session in [&mut full, &mut endless] {
            let kana = session.next_kana().unwrap();
            session.answer(&kana, kana.written);
        }

        assert_eq!(full.percentage(), 25.0);
        assert_eq!(endless.percentage(), 100.0);
    }
}
