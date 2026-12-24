---
description: Implement a Blood vertical slice obeying F1-F11 and just gate
argument-hint: <slice-id or goal>
---

Implement the Blood slice `$ARGUMENTS` following `~/.pi/agent/repos/architecture/profiles/BLOOD.md`:

1. Read `spec/` and `~/.agents/skills/blood/SKILL.md`.
2. Keep domain packages pure (`caps: []`, no `needs { ... }`, F1.1); define ports as `service`s (F6.1), adapters as `layer`s, and wire via `provide` in `packages/entry/`.
3. Add `pkg/verify` property and `Model<S, A>` tests annotated with `/// covers: <ID>` (F7.5, F8.1, F8.7).
4. Run `just check` and `just gate` until completely green.
