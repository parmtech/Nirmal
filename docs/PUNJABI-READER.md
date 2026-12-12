# ਨਿਰਮਲ ਨਾਲ ਫ਼ਾਈਲ ਪੜ੍ਹੋ

ਇੱਥੇ ਨਿਰਮਲ ਆਪਣੇ ਟੈਸਟ ਸਿਸਟਮ ਦੀਆਂ ਛੋਟੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹਦੀ ਏ। ਤੁਸੀਂ ਇੱਕ ਵਾਰੀ ਇੱਕ ਵਾਕ ਲਿਖ ਸਕਦੇ ਓ। ਆਪਣੇ ਕੰਪਿਊਟਰ ਦੀਆਂ ਹੋਰ ਫ਼ਾਈਲਾਂ ਇਸ ਸੂਚੀ ਵਿੱਚ ਨਹੀਂ ਆਉਂਦੀਆਂ।

ਫ਼ਾਈਲ ਬਣਾਉਣ ਜਾਂ ਲਿਖਣ ਲਈ [ਸੋਧ ਵਾਲਾ ਮੋਡ](PUNJABI-EDITOR.md) ਵੱਖਰਾ ਚਲਾਓ।

## ਅਜ਼ਮਾ ਕੇ ਵੇਖੋ

Linux x86-64 ਉੱਤੇ QEMU ਤੇ SeaBIOS ਚਾਹੀਦੇ ਨੇ। ਸਫਲ GitHub Actions ਬਿਲਡ ਦੀ ਪੂਰੀ ZIP ਖੋਲ੍ਹ ਕੇ ਉਸੇ ਫੋਲਡਰ ਵਿੱਚ ਇਹ ਚਲਾਓ।

~~~sh
(cd results && sha256sum -c SHA256SUMS)
(cd kernel/build && sha256sum -c SHA256SUMS)
chmod +x results/nirmal-reader
./results/nirmal-reader
~~~

ਨਾਲ ਮਿਲੀ ਡਿਸਕ ਵਿੱਚ ਚਾਰ ਫ਼ਾਈਲਾਂ ਤੇ ਇੱਕ ਫੋਲਡਰ ਨੇ। ਹੇਠਲੀਆਂ ਲਾਈਨਾਂ ਇੱਕ-ਇੱਕ ਕਰ ਕੇ ਲਿਖੋ।

| ਤੁਸੀਂ ਲਿਖੋ | ਨਿਰਮਲ ਦਾ ਜਵਾਬ |
| --- | --- |
| ਮੈਨੂੰ ਸਾਰੀਆਂ ਫ਼ਾਈਲਾਂ ਵਿਖਾ ਦੇ | ਸੂਚੀ ਵਿੱਚ ਫ਼ਾਈਲਾਂ ਨੂੰ ਨੰਬਰ ਮਿਲਦੇ ਨੇ। ਫੋਲਡਰ ਵੱਖਰਾ ਦਿਸਦਾ ਏ। |
| ਫਾਈਲ "ਨੋਟ" ਪੜ੍ਹੋ | "ਨੋਟ" → "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ" |
| file "ਕੰਮ/ਚਿੱਠੀ" open kar de | "ਕੰਮ/ਚਿੱਠੀ" → "ਪੰਜਾਬੀ ੧੨੩" |
| ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ | "ਨੋਟ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ਨਹੀਂ | ਠੀਕ ਏ, ਫ਼ਾਈਲ ਨਹੀਂ ਪੜ੍ਹੀ। |
| ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ | "ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ਹਾਂ ਜੀ | "ਕੰਮ/ਚਿੱਠੀ" → "ਪੰਜਾਬੀ ੧੨੩" |
| ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ? | ਨਿਰਮਲ ਸੂਚੀ ਵਿਖਾ ਕੇ ਪੁੱਛਦੀ ਏ ਕਿ ਕਿਹੜੀ ਫ਼ਾਈਲ। |
| ਦੂਜੀ ਵਾਲੀ | "ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ہاں | "ਕੰਮ/ਚਿੱਠੀ" → "ਪੰਜਾਬੀ ੧੨੩" |

