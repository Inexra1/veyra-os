# Contributing to Veyra OS

Thanks for taking an interest in Veyra.

## Current project status

Veyra is an early-stage project. Its first priority is a reliable Debian-based foundation and a small, maintainable Rust workspace. It is not yet suitable for installation as a daily-use operating system.

## Before making changes

1. Read `README.md` and `docs/ARCHITECTURE.md`.
2. Keep changes focused and explain their purpose.
3. Prefer the Rust standard library unless a dependency provides a clear benefit.
4. Avoid adding background services without documenting why they are needed.
5. Do not commit passwords, private keys, access tokens or personal data.

## Rust checks

Run these from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

## Hardware and safety

Test desktop/session changes in a virtual machine or a non-critical test installation first. Never ask contributors to run unreviewed partitioning or formatting commands. Back up important files before operating-system experiments.

## Reporting issues

Include the affected component, steps to reproduce, expected behaviour, actual behaviour and relevant logs. Remove private information from logs before sharing them.
