# ਨਿਰਮਲ ਨਾਲ ਪੰਜਾਬੀ ਵਿੱਚ ਫ਼ਾਈਲ ਬਣਾਓ ਤੇ ਲਿਖੋ

ਪਹਿਲਾਂ ਫ਼ਾਈਲ ਦਾ ਨਾਂ ਦੱਸੋ। ਫਿਰ ਤੁਸੀਂ “ਇਹਦੇ ਵਿੱਚ ਲਿਖ ਦੇ” ਜਾਂ “ਇਹਦੀ ਕਾਪੀ ਬਣਾ ਦੇ” ਕਹਿ ਸਕਦੇ ਓ। ਨਿਰਮਲ ਹਰ ਸੋਧ ਤੋਂ ਪਹਿਲਾਂ ਨਾਂ ਤੇ ਕੰਮ ਦੋਵੇਂ ਵਿਖਾਉਂਦੀ ਏ। ਗੱਲ ਠੀਕ ਲੱਗੇ ਤਾਂ ਅਗਲੀ ਲਾਈਨ ਉੱਤੇ `ਹਾਂ` ਲਿਖੋ। ਗੱਲ ਬਦਲਣੀ ਹੋਵੇ ਤਾਂ ਉੱਥੇ ਹੀ ਨਵਾਂ ਨਾਂ ਜਾਂ ਲਿਖਤ ਦੇ ਦਿਓ। ਸੋਧਿਆ ਹੋਇਆ ਕੰਮ ਵੀ ਮਨਜ਼ੂਰੀ ਲੈ ਕੇ ਹੀ ਹੋਵੇਗਾ।

**ਧਿਆਨ ਰੱਖੋ** ਕਿ ਲਿਖਣ ਨਾਲ ਫ਼ਾਈਲ ਦੀ ਸਾਰੀ ਪੁਰਾਣੀ ਲਿਖਤ ਬਦਲ ਜਾਂਦੀ ਏ। ਖ਼ਾਲੀ ਲਿਖਤ `""` ਦੀ ਪੁਸ਼ਟੀ ਕਰੋਗੇ ਤਾਂ ਫ਼ਾਈਲ ਖ਼ਾਲੀ ਹੋ ਜਾਵੇਗੀ।

## ਪਹਿਲੀ ਵਾਰੀ ਚਲਾ ਕੇ ਵੇਖੋ

Linux x86-64 ਉੱਤੇ QEMU ਤੇ SeaBIOS ਚਾਹੀਦੇ ਨੇ। GitHub Actions ਦੀ ਸਫਲ ਬਿਲਡ ਦੀ ਪੂਰੀ ZIP ਖੋਲ੍ਹੋ। ਉਸ ਫੋਲਡਰ ਵਿੱਚ ਇਹ ਚਲਾਓ। ਨਵੀਂ ਡਿਸਕ ਲਈ ਅਜਿਹਾ ਨਾਂ ਰੱਖੋ ਜੋ ਪਹਿਲਾਂ ਕਿਸੇ ਫ਼ਾਈਲ ਦਾ ਨਾ ਹੋਵੇ।

~~~sh
(cd results && sha256sum -c SHA256SUMS)
(cd kernel/build && sha256sum -c SHA256SUMS)
chmod +x results/nirmal-reader
./results/nirmal-reader --edit --save-as my-nirmal.img
~~~

ਹੇਠਾਂ ਹਰ ਲਾਈਨ ਵੱਖਰੀ ਵਾਰੀ ਏ। ਪਹਿਲਾਂ “ਡਾਕ” ਨਾਂ ਸੁਝਾਇਆ, ਫਿਰ “ਚਿੱਠੀ” ਕਰ ਦਿੱਤਾ। ਕਾਪੀ ਬਣਨ ਮਗਰੋਂ “ਇਹਦਾ” ਉਸ ਕਾਪੀ ਵੱਲ ਇਸ਼ਾਰਾ ਕਰਦਾ ਏ। “ਕੰਮ” ਫੋਲਡਰ ਪਹਿਲਾਂ ਹੀ ਟੈਸਟ ਡਿਸਕ ਵਿੱਚ ਏ।

~~~text
"ਘਰ" ਨਾਂ ਦਾ ਫੋਲਡਰ ਬਣਾ ਦੇ
ਹਾਂ
"ਘਰ/ਡਾਕ" ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਬਣਾ ਦੇ
ਨਹੀਂ, ਨਾਂ "ਘਰ/ਚਿੱਠੀ"
ਹਾਂ ਜੀ
ਇਹਦੇ ਵਿੱਚ "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ" ਲਿਖ ਦੇ
ਹਾਂ
ਇਹਦੀ ਕਾਪੀ "ਨਕਲ" ਬਣਾ ਦੇ
ਹਾਂ
ਇਹਦਾ ਨਾਂ "ਕੰਮ/ਦੂਜੀ" ਰੱਖ ਦੇ
ਹਾਂ
ਇਹਦੇ ਵਿੱਚ "draft" ਲਿਖ ਦੇ
ਨਹੀਂ, ਲਿਖਤ "ਪੰਜਾਬੀ ੧੨੩"
ਹਾਂ
/quit
~~~

