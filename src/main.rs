use rust_learn_jp_cli::kana::kana_mode;
use std::io;

fn main() {
    clearscreen::clear().unwrap();
    println!("Welcome to rust-learn-jp-cli");
    println!("Please select mode: k (train kana)");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    if input.trim().to_lowercase() != "k" {
        println!("Invalid input");
        return;
    }

    kana_mode::start();
}
