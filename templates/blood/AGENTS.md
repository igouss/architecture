# Blood Project Agent Instructions

- **Tier:** 1 (single-process app; adjust to 0 or 2 as the project evolves).
- **Standard:** `~/.pi/agent/repos/architecture/{ARCHITECTURE,SPEC}.md` and `profiles/BLOOD.md`.
- **Commands:** `just check` (`blood check` + `blood lint` + checks), `just check-list` (print exact enforced rules), `just gate` (`blood test --all-reaching`).
- **Traceability:** Annotate tests with `/// covers: <ID>`.