“ਡਿਸਕ ਦੀ ਨਵੀਂ ਕਾਪੀ ਸੰਭਾਲ ਲਈ।” ਆਉਣ ਮਗਰੋਂ [ਪੜ੍ਹਨ ਵਾਲੇ ਮੋਡ](PUNJABI-READER.md) ਵਿੱਚ ਨਵੀਂ ਡਿਸਕ ਖੋਲ੍ਹੋ।

~~~sh
./results/nirmal-reader --disk my-nirmal.img
~~~

~~~text
ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ
"ਘਰ/ਚਿੱਠੀ" ਪੜ੍ਹੋ
"ਕੰਮ/ਦੂਜੀ" ਪੜ੍ਹੋ
/quit
~~~

ਪਹਿਲੀ ਫ਼ਾਈਲ ਵਿੱਚ “ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ” ਤੇ ਦੂਜੀ ਵਿੱਚ “ਪੰਜਾਬੀ ੧੨੩” ਪੜ੍ਹਨ ਨੂੰ ਮਿਲੇਗਾ। ਅਗਲੀ ਸੋਧ ਲਈ `--disk my-nirmal.img --edit --save-as next.img` ਵਰਤੋ।

## ਹੋਰ ਕਿਹੜੇ ਤਰੀਕੇ ਚੱਲਦੇ ਨੇ?

| ਤੁਸੀਂ ਲਿਖੋ | ਕੀ ਹੋਵੇਗਾ |
| --- | --- |
| `file "ਚਿੱਠੀ" bna de` | ਨਿਰਮਲ ਨਵੀਂ ਫ਼ਾਈਲ ਦਾ ਨਾਂ ਪੁੱਛ ਕੇ ਪੱਕਾ ਕਰੇਗੀ। |
| `ehde vich "ਮਿਟਾ ਦੇ" likh de` | “ਮਿਟਾ ਦੇ” ਲਿਖਤ ਵਜੋਂ ਰੱਖਣ ਦੀ ਪੁਸ਼ਟੀ ਮੰਗੇਗੀ। |
| `लिखो "ਨੋਟ" "ਕੱਲ੍ਹ ਮਿਲਾਂਗੇ"` | “ਨੋਟ” ਦੀ ਸਾਰੀ ਲਿਖਤ ਬਦਲਣ ਬਾਰੇ ਪੁੱਛੇਗੀ। |
| `ਹਾਂ ਜੀ`, `haan`, `ہاں` ਜਾਂ `हाँ जी` | ਹੁਣੇ ਵਿਖਾਇਆ ਕੰਮ ਪੱਕਾ ਹੋਵੇਗਾ। |
| `ਨਹੀਂ` | ਪਿਛਲੀ ਪੇਸ਼ਕਸ਼ ਰੱਦ ਹੋ ਜਾਵੇਗੀ। |
| `ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ` ਜਾਂ `/reset` | ਪਿਛਲੇ ਹਵਾਲੇ ਭੁੱਲ ਜਾਣਗੇ। ਹੋ ਚੁੱਕੀਆਂ ਸੋਧਾਂ ਕਾਇਮ ਰਹਿਣਗੀਆਂ। |

ਜੇ ਹਵਾਲਾ ਸਾਫ਼ ਨਾ ਹੋਵੇ ਤਾਂ ਨਿਰਮਲ ਪੂਰਾ ਨਾਂ ਮੰਗੇਗੀ। ਮਿਸਾਲ ਵਜੋਂ `ਲਿਖੋ "ਨੋਟ" "ਕੱਲ੍ਹ ਮਿਲਾਂਗੇ"` ਲਿਖੋ। ਕਿਸੇ ਹੋਰ ਗੱਲ ਮਗਰੋਂ ਪੁਰਾਣੀ ਪੇਸ਼ਕਸ਼ ਲਈ “ਹਾਂ” ਨਹੀਂ ਚੱਲੇਗੀ।

## ਲਿਖਤ ਤੋਂ ਫ਼ਾਈਲ ਚੁਣੋ

ਉੱਪਰਲੀ ਮਿਸਾਲ ਮਗਰੋਂ ਨਵੀਂ ਡਿਸਕ ਨੂੰ ਸੋਧ ਵਾਲੇ ਮੋਡ ਵਿੱਚ ਖੋਲ੍ਹ ਕੇ ਇਹ ਅਜ਼ਮਾਓ।

~~~text
ਲਿਖਤ ਵਿੱਚ "ਪੰਜਾਬੀ" ਲੱਭੋ
ਦੂਜੀ ਵਾਲੀ
ਇਹਦੇ ਵਿੱਚ "ਕੱਲ੍ਹ ਮਿਲਾਂਗੇ" ਲਿਖ ਦੇ
ਨਹੀਂ
~~~

