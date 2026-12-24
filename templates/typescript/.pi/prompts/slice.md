---
description: Implement a vertical slice in this repository
argument-hint: <slice-id or feature summary>
---

# Implement Slice

1. Read `AGENTS.md`, `spec/` (if present), and run `just check-list` to see the exact rules enforced here.
2. Write the pure core change + fast unit/property tests (`covers: <ID>`) first, then wire ports/adapters/entry.
3. Run `just check` and `just gate` until green.

Target slice: $ARGUMENTS
