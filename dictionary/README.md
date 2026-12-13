# Nirmal Punjabi Unified Dictionary — offline starter v0.2

**Editorial only. Not a complete dictionary or certified regional lexicon.** The two source files are byte-identical to the original editorial data in the owner project's NPUD v0.1 starter kit. Their SHA-256 hashes and Git blob identities are pinned in sources.json. This branch does not redistribute the 51 external sample records (9 Wiktionary, 2 Mahan Kosh paraphrases, 40 ASJP) from the earlier compiled kit; external source rights and provenance are separate work.

- 279 word-sense records, 274 distinct Gurmukhi headwords, 78 original Punjabi explanatory glosses.
- 705 alias links: 432 Roman and 273 Shahmukhi candidate spellings. These are not unique words or certified transliterations. Regional labels are unassigned rather than guessed.
- Stable source/sense IDs, original headwords, POS, domain, English and optional Punjabi meaning, all matching forms. Distinct senses such as ਕੱਲ੍ਹ (past/future) and ਖਾਣਾ (noun/verb) are preserved.
- All entries have editorial_draft status and executable=false. Dictionary lookup is a lexical research operation; it is not a resolver, a parser, a capability grant or an OS executor.
- Python standard library, offline, no installation required. No changes to the Rust compiler, Nirmal grammar or kernel ABI.

From repository root:

    python3 dictionary/npud.py summary
    python3 dictionary/npud.py lookup 'ਕੱਲ੍ਹ'
    python3 dictionary/npud.py lookup 'kholhna'
    python3 dictionary/npud.py lookup 'کھولھنا'
    python3 dictionary/npud.py export-jsonl
    python3 dictionary/npud.py audit-corpus
    python3 -m unittest discover -s dictionary -p 'test_*.py' -v

Lookup uses NFC, lexical casefold and whitespace normalization only on dictionary queries. All matching senses return; no automatic selection. Never reuse lexical normalization for filenames, raw source identifiers or quoted data. Corpus audit uses whitespace tokenization plus punctuation trimming; unmatched exact tokens are review candidates, not necessarily missing lemmas. Neither exact matches nor labels establish language accuracy.

## Expansion and review

Keep separate sources with license, edition, retrieval date, hash, record locator, language/variety and review status. Verify rights and acquisition before importing. Proposed sources include Punjabi University Patiala's Punjabi-English dictionary, Bhai Maya Singh's historical dictionary, Western Punjabi/Jatki dictionaries, Waddi Punjabi Lughat, Mahan Kosh, Wiktionary/Wiktextract, PanLex and independently consented regional material. No claim that these have been imported or redistribution permission granted. Preserve source-specific evidence and licenses, keep dialect and script distinct, preserve all senses, and use independently reviewed held-out examples. Hindko and Saraiki have distinct tracks, not silently collapsed. Keep external imports out of the Apache source tree until appropriate rights are confirmed.

Next: review unmatched corpus tokens (including inflected forms), expand original Punjabi definitions and everyday vocabulary, design provenance-aware multi-source importer, independent regional review, and only then a separate read-only adapter for the natural-language layer. Never auto-promote dictionary records into executable command aliases. The seed remains pinned; later revisions must have documented migration and tests.
