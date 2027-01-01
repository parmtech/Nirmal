# ਨਿਰਮਲ K5.1 • Punjabi serial console

ਪਹਿਲਾਂ `ਮਦਦ` ਲਿਖੋ ਤੇ Enter ਦਬਾਓ। ਫਿਰ ਹੇਠਾਂ ਦਿੱਤੇ ਹੁਕਮ ਇੱਕ-ਇੱਕ ਕਰਕੇ
ਚਲਾਓ। ਜੇ ਤੁਸੀਂ RAM ਵਾਲਾ ਟਰਮੀਨਲ ਬੰਦ ਕਰ ਦਿੰਦੇ ਹੋ ਤਾਂ ਉਸ ਦੀਆਂ ਫਾਈਲਾਂ
ਵੀ ਮਿਟ ਜਾਣਗੀਆਂ। ਲਿਖਤ ਸੰਭਾਲਣ ਲਈ ਪਹਿਲੀ ਵਾਰ `--new` ਤੇ ਅਗਲੀ ਵਾਰ
ਉਸੇ ਫਾਈਲ ਨਾਲ `--disk` ਵਰਤੋ।

## Try it

Use an x86-64 Linux host with `qemu-system-x86_64` and SeaBIOS.
Use a UTF-8 terminal with Gurmukhi input or paste the commands. The host
keyboard is connected through the virtual serial port. The guest does not
have a physical keyboard driver or a graphical desktop.

