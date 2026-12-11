# ਨਿਰਮਲ K5 • Punjabi serial console

ਪਹਿਲਾਂ `ਮਦਦ` ਲਿਖੋ ਤੇ Enter ਦਬਾਓ। ਫਿਰ ਹੇਠਾਂ ਦਿੱਤੇ ਹੁਕਮ ਇੱਕ-ਇੱਕ ਕਰਕੇ
ਚਲਾਓ। ਜੇ ਤੁਸੀਂ RAM ਵਾਲਾ ਟਰਮੀਨਲ ਬੰਦ ਕਰ ਦਿੰਦੇ ਹੋ ਤਾਂ ਉਸ ਦੀਆਂ ਫਾਈਲਾਂ
ਵੀ ਮਿਟ ਜਾਣਗੀਆਂ। ਲਿਖਤ ਸੰਭਾਲਣ ਲਈ ਪਹਿਲੀ ਵਾਰ `--new` ਤੇ ਅਗਲੀ ਵਾਰ
ਉਸੇ ਫਾਈਲ ਨਾਲ `--disk` ਵਰਤੋ।

## Try it

Use an x86-64 Linux host with Python 3, `qemu-system-x86_64` and SeaBIOS.
Use a UTF-8 terminal with Gurmukhi input or paste the commands. The host
keyboard is connected through the virtual serial port. The guest does not
have a physical keyboard driver or a graphical desktop.

Extract the complete GitHub Actions artifact and run from the folder
containing `kernel/`. The launcher uses the optimized guest image by
default. For a source checkout, first follow the [build steps](README.md#run-the-probes)
with `bash kernel/smoke.sh --build-only`.

~~~sh
python3 -B kernel/terminal.py
~~~

This default session runs in RAM. Try these lines in order. The program
named `ਹਿਸਾਬ` is a second Nirmal executable. It adds the integers from
1 through 100 and returns `5050` to the shell.

~~~text
ਜਾਣਕਾਰੀ
ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"
ਫਾਈਲ ਬਣਾਓ "ਕੰਮ/ਮੇਰਾ ਨਾਂ"
ਲਿਖੋ "ਕੰਮ/ਮੇਰਾ ਨਾਂ" "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"
ਫਾਈਲਾਂ ਵਿਖਾਓ
ਫਾਈਲ ਖੋਲ੍ਹੋ "ਕੰਮ/ਮੇਰਾ ਨਾਂ"
ਪ੍ਰੋਗਰਾਮ ਚਲਾਓ "ਹਿਸਾਬ"
ਬੰਦ ਕਰੋ
~~~

For persistence, start a separate session with a new image. The launcher
refuses to overwrite an existing file.

~~~sh
python3 -B kernel/terminal.py --new nirmal.img
~~~

Enter the same example, including the final exit command. Then reopen
that image using the following command.

~~~sh
python3 -B kernel/terminal.py --disk nirmal.img
~~~

~~~text
ਪੜ੍ਹੋ "ਕੰਮ/ਮੇਰਾ ਨਾਂ"
ਮਿਟਾਓ "ਕੰਮ/ਮੇਰਾ ਨਾਂ"
ਮਿਟਾਓ "ਕੰਮ"
ਬਾਹਰ
~~~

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
| Delete a file or empty directory | `ਮਿਟਾਓ "ਕੰਮ/ਨੋਟ"` | `rm "d/a"` |
| Run the built-in sum program | `ਚਲਾਓ "ਹਿਸਾਬ"` | `run "calc"` |
| End the session | `ਬੰਦ ਕਰੋ` | `exit` |

- [shell.nirmal](shell.nirmal) matches a fixed vocabulary with explicit
  aliases. For example, `ਪੜ੍ਹੋ`, `ਖੋਲ੍ਹੋ` and `ਫਾਈਲ ਖੋਲ੍ਹੋ` all select
  read. It also accepts both ways to encode the dotted Punjabi F in
  the supported `ਫ਼ਾਈਲ` spellings. No network or AI service is involved.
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
- The fixed owners are PID 1 and PID 2. Listing filters by owner and
  access checks include ancestors. This is a small test of ownership.
  It does not implement user accounts, groups or a general permissions model.

## What runs where

The [loader](loader.c) enters the shell in ring 3 using the same
[process boundary](USERSPACE.md) as K4. The shell has its own zeroed
data page for Nirmal storage. The [supervisor](console.c) keeps the
shell frame while it runs [calc.nirmal](calc.nirmal) under another CR3.
The child can only return its result via exit. It releases all four
frames before the shell resumes. Only the two embedded images can run.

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

## Disk layout and recovery tests

[volume_init.py](volume_init.py) creates an exclusive 1 MiB image.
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

[console_test.py](console_test.py) launches six fresh QEMU guests per
optimization level. It compares exact serial bytes and exit codes. The
sessions cover RAM commands, persistent saves, a read-only restart, a
damaged newest copy, a restart after deletion with repeated writes, and
refusal of an unmarked image. It corrupts only its own temporary image.
The other test programs cover [command parsing](shell_test.c),
[file operations](files_test.c) and [interrupted I/O](volume_test.c).
