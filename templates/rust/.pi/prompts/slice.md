---
description: Implement a Rust vertical slice obeying F1-F11 and just gate
argument-hint: <slice-id or goal>
---

Implement the Rust slice `$ARGUMENTS` following `~/.pi/agent/repos/architecture/profiles/RUST.md`:

1. Read `spec/` and confirm EARS requirements, invariants, and IDs.
2. Keep domain logic `#![no_std]` and `wasm32v1-none`-clean (F1.1); define ports as `trait`s (F6.1) and wire adapters in `crates/entry/`.
3. Add `proptest` / `Stateright` tests annotated with `/// covers: <ID>` (F7.5, F8.1, F8.7).
4. Run `just check` and `just gate` until completely green.