Extract the complete GitHub Actions artifact and run from the folder
containing `kernel/`. The launcher uses the optimized guest image by
default. For a source checkout, first follow the [build steps](README.md#run-the-probes)
with `nirmal-self kernel-smoke <kit> <out>` (the console images
land in `<out>`; pass that directory to `kernel-terminal`).

~~~sh
nirmal-self kernel-terminal [build-dir]
~~~

This default session runs in RAM. Try these lines in order. When `ਸਲਾਮ` asks
`ਤੁਹਾਡਾ ਨਾਂ?`, type your name or press Enter for `ਦੋਸਤ`. The next
program, `ਹਿਸਾਬ`, adds 1 through 100 and returns `5050` to the shell.

~~~text
ਜਾਣਕਾਰੀ
ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"
ਫਾਈਲ ਬਣਾਓ "ਕੰਮ/ਮੇਰਾ ਨਾਂ"
ਲਿਖੋ "ਕੰਮ/ਮੇਰਾ ਨਾਂ" "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"
ਫਾਈਲਾਂ ਵਿਖਾਓ
ਫਾਈਲ ਖੋਲ੍ਹੋ "ਕੰਮ/ਮੇਰਾ ਨਾਂ"
ਚਲਾਓ "ਸਲਾਮ"
ਟੋਂਗ
ਪ੍ਰੋਗਰਾਮ ਚਲਾਓ "ਹਿਸਾਬ"
ਬੰਦ ਕਰੋ
~~~

For persistence, start a separate session with a new image. The launcher
refuses to overwrite an existing file.

~~~sh
nirmal-self kernel-terminal --new nirmal.img [build-dir]
~~~

Enter the same example, including the final exit command. Then reopen
that image using the following command.

~~~sh
nirmal-self kernel-terminal --disk nirmal.img [build-dir]
~~~

~~~text
ਨਾਂ ਬਦਲੋ "ਕੰਮ/ਮੇਰਾ ਨਾਂ" "ਕੰਮ/ਨੋਟ"
ਕਾਪੀ ਕਰੋ "ਕੰਮ" "ਨਕਲ"
ਲਿਜਾਓ "ਨਕਲ/ਨੋਟ" "ਘਰ"
ਲਿਖੋ "ਕੰਮ/ਨੋਟ" "ਨਵੀਂ ਲਿਖਤ"
ਪੜ੍ਹੋ "ਘਰ"
ਪੜ੍ਹੋ "ਕੰਮ/ਨੋਟ"
ਮਿਟਾਓ "ਨਕਲ"
ਬਾਹਰ
~~~

ਹੁਣ `ਘਰ` ਵਿੱਚ ਪਹਿਲੀ ਲਿਖਤ ‘ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ’ ਤੇ `ਕੰਮ/ਨੋਟ` ਵਿੱਚ ‘ਨਵੀਂ ਲਿਖਤ’
ਮਿਲੇਗੀ। ਦੂਜੇ ਨਾਂ ਵਿੱਚ ਪੂਰਾ ਰਾਹ ਲਿਖੋ। ਜੇ ਉਹ ਨਾਂ ਪਹਿਲਾਂ ਹੀ ਵਰਤਿਆ ਹੋਇਆ ਹੈ
ਤਾਂ ਕੋਈ ਫਾਈਲ ਨਹੀਂ ਬਦਲੇਗੀ।

Use a dedicated test image. Only one running guest should own it.
The guest can recover the previous valid copy after a damaged write.
A previous copy can retain deleted text. There is no encryption, secure
erasure or authentication. Keep personal data out of test images.

## Command reference

| Action | Punjabi | Short form |
| --- | --- | --- |
| Show help | `ਮਦਦ` | `help` |
| Show the storage mode | `ਸਿਸਟਮ ਦੀ ਜਾਣਕਾਰੀ ਵਿਖਾਓ` | `info` |
| List all owned paths | `ਫਾਈਲਾਂ ਵਿਖਾਓ` | `ls` |
| Make a directory | `ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"` | `mkdir "d"` |
| Create an empty file | `ਫਾਈਲ ਬਣਾਓ "ਕੰਮ/ਨੋਟ"` | `new "d/a"` |
| Replace its text | `ਲਿਖੋ "ਕੰਮ/ਨੋਟ" "ਚਾਹ"` | `write "d/a" "tea"` |
| Read | `ਫਾਈਲ ਖੋਲ੍ਹੋ "ਕੰਮ/ਨੋਟ"` | `cat "d/a"` |
| Rename | `ਨਾਂ ਬਦਲੋ "ਕੰਮ/ਨੋਟ" "ਕੰਮ/ਅੱਜ"` | `rename "d/a" "d/b"` |
| Move | `ਲਿਜਾਓ "ਕੰਮ/ਅੱਜ" "ਅੱਜ"` | `mv "d/b" "b"` |
| Copy a file or directory | `ਕਾਪੀ ਕਰੋ "ਕੰਮ" "ਨਕਲ"` | `cp "d" "e"` |
| Delete a file or empty directory | `ਮਿਟਾਓ "ਕੰਮ/ਨੋਟ"` | `rm "d/a"` |
| Run the built-in sum program | `ਚਲਾਓ "ਹਿਸਾਬ"` | `run "calc"` |
| Ask for a name | `ਚਲਾਓ "ਸਲਾਮ"` | `run "greet"` |
| End the session | `ਬੰਦ ਕਰੋ` | `exit` |

- [shell.nirmal](shell.nirmal) matches a fixed vocabulary with explicit
  aliases. For example, `ਪੜ੍ਹੋ`, `ਖੋਲ੍ਹੋ` and `ਫਾਈਲ ਖੋਲ੍ਹੋ` all select
  read. It also accepts both ways to encode the dotted Punjabi F in
  the supported `ਫ਼ਾਈਲ` spellings. No network or AI service is involved.
- Dialect/completive forms map to the same canonical operation:
  `ਵਖਾਓ` (list), `ਪੜ੍ਹ ਲਓ` / `ਪੜ੍ਹ ਲਵੋ` (read), `ਮਿਟਾ ਦਿਓ`
  (delete). `ਹਟਾਓ` / `ਹਟਾ ਦਿਓ` / `ਹਟਾ ਲਓ` are not delete aliases;
  they ask for clarification with no side effects. Use an explicit move
  or delete command only when that operation is intended. An unknown spelling never guesses: the shell asks
  `ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ? ਮਦਦ ਲਿਖੋ` and executes nothing. Negation
  (`ਨਾ` / `ਨਹੀਂ` / `ਮਤ`) anywhere in the command words also asks
  instead of executing. Delete is two-step: the first identical
  command asks `ਪੱਕਾ ਮਿਟਾਵਾਂ? ਉਹੀ ਹੁਕਮ ਫਿਰ ਲਿਖੋ` and executes
  nothing; repeating the same command confirms, and any other
  command cancels the pending delete. The lexicon grows only with verified forms;
  the two-page shell image is the current size budget.
- [shell.c](shell.c) separates commands and arguments. Use straight double
  quotes with spaces between arguments. Spaces inside quotes are preserved.
  There is no escape syntax inside a quoted command argument. A command
  can occupy at most 96 bytes and a whole input line at most 255. A NUL
  or an overlong line rejects the entire line.
- [files.c](files.c) has 16 slots shared by files and directories. Paths
  are byte-exact, relative UTF-8 up to 64 bytes total. Each parent must
  already exist. Empty components, dot components, control characters,
  quotes and spaces at either edge of a component are rejected. Each file
  stores up to 128 UTF-8 bytes of single-line text. Empty text clears a file.
  The limits count bytes. One Gurmukhi letter can require multiple bytes.
- Rename and move are the same operation. `ਨਾਮ ਬਦਲੋ`, `ਹਿਲਾਓ` and `mv`
  also work. Use `ਨਕਲ ਕਰੋ` or `cp` for a copy. Give two complete paths.
  The destination parent must exist and the new path must be unused.
  A directory includes all descendants. A destination inside the source
  directory is invalid. Every resulting path must fit. Moving reuses
  the existing slots. Copying requires one free slot per copied entry.
  The store checks the entire request before changing any slot. A disk
  session commits the whole transfer in one new snapshot.
- The fixed owners are PID 1 and PID 2. Listing filters by owner and
  access checks include ancestors. This is a small test of ownership.
  It does not implement user accounts, groups or a general permissions model.

## What runs where

The [loader](loader.c) enters the shell in ring 3 using the same
[process boundary](USERSPACE.md) as K4. The shell has its own zeroed
data page for Nirmal storage. The [supervisor](console.c) keeps the
shell frame while [calc.nirmal](calc.nirmal) or [greet.nirmal](greet.nirmal)
runs under another CR3. The calculator can only exit. The greeting
may also print and read lines. Neither child can submit file requests
or launch another program. The kernel reclaims and clears all five
child frames before resuming the shell. Only these embedded images run.

The [guest I/O adapter](app_io.c) implements `ਲਿਖੋ` with writes of up
to 128 bytes. It gives each `ਪੜ੍ਹੋ` call one of eight private slots per
launch. The serial line editor accepts up to 255 bytes, echoes input,
handles backspace and removes CR, LF or CRLF. It rejects other C0 controls.
Invalid UTF-8, a rejected line or exhausted slots end the child with
status 65. The shell reports `ਨਾਂ ਪੜ੍ਹਿਆ ਨਹੀਂ ਗਿਆ` and accepts another
command. A blank name is valid.
The same source uses the [Linux text adapter](../docs/PROTOTYPE.md#input-limits-and-linkage)
when compiled with `nirmal build`.

The guest ABI uses `int $0x80` with RAX as the service number. The kernel
checks the complete buffer against a single owned page with the required
access before dereferencing it. All user mappings stay fixed during a copy.

| Call | Request and result |
| --- | --- |
| 1 | Print up to 128 bytes at RDI with length RSI. |
| 3 | Exit with result RDI. |
| 4 | Read a line into a writable 255-byte buffer. Return its length without the newline. |
| 5 | Submit a 196-byte [file request](shell.h) in a writable page. Return the number of result bytes or a negative status. Each list call requests one ordinal. |
| 6 | Start the sum program with fresh pages and return its integer result. |
| 7 | Report architecture, privilege level, backing store and capacity. |
| 8 | Start the greeting with fresh pages and return its exit status. |

## Disk layout and recovery tests

`nirmal-self kernel-volume-init <image>` creates an exclusive 1 MiB image.
[volume.c](volume.c) accepts a QEMU IDE master of the expected size
only after checking the sector-zero marker. The two snapshots occupy
sectors 1–9 and 10–18. Each contains a header and eight payload sectors.
The payload has 16 slots of 256 bytes. Each slot includes four metadata
bytes, path and text fields and a 60-byte reserved tail.

The kernel validates generations, CRC32 checksums, UTF-8, unused bytes,
unique paths and directory relationships. It writes the inactive payload
and flushes it before committing the new header, flushing again and reading
back the result. On failure it stops the session. Reopen to determine
which complete generation is available. It never reformats on mount.

The console section of `nirmal-self kernel-smoke` launches eight fresh
QEMU guests. It compares exact serial bytes and exit codes. The
sessions cover interactive input and output in RAM, persistent saves,
a read-only restart, a damaged newest copy, repeated writes after deletion,
nested directory transfers, a restart with distinct original and copied
content, and refusal of an unmarked image. It corrupts only its own temporary image.
The other test programs cover [command parsing](shell_test.c),
[file operations](files_test.c) and [interrupted I/O](volume_test.c).
