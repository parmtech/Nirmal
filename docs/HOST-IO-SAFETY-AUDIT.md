# Hosted I/O audit — 2026-12-13

Baseline c80b561d94fb569971fabfc1f369165873dc833c. Source inspection found process-shared write buffer, write registration state and read arena updated without synchronization. The language permits native threads and hosted I/O; atomic-only user storage does not protect C runtime globals.

Serialize complete writes and buffer flushing with the POSIX stdout stream lock. Serialize whole input lines and their immutable arena allocation with the stdin lock. No simultaneous stdin/stdout locks; release on all normal/error paths. Preserve existing buffered output, UTF-8 checks, signed return conventions, line/arena boundaries, and libc-only linking for single-threaded programs. This does not claim async-signal/cancellation safety or arbitrary concurrent process-exit safety.

Append used a blocking open before rejecting a FIFO via fstat. Add O_NONBLOCK (regular-file behavior unchanged); retain O_NOFOLLOW and fstat validation. This is not a filesystem sandbox or a general path-race solution.

Dedicated host regression tests use actual C runtime with 8 pthreads, 16,384 fixed-size writes, 512 distinct retained input views and non-regular append cases; external wall-clock deadlines catch hangs. GCC/Clang 18 O0/O2 plus ASan/UBSan jobs. Not yet verified at commit creation; full compiler CI also required. No local full repo clone/toolchain available; no claim of passing until CI returns.

Remaining: input arena/path/file-size limits, error reporting for buffered stdout, filesystem durability after rename, hostile path races, broader thread/cancellation contract and real-hardware validation. Preserve current experimental ABI.
