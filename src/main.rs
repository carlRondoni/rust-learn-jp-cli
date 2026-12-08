use rand::{self, seq::IndexedRandom};
use rust_learn_jp_cli::{kana::Script, score};
use std::{
    io::{self, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

fn main() {
    clearscreen::clear().unwrap();
    println!("Welcome to rust-learn-jp-cli");
    println!("select Hiragana (h) or Katakana (k)");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let Some(script) = Script::from_input(&input) else {
        println!("Invalid input");
        return;
    };
    println!(
        "{} selected. Press Ctrl+C and answer the current question to exit.",
        script.name()
    );
    let kana = script.table();

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .unwrap();

    let mut rng = rand::rng();

    let mut successes = 0;
    let mut errors = 0;
    let mut total = 0;

    while running.load(Ordering::SeqCst) {
        clearscreen::clear().unwrap();
        io::stdout().flush().unwrap();

        let kana_item = kana.choose(&mut rng).unwrap();

        println!("How do you read?");
        println!("{}", kana_item.character);

        let start = Instant::now();

        io::stdout().flush().unwrap();

        let mut input = String::new();
        if matches!(io::stdin().read_line(&mut input), Ok(0) | Err(_)) {
            break;
        }

        let elapsed = start.elapsed();

        total += 1;

        if kana_item.is_correct(&input) {
            println!("Correct!");
            successes += 1;
        } else {
            println!(
                "Incorrect. This character is written like '{}' and in romaji '{}'",
                kana_item.written,
                kana_item.romaji.join(", ")
            );
            errors += 1;
        }

        println!("\nTime taken: {} secs", elapsed.as_secs());
        thread::sleep(Duration::from_secs(4));
    }

    clearscreen::clear().unwrap();
    println!("\n===== RESULTS =====");
    println!("Total questions: {total}");
    println!("Successes: {successes}");
    println!("Errors: {errors}");

    let percent = score::percentage(successes, total);

    println!("Overall Knowledge: {:.2}%", percent);
}
