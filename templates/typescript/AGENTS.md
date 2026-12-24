# TypeScript (Effect 4.x & Effect UI) Project Agent Instructions

- **Tier:** 1 (single-process app; adjust to 0 or 2 as the project evolves).
- **Standard:** `~/.pi/agent/repos/architecture/{ARCHITECTURE,SPEC}.md` and `profiles/TYPESCRIPT.md`.
- **Effect / UI source of truth:** Inspect `repos/effect/LLMS.md` (or `~/.pi/agent/repos/effect/LLMS.md`) and `ai-docs/src/90_ui/` before writing Effect code.
- **Commands:** `just check` (fast check), `just check-list` (print exact enforced rules), `just gate` (full test + audit gate).
- **Traceability:** Annotate tests with `/** covers: <ID> */`.
