# Blood (v0.0.21+) Project Agent Instructions

This repository follows the **Multi-Language Architecture Standard (Blood profile)**.

- **Architecture reference**: `~/.pi/agent/repos/architecture/{FOUNDATIONS,ARCHITECTURE,SPEC}.md` and
  `~/.pi/agent/repos/architecture/profiles/BLOOD.md`.
- **Blood skill**: Load the `blood` skill (`~/.agents/skills/blood/SKILL.md`) before writing Blood code.
- **Domain purity (F1.1)**: Domain packages declare `caps: []` in `package.blood` with zero `needs { ... }` effects.
- **Verification**: Run `just check` on every edit and `just gate` before finishing a slice.
- **Traceability (F7.5)**: Annotate tests with `/// covers: <SPEC_ID>`.
