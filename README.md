# Architecture Standard

Lightweight, hill-climbable architecture guide for Rust, TypeScript, and Blood. Start at the lowest tier that fits; add mechanical checks only when reality demands them.

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — Tier 0 / 1 / 2 model, functional core, lints vs. heuristics, workflow
- [`ARCH-CHECK-MAPPING.md`](ARCH-CHECK-MAPPING.md) — Enforcement catalog mapping standard rules to `arch-check`, native compilers, and repo scripts
- [`SPEC.md`](SPEC.md) — Minimal product spec template & semantic ID conventions
- [`profiles/RUST.md`](profiles/RUST.md) · [`profiles/TYPESCRIPT.md`](profiles/TYPESCRIPT.md) · [`profiles/BLOOD.md`](profiles/BLOOD.md) — Per-language bindings
- `templates/{rust,typescript,blood}/` — Starter repos wired to [`igouss/arch-check`](https://github.com/igouss/arch-check)

Run `just check` at the repo root to verify templates, or `arch-check list` in any repo to inspect active lints.
