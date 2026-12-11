# ਨਿਰਮਲ ਨਾਲ ਫ਼ਾਈਲ ਪੜ੍ਹੋ

ਇੱਥੇ ਨਿਰਮਲ ਆਪਣੇ ਟੈਸਟ ਸਿਸਟਮ ਦੀਆਂ ਛੋਟੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹਦੀ ਏ। ਤੁਸੀਂ ਇੱਕ ਵਾਰੀ ਇੱਕ ਵਾਕ ਲਿਖ ਸਕਦੇ ਓ। ਆਪਣੇ ਕੰਪਿਊਟਰ ਦੀਆਂ ਹੋਰ ਫ਼ਾਈਲਾਂ ਇਸ ਸੂਚੀ ਵਿੱਚ ਨਹੀਂ ਆਉਂਦੀਆਂ।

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
2. The Rust parser checks the whole typed line, with selected Gurmukhi, Roman, Shahmukhi and mixed phrases. It preserves quoted names exactly. A direct imperative with an explicit name may read immediately. Questions about contents and all inferred references require confirmation, including a single available candidate. Unsupported, negated and multi-action requests cannot cause a read.
3. “ਇਹ” uses the last successful read. “ਪਿਛਲੀ” uses the previous distinct one. “ਉਹ” needs a choice if multiple files exist. Selection by number or quoted name leads to a question. Confirmation is valid for the very next turn only. A new speaker or disk requires a fresh process. The speaker is the person at the terminal. This is a dialogue convention, not identity verification.
4. Only `L`, `R00` through `R15`, and `Q` cross the serial link. The file index includes directories, whereas the displayed numbers count only files. The compiled [Nirmal decoder](../kernel/reader.nirmal) in ring 3 checks the command. The C adapter resolves the visible slot and uses the guest file service. The supervisor permits only listing and reading through that service. The reader image omits the app launcher and volume commit code.
5. The guest returns hex-encoded UTF-8. The host validates lengths and rejects control characters, line separators and directional formatting marks. Text is printed as data, including a sample containing `ਮਿਟਾ ਦੇ`. Normal shutdown checks the command count, zero changes, zero launched apps, restored frames and status 45. An unmarked volume must be refused with guest status 65.

## Scope and evidence

This is a typed, rule-based research interface. It has no microphone input, general dialect recognition, cloud dependency or unrestricted shell. The CPU executes native code. The host resolves the Punjabi wording. The guest handles the bounded file requests. There is no performance comparison with C or physical hardware qualification.

K5.1 permits 16 entries including directories, 64-byte relative paths and 128-byte single-line text. The host caps one input line at 4,096 bytes and drains longer lines. The command parser never passes a user path to the host filesystem. Use trusted local builds and test volumes.

The suite runs four additional boots per optimization level. It seeds the sample, probes malformed commands and directory reads, checks the full dialogue, then tries an unmarked volume. Compare `kernel/build/dialogue-O2.txt` and `dialogue-O2.expected`. The raw protocol transcript is `kernel/build/shell-reader-wire-O2.serial`. The suite compares both optimization levels and checks that the input volumes are byte-identical after each reader test.
