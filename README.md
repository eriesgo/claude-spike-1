# hello-cli

A simple CLI that greets a user by name.

## Requirements

- Rust 1.94+

### Installing Rust

If `cargo` is not found, install Rust via `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then reload your shell (or run `source "$HOME/.cargo/env"`) so that `cargo` is on your PATH.

For more options, see https://www.rust-lang.org/tools/install

## Environment setup

Before running any `cargo` commands, make sure the Rust toolchain is on your PATH:

```bash
source "$HOME/.cargo/env"
```

You can add this to your shell profile (`~/.bashrc`, `~/.zshrc`, etc.) to avoid running it every session.

## Build

```bash
cargo build
```

## Run

```bash
cargo run -- <name>
```

Or run the compiled binary directly:

```bash
./target/debug/cli-hello <name>
```

### Example

```bash
$ cargo run -- Alice
Hello Alice
```

### Missing argument

```bash
$ cargo run
Usage: hello <name>
```

## Test

```bash
cargo test
```

## Docker

Build and run using Docker (no Rust installation required):

```bash
docker build -t cli-hello .
docker run --rm cli-hello <name>
```

### Example

```bash
$ docker run --rm cli-hello Alice
Hello Alice

$ docker run --rm cli-hello "John Francis"
Hello John Francis
```

## Project structure

```
.
├── src/
│   └── main.rs          # Entry point and unit tests
├── .claude/
│   └── skills/
│       ├── rustdoc/     # Doc comment conventions (RFC 1574)
│       ├── rust-style/  # Coding style guide
│       └── rust-analyzer-ssr/ # Structural search & replace
├── Cargo.toml           # Project manifest
├── Cargo.lock           # Locked dependencies
└── Dockerfile           # Multi-stage Docker build
```