ਨੰਬਰ ਨਾਲ ਚੋਣ ਕਰਨ ਲਈ `੨`, `2` ਜਾਂ `۲` ਵੀ ਲਿਖ ਸਕਦੇ ਓ। ਪੂਰਾ ਨਾਂ ਦੇਣ ਲਈ ਸਿੱਧੇ ਦੋਹਰੇ ਹਵਾਲਾ ਚਿੰਨ੍ਹ ਵਰਤੋ। ਨਾਂ ਦੇ ਅੱਖਰ ਤੇ ਵਿਚਕਾਰਲੀਆਂ ਖ਼ਾਲੀ ਥਾਵਾਂ ਹੂਬਹੂ ਮਿਲਣੀਆਂ ਚਾਹੀਦੀਆਂ ਨੇ। `ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ` ਨਾਲ ਪਿਛਲੀ ਚੋਣ ਭੁੱਲ ਜਾਵੇਗੀ। ਬਾਹਰ ਜਾਣ ਲਈ `/quit` ਲਿਖੋ।

## ਜਦੋਂ ਚੋਣ ਬਦਲਣੀ ਹੋਵੇ

ਜੇ ਨਿਰਮਲ ਨੇ ਹੁਣੇ ਪੁੱਛਿਆ ਏ ਕਿ ਕਿਹੜੀ ਫ਼ਾਈਲ ਪੜ੍ਹੇ, ਤਾਂ ਤੁਸੀਂ ਚੋਣ ਬਦਲ ਸਕਦੇ ਓ। ਨਵੀਂ ਚੋਣ ਲਈ ਨਵੀਂ ‘ਹਾਂ’ ਲੋੜੀਂਦੀ ਏ। ਇਸ ਮਿਸਾਲ ਨੂੰ ਸ਼ੁਰੂ ਤੋਂ ਅਜ਼ਮਾਉਣ ਲਈ ਪਹਿਲਾਂ `/reset` ਲਿਖੋ।

| ਤੁਸੀਂ ਲਿਖੋ | ਨਿਰਮਲ ਕੀ ਕਰਦੀ ਏ |
| --- | --- |
| ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ | ਡਿਸਕ ਦੀ ਸੂਚੀ ਵਿਖਾਉਂਦੀ ਏ। |
| ਦੂਜੀ ਵਾਲੀ | "ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ | "ਨੋਟ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ਹਾਂ ਜੀ | "ਨੋਟ" → "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ" |
| ਫਾਈਲ "ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹੋ | "ਕੰਮ/ਚਿੱਠੀ" → "ਪੰਜਾਬੀ ੧੨੩" |
| ਫਾਈਲ "ਖਾਲੀ" ਪੜ੍ਹੋ | "ਖਾਲੀ" → "" |
| ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ | "ਕੰਮ/ਚਿੱਠੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ਨਹੀਂ, ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ | "ਨੋਟ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |
| ਨਹੀਂ | ਠੀਕ ਏ, ਫ਼ਾਈਲ ਨਹੀਂ ਪੜ੍ਹੀ। |
| ਮੈਂ ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ? | ਸਭ ਤੋਂ ਉੱਪਰ "ਖਾਲੀ", ਫਿਰ "ਕੰਮ/ਚਿੱਠੀ" ਤੇ ਅਖ਼ੀਰ ਵਿੱਚ "ਨੋਟ"। |
| ਪਹਿਲੀ ਵਾਲੀ | "ਖਾਲੀ" ਪੜ੍ਹਾਂ? ਹਾਂ ਜਾਂ ਨਹੀਂ। |

**ਸੂਚੀ ਦਾ ਕ੍ਰਮ ਯਾਦ ਰੱਖੋ।** `ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ` ਡਿਸਕ ਵਾਲੀ ਸੂਚੀ ਵਿਖਾਉਂਦਾ ਏ। `ਹਿਸਟਰੀ ਵਿਖਾ` ਵਿੱਚ ਆਖ਼ਰੀ ਵਾਰ ਪੜ੍ਹੀ ਫ਼ਾਈਲ ਸਭ ਤੋਂ ਉੱਪਰ ਹੁੰਦੀ ਏ। ਨੰਬਰ ਉਸੇ ਸੂਚੀ ਦੇ ਹੁੰਦੇ ਨੇ ਜੋ ਹੁਣੇ ਵਿਖਾਈ ਏ। ਚੋਣਾਂ ਸੋਧਦਿਆਂ ਵੀ ਉਹੀ ਕ੍ਰਮ ਰਹਿੰਦਾ ਏ। ਬਿਨਾਂ ਕਿਸੇ ਸੂਚੀ ਦੇ `ਦੂਜੀ ਵਾਲੀ ਵਿਖਾ` ਡਿਸਕ ਵਾਲੀ ਦੂਜੀ ਫ਼ਾਈਲ ਚੁਣਦਾ ਏ।

