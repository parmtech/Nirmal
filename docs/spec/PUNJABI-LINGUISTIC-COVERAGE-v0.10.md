# Nirmal — Punjabi linguistic coverage and native execution (RFC v0.10)
Status: proposed requirements, not implemented or tested. Extends NATURAL-PUNJABI-v0.9.md without changing the formal compiler grammar. Apache-2.0.

## Objective
Enable natural interaction comparable to communication between native Punjabi speakers across regions, while retaining deterministic native execution. This is a long-term research target, not a guarantee of perfect understanding.

## Coverage
- Eastern and Western Punjabi varieties, including Majhi, Malwai, Doabi, Puadhi, Pothohari and Jhangochi; include related varieties such as Hindko and Saraiki in separately labeled evaluation tracks, respecting their distinct linguistic identities.
- Gurmukhi, Shahmukhi and variable Roman transliteration. Handle script mixing, Unicode variants, orthographic variation and phonetic spelling; preserve original text and distinguish filename identity from linguistic equivalence.
- Speech: tonal contrasts, aspiration, regional vowel/consonant changes, elision, rhythm, stress, code-switching, different speaking rates and background noise. Speech recognition is a separate stage with multiple candidate transcriptions, not a claim that CPU instructions recognize audio.
- Code-switching with English, Hindi, Urdu and other languages; preserve technical terms, quoted data, units, numbers and names.
- Morphology, agreement, flexible word order, omitted referents, deixis, honorifics, indirect requests, irony, sarcasm, idioms and discourse corrections. Do not assume all speakers of a region behave alike.

## Pipeline
Audio or typed input -> optional offline ASR with alternatives -> script-aware tokenization and phonetic candidates -> morphology and contextual semantics -> typed intent with uncertainty and provenance -> capability and argument validation -> checked Nirmal AST or allowlisted OS service -> native machine code / kernel / hardware.
The CPU executes machine instructions, not Punjabi itself. Custom hardware or an accelerator is optional future research, not necessary to achieve a Punjabi-native interface. Formal Nirmal remains deterministic, with no AI dependency in compiled applications. Natural-language understanding may require local statistical or neural models in addition to deterministic rules. Never require a cloud service for the core offline mode.

## Corpus and evaluation
Collect consented, licensed speech and text from native speakers across regions, scripts and speaking styles; include mixed language, spontaneous dialogue, indirect requests and negative/ambiguous examples. Avoid recording sensitive personal information. Split by speaker and source, with held-out regions and paraphrase families where practical. Document dialect labels and disagreements among annotators. Measure word/character error rate, semantic intent and argument accuracy, reference resolution, ambiguity abstention, latency, memory, and unauthorized side effects. Report per-variety performance, not only averages. Compare against native-speaker annotation agreement. Do not assert comprehensive coverage until evidence supports it.

## Proposed fixtures
- "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ", "ehnu khol de", "ایہنوں کھول دے": same OPEN candidate given a unique permitted file referent.
- "ਓਹ ਵਾਲੀ ਫਾਇਲ ਵਿਖਾ", "ਪਿਛਲੀ ਵਾਲੀ ਦਿਖਾ": resolve only if context identifies one file.
- "ਫਾਇਲ ਡਿਲੀਟ ਨਾ ਕਰੀਂ", "delete ਨਾ ਕਰੀਂ": prohibition, no deletion.
- Indirect humour, reported speech, irony and conflicting referents: distinguish discourse from actual commands; clarify when uncertain.
- Audio fixtures must be recorded with consent and independently annotated; these written examples do not establish accent recognition.

## Engineering gates
1. Multiscript annotated corpus and test harness.
2. Deterministic offline text baseline, including context and correction.
3. Regional speech recognition adapter with confidence and alternative hypotheses.
4. Local semantic model evaluation where rules are insufficient.
5. Guarded OS integration and native execution; retain K5.1 regression suite.
6. Native-speaker evaluation, performance and security review before any broad coverage claim.
No unrestricted natural text execution, inferred privilege, or destructive action from ambiguous/joking utterances. Ask brief clarification when needed. No new implementation or passing tests are asserted by this RFC.
