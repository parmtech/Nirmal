# Unique structured shortcut design (2026-12-12)

Owner: unique design, structured shortcut, fast, fewer
resources, reliable, safe.

## Design: Intent Shortcut Word (ISW)

Every kernel/shell action compresses to one 32-bit word:
`[op:4][flags:4][slot:8][generation:8][checksum:8]`
- op: canonical intent (same 12 ops as dialect lexicon)
- flags: confirm-needed, destructive, read-only, urgent
- slot: object slot (file/task/frame cache index), not a name
- generation: stale-shortcut detection, increments on reuse
- checksum: XOR fold of the other bytes, corruption rejected

Properties:
- **Fast**: dispatch is one table index by op, no string parse,
  no lexicon scan on the shortcut path.
- **Few resources**: 4 bytes per shortcut, table is the
  existing op dispatch; no new allocator.
- **Reliable**: generation mismatch = stale, rejected with
  clarification, never executed on the wrong object.
- **Safe**: destructive flag forces the two-step confirm
  already in the shell; checksum failure executes nothing;
  unknown op executes nothing. Same rule as dialect layer:
  unsure = ask, never guess.
- **Unique**: dialect words, English aliases, and ISW all
  resolve to the same canonical intent; the shortcut is the
  structured form of the spoken form, one meaning everywhere.

## Measured

`bench_shortcut.c`: ISW dispatch vs lexicon string dispatch
for the same 12 ops, plus corruption/stale rejection counts.

Measured: string dispatch 26.97–30.50 ns/op, **ISW dispatch
2.92–3.16 ns/op (~9–10× faster)**, corrupt shortcuts rejected
2,000,000/2,000,000, stale generation rejected. Adopted as
the structured shortcut format for shell/kernel actions.