`ਫੇਰ ਵਿਖਾ` ਜਾਂ `ਓਹੀ ਫੇਰ ਵਿਖਾ` ਆਖ਼ਰੀ ਪੜ੍ਹੀ ਫ਼ਾਈਲ ਬਾਰੇ ਪੁੱਛਦਾ ਏ। `ਪਿਛਲੀ ਤੋਂ ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ` ਦੋ ਵਾਰੀਆਂ ਪਿੱਛੇ ਜਾਂਦਾ ਏ। ਲਗਾਤਾਰ ਇੱਕੋ ਫ਼ਾਈਲ ਪੜ੍ਹੀਏ ਤਾਂ ਇੱਕ ਵਾਰੀ ਗਿਣੀ ਜਾਂਦੀ ਏ। ਜੇ ਵਿਚਾਲੇ ਹੋਰ ਫ਼ਾਈਲ ਪੜ੍ਹੀਏ, ਤਾਂ ਇੱਕੋ ਨਾਂ ਦੀਆਂ ਦੋਵੇਂ ਵਾਰੀਆਂ ਸੂਚੀ ਵਿੱਚ ਆ ਸਕਦੀਆਂ ਨੇ।

## ਲਿਖਤ ਤੋਂ ਫ਼ਾਈਲ ਲੱਭੋ (V3)

ਜੇ ਨਾਂ ਯਾਦ ਨਹੀਂ ਪਰ ਅੰਦਰਲੀ ਲਿਖਤ ਯਾਦ ਏ, ਇਹਨਾਂ ਵਿੱਚੋਂ ਕੋਈ ਇੱਕ ਹੁਕਮ ਲਿਖੋ:

~~~text
ਲਿਖਤ ਵਿੱਚ "ਪੰਜਾਬੀ" ਲੱਭੋ
ਜ਼ਰਾ ਫ਼ਾਈਲਾਂ ਚ "ਪੰਜਾਬੀ" ਲੱਭ ਦੇ ਜੀ
find "ਪੰਜਾਬੀ" in files
فائلاں وچ "ਪੰਜਾਬੀ" لبھ دے
फाइलां विच "ਪੰਜਾਬੀ" लब्भ दे
~~~

ਨਿਰਮਲ ਸਿਰਫ਼ ਮਿਲੀਆਂ ਫ਼ਾਈਲਾਂ ਦੇ ਨਾਂ ਅਤੇ ਨੰਬਰ ਵਿਖਾਉਂਦੀ ਏ। ਉਸ ਸੂਚੀ ਵਿੱਚੋਂ ਪਹਿਲੀ ਵਾਲੀ ਜਾਂ ਨੰਬਰ ਲਿਖੋ, ਫਿਰ ਨਾਂ ਵੇਖ ਕੇ ਹਾਂ ਕਹੋ। ਖੋਜ ਆਪਣੇ ਆਪ ਕੋਈ ਫ਼ਾਈਲ ਖੋਲ੍ਹਣ ਦੀ ਵਾਰੀ ਨਹੀਂ ਬਣਾਉਂਦੀ। ਅਣਮਿਲੀ ਖੋਜ ਤੋਂ ਬਾਅਦ ਪੁਰਾਣੀ ਚੋਣ ਮਨਜ਼ੂਰ ਨਹੀਂ ਹੋ ਸਕਦੀ।

V3 uses exact, case-sensitive UTF-8 substring search, not semantic similarity, word stemming or transliteration of the quoted data. The query must be nonblank and at most 128 bytes. The whole request must match a reviewed grammar. The separate Snn operation reads content from a visible file without changing the guest visit ring; the host examines that text and retains matching slot indices only. Search is limited to the immutable catalogue and does not execute or display matching file bodies until an explicit read. A scan failure aborts without partial results or a pending approval. No writes or host file paths are introduced.

## ਸ਼ਬਦਕੋਸ਼ ਰਾਹੀਂ ਸਬੰਧਤ ਲਿਖਤ ਲੱਭੋ

Exact search remains unchanged. An explicit related search uses a small offline lexicon:
~~~text
ਅਰਥ ਤੋਂ "ਚਿੱਠੀ" ਲੱਭੋ
ਜ਼ਰਾ ਅਰਥ ਨਾਲ "ਪੱਤਰ" ਲੱਭ ਦੇ ਜੀ
arth ton "chithi" labh de
معنی توں "خط" لبھ دے
अर्थ नाल "पत्र" लब्भ दे
find related "letter" in files
~~~

