# TypeScript (Effect 4.2+ & Effect UI) Project Agent Instructions

This repository follows the **Multi-Language Architecture Standard (TypeScript profile)**.

- **Architecture reference**: `~/.pi/agent/repos/architecture/{FOUNDATIONS,ARCHITECTURE,SPEC}.md` and
  `~/.pi/agent/repos/architecture/profiles/TYPESCRIPT.md`.
- **Effect reference**: Inspect `repos/effect/LLMS.md` (run `just vendor-effect` if missing) or
  `~/.pi/agent/repos/effect/LLMS.md` and `ai-docs/src/90_ui/` before writing Effect / Effect UI code.
- **Domain purity (F1.1)**: Domain packages must stay pure synchronous TypeScript (no `node:*`, `async`, I/O, or ambient globals).
- **Verification**: Run `just check` on every edit and `just gate` before finishing a slice.
- **Traceability (F7.5)**: Annotate tests with `/** covers: <SPEC_ID> */`.
