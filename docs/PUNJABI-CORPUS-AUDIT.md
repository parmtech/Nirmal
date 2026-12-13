# Punjabi corpus audit — editorial data only

Baseline c80b561d94fb569971fabfc1f369165873dc833c. This branch reuses the already-public fixture blob from PR #317, byte for byte, under the accurate name dialect-forms-2752.tsv. No new external dictionary, raw 61-column master, or owner personal data has been uploaded.

Independent local reconstruction of the 16-column projection from the consolidated master:
- Master SHA-256: 6289996b7ea3de78ee703d97112cfb8b264c1d095bc60c0ec9c91758fe40a444
- Projection Git blob SHA-1: e4e58124f6931269bf301532d85f23a643177e28
- Projection length: 740289 bytes, 2752 data rows.
- 1880 review and 872 development-only; 332 unresolved. 2420 proposed editorial. All 2752 master rows are unverified/non-gold/non-executable.
- 8 tracks x 344 records, Hindko and Saraiki distinct evaluation tracks.
- No duplicate IDs, script mismatch on corrected surfaces, or exact raw/surface/canonical/group cross-split leakage. These checks do not prove independence by speaker, region or paraphrase family.
- The previous PR test checked only a small Majhi Gurmukhi OPEN/SHOW subset.

New audit evaluates all 2752 original plus 2752 corrected utterances without invoking an OS service. Logs per variety/script/input, compares supported editorial labels, flags candidate non-action violations by ID, and strictly checks metadata, split boundaries and no executable call from pending confirmation. Candidate disagreements are NOT silently interpreted as certified native labels or fixed by memorization. No automatic merge or training promotion. Full 61-column master, dictionary provenance and consent/licensing remain separate, and independent native review is mandatory.

Run: cargo test --manifest-path compiler/Cargo.toml --offline --locked --test dialect_forms_audit -- --nocapture

The only direct semantic scores are fixture/proposed-label comparisons, never whole-Punjabi coverage. This is a command corpus, not a comprehensive dictionary.