For example, the demo volume contains "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ". Searching for related "hello" returns the note; exact "hello" does not. The first nine lexical groups cover greetings, correspondence, water, books, files, tea, cups, work and Punjabi. A query belonging to one group searches its reviewed variants in Gurmukhi, Shahmukhi, Roman, Devanagari and English. Unknown terms use whole-word or contiguous phrase matching without expansion. The related mode ignores ASCII case and selected word-separating punctuation; combining marks remain part of each word. It does not normalize or modify filenames or original data. Relatedness is approximate: polysemous words can produce false positives, and unmatched dialect variants can be missed. This is not contextual semantic understanding, a general dictionary or a learned model.

The results are labelled as dictionary matches. They use the same bounded scan and confirmation flow in the read-only reader and opt-in editor. Scans do not record a visit or authorize any mutation; a search cancels a pending edit and clears its edit focus. A later explicit file selection and edit proposal still require fresh approval. Results remain in catalogue order. There is no network request, automatic execution or change to the native protocol.

## ਦੋ ਅਰਥ ਇਕੱਠੇ ਲੱਭੋ ਅਤੇ ਬਹੁਅਰਥੀ ਸ਼ਬਦ ਸਪੱਸ਼ਟ ਕਰੋ

~~~text
ਅਰਥ ਤੋਂ "ਚਾਹ" ਤੇ "ਕੱਪ" ਲੱਭੋ
ਅਰਥ ਤੋਂ "ਚਾਹ" ਜਾਂ "ਪਾਣੀ" ਲੱਭੋ
find related "tea" and "cup" in files
معنی توں "چائے" یا "پانی" لبھ دے
अर्थ नाल "चाय" और "कप" लब्भ दे
~~~

The explicit AND / OR grammar takes exactly two quoted terms, each at most 128 UTF-8 bytes. AND requires both lexical concepts in the same file, in either order; OR requires either. They do not imply a grammatical relationship between the concepts. Exact search is still single-term and byte-exact. Mixed operators, third terms, negated or incomplete requests are refused.

Known ambiguous terms require clarification before any file scan. The first bounded ambiguity table covers ਹਾਰ (necklace / defeat), bank (financial institution / riverbank), and ਕੱਲ੍ਹ (past / future day). Reply immediately with the explicit sense, e.g. `ਗਲ ਦਾ ਹਾਰ`, `ਗਲ ਵਾਲਾ`, `necklace`, or `گلے والا`. The original operator and other term are retained; if both terms are ambiguous, the second question is asked before any scan. A full new search replaces the pending question. The choices are examples of supported senses, not an exhaustive dictionary. Bare ambiguous document words do not count as evidence of a particular sense. Unknown terms still use whole-word or phrase matching; other polysemy may remain. There is no automatic temporal date calculation.

A clarification clears any pending read or edit and edit focus without changing the visit history; a bare “ਹਾਂ” or ordinal cannot complete it. Only the next complete answer may resolve the current sense. An invalid, unrelated, reset or editing turn expires the pending search. Answer-only cues such as `ਪੈਸਿਆਂ ਵਾਲਾ`, `ਦਰਿਆ ਵਾਲਾ`, `ਲੰਘਿਆ ਹੋਇਆ`, and `ਆਉਣ ਵਾਲਾ` are not document search aliases. This is a bounded dialogue mechanism, not unrestricted contextual understanding. Both modes use the existing private guest and bounded read-only scan. No native protocol or storage format changes were needed.

## ਪਿਛਲੀ ਖੋਜ ਨੂੰ ਦੁਹਰਾਓ ਜਾਂ ਸੋਧੋ

~~~text
ਅਰਥ ਤੋਂ "ਚਾਹ" ਤੇ "ਕੱਪ" ਲੱਭੋ
ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ
ਉਹੀ ਫੇਰ ਲੱਭੋ
~~~

Repeat re-scans the current visible catalogue, not a cached result list. A search recipe stores at most two bounded terms and their mode/operator. It survives ordinary reader turns including choosing and reading a result, but never survives a reset, an edit proposal, an attempted replacement of a nonunique term, a failed scan or a superseding search. The shorthand `ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ` accepts one unquoted token per term only for related searches. Use `replace search "old term" with "new term"` or `ਹੁਣ "ਪੁਰਾਣਾ" ਦੀ ਥਾਂ "ਨਵਾਂ"` for quoted terms and exact search. Exact search identifies the old term byte-for-byte. Related search may recognize a known synonym, provided exactly one of the original terms matches that lexical concept; the operator and other term are preserved. A replacement introducing a known ambiguity triggers the existing sense question before scanning. Repeat and replacement clear pending reads and never grant write authorization. They do not change the visit history, store file content or introduce native protocol operations.

