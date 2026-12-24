# Multi-Language Architecture Standard (Rust · TypeScript · Blood)

Adapted from the Dec 18, 2026 Rust Architecture Standard by @Iouri Goussev to govern **Rust**, **TypeScript (Effect 4.2+ & Effect UI)**, and **Blood** projects under one shared architectural contract.

## Document Layout

Five documents govern every project:

| Document | Holds | Scope |
| --- | --- | --- |
| [`FOUNDATIONS.md`](FOUNDATIONS.md) | Machine-checked fitness functions (**F1–F11**) | Same for every project |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | What to build and where (layers, building blocks, quanta, runtime, relay, workflow) | Same for every project |
| [`SPEC.md`](SPEC.md) | How a product spec is written (EARS, stories, properties, slices) | Same for every project |
| **Language Profile** (`profiles/<LANG>.md`) | Concrete manifests, paths, signatures, lints, capability guards, and tools implementing F1–F11 | One per implementation language |
| `spec/` | The product: glossary, contexts, aggregates, requirements, stories, slices, decisions | One product |

A polyglot repository (for example, a Rust or Blood backend quantum with a TypeScript Effect UI shell) activates the profile for each language it contains. Every quantum and every shell still obeys the same rule IDs (`F1.1`–`F11.3`), the same `spec/` contract, and the same `just check` / `just gate` entry points.

## Language Profiles

| Profile | Target Stack | Native Strengths | Key Profile Bindings |
| --- | --- | --- | --- |
| [`profiles/RUST.md`](profiles/RUST.md) | Rust (`Cargo` workspace, `no_std`, `tokio`, `WIT`) | `no_std` + `wasm32v1-none` purity proof, `forbid(unsafe_code)`, zero-cost typestate, `Stateright`, `cargo-mutants` | `crates/`, `[package.metadata.arch]`, `clippy.toml`, `syn` checks, `cargo deny` |
| [`profiles/TYPESCRIPT.md`](profiles/TYPESCRIPT.md) | TypeScript (`pnpm` workspace, `effect >= 4.2.0`, `effect/ui`, `three-src`) | `Schema` parse-don't-validate, `Context.Service` + `Layer`, `TestClock` determinism, `Effect UI` (`HtmlPlay`, `Story.explore`), `devbox-subtree` vendoring | `packages/`, `package.json#arch`, `tsconfig.json` strict, `biome.json`, TS AST `checks`, `fast-check`, `Stryker` |
| [`profiles/BLOOD.md`](profiles/BLOOD.md) | Blood (`v0.0.21+`, `workspace.blood` / `package.blood`) | Compiler-enforced package `caps: []` & `Grant`, algebraic `needs`/`fails`, `service`/`layer`/`provide`, built-in `pkg/verify` (`verify.property` & `Model<S, A>`), `--seeds`/`--replay`, `@budget` | `packages/` (`package.blood`), `foundations/arch.toml`, `blood check`/`blood lint`/`blood test`, `std.OrderedMap` |

## Cross-Language Quick Reference

| Concept | Rust | TypeScript (Effect 4.2+) | Blood |
| --- | --- | --- | --- |
| **Unit / Package** | Cargo crate (`crates/...`) | pnpm package (`packages/...`) | Blood package (`packages/...`) |
| **Manifest** | `Cargo.toml` (`[package.metadata.arch]`) | `package.json` (`"arch": { ... }`) | `package.blood` + `foundations/arch.toml` |
| **Domain Purity (F1.1)** | `#![no_std]` + `wasm32v1-none` build | Pure sync TS (no `node:*`, `async`, `Effect` I/O, globals) | `caps: []` in `package.blood` + no `needs { ... }` |
| **Port Interface (F6.1)** | `trait` returning `async fn -> Result<T, E>` (`Send`) | `Context.Service` returning `Effect.Effect<A, E>` | `service` with `fails { E }` |
| **Driven Adapter** | `struct` implementing port `trait` | `Layer.effect` / `Layer.scoped` providing `Context.Service` | `layer` implementing `service` |
| **Composition Root** | `crates/entry/<name>` | `packages/entry/<name>` (`Layer.mergeAll` / `Effect.provide`) | `packages/entry/<name>` (`provide { ... } { ... }`) |
| **UI Shell** | `crates/shells/<name>` | `packages/shells/<name>` (`effect/ui`, `Html.component`) | `packages/shells/<name>` (`pkg/ui` / `pkg/tui`) |
| **Ambient Authority (F5.3)** | Generated per-crate `clippy.toml` disallow-lists | Biome `noRestrictedImports`/`noRestrictedGlobals` + AST check | Compiler-enforced `caps` + `Dep.caps` + `Grant` |
| **Property Testing (F8.1)** | `proptest` | `fast-check` + `@effect/vitest` | `pkg/verify` (`verify.property`) |
| **Mutation Testing (F8.2)** | `cargo-mutants` | `Stryker` (`@stryker-mutator/core`) | Retired/deferred by ADR until Blood mutation runner exists |
| **Model Checking (F8.7)** | `Stateright` | `Story.explore` (`effect/ui/testing`) / custom BFS explorer | `pkg/verify` (`Model<S, A>` + `verify.spec` + `explore`) |
| **Traceability Comment (F7.5)** | `/// covers: ID1, ID2` | `/** covers: ID1, ID2 */` | `/// covers: ID1, ID2` |
