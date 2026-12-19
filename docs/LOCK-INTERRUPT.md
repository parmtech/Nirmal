# Lock + interrupt context (v0.7-12)

Status: implemented subset, spellings PROPOSED. Sach: `STATUS.md`.

## Spinlock

One `ਪੂਰਨ੩੨` storage cell is the lock word (0 = unlocked,
zero-initialized storage is a valid unlocked lock):

| Call | Meaning |
|---|---|
| `ਤਾਲਾਬੰਦੋ(cell)` / `ਤਾਲਾਬੰਦ` | Blocking acquire: acq_rel CAS 0→1 loop with PAUSE (`ਘੁੰਮਸੰਕੇਤ`) between tries |
| `ਤਾਲਾਕੋਸ਼ਿਸ਼(cell)` / `ਤਾਲਾਪਰਖੋ` | Try-lock: one acq_rel CAS 0→1, returns `ਤਰਕ`, never blocks |
| `ਤਾਲਾਖੋਲ੍ਹੋ(cell)` / `ਤਾਲਾਖੋਲ੍ਹ` | Release: release store 0 |

No allocation, no runtime helper, no hidden lock fallback.
The lock is **not reentrant** and carries **no owner**:
releasing a lock you do not hold, or acquiring a lock you
already hold with `ਤਾਲਾਬੰਦੋ`, is a logic error (deadlock /
corruption) the checker does not yet prove away. Lock ordering
across multiple locks is the programmer's obligation in this
subset. Threaded storage remains atomic-only in the checker
(v0.4-19): holding a lock does not yet grant plain storage
access — that proof (lexical held-lock tracking) is future work,
not silently assumed.

## Interrupt context

A `ਰੁਕਾਵਟ ਕੰਮ` handler (v0.6-15, `x86_intrcc`) and every local
function it reaches by direct calls is **interrupt context**.
The checker rejects, directly or transitively:

- blocking lock acquire `ਤਾਲਾਬੰਦੋ` (if interrupted code holds
  the lock, this deadlocks — use `ਤਾਲਾਕੋਸ਼ਿਸ਼` and bail out);
- thread spawn / partition spawn / join (blocking wait);
- allocation, quota allocation, free;
- DMA transfer/completion;
- hosted IO/argv builtins (`ਪੜ੍ਹੋ`, `ਲਿਖੋ`, `ਫਾਈਲਪੜ੍ਹੋ`,
  `ਫਾਈਲਲਿਖੋ`, `ਫਾਈਲਜੋੜੋ`, `ਦਲੀਲ`, `ਦਲੀਲਗਿਣਤੀ`);
- calls to `ਬਾਹਰੀ` extern declarations (body unknown — fail
  closed), indirect/unknown calls, and calling another
  interrupt handler;
- recursion cycles (unbounded interrupt stack);
- constructing a `ਸਫਾਈ` droppable struct (destructor work).

Allowed: arithmetic, text-view operations, atomics, volatile
MMIO inside `ਅਸੁਰੱਖਿਅਤ`, fences, spin hint, try-lock, release,
and direct calls to local functions obeying the same rules.
A user-declared function shadowing a builtin name is an
ordinary local call and is checked transitively.

## Evidence

- `compiler/tests/fixtures/lock.nirmal`: try-lock contention
  exact, handler using try-lock only, 2 threads × 5000 locked
  increments = 10000, exit 42 at -O0/-O2/-O3 ×5 in CI
  (`sync_and_volatile_effects_same_at_both_opt_levels`).
- Negative tests in `compiler/src/check.rs`
  (`interrupt_context_restrictions_enforced`): blocking acquire
  direct + transitive, hosted IO, spawn, transitive join,
  recursion cycle, unknown call, wrong lock-cell type/shape.
- Self-hosted emitter parity for the lock builtins is **not**
  yet done; stage0 is the evidence. Recorded in STATUS.md.
