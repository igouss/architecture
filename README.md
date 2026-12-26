# Architecture Standard (Rust · TypeScript · Blood)

A lightweight, **hill-climbable** architecture standard for AI agents and humans. Start at the lowest tier that fits your project; tighten rules by adding a real checker + negative fixture only when reality demands it.

## Documents

| Document | Purpose |
| --- | --- |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Tier 0 / 1 / 2 model, functional core shape, enforced vs. opt-in rules, workflow |
| [`SPEC.md`](SPEC.md) | Minimal product spec template + worked example |
| [`profiles/RUST.md`](profiles/RUST.md) | Rust toolchain, manifests, compiler/clippy flags |
| [`profiles/TYPESCRIPT.md`](profiles/TYPESCRIPT.md) | TypeScript + Effect 4.x / Effect UI toolchain & vendored-doc workflow |
| [`profiles/BLOOD.md`](profiles/BLOOD.md) | Blood capability-checked toolchain & `pkg/verify` |
| `templates/{rust,typescript,blood}/` | Working starter repos wired to [`igouss/arch-check`](https://github.com/igouss/arch-check) with `just check`, `just gate`, and negative fixtures |

## Tiers at a Glance

| Tier | Fits | Shape |
| --- | --- | --- |
| **Tier 0** | Libraries, plugins, CLIs, small tools | Pure core module + thin effectful shell + fast unit tests (`foundations/arch.toml` file-level roles) |
| **Tier 1** | Single-process apps & services | Pure core (`initial`/`decide`/`apply`) + explicit ports + in-memory twins + adapters + `entry/` |
| **Tier 2** | Multi-quantum / distributed systems | Independent quanta via published facts, transactional outbox/relay, sagas, DTO migrations, breakers |

Run `just check` at the repo root to verify all starter templates with `arch-check`, or `arch-check list` inside any project to print exact rules and per-language enforcement layers.
