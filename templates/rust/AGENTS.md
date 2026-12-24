# Rust Project Agent Instructions

- **Tier:** 1 (single-process app; adjust to 0 or 2 as the project evolves).
- **Standard:** `~/.pi/agent/repos/architecture/{ARCHITECTURE,SPEC}.md` and `profiles/RUST.md`.
- **Commands:** `just check` (clippy + `wasm32v1-none` + checks), `just check-list` (print exact enforced rules), `just gate` (full tests + `cargo deny`), `just ambient` (sync `clippy.toml`).
- **Traceability:** Annotate tests with `/// covers: <ID>`.
