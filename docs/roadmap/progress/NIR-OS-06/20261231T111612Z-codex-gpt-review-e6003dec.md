# NIR-OS-06 — GPT array bounds and integration review

- Blueprint: v1
- Event: CORRECTION
- Earlier event: `20261231T100554Z-kernel-driver-gpt-5c6f7a34.md`
- Scope: Bounded primary GPT header and partition entry array for 512-byte logical blocks.
- Base: `fe008ac758f338c9a6a334ab578f63de35837fe7`
- Tested revision: `ad8895fcaee47514ce9c9db3d487a5741af8664b`
- Integrated main: `b1e59cc558c7c01012a93a33e3084f99b39d831c` via [#538](https://github.com/parmtech/Nirmal/pull/538)

Integrated UDP and GPT at 58 library cases. The validator now accepts up to 128 entries of 128 bytes, checks reserved space on both sides of the usable LBA interval, rejects oversized CRC ranges before arithmetic, and avoids recomputing CRCs during each partition comparison. The new tests exercise both array boundaries, CRC range checks and the full-size normal table. Pure-kit passed 58/58 with byte-identical bootstrap and zero differential mismatches. [Exact-head CI](https://github.com/parmtech/Nirmal/actions/runs/52952380388) · [UEFI GPT layout](https://uefi.org/specs/UEFI/2.11/05_GUID_Partition_Table_Format.html)

Block I/O, backup-header recovery, filesystem persistence and hardware qualification remain open.
