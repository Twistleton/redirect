# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build              # debug build
cargo build --release    # release build
cargo run -- --port=8080 --target=http://host:9090/ # run
cargo check              # fast type-check without linking
cargo clippy             # lint
cargo test               # run tests
```

## Architecture

Single-binary Axum HTTP server. Entry point is `src/main.rs`.

- **CLI**: `clap` with `derive` feature — `Args` struct parsed at startup; `--port` (default `8080`), `--target` (required, e.g. `http://host:9090/`)
- **Router**: Single `GET /` route that issues a `301 Permanent Redirect` to `--target`; the target URL is passed via Axum `State`. Listener bound to `0.0.0.0:<port>`.
- **Runtime**: `tokio` with `full` features
