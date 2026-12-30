# lib/path + lib/compress (NIR-LIB-05/08 basics)

Spellings PROPOSED. Freestanding, no allocation, fixed
single-instance buffers, explicit failure results.

## lib/path/path_norm.nirmal (module `ਰਸਤਾਕੰਮ`)

Lexical normalization + stem — the pieces missing from
lib/std (basename/parent/extension/is-absolute/join and
hosted file IO already existed there). Output buffer
1024 bytes, at most 64 components. Duplicate separators
and `.` collapse, `..` pops the previous normal
component, `..` at an absolute root is dropped, leading
relative `..` is kept, empty relative result is `.`,
empty absolute result is `/`. Purely lexical: no
filesystem or symlink claim. `ਰਸਤਾਤਣਾ` gives the stem
(basename without final extension; `.hidden` keeps its
name). Evidence: `path_norm_test.nirmal` exit 42.

## lib/compress/rle_lz.nirmal (module `ਸੰਕੋਚ`)

RLE (PackBits) + LZ77 basics; compression did not exist
in the tree. Input <= 1024 bytes, output <= 2048.
Decoders take an explicit maximum output size
(decompression-bomb cap); over-cap, truncated, bad-tag,
and back-reference-before-output streams return -1 with
output length reset to 0. LZ: tag 0 literal, tag 1
back-reference (offset 1..255, length 3..18), greedy
encoder, window 255. Not claimed: DEFLATE/gzip/zlib
compatibility, streaming, multi-instance state.
Evidence: `rle_lz_test.nirmal` exit 42 (exact RLE
encoding, roundtrips, bomb/truncation rejects).
