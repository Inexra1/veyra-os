# Development guide

Veyra development is intended to happen on Debian x86_64.

## First Rust milestone

Install the Rust toolchain using the official Rust installation instructions, then from the repository root run:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets
cargo build --workspace
cargo run -p veyra-info
```

The first program is deliberately small and uses only the Rust standard library. This keeps the first build light and avoids downloading a large GUI dependency tree before the development environment is ready.

## Planned next milestones

1. Build and run the initial Rust workspace.
2. Add automated checks with GitHub Actions.
3. Add a minimal labwc session configuration.
4. Prototype a small Rust desktop panel.
5. Add graphical applications selectively.
6. Package Veyra components as Debian packages.
7. Create a reproducible live ISO build.

Never run disk partitioning or formatting commands copied from an unreviewed guide. Back up important data before any operating-system installation.
