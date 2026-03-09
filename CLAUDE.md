# cli-hello

A simple Rust CLI that greets users by name.

## Commands

- Build: `~/.cargo/bin/cargo build --release`
- Test: `~/.cargo/bin/cargo test`
- Run: `~/.cargo/bin/cargo run -- <name>`

> Note: `cargo` may not be on PATH — use the full path `~/.cargo/bin/cargo` or run `source "$HOME/.cargo/env"` first.

## Docker

- Multi-stage build: `rust:1.85-slim` (builder) → `debian:bookworm-slim` (runtime)
- Binary installed to `/usr/local/bin/cli-hello` in the runtime image
- Always include `Cargo.lock` in Docker builds
- Build: `docker build -t cli-hello .`
- Run: `docker run --rm cli-hello <name>`

## Rust Style

- Rust 2021 edition
- Use `unwrap_or_else` / `?` for error handling; avoid bare `unwrap()` unless infallible
- Document public items with RFC 1574 doc comments

## Testing

- All public functions must have unit tests
- Always cover edge cases: empty string, whitespace, multi-word names, special characters, unicode

## Skills

Detailed conventions are in `.claude/skills/`:
- `rustdoc` — doc comment best practices (RFC 1574)
- `rust-style` — coding style guide
- `rust-analyzer-ssr` — structural search & replace patterns
