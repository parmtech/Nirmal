# ਨਿਰਮਲ ਨਾਲ ਪੰਜਾਬੀ ਵਿੱਚ ਗੱਲਬਾਤ

ਇਸ ਪਰਖ ਵਿੱਚ ਦੋ ਚੀਜ਼ਾਂ ਹਨ, ਕੱਪ ਤੇ ਚਾਹ। ਇੱਕ ਵਾਰ ਇੱਕ ਵਾਕ ਲਿਖੋ ਤੇ Enter ਦਬਾਓ।
ਜੇ ਤੁਸੀਂ ਸਿਰਫ਼ ‘ਮੇਰਾ ਏ’ ਲਿਖੋ ਤਾਂ ਨਿਰਮਲ ਪੁੱਛੇਗੀ ਕਿ ਕਿਹੜੀ ਚੀਜ਼ ਦੀ ਗੱਲ ਕਰ ਰਹੇ ਓ।
‘ਕੱਪ’ ਲਿਖ ਦਿਓ। ਜੇ ਤੁਹਾਡਾ ਮਤਲਬ ਚਾਹ ਸੀ ਤਾਂ ਅਗਲੀ ਲਾਈਨ ਉੱਤੇ ‘ਨਹੀਂ, ਚਾਹ’ ਲਿਖ ਕੇ ਗੱਲ ਸੋਧ ਲਓ।

## Run the offline example

On x86-64 Linux, extract the complete Actions artifact. Run these commands from its root.

~~~sh
chmod +x results/nirmal-punjabi
./results/nirmal-punjabi
~~~

From a source checkout with Cargo and Rust installed, run the following instead.

~~~sh
cargo run --offline --locked --release --manifest-path compiler/Cargo.toml --example nirmal-punjabi
~~~

The demo reads one UTF-8 line at a time. It uses a fixed in-memory catalog. It does not read your files, execute commands, send data over the network or listen to a microphone. Exit with `/quit` or EOF.

## Try a correction

| ਤੁਸੀਂ ਲਿਖੋ | ਨਿਰਮਲ ਦਾ ਜਵਾਬ |
| --- | --- |
| ਮੇਰਾ ਏ | ਕਿਹੜੀ ਚੀਜ਼ ਦੀ ਗੱਲ ਕਰ ਰਹੇ ਓ, ਕੱਪ ਜਾਂ ਚਾਹ? |
| ਕੱਪ | ਤੁਹਾਡੇ ਮੁਤਾਬਕ ਕੱਪ ਤੁਹਾਡਾ ਏ। |
| ਨਹੀਂ, ਚਾਹ | ਤੁਹਾਡੇ ਮੁਤਾਬਕ ਚਾਹ ਤੁਹਾਡੀ ਏ। |
| ਕੱਪ ਕਿਹਦਾ ਏ? | ਇਸ ਬਾਰੇ ਮੈਨੂੰ ਕੋਈ ਪਿਛਲੀ ਗੱਲ ਯਾਦ ਨਹੀਂ। |
| ਚਾਹ ਕਿਹਦੀ ਆ? | ਤੁਸੀਂ ਕਿਹਾ ਸੀ ਕਿ ਚਾਹ ਤੁਹਾਡੀ ਏ। |

The workflow checks all five replies byte for byte. Next try the following lines.

~~~text
ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ
ਇਹ ਚਾਹ ਦਾ ਕੱਪ ਮੇਰਾ ਹੈ।
ਮੇਰਾ ਏ
ਇਹ ਚਾਹ ਮੇਰੀ ਆ
ਇਹ ਮੇਰੀ ਨਹੀਂ
ਚਾਹ ਕਿਹਦੀ ਆ?
ਕੱਪ ਕਿਹਦਾ ਏ?
~~~

After the denial, the answer about tea reflects the denial. The claim about the cup survives.
Use `ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ` or `/reset` to clear reports, focus, corrections and pending questions.
The speaker, explicit language preferences and available objects stay the same.

## Whose claim?

