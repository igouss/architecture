# Rust Project Agent Instructions

This repository follows the **Multi-Language Architecture Standard (Rust profile)**.

- **Architecture reference**: `~/.pi/agent/repos/architecture/{FOUNDATIONS,ARCHITECTURE,SPEC}.md` and
  `~/.pi/agent/repos/architecture/profiles/RUST.md`.
- **Domain purity (F1.1)**: Domain crates must stay `#![no_std]` and compile cleanly for `wasm32v1-none`.
- **Ambient authority (F5.3)**: Never bypass generated `clippy.toml` disallow lists; regenerate with `just ambient`.
- **Verification**: Run `just check` on every edit and `just gate` before finishing a slice.
- **Traceability (F7.5)**: Annotate tests with `/// covers: <SPEC_ID>`.