## Build and replay

Use the Linux x86-64 toolchain in [the kernel guide](../kernel/README.md#run-the-probes). From the repository root run the full suite to create the demo volume with the existing K5.1 shell.

~~~sh
export NIRMAL_CLANG=clang-18
cargo build --release --offline --locked --manifest-path compiler/Cargo.toml
bash kernel/smoke.sh
compiler/target/release/examples/nirmal-reader --opt O2
~~~

To use an existing, closed K5.1 test volume, pass `--disk path/to/volume.img`. The input must be a regular, non-symlink 1 MiB test image. Keep the writer closed while copying. Build-only mode skips QEMU, so it does not generate the sample. To replay the tested dialogue in an extracted artifact, run

~~~sh
./results/nirmal-reader < kernel/build/dialogue-O2.input > replay.txt
cmp replay.txt kernel/build/dialogue-O2.expected
~~~

## How a turn reaches the OS

1. The Linux program opens the volume for reading and starts a dedicated QEMU guest on a disposable private copy. QEMU runs without a network adapter. One LIST at startup builds a fixed catalogue of entries visible to PID 1. The store mounts its snapshot in memory. A listing does not issue a file-content READ.
2. The Rust parser checks the whole typed line, with selected Gurmukhi, Roman, Shahmukhi, Devanagari and mixed phrases. It preserves quoted names exactly. A direct imperative with an explicit name may read immediately. Questions about contents and all inferred references require confirmation, including a single available candidate. Unsupported, negated and multi-action requests cannot cause a read.
3. “ਇਹ” refers to the file currently being offered for confirmation or, otherwise, the most recent successful read. A demonstrative never confirms an action. “ਪਿਛਲੀ” in a full command refers to the preceding distinct read. “ਉਹ” needs a choice if multiple files exist. An ordinal or quoted answer proposes a file. Only the next response may confirm it. An unrelated utterance, refusal, invalid line or reset consumes the pending question. Start a fresh process for another speaker or disk. The program does not authenticate speakers.
4. The host and guest require the same `NIRMAL_READER_V3` handshake. Only `L` (catalogue), `R00` through `R15` (read), `S00` through `S15` (scan without recording a visit), `H` (visit indices), `Z` (forget) and `Q` (quit) cross the serial link. The wire index counts folders. The displayed file number skips them. The compiled [Nirmal code](../kernel/reader.nirmal) in ring 3 decodes commands and manages the history. The C adapter resolves visible slots through the guest file service. The supervisor permits only listing and reading through that service. The reader image omits the app launcher and volume commit code.
5. The native guest keeps 16 visit indices and one cursor in 68 bytes of private memory. It remembers successful reads only. Consecutive repeats share a position. Reading A, B, A records three visits. The oldest visit drops off when the ring fills. The host checks the native ordering against an independent list at startup and after each read, search, history request and reset. A mismatch stops the session before the reply appears. `/reset` clears both histories and pending choices. The catalogue, disk, terminal scrollback and any externally saved transcripts remain.
6. The guest returns hex-encoded UTF-8. The host validates lengths and rejects control characters, line separators and directional formatting marks. Text is printed as data, including a sample containing `ਮਿਟਾ ਦੇ`. Normal shutdown checks the command count, zero changes, zero launched apps, restored frames and status 45. An unmarked volume must be refused with guest status 65.

## Scope and evidence

This is a typed, rule-based research interface. It has no microphone input, general dialect recognition, cloud dependency or unrestricted shell. The CPU executes native code. The host resolves the Punjabi wording. The guest handles the bounded file requests. There is no performance comparison with C or physical hardware qualification.

K5.1 permits 16 entries including directories, 64-byte relative paths and 128-byte single-line text. The host caps one input line at 4,096 bytes and drains longer lines. The command parser never passes a user path to the host filesystem. Use trusted local builds and test volumes.

The native history model and Rust session each have a 4,096-step comparison test. The emulator suite runs four reader-related boots per optimization level. It seeds the sample, probes malformed commands and directory reads, checks the 146-turn dialogue, then tries an unmarked volume. Compare `kernel/build/dialogue-O2.txt` and `dialogue-O2.expected`. The raw protocol checks rejection, rollover and reset. Its transcript is `kernel/build/shell-reader-wire-O2.serial`. The suite compares both optimization levels and checks that the input volumes are byte-identical after each reader test.
