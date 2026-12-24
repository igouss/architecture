---
description: Implement a TypeScript (Effect 4.2+ / Effect UI) vertical slice obeying F1-F11
argument-hint: <slice-id or goal>
---

Implement the TypeScript slice `$ARGUMENTS` following `~/.pi/agent/repos/architecture/profiles/TYPESCRIPT.md`:

1. Read `spec/` and `~/.pi/agent/repos/effect/LLMS.md` (plus `ai-docs/src/90_ui/` for UI slices).
2. Keep domain packages pure synchronous TS (F1.1); define ports via `Context.Service` (F6.1), adapters via `Layer`, and wire at `packages/entry/`.
3. Add `fast-check` / `@effect/vitest` / `Story.explore` tests annotated with `/** covers: <ID> */` (F7.5, F8.1, F8.7).
4. Run `just check` and `just gate` until completely green.