ਪਹਿਲਾਂ “ਕੰਮ/ਚਿੱਠੀ” ਤੇ ਫਿਰ “ਕੰਮ/ਦੂਜੀ” ਮਿਲੇਗੀ। “ਦੂਜੀ ਵਾਲੀ” ਨਾਲ ਨਿਰਮਲ “ਕੰਮ/ਦੂਜੀ” ਪੜ੍ਹਨ ਬਾਰੇ ਪੁੱਛੇਗੀ। ਅਗਲੀ ਲਾਈਨ ਨਾਲ ਗੱਲ ਲਿਖਣ ਵੱਲ ਬਦਲ ਗਈ। ਨਿਰਮਲ ਉਸੇ ਫ਼ਾਈਲ ਦੀ ਸੋਧ ਵਿਖਾਏਗੀ। “ਨਹੀਂ” ਨਾਲ ਸੋਧ ਰੱਦ ਹੋ ਜਾਵੇਗੀ। ਖੋਜ ਕਰਨ ਜਾਂ ਨਾਂ ਚੁਣਨ ਨਾਲ ਪੜ੍ਹੀਆਂ ਫ਼ਾਈਲਾਂ ਦੀ ਸੂਚੀ ਨਹੀਂ ਬਦਲਦੀ।

## Scope and storage

- The default executable starts the read-only V3 guest. Only `--edit` starts the V3 editor guest. This is an offline text prototype with a bounded set of Punjabi and mixed-script forms. It has no microphone, speech model or general conversation engine.
- Use a trusted, closed, regular 1 MiB K5.1 test image. The bundled input is `kernel/build/reader-demo.img`. The guest works on a private temporary copy. Without `--save-as`, the changes last only for this session. Guest paths only refer to entries inside the test image.
- On clean `/quit` or EOF, an unanswered proposal expires. After successful guest shutdown, `--save-as` publishes the whole edited image at a new name. The output directory must already exist and support hard links. The host stages the complete image with mode 0600 on that filesystem, then links it without replacing an existing name. A failed export cannot be resumed.
- The store holds 16 entries including folders. Use an exact relative path of up to 64 UTF-8 bytes with existing parent folders. Text is a single line of up to 128 UTF-8 bytes. Use straight double quotes around each argument. Embedded double quotes, control characters, empty path components and dot segments are unsupported. File transfers require a regular source and an unused destination. This mode supports neither deletion nor app launch.

## Implementation and verification

The Rust [session](../compiler/src/punjabi/editor.rs) and [grammar](../compiler/src/punjabi/editor/grammar.rs) recognize a proposal and validate it against the private catalogue. The CLI displays the full target and requested operation. Only an affirmative next turn submits the edit. Correcting the proposed destination or text replaces the preview. Approval is enforced by the host UI. Direct use of the trusted serial protocol bypasses that UI.

The V3 guest announces `NIRMAL_EDITOR_V3`. It retains the reader commands `L`, `Rnn`, `Snn` (scan), `H`, `Z` and `Q`. Each edit frame consists of a one-byte operation, two ASCII decimal digits for the first path's **byte** count (01–64), the path bytes, any second argument, and LF. The guest replies `OK` or `ERR`.

| Operation | First path | Remaining bytes before LF |
| --- | --- | --- |
| `N` | New empty file | None |
| `D` | New folder | None |
| `W` | Existing file | Replacement text, possibly empty |
| `C` | Existing file | Destination of copy |
| `M` | Existing file | New path for move or rename |

Native [Nirmal code](../kernel/editor.nirmal) decodes the operation and byte count in ring 3. The C adapter sends a bounded request to the supervisor for validation and persistence. Structural edits invalidate ordinals, so the guest clears read history and the host verifies the refreshed catalogue and history. Replacing text preserves read order. The latest successfully edited file becomes available for a follow-up reference.

To build from source, run the [full kernel tests](../kernel/README.md#run-the-probes) from the checkout root. Use `compiler/target/release/examples/nirmal-reader` in place of `./results/nirmal-reader`. The full run creates the sample disks.

At each of O0 and O2, [the integration test](../kernel/editor_test.py) boots four times for raw frames, a 53-turn editing session, an eight-turn read-only check and refusal of an unmarked disk. It checks both bank CRCs and generation counters, exactly six changes, unchanged input, export collisions and byte-identical exports across builds. The automated example deliberately stores the words “ਮਿਟਾ ਦੇ” in the copy. Inspect `kernel/build/editor-demo.img`, `editor-dialogue-O2.input`, `editor-dialogue-O2.txt`, `editor-reopen-O2.txt` and `status.log` in the build directory.


## Related search

`ਅਰਥ ਤੋਂ "hello" ਲੱਭੋ` and `find related "hello" in files` use the same bounded dictionary search as the reader. An intervening related search cancels pending edit approval and clears edit focus; no mutation is authorized by search results. Confirm a new edit separately. The independent exported-volume test also checks related search after reopening. See [reader guide](PUNJABI-READER.md).

Compound dictionary searches use the same two-term AND/OR grammar as the reader. A known ambiguous term produces a clarification before scanning and invalidates any pending edit approval. The immediate next reply may choose an explicit sense or a reviewed short cue. Any intervening edit or unrelated turn expires the question. Neither an ordinal nor a bare yes authorizes an action.

Completed searches can be repeated or have a unique term replaced, as in the reader. An edit proposal clears the saved search recipe, including when the edit is rejected. Repeating a search never approves an edit or writes data.
