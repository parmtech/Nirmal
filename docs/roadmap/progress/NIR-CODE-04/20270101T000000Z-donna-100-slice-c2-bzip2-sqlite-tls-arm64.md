# NIR-CODE-04 — 100% slice C2: bzip2/SQLite/TLS/ARM64 in Nirmal

Status: TESTED (CI gates below), not COMPLETE.
Stacked on #567 (base main 6e4d6da). Draft only.

Own Nirmal implementations created for the four named
slice-C blockers: bzip2 decompressor, SQLite file
writer/reader, TLS 1.3 record/AEAD/HKDF/hello layer,
Android ARM64 NativeActivity encoder + .so builder.
Parity: Python bz2 vectors, real sqlite3 opening the
emitted image (integrity ok, exact rows), RFC 8439 /
5869 / 8448 vectors, AArch64 encoding goldens.
Deleted: 0 of the 27 foreign files in mobile+dictionary;
streaming bzip2, SQLite indexes/overflow, X25519 +
certificates + sockets, and libandroid callback
behaviour are the exact remaining blockers. No merge,
publish, spend, signing or device run.
