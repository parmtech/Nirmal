# Context and referent safety — 2026-12-13

Baseline 9998057d158add07c1a16ed1536dfe13d9419e4c (verified Remove/Delete separation). Before this change, a recognized verb with an unrecognized plain-name argument such as "open invoices" could resolve to an unrelated singleton accessible file. The resolver also accepted a history-based "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ" with one candidate despite no history metadata. This was not a proof of context.

- Allow singleton fallback only when every token is recognized as a verb, negation, correction marker or member of a narrow context/politeness vocabulary. The caller must still supply a relevant candidate. Unknown plain names, unsupported location/history and ambiguous actor forms require clarification, including across a correction. Explicit byte-exact known names remain supported.
- Reject a known referent altered by punctuation trimming even if its name has no extension. Keep existing raw path checks.
- Preserve Gurmukhi clarification when ASCII filenames are included. Shahmukhi retains priority for mixed-script utterances; script detection is still a limited heuristic.
- Rust and selfhost carry matching negative and positive regressions. An exact table-parity test checks the static implicit-context vocabulary. No general language coverage or native certification is claimed.
- This deliberately changes the old history fixture: with no metadata "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ" must clarify, not silently choose the only available file. A future structured selection/history/location API must supply verified referents.
- Corpus remains 2752 editorial rows, 332 held. Reduced act/confirm candidates may reflect conservative abstention, not improved linguistic comprehension; compare positive fixture coverage separately. Full compiler, corpus and bootstrap CI required before merge.

The context table is a small safety grammar, not an import of external dictionaries and not a source of execution authority. Unknown direct words accompanying an explicit, exact permitted name and all natural-language complexity remain further review work. No kernel ABI or release change.
