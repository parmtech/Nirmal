# Dictionary golden fixtures (PR #574 cont. 3)

Generated from the Python oracle tools at PR #574 head
`6c4a115` (CI green, full dump proven) immediately before
those tools were deleted. This is the delete-gate evidence:
the Nirmal tools must reproduce these fixtures exactly, or
dictionary CI fails. No Python dictionary tool or test
remains in `dictionary/`.

- Small outputs are stored whole: summaries, lookups
  (seed/expansion/complete/SQLite, indexed by the query
  order in `dictionary.yml`), import summary/lookup/table
  dump, lexical metrics, and the synthetic Wikidata
  `entity.json` fixture.
- Large outputs (exports, corpus audits, complete SQLite
  contents+schema dump) are pinned in `pins.txt` as
  `name bytes sha256`; CI compares byte count + SHA-256
  of the Nirmal output. Every stored file is also listed
  in `pins.txt` and verified against its pin in CI.
- `import/` holds fixture source packages (manifest +
  payload data files) for two-source, wiktextract,
  wikidata-lexeme (missing `lastrevid`: rejection parity
  is the golden), rights/duplicate/malformed rejections,
  query limits, and the metrics staging package. The
  staging DB for metrics is built by the Nirmal importer.
- Batch/catalog/dump expectations are explicit values in
  `dictionary.yml` (accepted/rejected partition, 10,001
  numeric-sorted IDs, scanned/target/accepted/quarantined,
  chunked >16 MiB verify/SHA-1, 3,000-entity dump).

Regenerating a golden is an intentional, reviewed change:
it means dictionary behaviour changed. Editorial
executable remains 0, production is not approved, and
owner boli verification is untouched by these fixtures.
