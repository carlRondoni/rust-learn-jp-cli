# Train Japanese CLI

This is a CLI for training Japanese on your terminal.

## Requirements

- [Rust](https://www.rust-lang.org/) 1.85 or newer

## Usage

Install the latest release without cloning the repository:

```bash
cargo install --locked --git https://github.com/carlRondoni/rust-learn-jp-cli --tag v1.1.0
rust-learn-jp-cli
```

From a clone of the repository, run it with:

```bash
cargo run
```

Or install it to run it from any folder:

```bash
make install
```

## How to play

1. Choose the mode: train kana (`k`).
2. Choose Hiragana (`h`) or Katakana (`k`).
3. Choose Endless (`e`) or Full (`f`).
4. Type how the character on screen is read and press Enter.
5. You see whether it was correct and how long you took. The next question appears after 4 seconds.

Press Enter after each choice.

### Modes

- **Endless:** random kana until you exit. The score is over the questions you answered.
- **Full:** every kana of the chosen script, once each, in random order. The score is over the whole script, also if you exit early.

```text
How do you read?
を
o
Correct!

Time taken: 2 secs
```

Both the reading and the way it is typed on a keyboard are accepted. For example, `o` and `wo` are valid for を.

### Exit

Press **Ctrl+C** at any time, or **Ctrl+D** on an empty line, to see your results. An unanswered question does not count as answered.

## Features

- Select from Hiragana and Katakana, in endless or full mode.
- Includes basic, dakuten, handakuten and combinations.
- Answer with the reading (romaji) or the keyboard spelling.
- Results at the end: questions answered, successes, errors and percentage.

## Development

With `make` installed:

```bash
make run      # start the quiz
make test     # run the tests
make fmt      # format the code
make check    # check format, lint and test
make install  # install the binary
```

## Next Steps

- select between basic, dakuten, handakuten, combinations or all.
- train writing verbs tense and negation.

## License

[MIT](LICENSE)
