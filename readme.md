# Train Japanese CLI

A terminal quiz to practice Japanese. Currently hiragana and katakana, with more modes planned.

## Requirements

- [Rust](https://www.rust-lang.org/) 1.85 or newer

## Usage

```bash
cargo run
```

To install it and run it from any folder:

```bash
make install
```

## How to play

1. Choose Hiragana (`h`) or Katakana (`k`) and press Enter.
2. Type how the character on screen is read and press Enter.
3. You see whether it was correct and how long you took. The next question appears after 4 seconds.

```text
How do you read?
を
o
Correct!

Time taken: 2 secs
```

Both the reading and the way it is typed on a keyboard are accepted. For example, `o` and `wo` are valid for を.

### Exit

- **Ctrl+C**, then answer the current question to see your results.
- **Ctrl+D** on an empty line shows your results right away, without counting the current question.

## Features

- Select from Hiragana and Katakana in endless mode.
- Includes basic, dakuten, handakuten and combinations.
- Answer with the reading (romaji) or the keyboard spelling.
- Results at the end: total questions, successes, errors and percentage.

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
- endless mode and full mode.
- train writing verbs tense and negation.

## License

[MIT](LICENSE)
