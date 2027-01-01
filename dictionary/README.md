# Nirmal Punjabi Unified Dictionary — offline starter v0.2

**Editorial only. Not a complete dictionary or certified regional lexicon.** The two source files are byte-identical to the original editorial data in the owner project's NPUD v0.1 starter kit. Their SHA-256 hashes and Git blob identities are pinned in sources.json. This branch does not redistribute the 51 external sample records (9 Wiktionary, 2 Mahan Kosh paraphrases, 40 ASJP) from the earlier compiled kit; external source rights and provenance are separate work.

- 279 word-sense records, 274 distinct Gurmukhi headwords, 78 original Punjabi explanatory glosses.
- 705 alias links: 432 Roman and 273 Shahmukhi candidate spellings. These are not unique words or certified transliterations. Regional labels are unassigned rather than guessed.
- Stable source/sense IDs, original headwords, POS, domain, English and optional Punjabi meaning, all matching forms. Distinct senses such as ਕੱਲ੍ਹ (past/future) and ਖਾਣਾ (noun/verb) are preserved.
- All entries have editorial_draft status and executable=false. Dictionary lookup is a lexical research operation; it is not a resolver, a parser, a capability grant or an OS executor.
- Offline. The Python tools that originally implemented
  this were deleted in PR #574 cont. 3 after golden-fixture
  conversion (`dictionary/golden/`); the Nirmal tools below
  reproduce those goldens exactly in dictionary CI.

Build the Nirmal dictionary tools (kit = rebuilt pure kit,
see `dictionary.yml` for the seed/kit route):

    kit/nirmal-self build dictionary/npud.nirmal dictionary/sha256_stream.nirmal lib/io/binary_io.nirmal lib/storage/sqlite.nirmal lib/storage/sqlite_reader.nirmal dictionary/json_dom.nirmal dictionary/json_compact.nirmal --single-core -o /tmp/npud-nirmal
    kit/nirmal-self build dictionary/npud_import.nirmal dictionary/json_dom.nirmal dictionary/json_compact.nirmal dictionary/text_norm.nirmal dictionary/npud_wikidata_project.nirmal lib/storage/sqlite.nirmal lib/storage/sqlite_reader.nirmal lib/io/binary_io.nirmal dictionary/sha256_stream.nirmal --single-core -o /tmp/npud-import
    A="dictionary/seed.tsv dictionary/seed_pa_glosses.tsv dictionary/sources.json"
    B="$A dictionary/expansion.tsv dictionary/form_review.tsv dictionary/expansion_sources.json"
    C="$B dictionary/seed_pa_gloss_completion.tsv dictionary/completion_sources.json"

From repository root:

    /tmp/npud-nirmal $A summary
    /tmp/npud-nirmal $A lookup 'ਕੱਲ੍ਹ'
    /tmp/npud-nirmal $A lookup 'kholhna'
    /tmp/npud-nirmal $A lookup 'کھولھنا'
    /tmp/npud-nirmal $A export-jsonl
    /tmp/npud-nirmal $A audit-corpus compiler/tests/fixtures/dialect-forms-2752.tsv

Lookup uses NFC, lexical casefold and whitespace normalization only on dictionary queries. All matching senses return; no automatic selection. Never reuse lexical normalization for filenames, raw source identifiers or quoted data. Corpus audit uses whitespace tokenization plus punctuation trimming; unmatched exact tokens are review candidates, not necessarily missing lemmas. Neither exact matches nor labels establish language accuracy.

## Expansion and review

Keep separate sources with license, edition, retrieval date, hash, record locator, language/variety and review status. Verify rights and acquisition before importing. Proposed sources include Punjabi University Patiala's Punjabi-English dictionary, Bhai Maya Singh's historical dictionary, Western Punjabi/Jatki dictionaries, Waddi Punjabi Lughat, Mahan Kosh, Wiktionary/Wiktextract, PanLex and independently consented regional material. No claim that these have been imported or redistribution permission granted. Preserve source-specific evidence and licenses, keep dialect and script distinct, preserve all senses, and use independently reviewed held-out examples. Hindko and Saraiki have distinct tracks, not silently collapsed. Keep external imports out of the Apache source tree until appropriate rights are confirmed.

Next: review unmatched corpus tokens (including inflected forms), expand original Punjabi definitions and everyday vocabulary, design provenance-aware multi-source importer, independent regional review, and only then a separate read-only adapter for the natural-language layer. Never auto-promote dictionary records into executable command aliases. The seed remains pinned; later revisions must have documented migration and tests.

## v0.3 — original editorial expansion and corpus-form review

