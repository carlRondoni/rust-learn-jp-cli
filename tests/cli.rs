use std::{
    io::Write,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn run(input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rust-learn-jp-cli"))
        .env("TERM", "xterm")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            child.kill().unwrap();
            panic!("the program did not exit");
        }
        thread::sleep(Duration::from_millis(20));
    }

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn end_of_input_shows_results_without_counting_the_question() {
    let output = run("h\n");
    assert!(output.contains("Hiragana selected"));
    assert!(output.contains("Total questions: 0"));
}

#[test]
fn invalid_selection_exits() {
    let output = run("x\n");
    assert!(output.contains("Invalid input"));
    assert!(!output.contains("How do you read?"));
}
