# rust-cli-toolbox

Small, dependency-free command-line helpers written in Rust.

## Requirements

- Rust 1.70 or newer

## Build and test

```sh
cargo build --release
cargo test
```

## Usage

```sh
cargo run -- slug "Hello, Rust World!"
cargo run -- count "Rust makes systems programming fun"
cargo run -- hex "hello"
cargo run -- unhex 68656c6c6f
```

The `slug` command lowercases ASCII letters, removes punctuation, and joins words with hyphens. `count` reports whitespace-delimited words, Unicode scalar values, and UTF-8 bytes. `hex` and `unhex` convert UTF-8 text to and from hexadecimal.

## License

MIT. See [LICENSE](LICENSE).
