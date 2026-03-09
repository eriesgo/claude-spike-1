# hello-cli

A simple CLI that greets a user by name.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (1.94+)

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
./target/debug/claude-spike-1 <name>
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

## Project structure

```
.
├── src/
│   └── main.rs   # Entry point
├── Cargo.toml    # Project manifest
└── Cargo.lock    # Locked dependencies
```