The v0.2 seed API remains unchanged, including 279 IDs and input pins.
The separate expanded lookup adds 62 original word-sense records with
Punjabi explanatory glosses, bringing the proposed collection to 341 senses,
333 headwords and 140 Punjabi glosses. New topics include grammar, household,
food, transport, education, agriculture, everyday verbs and computing loans.
All new forms/definitions are editorial candidates, not independently
verified regional dictionary entries.

A pinned review table addresses all 96 distinct unmatched keys from the
2,752-row corpus (raw/corrected union): 82 candidate lexical links and 14
explicit linguistic-review holds. Bare verb stems link to lemmas, but do not
grant intent, mood, referent or execution authority. Polysemy and uncertain
regional forms are retained, not guessed. The 14 held spellings are excluded
from active lookup and visible in the review metadata.

    /tmp/npud-nirmal $B expansion-summary
    /tmp/npud-nirmal $B expansion-lookup 'ਲੱਭ'
    /tmp/npud-nirmal $B expansion-lookup 'ਕਰੇਸਾਂ'
    /tmp/npud-nirmal $B expansion-export
    /tmp/npud-nirmal $B expansion-audit compiler/tests/fixtures/dialect-forms-2752.tsv

The expanded corpus report retains every reviewed form's observed row IDs,
occurrences, original surfaces and candidate sense locators. It compares
exact token matching with the pinned seed, not native-language accuracy.
No corpus labels or command resolver tables have been changed. The 332
linguistic-review corpus rows remain held. No third-party data imported.
Source hashes in expansion_sources.json and code pins enforce byte identity.

## v0.4 — complete bilingual editorial view and indexed offline snapshot

The 201 previously missing Punjabi explanations are original editorial glosses
in a separate pinned overlay. All 341 existing senses now have English and
Punjabi glosses; none of the earlier IDs, original source definitions,
spellings, review labels or lexical matching behavior changes. The overlay
keeps its own source provenance. The previous v0.2 and v0.3 interfaces remain
available, and the 14 unresolved lexical keys and 332 corpus holdouts remain
under review. This is not independent language certification.

    /tmp/npud-nirmal $C complete-summary
    /tmp/npud-nirmal $C complete-lookup 'ਖਾਣਾ'
    /tmp/npud-nirmal $C complete-export
    /tmp/npud-nirmal $C complete-build-sqlite npud-v0.4.sqlite3
    /tmp/npud-nirmal complete-sqlite-lookup npud-v0.4.sqlite3 'ਕੱਲ੍ਹ'

SQLite uses indexed normalized-form lookup and separate sense/form/review
tables. Snapshot creation refuses to overwrite existing files and publishes
only after integrity/foreign-key checks. Lookup opens a trusted generated
snapshot read-only and returns all candidates. Tests compare all 1,226
indexed keys plus 14 held keys with in-memory results. The workflow publishes
the generated SQLite and JSONL as CI evidence, not as a production release.
No arbitrary external database should be treated as a trusted source.
No external dictionary import, formal compiler change, or execution grant.

## v0.5 — multi-source local staging

The existing 341 bilingual editorial senses remain unchanged. The Nirmal importer (`dictionary/npud_import.nirmal`) stages separately acquired source files in a local indexed
SQLite database outside this repository. It never changes the pinned dictionary,
command aliases or executable resolver. No external lexical dataset is committed,
downloaded by CI or certified by this change.

Supported input adapters: normalized NPUD JSONL and documented Wiktextract JSONL
(word, lang_code, pos, senses, forms). Each source has a manifest with
exact edition, original URL, retrieval date, license ID, license evidence,
attribution, human local-use review reference, language codes and SHA-256.
The manifest example is intentionally blocked until completed with actual
evidence; the tool checks metadata and declared policy, not legal rights.
Only explicitly allowed local-use reviews and supported licenses are accepted.
Unknown licenses, malformed rows and hash mismatches abort atomically.

    /tmp/npud-import sha256 /local/source.jsonl
    /tmp/npud-import build /local/staging.sqlite3 \
        --source /local/manifest-a.json /local/source-a.jsonl \
        --source /local/manifest-b.json /local/source-b.jsonl
    /tmp/npud-import summary /local/staging.sqlite3
    /tmp/npud-import lookup /local/staging.sqlite3 'ਕੱਲ੍ਹ' --language pa

Normalized input record schema (synthetic example, not source data):
    {"record_id":"page-1-entry-1","language_code":"pa","headword":"ਪਰਖ","pos":"noun","senses":[{"sense_id":"1","glosses":[{"language_code":"en","text":"Synthetic test gloss"}]}],"forms":[{"text":"parakh","tags":["romanization"]}]}

- Local JSONL is processed line by line with a bounded line size, exact byte hash,
  transactional source import and non-overwrite publication. The exact accepted
  record bytes, source locator, source manifest and per-record digest are retained.
