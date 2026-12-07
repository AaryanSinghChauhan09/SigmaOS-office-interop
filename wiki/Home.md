# SigmaOS-office-interop Wiki

## Overview
`SigmaOS-office-interop` provides zero-copy-inspired, offline format detection and conversion across `Markdown`, `Html`, `PlainText`, `Csv`, and `Tsv` for SigmaOS office and web suites.

## Build & Test (AAA)
```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```