The default speaker can say `ਮੇਰਾ ਏ`, `mera ae` or `میرا اے`. If the owner is unclear, try replying `ਮੈਂ` to specify yourself. Change the interpretation for the next demonstration by starting a fresh process with these optional flags.

| Command line option | Meaning in this session |
| --- | --- |
| `--group` | A group is known. Try `ਮਹਾਰਾਜ, ਇਹ ਕੱਪ ਸਾਡਾ ਹੈ`. |
| `--das-self` | The speaker uses `ਦਾਸ` as a self-reference. Try `ਇਹ ਕੱਪ ਦਾਸ ਦਾ ਹੈ`. |
| `--das-other` | A different person named Das is salient. The same utterance refers to that person. |
| Both Das options or neither | A unique claimant cannot be inferred. Request clarification. |

These settings supply context. No voice identity is inferred. The library also exposes explicit personal or collective interpretations of `ਆਪਣਾ` and a personal reading of `ਸਾਡਾ`. A claim grants no permissions. Answers quote prior claims and denials, which can disagree.

## File references across scripts

~~~text
ਫਾਈਲ "ਨੋਟ" ਖੋਲ੍ਹ ਦੇ
ਫਾਈਲ "ਚਿੱਠੀ" ਖੋਲ੍ਹ ਦੇ
Ehnu open kar deo
ایہنوں کھول دے۔
ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ
ਇਹ ਨਾ ਮਿਟਾਈਂ
~~~

The first two lines select the imaginary names in order. Both subsequent requests point at ਚਿੱਠੀ. The previous-file request switches back to ਨੋਟ and the final prohibition concerns ਨੋਟ. If the demo asks for a filename, reply with the exact name in straight double quotes. This example recognizes a request without performing it.

## Application contract

- Use [Dialogue](../compiler/src/punjabi/session.rs) for a sequence of turns. Use [interpret](../compiler/src/punjabi/mod.rs) for a single utterance. The compiler syntax and the K5.1 guest shell are unchanged.
- Give each speaker and catalog snapshot a separate session. Supply unique IDs, explicit noun bindings and only the file IDs visible to that speaker. Create a fresh session if the speaker, visibility, catalog or ID assignments change. Never use a claim or a resolved reference to authorize access.
- The most recent 16 resolved statements are retained. Queries return the latest matching statement for each claimant in that window. A correction can replace only the immediately preceding statement. Explicit claims and denials set the object focus. A question leaves that focus untouched. An initial named “whose” question can supply the noun for the very next answer when there is no focus.
- A clarification consumes at most the next reply. A different complete utterance starts a new interpretation. Unknown or invalid input expires pending questions and corrections. A stale or duplicate selected ID requires clarification. Repeating a file mention preserves the previous distinct file.
- Each turn accepts at most 4,096 UTF-8 bytes excluding the line ending. Unrecognized constructions including compound requests, negative questions, quoted commands and reported speech abstain. Words are matched by a closed grammar. Quoted file names retain case, spacing and Unicode bytes.
- This is a research prototype for typed text. Its examples are authored regression checks. They do not measure dialect coverage, general conversational accuracy or speech recognition.

## Reproduce the checks

~~~sh
cargo test --manifest-path compiler/Cargo.toml --offline --locked --test natural_punjabi -- --nocapture
cargo test --manifest-path compiler/Cargo.toml --offline --locked --lib punjabi::
cargo test --manifest-path compiler/Cargo.toml --offline --locked --example nirmal-punjabi
~~~

The [dialogue corpus](../compiler/tests/fixtures/dialogue.tsv) has 63 turns in 11 separate scenes. Each scene starts from a clean context. The [integration tests](../compiler/tests/natural_punjabi.rs) check reference selection, denials, conflicting claims, corrections, speaker isolation, input limits and reset. Additional cases exercise the [claim grammar](../compiler/src/punjabi/claims.rs) and [file grammar](../compiler/src/punjabi/files.rs). The research goals remain in [RFC v0.9](spec/NATURAL-PUNJABI-v0.9.md) and [RFC v0.10](spec/PUNJABI-LINGUISTIC-COVERAGE-v0.10.md).