- Identifiers distinguish source, edition, pinned payload, record and sense.
  Reimporting identical pinned files is deterministic; a changed snapshot is a
  new source identity. Distinct source senses are never silently merged.
- Language tracks pa, pnb, hno, hnd and skr are separate. A spelling or script
  never determines a dialect. Entry-level source forms do not imply a specific
  sense. Missing glosses remain missing; source tags are evidence, not authority.
- Lookup keeps original editorial matches separate from external review
  candidates, including evidence for already-held forms. No source can promote
  a held form, supply runtime permissions or produce an OS service call.
- Tests use only generated synthetic records, including a 10,000-entry streaming
  probe, multi-source ambiguity, language isolation, exact provenance, rights/hash
  rejection, malformed-input rollback, SQL parameterization and no overwrite.
  Staged databases are trusted local outputs; never open an arbitrary database
  as a trusted lexical source.

source_candidates.json records candidate sources and public format/license
references checked on 2026-12-13. Kaikki's language download is marked
deprecated and may contain postprocessing/merged data; exact artifact rights
remain to be verified. PanLex needs a separate translation-to-record conversion.
Historical dictionaries need edition-specific acquisition and rights review.
No output of this staging tool is authorized for publication by its manifest.

## v0.6 — first external structured-source pilot

Wikidata's structured Lexeme namespace is released under CC0:
https://www.wikidata.org/wiki/Wikidata:Licensing . Model and access documentation:
https://www.wikidata.org/wiki/Wikidata:Lexicographical_data/Documentation ,
https://www.mediawiki.org/wiki/Extension:WikibaseLexeme/Data_Model ,
https://www.wikidata.org/wiki/Wikidata:Data_access (see also the Wikidata
Data_access page). Six public example IDs (L8370 plus the five Punjabi examples
listed at https://www.wikidata.org/wiki/Wikidata:Showcase_lexemes) are used in
a bounded source pilot. It retrieves only structured lexeme entities, not
audio, images, cited books or wiki prose. Use one read-only request at a time
with a project-identifying User-Agent, fixed time/size limits and no retries
on failure.

    # Nirmal route: wikidata-pilot.yml (fetch-entity/fetch-batch in dictionary/npud_wikidata_offline.nirmal)

The converter preserves exact API response bytes and hashes separately from
the canonical full-entity JSONL, retains lexeme/form/sense IDs, grammatical
feature QIDs, representation language tags and source revision IDs.
Punjabi language Q58635 is explicitly mapped to the Punjabi track, with
multiple scripts on a single lexeme. A lemma's script does not assign a
dialect or a speaker. Unsupported representations remain in the source.
Lexical category QIDs are retained rather than guessed. Missing glosses remain
missing. The narrow documented CC0 manifest route does not attest human
review or accept other sources' licenses by analogy.

The dedicated pilot workflow is explicitly bounded to its pilot branch or
manual dispatch; ordinary dictionary CI stays offline and uses synthetic
fixtures. Only a successful pilot uploads CC0 source evidence, manifests,
SQLite staging and reports as short-lived GitHub artifacts. This is a
source-specific exception for public structured CC0 data, not permission to
publish arbitrary external research files. No external source automatically
changes the 341 bilingual editorial senses, promotes a held form, changes
compiler tables, or receives execution or production authority. A failed
network acquisition must remain a failure, never replaced by synthetic data.

### Source-pilot compatibility follow-up
The first bounded real-source run 49089227488 failed; its raw job logs could not be retrieved through the connector. The exact root cause is therefore not confirmed. Inspection of the actual L8370 documentation reveals source-defined representation tags longer than standard BCP 47 subtags (e.g. pnb-x-Q112887037). Preserve these as source metadata for Wikidata representations and glosses, without reclassifying them as dialects. Added regression and bounded diagnostic annotations for acquisition failures. No synthetic fallback or automatic real-source success claim.

## v0.7 — bounded source discovery, lexical batch and coverage audit

The successful six-lexeme source pilot is recorded in PR #382 and Actions
run 49089327346. Its data is independent of the 341 original editorial
senses. The next bounded acquisition queries Wikidata's official Punjabi
lexeme language item Q58635 and retrieves at most 200 distinct lexemes,
including the six pilot IDs. This is a deterministic bounded selection
from a live query result, not a representative sample or full source dump.

    # Nirmal route: wikidata-batch.yml / wikidata-pilot.yml (discover + fetch-batch)

The query model follows the official Punjabi documentation:
https://www.wikidata.org/wiki/Wikidata:Lexicographical_data/Documentation/Languages/pa/modeling .
License and API guidance:
https://www.wikidata.org/wiki/Wikidata:Licensing
and https://www.wikidata.org/wiki/Wikidata:Data_access .
Only structured CC0 data is retrieved. Sequential batches contain at most
20 entities, below the documented 50-entity API limit; bounded response
sizes and timeouts apply. No credentials, downloads of cited media, parallel
bursts or automatic retries. A missing or mismatched entity or failed
request aborts the acquisition. Large-scale full collection should use an
appropriate dump or data export rather than unbounded API requests.

Raw decoded response JSON bytes and request URLs are retained with SHA-256
and source revision receipts. Source IDs are deduplicated before staging;
distinct senses are not merged. A record that fails the existing importer
projection is listed in quarantine.json and remains in its original source
response. Only accepted records go into the pinned JSONL and separate SQLite
research database. The known six-lexeme pilot and two cross-script lookups
must still pass. A successful run publishes a 14-day CI artifact, not a
permanent repository dataset.

The report distinguishes source lexemes, source senses, indexed form
records, unique Wikidata form IDs and distinct normalized lookup keys.
It measures overlaps with the original 341-sense dictionary and token
matches on the 2,752-row editorial corpus, not semantic correctness or
language coverage. Source-only matches and evidence for the 14 held keys
do not promote a record or change any runtime intent, permission, compiler
or kernel behavior. All 332 corpus holdouts remain unchanged.

## v0.8 — cumulative source catalog and incremental acquisition

Verified previous batch: Actions run 49097012701, artifact 16668763698,
200 source lexemes, 597 senses, 3,078 form records. The cumulative tool
reconciles the pinned previous payload with every saved original response
and revision receipt before reusing it. The previous artifact must be
available; there is no synthetic or silent fresh-data fallback.

    # Nirmal route: wikidata-catalog.yml (fetch-catalog, limit 10001 proven)

Discover up to 10,001 distinct Punjabi Q58635 lexeme IDs from the official
query endpoint. The result is a catalog of IDs, not a dictionary; reaching
the query limit is explicitly reported as truncation. Select no more than
400 previously unseen IDs for sequential requests of at most 20 entities,
reusing the prior 200 without refreshing them. Thus the result is a
cumulative research snapshot containing revisions acquired at different
times, not a transactionally current source dump. If more records remain,
use an appropriate bulk dump/export instead of unbounded API requests.
Wikidata source guidance: https://www.wikidata.org/wiki/Wikidata:Data_access .
Punjabi Q58635 covers both sides of Punjab according to the source's
lexeme language model; Saraiki and Hindko remain distinct tracks:
https://www.wikidata.org/wiki/Wikidata:Lexicographical_data/Documentation/Lexeme_languages .
No dialect is inferred from a script.

The successful run retains the catalog, plan, prior raw evidence, new raw
receipts, quarantined rows, accepted JSONL, SQLite and coverage report.
The workflow requests 90-day artifact retention, subject to GitHub policy.
It is bounded to its acquisition branch or manual dispatch. Normal
dictionary CI remains offline. No rights claim beyond the structured CC0
policy, no permanent publication, no automatic lexical/semantic approval,
and no mutation of the original 341 senses, 14 lexical holds or 332 corpus
holds. Counts of keys or forms are not counts of unique words.

## v0.9 — pinned dated bulk lexeme dump

The v0.8 live catalog (3,780 IDs) and cumulative 600-lexeme research
snapshot are verified in run 49097486484. To avoid thousands of further
individual requests, the new workflow downloads one dated lexeme-only
dump (2026-12-09) instead of the entire Wikidata item graph. Exact published
size 498895044 bytes and SHA-1 are pinned from the official directory and
checksum listing:
https://dumps.wikimedia.org/wikidatawiki/entities/20261209/ .
The scanner verifies the publisher's checksum and computes SHA-256 locally.

    # Nirmal route: wikidata-dump.yml (dump-verify + dump-bz2, full pinned dump proven)

The official one-entity-per-line JSON array is streamed through bzip2.
Array framing and separators must be complete. All entities are counted;
only exact Q58635 Punjabi lexemes are retained, with original line bytes,
line number, hash, offsets, and source IDs. Missing dump revision IDs stay
missing rather than invented. Unindexable Punjabi records are quarantined,
not discarded. The pinned prior discovery is used for a set comparison:
a dated dump is not necessarily the same inventory as the live Dec 13
catalog. Report complete scan separately from complete indexing.

A narrow dump-source manifest route uses the official structured CC0
policy (https://www.wikidata.org/wiki/Wikidata:Database_download).
The acquisition branch workflow makes one bounded download, does not
upload the entire world dump, and retains the Punjabi subset plus source
receipts and staging DB only on success. Offline tests use compressed
synthetic arrays. Existing 341 editorial senses, held records, compiler
and kernel remain untouched. No linguistic approval or execution authority.
