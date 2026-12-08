use crate::{
    input::{Event, Input},
    kana::{
        Script,
        session::{Mode, Session},
    },
};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

pub fn start() {
    clearscreen::clear().unwrap();
    println!("select Hiragana (h) or Katakana (k)");
    let Some(script) = Script::from_input(&read_choice()) else {
        println!("Invalid input");
        return;
    };

    println!("select Endless (e) or Full (f)");
    let Some(mode) = Mode::from_input(&read_choice()) else {
        println!("Invalid input");
        return;
    };

    println!("{} {} selected.", script.name(), mode.name());

    let mut session = Session::new(mode, script.table());
    play(&mut session, mode, &mut Input::listen());
    show_results(&session, mode);
}

fn read_choice() -> String {
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();
    choice
}

fn play(session: &mut Session, mode: Mode, input: &mut Input) {
    while let Some(kana) = session.next_kana() {
        clearscreen::clear().unwrap();
        println!("Press Ctrl+C to exit.\n");
        if mode == Mode::Full {
            println!("Kana {}/{}", session.answered() + 1, session.size());
        }
        println!("How do you read?");
        println!("{}", kana.character);
        io::stdout().flush().unwrap();

        let start = Instant::now();

        let Event::Line(answer) = input.next_event() else {
            break;
        };

        let elapsed = start.elapsed();

        if session.answer(&kana, &answer) {
            println!("Correct!");
        } else {
            println!(
                "Incorrect. This character is written like '{}' and in romaji '{}'",
                kana.written,
                kana.romaji.join(", ")
            );
        }

        println!("\nTime taken: {} secs", elapsed.as_secs());
        if input.pause(Duration::from_secs(4)) {
            break;
        }
    }
}

fn show_results(session: &Session, mode: Mode) {
    clearscreen::clear().unwrap();
    println!("\n===== RESULTS =====");
    match mode {
        Mode::Endless => println!("Total questions: {}", session.answered()),
        Mode::Full => println!("Answered: {}/{}", session.answered(), session.size()),
    }
    println!("Successes: {}", session.successes());
    println!("Errors: {}", session.errors());
    println!("Overall Knowledge: {:.2}%", session.percentage());
}
