// SPDX-License-Identifier: Apache-2.0
//! Static checks for the single-module integer, bool, text and unit subset.
use crate::parser::{
    layout_info, struct_layout_info, valid_storage_name, EnumDecl, Expr, Function, Stmt, Storage,
    StructDecl, Ty,
};
use crate::diagnostic::did_you_mean;
use std::collections::HashMap;

/// Bound the total data reserved for zeroed arrays to 256 KiB per module.
/// Storage cells are bounded only by the i32 index type (the
/// bounds test is one unsigned i32 compare) and by hardware
/// memory for the static object — no artificial cap.
pub const MAX_STORAGE_CELLS: usize = i32::MAX as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Builtin {
    Byte,
    Length,
    Write,
    Read,
    Fma,
    ArgCount,
    Arg,
    FileRead,
    // C12 strings: zero-allocation view operations on ਲਿਖਤ.
    Slice,
    Find,
    Starts,
    Ends,
    CharCount,
    FileWrite,
    FileAppend,
    // Hosted runtime hooks (Phase 5, spellings PROPOSED):
    // env/time/random/process, fail-closed explicit results.
    EnvGet,
    EnvHas,
    TimeUnix,
    TimeMonoNs,
    SleepMs,
    RandomByte,
    Pid,
    ProcessRun,
    ProcessRun4,
    // Networking loopback hooks (v0.12-13, spellings
    // PROPOSED): TCP on 127.0.0.1 only, fail-closed.
    NetListen,
    NetPort,
    NetAccept,
    NetConnect,
    NetSend,
    NetRecv,
    NetByte,
    NetClose,
}

/// The checker and code generator must agree on which calls are intrinsic.
/// A two-argument ਬਾਈਟ with a text first argument keeps its original meaning
/// even when a user has declared a numeric function of the same name.
pub(crate) fn builtin(name: &str, args: &[Ty], declared: bool) -> Option<Builtin> {
    match name {
        "ਬਾਈਟ" if !declared || matches!(args, [Ty::Text, _]) => Some(Builtin::Byte),
        "ਲੰਬਾਈ" if !declared => Some(Builtin::Length),
        "ਲਿਖੋ" if !declared => Some(Builtin::Write),
        "ਪੜ੍ਹੋ" if !declared => Some(Builtin::Read),
        // Explicit FMA (E13/N2): ਫਮਾ canonical, ਗੁਣਾਜੋੜ dialect alias;
        // rounding ik vaari, chup-chaap contraction nahi.
        "ਫਮਾ" | "ਗੁਣਾਜੋੜ" | "ਗੁਣਾਜੋੜੋ" if !declared => Some(Builtin::Fma),
        // Hosted argv (self-hosting driver gap): ਦਲੀਲਗਿਣਤੀ() count,
        // ਦਲੀਲ(i) text (empty when out of range or invalid UTF-8,
        // never a trap or silent garbage). Alias per dialect layer.
        "ਦਲੀਲਗਿਣਤੀ" | "ਦਲੀਲਾਂਗਿਣਤੀ" if !declared => Some(Builtin::ArgCount),
        "ਦਲੀਲ" if !declared => Some(Builtin::Arg),
        // Whole-file read (self-hosting source input): ਫਾਈਲਪੜ੍ਹੋ(path)
        // text, empty on missing/invalid-UTF-8/oversize — explicit,
        // never a trap or silent garbage. Alias per dialect layer.
        "ਫਾਈਲਪੜ੍ਹੋ" | "ਫਾਈਲਪੜ੍ਹ" if !declared => Some(Builtin::FileRead),
        // C12 strings (spellings PROPOSED, canonical + dialect alias):
        // ਟੁਕੜਾ(s, start, len) is a checked UTF-8-boundary view slice,
        // ਲੱਭੋ(s, needle) a byte index or -1, ਸ਼ੁਰੂ/ਅੰਤ prefix/suffix
        // tests, ਅੱਖਰਗਿਣਤੀ(s) a codepoint count. All zero-allocation,
        // freestanding, and total: invalid input yields "" / -1 / ਝੂਠ,
        // never a trap, a partial codepoint, or silent garbage.
        "ਟੁਕੜਾ" | "ਹਿੱਸਾ" if !declared => Some(Builtin::Slice),
        "ਲੱਭੋ" | "ਖੋਜੋ" if !declared => Some(Builtin::Find),
        "ਸ਼ੁਰੂ" | "ਸ਼ੁਰੂਆਤ" if !declared => Some(Builtin::Starts),
        "ਅੰਤ" | "ਅੰਤਵਿੱਚ" if !declared => Some(Builtin::Ends),
        "ਅੱਖਰਗਿਣਤੀ" | "ਅੱਖਰਾਂਦੀਗਿਣਤੀ" if !declared => Some(Builtin::CharCount),
        // Whole-file write (C14): ਫਾਈਲਲਿਖੋ(path, text) -> bytes
        // written, or -1 on any failure. Atomic replace in the
        // hosted runtime: a failed write never truncates the
        // old file. Alias per dialect layer.
        "ਫਾਈਲਲਿਖੋ" | "ਫਾਈਲਲਿਖ" if !declared => Some(Builtin::FileWrite),
        // File append (E109, spelling PROPOSED): ਫਾਈਲਜੋੜੋ(path,
        // text) -> bytes appended, or -1 on any failure.
        // Alias per dialect layer. Not atomic: a failure
        // mid-write may leave a partial append (documented).
        "ਫਾਈਲਜੋੜੋ" | "ਫਾਈਲਜੋੜ" if !declared => Some(Builtin::FileAppend),
        // Hosted hooks (spellings PROPOSED, canonical + alias):
        // ਵਾਤਾਵਰਨ(name) text ("" missing/invalid, ਵਾਤਾਵਰਨਹੈ
        // distinguishes), ਸਮਾਂ() unix seconds i64 (-1 failure),
        // ਇਕਸਾਰਨੈਨੋ() monotonic ns i64 (-1), ਸੌਂਵੋ(ms) 0/-1,
        // ਬੇਤਰਤੀਬਬਾਈਟ() 0..255 or -1, ਪ੍ਰਕਿਰਿਆਪਛਾਣ() pid,
        // ਹੁਕਮਚਲਾਓ(path, arg) exit 0..255, -1 spawn failure,
        // -2 signalled. No shell, no PATH search: fail closed.
        // ਹੁਕਮਚਲਾਓ੪(path, arg1, arg2, arg3, arg4) (v0.12-15,
        // spelling PROPOSED) is the bounded multi-arg form:
        // up to four argv entries after argv[0]=path, each a
        // separate text view (boundaries preserved, never
        // split or shell-joined). Trailing empty args are
        // absent; an empty arg before a non-empty one is a
        // gap and fails closed (-1, no spawn), so an empty
        // argv entry cannot be passed (same limit as the
        // one-arg form). No variadic form in this subset.
        "ਵਾਤਾਵਰਨ" | "ਮਾਹੌਲ" if !declared => Some(Builtin::EnvGet),
        "ਵਾਤਾਵਰਨਹੈ" | "ਮਾਹੌਲਹੈ" if !declared => Some(Builtin::EnvHas),
        "ਸਮਾਂ" | "ਵਕਤ" if !declared => Some(Builtin::TimeUnix),
        "ਇਕਸਾਰਨੈਨੋ" | "ਚੱਲਨੈਨੋ" if !declared => Some(Builtin::TimeMonoNs),
        "ਸੌਂਵੋ" | "ਸੌਂ" if !declared => Some(Builtin::SleepMs),
        "ਬੇਤਰਤੀਬਬਾਈਟ" | "ਅਚਾਨਕਬਾਈਟ" if !declared => Some(Builtin::RandomByte),
        "ਪ੍ਰਕਿਰਿਆਪਛਾਣ" | "ਪ੍ਰਕਿਰਿਆਨੰਬਰ" if !declared => Some(Builtin::Pid),
        "ਹੁਕਮਚਲਾਓ" | "ਹੁਕਮਚਲਾ" if !declared => Some(Builtin::ProcessRun),
        "ਹੁਕਮਚਲਾਓ੪" | "ਹੁਕਮਚਲਾ੪" if !declared => Some(Builtin::ProcessRun4),
        // Networking loopback hooks (spellings PROPOSED,
        // canonical + alias): ਜਾਲਸੁਣੋ(port) listener fd or
        // -1 (port 0 = ephemeral, 127.0.0.1 only),
        // ਜਾਲਪੋਰਟ(fd) bound port or -1, ਜਾਲਮੰਨੋ(fd,
        // timeout_ms) connection fd or -1, ਜਾਲਜੁੜੋ(port,
        // timeout_ms) fd or -1, ਜਾਲਭੇਜੋ(fd, text,
        // timeout_ms) bytes sent or -1, ਜਾਲਲਓ(fd, max,
        // timeout_ms) bytes received, 0 on EOF, -1 on
        // timeout/error, ਜਾਲਬਾਈਟ(i) byte of the last
        // receive or -1, ਜਾਲਬੰਦਕਰੋ(fd) 0 or -1. Invalid
        // fd/port/length/timeout is an explicit -1, never
        // a trap or a silent fallback (docs/NET-LIB.md).
        "ਜਾਲਸੁਣੋ" | "ਜਾਲਸੁਣ" if !declared => Some(Builtin::NetListen),
        "ਜਾਲਪੋਰਟ" | "ਜਾਲਨੰਬਰ" if !declared => Some(Builtin::NetPort),
        "ਜਾਲਮੰਨੋ" | "ਜਾਲਕਬੂਲੋ" if !declared => Some(Builtin::NetAccept),
        "ਜਾਲਜੁੜੋ" | "ਜਾਲਜੋੜੋ" if !declared => Some(Builtin::NetConnect),
        "ਜਾਲਭੇਜੋ" | "ਜਾਲਘੱਲੋ" if !declared => Some(Builtin::NetSend),
        "ਜਾਲਲਓ" | "ਜਾਲਪੜ੍ਹੋ" if !declared => Some(Builtin::NetRecv),
        "ਜਾਲਬਾਈਟ" | "ਜਾਲਬਾਈਟਲਓ" if !declared => Some(Builtin::NetByte),
        "ਜਾਲਬੰਦਕਰੋ" | "ਜਾਲਬੰਦ" if !declared => Some(Builtin::NetClose),
        _ => None,
    }
}

/// ਜਾਂਚਬਦਲੀ (alias ਪਰਖਬਦਲੀ) is the checked-conversion intrinsic. The
/// spelling is PROPOSED (the v0.3 spec leaves conversion spellings to an
/// RFC); both spellings resolve to one canonical meaning, per the dialect
/// alias layer. The target type comes from context (annotation,
/// assignment, return, argument, operand) and is never guessed: without
/// context the call is rejected. Failure traps, like safe overflow,
/// until ਨਤੀਜਾ (Result, v0.5) can carry it as a value. v0.12-38 adds
/// the pointer form: exclusive raw pointer <-> exclusive raw
/// pointer and exclusive raw pointer <-> ਕੁਦਰਤੀਆਕਾਰ, unsafe-only
/// (see pointer_cast_allowed); every other pointer pair rejects.
pub(crate) fn is_checked_conversion(name: &str) -> bool {
    matches!(name, "ਜਾਂਚਬਦਲੀ" | "ਪਰਖਬਦਲੀ")
}

/// Branchless min/max intrinsics (E29, spellings PROPOSED):
/// ਘੱਟੋਘੱਟ (alias ਛੋਟਾ) and ਵੱਧੋਵੱਧ (alias ਵੱਡਾ) resolve to one
/// canonical meaning each, per the dialect alias layer. The type
/// comes from context, else from the first argument, else the
/// literal default — never guessed across signedness/width. A
/// user-declared function of the same name wins (ordinary word).
/// Float form is IEEE minimum/maximum: NaN propagates, signed
/// zeros keep their sign; no fast-math reassociation.
pub(crate) fn minmax(name: &str) -> Option<bool> {
    match name {
        "ਘੱਟੋਘੱਟ" | "ਛੋਟਾ" => Some(true),
        "ਵੱਧੋਵੱਧ" | "ਵੱਡਾ" => Some(false),
        _ => None,
    }
}

/// v0.4-17 allocation intrinsics, spellings PROPOSED (the v0.4 spec
/// leaves allocator syntax open); canonical + dialect alias resolve
/// to one meaning. ਯਾਦਵੰਡ(bytes: ਕੁਦਰਤੀਆਕਾਰ) ->
/// ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>: failure (zero size, size above PTRDIFF_MAX, or allocator null) is
/// the explicit ਕੁਝਨਹੀਂ variant, never a trap or a silent null in
/// safe code, so the caller must handle it by exhaustive ਮਿਲਾਨ.
/// ਯਾਦਛੱਡੋ(ptr) frees exactly the matching allocation and needs
/// ਅਸੁਰੱਖਿਅਤ (double-free/use-after-free are caller obligations).
pub(crate) fn is_alloc(name: &str) -> bool {
    matches!(name, "ਯਾਦਵੰਡ" | "ਥਾਂਵੰਡ")
}
/// Cloud resource quota (deterministic limit): ਹੱਦਵੰਡ(size, limit)
/// allocates only when size <= limit, else explicit ਕੁਝਨਹੀਂ —
/// tenant memory quota enforced in-language, never a trap, never
/// silent over-allocation. Alias ਕੋਟਾਵੰਡ.
pub(crate) fn is_quota_alloc(name: &str) -> bool {
    matches!(name, "ਹੱਦਵੰਡ" | "ਕੋਟਾਵੰਡ")
}
pub(crate) fn is_free(name: &str) -> bool {
    matches!(name, "ਯਾਦਛੱਡੋ" | "ਥਾਂਛੱਡੋ")
}

/// v0.4-19 concurrency subset, spellings PROPOSED (canonical +
/// dialect alias): ਧਾਗਾਚਲਾਓ(ਕੰਮ) spawns a () -> ਖਾਲੀ/ਪੂਰਨ੩੨
/// function on a native thread and returns its handle;
/// ਧਾਗਾਉਡੀਕੋ(handle) joins it. Once a module spawns, plain
/// (unsynchronized) storage access is rejected everywhere in
/// safe code — shared storage may only be touched through
/// ਪਰਮਾਣੂ* atomics, which are synchronized by construction.
pub(crate) fn is_spawn(name: &str) -> bool {
    matches!(name, "ਧਾਗਾਚਲਾਓ" | "ਕੰਮਚਲਾਓ")
}
pub(crate) fn is_join(name: &str) -> bool {
    matches!(name, "ਧਾਗਾਉਡੀਕੋ" | "ਧਾਗਾਉਡੀਕ")
}

/// Owned-capture spawn (v0.12-22), spellings PROPOSED:
/// ਸੌਂਪਚਲਾਓ(ਕੰਮ, value) spawns ਕੰਮ(ਪੂਰਨ੩੨) handing it one
/// owned ਪੂਰਨ੩੨ capture by value (alias ਮੁੱਲਚਲਾਓ). The value
/// is evaluated in the spawner and rides the pthread argument
/// register, exactly like a partition id but a runtime value:
/// no allocation, no borrow, nothing shared, so no borrowed
/// local can race. Only a Copy scalar crosses; text/ref/raw/
/// struct/droppable captures stay rejected (fail closed).
/// A value-spawned function may not also be partition-spawned:
/// the masked-partition proof assumes literal distinct ids,
/// which an arbitrary runtime value cannot promise.
///
/// Multi-capture form (v0.12-27), spellings PROPOSED:
/// ਸੌਂਪਚਲਾਓ੨(ਕੰਮ, a, b) (alias ਮੁੱਲਚਲਾਓ੨) spawns
/// ਕੰਮ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) handing it two owned ਪੂਰਨ੩੨
/// captures by value. The digit suffix follows the
/// ਹੁਕਮਚਲਾਓ੪ precedent (v0.12-15): a bounded wider form
/// gets its own spelling, so the one-capture arity and
/// worker-shape rejections above stay exact and a call
/// site says how many captures cross. Both captures are
/// evaluated in the spawner (left to right) and packed
/// into the one pthread argument word (a in the low 32
/// bits, b in the high 32 bits, bit-exact); a generated
/// trampoline unpacks them into the worker's two
/// parameters. Still no allocation and nothing borrowed
/// crosses; every other capture kind stays rejected.
///
/// Three- and four-capture forms (v0.12-32), spellings
/// PROPOSED: ਸੌਂਪਚਲਾਓ੩(ਕੰਮ, a, b, c) (alias ਮੁੱਲਚਲਾਓ੩)
/// and ਸੌਂਪਚਲਾਓ੪(ਕੰਮ, a, b, c, d) (alias ਮੁੱਲਚਲਾਓ੪)
/// spawn ਕੰਮ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨[, ਪੂਰਨ੩੨])
/// handing it three/four owned ਪੂਰਨ੩੨ captures by value,
/// same digit-suffix precedent. Three/four i32 captures
/// (96/128 bits) cannot ride the one 64-bit pthread
/// argument word, so they are heap-boxed: evaluated in
/// the spawner (left to right), stored into one fresh
/// malloc box (12/16 bytes) whose pointer is the pthread
/// argument; the generated trampoline loads the captures,
/// frees the box exactly once, then calls the worker —
/// so the box is freed exactly once whether or not the
/// handle is ever joined, and nothing borrowed crosses.
/// Allocation failure traps before any spawn and
/// pthread_create failure frees the box then traps, like
/// plain spawn's creation-failure trap; no silent dead
/// handle, no leaked or double-freed box. Every other
/// capture kind (text/ref/raw/struct/droppable/bool) and
/// every other arity stays rejected (fail closed);
/// closures and owned ref transfer are NOT claimed.
///
/// Five- and six-capture forms (v0.12-46), spellings
/// PROPOSED: ਸੌਂਪਚਲਾਓ੫(ਕੰਮ, a, b, c, d, e) (alias
/// ਮੁੱਲਚਲਾਓ੫) and ਸੌਂਪਚਲਾਓ੬(ਕੰਮ, a, b, c, d, e, f)
/// (alias ਮੁੱਲਚਲਾਓ੬) spawn ਕੰਮ with five/six ਪੂਰਨ੩੨
/// parameters, handing it five/six owned ਪੂਰਨ੩੨
/// captures by value, same digit-suffix precedent and
/// same heap-box mechanism as v0.12-32: evaluated in
/// the spawner (left to right), stored into one fresh
/// malloc box (20/24 bytes, consecutive i32 slots)
/// whose pointer is the pthread argument; the
/// generated trampoline loads the captures, frees the
/// box exactly once, then calls the worker — freed
/// exactly once whether or not the handle is ever
/// joined, nothing borrowed crosses. Allocation
/// failure traps before any spawn and pthread_create
/// failure frees the box then traps, exactly as
/// v0.12-32. Bounded at six: seven or more captures,
/// every other capture kind (text/ref/raw/struct/
/// droppable/bool) and every other arity stay
/// rejected (fail closed); closures and owned ref
/// transfer are NOT claimed.
///
/// Owned text capture form (v0.12-37), spellings
/// PROPOSED: ਸੌਂਪਚਲਾਓਲਿਖਤ(ਕੰਮ, text) (alias
/// ਮੁੱਲਚਲਾਓਲਿਖਤ) spawns ਕੰਮ(ਲਿਖਤ) handing it one owned
/// copy of the text bytes. The spawner evaluates the
/// ਲਿਖਤ view, copies its bytes into one fresh malloc
/// box (i32 byte length at offset 0, bytes at offset
/// 8) and passes the box pointer as the pthread
/// argument; the generated trampoline builds a ਲਿਖਤ
/// view over the box bytes, calls the worker, and
/// frees the box exactly once after the worker returns
/// (unlike the i32 box, whose captures are loaded out
/// before the call) — so the view is valid for the
/// whole worker call whether or not the handle is
/// ever joined, and the spawner's own bytes are never
/// shared with the thread. Allocation failure traps
/// before any spawn; pthread_create failure frees the
/// box then traps. A ਲਿਖਤ view can in general escape
/// (returned, stored in text storage or a struct
/// field), so the checker fails closed on escape: the
/// worker must return ਖਾਲੀ/ਪੂਰਨ੩੨, and neither it nor
/// any local function it transitively calls (destructor
/// bodies included) may write storage, write through
/// a dereference, or call an extern/unknown/indirect
/// target whose body could retain the view. Atomic
/// storage ops stay allowed (they copy scalar data
/// out); a nested text spawn copies again. Closures
/// are NOT claimed.
pub(crate) fn is_value_spawn(name: &str) -> bool {
    matches!(
        name,
        "ਸੌਂਪਚਲਾਓ"
            | "ਮੁੱਲਚਲਾਓ"
            | "ਸੌਂਪਚਲਾਓ੨"
            | "ਮੁੱਲਚਲਾਓ੨"
            | "ਸੌਂਪਚਲਾਓ੩"
            | "ਮੁੱਲਚਲਾਓ੩"
            | "ਸੌਂਪਚਲਾਓ੪"
            | "ਮੁੱਲਚਲਾਓ੪"
            | "ਸੌਂਪਚਲਾਓ੫"
            | "ਮੁੱਲਚਲਾਓ੫"
            | "ਸੌਂਪਚਲਾਓ੬"
            | "ਮੁੱਲਚਲਾਓ੬"
            | "ਸੌਂਪਚਲਾਓਲਿਖਤ"
            | "ਮੁੱਲਚਲਾਓਲਿਖਤ"
    )
}
/// Two-capture spelling of the value spawn above.
pub(crate) fn is_pair_spawn(name: &str) -> bool {
    matches!(name, "ਸੌਂਪਚਲਾਓ੨" | "ਮੁੱਲਚਲਾਓ੨")
}
/// Owned-text-capture spelling of the value spawn
/// above (v0.12-37): one ਲਿਖਤ capture, heap-boxed.
pub(crate) fn is_text_spawn(name: &str) -> bool {
    matches!(name, "ਸੌਂਪਚਲਾਓਲਿਖਤ" | "ਮੁੱਲਚਲਾਓਲਿਖਤ")
}
/// Capture count a value-spawn spelling hands over
/// (1/2 register-packed, 3/4 heap-boxed v0.12-32,
/// 5/6 heap-boxed v0.12-46).
/// Callers check is_value_spawn first.
pub(crate) fn value_spawn_captures(name: &str) -> usize {
    match name {
        "ਸੌਂਪਚਲਾਓ੨" | "ਮੁੱਲਚਲਾਓ੨" => 2,
        "ਸੌਂਪਚਲਾਓ੩" | "ਮੁੱਲਚਲਾਓ੩" => 3,
        "ਸੌਂਪਚਲਾਓ੪" | "ਮੁੱਲਚਲਾਓ੪" => 4,
        "ਸੌਂਪਚਲਾਓ੫" | "ਮੁੱਲਚਲਾਓ੫" => 5,
        "ਸੌਂਪਚਲਾਓ੬" | "ਮੁੱਲਚਲਾਓ੬" => 6,
        _ => 1,
    }
}

/// Partitioned ownership (E33 gap), spellings PROPOSED:
/// ਵੰਡਚਲਾਓ(ਕੰਮ, id) spawns ਕੰਮ(ਪੂਰਨ੩੨) with a literal partition
/// id; ids are distinct per function (checked module-wide) and
/// the function may not be called directly or plain-spawned.
/// Inside it, plain storage access is safe only in the masked
/// partition form `(id << SHIFT) + (x & MASK)`, MASK < 2^SHIFT:
/// the offset is provably inside this partition whatever x is,
/// so partitions are disjoint by construction — no atomics, no
/// false sharing when SHIFT covers a cache line, no bookkeeping.
/// ਅਗਾਊਂਲਿਆਓ(cell) is a predictive prefetch hint: it reads no
/// value, so it is safe in any module, threaded or not.
pub(crate) fn is_partition_spawn(name: &str) -> bool {
    matches!(name, "ਵੰਡਚਲਾਓ" | "ਹਿੱਸਾਚਲਾਓ")
}
pub(crate) fn is_prefetch(name: &str) -> bool {
    matches!(name, "ਅਗਾਊਂਲਿਆਓ" | "ਅਗੇਲਿਆਓ")
}
/// E132 ਘੁੰਮਸੰਕੇਤ (alias ਘੁੰਮੋਸੰਕੇਤ, PROPOSED) spin-loop
/// hint: no args, no value, no memory effect; safe anywhere.
pub(crate) fn is_spin_hint(name: &str) -> bool {
    matches!(name, "ਘੁੰਮਸੰਕੇਤ" | "ਘੁੰਮੋਸੰਕੇਤ")
}

/// v0.7-12 general spinlock, spellings PROPOSED (canonical +
/// dialect alias): ਤਾਲਾਬੰਦੋ(cell) blocking acquire (spin with
/// PAUSE, acquire CAS 0->1), ਤਾਲਾਕੋਸ਼ਿਸ਼(cell) -> ਤਰਕ try-lock
/// (never blocks, the only acquire form allowed in interrupt
/// context), ਤਾਲਾਖੋਲ੍ਹੋ(cell) release (release store 0). The lock
/// word is one ਪੂਰਨ੩੨ storage cell, zero-initialized unlocked;
/// no allocation, no runtime helper, no hidden fallback. The
/// lock is not reentrant and carries no owner: releasing a lock
/// you do not hold is a logic error the type system does not
/// yet prove away (documented in docs/LOCK-INTERRUPT.md).
pub(crate) fn is_lock_acquire(name: &str) -> bool {
    matches!(name, "ਤਾਲਾਬੰਦੋ" | "ਤਾਲਾਬੰਦ")
}
pub(crate) fn is_lock_try(name: &str) -> bool {
    matches!(name, "ਤਾਲਾਕੋਸ਼ਿਸ਼" | "ਤਾਲਾਪਰਖੋ")
}
pub(crate) fn is_lock_release(name: &str) -> bool {
    matches!(name, "ਤਾਲਾਖੋਲ੍ਹੋ" | "ਤਾਲਾਖੋਲ੍ਹ")
}
pub(crate) fn is_lock_op(name: &str) -> bool {
    is_lock_acquire(name) || is_lock_try(name) || is_lock_release(name)
}

/// Bare target names of value spawns in a module (v0.12-22),
/// for the partition-mixing rejection in check_module. The
/// walk mirrors partitioned_spawns; shape errors are left to
/// the per-call checker, this only collects names.
pub(crate) fn value_spawn_targets(functions: &[Function]) -> Vec<String> {
    fn walk(expr: &Expr, shadowed: &[&str], out: &mut Vec<String>) {
        match expr {
            Expr::Call(name, args, _) => {
                if is_value_spawn(name) && !shadowed.contains(&name.as_str()) {
                    if let Some(Expr::Name(t, _)) = args.first() {
                        out.push(t.clone());
                    }
                }
                for a in args {
                    walk(a, shadowed, out);
                }
            }
            Expr::Index(_, i, _) => walk(i, shadowed, out),
            Expr::Unary(_, a) => walk(a, shadowed, out),
            Expr::Binary(_, l, r) => {
                walk(l, shadowed, out);
                walk(r, shadowed, out);
            }
            Expr::Variant(_, _, payload) => {
                if let Some(e) = payload {
                    walk(e, shadowed, out);
                }
            }
            Expr::StructLit(_, inits) => {
                for (_, e) in inits {
                    walk(e, shadowed, out);
                }
            }
            Expr::Field(base, _) => walk(base, shadowed, out),
            Expr::ClosurePair(_, captures, _) => {
                for capture in captures {
                    walk(capture, shadowed, out);
                }
            }
            Expr::QualifiedCall(_, _, args, _) => {
                for a in args {
                    walk(a, shadowed, out);
                }
            }
            _ => {}
        }
    }
    fn walk_stmt(stmt: &Stmt, shadowed: &[&str], out: &mut Vec<String>) {
        match stmt {
            Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => walk(e, shadowed, out),
            Stmt::Assign(_, e, _) => walk(e, shadowed, out),
            Stmt::Store(_, i, v, _) => {
                walk(i, shadowed, out);
                walk(v, shadowed, out);
            }
            Stmt::DerefAssign(_, v) => walk(v, shadowed, out),
            Stmt::FieldAssign(_, _, v) => walk(v, shadowed, out),
            Stmt::Return(e, _) => {
                if let Some(e) = e {
                    walk(e, shadowed, out);
                }
            }
            Stmt::If(c, t, e) => {
                walk(c, shadowed, out);
                for s in t.iter().chain(e) {
                    walk_stmt(s, shadowed, out);
                }
            }
            Stmt::While(c, body) => {
                walk(c, shadowed, out);
                for s in body {
                    walk_stmt(s, shadowed, out);
                }
            }
            Stmt::Match(scrut, arms) => {
                walk(scrut, shadowed, out);
                for (_, _, body) in arms {
                    for s in body {
                        walk_stmt(s, shadowed, out);
                    }
                }
            }
            Stmt::Unsafe(body) => {
                for s in body {
                    walk_stmt(s, shadowed, out);
                }
            }
            Stmt::Break | Stmt::Continue => {}
        }
    }
    // A user function with a builtin's name wins over that
    // builtin (lock-op precedent); its calls are not value
    // spawns. Shadowing is per spelling: defining
    // ਸੌਂਪਚਲਾਓ does not shadow ਸੌਂਪਚਲਾਓ੨ (v0.12-27), so
    // partition mixing through the other spelling is
    // still caught.
    let shadowed: Vec<&str> = functions
        .iter()
        .map(|f| f.name.rsplit("::").next().unwrap_or(&f.name))
        .filter(|name| is_value_spawn(name))
        .collect();
    let mut out = Vec::new();
    for f in functions {
        for stmt in &f.body {
            walk_stmt(stmt, &shadowed, &mut out);
        }
    }
    out
}

/// Escape scan for the owned-text spawn worker
/// (v0.12-37). The trampoline frees the text box as
/// soon as the worker returns, so the ਲਿਖਤ view it
/// receives must not outlive the call. A view can
/// escape by being returned (the worker shape already
/// requires ਖਾਲੀ/ਪੂਰਨ੩੨), stored into storage, written
/// through a dereference, or handed to a body the
/// checker cannot see (extern/unknown/indirect call)
/// that might retain it. Fail closed: walk the worker
/// and every local function it transitively calls —
/// ਸਫਾਈ destructor bodies of droppable structs it
/// constructs included — and reject any storage write,
/// dereference write, interrupt/extern callee, or call
/// that resolves to neither a checked local function
/// nor a known intrinsic. Intrinsics copy data out
/// synchronously (atomics, IO, nested spawns copy
/// again); none retains a view.
fn text_worker_no_escape(
    signatures: &HashMap<&str, &Function>,
    structs: &[StructDecl],
    worker: &Function,
    span: usize,
) -> Result<(), String> {
    fn intrinsic(name: &str) -> bool {
        is_spawn(name)
            || is_join(name)
            || is_value_spawn(name)
            || is_partition_spawn(name)
            || is_prefetch(name)
            || is_spin_hint(name)
            || is_lock_op(name)
            || is_alloc(name)
            || is_quota_alloc(name)
            || is_free(name)
            || is_dma_transfer(name)
            || is_dma_complete(name)
            || is_checked_conversion(name)
            || minmax(name).is_some()
            || hardware(name).is_some()
            || builtin(name, &[], false).is_some()
    }
    struct Scan<'a> {
        signatures: &'a HashMap<&'a str, &'a Function>,
        structs: &'a [StructDecl],
        worker: &'a str,
        span: usize,
        seen: Vec<&'a str>,
        current: Vec<&'a str>,
    }
    impl<'a> Scan<'a> {
        fn err(&self, what: String) -> String {
            format!(
                "text-spawned function '{}' {what}: the owned ਲਿਖਤ view is freed when the worker returns and must not escape (v0.12-37) at byte {}",
                self.worker, self.span
            )
        }
        fn visit(&mut self, f: &'a Function) -> Result<(), String> {
            if self.seen.contains(&f.name.as_str()) {
                return Ok(());
            }
            self.seen.push(f.name.as_str());
            self.current.push(f.name.as_str());
            let mut result = Ok(());
            for stmt in &f.body {
                result = self.stmt(stmt);
                if result.is_err() {
                    break;
                }
            }
            self.current.pop();
            result
        }
        fn callee(&mut self, name: &str) -> Result<(), String> {
            // Bare names resolve in the caller's module,
            // exactly as at ordinary call sites.
            let qualified = self
                .current
                .last()
                .copied()
                .unwrap_or(self.worker)
                .rsplit_once("::")
                .map(|(module, _)| format!("{module}::{name}"));
            let found = self.signatures.get(name).copied().or_else(|| {
                qualified
                    .as_deref()
                    .and_then(|q| self.signatures.get(q).copied())
            });
            match found {
                Some(f) if f.extern_decl => Err(self.err(format!(
                    "calls extern declaration '{}', whose body could retain the view",
                    f.name
                ))),
                Some(f) if f.interrupt => Err(self.err(format!(
                    "calls interrupt handler '{}'",
                    f.name
                ))),
                Some(f) => self.visit(f),
                None if intrinsic(name) => Ok(()),
                None => Err(self.err(format!(
                    "calls unknown or indirect target '{name}', whose body could retain the view"
                ))),
            }
        }
        fn expr(&mut self, expr: &Expr) -> Result<(), String> {
            match expr {
                Expr::Call(name, args, _) => {
                    for a in args {
                        self.expr(a)?;
                    }
                    self.callee(name)
                }
                Expr::QualifiedCall(module, name, args, _) => {
                    for a in args {
                        self.expr(a)?;
                    }
                    let qualified = format!("{module}::{name}");
                    match self.signatures.get(qualified.as_str()).copied() {
                        Some(f) if !f.extern_decl && !f.interrupt => self.visit(f),
                        _ => Err(self.err(format!(
                            "calls qualified target '{qualified}', whose body could retain the view"
                        ))),
                    }
                }
                Expr::StructLit(name, inits) => {
                    for (_, e) in inits {
                        self.expr(e)?;
                    }
                    // A droppable owner runs its ਸਫਾਈ
                    // destructor at scope exit, still
                    // inside the worker call; scan it too.
                    if let Some((index, _)) = self
                        .structs
                        .iter()
                        .enumerate()
                        .find(|(_, d)| &d.name == name && d.has_drop)
                    {
                        let drop_fn = self
                            .signatures
                            .values()
                            .find(|f| f.drop_for == Some(index as u8))
                            .copied();
                        match drop_fn {
                            Some(f) => self.visit(f)?,
                            None => {
                                return Err(self.err(format!(
                                    "constructs droppable struct '{name}' with no checked destructor"
                                )))
                            }
                        }
                    }
                    Ok(())
                }
                Expr::Index(_, i, _) => self.expr(i),
                Expr::Unary(_, a) => self.expr(a),
                Expr::Binary(_, l, r) => {
                    self.expr(l)?;
                    self.expr(r)
                }
                Expr::Variant(_, _, payload) => match payload {
                    Some(e) => self.expr(e),
                    None => Ok(()),
                },
                Expr::Field(base, _) => self.expr(base),
                Expr::ClosurePair(_, captures, _) => {
                    for capture in captures {
                        self.expr(capture)?;
                    }
                    Ok(())
                }
                _ => Ok(()),
            }
        }
        fn stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
            match stmt {
                Stmt::Store(name, i, v, _) => {
                    let _ = (i, v);
                    Err(self.err(format!(
                        "writes storage '{name}' (transitively), where the view could outlive the box"
                    )))
                }
                Stmt::DerefAssign(name, _) => Err(self.err(format!(
                    "writes through dereference '*{name}' (transitively), where the view could outlive the box"
                ))),
                Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => self.expr(e),
                Stmt::Assign(_, e, _) => self.expr(e),
                Stmt::FieldAssign(_, _, v) => self.expr(v),
                Stmt::Return(e, _) => match e {
                    Some(e) => self.expr(e),
                    None => Ok(()),
                },
                Stmt::If(c, t, e) => {
                    self.expr(c)?;
                    for s in t.iter().chain(e) {
                        self.stmt(s)?;
                    }
                    Ok(())
                }
                Stmt::While(c, body) => {
                    self.expr(c)?;
                    for s in body {
                        self.stmt(s)?;
                    }
                    Ok(())
                }
                Stmt::Match(scrut, arms) => {
                    self.expr(scrut)?;
                    for (_, _, body) in arms {
                        for s in body {
                            self.stmt(s)?;
                        }
                    }
                    Ok(())
                }
                Stmt::Unsafe(body) => {
                    for s in body {
                        self.stmt(s)?;
                    }
                    Ok(())
                }
                Stmt::Break | Stmt::Continue => Ok(()),
            }
        }
    }
    let mut scan = Scan {
        signatures,
        structs,
        worker: &worker.name,
        span,
        seen: Vec::new(),
        current: Vec::new(),
    };
    scan.visit(worker)
}

/// Module-level escape pre-scan (v0.12-37): run the
/// no-escape scan for every shape-valid text-spawn
/// worker before per-body checking, so an escaping
/// worker is reported as an escape even when the
/// threaded-storage rule would also reject its storage
/// write. Shape/arity/namesake errors stay with the
/// per-call checker; this only scans workers that
/// already have the exact (ਲਿਖਤ) -> ਖਾਲੀ/ਪੂਰਨ੩੨ shape.
fn text_spawn_escape_check(
    functions: &[Function],
    signatures: &HashMap<&str, &Function>,
    structs: &[StructDecl],
) -> Result<(), String> {
    fn walk_expr(
        expr: &Expr,
        caller: &str,
        shadowed: &[&str],
        signatures: &HashMap<&str, &Function>,
        structs: &[StructDecl],
    ) -> Result<(), String> {
        match expr {
            Expr::Call(name, args, span) => {
                if is_text_spawn(name) && !shadowed.contains(&name.as_str()) {
                    if let Some(Expr::Name(target, _)) = args.first() {
                        let qualified = caller
                            .rsplit_once("::")
                            .map(|(module, _)| format!("{module}::{target}"));
                        let worker = signatures.get(target.as_str()).copied().or_else(|| {
                            qualified
                                .as_deref()
                                .and_then(|q| signatures.get(q).copied())
                        });
                        if let Some(f) = worker {
                            if !f.extern_decl
                                && !f.interrupt
                                && f.params.len() == 1
                                && f.params[0].1 == Ty::Text
                                && matches!(f.result, Ty::Unit | Ty::I32)
                            {
                                text_worker_no_escape(signatures, structs, f, *span)?;
                            }
                        }
                    }
                }
                for a in args {
                    walk_expr(a, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            Expr::Index(_, i, _) => walk_expr(i, caller, shadowed, signatures, structs),
            Expr::Unary(_, a) => walk_expr(a, caller, shadowed, signatures, structs),
            Expr::Binary(_, l, r) => {
                walk_expr(l, caller, shadowed, signatures, structs)?;
                walk_expr(r, caller, shadowed, signatures, structs)
            }
            Expr::Variant(_, _, payload) => match payload {
                Some(e) => walk_expr(e, caller, shadowed, signatures, structs),
                None => Ok(()),
            },
            Expr::StructLit(_, inits) => {
                for (_, e) in inits {
                    walk_expr(e, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            Expr::Field(base, _) => walk_expr(base, caller, shadowed, signatures, structs),
            Expr::ClosurePair(_, captures, _) => {
                for capture in captures {
                    walk_expr(capture, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            Expr::QualifiedCall(_, _, args, _) => {
                for a in args {
                    walk_expr(a, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    fn walk_stmt(
        stmt: &Stmt,
        caller: &str,
        shadowed: &[&str],
        signatures: &HashMap<&str, &Function>,
        structs: &[StructDecl],
    ) -> Result<(), String> {
        match stmt {
            Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => {
                walk_expr(e, caller, shadowed, signatures, structs)
            }
            Stmt::Assign(_, e, _) => walk_expr(e, caller, shadowed, signatures, structs),
            Stmt::Store(_, i, v, _) => {
                walk_expr(i, caller, shadowed, signatures, structs)?;
                walk_expr(v, caller, shadowed, signatures, structs)
            }
            Stmt::DerefAssign(_, v) => walk_expr(v, caller, shadowed, signatures, structs),
            Stmt::FieldAssign(_, _, v) => walk_expr(v, caller, shadowed, signatures, structs),
            Stmt::Return(e, _) => match e {
                Some(e) => walk_expr(e, caller, shadowed, signatures, structs),
                None => Ok(()),
            },
            Stmt::If(c, t, e) => {
                walk_expr(c, caller, shadowed, signatures, structs)?;
                for s in t.iter().chain(e) {
                    walk_stmt(s, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            Stmt::While(c, body) => {
                walk_expr(c, caller, shadowed, signatures, structs)?;
                for s in body {
                    walk_stmt(s, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            Stmt::Match(scrut, arms) => {
                walk_expr(scrut, caller, shadowed, signatures, structs)?;
                for (_, _, body) in arms {
                    for s in body {
                        walk_stmt(s, caller, shadowed, signatures, structs)?;
                    }
                }
                Ok(())
            }
            Stmt::Unsafe(body) => {
                for s in body {
                    walk_stmt(s, caller, shadowed, signatures, structs)?;
                }
                Ok(())
            }
            Stmt::Break | Stmt::Continue => Ok(()),
        }
    }
    let shadowed: Vec<&str> = functions
        .iter()
        .map(|f| f.name.rsplit("::").next().unwrap_or(&f.name))
        .filter(|name| is_text_spawn(name))
        .collect();
    for f in functions {
        for stmt in &f.body {
            walk_stmt(stmt, &f.name, &shadowed, signatures, structs)?;
        }
    }
    Ok(())
}

/// Partitioned spawns in a module: function name -> literal ids.
/// Duplicate ids for one function would race on one partition.
pub(crate) fn partitioned_spawns(
    functions: &[Function],
) -> Result<HashMap<String, Vec<i128>>, String> {
    fn walk(expr: &Expr, out: &mut Vec<(String, i128)>) -> Result<(), String> {
        match expr {
            Expr::Call(name, args, span) => {
                if is_partition_spawn(name) {
                    let (target, id) = match args.as_slice() {
                        [Expr::Name(t, _), Expr::Int(id)] => (t.clone(), *id),
                        _ => {
                            return Err(format!(
                                "{name} needs a bare function name and a literal partition id at byte {span}"
                            ))
                        }
                    };
                    if !(0..=255).contains(&id) {
                        return Err(format!(
                            "partition id {id} out of range 0..=255 at byte {span}"
                        ));
                    }
                    out.push((target, id));
                }
                for a in args {
                    walk(a, out)?;
                }
                Ok(())
            }
            Expr::Index(_, i, _) => walk(i, out),
            Expr::Unary(_, a) => walk(a, out),
            Expr::Binary(_, l, r) => {
                walk(l, out)?;
                walk(r, out)
            }
            Expr::Variant(_, _, payload) => match payload {
                Some(e) => walk(e, out),
                None => Ok(()),
            },
            Expr::StructLit(_, inits) => {
                for (_, e) in inits {
                    walk(e, out)?;
                }
                Ok(())
            }
            Expr::Field(base, _) => walk(base, out),
            Expr::ClosurePair(_, captures, _) => {
                for capture in captures {
                    walk(capture, out)?;
                }
                Ok(())
            }
            Expr::QualifiedCall(_, _, args, _) => {
                for a in args {
                    walk(a, out)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    fn walk_stmt(stmt: &Stmt, out: &mut Vec<(String, i128)>) -> Result<(), String> {
        match stmt {
            Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => walk(e, out),
            Stmt::Assign(_, e, _) => walk(e, out),
            Stmt::Store(_, i, v, _) => {
                walk(i, out)?;
                walk(v, out)
            }
            Stmt::DerefAssign(_, v) => walk(v, out),
            Stmt::FieldAssign(_, _, v) => walk(v, out),
            Stmt::Return(e, _) => match e {
                Some(e) => walk(e, out),
                None => Ok(()),
            },
            Stmt::If(c, t, e) => {
                walk(c, out)?;
                for s in t.iter().chain(e) {
                    walk_stmt(s, out)?;
                }
                Ok(())
            }
            Stmt::While(c, body) => {
                walk(c, out)?;
                for s in body {
                    walk_stmt(s, out)?;
                }
                Ok(())
            }
            Stmt::Match(scrut, arms) => {
                walk(scrut, out)?;
                for (_, _, body) in arms {
                    for s in body {
                        walk_stmt(s, out)?;
                    }
                }
                Ok(())
            }
            Stmt::Unsafe(body) => {
                for s in body {
                    walk_stmt(s, out)?;
                }
                Ok(())
            }
            Stmt::Break | Stmt::Continue => Ok(()),
        }
    }
    let mut found = Vec::new();
    for f in functions {
        for stmt in &f.body {
            walk_stmt(stmt, &mut found)?;
        }
    }
    let mut map: HashMap<String, Vec<i128>> = HashMap::new();
    for (target, id) in found {
        let ids = map.entry(target.clone()).or_default();
        if ids.contains(&id) {
            return Err(format!(
                "partition {id} of '{target}' is spawned twice: two threads would race on one partition"
            ));
        }
        ids.push(id);
    }
    Ok(map)
}

/// v0.6-19 DMA ownership subset, spellings PROPOSED (canonical +
/// dialect alias): ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ T) -> ਡੀਐਮਏ<T> moves the
/// exclusive reference into a device-owned token; while the token
/// lives the owner binding stays exclusively borrowed, so safe CPU
/// code cannot read, assign or re-borrow the buffer. Only
/// ਡੀਐਮਏਮੁਕੰਮਲ(token) -> &ਬਦਲ T (completion synchronization)
/// returns it. The token is move-only and cannot be dereferenced.
/// Device programming itself (registers, mapping, cache
/// maintenance on non-coherent systems) stays an ਅਸੁਰੱਖਿਅਤ /
/// platform obligation in this subset; the abstraction proves
/// ownership, never guesses it.
pub(crate) fn is_dma_transfer(name: &str) -> bool {
    matches!(name, "ਡੀਐਮਏਸੌਂਪੋ" | "ਯੰਤਰਸੌਂਪੋ")
}
pub(crate) fn is_dma_complete(name: &str) -> bool {
    matches!(name, "ਡੀਐਮਏਮੁਕੰਮਲ" | "ਯੰਤਰਮੁਕੰਮਲ")
}

fn expr_spawns(expr: &Expr) -> bool {
    match expr {
        Expr::Call(name, args, _) => {
            is_spawn(name)
                || is_partition_spawn(name)
                || is_value_spawn(name)
                || args.iter().any(expr_spawns)
        }
        Expr::Index(_, index, _) => expr_spawns(index),
        Expr::Unary(_, arg) => expr_spawns(arg),
        Expr::Binary(_, lhs, rhs) => expr_spawns(lhs) || expr_spawns(rhs),
        Expr::Variant(_, _, payload) => payload.as_deref().is_some_and(expr_spawns),
        Expr::StructLit(_, inits) => inits.iter().any(|(_, e)| expr_spawns(e)),
        Expr::Field(base, _) => expr_spawns(base),
        Expr::ClosurePair(_, captures, _) => captures.iter().any(expr_spawns),
        Expr::QualifiedCall(_, _, args, _) => args.iter().any(expr_spawns),
        _ => false,
    }
}

fn stmt_spawns(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Bind(_, _, _, expr, _) | Stmt::Eval(expr) => expr_spawns(expr),
        Stmt::Assign(_, expr, _) => expr_spawns(expr),
        Stmt::Store(_, index, value, _) => expr_spawns(index) || expr_spawns(value),
        Stmt::DerefAssign(_, value) => expr_spawns(value),
        Stmt::FieldAssign(_, _, value) => expr_spawns(value),
        Stmt::Return(expr, _) => expr.as_ref().is_some_and(expr_spawns),
        Stmt::If(cond, then_block, else_block) => {
            expr_spawns(cond)
                || then_block.iter().any(stmt_spawns)
                || else_block.iter().any(stmt_spawns)
        }
        Stmt::While(cond, body) => expr_spawns(cond) || body.iter().any(stmt_spawns),
        Stmt::Match(scrutinee, arms) => {
            expr_spawns(scrutinee) || arms.iter().any(|(_, _, body)| body.iter().any(stmt_spawns))
        }
        Stmt::Unsafe(body) => body.iter().any(stmt_spawns),
        Stmt::Break | Stmt::Continue => false,
    }
}

/// True when any function in the module spawns a thread; such a
/// module's shared storage is atomic-only (v0.4-19) and needs no
/// --single-core serialization promise.
pub fn module_is_threaded(functions: &[Function]) -> bool {
    functions.iter().any(|f| f.body.iter().any(stmt_spawns))
}

/// v0.6 hardware intrinsics. Spellings are PROPOSED (the v0.6 spec
/// leaves intrinsic grammar to architecture annexes); each canonical
/// name has one dialect alias resolving to the same meaning.
/// All require an ਅਸੁਰੱਖਿਅਤ boundary (v0.6-05/06): device addresses
/// prove nothing about liveness, alignment or ownership, so safe
/// code can never issue them. Integer widths only in this subset;
/// other widths are diagnosed, never silently lowered to a lock
/// fallback (v0.6-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hardware {
    VolatileRead,
    VolatileWrite,
    AtomicLoad,
    AtomicStore,
    AtomicAdd,
    AtomicExchange,
    AtomicSub,
    AtomicAnd,
    AtomicOr,
    AtomicXor,
    AtomicNand,
    AtomicMin,
    AtomicMax,
    AtomicCompareExchange,
    AtomicWeakCompareExchange,
    Fence,
    RegisterRead,
    InlineAsm,
}

/// x86-64 general-purpose 64-bit registers readable through
/// ਰਜਿਸਟਰਪੜ੍ਹੋ (v0.6-04). Anything else — wrong width (eax),
/// vector/system registers (xmm0, cr0), unknown names — is
/// diagnosed statically, never silently lowered.
pub(crate) fn register_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "rax" => "rax",
        "rbx" => "rbx",
        "rcx" => "rcx",
        "rdx" => "rdx",
        "rsi" => "rsi",
        "rdi" => "rdi",
        "rbp" => "rbp",
        "rsp" => "rsp",
        "r8" => "r8",
        "r9" => "r9",
        "r10" => "r10",
        "r11" => "r11",
        "r12" => "r12",
        "r13" => "r13",
        "r14" => "r14",
        "r15" => "r15",
        _ => return None,
    })
}

/// Allowlisted inline-assembly templates and their typed
/// result. Unit templates take no operand; "rdtsc" returns
/// ਕੁਦਰਤੀ੬੪. Anything else is rejected statically.
pub(crate) fn asm_template(name: &str) -> Option<Ty> {
    Some(match name {
        "pause" | "mfence" | "lfence" | "sfence" | "cli" | "sti" | "hlt" => Ty::Unit,
        "rdtsc" => Ty::U64,
        _ => return None,
    })
}

pub(crate) fn hardware(name: &str) -> Option<Hardware> {
    Some(match name {
        "ਅਸਥਿਰਪੜ੍ਹੋ" | "ਅਸਥਿਰਪੜ੍ਹ" => Hardware::VolatileRead,
        "ਅਸਥਿਰਲਿਖੋ" | "ਅਸਥਿਰਲਿਖ" => Hardware::VolatileWrite,
        "ਪਰਮਾਣੂਪੜ੍ਹੋ" | "ਪਰਮਾਣੂਪੜ੍ਹ" => {
            Hardware::AtomicLoad
        }
        "ਪਰਮਾਣੂਲਿਖੋ" | "ਪਰਮਾਣੂਲਿਖ" => Hardware::AtomicStore,
        "ਪਰਮਾਣੂਵਧਾਓ" | "ਪਰਮਾਣੂਵਧਾ" => Hardware::AtomicAdd,
        // E121 PROPOSED spelling: atomic exchange (atomicrmw xchg),
        // returns the previous value like fetch-add.
        "ਪਰਮਾਣੂਬਦਲੋ" | "ਪਰਮਾਣੂਬਦਲ" => Hardware::AtomicExchange,
        // E123 PROPOSED spellings: atomicrmw sub/and/or/xor,
        // previous value result like fetch-add.
        "ਪਰਮਾਣੂਘਟਾਓ" | "ਪਰਮਾਣੂਘਟਾ" => Hardware::AtomicSub,
        "ਪਰਮਾਣੂਬਿੱਟਅਤੇ" | "ਪਰਮਾਣੂਅਤੇ" => Hardware::AtomicAnd,
        "ਪਰਮਾਣੂਬਿੱਟਜਾਂ" | "ਪਰਮਾਣੂਜਾਂ" => Hardware::AtomicOr,
        "ਪਰਮਾਣੂਬਿੱਟਵੱਖ" | "ਪਰਮਾਣੂਵੱਖ" => Hardware::AtomicXor,
        // E130 PROPOSED spelling: atomicrmw nand, previous
        // value result; new = ~(old & value).
        "ਪਰਮਾਣੂਬਿੱਟਨਾਂ" | "ਪਰਮਾਣੂਨਾਂਅਤੇ" => Hardware::AtomicNand,
        // E125 PROPOSED spellings: atomicrmw min/max; signedness
        // from the operand type (smin/smax vs umin/umax), never guessed.
        "ਪਰਮਾਣੂਘੱਟੋਘੱਟ" | "ਪਰਮਾਣੂਛੋਟਾ" => Hardware::AtomicMin,
        "ਪਰਮਾਣੂਵੱਧੋਵੱਧ" | "ਪਰਮਾਣੂਵੱਡਾ" => Hardware::AtomicMax,
        // E124 PROPOSED spelling: strong compare-exchange
        // (cmpxchg), previous value result; success iff the
        // previous value equals the expected argument.
        "ਪਰਮਾਣੂਤੁਲਨਾਬਦਲੋ" | "ਪਰਮਾਣੂਤੁਲਨਾਬਦਲ" => Hardware::AtomicCompareExchange,
        // E129 PROPOSED spelling: weak compare-exchange
        // (cmpxchg weak); may fail spuriously, retry loop
        // required; ਤਰਕ success is the result.
        "ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲੋ" | "ਪਰਮਾਣੂਕਮਜ਼ੋਰਤੁਲਨਾਬਦਲ" => Hardware::AtomicWeakCompareExchange,
        "ਅੜਿੱਕਾ" | "ਰੁਕਾਵਟ" => Hardware::Fence,
        "ਰਜਿਸਟਰਪੜ੍ਹੋ" | "ਰਜਿਸਟਰਪੜ੍ਹ" => {
            Hardware::RegisterRead
        }
        // Phase 3 constrained inline assembly (spelling
        // PROPOSED): ਅਸੈਂਬਲੀ("template") with an allowlisted
        // template and a fixed typed signature per template.
        // Arbitrary templates/constraints are rejected, never
        // guessed; see docs/FREESTANDING.md.
        "ਅਸੈਂਬਲੀ" | "ਅਸੈਂਬਲੀਕਰੋ" => Hardware::InlineAsm,
        _ => return None,
    })
}

/// Atomic memory order names (canonical + dialect alias) mapped to
/// the LLVM ordering. Invalid load/store combinations are rejected
/// in the checker (v0.6-09/10), matching C/C++ semantics.
pub(crate) fn atomic_order(name: &str) -> Option<&'static str> {
    Some(match name {
        "ਢਿੱਲਾ" | "ਨਰਮ" => "monotonic",
        "ਗ੍ਰਹਿਣ" | "ਫੜ" => "acquire",
        "ਰਿਹਾਈ" | "ਮੁਕਤ" => "release",
        "ਗ੍ਰਹਿਣਛੱਡ" => "acq_rel",
        "ਕ੍ਰਮਬੱਧ" | "ਪੱਕਾ" => "seq_cst",
        _ => return None,
    })
}

/// Allowed ਜਾਂਚਬਦਲੀ pairs. Float-to-int rejects NaN, infinity and
/// out-of-range values and truncates toward zero (v0.3-15). Int-to-ਅੱਖਰ
/// rejects surrogates and values above U+10FFFF (v0.3-14). Int-to-int
/// (E70) narrows or widens across width and signedness with a range
/// trap: a value the target cannot represent traps, never wraps.
pub(crate) fn conversion_allowed(from: Ty, to: Ty) -> bool {
    (from.is_float() && (to.is_int() || to.is_float()))
        || (from.is_int() && (to.is_int() || to.is_float() || to == Ty::Char))
        || (from == Ty::Char && to.is_int())
        || pointer_cast_allowed(from, to)
}

/// v0.12-38 pointer cast pairs for ਜਾਂਚਬਦਲੀ, the smallest form
/// that unblocks a resizing generic Vec: ਯਾਦਵੰਡ's
/// *ਬਦਲ ਕੁਦਰਤੀ੮ <-> *ਬਦਲ T (plain-struct/ਲਿਖਤ/scalar T, the
/// v0.12-36 inners), the reverse cast back for ਯਾਦਛੱਡੋ, and
/// *ਬਦਲ T <-> ਕੁਦਰਤੀਆਕਾਰ so a handle table can store the
/// address in scalar module storage (no [raw pointer; N]
/// storage exists). Exclusive pointers only: a shared *T can
/// neither be cast nor produced, so no shared-to-exclusive
/// upgrade hides in a cast, and no other integer width can
/// forge or receive an address. The cast itself proves
/// nothing about liveness/alignment/bounds, so the checker
/// requires ਅਸੁਰੱਖਿਅਤ for every pointer pair.
pub(crate) fn pointer_cast_allowed(from: Ty, to: Ty) -> bool {
    let from_raw = matches!(from, Ty::RawExclusive(_));
    let to_raw = matches!(to, Ty::RawExclusive(_));
    (from_raw && to_raw)
        || (from_raw && to == Ty::Usize)
        || (from == Ty::Usize && to_raw)
}

impl Builtin {
    pub(crate) fn signature(self) -> (&'static [(&'static str, Ty)], Ty) {
        match self {
            Self::Byte => (&[("text", Ty::Text), ("index", Ty::I32)], Ty::I32),
            Self::Length | Self::Write => (&[("text", Ty::Text)], Ty::I32),
            Self::Read => (&[], Ty::Text),
            Self::Fma => (&[("a", Ty::F64), ("b", Ty::F64), ("c", Ty::F64)], Ty::F64),
            Self::ArgCount => (&[], Ty::I32),
            Self::Arg => (&[("index", Ty::I32)], Ty::Text),
            Self::FileRead => (&[("path", Ty::Text)], Ty::Text),
            Self::Slice => (
                &[("text", Ty::Text), ("start", Ty::I32), ("len", Ty::I32)],
                Ty::Text,
            ),
            Self::Find => (&[("text", Ty::Text), ("needle", Ty::Text)], Ty::I32),
            Self::Starts | Self::Ends => (
                &[("text", Ty::Text), ("part", Ty::Text)],
                Ty::Bool,
            ),
            Self::CharCount => (&[("text", Ty::Text)], Ty::I32),
            Self::FileWrite | Self::FileAppend => {
                (&[("path", Ty::Text), ("text", Ty::Text)], Ty::I32)
            }
            Self::EnvGet => (&[("name", Ty::Text)], Ty::Text),
            Self::EnvHas => (&[("name", Ty::Text)], Ty::Bool),
            Self::TimeUnix | Self::TimeMonoNs => (&[], Ty::I64),
            Self::SleepMs => (&[("ms", Ty::I32)], Ty::I32),
            Self::RandomByte | Self::Pid => (&[], Ty::I32),
            Self::ProcessRun => (&[("path", Ty::Text), ("arg", Ty::Text)], Ty::I32),
            Self::ProcessRun4 => (
                &[
                    ("path", Ty::Text),
                    ("arg1", Ty::Text),
                    ("arg2", Ty::Text),
                    ("arg3", Ty::Text),
                    ("arg4", Ty::Text),
                ],
                Ty::I32,
            ),
            Self::NetListen => (&[("port", Ty::I32)], Ty::I32),
            Self::NetPort | Self::NetClose => (&[("fd", Ty::I32)], Ty::I32),
            Self::NetAccept => {
                (&[("fd", Ty::I32), ("timeout_ms", Ty::I32)], Ty::I32)
            }
            Self::NetConnect => {
                (&[("port", Ty::I32), ("timeout_ms", Ty::I32)], Ty::I32)
            }
            Self::NetSend => (
                &[
                    ("fd", Ty::I32),
                    ("text", Ty::Text),
                    ("timeout_ms", Ty::I32),
                ],
                Ty::I32,
            ),
            Self::NetRecv => (
                &[
                    ("fd", Ty::I32),
                    ("max", Ty::I32),
                    ("timeout_ms", Ty::I32),
                ],
                Ty::I32,
            ),
            Self::NetByte => (&[("index", Ty::I32)], Ty::I32),
        }
    }
}

/// Collect signatures before checking bodies so forward and recursive calls work.
pub fn check(functions: &[Function]) -> Result<(), String> {
    check_module(functions, &[], &[], &[])
}


/// v0.7-12 interrupt-context restrictions, enforced statically.
/// Every function reachable from a ਰੁਕਾਵਟ handler by direct calls
/// is interrupt context. In interrupt context the checker rejects
/// anything that can block, allocate, or enter the hosted runtime:
/// thread spawn/partition/join, allocation/quota/free, DMA
/// transfer/completion waits, blocking lock acquire (ਤਾਲਾਬੰਦੋ —
/// if the interrupted code holds the lock this deadlocks; use
/// ਤਾਲਾਕੋਸ਼ਿਸ਼ and bail out), hosted IO/argv builtins, calls to
/// ਬਾਹਰੀ (extern) declarations whose bodies are unknown, indirect
/// or unknown calls (fail closed, never guessed safe), recursion
/// cycles (unbounded interrupt stack), and constructing a
/// ਸਫਾਈ (droppable) struct whose destructor would run here.
/// Allowed: arithmetic, text-view operations, atomics, volatile
/// MMIO in ਅਸੁਰੱਖਿਅਤ, fences, spin hint, try-lock and release,
/// and direct calls to local functions that obey the same rules.
fn check_interrupt_contexts(
    functions: &[Function],
    structs: &[StructDecl],
) -> Result<(), String> {
    fn collect_expr(expr: &Expr, calls: &mut Vec<(String, usize)>, lits: &mut Vec<String>) {
        match expr {
            Expr::Call(name, args, span) => {
                calls.push((name.clone(), *span));
                for a in args {
                    collect_expr(a, calls, lits);
                }
            }
            Expr::QualifiedCall(_, name, args, span) => {
                calls.push((name.clone(), *span));
                for a in args {
                    collect_expr(a, calls, lits);
                }
            }
            Expr::Index(_, i, _) => collect_expr(i, calls, lits),
            Expr::Unary(_, a) => collect_expr(a, calls, lits),
            Expr::Binary(_, l, r) => {
                collect_expr(l, calls, lits);
                collect_expr(r, calls, lits);
            }
            Expr::Variant(_, _, payload) => {
                if let Some(e) = payload {
                    collect_expr(e, calls, lits);
                }
            }
            Expr::StructLit(name, inits) => {
                lits.push(name.clone());
                for (_, e) in inits {
                    collect_expr(e, calls, lits);
                }
            }
            Expr::Field(base, _) => collect_expr(base, calls, lits),
            Expr::ClosurePair(_, captures, _) => {
                for capture in captures {
                    collect_expr(capture, calls, lits);
                }
            }
            _ => {}
        }
    }
    fn collect_stmt(stmt: &Stmt, calls: &mut Vec<(String, usize)>, lits: &mut Vec<String>) {
        match stmt {
            Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => collect_expr(e, calls, lits),
            Stmt::Assign(_, e, _) => collect_expr(e, calls, lits),
            Stmt::Store(_, i, v, _) => {
                collect_expr(i, calls, lits);
                collect_expr(v, calls, lits);
            }
            Stmt::DerefAssign(_, v) => collect_expr(v, calls, lits),
            Stmt::FieldAssign(_, _, v) => collect_expr(v, calls, lits),
            Stmt::Return(e, _) => {
                if let Some(e) = e {
                    collect_expr(e, calls, lits);
                }
            }
            Stmt::If(c, t, e) => {
                collect_expr(c, calls, lits);
                for s in t.iter().chain(e) {
                    collect_stmt(s, calls, lits);
                }
            }
            Stmt::While(c, body) => {
                collect_expr(c, calls, lits);
                for s in body {
                    collect_stmt(s, calls, lits);
                }
            }
            Stmt::Match(scrut, arms) => {
                collect_expr(scrut, calls, lits);
                for (_, _, body) in arms {
                    for s in body {
                        collect_stmt(s, calls, lits);
                    }
                }
            }
            Stmt::Unsafe(body) => {
                for s in body {
                    collect_stmt(s, calls, lits);
                }
            }
            Stmt::Break | Stmt::Continue => {}
        }
    }
    let by_name: HashMap<&str, &Function> =
        functions.iter().map(|f| (f.name.as_str(), f)).collect();
    // Hosted/blocking builtins banned in interrupt context when
    // they resolve to the intrinsic (a user function of the same
    // name is an ordinary local call and is checked transitively).
    let banned_builtin = |name: &str| -> Option<&'static str> {
        if by_name.contains_key(name) {
            return None;
        }
        match builtin(name, &[], false) {
            Some(
                Builtin::Read
                | Builtin::Write
                | Builtin::FileRead
                | Builtin::FileWrite
                | Builtin::FileAppend
                | Builtin::Arg
                | Builtin::ArgCount
                | Builtin::EnvGet
                | Builtin::EnvHas
                | Builtin::TimeUnix
                | Builtin::TimeMonoNs
                | Builtin::SleepMs
                | Builtin::RandomByte
                | Builtin::Pid
                | Builtin::ProcessRun
                | Builtin::ProcessRun4
                | Builtin::NetListen
                | Builtin::NetPort
                | Builtin::NetAccept
                | Builtin::NetConnect
                | Builtin::NetSend
                | Builtin::NetRecv
                | Builtin::NetByte
                | Builtin::NetClose,
            ) => Some("hosted IO/argv"),
            _ => None,
        }
    };
    for handler in functions.iter().filter(|f| f.interrupt) {
        // DFS over direct local calls; gray set detects recursion.
        fn visit(
            f: &Function,
            handler: &str,
            by_name: &HashMap<&str, &Function>,
            structs: &[StructDecl],
            banned_builtin: &dyn Fn(&str) -> Option<&'static str>,
            state: &mut HashMap<String, u8>,
        ) -> Result<(), String> {
            match state.get(f.name.as_str()) {
                Some(2) => return Ok(()),
                Some(1) => {
                    return Err(format!(
                        "interrupt handler '{handler}' reaches recursive call cycle through '{}': recursion in interrupt context is rejected (unbounded stack) (v0.7-12)",
                        f.name
                    ))
                }
                _ => {}
            }
            state.insert(f.name.clone(), 1);
            let mut calls = Vec::new();
            let mut lits = Vec::new();
            for stmt in &f.body {
                collect_stmt(stmt, &mut calls, &mut lits);
            }
            for lit in &lits {
                if structs.iter().any(|d| &d.name == lit && d.has_drop) {
                    return Err(format!(
                        "interrupt handler '{handler}' constructs droppable struct '{lit}' in '{}': ਸਫਾਈ destructor work is rejected in interrupt context (v0.7-12)",
                        f.name
                    ));
                }
            }
            for (name, span) in &calls {
                let banned: Option<&str> = if is_spawn(name)
                    || is_partition_spawn(name)
                    || is_value_spawn(name)
                {
                    Some("thread spawn")
                } else if is_join(name) {
                    Some("thread join (blocking wait)")
                } else if is_alloc(name) || is_quota_alloc(name) {
                    Some("allocation")
                } else if is_free(name) {
                    Some("free")
                } else if is_dma_transfer(name) || is_dma_complete(name) {
                    Some("DMA transfer/completion")
                } else if hardware(name) == Some(Hardware::InlineAsm) {
                    Some("inline assembly ਅਸੈਂਬਲੀ (rejected in interrupt context in this subset; use ਘੁੰਮਸੰਕੇਤ / atomics / try-lock)")
                } else if is_lock_acquire(name) && !by_name.contains_key(name.as_str()) {
                    Some("blocking lock acquire ਤਾਲਾਬੰਦੋ (use ਤਾਲਾਕੋਸ਼ਿਸ਼ try-lock and bail out)")
                } else {
                    banned_builtin(name)
                };
                if let Some(what) = banned {
                    return Err(format!(
                        "interrupt handler '{handler}' cannot use {what} ('{name}' in '{}') in interrupt context (v0.7-12) at byte {span}",
                        f.name
                    ));
                }
                if let Some(target) = by_name.get(name.as_str()) {
                    if target.interrupt {
                        return Err(format!(
                            "interrupt handler '{handler}' cannot call interrupt handler '{name}' (v0.7-12) at byte {span}"
                        ));
                    }
                    if target.extern_decl {
                        return Err(format!(
                            "interrupt handler '{handler}' cannot call extern declaration '{name}': its body is unknown, fail closed (v0.7-12) at byte {span}"
                        ));
                    }
                    visit(target, handler, by_name, structs, banned_builtin, state)?;
                } else if !(hardware(name).is_some()
                    || is_lock_try(name)
                    || is_lock_release(name)
                    || is_spin_hint(name)
                    || is_prefetch(name)
                    || is_checked_conversion(name)
                    || minmax(name).is_some()
                    || builtin(name, &[], false).is_some())
                {
                    return Err(format!(
                        "interrupt handler '{handler}' makes indirect or unknown call '{name}' in '{}': only direct calls to checked local functions are allowed in interrupt context, fail closed (v0.7-12) at byte {span}",
                        f.name
                    ));
                }
            }
            state.insert(f.name.clone(), 2);
            Ok(())
        }
        let mut state: HashMap<String, u8> = HashMap::new();
        visit(
            handler,
            &handler.name.clone(),
            &by_name,
            structs,
            &banned_builtin,
            &mut state,
        )?;
    }
    Ok(())
}

/// v0.12-36 raw-pointer inner validation: scalar and ਲਿਖਤ
/// inners are always fine; a ਬਣਤਰ inner must be a plain,
/// non-droppable aggregate with a defined layout. A ਸਫਾਈ
/// (droppable) inner is rejected so a whole-value load/store
/// through the pointer can never skip or duplicate
/// destruction, a ਸੀਬਣਤਰ inner stays rejected (plain
/// aggregate only in this slice), and an empty placeholder
/// (unresolved qualified type) fails closed. The parser
/// already rejects ਚੋਣ/reference/ਖਾਲੀ/ਕੰਮਪਤਾ/ਡੀਐਮਏ inners,
/// which have no raw code at all.
fn validate_raw_inner(ty: Ty, structs: &[StructDecl]) -> Result<(), String> {
    if let Some(Ty::Struct(index)) = ty.raw_inner() {
        let decl = structs.get(index as usize).ok_or_else(|| {
            format!(
                "raw pointer inner type must be a plain ਬਣਤਰ: unknown struct #{index}"
            )
        })?;
        if decl.has_drop || decl.c_layout || decl.fields.is_empty() {
            return Err(format!(
                "raw pointer inner type must be a plain ਬਣਤਰ: '{}' is droppable, ਸੀਬਣਤਰ or unresolved, and whole-value dereference of it is rejected (v0.12-36)",
                decl.name
            ));
        }
    }
    Ok(())
}

/// Check explicit single-core storage and the functions that can use it.
pub fn check_module(
    functions: &[Function],
    storage: &[Storage],
    structs: &[StructDecl],
    enums: &[EnumDecl],
) -> Result<(), String> {
    let mut arrays: std::collections::HashMap<&str, Ty> =
        std::collections::HashMap::new();
    let mut remaining = MAX_STORAGE_CELLS;
    for array in storage {
        if !valid_storage_name(&array.name) {
            return Err(format!("invalid storage name '{}'", array.name));
        }
        if arrays.insert(array.name.as_str(), array.elem).is_some() {
            return Err(format!("duplicate storage '{}'", array.name));
        }
        if array.elem.is_closure() || !array.elem.is_valid() {
            return Err(format!(
                "storage '{}' element type {} is not supported: a ਬੰਦਕੰਮ closure value cannot escape into storage (v0.12-39)",
                array.name,
                spelling(array.elem)
            ));
        }
        if array.len == 0 || array.len > remaining {
            return Err(format!(
                "invalid storage length for '{}': expected 1..={MAX_STORAGE_CELLS} cells, {remaining} remaining",
                array.name
            ));
        }
        remaining -= array.len;
    }
    // v0.12-36: every declared raw-pointer type (struct
    // field, enum payload, function parameter/result,
    // storage element) must have a plain inner; local
    // annotations and ਆਕਾਰ types are validated where they
    // are checked in the body, and address-of validates its
    // expected type again, so no droppable/ਸੀਬਣਤਰ inner can
    // reach dereference through any context.
    for decl in structs {
        for (_, ty) in &decl.fields {
            validate_raw_inner(*ty, structs)?;
        }
    }
    for decl in enums {
        for (_, payload) in &decl.variants {
            if let Some(ty) = payload {
                validate_raw_inner(*ty, structs)?;
            }
        }
    }
    for f in functions {
        for (_, ty) in &f.params {
            validate_raw_inner(*ty, structs)?;
        }
        validate_raw_inner(f.result, structs)?;
    }
    for array in storage {
        validate_raw_inner(array.elem, structs)?;
    }
    // Struct declarations: nominal aggregates. Fields may be
    // scalar, raw pointer, text (borrowed view, no ownership
    // transfer, never freed by the aggregate), or another
    // struct (by-value nesting). References, DMA tokens, enums
    // and unit fields stay rejected: their ownership/lifetime
    // rules are not defined for aggregates yet. A droppable
    // (ਸਫਾਈ) struct as a field is rejected so destruction can
    // never run twice through a copied outer value; an outer
    // ਸਫਾਈ owner may hold raw/text fields and its destructor
    // owns their cleanup. Recursive nesting (direct or
    // indirect) is rejected: infinite size, never guessed.
    for (index, decl) in structs.iter().enumerate() {
        if arrays.contains_key(decl.name.as_str()) {
            return Err(format!("struct '{}' conflicts with storage", decl.name));
        }
        for (field, ty) in &decl.fields {
            let ok = ty.is_numeric()
                || matches!(ty, Ty::Bool | Ty::Char | Ty::Text)
                || ty.is_raw()
                || matches!(ty, Ty::Struct(i) if (*i as usize) < structs.len());
            if !ok {
                return Err(format!(
                    "struct '{}' field '{field}' has unsupported type {} (scalar, raw-pointer, text or struct fields only in this subset)",
                    decl.name,
                    spelling(*ty)
                ));
            }
            if decl.c_layout && matches!(ty, Ty::Struct(_)) {
                return Err(format!(
                    "struct '{}' field '{field}': nested struct field in a ਸੀਬਣਤਰ is not supported yet (C layout of the inner aggregate is not defined here)",
                    decl.name
                ));
            }
            if let Ty::Struct(i) = ty {
                if structs[*i as usize].has_drop {
                    return Err(format!(
                        "struct '{}' field '{field}' is droppable struct '{}': ਸਫਾਈ aggregates cannot be nested by value in this subset",
                        decl.name, structs[*i as usize].name
                    ));
                }
            }
        }
        // Cycle check: DFS from this struct over struct fields.
        fn reaches(
            structs: &[StructDecl],
            from: usize,
            target: usize,
            seen: &mut [bool],
        ) -> bool {
            if seen[from] {
                return false;
            }
            seen[from] = true;
            structs[from].fields.iter().any(|(_, ty)| match ty {
                Ty::Struct(i) => {
                    *i as usize == target
                        || reaches(structs, *i as usize, target, seen)
                }
                _ => false,
            })
        }
        let mut seen = vec![false; structs.len()];
        if reaches(structs, index, index, &mut seen) {
            return Err(format!(
                "struct '{}' is recursive by value (infinite size): use a raw-pointer field for linked aggregates",
                decl.name
            ));
        }
    }
    // Enum declarations: nominal tagged unions, scalar payloads
    // only in this subset (copyable, native tagged layout).
    for decl in enums {
        if arrays.contains_key(decl.name.as_str()) {
            return Err(format!("enum '{}' conflicts with storage", decl.name));
        }
        for (variant, payload) in &decl.variants {
            if let Some(ty) = payload {
                if !(ty.is_numeric() || matches!(ty, Ty::Bool | Ty::Char) || ty.is_raw()) {
                    return Err(format!(
                        "enum '{}' variant '{variant}' has unsupported payload type {} (scalar or raw-pointer payloads only in this subset)",
                        decl.name,
                        spelling(*ty)
                    ));
                }
            }
        }
    }
    // Hash-indexed name/drop lookups: linear scans here were
    // O(functions * (structs + enums)) on hostile input.
    let struct_names: std::collections::HashSet<&str> =
        structs.iter().map(|d| d.name.as_str()).collect();
    let enum_names: std::collections::HashSet<&str> =
        enums.iter().map(|d| d.name.as_str()).collect();
    let mut drop_counts: HashMap<u8, usize> = HashMap::new();
    for f in functions {
        if let Some(index) = f.drop_for {
            *drop_counts.entry(index).or_default() += 1;
        }
    }
    for (index, decl) in structs.iter().enumerate() {
        if decl.has_drop && !drop_counts.contains_key(&(index as u8)) {
            return Err(format!(
                "struct '{}' declares ਸਫਾਈ but no destructor function is present",
                decl.name
            ));
        }
    }
    let mut signatures = HashMap::new();
    for f in functions {
        if arrays.contains_key(f.name.as_str()) {
            return Err(format!("function '{}' conflicts with storage", f.name));
        }
        if struct_names.contains(f.name.as_str()) {
            return Err(format!("function '{}' conflicts with struct", f.name));
        }
        if enum_names.contains(f.name.as_str()) {
            return Err(format!("function '{}' conflicts with enum", f.name));
        }
        if let Some(index) = f.drop_for {
            let decl = structs.get(index as usize);
            if decl.is_none_or(|d| !d.has_drop)
                || f.params.len() != 1
                || f.params[0].1 != Ty::Struct(index)
                || f.result != Ty::Unit
            {
                return Err(format!(
                    "ਸਫਾਈ destructor '{}' must take exactly one owner parameter and return ਖਾਲੀ (v0.4-16)",
                    f.name
                ));
            }
            if drop_counts.get(&index).copied().unwrap_or(0) != 1 {
                return Err(format!("duplicate ਸਫਾਈ destructor for struct #{index}"));
            }
        }
        // Closure values (v0.12-39) live only in locals and
        // parameters of ordinary functions: a closure result
        // or an extern signature would let the pair (and a
        // captured ਲਿਖਤ view) escape its frame, so both fail
        // closed. Invalid packed closure codes are data
        // errors, never signatures.
        if f.result.is_closure() {
            return Err(format!(
                "function '{}' cannot return a ਬੰਦਕੰਮ closure value: closures do not escape the local scope in this subset (v0.12-39)",
                f.name
            ));
        }
        for t in f.params.iter().map(|(_, t)| *t).chain([f.result]) {
            if t.is_closure() && !t.is_valid() {
                return Err(format!(
                    "function '{}' has an invalid ਬੰਦਕੰਮ closure type {} (v0.12-39)",
                    f.name,
                    spelling(t)
                ));
            }
            if f.extern_decl && t.is_closure() {
                return Err(format!(
                    "ਬਾਹਰੀ declaration '{}' cannot use a ਬੰਦਕੰਮ closure type: no extern/C closure ABI in this subset (v0.12-39)",
                    f.name
                ));
            }
        }
        if f.interrupt && (!f.params.is_empty() || f.result != Ty::Unit) {
            return Err(format!(
                "interrupt handler '{}' must have signature ਰੁਕਾਵਟ ਕੰਮ {}() with no parameters and no result (v0.6-15)",
                f.name, f.name
            ));
        }
        if f.extern_decl {
            // A ਸੀਬਣਤਰ in a ਬਾਹਰੀ signature is a C-boundary
            // aggregate (docs/C-ABI-DESIGN.md): only scalar
            // int/float/ਅੱਖਰ fields have a SysV form in this
            // subset. Bool/text/raw/nested fields, a ਸਫਾਈ
            // destructor and the empty aggregate fail closed
            // here, exactly as on the export side, instead of
            // silently crossing with the internal layout.
            // Plain ਬਣਤਰ stays the Nirmal-to-Nirmal separate
            // compilation ABI and never crosses to C.
            for t in f.params.iter().map(|(_, t)| *t).chain([f.result]) {
                if let Ty::Struct(i) = t {
                    if let Some(decl) = structs.get(i as usize) {
                        let classifiable = !decl.has_drop
                            && !decl.fields.is_empty()
                            && decl.fields.iter().all(|(_, field)| {
                                field.is_int()
                                    || field.is_float()
                                    || *field == Ty::Char
                            });
                        if decl.c_layout && !classifiable {
                            return Err(format!(
                                "ਬਾਹਰੀ declaration '{}' uses ਸੀਬਣਤਰ '{}' with no C-ABI aggregate form in this subset (scalar int/float/ਅੱਖਰ fields only; bool/text/raw/nested/drop/empty stay rejected, docs/C-ABI-DESIGN.md)",
                                f.name, decl.name
                            ));
                        }
                    }
                }
            }
        }
        if signatures.insert(f.name.as_str(), f).is_some() {
            return Err(format!("duplicate function '{}'", f.name));
        }
    }
    let partitioned = partitioned_spawns(functions)?;
    for target in value_spawn_targets(functions) {
        if partitioned.contains_key(&target) {
            return Err(format!(
                "'{target}' is both partition-spawned (ਵੰਡਚਲਾਓ) and value-spawned (ਸੌਂਪਚਲਾਓ/ਸੌਂਪਚਲਾਓ੨/ਸੌਂਪਚਲਾਓ੩/ਸੌਂਪਚਲਾਓ੪/ਸੌਂਪਚਲਾਓ੫/ਸੌਂਪਚਲਾਓ੬/ਸੌਂਪਚਲਾਓਲਿਖਤ): the masked-partition proof needs literal distinct ids, an arbitrary runtime capture cannot promise disjoint partitions (v0.12-22)"
            ));
        }
    }
    text_spawn_escape_check(functions, &signatures, structs)?;
    check_interrupt_contexts(functions, structs)?;
    // Compute once: module_is_threaded scans every body, so
    // calling it per function made check_module O(N^2) in the
    // declaration count (hostile-source DoS, NIR-QA-01 F1:
    // 20k trivial functions took ~19 s). Hoisted, checking is
    // linear in total source size for this scan.
    let threaded = module_is_threaded(functions);
    for f in functions {
        if f.extern_decl {
            // Interface declaration (v0.5-20): signature checked
            // at call sites; the body is another object's problem.
            continue;
        }
        let mut body = Body {
            function: f.name.as_str(),
            signatures: &signatures,
            arrays: &arrays,
            locals: HashMap::new(),
            result: f.result,
            depth: 0,
            borrows: Vec::new(),
            reborrows: Vec::new(),
            unsafe_depth: 0,
            threaded,
            partition_param: if partitioned.contains_key(f.name.as_str()) {
                f.params.first().map(|(n, _)| n.as_str())
            } else {
                None
            },
            partitioned: &partitioned,
            structs,
            enums,
        };
        body.check_function(f)
            .map_err(|msg| format!("in function '{}': {msg}", f.name))?;
    }
    Ok(())
}

/// Resolve the host or freestanding wrapper's entry in a checked module.
pub fn entry_index(functions: &[Function], name: &str) -> Result<usize, String> {
    let index = functions
        .iter()
        .position(|f| f.name == name)
        .ok_or_else(|| format!("unknown entry function '{name}'"))?;
    let f = &functions[index];
    if f.interrupt {
        return Err(format!(
            "interrupt handler '{name}' cannot be the program entry (v0.6-15)"
        ));
    }
    if !f.params.is_empty() || f.result != Ty::I32 {
        return Err(format!("entry must have signature ਕੰਮ {name}() -> ਪੂਰਨ੩੨"));
    }
    Ok(index)
}

struct Binding {
    ty: Ty,
    mutable: bool,
    /// Exclusive references are move-only: after a move the binding
    /// cannot be read until reinitialized (v0.4-01/02/04).
    moved: bool,
    /// Lexical block depth of the declaration.
    depth: usize,
    /// For a reference binding, the local owner it borrows from.
    /// None for reference parameters (caller-owned storage).
    origin: Option<String>,
}

struct Body<'a> {
    function: &'a str,
    signatures: &'a HashMap<&'a str, &'a Function>,
    arrays: &'a std::collections::HashMap<&'a str, Ty>,
    locals: HashMap<&'a str, Binding>,
    result: Ty,
    depth: usize,
    /// Active lexical borrows: (owner, reference binding, exclusive).
    /// A borrow lives while its reference binding is in scope; checking
    /// is fully static, with no runtime bookkeeping.
    borrows: Vec<(String, String, bool)>,
    /// Active reborrows: (parent reference, child holder,
    /// exclusive). While a child lives, conflicting use of the
    /// parent is suspended (spec v0.4 reborrowing); the child
    /// also holds a plain borrow entry against the ultimate
    /// owner when that owner is a local.
    reborrows: Vec<(String, String, bool)>,
    /// Nesting depth of ਅਸੁਰੱਖਿਅਤ { } blocks. Raw pointer
    /// dereference/arithmetic and raw-to-reference conversion
    /// require depth > 0 (v0.4-12/13/20).
    unsafe_depth: usize,
    threaded: bool,
    /// Partition parameter name when this function is only ever
    /// partition-spawned: masked partition storage form is safe.
    partition_param: Option<&'a str>,
    /// Functions that may only run as partitioned threads.
    partitioned: &'a HashMap<String, Vec<i128>>,
    structs: &'a [StructDecl],
    enums: &'a [EnumDecl],
}

fn spelling(ty: Ty) -> String {
    ty.spelling()
}

fn expect(what: &str, expected: Ty, actual: Ty) -> Result<(), String> {
    expect_span(what, expected, actual, 0)
}

fn expect_span(what: &str, expected: Ty, actual: Ty, span: usize) -> Result<(), String> {
    if expected != actual {
        let at = if span > 0 {
            format!(" at byte {span}")
        } else {
            String::new()
        };
        return Err(format!(
            "type mismatch for {what}: expected {}, found {}{at}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
            spelling(expected),
            spelling(actual)
        ));
    }
    Ok(())
}

fn check_args<'a>(
    name: &str,
    span: usize,
    params: impl ExactSizeIterator<Item = (&'a str, Ty)>,
    args: &[Ty],
) -> Result<(), String> {
    if params.len() != args.len() {
        return Err(format!(
            "wrong argument count for '{name}': expected {}, found {} at byte {span}",
            params.len(),
            args.len()
        ));
    }
    for ((param, ty), &arg) in params.zip(args) {
        expect_span(param, ty, arg, span).map_err(|msg| format!("call to '{name}': {msg}"))?;
    }
    Ok(())
}

impl<'a> Body<'a> {
    fn check_function(&mut self, f: &'a Function) -> Result<(), String> {
        for (name, ty) in &f.params {
            self.declare(name, *ty, false, 0)?;
        }
        let stops = self.block(&f.body, false)?;
        if !stops && self.result != Ty::Unit {
            return Err(format!(
                "missing return of type {}। ਹਰ ਰਾਹ ਉੱਤੇ ਵਾਪਸ ਨਾਲ ਜਵਾਬ ਦਿਓ।",
                spelling(self.result)
            ));
        }
        Ok(())
    }

    fn declare(&mut self, name: &'a str, ty: Ty, mutable: bool, span: usize) -> Result<(), String> {
        if self.arrays.contains_key(name) {
            return Err(format!("local '{name}' shadows storage at byte {span}"));
        }
        if ty == Ty::Unit {
            return Err(format!(
                "'{name}' cannot have unit type ਖਾਲੀ at byte {span}"
            ));
        }
        if self
            .locals
            .insert(
                name,
                Binding {
                    ty,
                    mutable,
                    moved: false,
                    depth: self.depth,
                    origin: None,
                },
            )
            .is_some()
        {
            return Err(format!(
                "duplicate or shadowed local '{name}' at byte {span}"
            ));
        }
        Ok(())
    }

    fn lookup(&self, name: &str, span: usize) -> Result<&Binding, String> {
        if self.arrays.contains_key(name) {
            return Err(format!("storage '{name}' requires an index at byte {span}"));
        }
        self.locals.get(name).ok_or_else(|| {
            format!(
                "unknown local '{name}' at byte {span}{}",
                did_you_mean(
                    name,
                    self.locals
                        .keys()
                        .copied()
                        .chain(self.arrays.keys().copied()),
                )
            )
        })
    }

    fn read(&self, name: &str) -> Result<&Binding, String> {
        let binding = self.lookup(name, 0)?;
        if binding.moved {
            return Err(format!(
                "read of moved value '{name}': reinitialize it before use। ਮੁੱਲ ਤਬਦੀਲ ਹੋ ਗਿਆ ਹੈ, ਮੁੜ ਰੱਖੋ।"
            ));
        }
        Ok(binding)
    }

    fn active_borrow(&self, owner: &str) -> Option<bool> {
        // Some(true) if any exclusive borrow is active, Some(false) if
        // only shared borrows are, None if the owner is unborrowed.
        let mut shared = false;
        for (o, _, exclusive) in &self.borrows {
            if o == owner {
                if *exclusive {
                    return Some(true);
                }
                shared = true;
            }
        }
        shared.then_some(false)
    }

    /// True when using reference `name` would conflict with an
    /// active reborrow of it: an exclusive parent is suspended by
    /// any child, a shared parent only by an exclusive child
    /// (which a shared parent cannot produce, so shared+shared
    /// coexists). Reborrowing itself is checked in `borrow`.
    fn reborrow_suspended(&self, name: &str) -> bool {
        let exclusive_parent = self
            .locals
            .get(name)
            .is_some_and(|b| b.ty.is_exclusive_ref());
        self.reborrows
            .iter()
            .any(|(parent, _, exclusive)| parent == name && (exclusive_parent || *exclusive))
    }

    /// Validate creating a borrow of `owner` (or, with
    /// `reborrow`, a child borrow through reference `owner`);
    /// returns its type. Registration happens in `consume`.
    fn borrow(&self, owner: &str, exclusive: bool, reborrow: bool) -> Result<Ty, String> {
        let binding = self.read(owner)?;
        if reborrow {
            let Some(inner) = binding.ty.ref_inner() else {
                return Err(format!(
                    "reborrow '&*{owner}' needs a reference binding, found {}: borrow the owner with &{owner} instead",
                    spelling(binding.ty)
                ));
            };
            if exclusive && !binding.ty.is_exclusive_ref() {
                return Err(format!(
                    "exclusive reborrow of shared reference '{owner}' is rejected: a shared reference cannot grant exclusive access"
                ));
            }
            // Children of one parent conflict exactly like borrows
            // of one owner: shared+shared coexists, anything with
            // an exclusive child conflicts.
            if self.reborrows.iter().any(|(parent, _, child_exclusive)| {
                parent == owner && (exclusive || *child_exclusive)
            }) {
                return Err(format!(
                    "reborrow of '{owner}' conflicts with an active reborrow of the same parent"
                ));
            }
            let made = if exclusive {
                Ty::exclusive(inner)
            } else {
                Ty::shared(inner)
            };
            return made.ok_or_else(|| {
                format!(
                    "cannot reborrow {} in this subset (scalar inner types only)",
                    spelling(inner)
                )
            });
        }
        if binding.ty.is_ref() {
            return Err(format!(
                "cannot borrow reference '{owner}' directly: reborrow it with &*{owner} (shared) or &ਬਦਲ *{owner} (exclusive, from &ਬਦਲ only)"
            ));
        }
        if exclusive && !binding.mutable {
            return Err(format!(
                "exclusive borrow of immutable '{owner}': declare it with ਬਦਲ"
            ));
        }
        match self.active_borrow(owner) {
            Some(true) => Err(format!(
                "borrow of '{owner}' conflicts with an active exclusive borrow"
            )),
            Some(false) if exclusive => Err(format!(
                "exclusive borrow of '{owner}' conflicts with an active shared borrow"
            )),
            _ => {
                let made = if exclusive {
                    Ty::exclusive(binding.ty)
                } else {
                    Ty::shared(binding.ty)
                };
                made.ok_or_else(|| {
                    format!(
                        "cannot borrow {} in this subset (scalar inner types only)",
                        spelling(binding.ty)
                    )
                })
            }
        }
    }

    fn struct_decl(&self, ty: Ty) -> Option<&'a StructDecl> {
        match ty {
            Ty::Struct(i) => self.structs.get(i as usize),
            _ => None,
        }
    }

    fn enum_decl(&self, ty: Ty) -> Option<&'a EnumDecl> {
        match ty {
            Ty::Enum(i) => self.enums.get(i as usize),
            _ => None,
        }
    }

    fn require_unsafe(&self, what: &str) -> Result<(), String> {
        if self.unsafe_depth == 0 {
            return Err(format!(
                "{what} outside unsafe is rejected: wrap it in ਅਸੁਰੱਖਿਅਤ {{ }} and uphold the pointer obligations (liveness, alignment, bounds, aliasing) yourself। ਅਸੁਰੱਖਿਅਤ ਬਲਾਕ ਤੋਂ ਬਾਹਰ ਇਹ ਨਹੀਂ ਹੋ ਸਕਦਾ।"
            ));
        }
        Ok(())
    }

    /// v0.6 hardware intrinsic call. Unsafe boundary first
    /// (v0.6-05/06), then exact argument shape: a raw integer
    /// pointer, a value for writes (exclusive pointer required),
    /// and a named memory order for atomics with load/store
    /// validity (v0.6-09/10). Unsupported widths are diagnosed
    /// (v0.6-11); there is no hidden lock fallback.
    fn hardware_call(
        &mut self,
        hw: Hardware,
        name: &str,
        args: &[Expr],
        span: usize,
    ) -> Result<Ty, String> {
        let want = match hw {
            Hardware::VolatileRead => 1,
            Hardware::VolatileWrite | Hardware::AtomicLoad => 2,
            Hardware::AtomicStore | Hardware::AtomicAdd | Hardware::AtomicExchange
            | Hardware::AtomicSub | Hardware::AtomicAnd | Hardware::AtomicOr
            | Hardware::AtomicXor | Hardware::AtomicNand | Hardware::AtomicMin | Hardware::AtomicMax => 3,
            Hardware::AtomicCompareExchange | Hardware::AtomicWeakCompareExchange => 4,
            Hardware::Fence => 0,
            Hardware::RegisterRead => 1,
            Hardware::InlineAsm => 1,
        };
        // E133 ordered fence: ਅੜਿੱਕਾ() stays seq_cst;
        // ਅੜਿੱਕਾ(ਕ੍ਰਮ) takes one named order. A relaxed fence
        // orders nothing and is rejected, never guessed.
        if hw == Hardware::Fence {
            if args.len() > 1 {
                return Err(format!(
                    "wrong argument count for '{name}': expected 0 or 1, found {} at byte {span}",
                    args.len()
                ));
            }
            self.require_unsafe(&format!("hardware intrinsic '{name}'"))?;
            if let Some(arg) = args.first() {
                let order_name = match arg {
                    Expr::Name(n, _) => n.as_str(),
                    _ => {
                        return Err(format!(
                            "fence order for {name} must be a named order (ਗ੍ਰਹਿਣ, ਰਿਹਾਈ, ਗ੍ਰਹਿਣਛੱਡ, ਕ੍ਰਮਬੱਧ), never guessed at byte {span}"
                        ))
                    }
                };
                match atomic_order(order_name) {
                    Some("acquire" | "release" | "acq_rel" | "seq_cst") => {}
                    Some(_) => {
                        return Err(format!(
                            "invalid fence order '{order_name}' for {name}: a relaxed fence orders nothing; expected ਗ੍ਰਹਿਣ, ਰਿਹਾਈ, ਗ੍ਰਹਿਣਛੱਡ or ਕ੍ਰਮਬੱਧ at byte {span}"
                        ))
                    }
                    None => {
                        return Err(format!(
                            "unknown fence order '{order_name}' for {name}: expected ਗ੍ਰਹਿਣ, ਰਿਹਾਈ, ਗ੍ਰਹਿਣਛੱਡ or ਕ੍ਰਮਬੱਧ at byte {span}"
                        ))
                    }
                }
            }
            return Ok(Ty::Unit);
        }
        if args.len() != want {
            return Err(format!(
                "wrong argument count for '{name}': expected {want}, found {} at byte {span}",
                args.len()
            ));
        }
        if hw == Hardware::RegisterRead {
            self.require_unsafe(&format!("hardware intrinsic '{name}'"))?;
            // Register operand is a static text literal naming an
            // x86-64 GPR; invalid operands are diagnosed where
            // statically known (v0.6-04), never guessed.
            let reg = match &args[0] {
                Expr::Text(t) => t.as_str(),
                _ => {
                    return Err(format!(
                        "register operand for {name} must be a static text literal naming an x86-64 register, never guessed at byte {span}"
                    ))
                }
            };
            register_name(reg).ok_or_else(|| {
                format!("invalid register operand '{reg}' for {name}: expected an x86-64 64-bit general-purpose register (rax..r15) (v0.6-04) at byte {span}")
            })?;
            return Ok(Ty::U64);
        }
        if hw == Hardware::InlineAsm {
            self.require_unsafe(&format!("hardware intrinsic '{name}'"))?;
            let template = match &args[0] {
                Expr::Text(t) => t.as_str(),
                _ => {
                    return Err(format!(
                        "inline assembly template for {name} must be a static text literal naming an allowlisted template, never guessed at byte {span}"
                    ))
                }
            };
            return asm_template(template).ok_or_else(|| {
                format!("invalid inline assembly template '{template}' for {name}: expected one of pause, mfence, lfence, sfence, cli, sti, hlt, rdtsc (constrained typed inline assembly, docs/FREESTANDING.md) at byte {span}")
            });
        }
        // A storage cell operand (a[0]) is synchronized shared
        // storage: atomic access to it is safe code (v0.4-19),
        // no ਅਸੁਰੱਖਿਅਤ needed. Volatile on storage would be
        // unsynchronized, so it stays rejected. A raw pointer
        // operand proves nothing and needs ਅਸੁਰੱਖਿਅਤ as before.
        let (inner, exclusive) = match &args[0] {
            Expr::Index(storage, index, cell_span) if self.arrays.contains_key(storage.as_str()) => {
                if matches!(hw, Hardware::VolatileRead | Hardware::VolatileWrite) {
                    return Err(format!(
                        "volatile access to shared storage '{storage}' is unsynchronized and prohibited in safe code (v0.4-19): use ਪਰਮਾਣੂਪੜ੍ਹੋ/ਪਰਮਾਣੂਲਿਖੋ/ਪਰਮਾਣੂਵਧਾਓ at byte {cell_span}"
                    ));
                }
                expect(
                    "storage index",
                    Ty::I32,
                    self.expr_ctx(index, Some(Ty::I32))?,
                )?;
                (self.arrays[storage.as_str()], true)
            }
            _ => {
                self.require_unsafe(&format!("hardware intrinsic '{name}'"))?;
                let ptr = self.expr(&args[0])?;
                let inner = ptr.raw_inner().ok_or_else(|| {
                    format!(
                        "type mismatch for {name}: expected a raw pointer (*T or *ਬਦਲ T) or a shared storage cell, found {}",
                        spelling(ptr)
                    )
                })?;
                (inner, ptr.is_exclusive_ptr())
            }
        };
        if !inner.is_int() {
            return Err(format!(
                "unsupported atomic/volatile width for {name}: {} is not an integer width in this subset; no hidden lock fallback (v0.6-11)",
                spelling(inner)
            ));
        }
        let write = matches!(
            hw,
            Hardware::VolatileWrite | Hardware::AtomicStore | Hardware::AtomicAdd
            | Hardware::AtomicExchange | Hardware::AtomicSub | Hardware::AtomicAnd
            | Hardware::AtomicOr | Hardware::AtomicXor | Hardware::AtomicNand
            | Hardware::AtomicMin | Hardware::AtomicMax | Hardware::AtomicCompareExchange
        );
        if write && !exclusive {
            return Err(format!(
                "mutation through shared pointer: {name} needs *ਬਦਲ {}",
                spelling(inner)
            ));
        }
        if write {
            let value = self.expr_ctx(&args[1], Some(inner))?;
            expect(name, inner, value)?;
            if matches!(hw, Hardware::AtomicCompareExchange | Hardware::AtomicWeakCompareExchange) {
                let desired = self.expr_ctx(&args[2], Some(inner))?;
                expect(name, inner, desired)?;
            }
        }
        if matches!(
            hw,
            Hardware::AtomicLoad | Hardware::AtomicStore | Hardware::AtomicAdd
                | Hardware::AtomicExchange | Hardware::AtomicSub | Hardware::AtomicAnd
                | Hardware::AtomicOr | Hardware::AtomicXor | Hardware::AtomicNand
                | Hardware::AtomicMin | Hardware::AtomicMax | Hardware::AtomicCompareExchange
        ) {
            let order_arg = &args[args.len() - 1];
            let order_name = match order_arg {
                Expr::Name(n, _) => n.as_str(),
                _ => {
                    return Err(format!(
                        "atomic order for {name} must be a named order (ਢਿੱਲਾ, ਗ੍ਰਹਿਣ, ਰਿਹਾਈ, ਗ੍ਰਹਿਣਛੱਡ, ਕ੍ਰਮਬੱਧ), never guessed"
                    ))
                }
            };
            let order = atomic_order(order_name).ok_or_else(|| {
                format!(
                    "unknown atomic order '{order_name}' for {name}: expected ਢਿੱਲਾ, ਗ੍ਰਹਿਣ, ਰਿਹਾਈ, ਗ੍ਰਹਿਣਛੱਡ or ਕ੍ਰਮਬੱਧ"
                )
            })?;
            // C/C++ validity: a load cannot release, a store
            // cannot acquire (v0.6-09/10).
            if hw == Hardware::AtomicLoad && matches!(order, "release" | "acq_rel") {
                return Err(format!(
                    "invalid atomic load order '{order_name}': loads cannot use release or acquire-release (v0.6-09)"
                ));
            }
            if hw == Hardware::AtomicStore && matches!(order, "acquire" | "acq_rel") {
                return Err(format!(
                    "invalid atomic store order '{order_name}': stores cannot use acquire or acquire-release (v0.6-10)"
                ));
            }
        }
        // Fetch-add returns the previous value; plain stores
        // and volatile writes return ਖਾਲੀ. E129 weak CAS
        // returns ਤਰਕ success: spurious failure cannot be
        // distinguished from a previous-value result.
        if hw == Hardware::AtomicWeakCompareExchange {
            return Ok(Ty::Bool);
        }
        Ok(if matches!(hw, Hardware::AtomicAdd | Hardware::AtomicExchange | Hardware::AtomicSub
            | Hardware::AtomicAnd | Hardware::AtomicOr | Hardware::AtomicXor | Hardware::AtomicNand
            | Hardware::AtomicMin | Hardware::AtomicMax
            | Hardware::AtomicCompareExchange) || !write {
            inner
        } else {
            Ty::Unit
        })
    }

    /// Address-of creating a raw pointer: `&x` in a *T context,
    /// `&ਬਦਲ x` in a *ਬਦਲ T context (downgrade to *T allowed).
    /// Scalar creation is safe and registers no borrow; the
    /// raw pointer proves nothing, so using it needs
    /// ਅਸੁਰੱਖਿਅਤ. v0.12-36: a ਲਿਖਤ or plain-ਬਣਤਰ local may
    /// also be addressed, but only inside ਅਸੁਰੱਖਿਅਤ, and a
    /// droppable/ਸੀਬਣਤਰ inner fails closed here as well as
    /// at the declaration scan.
    fn raw_address(
        &self,
        owner: &str,
        exclusive: bool,
        reborrow: bool,
        expected: Ty,
    ) -> Result<Ty, String> {
        let binding = self.read(owner)?;
        // &*r in a raw context is the parent reference's pointer;
        // it proves nothing, so no borrow is registered and using
        // the result needs ਅਸੁਰੱਖਿਅਤ like any raw pointer.
        let inner = if reborrow {
            let Some(inner) = binding.ty.ref_inner() else {
                return Err(format!(
                    "reborrow '&*{owner}' needs a reference binding, found {}",
                    spelling(binding.ty)
                ));
            };
            if exclusive && !binding.ty.is_exclusive_ref() {
                return Err(format!(
                    "exclusive reborrow of shared reference '{owner}' is rejected: a shared reference cannot grant exclusive access"
                ));
            }
            inner
        } else {
            if binding.ty.ptr_inner().is_some()
                || matches!(binding.ty, Ty::Unit | Ty::Enum(_))
                || binding.ty.is_fn_ptr()
                || binding.ty.is_dma()
            {
                return Err(format!(
                    "cannot take a raw pointer to {} '{owner}' in this subset (scalar, ਲਿਖਤ or plain ਬਣਤਰ inner types only)",
                    spelling(binding.ty)
                ));
            }
            if matches!(binding.ty, Ty::Text | Ty::Struct(_)) {
                self.require_unsafe(&format!(
                    "address-of {} '{owner}' creating a raw pointer",
                    spelling(binding.ty)
                ))?;
                validate_raw_inner(expected, self.structs)?;
            }
            if exclusive && !binding.mutable {
                return Err(format!(
                    "raw mutable pointer to immutable '{owner}': declare it with ਬਦਲ"
                ));
            }
            binding.ty
        };
        if expected.is_exclusive_ptr() && !exclusive {
            return Err(format!(
                "type mismatch: &{owner} is shared, cannot create {} (use &ਬਦਲ {owner})",
                spelling(expected)
            ));
        }
        if expected.raw_inner() != Some(inner) {
            return Err(format!(
                "type mismatch: expected {}, found raw pointer to {}",
                spelling(expected),
                spelling(inner)
            ));
        }
        Ok(expected)
    }

    /// Register a borrow held by reference binding `holder`, checking
    /// the holder does not outlive the owner (v0.4-10).
    fn hold_borrow(
        &mut self,
        owner: &str,
        holder: &str,
        exclusive: bool,
        holder_depth: usize,
    ) -> Result<(), String> {
        let owner_depth = self.lookup(owner, 0)?.depth;
        if holder_depth < owner_depth {
            return Err(format!(
                "borrow of '{owner}' would outlive its owner: '{holder}' is declared in an outer scope"
            ));
        }
        self.borrows
            .push((owner.to_string(), holder.to_string(), exclusive));
        if let Some(binding) = self.locals.get_mut(holder) {
            binding.origin = Some(owner.to_string());
        }
        Ok(())
    }

    /// After checking a bind/assign/return/argument value, apply move
    /// and borrow-registration effects. `holder` is the receiving
    /// binding for bind/assign, None for return/argument (the borrow
    /// or move leaves this scope; return of a local borrow is
    /// rejected by the caller).
    fn consume(&mut self, value: &Expr, holder: Option<(&str, usize)>) -> Result<(), String> {
        match value {
            Expr::Borrow(owner, exclusive, reborrow) => {
                if let Some((holder, depth)) = holder {
                    if *reborrow && holder == owner.as_str() {
                        return Err(format!(
                            "cannot assign a reborrow of '{owner}' back into '{owner}': bind the child to a new name so the parent suspension is lexical"
                        ));
                    }
                    // A raw pointer holder registers no borrow: the
                    // pointer proves nothing and using it needs
                    // ਅਸੁਰੱਖਿਅਤ, where obligations are the caller's.
                    let raw = self
                        .locals
                        .get(holder)
                        .is_some_and(|binding| binding.ty.is_raw());
                    if !raw {
                        if *reborrow {
                            // The child holds the ultimate owner's
                            // borrow (when local) and suspends the
                            // parent until the child scope ends.
                            let origin = self
                                .locals
                                .get(owner.as_str())
                                .and_then(|b| b.origin.clone());
                            if let Some(ultimate) = origin {
                                self.hold_borrow(&ultimate, holder, *exclusive, depth)?;
                            }
                            self.reborrows
                                .push((owner.clone(), holder.to_string(), *exclusive));
                        } else {
                            self.hold_borrow(owner, holder, *exclusive, depth)?;
                        }
                    }
                }
                Ok(())
            }
            Expr::Name(name, _) => {
                // Function name as ਕੰਮਪਤਾ value: copyable code
                // pointer, nothing to move or borrow.
                if !self.locals.contains_key(name.as_str())
                    && self.signatures.contains_key(name.as_str())
                {
                    return Ok(());
                }
                let (ty, origin) = {
                    let binding = self.read(name)?;
                    (binding.ty, binding.origin.clone())
                };
                let droppable = matches!(ty, Ty::Struct(i)
                    if self.structs.get(i as usize).is_some_and(|d| d.has_drop));
                if ty.is_exclusive_ref() || ty.is_dma() || droppable {
                    // Move: the old binding is invalid until
                    // reinitialized. A ਸਫਾਈ owner is move-only so
                    // destruction happens exactly once (v0.4-16);
                    // the old binding is invalid until
                    // reinitialized; the borrow changes holder.
                    if let Some(binding) = self.locals.get_mut(name.as_str()) {
                        binding.moved = true;
                        binding.origin = None;
                    }
                    if let Some((holder, _)) = holder {
                        for borrow in &mut self.borrows {
                            if borrow.1 == *name {
                                borrow.1 = holder.to_string();
                            }
                        }
                        for reborrow in &mut self.reborrows {
                            if reborrow.1 == *name {
                                reborrow.1 = holder.to_string();
                            }
                        }
                    } else if !ty.is_dma() {
                        // Moved into a call/return: the borrow ends
                        // when the call returns, so the owner is
                        // usable again afterwards (v0.5-06). A DMA
                        // token is the exception: the device still
                        // owns the buffer after the call, so the
                        // owner stays borrowed (conservative, sound)
                        // until completion through the token binding.
                        self.borrows.retain(|borrow| borrow.1 != *name);
                        self.reborrows.retain(|reborrow| reborrow.1 != *name);
                    }
                    if let Some((holder, _)) = holder {
                        if let Some(binding) = self.locals.get_mut(holder) {
                            binding.origin = origin;
                        }
                    }
                } else if ty.is_ref() {
                    // Shared references are copyable; the copy holds
                    // the same borrow (and the same parent
                    // suspension, when the source is a reborrow
                    // child) for its own scope.
                    if let Some((holder, depth)) = holder {
                        if let Some(owner) = origin {
                            self.hold_borrow(&owner, holder, false, depth)?;
                        }
                        let parents: Vec<String> = self
                            .reborrows
                            .iter()
                            .filter(|(_, child, _)| child == name)
                            .map(|(parent, _, _)| parent.clone())
                            .collect();
                        for parent in parents {
                            self.reborrows.push((parent, holder.to_string(), false));
                        }
                    }
                }
                Ok(())
            }
            Expr::Call(name, args, _) if is_dma_transfer(name) || is_dma_complete(name) => {
                // DMA transfer/completion (v0.6-19): the exclusive
                // borrow changes holder instead of ending. Transfer
                // moves &ਬਦਲ into the token binding; completion
                // moves the token into the returned &ਬਦਲ binding.
                // With no holder (return/argument/eval) the source
                // binding is still consumed; a discarded completion
                // ends the borrow, a discarded transfer does not.
                let Some(arg) = args.first() else {
                    return Ok(());
                };
                match arg {
                    Expr::Borrow(owner, _, reborrow) => {
                        if let Some((holder, depth)) = holder {
                            if *reborrow {
                                // Token over a reborrowed buffer:
                                // the parent stays suspended while
                                // the token (then the completed
                                // reference) lives.
                                let origin = self
                                    .locals
                                    .get(owner.as_str())
                                    .and_then(|b| b.origin.clone());
                                if let Some(ultimate) = origin {
                                    self.hold_borrow(&ultimate, holder, true, depth)?;
                                }
                                self.reborrows
                                    .push((owner.clone(), holder.to_string(), true));
                            } else {
                                self.hold_borrow(owner, holder, true, depth)?;
                            }
                        }
                    }
                    Expr::Name(source, _) => {
                        let origin = self
                            .locals
                            .get(source.as_str())
                            .and_then(|b| b.origin.clone());
                        if let Some(binding) = self.locals.get_mut(source.as_str()) {
                            binding.moved = true;
                            binding.origin = None;
                        }
                        if let Some((holder, _)) = holder {
                            for borrow in &mut self.borrows {
                                if borrow.1 == *source {
                                    borrow.1 = holder.to_string();
                                }
                            }
                            for reborrow in &mut self.reborrows {
                                if reborrow.1 == *source {
                                    reborrow.1 = holder.to_string();
                                }
                            }
                            if let Some(binding) = self.locals.get_mut(holder) {
                                binding.origin = origin;
                            }
                        } else if is_dma_complete(name) {
                            self.borrows.retain(|borrow| borrow.1 != *source);
                            self.reborrows.retain(|reborrow| reborrow.1 != *source);
                        }
                    }
                    _ => {}
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn index(&mut self, name: &str, index: &Expr, span: usize) -> Result<(), String> {
        if self.threaded && !self.partition_form(index) {
            return Err(format!(
                "unsynchronized storage access to '{name}' is prohibited in safe code once the module spawns threads (v0.4-19): use ਪਰਮਾਣੂਪੜ੍ਹੋ/ਪਰਮਾਣੂਲਿਖੋ/ਪਰਮਾਣੂਵਧਾਓ on the storage cell at byte {span}"
            ));
        }
        if !self.arrays.contains_key(name) {
            return Err(format!("unknown storage '{name}' at byte {span}"));
        }
        // Even constant indices use the same runtime bounds guard as variables.
        expect(
            "storage index",
            Ty::I32,
            self.expr_ctx(index, Some(Ty::I32))?,
        )
    }

    /// `(id << SHIFT) + (x & MASK)` with MASK < 2^SHIFT, either
    /// operand order: offset provably inside this partition.
    fn partition_form(&self, index: &Expr) -> bool {
        let Some(param) = self.partition_param else {
            return false;
        };
        let part = |e: &Expr| match e {
            Expr::Binary(op, lhs, rhs) if op == "<<" => match (lhs.as_ref(), rhs.as_ref()) {
                (Expr::Name(n, _), Expr::Int(shift))
                    if n == param && (1..=24).contains(shift) =>
                {
                    Some(*shift)
                }
                _ => None,
            },
            _ => None,
        };
        let masked = |e: &Expr| match e {
            Expr::Binary(op, _, rhs) if op == "&" => match rhs.as_ref() {
                Expr::Int(mask) if *mask >= 0 => Some(*mask),
                _ => None,
            },
            _ => None,
        };
        match index {
            Expr::Binary(op, lhs, rhs) if op == "+" => {
                let (shift, mask) = match (part(lhs), masked(rhs), part(rhs), masked(lhs)) {
                    (Some(s), Some(m), _, _) => (s, m),
                    (_, _, Some(s), Some(m)) => (s, m),
                    _ => return false,
                };
                mask < (1i128 << shift)
            }
            _ => false,
        }
    }

    // True if execution cannot fall through to the next statement.
    // A loop might never execute, so only a fully terminating if or a direct
    // control transfer guarantees that the enclosing block stops.
    fn block(&mut self, stmts: &'a [Stmt], in_loop: bool) -> Result<bool, String> {
        self.depth += 1;
        let depth = self.depth;
        let result = self.block_inner(stmts, in_loop, depth);
        self.depth -= 1;
        result
    }

    fn block_inner(
        &mut self,
        stmts: &'a [Stmt],
        in_loop: bool,
        depth: usize,
    ) -> Result<bool, String> {
        let mut stops = false;
        for stmt in stmts {
            if stops {
                // E119 with a span where the statement carries one,
                // so the caret lands on the dead line.
                let span = match stmt {
                    Stmt::Bind(_, _, _, _, span)
                    | Stmt::Assign(_, _, span)
                    | Stmt::Store(_, _, _, span)
                    | Stmt::Return(_, span) => Some(*span),
                    Stmt::Eval(Expr::Name(_, span) | Expr::Call(_, _, span)) => Some(*span),
                    _ => None,
                };
                return Err(match span {
                    Some(span) => format!(
                        "unreachable statement at byte {span}। ਇਹ ਲਾਈਨ ਕਦੇ ਨਹੀਂ ਚੱਲੇਗੀ।"
                    ),
                    None => "unreachable statement। ਇਹ ਲਾਈਨ ਕਦੇ ਨਹੀਂ ਚੱਲੇਗੀ।".into(),
                });
            }
            match stmt {
                Stmt::Bind(mutable, name, annotation, init, span) => {
                    if let Some(annotation) = annotation {
                        validate_raw_inner(*annotation, self.structs)?;
                    }
                    let ty = self.expr_ctx(init, *annotation)?;
                    if let Some(expected) = annotation {
                        expect_span(name, *expected, ty, *span)?;
                    }
                    self.declare(name, ty, *mutable, *span)?;
                    self.consume(init, Some((name, depth)))?;
                }
                Stmt::Assign(name, value, span) => {
                    let target = self.lookup(name, *span)?;
                    if !target.mutable {
                        return Err(format!(
                            "cannot assign to immutable '{name}' at byte {span}। ਮੁੱਲ ਬਦਲਣ ਲਈ ਬਦਲ ਨਾਲ ਨਵਾਂ ਨਾਂ ਰੱਖੋ।"
                        ));
                    }
                    if self.active_borrow(name).is_some() {
                        return Err(format!("cannot assign to '{name}' while it is borrowed"));
                    }
                    if self.reborrow_suspended(name) {
                        return Err(format!(
                            "cannot assign to '{name}' while it is reborrowed: the child borrow must end first"
                        ));
                    }
                    let target_ty = target.ty;
                    let target_depth = target.depth;
                    expect_span(
                        name,
                        target_ty,
                        self.expr_ctx(value, Some(target_ty))?,
                        *span,
                    )?;
                    // Reinitialization after a move is allowed here;
                    // the old borrow held by this binding ends.
                    self.borrows.retain(|(_, holder, _)| holder != name);
                    self.reborrows.retain(|(_, child, _)| child != name);
                    if let Some(binding) = self.locals.get_mut(name.as_str()) {
                        binding.moved = false;
                        binding.origin = None;
                    }
                    self.consume(value, Some((name, target_depth)))?;
                }
                Stmt::DerefAssign(name, value) => {
                    if self.reborrow_suspended(name) {
                        return Err(format!(
                            "use of '{name}' conflicts with an active reborrow of it: the parent is suspended until the child borrow ends"
                        ));
                    }
                    let binding = self.read(name)?;
                    let Some(inner) = binding.ty.ptr_inner() else {
                        return Err(format!(
                            "type mismatch for *{name}: expected a reference or raw pointer, found {}",
                            spelling(binding.ty)
                        ));
                    };
                    if !binding.ty.is_exclusive_ptr() {
                        return Err(format!(
                            "mutation through shared pointer '{name}' is rejected: use &ਬਦਲ or *ਬਦਲ"
                        ));
                    }
                    if binding.ty.is_raw() {
                        self.require_unsafe(&format!("raw pointer dereference '*{name} = ...'"))?;
                    }
                    expect(name, inner, self.expr_ctx(value, Some(inner))?)?;
                }
                Stmt::Store(name, index, value, span) => {
                    self.index(name, index, *span)?;
                    let elem = self.arrays[name.as_str()];
                    expect_span(name, elem, self.expr_ctx(value, Some(elem))?, *span)?;
                }
                Stmt::Return(value, span) => {
                    if let Some(expr) = value {
                        // Returning a reference to local storage is
                        // rejected (v0.4-09); a reference parameter
                        // (caller-owned) may be returned.
                        let local_ref = match expr {
                            // A reborrow of a parameter (or of a
                            // reference to caller storage) may be
                            // returned; a reborrow over a local
                            // owner may not.
                            Expr::Borrow(owner, _, reborrow) => {
                                if *reborrow {
                                    self.locals
                                        .get(owner.as_str())
                                        .and_then(|b| b.origin.clone())
                                } else {
                                    Some(owner.clone())
                                }
                            }
                            Expr::Name(name, _) => self
                                .locals
                                .get(name.as_str())
                                .and_then(|b| b.origin.clone()),
                            // Returning a DMA token/completion over a
                            // local buffer would outlive its owner.
                            Expr::Call(n, args, _) if is_dma_transfer(n) || is_dma_complete(n) => {
                                match args.first() {
                                    Some(Expr::Borrow(owner, _, reborrow)) => {
                                        if *reborrow {
                                            self.locals
                                                .get(owner.as_str())
                                                .and_then(|b| b.origin.clone())
                                        } else {
                                            Some(owner.clone())
                                        }
                                    }
                                    Some(Expr::Name(name, _)) => self
                                        .locals
                                        .get(name.as_str())
                                        .and_then(|b| b.origin.clone()),
                                    _ => None,
                                }
                            }
                            _ => None,
                        };
                        if let Some(owner) = local_ref {
                            return Err(format!(
                                "returning a reference to local '{owner}' is rejected"
                            ));
                        }
                        if self.result == Ty::Unit {
                            return Err("function with unit return type requires bare ਵਾਪਸ;".into());
                        }
                        expect_span(
                            "return",
                            self.result,
                            self.expr_ctx(expr, Some(self.result))?,
                            *span,
                        )?;
                        self.consume(expr, None)?;
                    } else if self.result != Ty::Unit {
                        return Err(format!(
                            "missing return value of type {} at byte {span}",
                            spelling(self.result)
                        ));
                    }
                    stops = true;
                }
                Stmt::If(cond, then_block, else_block) => {
                    expect("ਜੇ", Ty::Bool, self.expr(cond)?)?;
                    let then_stops = self.block(then_block, in_loop)?;
                    let else_stops = self.block(else_block, in_loop)?;
                    stops = then_stops && else_stops;
                }
                Stmt::While(cond, body) => {
                    expect("ਜਦਤੱਕ", Ty::Bool, self.expr(cond)?)?;
                    self.block(body, true)?;
                }
                Stmt::Break | Stmt::Continue => {
                    if !in_loop {
                        let keyword = if matches!(stmt, Stmt::Break) {
                            "ਰੋਕ"
                        } else {
                            "ਜਾਰੀ"
                        };
                        return Err(format!(
                            "{keyword} outside loop। {keyword} ਸਿਰਫ਼ ਜਦਤੱਕ ਦੇ ਅੰਦਰ ਵਰਤੋ।"
                        ));
                    }
                    stops = true;
                }
                Stmt::FieldAssign(name, field, value) => {
                    let binding = self.read(name)?;
                    if !binding.mutable {
                        return Err(format!(
                            "cannot assign to field of immutable '{name}': declare it with ਬਦਲ"
                        ));
                    }
                    if self.active_borrow(name).is_some() {
                        return Err(format!(
                            "cannot assign to '{name}.{field}' while it is borrowed"
                        ));
                    }
                    let decl = self.struct_decl(binding.ty).ok_or_else(|| {
                        format!(
                            "type mismatch for {name}.{field}: expected a struct, found {}",
                            spelling(binding.ty)
                        )
                    })?;
                    let field_ty = decl
                        .fields
                        .iter()
                        .find(|(f, _)| f == field)
                        .map(|(_, t)| *t)
                        .ok_or_else(|| format!("struct '{}' has no field '{field}'", decl.name))?;
                    expect(field, field_ty, self.expr_ctx(value, Some(field_ty))?)?;
                }
                Stmt::Match(scrutinee, arms) => {
                    let scrutinee_ty = self.expr(scrutinee)?;
                    let decl = self.enum_decl(scrutinee_ty).ok_or_else(|| {
                        format!(
                            "type mismatch for ਮਿਲਾਨ: expected an enum, found {}",
                            spelling(scrutinee_ty)
                        )
                    })?;
                    // Exhaustive: every variant exactly once. A
                    // missing arm is the non-exhaustive rejection
                    // (v0.5-18 for ਨਤੀਜਾ-shaped enums).
                    for (variant, binding, _) in arms {
                        let payload = decl
                            .variants
                            .iter()
                            .find(|(v, _)| v == variant)
                            .map(|(_, t)| *t)
                            .ok_or_else(|| {
                                format!("enum '{}' has no variant '{variant}'", decl.name)
                            })?;
                        if arms.iter().filter(|(v, _, _)| v == variant).count() > 1 {
                            return Err(format!("ਮਿਲਾਨ arm '{variant}' given more than once"));
                        }
                        match (payload, binding) {
                            (Some(_), None) => {
                                return Err(format!(
                                    "ਮਿਲਾਨ arm '{variant}' must bind its payload: {variant}(name)"
                                ))
                            }
                            (None, Some(_)) => {
                                return Err(format!("ਮਿਲਾਨ arm '{variant}' has no payload to bind"))
                            }
                            _ => {}
                        }
                    }
                    if arms.len() != decl.variants.len() {
                        let missing: Vec<&str> = decl
                            .variants
                            .iter()
                            .map(|(v, _)| v.as_str())
                            .filter(|v| !arms.iter().any(|(a, _, _)| a == v))
                            .collect();
                        return Err(format!(
                            "non-exhaustive ਮਿਲਾਨ on '{}': missing arm(s) {}। ਸਾਰੇ ਵਿਕਲਪ ਸੰਭਾਲੋ।",
                            decl.name,
                            missing.join(", ")
                        ));
                    }
                    let mut all_stop = true;
                    for (variant, binding, body) in arms {
                        let payload = decl
                            .variants
                            .iter()
                            .find(|(v, _)| v == variant)
                            .and_then(|(_, t)| *t);
                        if let (Some(name), Some(ty)) = (binding, payload) {
                            self.declare(name, ty, false, 0)?;
                        }
                        let arm_stops = self.block(body, in_loop);
                        if let Some(name) = binding {
                            self.locals.remove(name.as_str());
                            self.borrows.retain(|(_, holder, _)| holder != name);
                            self.reborrows
                                .retain(|(parent, child, _)| parent != name && child != name);
                        }
                        all_stop &= arm_stops?;
                    }
                    stops = all_stop;
                }
                Stmt::Eval(value) => {
                    let ty = self.expr(value)?;
                    // E146: a bare droppable temporary statement is
                    // rejected — the discarded owner would be
                    // destroyed here and again at scope exit (or
                    // leak). Previously stage0 accepted it and the
                    // wrong drop symbol failed the link instead;
                    // the emitter already rejected it.
                    if matches!(ty, Ty::Struct(i)
                        if self.structs.get(i as usize).is_some_and(|d| d.has_drop))
                    {
                        return Err(
                            "bare droppable temporary statement is not allowed; bind it with ਰੱਖ or pass it to a function (E146)"
                                .into(),
                        );
                    }
                    // A discarded DMA completion consumes its token
                    // and ends the borrow; a discarded transfer
                    // consumes the reference and keeps the owner
                    // borrowed (v0.6-19). Other values are unchanged.
                    if matches!(value, Expr::Call(n, _, _)
                        if is_dma_transfer(n) || is_dma_complete(n))
                    {
                        self.consume(value, None)?;
                    }
                }
                Stmt::Unsafe(inner) => {
                    self.unsafe_depth += 1;
                    let result = self.block(inner, in_loop);
                    self.unsafe_depth -= 1;
                    stops = result?;
                }
            }
        }
        // Shadowing is forbidden, so dropping this block's declarations
        // restores the outer scope without cloning its symbol table.
        for stmt in stmts {
            if let Stmt::Bind(_, name, _, _, _) = stmt {
                self.locals.remove(name.as_str());
                self.borrows.retain(|(_, holder, _)| holder != name);
                // A child assigned to an outer holder keeps its
                // owner borrow entry; only the parent suspension
                // ends with the parent binding.
                self.reborrows
                    .retain(|(parent, child, _)| parent != name && child != name);
            }
        }
        Ok(stops)
    }

    fn expr(&mut self, expr: &Expr) -> Result<Ty, String> {
        self.expr_ctx(expr, None)
    }

    // Unsuffixed integer literals take the expected integer type when the
    // context provides one (annotation, assignment, return, argument, or
    // the other operand), otherwise ਪੂਰਨ੩੨. The value is range-checked
    // against that type; no width or signedness conversion is implicit.
    fn literal(&mut self, value: i128, expected: Option<Ty>) -> Result<Ty, String> {
        // An unsuffixed integer literal also adopts a float context type;
        // that is literal typing, not an implicit conversion of a value.
        if let Some(ty) = expected.filter(|t| t.is_float()) {
            return Ok(ty);
        }
        let ty = expected.filter(|t| t.is_int()).unwrap_or(Ty::I32);
        let (lo, hi) = ty.int_range().expect("integer type");
        if value < lo || value > hi {
            return Err(format!(
                "integer literal {value} out of range for {}",
                spelling(ty)
            ));
        }
        Ok(ty)
    }

    fn float_literal(&mut self, bits: u64, expected: Option<Ty>) -> Result<Ty, String> {
        let ty = match expected {
            Some(t) if t.is_float() => t,
            Some(t) => {
                return Err(format!(
                    "type mismatch: expected {}, found ਦਸ਼ਮਲਵ੬੪। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                    spelling(t)
                ))
            }
            None => Ty::F64,
        };
        if ty == Ty::F32 {
            let value = f64::from_bits(bits);
            if value.is_finite() && value.abs() > f64::from(f32::MAX) {
                return Err("float literal out of range for ਦਸ਼ਮਲਵ੩੨".into());
            }
        }
        Ok(ty)
    }

    fn expr_ctx(&mut self, expr: &Expr, expected: Option<Ty>) -> Result<Ty, String> {
        // Pointer coercions driven by context. Reference -> raw,
        // address-of -> raw and *ਬਦਲ T -> *T downgrade are safe;
        // raw -> reference is the unsafe
        // contract (alignment/liveness are the caller's obligation,
        // v0.4-20) and shared -> exclusive is never allowed.
        if let Some(want) = expected.filter(|t| t.is_raw()) {
            match expr {
                Expr::NullPtr => return Ok(want),
                Expr::Borrow(owner, exclusive, reborrow) => {
                    return self.raw_address(owner, *exclusive, *reborrow, want)
                }
                Expr::Name(name, _) => {
                    let ty = self.read(name)?.ty;
                    if ty.is_ref() {
                        if ty.ref_inner() != want.raw_inner()
                            || (want.is_exclusive_ptr() && !ty.is_exclusive_ref())
                        {
                            return Err(format!(
                                "type mismatch: expected {}, found {}",
                                spelling(want),
                                spelling(ty)
                            ));
                        }
                        return Ok(want);
                    }
                    // *ਬਦਲ T -> *T downgrade (same inner, any
                    // scalar/ਲਿਖਤ/plain-ਬਣਤਰ inner): giving up
                    // write access through the copy is sound
                    // and needs no ਅਸੁਰੱਖਿਅਤ, exactly like
                    // &ਬਦਲ x in a *T context. The reverse
                    // shared -> exclusive upgrade falls through
                    // to the ordinary exact-type mismatch. The
                    // self-hosted emitter's declaration coercion
                    // already accepted this; the checker was
                    // the odd one out (v0.12-36).
                    if ty.is_exclusive_ptr()
                        && ty.is_raw()
                        && !want.is_exclusive_ptr()
                        && ty.raw_inner() == want.raw_inner()
                    {
                        return Ok(want);
                    }
                }
                _ => {}
            }
        }
        if let (Some(want), Expr::Name(name, _)) = (expected.filter(|t| t.is_ref()), expr) {
            let ty = self.read(name)?.ty;
            if ty.is_raw() {
                if ty.raw_inner() != want.ref_inner()
                    || (want.is_exclusive_ref() && !ty.is_exclusive_ptr())
                {
                    return Err(format!(
                        "type mismatch: expected {}, found {}",
                        spelling(want),
                        spelling(ty)
                    ));
                }
                self.require_unsafe(&format!(
                    "conversion of raw pointer '{name}' to reference {}",
                    spelling(want)
                ))?;
                return Ok(want);
            }
        }
        // Function name as a ਕੰਮਪਤਾ value (v0.5-16): the signature
        // must match exactly; incompatible signatures are distinct
        // types and the mismatch is diagnosed, never converted.
        if let (Some(want), Expr::Name(name, span)) = (expected.filter(|t| t.is_fn_ptr()), expr) {
            if !self.locals.contains_key(name.as_str()) {
                if let Some(f) = self.signatures.get(name.as_str()) {
                    if f.interrupt {
                        return Err(format!(
                            "interrupt handler '{name}' cannot be used as an ordinary function pointer (v0.6-15) at byte {span}"
                        ));
                    }
                    let params: Vec<Ty> = f.params.iter().map(|(_, t)| *t).collect();
                    return match Ty::fn_ptr(&params, f.result) {
                        Some(actual) if actual == want => Ok(want),
                        _ => Err(format!(
                            "invalid function pointer signature: '{name}' does not match {} at byte {span} (v0.5-16)",
                            spelling(want)
                        )),
                    };
                }
            }
        }
        match expr {
            Expr::QualifiedCall(module, name, _, _) => Err(format!(
                "missing import: '{module}::{name}' is a module call; ਵਰਤ {module}; and link the modules first (v0.5-13)"
            )),
            Expr::LayoutSize(ty) => {
                validate_raw_inner(*ty, self.structs)?;
                // Defined for scalar/text/plain-struct/C-struct/
                // enum/pointer-like and (after substitution) any
                // concrete generic argument (v0.12-24). ਖਾਲੀ, an
                // unresolved placeholder and recursive/oversize
                // aggregates have no defined size: reject.
                if layout_info(*ty, self.structs, self.enums).is_none() {
                    return Err(format!(
                        "ਆਕਾਰ({}): no defined layout size for this type (ਖਾਲੀ and unresolved/recursive aggregates are rejected, never guessed)",
                        spelling(*ty)
                    ));
                }
                Ok(Ty::Usize)
            }
            Expr::LayoutOffset(ty, field) => {
                let Ty::Struct(index) = ty else {
                    return Err(format!(
                        "ਸਥਿਤੀ({}): field offset needs a ਬਣਤਰ/ਸੀਬਣਤਰ type",
                        spelling(*ty)
                    ));
                };
                let decl = self.structs.get(*index as usize).ok_or_else(|| {
                    format!("ਸਥਿਤੀ({}): unknown struct type", spelling(*ty))
                })?;
                if struct_layout_info(*index as usize, self.structs, self.enums).is_none() {
                    return Err(format!(
                        "ਸਥਿਤੀ('{}'): no defined layout for this struct (unresolved/recursive aggregates are rejected, never guessed)",
                        decl.name
                    ));
                }
                if !decl.fields.iter().any(|(f, _)| f == field) {
                    return Err(format!("struct '{}' has no field '{field}'", decl.name));
                }
                Ok(Ty::Usize)
            }
            Expr::StructLit(name, inits) => {
                let (index, decl) = self
                    .structs
                    .iter()
                    .enumerate()
                    .find(|(_, d)| &d.name == name)
                    .ok_or_else(|| format!("unknown struct '{name}'"))?;
                if inits.len() != decl.fields.len() {
                    return Err(format!(
                        "struct '{name}' construction needs all {} fields exactly once, found {}",
                        decl.fields.len(),
                        inits.len()
                    ));
                }
                for (field, value) in inits {
                    let field_ty = decl
                        .fields
                        .iter()
                        .find(|(f, _)| f == field)
                        .map(|(_, t)| *t)
                        .ok_or_else(|| {
                            format!("struct '{name}' has no field '{field}'")
                        })?;
                    if inits.iter().filter(|(f, _)| f == field).count() > 1 {
                        return Err(format!(
                            "struct '{name}' field '{field}' given more than once"
                        ));
                    }
                    expect(field, field_ty, self.expr_ctx(value, Some(field_ty))?)?;
                }
                Ok(Ty::Struct(index as u8))
            }
            Expr::Variant(name, variant, payload) => {
                // Built-in generics resolve their instantiation
                // from context; the target is never guessed.
                let generic = matches!(name.as_str(), "ਨਤੀਜਾ" | "ਚੋਣਵਾਂ")
                    && !self.enums.iter().any(|d| &d.name == name);
                let (index, decl) = if generic {
                    let want = expected
                        .and_then(|ty| match ty {
                            Ty::Enum(i) => Some(i as usize),
                            _ => None,
                        })
                        .filter(|i| {
                            self.enums
                                .get(*i)
                                .is_some_and(|d| d.name.starts_with(&format!("{name}<")))
                        })
                        .ok_or_else(|| {
                            format!(
                                "{name}::{variant} needs a {name}<...> target type from context (annotation, assignment, return or argument); the instantiation is never guessed"
                            )
                        })?;
                    (want, &self.enums[want])
                } else {
                    self.enums
                        .iter()
                        .enumerate()
                        .find(|(_, d)| &d.name == name)
                        .ok_or_else(|| format!("unknown enum '{name}'"))?
                };
                let payload_ty = decl
                    .variants
                    .iter()
                    .find(|(v, _)| v == variant)
                    .map(|(_, t)| *t)
                    .ok_or_else(|| format!("enum '{name}' has no variant '{variant}'"))?;
                match (payload_ty, payload) {
                    (Some(ty), Some(value)) => {
                        expect(variant, ty, self.expr_ctx(value, Some(ty))?)?;
                    }
                    (Some(ty), None) => {
                        return Err(format!(
                            "variant '{name}::{variant}' needs a {} payload",
                            spelling(ty)
                        ))
                    }
                    (None, Some(_)) => {
                        return Err(format!(
                            "variant '{name}::{variant}' takes no payload"
                        ))
                    }
                    (None, None) => {}
                }
                Ok(Ty::Enum(index as u8))
            }
            Expr::Field(base, field) => {
                let base_ty = self.expr(base)?;
                let decl = self.struct_decl(base_ty).ok_or_else(|| {
                    format!(
                        "type mismatch for .{field}: expected a struct, found {}",
                        spelling(base_ty)
                    )
                })?;
                decl.fields
                    .iter()
                    .find(|(f, _)| f == field)
                    .map(|(_, t)| *t)
                    .ok_or_else(|| {
                        format!("struct '{}' has no field '{field}'", decl.name)
                    })
            }
            Expr::NullPtr => Err(
                "ਖਾਲੀਪਤਾ (null) needs a raw pointer type from context (*T or *ਬਦਲ T); a safe reference is never null"
                    .into(),
            ),
            Expr::Int(n) => self.literal(*n, expected),
            Expr::Float(bits) => self.float_literal(*bits, expected),
            Expr::Char(_) => Ok(Ty::Char),
            Expr::Bool(_) => Ok(Ty::Bool),
            Expr::Text(text) => i32::try_from(text.len())
                .map(|_| Ty::Text)
                .map_err(|_| "text literal byte length out of range for ਪੂਰਨ੩੨".into()),
            Expr::Name(name, span) => {
                if !self.locals.contains_key(name.as_str())
                    && self.signatures.contains_key(name.as_str())
                {
                    return Err(format!(
                        "function '{name}' as a value needs a ਕੰਮਪਤਾ type from context; the signature is never guessed at byte {span}"
                    ));
                }
                self.lookup(name, *span)?;
                let ty = self.read(name)?.ty;
                if self.reborrow_suspended(name) {
                    return Err(format!(
                        "use of '{name}' conflicts with an active reborrow of it: the parent is suspended until the child borrow ends at byte {span}"
                    ));
                }
                if !ty.is_ref() && self.active_borrow(name) == Some(true) {
                    return Err(format!(
                        "read of '{name}' conflicts with an active exclusive borrow at byte {span}"
                    ));
                }
                Ok(ty)
            }
            Expr::Borrow(owner, exclusive, reborrow) => self.borrow(owner, *exclusive, *reborrow),
            Expr::Index(name, index, span) => {
                self.index(name, index, *span)?;
                Ok(self.arrays[name.as_str()])
            }
            Expr::ClosurePair(worker, captures, span) => {
                // ਬੰਦਕੰਮ(worker, captures...) (v0.12-39,
                // two captures v0.12-42): the closure type
                // comes from context, never guessed; the
                // worker is a bare named local function
                // whose first one or two parameters are the
                // by-value captures in order. A capture
                // count/order/type that disagrees with the
                // contextual type, interrupt/extern workers
                // and a local shadow fail closed.
                let want = expected.filter(|t| t.is_closure()).ok_or_else(|| {
                    format!(
                        "ਬੰਦਕੰਮ closure construction needs a ਬੰਦਕੰਮ<captures>(...) -> ... type from context (annotation, assignment or argument); the type is never guessed at byte {span} (v0.12-42)"
                    )
                })?;
                let (capture_tys, params, result) = want.closure_sig().ok_or_else(|| {
                    format!("invalid ਬੰਦਕੰਮ closure type {} at byte {span}", spelling(want))
                })?;
                if captures.len() != capture_tys.len() {
                    return Err(format!(
                        "ਬੰਦਕੰਮ closure construction for {} needs {} capture expression(s), found {} at byte {span} (v0.12-42)",
                        spelling(want),
                        capture_tys.len(),
                        captures.len()
                    ));
                }
                if self.locals.contains_key(worker.as_str()) {
                    return Err(format!(
                        "closure worker '{worker}' is shadowed by a local binding at byte {span} (v0.12-39)"
                    ));
                }
                let f = self.signatures.get(worker.as_str()).copied().ok_or_else(|| {
                    format!("unknown closure worker '{worker}' at byte {span} (v0.12-39)")
                })?;
                if f.interrupt || f.extern_decl {
                    return Err(format!(
                        "closure worker '{worker}' must be an ordinary local ਕੰਮ, not a ਰੁਕਾਵਟ handler or ਬਾਹਰੀ declaration, at byte {span} (v0.12-39)"
                    ));
                }
                let worker_params: Vec<Ty> = f.params.iter().map(|(_, t)| *t).collect();
                let mut want_params = capture_tys.clone();
                want_params.extend(params.iter().copied());
                if worker_params != want_params || f.result != result {
                    return Err(format!(
                        "closure worker '{worker}' does not match {}: its first parameter(s) must be the capture(s) in order, then the call parameters, with the same result, at byte {span} (v0.12-42)",
                        spelling(want)
                    ));
                }
                for (capture, capture_ty) in captures.iter().zip(capture_tys.iter()) {
                    expect(
                        worker,
                        *capture_ty,
                        self.expr_ctx(capture, Some(*capture_ty))?,
                    )?;
                    self.consume(capture, None)?;
                }
                Ok(want)
            }
            Expr::Call(name, args, span) => {
                // Indirect call through a ਬੰਦਕੰਮ closure
                // local/parameter (v0.12-39, two captures
                // v0.12-42): the captured values are the
                // worker's first arguments, in order.
                if let Some(binding) = self.locals.get(name.as_str()) {
                    if let Some((_, params, result)) = binding.ty.closure_sig() {
                        let mut types = Vec::new();
                        for (i, arg) in args.iter().enumerate() {
                            types.push(self.expr_ctx(arg, params.get(i).copied())?);
                            self.consume(arg, None)?;
                        }
                        check_args(
                            name,
                            *span,
                            params.iter().map(|t| ("argument", *t)),
                            &types,
                        )?;
                        return Ok(result);
                    }
                }
                // Indirect call through a ਕੰਮਪਤਾ local/parameter.
                if let Some(binding) = self.locals.get(name.as_str()) {
                    if let Some((params, result)) = binding.ty.fn_sig() {
                        let mut types = Vec::new();
                        for (i, arg) in args.iter().enumerate() {
                            types.push(self.expr_ctx(arg, params.get(i).copied())?);
                            self.consume(arg, None)?;
                        }
                        check_args(
                            name,
                            *span,
                            params.iter().map(|t| ("argument", *t)),
                            &types,
                        )?;
                        return Ok(result);
                    }
                }
                if minmax(name).is_some() && !self.signatures.contains_key(name.as_str()) {
                    if args.len() != 2 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 2, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let kind = match expected.filter(|t| t.is_int() || t.is_float()) {
                        Some(kind) => {
                            expect(name, kind, self.expr_ctx(&args[0], Some(kind))?)?;
                            kind
                        }
                        None => self.expr(&args[0])?,
                    };
                    if !(kind.is_int() || kind.is_float()) {
                        return Err(format!(
                            "type mismatch for {name}: expected an integer or float type, found {} at byte {span}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                            spelling(kind)
                        ));
                    }
                    expect(name, kind, self.expr_ctx(&args[1], Some(kind))?)?;
                    return Ok(kind);
                }
                if is_checked_conversion(name) {
                    let target = expected.ok_or_else(|| {
                        "ਜਾਂਚਬਦਲੀ needs a target type from context (annotation, assignment, return or argument); the target is never guessed".to_string()
                    })?;
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let from = self.expr(&args[0])?;
                    if pointer_cast_allowed(from, target) {
                        // v0.12-38: reinterpretation is an unsafe
                        // obligation, and a droppable/ਸੀਬਣਤਰ inner
                        // on either side fails closed exactly as
                        // at a raw-pointer declaration (v0.12-36).
                        self.require_unsafe(
                            "ਜਾਂਚਬਦਲੀ pointer cast (raw pointer reinterpretation)",
                        )?;
                        validate_raw_inner(from, self.structs)?;
                        validate_raw_inner(target, self.structs)?;
                    }
                    if !conversion_allowed(from, target) {
                        return Err(format!(
                            "type mismatch for ਜਾਂਚਬਦਲੀ: cannot convert {} to {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                            spelling(from),
                            spelling(target)
                        ));
                    }
                    return Ok(target);
                }
                if is_alloc(name) || is_quota_alloc(name) {
                    // Result type from context, never guessed: only
                    // ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> carries the outcome.
                    let target = expected
                        .filter(|ty| {
                            matches!(ty, Ty::Enum(i)
                                if self.enums.get(*i as usize).is_some_and(|d|
                                    d.name == "ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>"))
                        })
                        .ok_or_else(|| {
                            format!("{name} needs a ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> target type from context so allocation failure is handled explicitly as ਕੁਝਨਹੀਂ (v0.4-17); the type is never guessed at byte {span}")
                        })?;
                    let want = if is_quota_alloc(name) { 2 } else { 1 };
                    if args.len() != want {
                        return Err(format!(
                            "wrong argument count for '{name}': expected {want}, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let size = self.expr_ctx(&args[0], Some(Ty::Usize))?;
                    expect(name, Ty::Usize, size)?;
                    if is_quota_alloc(name) {
                        let limit = self.expr_ctx(&args[1], Some(Ty::Usize))?;
                        expect(name, Ty::Usize, limit)?;
                    }
                    return Ok(target);
                }
                if is_free(name) {
                    self.require_unsafe("ਯਾਦਛੱਡੋ (free)")?;
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let ptr = self.expr(&args[0])?;
                    let want = Ty::raw_exclusive(Ty::U8).expect("scalar");
                    expect(name, want, ptr)?;
                    return Ok(Ty::Unit);
                }
                if is_spawn(name) {
                    // ਧਾਗਾਚਲਾਓ(ਕੰਮ): the argument is a bare function
                    // name, never a guessed closure or pointer.
                    // Spawned functions take no parameters (no
                    // captures, so no borrowed local can race) and
                    // return ਖਾਲੀ or ਪੂਰਨ੩੨ (v0.4-19 subset).
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let target = match &args[0] {
                        Expr::Name(target, _) if !self.locals.contains_key(target.as_str()) => {
                            target.as_str()
                        }
                        _ => {
                            return Err(format!(
                                "{name} needs a bare function name to spawn, never a value or closure, at byte {span}"
                            ))
                        }
                    };
                    // Bare spawn target resolves in the caller's
                    // module (multi-module names are qualified).
                    let qualified = self
                        .function
                        .rsplit_once("::")
                        .map(|(module, _)| format!("{module}::{target}"));
                    let f = self
                        .signatures
                        .get(target)
                        .copied()
                        .or_else(|| {
                            qualified
                                .as_deref()
                                .and_then(|q| self.signatures.get(q).copied())
                        })
                        .ok_or_else(|| {
                            format!(
                                    "unknown function '{target}' to spawn at byte {span}{}",
                                    did_you_mean(target, self.signatures.keys().copied())
                                )
                        })?;
                    if f.interrupt {
                        return Err(format!(
                            "interrupt handler '{target}' cannot be spawned as a thread (v0.6-15) at byte {span}"
                        ));
                    }
                    if f.extern_decl || !f.params.is_empty() || !matches!(f.result, Ty::Unit | Ty::I32) {
                        return Err(format!(
                            "spawned function '{target}' must be a local ਕੰਮ {target}() with no parameters returning ਖਾਲੀ or ਪੂਰਨ੩੨ in this subset (v0.4-19) at byte {span}"
                        ));
                    }
                    return Ok(Ty::U64);
                }
                if is_value_spawn(name)
                    && !self.signatures.contains_key(name.as_str())
                    && !self
                        .function
                        .rsplit_once("::")
                        .is_some_and(|(module, _)| {
                            self.signatures
                                .contains_key(format!("{module}::{name}").as_str())
                        })
                {
                    // ਸੌਂਪਚਲਾਓ(ਕੰਮ, value): one owned ਪੂਰਨ੩੨
                    // capture by value (v0.12-22);
                    // ਸੌਂਪਚਲਾਓ੨(ਕੰਮ, a, b): two (v0.12-27);
                    // ਸੌਂਪਚਲਾਓ੩/ਸੌਂਪਚਲਾਓ੪: three/four
                    // heap-boxed (v0.12-32);
                    // ਸੌਂਪਚਲਾਓ੫/ਸੌਂਪਚਲਾਓ੬: five/six
                    // heap-boxed (v0.12-46);
                    // ਸੌਂਪਚਲਾਓਲਿਖਤ(ਕੰਮ, text): one owned
                    // ਲਿਖਤ copy, heap-boxed (v0.12-37).
                    // Bare local function, exactly as many
                    // parameters as captures of the
                    // spelling's capture type, ਖਾਲੀ/ਪੂਰਨ੩੨
                    // result; a capture of any other kind
                    // (reference/raw/droppable, or text in
                    // an i32 form) crossing threads is
                    // rejected, never guessed. The text
                    // worker additionally passes the
                    // no-escape scan above.
                    let captures = value_spawn_captures(name);
                    if args.len() != captures + 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected {}, found {} at byte {span}",
                            captures + 1,
                            args.len()
                        ));
                    }
                    let target = match &args[0] {
                        Expr::Name(target, _) if !self.locals.contains_key(target.as_str()) => {
                            target.as_str()
                        }
                        _ => {
                            return Err(format!(
                                "{name} needs a bare function name to spawn, never a value or closure, at byte {span}"
                            ))
                        }
                    };
                    let qualified = self
                        .function
                        .rsplit_once("::")
                        .map(|(module, _)| format!("{module}::{target}"));
                    let f = self
                        .signatures
                        .get(target)
                        .copied()
                        .or_else(|| {
                            qualified
                                .as_deref()
                                .and_then(|q| self.signatures.get(q).copied())
                        })
                        .ok_or_else(|| {
                            format!(
                                    "unknown function '{target}' to spawn at byte {span}{}",
                                    did_you_mean(target, self.signatures.keys().copied())
                                )
                        })?;
                    if f.interrupt {
                        return Err(format!(
                            "interrupt handler '{target}' cannot be spawned as a thread (v0.6-15) at byte {span}"
                        ));
                    }
                    if is_text_spawn(name) {
                        if f.extern_decl
                            || f.params.len() != 1
                            || f.params[0].1 != Ty::Text
                            || !matches!(f.result, Ty::Unit | Ty::I32)
                        {
                            return Err(format!(
                                "text-spawned function '{target}' must be a local ਕੰਮ {target}(ਲਿਖਤ) returning ਖਾਲੀ or ਪੂਰਨ੩੨: exactly one owned ਲਿਖਤ capture crosses to the thread in this subset (v0.12-37) at byte {span}"
                            ));
                        }
                        let capture = self.expr_ctx(&args[1], Some(Ty::Text))?;
                        if capture != Ty::Text {
                            return Err(format!(
                                "{name} capture must be an owned ਲਿਖਤ value, found {}: only text bytes are copied to the thread in this form (v0.12-37) at byte {span}",
                                spelling(capture)
                            ));
                        }
                        text_worker_no_escape(
                            self.signatures,
                            self.structs,
                            f,
                            *span,
                        )?;
                        return Ok(Ty::U64);
                    }
                    if f.extern_decl
                        || f.params.len() != captures
                        || f.params.iter().any(|(_, t)| *t != Ty::I32)
                        || !matches!(f.result, Ty::Unit | Ty::I32)
                    {
                        return Err(match captures {
                            2 => format!(
                                "value-spawned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨: exactly two owned ਪੂਰਨ੩੨ captures cross to the thread in this subset (v0.12-27) at byte {span}"
                            ),
                            3 => format!(
                                "value-spawned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨: exactly three owned ਪੂਰਨ੩੨ captures cross to the thread in this subset (v0.12-32) at byte {span}"
                            ),
                            4 => format!(
                                "value-spawned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨: exactly four owned ਪੂਰਨ੩੨ captures cross to the thread in this subset (v0.12-32) at byte {span}"
                            ),
                            5 => format!(
                                "value-spawned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨: exactly five owned ਪੂਰਨ੩੨ captures cross to the thread in this subset (v0.12-46) at byte {span}"
                            ),
                            6 => format!(
                                "value-spawned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨: exactly six owned ਪੂਰਨ੩੨ captures cross to the thread in this subset (v0.12-46) at byte {span}"
                            ),
                            _ => format!(
                                "value-spawned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨: only one owned ਪੂਰਨ੩੨ capture crosses to the thread in this subset (v0.12-22) at byte {span}"
                            ),
                        });
                    }
                    for arg in &args[1..] {
                        let capture = self.expr_ctx(arg, Some(Ty::I32))?;
                        if capture != Ty::I32 {
                            return Err(format!(
                                "{name} capture must be an owned ਪੂਰਨ੩੨ value, found {}: borrowed/text/raw/droppable captures are not transferred to threads in this subset ({}) at byte {span}",
                                spelling(capture),
                                match captures {
                                    2 => "v0.12-27",
                                    3 | 4 => "v0.12-32",
                                    5 | 6 => "v0.12-46",
                                    _ => "v0.12-22",
                                }
                            ));
                        }
                    }
                    return Ok(Ty::U64);
                }
                if is_partition_spawn(name) {
                    if args.len() != 2 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 2, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let target = match &args[0] {
                        Expr::Name(target, _) if !self.locals.contains_key(target.as_str()) => {
                            target.as_str()
                        }
                        _ => {
                            return Err(format!(
                                "{name} needs a bare function name to spawn, never a value or closure, at byte {span}"
                            ))
                        }
                    };
                    if !matches!(args[1], Expr::Int(_)) {
                        return Err(format!(
                            "{name} needs a literal partition id, never a guessed value, at byte {span}"
                        ));
                    }
                    let f = self.signatures.get(target).copied().ok_or_else(|| {
                        format!(
                                    "unknown function '{target}' to spawn at byte {span}{}",
                                    did_you_mean(target, self.signatures.keys().copied())
                                )
                    })?;
                    if f.interrupt
                        || f.extern_decl
                        || f.params.len() != 1
                        || f.params[0].1 != Ty::I32
                        || !matches!(f.result, Ty::Unit | Ty::I32)
                    {
                        return Err(format!(
                            "partitioned function '{target}' must be a local ਕੰਮ {target}(ਪੂਰਨ੩੨) returning ਖਾਲੀ or ਪੂਰਨ੩੨ at byte {span}"
                        ));
                    }
                    return Ok(Ty::U64);
                }
                if is_lock_op(name) && !self.signatures.contains_key(name.as_str()) {
                    // v0.7-12 spinlock on one ਪੂਰਨ੩੨ storage cell.
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    match &args[0] {
                        Expr::Index(storage, index, cell_span)
                            if self.arrays.contains_key(storage.as_str()) =>
                        {
                            if self.arrays[storage.as_str()] != Ty::I32 {
                                return Err(format!(
                                    "lock cell '{storage}' must be ਪੂਰਨ੩੨ storage (the lock word), found {} (v0.7-12) at byte {cell_span}",
                                    spelling(self.arrays[storage.as_str()])
                                ));
                            }
                            expect(
                                "storage index",
                                Ty::I32,
                                self.expr_ctx(index, Some(Ty::I32))?,
                            )
                            .map_err(|_| {
                                format!("lock cell index must be ਪੂਰਨ੩੨ at byte {cell_span}")
                            })?;
                        }
                        _ => {
                            return Err(format!(
                                "{name} needs a ਪੂਰਨ੩੨ storage cell as the lock word, e.g. {name}(ਤਾਲਾ[0]), never a guessed pointer (v0.7-12) at byte {span}"
                            ))
                        }
                    }
                    return Ok(if is_lock_try(name) { Ty::Bool } else { Ty::Unit });
                }
                if is_spin_hint(name) {
                    if !args.is_empty() {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 0, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    return Ok(Ty::Unit);
                }
                if is_prefetch(name) {
                    // Predictive prefetch hint on a storage cell:
                    // reads no value, races with nothing.
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    match &args[0] {
                        Expr::Index(storage, index, cell_span)
                            if self.arrays.contains_key(storage.as_str()) =>
                        {
                            expect(
                                "storage index",
                                Ty::I32,
                                self.expr_ctx(index, Some(Ty::I32))?,
                            )
                            .map_err(|_| {
                                format!("prefetch index must be ਪੂਰਨ੩੨ at byte {cell_span}")
                            })?;
                        }
                        _ => {
                            return Err(format!(
                                "{name} needs a storage cell to prefetch, e.g. {name}(ਟਾਇਲ[j]), at byte {span}"
                            ))
                        }
                    }
                    return Ok(Ty::Unit);
                }
                if self.partitioned.contains_key(name.as_str()) {
                    return Err(format!(
                        "'{name}' is a partitioned thread function: spawn it with ਵੰਡਚਲਾਓ({name}, id), never call it directly, at byte {span}"
                    ));
                }
                if is_join(name) {
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let handle = self.expr_ctx(&args[0], Some(Ty::U64))?;
                    expect(name, Ty::U64, handle)?;
                    return Ok(Ty::I32);
                }
                if is_dma_transfer(name) || is_dma_complete(name) {
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let arg_ty = self.expr(&args[0])?;
                    if is_dma_transfer(name) {
                        let Some(inner) = arg_ty.ref_inner().filter(|_| arg_ty.is_exclusive_ref())
                        else {
                            return Err(format!(
                                "DMA transfer '{name}' needs an exclusive reference &ਬਦਲ T proving buffer ownership, found {} (v0.6-19) at byte {span}",
                                spelling(arg_ty)
                            ));
                        };
                        return Ok(Ty::dma(inner).expect("scalar inner"));
                    }
                    let Some(inner) = arg_ty.dma_inner() else {
                        return Err(format!(
                            "DMA completion '{name}' needs a ਡੀਐਮਏ<T> token, found {} (v0.6-19) at byte {span}",
                            spelling(arg_ty)
                        ));
                    };
                    return Ok(Ty::exclusive(inner).expect("scalar inner"));
                }
                if let Some(hw) = hardware(name) {
                    return self.hardware_call(hw, name, args, *span);
                }
                let declared = self.signatures.get(name.as_str()).copied();
                // Argument literals adopt the parameter type, so decide the
                // signature before checking arguments. ਬਾਈਟ with a text
                // first argument is the intrinsic even if a numeric
                // namesake is declared (see builtin()).
                let byte_intrinsic = name == "ਬਾਈਟ"
                    && args
                        .first()
                        .is_some_and(|a| self.expr(a).is_ok_and(|t| t == Ty::Text));
                let params: Option<Vec<Ty>> = if byte_intrinsic {
                    Some(vec![Ty::Text, Ty::I32])
                } else if let Some(f) = declared {
                    Some(f.params.iter().map(|(_, t)| *t).collect())
                } else {
                    builtin(name, &[], false)
                        .map(|b| b.signature().0.iter().map(|(_, t)| *t).collect())
                };
                // Arguments evaluate left to right and their borrows
                // live until the call returns (v0.5-06/07): a move
                // in an earlier argument invalidates later reads,
                // and temporary borrows of one owner conflict with
                // each other exactly like lexical borrows.
                let mut types = Vec::new();
                let mut temporary: Vec<(String, bool)> = Vec::new();
                for (i, arg) in args.iter().enumerate() {
                    let borrow_of = match arg {
                        Expr::Borrow(owner, exclusive, reborrow) => {
                            // A temporary reborrow conflicts over
                            // the ultimate owner (or the parent
                            // itself for caller storage).
                            let ultimate = if *reborrow {
                                self.locals
                                    .get(owner.as_str())
                                    .and_then(|b| b.origin.clone())
                                    .unwrap_or_else(|| owner.clone())
                            } else {
                                owner.clone()
                            };
                            Some((ultimate, *exclusive))
                        }
                        Expr::Name(name, _) => self
                            .locals
                            .get(name.as_str())
                            .filter(|b| b.ty.is_ref())
                            .and_then(|b| {
                                b.origin
                                    .clone()
                                    .map(|owner| (owner, b.ty.is_exclusive_ref()))
                            }),
                        _ => None,
                    };
                    if let Some((owner, exclusive)) = &borrow_of {
                        for (other, other_exclusive) in &temporary {
                            if other == owner && (*exclusive || *other_exclusive) {
                                return Err(format!(
                                    "conflicting borrowed arguments: '{owner}' is borrowed more than once in this call and at least one borrow is exclusive (v0.5-07) at byte {span}"
                                ));
                            }
                        }
                    }
                    types
                        .push(self.expr_ctx(arg, params.as_ref().and_then(|p| p.get(i).copied()))?);
                    if let Some(borrow) = borrow_of {
                        temporary.push(borrow);
                    }
                    self.consume(arg, None)?;
                }
                if let Some(intrinsic) = builtin(name, &types, declared.is_some()) {
                    let (params, result) = intrinsic.signature();
                    check_args(name, *span, params.iter().copied(), &types)?;
                    return Ok(result);
                }
                let f = declared.ok_or_else(|| {
                    format!(
                        "unknown function '{name}' at byte {span}{}",
                        did_you_mean(name, self.signatures.keys().copied())
                    )
                })?;
                if f.interrupt {
                    return Err(format!(
                        "interrupt handler '{name}' cannot be called through the ordinary call ABI (v0.6-15) at byte {span}"
                    ));
                }
                check_args(name, *span, f.params.iter().map(|(p, t)| (p.as_str(), *t)), &types)?;
                Ok(f.result)
            }
            Expr::Unary(op, arg) => match op.as_str() {
                "-" => {
                    // Negative literals are range-checked as signed values,
                    // so -128 fits ਪੂਰਨ੮ and -1 never fits an unsigned type.
                    if let Expr::Int(magnitude) = **arg {
                        return self.literal(-magnitude, expected);
                    }
                    if let Expr::Float(bits) = **arg {
                        return self.float_literal(bits, expected);
                    }
                    let ty = self.expr_ctx(arg, expected)?;
                    if ty.is_float() || matches!(ty.int_info(), Some((true, _))) {
                        Ok(ty)
                    } else {
                        Err(format!(
                            "type mismatch for -: expected a signed integer or float type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                            spelling(ty)
                        ))
                    }
                }
                "!" => {
                    expect(op, Ty::Bool, self.expr(arg)?)?;
                    Ok(Ty::Bool)
                }
                "~" => {
                    let ty = self.expr_ctx(arg, expected)?;
                    if ty.is_int() {
                        Ok(ty)
                    } else {
                        Err(format!(
                            "type mismatch for ~: expected an integer type, found {}",
                            spelling(ty)
                        ))
                    }
                }
                "*" => {
                    let ty = self.expr(arg)?;
                    let inner = ty.ptr_inner().ok_or_else(|| {
                        format!(
                            "type mismatch for *: expected a reference or raw pointer, found {}",
                            spelling(ty)
                        )
                    })?;
                    if ty.is_raw() {
                        self.require_unsafe("raw pointer dereference")?;
                    }
                    Ok(inner)
                }
                _ => Err(format!("unknown unary operator '{op}'")),
            },
            Expr::Binary(op, lhs, rhs) => {
                if matches!(op.as_str(), "&&" | "||") {
                    expect(op, Ty::Bool, self.expr(lhs)?)?;
                    expect(op, Ty::Bool, self.expr(rhs)?)?;
                    return Ok(Ty::Bool);
                }
                let arithmetic = matches!(
                    op.as_str(),
                    "+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>"
                );
                let ordering = matches!(op.as_str(), "<" | "<=" | ">" | ">=");
                let equality = matches!(op.as_str(), "==" | "!=");
                if !arithmetic && !ordering && !equality {
                    return Err(format!("unknown binary operator '{op}'"));
                }
                // Raw pointer arithmetic and equality. Arithmetic is
                // unsafe (bounds/provenance are the caller's
                // obligation); equality, including against ਖਾਲੀਪਤਾ,
                // is safe and compares addresses only.
                let lhs_probe = if matches!(&**lhs, Expr::NullPtr) {
                    None
                } else {
                    self.expr(lhs).ok()
                };
                if let Some(raw) = lhs_probe.filter(|t| t.is_raw()) {
                    if equality {
                        let right = self.expr_ctx(rhs, Some(raw))?;
                        expect(op, raw, right)?;
                        return Ok(Ty::Bool);
                    }
                    if matches!(op.as_str(), "+" | "-") {
                        self.require_unsafe("raw pointer arithmetic")?;
                        let offset = self.expr_ctx(rhs, Some(Ty::Isize))?;
                        if !offset.is_int() {
                            return Err(format!(
                                "type mismatch for {op}: expected an integer offset, found {}",
                                spelling(offset)
                            ));
                        }
                        return Ok(raw);
                    }
                    return Err(format!(
                        "type mismatch for {op}: raw pointers support only + - == !="
                    ));
                }
                if equality && matches!(&**lhs, Expr::NullPtr) {
                    let right = self.expr(rhs)?;
                    if right.is_raw() {
                        return Ok(Ty::Bool);
                    }
                    return Err(
                        "ਖਾਲੀਪਤਾ (null) can only be compared with a raw pointer".into(),
                    );
                }
                // A literal operand adopts the other operand's integer type
                // (or the expected result type for arithmetic). Two
                // non-literal operands must already agree exactly: mixed
                // signed/unsigned or mixed widths are rejected.
                let literal_side = |e: &Expr| {
                    matches!(e, Expr::Int(_) | Expr::Float(_))
                        || matches!(e, Expr::Unary(o, a) if o == "-" && matches!(**a, Expr::Int(_) | Expr::Float(_)))
                };
                let operand = if arithmetic {
                    expected.filter(|t| t.is_numeric())
                } else {
                    None
                };
                let left = if literal_side(lhs) && !literal_side(rhs) {
                    let right = self.expr(rhs)?;
                    let ty = self.expr_ctx(lhs, Some(right))?;
                    expect(op, right, ty)?;
                    return self.binary_result(op, right, arithmetic);
                } else if !literal_side(lhs) {
                    // Reuse the probe: re-checking a left-nested
                    // expression here made checking exponential in
                    // expression length (32-term sum hung).
                    match lhs_probe {
                        Some(ty) => ty,
                        None => self.expr_ctx(lhs, operand)?,
                    }
                } else {
                    self.expr_ctx(lhs, operand)?
                };
                let right = self.expr_ctx(rhs, Some(left))?;
                if equality && left == Ty::Unit {
                    return Err("cannot compare values of unit type".into());
                }
                if matches!(op.as_str(), "&" | "|" | "^" | "<<" | ">>") && !left.is_int() {
                    return Err(format!(
                        "type mismatch for {op}: expected an integer type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                        spelling(left)
                    ));
                }
                if arithmetic && !left.is_numeric() {
                    return Err(format!(
                        "type mismatch for {op}: expected a numeric type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                        spelling(left)
                    ));
                }
                // C12: ਲਿਖਤ ordering is lexicographic by byte, which
                // for valid UTF-8 is codepoint order.
                if ordering && !left.is_numeric() && left != Ty::Char && left != Ty::Text {
                    return Err(format!(
                        "type mismatch for {op}: expected a numeric, ਅੱਖਰ or ਲਿਖਤ type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                        spelling(left)
                    ));
                }
                expect(op, left, right)?;
                self.binary_result(op, left, arithmetic)
            }
        }
    }

    fn binary_result(&self, op: &str, operand: Ty, arithmetic: bool) -> Result<Ty, String> {
        if arithmetic {
            if !operand.is_numeric() {
                return Err(format!(
                    "type mismatch for {op}: expected a numeric type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                    spelling(operand)
                ));
            }
            Ok(operand)
        } else {
            if operand == Ty::Unit {
                return Err("cannot compare values of unit type".into());
            }
            if operand.is_closure() {
                return Err(format!(
                    "type mismatch for {op}: ਬੰਦਕੰਮ closure values cannot be compared in this subset (v0.12-39)"
                ));
            }
            Ok(Ty::Bool)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{parse, parse_module};

    #[test]
    fn unknown_name_suggests_closest_known_name() {
        // Did-you-mean: a one-akhar typo names the intended local
        // and function; a name with nothing close gets no guess.
        let err = check_source(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਨਤੀਜਾ = 42; ਵਾਪਸ ਨਤੀਜ; }",
        )
        .unwrap_err();
        assert!(err.contains("did you mean 'ਨਤੀਜਾ'"), "{err}");
        let err = check_source(
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜੋ(42); }",
        )
        .unwrap_err();
        assert!(err.contains("did you mean 'ਜੋੜ'"), "{err}");
        let err = check_source("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣਨਾਂ; }").unwrap_err();
        assert!(!err.contains("did you mean"), "{err}");
    }

    #[test]
    fn interrupt_handler_abi_is_distinct() {
        // v0.6-15: handler accepted, ordinary call / fnptr / bad
        // signature rejected. Alias ਵਿਘਨ = canonical ਰੁਕਾਵਟ.
        assert!(
            check_source("ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { } ਵਿਘਨ ਕੰਮ ਕੁੰਜੀ() { } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }")
                .is_ok()
        );
        for bad in [
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਘੜੀ(); ਵਾਪਸ 42; }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ(ਅ: ਪੂਰਨ੩੨) { }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਪ: ਕੰਮਪਤਾ() -> ਖਾਲੀ = ਘੜੀ; ਵਾਪਸ 42; }",
        ] {
            let err = check_source(bad).unwrap_err();
            assert!(err.contains("interrupt handler"), "{bad}: {err}");
        }
    }


    #[test]
    fn inline_asm_constrained_templates() {
        // Phase 3: allowlisted templates, typed result,
        // unsafe boundary; everything else fails closed.
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਅਸੈਂਬਲੀ(\"pause\"); ਅਸੈਂਬਲੀ(\"mfence\"); ਰੱਖ t: ਕੁਦਰਤੀ੬੪ = ਅਸੈਂਬਲੀ(\"rdtsc\"); } ਵਾਪਸ 42; }",
        );
        reject(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੈਂਬਲੀ(\"pause\"); ਵਾਪਸ 42; }",
            "outside unsafe",
        );
        reject(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਅਸੈਂਬਲੀ(\"mov %rax, %rbx\"); } ਵਾਪਸ 42; }",
            "invalid inline assembly template",
        );
        reject(
            "ਕੰਮ ਮੁੱਖ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਅਸੈਂਬਲੀ(s); } ਵਾਪਸ 42; }",
            "static text literal",
        );
        reject(
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਅਸੁਰੱਖਿਅਤ { ਅਸੈਂਬਲੀ(\"pause\"); } }",
            "inline assembly",
        );
    }

    #[test]
    fn hosted_hooks_signatures_and_interrupt_ban() {
        // Phase 5 hosted hooks: exact signatures, wrong
        // arity/type rejected, all banned in interrupt
        // context, user-declared namesake wins.
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ e = ਵਾਤਾਵਰਨ(\"PATH\"); \
             ਰੱਖ h: ਤਰਕ = ਵਾਤਾਵਰਨਹੈ(\"PATH\"); ਰੱਖ t: ਪੂਰਨ੬੪ = ਸਮਾਂ(); \
             ਰੱਖ m: ਪੂਰਨ੬੪ = ਇਕਸਾਰਨੈਨੋ(); ਰੱਖ s = ਸੌਂਵੋ(1); \
             ਰੱਖ b = ਬੇਤਰਤੀਬਬਾਈਟ(); ਰੱਖ p = ਪ੍ਰਕਿਰਿਆਪਛਾਣ(); \
             ਰੱਖ r = ਹੁਕਮਚਲਾਓ(\"/bin/true\", \"\"); \
             ਰੱਖ r4 = ਹੁਕਮਚਲਾਓ੪(\"/bin/test\", \"a b\", \"=\", \"a b\", \"\"); \
             ਰੱਖ r4a = ਹੁਕਮਚਲਾ੪(\"/bin/true\", \"\", \"\", \"\", \"\"); \
             ਵਾਪਸ ਲੰਬਾਈ(e) + s + b + p + r + r4 + r4a; }",
        );
        // User-declared namesake wins over the intrinsic.
        valid(
            "ਕੰਮ ਹੁਕਮਚਲਾਓ੪(x: ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ x; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਹੁਕਮਚਲਾਓ੪(ਸੱਚ) { ਵਾਪਸ 42; } ਵਾਪਸ 1; }",
        );
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ e = ਵਾਤਾਵਰਨ(); ਵਾਪਸ 1; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ e = ਵਾਤਾਵਰਨ(1); ਵਾਪਸ 1; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ t: ਪੂਰਨ੩੨ = ਸਮਾਂ(); ਵਾਪਸ t; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਸੌਂਵੋ(\"x\"); ਵਾਪਸ s; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਹੁਕਮਚਲਾਓ(\"/bin/true\"); ਵਾਪਸ r; }",
            // v0.12-15 multi-arg: exact arity 5, all text.
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", \"\"); ਵਾਪਸ r; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", \"\", \"\", \"\"); ਵਾਪਸ r; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", \"\", \"\", \"\", \"\", \"\"); ਵਾਪਸ r; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", 1, \"\", \"\", \"\"); ਵਾਪਸ r; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪(1, \"\", \"\", \"\", \"\"); ਵਾਪਸ r; }",
            "ਕੰਮ ਮੁੱਖ() -> ਲਿਖਤ { ਵਾਪਸ ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", \"\", \"\", \"\", \"\"); }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b = ਬੇਤਰਤੀਬਬਾਈਟ(1); ਵਾਪਸ b; }",
        ] {
            assert!(check_source(bad).is_err(), "{bad}");
        }
        for bad in [
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ e = ਵਾਤਾਵਰਨ(\"PATH\"); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ t = ਸਮਾਂ(); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ s = ਸੌਂਵੋ(1); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ b = ਬੇਤਰਤੀਬਬਾਈਟ(); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ r = ਹੁਕਮਚਲਾਓ(\"/bin/true\", \"\"); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ r = ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", \"\", \"\", \"\", \"\"); }",
            // transitive through a helper
            "ਕੰਮ ਮਦਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਹੁਕਮਚਲਾਓ੪(\"/bin/true\", \"\", \"\", \"\", \"\"); } ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ r = ਮਦਦ(); }",
        ] {
            reject(bad, "hosted IO");
        }
    }

    #[test]
    fn net_hooks_signatures_and_interrupt_ban() {
        // v0.12-13 networking loopback hooks: exact
        // signatures, wrong arity/type rejected, all banned
        // in interrupt context, user-declared namesake wins.
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਜਾਲਸੁਣੋ(0); \
             ਰੱਖ p = ਜਾਲਪੋਰਟ(s); ਰੱਖ c = ਜਾਲਜੁੜੋ(p, 100); \
             ਰੱਖ a = ਜਾਲਮੰਨੋ(s, 100); \
             ਰੱਖ n = ਜਾਲਭੇਜੋ(c, \"x\", 100); \
             ਰੱਖ m = ਜਾਲਲਓ(a, 64, 100); ਰੱਖ b = ਜਾਲਬਾਈਟ(0); \
             ਰੱਖ z = ਜਾਲਬੰਦਕਰੋ(c); ਵਾਪਸ n + m + b + z; }",
        );
        valid(
            "ਕੰਮ ਜਾਲਸੁਣੋ(x: ਤਰਕ) -> ਤਰਕ { ਵਾਪਸ x; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਜਾਲਸੁਣੋ(ਸੱਚ) { ਵਾਪਸ 42; } ਵਾਪਸ 1; }",
        );
        for bad in [
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਜਾਲਸੁਣੋ(); ਵਾਪਸ s; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਜਾਲਸੁਣੋ(\"0\"); ਵਾਪਸ s; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p = ਜਾਲਪੋਰਟ(1, 2); ਵਾਪਸ p; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਜਾਲਮੰਨੋ(1); ਵਾਪਸ a; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c = ਜਾਲਜੁੜੋ(80, \"x\"); ਵਾਪਸ c; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ n = ਜਾਲਭੇਜੋ(1, 2, 100); ਵਾਪਸ n; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ n = ਜਾਲਭੇਜੋ(1, \"x\"); ਵਾਪਸ n; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ m = ਜਾਲਲਓ(1, \"x\", 100); ਵਾਪਸ m; }",
            "ਕੰਮ ਮੁੱਖ() -> ਲਿਖਤ { ਵਾਪਸ ਜਾਲਲਓ(1, 64, 100); }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b = ਜਾਲਬਾਈਟ(); ਵਾਪਸ b; }",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ z = ਜਾਲਬੰਦਕਰੋ(ਸੱਚ); ਵਾਪਸ z; }",
        ] {
            assert!(check_source(bad).is_err(), "{bad}");
        }
        for bad in [
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ s = ਜਾਲਸੁਣੋ(0); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ p = ਜਾਲਪੋਰਟ(1); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ a = ਜਾਲਮੰਨੋ(1, 0); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ c = ਜਾਲਜੁੜੋ(80, 0); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ n = ਜਾਲਭੇਜੋ(1, \"x\", 0); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ m = ਜਾਲਲਓ(1, 64, 0); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ b = ਜਾਲਬਾਈਟ(0); }",
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ z = ਜਾਲਬੰਦਕਰੋ(1); }",
            // transitive through a helper
            "ਕੰਮ ਮਦਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜਾਲਸੁਣੋ(0); } ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ s = ਮਦਦ(); }",
        ] {
            reject(bad, "hosted IO");
        }
    }

    #[test]
    fn interrupt_context_restrictions_enforced() {
        // v0.7-12: try-lock/release/atomics/direct safe helper in
        // a handler are fine; blocking/hosted work is rejected,
        // directly and transitively.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਤਾਲਾ: [ਪੂਰਨ੩੨; 1]; \
             ਕੰਮ ਮਦਦ() { ਜੇ ਤਾਲਾਕੋਸ਼ਿਸ਼(ਤਾਲਾ[0]) { ਤਾਲਾਖੋਲ੍ਹੋ(ਤਾਲਾ[0]); } } \
             ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(); ਘੁੰਮਸੰਕੇਤ(); } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਤਾਲਾਬੰਦੋ(ਤਾਲਾ[0]); ਤਾਲਾਖੋਲ੍ਹੋ(ਤਾਲਾ[0]); ਵਾਪਸ 42; }",
        );
        for (bad, needle) in [
            // blocking acquire in handler
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਤਾਲਾ: [ਪੂਰਨ੩੨; 1]; ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਤਾਲਾਬੰਦੋ(ਤਾਲਾ[0]); }",
                "blocking lock acquire",
            ),
            // transitive blocking acquire through a helper
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਤਾਲਾ: [ਪੂਰਨ੩੨; 1]; ਕੰਮ ਮਦਦ() { ਤਾਲਾਬੰਦੋ(ਤਾਲਾ[0]); } ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(); }",
                "blocking lock acquire",
            ),
            // hosted IO in handler
            ("ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ s = ਪੜ੍ਹੋ(); }", "hosted IO"),
            // spawn in handler
            (
                "ਕੰਮ ਕੰਮਕਰ() {} ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਕੰਮਕਰ); }",
                "thread spawn",
            ),
            // join (blocking) transitively
            (
                "ਕੰਮ ਮਦਦ(h: ਕੁਦਰਤੀ੬੪) { ਰੱਖ r = ਧਾਗਾਉਡੀਕੋ(h); } ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(1); }",
                "thread join",
            ),
            // recursion cycle reachable from handler
            (
                "ਕੰਮ ਘੁੰਮ() { ਘੁੰਮ(); } ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਘੁੰਮ(); }",
                "recursive call cycle",
            ),
            // indirect call through a function pointer parameter
            (
                "ਕੰਮ ਮਦਦ(p: ਕੰਮਪਤਾ() -> ਖਾਲੀ) { p(); } ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
                // not reachable from handler: must stay valid, handled below
                "",
            ),
        ] {
            if needle.is_empty() {
                valid(bad);
            } else {
                reject(bad, needle);
            }
        }
        // Indirect call inside the handler itself: fail closed.
        reject(
            "ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਅਣਜਾਣ(); }",
            "indirect or unknown call",
        );
        // Lock operand shape: wrong cell type / non-cell rejected.
        reject(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਤਾਲਾ: [ਪੂਰਨ੬੪; 1]; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਤਾਲਾਬੰਦੋ(ਤਾਲਾ[0]); ਵਾਪਸ 42; }",
            "lock word",
        );
        reject(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0; ਤਾਲਾਬੰਦੋ(x); ਵਾਪਸ 42; }",
            "lock word",
        );
        reject(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਤਾਲਾ: [ਪੂਰਨ੩੨; 1]; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ r: ਪੂਰਨ੩੨ = ਤਾਲਾਕੋਸ਼ਿਸ਼(ਤਾਲਾ[0]); ਵਾਪਸ 42; }",
            "type",
        );
    }

    fn check_source(source: &str) -> Result<(), String> {
        let module = parse_module(source)?;
        check_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
        )
    }

    #[test]
    fn extern_c_aggregate_fail_closed() {
        // Reverse C aggregate calls: a ਸੀਬਣਤਰ in a ਬਾਹਰੀ
        // signature needs a SysV form; bool/text/raw fields
        // have none in this subset and reject in the checker
        // (param and result positions alike). Scalar-field
        // aggregates and plain ਬਣਤਰ (Nirmal separate
        // compilation ABI, never C) stay accepted.
        for bad in [
            "ਸੀਬਣਤਰ A { x: ਤਰਕ }\nਬਾਹਰੀ ਕੰਮ f(p: A) -> ਪੂਰਨ੩੨;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "ਸੀਬਣਤਰ A { x: ਲਿਖਤ }\nਬਾਹਰੀ ਕੰਮ f() -> A;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "ਸੀਬਣਤਰ A { p: *ਬਦਲ ਕੁਦਰਤੀ੮, a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪ }\nਬਾਹਰੀ ਕੰਮ f(p: A) -> ਪੂਰਨ੬੪;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
        ] {
            let err = check_source(bad).unwrap_err();
            assert!(err.contains("C-ABI aggregate"), "{bad}: {err}");
        }
        assert!(check_source(
            "ਸੀਬਣਤਰ A { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\nਬਾਹਰੀ ਕੰਮ f(p: A) -> A;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }"
        )
        .is_ok());
        assert!(check_source(
            "ਬਣਤਰ A { x: ਤਰਕ }\nਬਾਹਰੀ ਕੰਮ f(p: A) -> ਪੂਰਨ੩੨;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }"
        )
        .is_ok());
    }

    #[test]
    fn byte_lookup_and_numeric_namesake_coexist() {
        valid(
            r#"ਕੰਮ ਬਾਈਟ(i: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ i; }
                 ਕੰਮ f() -> ਪੂਰਨ32 { ਵਾਪਸ ਬਾਈਟ("ਅ", ਬਾਈਟ(0)); }"#,
        );
        reject(r#"ਕੰਮ f() { ਬਾਈਟ("ਅ", ਸੱਚ); }"#, "type");
        reject(r#"ਕੰਮ f() { ਬਾਈਟ("", f()); }"#, "type");
        reject(r#"ਕੰਮ f() { ਜੇ ਬਾਈਟ("ਅ", 0) {} }"#, "type");
        valid(
            r#"ਕੰਮ ਬਾਈਟ(x: ਪੂਰਨ32, y: ਪੂਰਨ32) -> ਤਰਕ { ਵਾਪਸ x == y; }
               ਕੰਮ f(x: ਲਿਖਤ) -> ਤਰਕ { ਵਾਪਸ ਬਾਈਟ(ਬਾਈਟ(x, 0), ਬਾਈਟ(ਪੜ੍ਹੋ(), 1)); }"#,
        );
        reject(
            r#"ਕੰਮ ਬਾਈਟ(x: ਲਿਖਤ, y: ਤਰਕ) {} ਕੰਮ f() { ਬਾਈਟ("", ਸੱਚ); }"#,
            "index",
        );
    }

    #[test]
    fn user_functions_override_text_builtins() {
        valid(
            "ਕੰਮ ਪੜ੍ਹੋ() -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }
             ਕੰਮ ਲਿਖੋ(x: ਤਰਕ) -> ਪੂਰਨ32 { ਜੇ x { ਵਾਪਸ 1; } ਵਾਪਸ 0; }
             ਕੰਮ ਲੰਬਾਈ(n: ਪੂਰਨ32) -> ਤਰਕ { ਵਾਪਸ n == 0; }
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਲੰਬਾਈ(ਲਿਖੋ(ਪੜ੍ਹੋ())); }",
        );
        reject(r#"ਕੰਮ ਲਿਖੋ(x: ਤਰਕ) {} ਕੰਮ f() { ਲਿਖੋ("ਅ"); }"#, "type");
        reject("ਕੰਮ ਪੜ੍ਹੋ(x: ਤਰਕ) {} ਕੰਮ f() { ਪੜ੍ਹੋ(); }", "argument count");
    }

    #[test]
    fn text_can_be_passed_returned_compared_and_rebound() {
        valid(
            r#"ਕੰਮ echo(x: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ x; }
               ਕੰਮ f() -> ਪੂਰਨ32 {
                   ਬਦਲ s: ਲਿਖਤ = "ਅ";
                   ਰੱਖ old = s;
                   s = echo(ਪੜ੍ਹੋ());
                   ਜੇ s != old && echo(s) == "" { ਵਾਪਸ ਲੰਬਾਈ(old); }
                   ਵਾਪਸ ਲਿਖੋ(s) + ਬਾਈਟ(old, ੦);
               }"#,
        );
    }

    #[test]
    fn text_builtin_signatures_are_strict() {
        for call in [
            r#"ਬਾਈਟ("ਅ")"#,
            r#"ਬਾਈਟ("ਅ", 0, 1)"#,
            "ਲੰਬਾਈ()",
            r#"ਲਿਖੋ("ਅ", "")"#,
            "ਪੜ੍ਹੋ(0)",
        ] {
            reject(&format!("ਕੰਮ f() {{ {call}; }}"), "argument count");
        }
        for call in [
            r#"ਬਾਈਟ("ਅ", "0")"#,
            "ਬਾਈਟ(0, 0)",
            "ਲੰਬਾਈ(1)",
            "ਲਿਖੋ(ਸੱਚ)",
            "ਲੰਬਾਈ(f())",
        ] {
            reject(&format!("ਕੰਮ f() {{ {call}; }}"), "type");
        }
    }

    #[test]
    fn text_is_immutable_and_has_no_implicit_conversions() {
        for stmt in [
            "ਰੱਖ y: ਲਿਖਤ = 0;",
            "ਬਦਲ y = x; y = ਸੱਚ;",
            "f(0);",
            "ਜੇ x {}",
            "-x;",
            "!x;",
            "x + x;",
            "x && x;",
            "x == ਸੱਚ;",
            "1 != x;",
        ] {
            reject(&format!("ਕੰਮ f(x: ਲਿਖਤ) {{ {stmt} }}"), "type");
        }
        reject("ਕੰਮ f() -> ਲਿਖਤ { ਵਾਪਸ 0; }", "type");
        reject(r#"ਕੰਮ f() { ਰੱਖ x = ""; x = "ਅ"; }"#, "immutable");
        reject(r#"ਕੰਮ f() { ਬਦਲ x = ""; x[0] = 1; }"#, "unknown storage");
        let f = parse(r#"ਕੰਮ f() -> ਲਿਖਤ { ਵਾਪਸ ""; }"#).unwrap();
        assert!(entry_index(&f, "f").is_err());
    }

    #[test]
    fn c12_string_builtins_and_ordering() {
        valid(
            r#"ਕੰਮ f(s: ਲਿਖਤ) -> ਪੂਰਨ32 {
                   ਰੱਖ part: ਲਿਖਤ = ਟੁਕੜਾ(s, 0, 3);
                   ਜੇ ਸ਼ੁਰੂ(s, part) && ਅੰਤ(s, "") && s >= part && part < s {
                       ਵਾਪਸ ਲੱਭੋ(s, part) + ਅੱਖਰਗਿਣਤੀ(s);
                   }
                   ਵਾਪਸ ਖੋਜੋ(s, ਹਿੱਸਾ(s, 1, 1)) + ਅੱਖਰਾਂਦੀਗਿਣਤੀ(s);
               }"#,
        );
        // User-declared namesakes win over the proposed spellings.
        valid(
            r#"ਕੰਮ ਟੁਕੜਾ(x: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ x; }
               ਕੰਮ f() -> ਪੂਰਨ32 { ਵਾਪਸ ਟੁਕੜਾ(42); }"#,
        );
        for call in [
            r#"ਟੁਕੜਾ("ਅ", 0)"#,
            r#"ਲੱਭੋ("ਅ")"#,
            r#"ਸ਼ੁਰੂ("ਅ", "ਅ", "ਅ")"#,
            "ਅੱਖਰਗਿਣਤੀ()",
        ] {
            reject(&format!("ਕੰਮ f() {{ {call}; }}"), "argument count");
        }
        for call in [
            r#"ਟੁਕੜਾ("ਅ", "0", 1)"#,
            "ਲੱਭੋ(0, 0)",
            r#"ਅੰਤ("ਅ", 1)"#,
            "ਅੱਖਰਗਿਣਤੀ(1)",
        ] {
            reject(&format!("ਕੰਮ f() {{ {call}; }}"), "type");
        }
    }

    #[test]
    fn storage_visibility_and_budget() {
        check_source(
            "ਕੰਮ f(i: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
            a[i + 1] = b[a[i]]; ਵਾਪਸ a[i + 1];
        }
        ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 65535];
        ਅਸੁਰੱਖਿਅਤ ਬਦਲ b: [ਪੂਰਨ32; 1];",
        )
        .unwrap();
        check_source("ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1000000];").unwrap();
        for source in [
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 0];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 2147483648];",
        ] {
            assert!(
                check_source(source).unwrap_err().contains("storage length"),
                "{source}"
            );
        }
    }

    #[test]
    fn storage_names_do_not_alias_other_declarations() {
        let source = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ਼: [ਪੂਰਨ32; 4];";
        for conflict in [
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ਼: [ਪੂਰਨ੩੨; 1];",
            "ਕੰਮ ਖ਼() {}",
            "ਕੰਮ f(ਖ਼: ਪੂਰਨ੩੨) {}",
            "ਕੰਮ f() { ਜੇ ਸੱਚ { ਰੱਖ ਖ਼ = 0; } }",
        ] {
            let err = check_source(&format!("{source} {conflict}")).unwrap_err();
            assert!(err.contains("storage"), "{conflict}: {err}");
        }
    }

    #[test]
    fn storage_index_and_value_types() {
        for (stmt, error) in [
            ("a[ਸੱਚ];", "storage index"),
            ("a[ਝੂਠ] = 2;", "storage index"),
            ("a[0] = ਸੱਚ;", "type"),
            ("a[0] = f();", "type"),
            ("a[ਪੜ੍ਹੋ()];", "storage index"),
            (r#"a[0] = "ਅ";"#, "type"),
            ("a = 0;", "requires an index"),
            ("ਰੱਖ x = a;", "requires an index"),
            ("ਬਦਲ x = 3; x[0];", "unknown storage"),
            ("b[0] = 3;", "unknown storage"),
        ] {
            let source = format!("ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; 1]; ਕੰਮ f() {{ {stmt} }}");
            let err = check_source(&source).unwrap_err();
            assert!(err.contains(error), "{stmt}: {err}");
        }
    }

    #[test]
    fn direct_storage_ast_obeys_identifier_and_capacity_rules() {
        for (name, len) in [("", 1), ("ਜੇ", 1), ("a b", 1), ("x//", 1), ("a", usize::MAX)] {
            let array = Storage {
                name: name.into(),
                len,
                elem: Ty::I32,
            };
            assert!(check_module(&[], &[array], &[], &[]).is_err());
        }
    }

    fn valid(source: &str) {
        check_source(source).unwrap();
    }

    fn reject(source: &str, expected: &str) {
        let err = check_source(source).unwrap_err();
        assert!(
            err.contains(expected),
            "assertion expected {expected:?} err {err} source {source}"
        );
    }

    #[test]
    fn forward_calls_recursion_and_return_paths() {
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਿਣ(੩); }
               ਕੰਮ ਗਿਣ(x: ਪੂਰਨ32) -> ਪੂਰਨ੩੨ {
                  ਜੇ x <= 0 { ਵਾਪਸ 0; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1 + ਗਿਣ(x - 1); }
               }",
        );
        valid("ਕੰਮ f(x: ਤਰਕ) -> ਤਰਕ { ਜੇ x { ਵਾਪਸ ਸੱਚ; } ਵਾਪਸ ਝੂਠ; }");
        reject("ਕੰਮ f(x: ਤਰਕ) -> ਤਰਕ { ਜੇ x { ਵਾਪਸ ਸੱਚ; } }", "missing return");
        reject("ਕੰਮ f() -> ਤਰਕ { ਜਦਤੱਕ ਝੂਠ { ਵਾਪਸ ਸੱਚ; } }", "missing return");
        reject("ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ; }", "missing return");
        reject("ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ 1; }", "type");
    }

    #[test]
    fn duplicate_names_and_scope() {
        reject("ਕੰਮ f() {} ਕੰਮ f() {}", "duplicate function");
        reject("ਕੰਮ f(x: ਤਰਕ, x: ਤਰਕ) {}", "duplicate");
        reject("ਕੰਮ f(x: ਤਰਕ) { ਜੇ x { ਰੱਖ x = 1; } }", "shadowed");
        reject("ਕੰਮ f() { ਰੱਖ x = x; }", "unknown local");
        reject("ਕੰਮ f() { ਜੇ ਸੱਚ { ਰੱਖ x = 1; } x; }", "unknown local");
        reject("ਕੰਮ f() { x = 1; }", "unknown local");
        valid("ਕੰਮ f() { ਜੇ ਸੱਚ { ਰੱਖ x = 1; } ਨਹੀਂਤਾਂ { ਰੱਖ x = ਝੂਠ; } ਰੱਖ x = 0; }");
    }

    #[test]
    fn immutable_and_mutable_bindings() {
        reject("ਕੰਮ f() { ਰੱਖ ਨਾਮ = 42; ਨਾਮ = 15; }", "immutable 'ਨਾਮ'");
        reject("ਕੰਮ f(x: ਤਰਕ) { x = ਝੂਠ; }", "immutable");
        reject("ਕੰਮ f() { ਬਦਲ x = 1; x = ਸੱਚ; }", "type");
        reject("ਕੰਮ f() { ਰੱਖ x: ਤਰਕ = 1; }", "type");
        valid("ਕੰਮ f() { ਬਦਲ x = 1; ਜੇ ਸੱਚ { x = x + 2; } }");
    }

    #[test]
    fn signatures_and_unit() {
        reject("ਕੰਮ f() { g(); }", "unknown function");
        reject("ਕੰਮ f() { f(1); }", "argument count");
        reject("ਕੰਮ f(x: ਤਰਕ) { f(1); }", "type");
        reject("ਕੰਮ f(x: ਖਾਲੀ) {}", "unit");
        reject("ਕੰਮ f() { ਰੱਖ x = f(); }", "unit");
        reject("ਕੰਮ f() { ਵਾਪਸ f(); }", "unit");
        reject("ਕੰਮ f() { f() == f(); }", "unit");
        valid("ਕੰਮ f() -> ਖਾਲੀ { ਵਾਪਸ; } ਕੰਮ g() { f(); }");
    }

    #[test]
    fn loop_control_and_unreachable_code() {
        reject("ਕੰਮ f() { ਰੋਕ; }", "outside loop");
        reject("ਕੰਮ f() { ਜੇ ਸੱਚ { ਜਾਰੀ; } }", "outside loop");
        reject("ਕੰਮ f() { ਜਦਤੱਕ ਸੱਚ { ਜਾਰੀ; ਰੋਕ; } }", "unreachable");
        reject(
            "ਕੰਮ f() { ਜੇ ਸੱਚ { ਵਾਪਸ; } ਨਹੀਂਤਾਂ { ਵਾਪਸ; } ਵਾਪਸ; }",
            "unreachable",
        );
        valid("ਕੰਮ f(x: ਤਰਕ) { ਜਦਤੱਕ ਸੱਚ { ਜੇ x { ਰੋਕ; } ਨਹੀਂਤਾਂ { ਜਾਰੀ; } } ਵਾਪਸ; }");
    }

    #[test]
    fn operator_domains_and_conditions() {
        for expr in [
            "!1",
            "-ਸੱਚ",
            "ਸੱਚ + 1",
            "1 == ਸੱਚ",
            "ਸੱਚ < ਝੂਠ",
            "ਸੱਚ || 1",
            "1 && ਸੱਚ",
        ] {
            reject(&format!("ਕੰਮ f() {{ {expr}; }}"), "type");
        }
        reject("ਕੰਮ f() { ਜੇ 1 {} }", "type");
        reject("ਕੰਮ f() { ਜਦਤੱਕ 1 {} }", "type");
        reject("ਕੰਮ f() { ਜੇ ਸੱਚ {} ਨਹੀਂਤਾਂ { !1; } }", "type");
        valid("ਕੰਮ f() { ਰੱਖ b: ਤਰਕ = !(1 < 2) || ਸੱਚ == ਝੂਠ; }");
    }

    #[test]
    fn i32_literal_boundary_and_runtime_overflow() {
        valid("ਕੰਮ f() { -2147483648; 2147483647; 2147483647 + 1; -(-2147483648); }");
        reject("ਕੰਮ f() { 2147483648; }", "out of range");
        reject("ਕੰਮ f() { -2147483649; }", "out of range");
    }

    #[test]
    fn v03_integer_widths_and_literal_ranges() {
        // v0.3-01..04: 8-bit literal boundaries in context.
        valid("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੮ = 127; ਰੱਖ y: ਪੂਰਨ8 = -128; }");
        reject("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੮ = 128; }", "out of range for ਪੂਰਨ੮");
        reject("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੮ = -129; }", "out of range");
        valid("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ੮ = 255; }");
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ੮ = -1; }", "out of range for ਕੁਦਰਤੀ੮");
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ8 = 256; }", "out of range");
        // Every width, both spellings, exact boundaries.
        valid(
            "ਕੰਮ f(a: ਪੂਰਨ੧੬, b: ਕੁਦਰਤੀ16, c: ਪੂਰਨ64, d: ਕੁਦਰਤੀ੩੨) -> ਕੁਦਰਤੀ੬੪ {
                ਰੱਖ lo: ਪੂਰਨ੬੪ = -9223372036854775808;
                ਰੱਖ hi: ਕੁਦਰਤੀ64 = 18446744073709551615;
                ਵਾਪਸ hi;
            }",
        );
        reject(
            "ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੬੪ = 9223372036854775808; }",
            "out of range",
        );
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ੧੬ = 65536; }", "out of range");
        // Literal adoption through arguments, returns, assignment, operands.
        valid(
            "ਕੰਮ g(x: ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ -128; }
             ਕੰਮ f() { ਬਦਲ x: ਕੁਦਰਤੀ੮ = 1; x = 255; ਰੱਖ y = g(200) + 1; }",
        );
        reject("ਕੰਮ g(x: ਕੁਦਰਤੀ੮) {} ਕੰਮ f() { g(256); }", "out of range");
        reject("ਕੰਮ f() -> ਪੂਰਨ੮ { ਵਾਪਸ 128; }", "out of range");
        reject("ਕੰਮ f() { ਬਦਲ x: ਪੂਰਨ੮ = 1; x = 128; }", "out of range");
        reject("ਕੰਮ f(x: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ x + 128; }", "out of range");
        // Defaults stay ਪੂਰਨ੩੨ without context.
        reject("ਕੰਮ f() { ਰੱਖ x = 2147483648; }", "out of range for ਪੂਰਨ੩੨");
    }

    #[test]
    fn v03_no_implicit_width_or_signedness_conversion() {
        // v0.3-06: mixed signed/unsigned addition is rejected.
        reject(
            "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਕੁਦਰਤੀ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; }",
            "type mismatch",
        );
        reject("ਕੰਮ f(a: ਪੂਰਨ੮, b: ਪੂਰਨ੧੬) { ਰੱਖ x = a + b; }", "type mismatch");
        reject("ਕੰਮ f(a: ਕੁਦਰਤੀ੮) { ਰੱਖ x: ਪੂਰਨ੩੨ = a; }", "type mismatch");
        valid("ਕੰਮ f(a: ਪੂਰਨ੬੪) -> ਤਰਕ { ਵਾਪਸ a < 5000000000; }");
        // Ordering/equality adopt literals but not other integer types.
        valid("ਕੰਮ f(a: ਕੁਦਰਤੀ੬੪) -> ਤਰਕ { ਵਾਪਸ a > 18446744073709551614; }");
        reject(
            "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਕੁਦਰਤੀ੩੨) -> ਤਰਕ { ਵਾਪਸ a < b; }",
            "type mismatch",
        );
        // Unary minus needs a signed operand.
        reject("ਕੰਮ f(a: ਕੁਦਰਤੀ੩੨) { ਰੱਖ x = -a; }", "signed");
        valid("ਕੰਮ f(a: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ -a; }");
    }

    #[test]
    fn v03_pointer_width_types_are_distinct_64_bit() {
        // v0.3-18: x86-64 target, pointer-width is 64-bit.
        valid(
            "ਕੰਮ f(a: ਪੂਰਨਆਕਾਰ, b: ਕੁਦਰਤੀਆਕਾਰ) -> ਕੁਦਰਤੀਆਕਾਰ {
                ਰੱਖ lo: ਪੂਰਨਆਕਾਰ = -9223372036854775808;
                ਵਾਪਸ 18446744073709551615;
            }",
        );
        reject(
            "ਕੰਮ f(a: ਪੂਰਨਆਕਾਰ, b: ਪੂਰਨ੬੪) { ਰੱਖ x = a + b; }",
            "type mismatch",
        );
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀਆਕਾਰ = -1; }", "out of range");
    }

    #[test]
    fn v03_float_and_char_types() {
        // ਦਸ਼ਮਲਵ੩੨/੬੪ + ਅੱਖਰ, Gurmukhi and ASCII width spellings.
        valid(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੩੨, b: ਦਸ਼ਮਲਵ64, c: ਅੱਖਰ) -> ਦਸ਼ਮਲਵ੬੪ {
                ਰੱਖ x: ਦਸ਼ਮਲਵ32 = 1.5;
                ਰੱਖ y = 2.5;
                ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 3;
                ਜੇ c == 'ਅ' && a < 2.0 { ਵਾਪਸ b + y + z; }
                ਵਾਪਸ -b;
            }",
        );
        // No implicit int/float/width conversion of values.
        reject("ਕੰਮ f(a: ਪੂਰਨ੩੨) { ਰੱਖ x: ਦਸ਼ਮਲਵ੬੪ = a; }", "type mismatch");
        reject(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੩੨, b: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x = a + b; }",
            "type mismatch",
        );
        reject("ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x: ਪੂਰਨ੩੨ = a; }", "type mismatch");
        reject("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੩੨ = 1.5; }", "type mismatch");
        reject(
            "ਕੰਮ f() { ਰੱਖ x: ਦਸ਼ਮਲਵ੩੨ = 3.5e38; }",
            "out of range for ਦਸ਼ਮਲਵ੩੨",
        );
        reject("ਕੰਮ f(a: ਅੱਖਰ) { ਰੱਖ x = a + a; }", "numeric");
        reject("ਕੰਮ f(a: ਅੱਖਰ) { ਰੱਖ x: ਪੂਰਨ੩੨ = a; }", "type mismatch");
        valid("ਕੰਮ f(a: ਅੱਖਰ, b: ਅੱਖਰ) -> ਤਰਕ { ਵਾਪਸ a < b; }");
        // ਅੱਖਰ stays usable as an ordinary identifier (kernel/user.nirmal
        // names a function ਅੱਖਰ); it is a type only in type position.
        valid(
            "ਕੰਮ ਅੱਖਰ(ਕੋਡ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਕੋਡ; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ ਅੱਖਰ: ਅੱਖਰ = 'ਅ'; ਵਾਪਸ ਅੱਖਰ(1); }",
        );
    }

    #[test]
    fn v03_checked_conversion_rules() {
        // v0.3-15 (checker side): float-to-int via ਜਾਂਚਬਦਲੀ, target from
        // context; the alias spelling resolves to the same meaning.
        valid(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) -> ਪੂਰਨ੩੨ {
                ਰੱਖ x: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(a);
                ਰੱਖ c: ਅੱਖਰ = ਪਰਖਬਦਲੀ(0xA05);
                ਵਾਪਸ ਜਾਂਚਬਦਲੀ(a) + ਜਾਂਚਬਦਲੀ(c);
            }",
        );
        // E70: int-to-int narrowing/widening across width and
        // signedness, target from context, alias spelling too.
        valid(
            "ਕੰਮ f(a: ਪੂਰਨ੬੪, b: ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੩੨ {
                ਰੱਖ x: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(a);
                ਰੱਖ y: ਕੁਦਰਤੀ੬੪ = ਪਰਖਬਦਲੀ(x);
                ਰੱਖ z: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(b);
                ਵਾਪਸ z + ਜਾਂਚਬਦਲੀ(y);
            }",
        );
        reject("ਕੰਮ f(a: ਪੂਰਨ੬੪) { ਰੱਖ x = ਜਾਂਚਬਦਲੀ(a); }", "never guessed");
        // Target is never guessed.
        reject("ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x = ਜਾਂਚਬਦਲੀ(a); }", "never guessed");
        reject(
            "ਕੰਮ f(a: ਲਿਖਤ) { ਰੱਖ x: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(a); }",
            "cannot convert",
        );
        reject(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x: ਅੱਖਰ = ਜਾਂਚਬਦਲੀ(a); }",
            "cannot convert",
        );
        reject(
            "ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(1.5, 2.5); }",
            "argument count",
        );
    }

    #[test]
    fn v0319_c_layout() {
        // ਸੀਬਣਤਰ (alias ਸੀਢਾਂਚਾ) + ਆਕਾਰ/ਸਥਿਤੀ (aliases ਮਾਪ/ਥਾਂ):
        // C ABI layout query, compile-time ਕੁਦਰਤੀਆਕਾਰ.
        valid(
            "ਸੀਬਣਤਰ ਰਿਕਾਰਡ { a: ਕੁਦਰਤੀ੮, b: ਪੂਰਨ੬੪, c: ਕੁਦਰਤੀ੮ }
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਆਕਾਰ(ਰਿਕਾਰਡ) == 24 && ਸਥਿਤੀ(ਰਿਕਾਰਡ, b) == 8; }",
        );
        valid(
            "ਸੀਢਾਂਚਾ ਜੋੜੀ { x: ਪੂਰਨ੮, y: ਪੂਰਨ੩੨ }
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਮਾਪ(ਜੋੜੀ) == 8 && ਥਾਂ(ਜੋੜੀ, y) == 4; }",
        );
        reject(
            "ਸੀਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }
             ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਸਥਿਤੀ(ਬਿੰਦੂ, z); }",
            "no field",
        );
        reject(
            "ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(ਅਣਜਾਣ); }",
            "unsupported type",
        );
    }

    #[test]
    fn v01224_sizeof_plain_generic() {
        // v0.12-24: ਆਕਾਰ(T) for scalar/text/plain-struct/
        // generic types. Plain ਬਣਤਰ layout is defined: field
        // order, natural alignment, tail padding.
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { a: ਕੁਦਰਤੀ੮, b: ਪੂਰਨ੬੪, c: ਕੁਦਰਤੀ੮ } \
             ਬਣਤਰ ਬਾਹਰ { s: ਲਿਖਤ, p: *ਬਦਲ ਕੁਦਰਤੀ੮, inner: ਬਿੰਦੂ } \
             ਚੋਣ ਰੰਗ { ਲਾਲ(ਪੂਰਨ੩੨), ਨੀਲਾ } \
             ਕੰਮ ਮਾਪੋ<T>() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(T); } \
             ਕੰਮ f() -> ਤਰਕ { \
                 ਵਾਪਸ ਆਕਾਰ(ਪੂਰਨ੮) == 1 && ਆਕਾਰ(ਕੁਦਰਤੀ੧੬) == 2 \
                     && ਆਕਾਰ(ਪੂਰਨ੩੨) == 4 && ਆਕਾਰ(ਪੂਰਨ੬੪) == 8 \
                     && ਆਕਾਰ(ਕੁਦਰਤੀਆਕਾਰ) == 8 && ਆਕਾਰ(ਪੂਰਨਆਕਾਰ) == 8 \
                     && ਆਕਾਰ(ਦਸ਼ਮਲਵ੩੨) == 4 && ਆਕਾਰ(ਦਸ਼ਮਲਵ੬੪) == 8 \
                     && ਆਕਾਰ(ਅੱਖਰ) == 4 && ਆਕਾਰ(ਤਰਕ) == 1 \
                     && ਆਕਾਰ(ਲਿਖਤ) == 16 && ਆਕਾਰ(*ਬਦਲ ਕੁਦਰਤੀ੮) == 8 \
                     && ਆਕਾਰ(&ਪੂਰਨ੩੨) == 8 && ਆਕਾਰ(ਬਿੰਦੂ) == 24 \
                     && ਸਥਿਤੀ(ਬਿੰਦੂ, b) == 8 && ਸਥਿਤੀ(ਬਿੰਦੂ, c) == 16 \
                     && ਆਕਾਰ(ਬਾਹਰ) == 48 && ਸਥਿਤੀ(ਬਾਹਰ, inner) == 24 \
                     && ਆਕਾਰ(ਰੰਗ) == 8 \
                     && ਮਾਪੋ<ਪੂਰਨ੬੪>() == 8 && ਮਾਪੋ<ਲਿਖਤ>() == 16 \
                     && ਮਾਪੋ<ਬਿੰਦੂ>() == 24 && ਮਾਪੋ<ਕੁਦਰਤੀ੮>() == 1; }",
        );
        // Generic struct instantiation size follows the
        // substituted field types.
        valid(
            "ਬਣਤਰ ਜੋੜਾ<T> { a: ਕੁਦਰਤੀ੮, b: T } \
             ਕੰਮ f() -> ਤਰਕ { \
                 ਵਾਪਸ ਆਕਾਰ(ਜੋੜਾ<ਪੂਰਨ੬੪>) == 16 \
                     && ਸਥਿਤੀ(ਜੋੜਾ<ਪੂਰਨ੬੪>, b) == 8 \
                     && ਆਕਾਰ(ਜੋੜਾ<ਕੁਦਰਤੀ੮>) == 2; }",
        );
        // Negatives: ਖਾਲੀ has no size, offset needs a struct,
        // a value is not a type, unknown/generic-bare names
        // are never guessed.
        reject(
            "ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(ਖਾਲੀ); }",
            "no defined layout",
        );
        reject(
            "ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਸਥਿਤੀ(ਪੂਰਨ੩੨, x); }",
            "field offset needs a",
        );
        reject("ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(42); }", "unsupported type");
        reject("ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(); }", "unsupported type");
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { a: T } \
             ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(ਜੋੜਾ); }",
            "needs explicit type arguments",
        );
        reject(
            "ਕੰਮ ਮਾਪੋ<T>() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਆਕਾਰ(T); } \
             ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਮਾਪੋ<ਖਾਲੀ>(); }",
            "no defined layout",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } \
             ਕੰਮ f() -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਸਥਿਤੀ(ਬਿੰਦੂ, z); }",
            "no field",
        );
        // ਵਧਦੀਸੂਚੀ<T> storage shape (lib/alloc slice 3): the
        // round-trip through ਪੂਰਨ੬੪ is what an instantiation
        // must prove, so ਲਿਖਤ/ਤਰਕ T rejects at instantiation.
        valid(
            "ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਮੁੱਲਠੀਕ<ਪੂਰਨ੬੪>(42); }",
        );
        reject(
            "ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਮੁੱਲਠੀਕ<ਲਿਖਤ>(\"x\"); }",
            "cannot convert",
        );
        reject(
            "ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਮੁੱਲਠੀਕ<ਤਰਕ>(ਸੱਚ); }",
            "cannot convert",
        );
    }

    #[test]
    fn v05_struct_subset() {
        // ਬਣਤਰ declaration, construction (any field order), field
        // access/assign, pass/return by value. ਢਾਂਚਾ alias same meaning.
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }
             ਕੰਮ ਜੋੜ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y; }
             ਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ { y: 2, x: 40 }; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                 ਬਦਲ p = ਬਣਾਓ();
                 p.y = p.y + 0;
                 ਰੱਖ q = p;
                 ਵਾਪਸ ਜੋੜ(q);
             }",
        );
        valid(
            "ਢਾਂਚਾ ਜੋੜੀ { a: ਕੁਦਰਤੀ੮, b: ਤਰਕ }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                 ਰੱਖ j: ਜੋੜੀ = ਜੋੜੀ { a: 42, b: ਸੱਚ };
                 ਜੇ j.b && j.a == 42 { ਵਾਪਸ 42; }
                 ਵਾਪਸ 0;
             }",
        );
        // All fields exactly once; unknown/duplicate rejected.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }
             ਕੰਮ f() { ਰੱਖ p = ਬਿੰਦੂ { x: 1 }; }",
            "exactly once",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }
             ਕੰਮ f() { ਰੱਖ p = ਬਿੰਦੂ { x: 1, x: 2 }; }",
            "more than once",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }
             ਕੰਮ f() { ਰੱਖ p = ਬਿੰਦੂ { z: 1 }; }",
            "no field",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }
             ਕੰਮ f(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.z; }",
            "no field",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }
             ਕੰਮ f() { ਰੱਖ p = ਬਿੰਦੂ { x: ਸੱਚ }; }",
            "type mismatch",
        );
        // Immutable binding field assign rejected; non-scalar field
        // and duplicate declarations rejected.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }
             ਕੰਮ f() { ਰੱਖ p = ਬਿੰਦੂ { x: 1 }; p.x = 2; }",
            "immutable",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, x: ਪੂਰਨ੩੨ } ਕੰਮ f() {}",
            "duplicate field",
        );
    }

    #[test]
    fn phase5_aggregate_field_valid() {
        valid(
            "ਬਣਤਰ ਅੰਦਰ { x: ਪੂਰਨ੩੨ } \
             ਬਣਤਰ ਬਾਹਰ { s: ਲਿਖਤ, p: *ਬਦਲ ਕੁਦਰਤੀ੮, inner: ਅੰਦਰ } \
             ਕੰਮ f(b: ਬਾਹਰ) -> ਪੂਰਨ੩੨ { ਰੱਖ i = b.inner; \
             ਵਾਪਸ i.x + ਲੰਬਾਈ(b.s); }",
        );
    }

    #[test]
    fn phase5_aggregate_field_rejects() {
        for bad in [
            "ਬਣਤਰ ਬੁਰਾ { r: &ਪੂਰਨ੩੨ } ਕੰਮ f() {}",
            "ਚੋਣ ਰੰਗ { ਲਾਲ, ਨੀਲਾ } ਬਣਤਰ ਬੁਰਾ { c: ਰੰਗ } ਕੰਮ f() {}",
            "ਬਣਤਰ ਗੋਲ { next: ਗੋਲ } ਕੰਮ f() {}",
            "ਬਣਤਰ ਪਹਿਲਾ { b: ਦੂਜਾ } ਬਣਤਰ ਦੂਜਾ { a: ਪਹਿਲਾ } ਕੰਮ f() {}",
            "ਸੀਬਣਤਰ ਅੰਦਰ { x: ਪੂਰਨ੩੨ } ਸੀਬਣਤਰ ਬਾਹਰ { inner: ਅੰਦਰ } ਕੰਮ f() {}",
        ] {
            assert!(check_source(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn alloc_generic_bounded_vec_ownership() {
        // lib/alloc slice 2 ਸੂਚੀ<T> shape (2-slot miniature):
        // text elements are borrowed views copied by value;
        // a droppable element type is rejected, never nested,
        // so no element destructor is skipped or run twice.
        valid(
            "ਬਣਤਰ ਸੂਚੀ<T> { a0: T, a1: T, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਬਣਾਓ<T>(filler: T) -> ਸੂਚੀ<T> { \
                 ਵਾਪਸ ਸੂਚੀ<T> { a0: filler, a1: filler, n: 0 }; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ s = ਬਣਾਓ<ਲਿਖਤ>(\"\"); \
                 ਵਾਪਸ s.n + ਲੰਬਾਈ(s.a0); }",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਸੂਚੀ<T> { a0: T, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ s: ਸੂਚੀ<ਸਾਧਨ> = ਸੂਚੀ<ਸਾਧਨ> { \
                     a0: ਸਾਧਨ { ਮੁੱਲ: 1 }, n: 1 }; \
                 ਵਾਪਸ s.n; }",
            "cannot be nested by value",
        );
    }
    #[test]
    fn alloc_generic_bounded_map_ownership() {
        // lib/alloc slice 4 ਸੀਮਤਨਕਸ਼ਾ<K, V> shape (2-slot
        // miniature): integer key + text value (borrowed
        // view) by value is valid; a droppable key or value
        // type is rejected, never nested, so no destructor
        // is skipped or run twice.
        valid(
            "ਬਣਤਰ ਸੀਮਤਨਕਸ਼ਾ<K, V> { k0: K, v0: V, k1: K, v1: V, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਬਣਾਓ<K, V>(fk: K, fv: V) -> ਸੀਮਤਨਕਸ਼ਾ<K, V> { \
                 ਵਾਪਸ ਸੀਮਤਨਕਸ਼ਾ<K, V> { k0: fk, v0: fv, k1: fk, v1: fv, n: 0 }; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ m = ਬਣਾਓ<ਪੂਰਨ੩੨, ਲਿਖਤ>(0, \"\"); \
                 ਵਾਪਸ m.n + m.k0 + ਲੰਬਾਈ(m.v0); }",
        );
        for bad in [
            // Droppable value.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਸੀਮਤਨਕਸ਼ਾ<K, V> { k0: K, v0: V, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ m: ਸੀਮਤਨਕਸ਼ਾ<ਪੂਰਨ੩੨, ਸਾਧਨ> = ਸੀਮਤਨਕਸ਼ਾ<ਪੂਰਨ੩੨, ਸਾਧਨ> { \
                     k0: 1, v0: ਸਾਧਨ { ਮੁੱਲ: 1 }, n: 1 }; \
                 ਵਾਪਸ m.n; }",
            // Droppable key.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਸੀਮਤਨਕਸ਼ਾ<K, V> { k0: K, v0: V, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ m: ਸੀਮਤਨਕਸ਼ਾ<ਸਾਧਨ, ਪੂਰਨ੩੨> = ਸੀਮਤਨਕਸ਼ਾ<ਸਾਧਨ, ਪੂਰਨ੩੨> { \
                     k0: ਸਾਧਨ { ਮੁੱਲ: 1 }, v0: 1, n: 1 }; \
                 ਵਾਪਸ m.n; }",
        ] {
            reject(bad, "cannot be nested by value");
        }
    }    #[test]
    fn alloc_chunked_vec_and_text_resize_blocker() {
        // lib/alloc slice 5 (v0.12-30) ਵੱਡੀਸੂਚੀ<T> shape
        // (2-chunk miniature of the 16-chunk cap-256 form):
        // ਲਿਖਤ and copyable plain-struct elements nest by
        // value through the ਸੂਚੀ<T> chunks; a droppable
        // element is rejected transitively, never nested,
        // so no destructor is skipped or run twice.
        valid(
            "ਬਣਤਰ ਸੂਚੀ<T> { a0: T, a1: T, n: ਪੂਰਨ੩੨ } \
             ਬਣਤਰ ਵੱਡੀਸੂਚੀ<T> { c0: ਸੂਚੀ<T>, c1: ਸੂਚੀ<T>, n: ਪੂਰਨ੩੨ } \
             ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ s: ਵੱਡੀਸੂਚੀ<ਲਿਖਤ> = ਵੱਡੀਸੂਚੀ<ਲਿਖਤ> { \
                     c0: ਸੂਚੀ<ਲਿਖਤ> { a0: \"ਅ\", a1: \"\", n: 1 }, \
                     c1: ਸੂਚੀ<ਲਿਖਤ> { a0: \"\", a1: \"\", n: 0 }, n: 1 }; \
                 ਰੱਖ p: ਵੱਡੀਸੂਚੀ<ਬਿੰਦੂ> = ਵੱਡੀਸੂਚੀ<ਬਿੰਦੂ> { \
                     c0: ਸੂਚੀ<ਬਿੰਦੂ> { a0: ਬਿੰਦੂ { x: 40, y: 2 }, \
                         a1: ਬਿੰਦੂ { x: 0, y: 0 }, n: 1 }, \
                     c1: ਸੂਚੀ<ਬਿੰਦੂ> { a0: ਬਿੰਦੂ { x: 0, y: 0 }, \
                         a1: ਬਿੰਦੂ { x: 0, y: 0 }, n: 0 }, n: 1 }; \
                 ਵਾਪਸ s.n + ਲੰਬਾਈ(s.c0.a0) + p.c0.a0.x + p.c0.a0.y; }",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਸੂਚੀ<T> { a0: T, n: ਪੂਰਨ੩੨ } \
             ਬਣਤਰ ਵੱਡੀਸੂਚੀ<T> { c0: ਸੂਚੀ<T>, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ s: ਵੱਡੀਸੂਚੀ<ਸਾਧਨ> = ਵੱਡੀਸੂਚੀ<ਸਾਧਨ> { \
                     c0: ਸੂਚੀ<ਸਾਧਨ> { a0: ਸਾਧਨ { ਮੁੱਲ: 1 }, n: 1 }, \
                     n: 1 }; \
                 ਵਾਪਸ s.n; }",
            "cannot be nested by value",
        );
        // The resizing-ਵਧਦੀਸੂਚੀ<T> blocker as originally
        // pinned was scalar-only raw pointers/storage. The
        // pointer half is lifted by v0.12-36 (*ਬਦਲ ਲਿਖਤ /
        // *ਬਦਲ ਬਿੰਦੂ type spellings are now valid; see
        // v01236_raw_aggregate_text_pointer), but struct
        // storage still rejects, so the generic resizing
        // form is still not claimed here; ਲਿਖਤ storage (the
        // ਲਿਖਤਵਧਦੀਸੂਚੀ heap) is the one non-numeric scalar
        // storage allowed.
        valid("ਕੰਮ f(p: *ਬਦਲ ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }");
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ s: [ਬਿੰਦੂ; 4]; \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }",
            "storage elements must be scalar",
        );
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ s: [ਲਿਖਤ; 4]; \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { s[0] = \"ਅ\"; ਵਾਪਸ ਲੰਬਾਈ(s[0]); }",
        );
    }


    #[test]
    fn alloc_resizing_map_and_text_key_map_ownership() {
        // lib/alloc slice 6 (v0.12-34) ਵਧਦੀਨਕਸ਼ਾ<K, V>
        // shape: put proves the ਪੂਰਨ੬੪ round-trip of both
        // key and value (the heap-cell encoding), so an
        // integer/ਅੱਖਰ key with a scalar value is valid,
        // while a droppable or ਲਿਖਤ key/value rejects at
        // instantiation -- resizing text/struct/droppable
        // entries are not claimed.
        valid(
            "ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ ਪਾਓ<K, V>(key: K, value: V) -> ਤਰਕ { \
                 ਵਾਪਸ ਮੁੱਲਠੀਕ<K>(key) && ਮੁੱਲਠੀਕ<V>(value); } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ ਪਾਓ<ਅੱਖਰ, ਪੂਰਨ੬੪>('ਅ', 42); }",
        );
        for bad in [
            // Droppable key.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ ਪਾਓ<K, V>(key: K, value: V) -> ਤਰਕ { \
                 ਵਾਪਸ ਮੁੱਲਠੀਕ<K>(key) && ਮੁੱਲਠੀਕ<V>(value); } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { \
                 ਵਾਪਸ ਪਾਓ<ਸਾਧਨ, ਪੂਰਨ੩੨>(ਸਾਧਨ { ਮੁੱਲ: 1 }, 1); }",
            // Droppable value.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ ਪਾਓ<K, V>(key: K, value: V) -> ਤਰਕ { \
                 ਵਾਪਸ ਮੁੱਲਠੀਕ<K>(key) && ਮੁੱਲਠੀਕ<V>(value); } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { \
                 ਵਾਪਸ ਪਾਓ<ਪੂਰਨ੩੨, ਸਾਧਨ>(1, ਸਾਧਨ { ਮੁੱਲ: 1 }); }",
            // Text value (resizing text values not claimed).
            "ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ ਪਾਓ<K, V>(key: K, value: V) -> ਤਰਕ { \
                 ਵਾਪਸ ਮੁੱਲਠੀਕ<K>(key) && ਮੁੱਲਠੀਕ<V>(value); } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ ਪਾਓ<ਪੂਰਨ੩੨, ਲਿਖਤ>(1, \"x\"); }",
            // Text key (resizing text keys not claimed).
            "ਕੰਮ ਮੁੱਲਠੀਕ<T>(v: T) -> ਤਰਕ { \
                 ਰੱਖ bits: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(v); \
                 ਰੱਖ back: T = ਜਾਂਚਬਦਲੀ(bits); \
                 ਵਾਪਸ back == v; } \
             ਕੰਮ ਪਾਓ<K, V>(key: K, value: V) -> ਤਰਕ { \
                 ਵਾਪਸ ਮੁੱਲਠੀਕ<K>(key) && ਮੁੱਲਠੀਕ<V>(value); } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ ਪਾਓ<ਲਿਖਤ, ਪੂਰਨ੩੨>(\"x\", 1); }",
        ] {
            reject(bad, "cannot convert");
        }
        // lib/alloc slice 6 ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V> shape (2-slot
        // miniature): ਲਿਖਤ keys (borrowed views) with a
        // plain-struct or ਲਿਖਤ value nest by value; a
        // droppable value is rejected, never nested, so
        // no destructor is skipped or run twice.
        valid(
            "ਬਣਤਰ ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V> { k0: ਲਿਖਤ, v0: V, k1: ਲਿਖਤ, v1: V, n: ਪੂਰਨ੩੨ } \
             ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਬਣਾਓ<V>(fv: V) -> ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V> { \
                 ਵਾਪਸ ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V> { k0: \"\", v0: fv, k1: \"\", v1: fv, n: 0 }; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ m = ਬਣਾਓ<ਬਿੰਦੂ>(ਬਿੰਦੂ { x: 40, y: 2 }); \
                 ਰੱਖ t = ਬਣਾਓ<ਲਿਖਤ>(\"ਅ\"); \
                 ਵਾਪਸ m.n + m.v0.x + m.v0.y + ਲੰਬਾਈ(m.k0) + ਲੰਬਾਈ(t.v0); }",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V> { k0: ਲਿਖਤ, v0: V, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ m: ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<ਸਾਧਨ> = ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<ਸਾਧਨ> { \
                     k0: \"ਅ\", v0: ਸਾਧਨ { ਮੁੱਲ: 1 }, n: 1 }; \
                 ਵਾਪਸ m.n; }",
            "cannot be nested by value",
        );
    }

    #[test]
    fn alloc_resizing_text_key_map_ownership() {
        // lib/alloc slice 8 (v0.12-41) ਲਿਖਤਵਧਦੀਨਕਸ਼ਾ<V>
        // shape: parallel *ਬਦਲ ਲਿਖਤ key array + *ਬਦਲ V
        // value array over ਯਾਦਵੰਡ, whole-value slot
        // store. A scalar, ਲਿਖਤ (borrowed view) or
        // plain-struct value is valid; a droppable or
        // ਸੀਬਣਤਰ value rejects at instantiation through
        // the *ਬਦਲ V inner validation, so no value
        // destructor is skipped or run twice.
        valid(
            "ਕੰਮ ਵੰਡੋ<T>(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ T { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); } } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ ਖਾਲੀਪਤਾ; } \
                 } } \
             ਕੰਮ ਪਾਓ<V>(slot: ਪੂਰਨ੩੨, key: ਲਿਖਤ, value: V) -> ਤਰਕ { \
                 ਰੱਖ keys = ਵੰਡੋ<ਲਿਖਤ>(256); \
                 ਰੱਖ values = ਵੰਡੋ<V>(256); \
                 ਜੇ keys == ਖਾਲੀਪਤਾ || values == ਖਾਲੀਪਤਾ { ਵਾਪਸ ਝੂਠ; } \
                 ਅਸੁਰੱਖਿਅਤ { \
                     ਰੱਖ kq = keys + slot; *kq = key; \
                     ਰੱਖ vq = values + slot; *vq = value; \
                 } \
                 ਵਾਪਸ ਸੱਚ; } \
             ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਜੇ ਪਾਓ<ਪੂਰਨ੩੨>(0, \"ਅ\", 42) && ਪਾਓ<ਲਿਖਤ>(1, \"ਅ\", \"ਨਿਰਮਲ\") \
                     && ਪਾਓ<ਬਿੰਦੂ>(2, \"ਅ\", ਬਿੰਦੂ { x: 40, y: 2 }) \
                     && ਪਾਓ<ਤਰਕ>(3, \"ਅ\", ਸੱਚ) { ਵਾਪਸ 42; } \
                 ਵਾਪਸ 0; }",
        );
        for bad in [
            // Droppable value.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਕੰਮ ਵੰਡੋ<T>(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ T { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); } } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ ਖਾਲੀਪਤਾ; } \
                 } } \
             ਕੰਮ ਪਾਓ<V>(slot: ਪੂਰਨ੩੨, key: ਲਿਖਤ, value: V) -> ਤਰਕ { \
                 ਰੱਖ values = ਵੰਡੋ<V>(256); \
                 ਜੇ values == ਖਾਲੀਪਤਾ { ਵਾਪਸ ਝੂਠ; } \
                 ਅਸੁਰੱਖਿਅਤ { ਰੱਖ vq = values + slot; *vq = value; } \
                 ਵਾਪਸ ਲੰਬਾਈ(key) >= 0; } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { \
                 ਵਾਪਸ ਪਾਓ<ਸਾਧਨ>(0, \"ਅ\", ਸਾਧਨ { ਮੁੱਲ: 1 }); }",
            // ਸੀਬਣਤਰ value.
            "ਸੀਬਣਤਰ ਜੋੜੀ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਵੰਡੋ<T>(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ T { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); } } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ ਖਾਲੀਪਤਾ; } \
                 } } \
             ਕੰਮ ਪਾਓ<V>(slot: ਪੂਰਨ੩੨, key: ਲਿਖਤ, value: V) -> ਤਰਕ { \
                 ਰੱਖ values = ਵੰਡੋ<V>(256); \
                 ਜੇ values == ਖਾਲੀਪਤਾ { ਵਾਪਸ ਝੂਠ; } \
                 ਅਸੁਰੱਖਿਅਤ { ਰੱਖ vq = values + slot; *vq = value; } \
                 ਵਾਪਸ ਲੰਬਾਈ(key) >= 0; } \
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { \
                 ਵਾਪਸ ਪਾਓ<ਜੋੜੀ>(0, \"ਅ\", ਜੋੜੀ { x: 40, y: 2 }); }",
        ] {
            reject(bad, "plain ਬਣਤਰ");
        }
    }

    #[test]
    fn v01245_droppable_container_concrete() {
        // lib/alloc slice 8 (v0.12-45) ਸਫਾਈਸੂਚੀ shape: a
        // concrete droppable owner (ਮਾਲਕਬਲਾਕ miniature)
        // moves into a push, the plain (ਥਾਂ, ਮੁੱਲ) pair is
        // stored in scalar storage, the moved-in owner is
        // disarmed (ਥਾਂ = -1) so its scope-exit destructor
        // is a no-op, and cleanup reconstructs the owner
        // from the pair to drop it exactly once. Taking an
        // element back out returns a live owner by value.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨਾ: [ਪੂਰਨ੩੨; 2]; \
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਸਾਫ਼ਗਿਣਤੀ: [ਪੂਰਨ੩੨; 1]; \
             ਬਣਤਰ ਮਾਲਕਬਲਾਕ { ਥਾਂ: ਪੂਰਨ੩੨, ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਮਾਲਕਬਲਾਕ(ਆਪ: ਮਾਲਕਬਲਾਕ) { \
                 ਜੇ ਆਪ.ਥਾਂ >= 0 { \
                     ਸਾਫ਼ਗਿਣਤੀ[0] = ਸਾਫ਼ਗਿਣਤੀ[0] + 1; } } \
             ਕੰਮ ਪਾਓ(e: ਮਾਲਕਬਲਾਕ) -> ਤਰਕ { \
                 ਬਦਲ t = e; \
                 ਖਾਨਾ[0] = t.ਥਾਂ; \
                 ਖਾਨਾ[1] = t.ਮੁੱਲ; \
                 t.ਥਾਂ = -1; \
                 ਵਾਪਸ ਸੱਚ; } \
             ਕੰਮ ਇਕਸਾਫ਼(offset: ਪੂਰਨ੩੨, value: ਪੂਰਨ੩੨) { \
                 ਰੱਖ e = ਮਾਲਕਬਲਾਕ { ਥਾਂ: offset, ਮੁੱਲ: value }; \
                 ਜੇ e.ਮੁੱਲ == value {} } \
             ਕੰਮ ਮਾਲਕਕੱਢੋ() -> ਮਾਲਕਬਲਾਕ { \
                 ਵਾਪਸ ਮਾਲਕਬਲਾਕ { ਥਾਂ: ਖਾਨਾ[0], ਮੁੱਲ: ਖਾਨਾ[1] }; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ e = ਮਾਲਕਬਲਾਕ { ਥਾਂ: 3, ਮੁੱਲ: 42 }; \
                 ਜੇ e.ਮੁੱਲ != 42 { ਵਾਪਸ 1; } \
                 ਜੇ !ਪਾਓ(e) { ਵਾਪਸ 2; } \
                 ਰੱਖ taken = ਮਾਲਕਕੱਢੋ(); \
                 ਵਾਪਸ taken.ਮੁੱਲ; }",
        );
        // The generic droppable-element forms stay rejected
        // on every storage route, which is why slice 8 is
        // concrete: nested by value in a generic or concrete
        // container struct, storage element, enum payload,
        // and raw-pointer inner (the ਪਤਾਵਧਦੀਸੂਚੀ<T> route).
        for bad in [
            // Generic bounded container instantiation.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਸੂਚੀ<T> { a0: T, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ s: ਸੂਚੀ<ਸਾਧਨ> = ਸੂਚੀ<ਸਾਧਨ> { \
                     a0: ਸਾਧਨ { ਮੁੱਲ: 1 }, n: 1 }; \
                 ਵਾਪਸ s.n; }",
            // Concrete nested container field.
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਡੱਬਾ { a: ਸਾਧਨ, n: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }",
        ] {
            let err = check_source(bad).unwrap_err(); assert!(err.contains("cannot be nested by value"), "assertion needle err {err}");
        }
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ s: [ਸਾਧਨ; 4]; \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }",
            "storage elements must be scalar",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਚੋਣ ਡੱਬਾ { ਭਰਿਆ(ਸਾਧਨ), ਸੱਖਣਾ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }",
            "unsupported payload type",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਕੰਮ ਵੰਡੋ<T>(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ T { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); } } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ ਖਾਲੀਪਤਾ; } \
                 } } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ a: *ਬਦਲ ਸਾਧਨ = ਵੰਡੋ<ਸਾਧਨ>(4); \
                 ਵਾਪਸ 42; }",
            "plain ਬਣਤਰ",
        );
    }

    #[test]
    fn v05_enum_match_subset() {
        // ਚੋਣ tagged union + ਮਿਲਾਨ exhaustive match; ਚੁਣਾਅ/ਮਿਲਾਨ
        // dialect aliases resolve to the same canonical meaning.
        // ਨਤੀਜਾ-shaped: recoverable error as active tagged variant
        // (v0.5-17), pass/return by value.
        valid(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }
             ਕੰਮ ਬਣਾਓ() -> ਨਤੀਜਾ { ਵਾਪਸ ਨਤੀਜਾ::ਸਫਲ(42); }
             ਕੰਮ ਖੋਲ੍ਹੋ(r: ਨਤੀਜਾ) -> ਪੂਰਨ੩੨ {
                 ਮਿਲਾਨ r {
                     ਸਫਲ(x) => { ਵਾਪਸ x; }
                     ਅਸਫਲ(e) => { ਵਾਪਸ e; }
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; }
                 }
             }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖੋਲ੍ਹੋ(ਬਣਾਓ()); }",
        );
        valid(
            "ਚੁਣਾਅ ਹਾਲਤ { ਚਾਲੂ(ਤਰਕ), ਬੰਦ }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                 ਰੱਖ h = ਹਾਲਤ::ਚਾਲੂ(ਸੱਚ);
                 ਚੁਣੋ h {
                     ਚਾਲੂ(b) => { ਜੇ b { ਵਾਪਸ 42; } ਵਾਪਸ 0; }
                     ਬੰਦ => { ਵਾਪਸ 1; }
                 }
             }",
        );
        // v0.5-18: non-exhaustive match rejected, missing arm named.
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨) }
             ਕੰਮ f(r: ਨਤੀਜਾ) -> ਪੂਰਨ੩੨ {
                 ਮਿਲਾਨ r { ਸਫਲ(x) => { ਵਾਪਸ x; } }
             }",
            "non-exhaustive",
        );
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨) }
             ਕੰਮ f(r: ਨਤੀਜਾ) {
                 ਮਿਲਾਨ r {
                     ਸਫਲ(x) => {}
                     ਸਫਲ(y) => {}
                     ਅਸਫਲ(e) => {}
                 }
             }",
            "more than once",
        );
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨) }
             ਕੰਮ f() { ਰੱਖ r = ਨਤੀਜਾ::ਅਸਫਲ(1); }",
            "no variant",
        );
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨) }
             ਕੰਮ f() { ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ(ਸੱਚ); }",
            "type mismatch",
        );
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }
             ਕੰਮ f() { ਰੱਖ r = ਨਤੀਜਾ::ਕੁਝਨਹੀਂ(1); }",
            "no payload",
        );
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨) }
             ਕੰਮ f(r: ਨਤੀਜਾ) { ਮਿਲਾਨ r { ਸਫਲ => {} } }",
            "must bind",
        );
        reject(
            "ਕੰਮ f(x: ਪੂਰਨ੩੨) { ਮਿਲਾਨ x { ਸਫਲ(y) => {} } }",
            "expected an enum",
        );
        reject(
            "ਚੋਣ ਬੁਰਾ { s(ਲਿਖਤ) } ਕੰਮ f() {}",
            "scalar or raw-pointer payloads only",
        );
        reject(
            "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਸਫਲ(ਪੂਰਨ੩੨) } ਕੰਮ f() {}",
            "duplicate variant",
        );
    }

    #[test]
    fn v05_generic_result_option() {
        // ਨਤੀਜਾ<T,E> / ਚੋਣਵਾਂ<T> monomorphized; instantiation from
        // context, never guessed. ਨਤੀਜਾ stays an ordinary identifier.
        valid(
            "ਕੰਮ ਵੰਡ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਨਤੀਜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> {
                 ਜੇ b == 0 { ਵਾਪਸ ਨਤੀਜਾ::ਅਸਫਲ(1); }
                 ਵਾਪਸ ਨਤੀਜਾ::ਸਫਲ(a / b);
             }
             ਕੰਮ ਲੱਭੋ(x: ਪੂਰਨ੩੨) -> ਚੋਣਵਾਂ<ਪੂਰਨ੩੨> {
                 ਜੇ x > 0 { ਵਾਪਸ ਚੋਣਵਾਂ::ਕੁਝ(x); }
                 ਵਾਪਸ ਚੋਣਵਾਂ::ਕੁਝਨਹੀਂ;
             }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                 ਰੱਖ ਨਤੀਜਾ = 42;
                 ਮਿਲਾਨ ਵੰਡ(84, 2) {
                     ਸਫਲ(x) => { ਵਾਪਸ x + ਨਤੀਜਾ - 42; }
                     ਅਸਫਲ(e) => { ਵਾਪਸ e; }
                 }
             }",
        );
        reject("ਕੰਮ f() { ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ(42); }", "never guessed");
        reject(
            "ਕੰਮ f() -> ਨਤੀਜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> { ਵਾਪਸ ਨਤੀਜਾ::ਸਫਲ(ਸੱਚ); }",
            "type mismatch",
        );
        reject(
            "ਕੰਮ f(r: ਚੋਣਵਾਂ<ਪੂਰਨ੩੨>) -> ਪੂਰਨ੩੨ {
                 ਮਿਲਾਨ r { ਕੁਝ(x) => { ਵਾਪਸ x; } }
             }",
            "non-exhaustive",
        );
    }

    #[test]
    fn c11_user_generic_functions() {
        // C11 user generics: explicit type arguments, checked per
        // instantiation with concrete types; a body valid for one
        // instantiation and invalid for another rejects only there.
        valid(
            "ਕੰਮ ਵੱਡਾ<T>(ਅ: T, ਬ: T) -> T { ਜੇ ਅ > ਬ { ਵਾਪਸ ਅ; } ਵਾਪਸ ਬ; }
             ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
                 ਰੱਖ x = ਵੱਡਾ<ਪੂਰਨ੩੨>(40, 42);
                 ਰੱਖ y = ਪਛਾਣ<ਤਰਕ>(ਸੱਚ);
                 ਜੇ y { ਵਾਪਸ x; }
                 ਵਾਪਸ 0;
             }",
        );
        // Argument type must match the explicit type argument.
        reject(
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(ਸੱਚ); }",
            "type mismatch",
        );
        // > is not defined for ਤਰਕ: that instantiation rejects.
        reject(
            "ਕੰਮ ਵੱਡਾ<T>(ਅ: T, ਬ: T) -> T { ਜੇ ਅ > ਬ { ਵਾਪਸ ਅ; } ਵਾਪਸ ਬ; }
             ਕੰਮ ਮੁੱਖ() -> ਤਰਕ { ਵਾਪਸ ਵੱਡਾ<ਤਰਕ>(ਸੱਚ, ਝੂਠ); }",
            "type",
        );
        // Bare generic call with a context-typed integer literal:
        // width would be a guess, so inference rejects (E90).
        reject(
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਛਾਣ(42); }",
            "cannot infer",
        );
    }

    #[test]
    fn e87_user_generic_structs() {
        // E87 generic struct: explicit type arguments in type
        // position and construction, monomorphized per distinct
        // argument list, checked with concrete field types.
        valid(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T, ਦੂਜਾ: T }\
             ਬਣਤਰ ਡੱਬਾ<T, U> { ਮੁੱਲ: T, ਨਿਸ਼ਾਨ: U }\
             ਕੰਮ ਜੋੜੋ(p: ਜੋੜਾ<ਪੂਰਨ੩੨>) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.ਪਹਿਲਾ + p.ਦੂਜਾ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\
                 ਰੱਖ a: ਜੋੜਾ<ਪੂਰਨ੩੨> = ਜੋੜਾ<ਪੂਰਨ੩੨> { ਪਹਿਲਾ: 40, ਦੂਜਾ: 2 };\
                 ਰੱਖ b = ਜੋੜਾ<ਤਰਕ> { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ };\
                 ਰੱਖ c = ਡੱਬਾ<ਪੂਰਨ੩੨, ਤਰਕ> { ਮੁੱਲ: ਜੋੜੋ(a), ਨਿਸ਼ਾਨ: b.ਪਹਿਲਾ };\
                 ਜੇ c.ਨਿਸ਼ਾਨ { ਵਾਪਸ c.ਮੁੱਲ; }\
                 ਵਾਪਸ 0;\
             }",
        );
        // Field type must match the explicit type argument.
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਜੋੜਾ<ਪੂਰਨ੩੨> { ਪਹਿਲਾ: ਸੱਚ }; ਵਾਪਸ a.ਪਹਿਲਾ; }",
            "type mismatch",
        );
        // Bare generic struct type is never guessed.
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T } ਕੰਮ f(p: ਜੋੜਾ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "never guessed",
        );
        // Wrong type-argument count.
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਜੋੜਾ<ਪੂਰਨ੩੨, ਤਰਕ> { ਪਹਿਲਾ: 42 }; ਵਾਪਸ a.ਪਹਿਲਾ; }",
            "type argument",
        );
        // Recursive generic struct rejected, not expanded forever.
        reject(
            "ਬਣਤਰ ਗੰਢ<T> { ਅਗਲਾ: ਗੰਢ<T>, ਮੁੱਲ: T }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਗੰਢ<ਪੂਰਨ੩੨> = ਗੰਢ<ਪੂਰਨ੩੨> { ਮੁੱਲ: 42 }; ਵਾਪਸ 42; }",
            "recursive generic struct",
        );
        // Duplicate template / ordinary collision.
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T } ਬਣਤਰ ਜੋੜਾ { ਪਹਿਲਾ: ਪੂਰਨ੩੨ } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "duplicate struct",
        );
    }

    #[test]
    fn e89_user_generic_enums() {
        // E89 generic enum: explicit type arguments in type
        // position and construction, monomorphized per distinct
        // argument list, checked with concrete payload types.
        valid(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\
             ਚੁਣਾਅ ਜੋੜ<T, U> { ਪਹਿਲਾ(T), ਦੂਜਾ(U), ਕੋਈਨਹੀਂ }\
             ਕੰਮ ਖੋਲ੍ਹੋ(h: ਹਾਲਤ<ਪੂਰਨ੩੨>) -> ਪੂਰਨ੩੨ {\
                 ਮਿਲਾਨ h { ਮਿਲਿਆ(x) => { ਵਾਪਸ x; } ਖਾਲੀਰੂਪ => { ਵਾਪਸ 0; } }\
             }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\
                 ਰੱਖ a: ਹਾਲਤ<ਪੂਰਨ੩੨> = ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(40);\
                 ਰੱਖ b = ਹਾਲਤ<ਤਰਕ>::ਮਿਲਿਆ(ਸੱਚ);\
                 ਰੱਖ c = ਜੋੜ<ਪੂਰਨ੩੨, ਤਰਕ>::ਦੂਜਾ(ਝੂਠ);\
                 ਬਦਲ ਕੁੱਲ = ਖੋਲ੍ਹੋ(a);\
                 ਮਿਲਾਨ b { ਮਿਲਿਆ(v) => { ਜੇ v { ਕੁੱਲ = ਕੁੱਲ + 1; } } ਖਾਲੀਰੂਪ => { } }\
                 ਮਿਲਾਨ c { ਪਹਿਲਾ(x) => { ਕੁੱਲ = ਕੁੱਲ + x; }\
                            ਦੂਜਾ(v) => { ਜੇ v == ਝੂਠ { ਕੁੱਲ = ਕੁੱਲ + 1; } }\
                            ਕੋਈਨਹੀਂ => { } }\
                 ਵਾਪਸ ਕੁੱਲ;\
             }",
        );
        // Payload type must match the explicit type argument.
        reject(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(ਸੱਚ); ਵਾਪਸ 42; }",
            "type mismatch",
        );
        // Bare generic enum type is never guessed.
        reject(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) } ਕੰਮ f(h: ਹਾਲਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "never guessed",
        );
        // Bare generic enum construction with a context-typed
        // integer payload: inference rejects, never guessed.
        reject(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ::ਮਿਲਿਆ(42); ਵਾਪਸ 42; }",
            "cannot infer",
        );
        // Wrong type-argument count.
        reject(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ<ਪੂਰਨ੩੨, ਤਰਕ>::ਮਿਲਿਆ(42); ਵਾਪਸ 42; }",
            "type argument",
        );
        // Recursive generic enum rejected, not expanded forever.
        reject(
            "ਚੋਣ ਗੰਢ<T> { ਅਗਲਾ(ਗੰਢ<T>), ਮੁੱਲ(T) }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a: ਗੰਢ<ਪੂਰਨ੩੨> = ਗੰਢ<ਪੂਰਨ੩੨>::ਮੁੱਲ(42); ਵਾਪਸ 42; }",
            "recursive generic enum",
        );
        // Duplicate template / ordinary collision.
        reject(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T) } ਚੋਣ ਹਾਲਤ { ਮਿਲਿਆ(ਪੂਰਨ੩੨) }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "duplicate enum",
        );
    }


    #[test]
    fn e90_type_argument_inference() {
        // E90: bare generic call / struct / enum construction
        // infers type arguments only from exact-typed values
        // (ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ literal, ordinary construction) in a
        // direct type-parameter position.
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\
             ਚੋਣ ਨਿਸ਼ਾਨ { ਹਾਂ, ਨਾਂ }\
             ਬਣਤਰ ਜੋੜਾ<T, U> { ਪਹਿਲਾ: T, ਦੂਜਾ: U }\
             ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\
             ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\
             ਕੰਮ ਪਹਿਲਾਚੁਣ<T, U>(ਅ: T, ਬ: U) -> T { ਵਾਪਸ ਅ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\
                 ਰੱਖ a = ਪਛਾਣ(ਸੱਚ);\
                 ਰੱਖ b = ਪਹਿਲਾਚੁਣ(\"ਪਾਠ\", 'ਅ');\
                 ਰੱਖ c = ਜੋੜਾ { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: 'ਅ' };\
                 ਰੱਖ d = ਹਾਲਤ::ਮਿਲਿਆ(ਸੱਚ);\
                 ਰੱਖ f = ਪਛਾਣ(ਨਿਸ਼ਾਨ::ਹਾਂ);\
                 ਰੱਖ e = ਪਛਾਣ(ਬਿੰਦੂ { x: 42 });\
                 ਜੇ a && c.ਪਹਿਲਾ && e.x == 42 { ਵਾਪਸ 42; }\
                 ਵਾਪਸ 0;\
             }",
        );
        // Same parameter bound twice with the same exact type.
        valid(
            "ਕੰਮ ਵੱਡਾ<T>(ਅ: T, ਬ: T) -> T { ਵਾਪਸ ਅ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਵੱਡਾ(ਸੱਚ, ਝੂਠ) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }",
        );
        // Conflicting exact types for one parameter reject.
        reject(
            "ਕੰਮ ਵੱਡਾ<T>(ਅ: T, ਬ: T) -> T { ਵਾਪਸ ਅ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਵੱਡਾ(ਸੱਚ, \"ਪਾਠ\") { ਵਾਪਸ 42; } ਵਾਪਸ 0; }",
            "conflicting",
        );
        // Variable argument carries no syntactic proof: reject.
        reject(
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਤਰਕ = ਸੱਚ; ਜੇ ਪਛਾਣ(x) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }",
            "cannot infer",
        );
        // Float literal is context-typed: reject.
        reject(
            "ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = ਪਛਾਣ(1.5); ਵਾਪਸ 42; }",
            "cannot infer",
        );
        // Wrapper position does not bind: reject, explicit works.
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T }\
             ਕੰਮ ਪਹਿਲਾਲਓ<T>(p: ਜੋੜਾ<T>) -> T { ਵਾਪਸ p.ਪਹਿਲਾ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਪਹਿਲਾਲਓ(ਜੋੜਾ<ਤਰਕ> { ਪਹਿਲਾ: ਸੱਚ }) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }",
            "cannot infer",
        );
        // Underdetermined second parameter rejects.
        reject(
            "ਕੰਮ ਪਹਿਲਾਚੁਣ<T, U>(ਅ: T, ਬ: U) -> T { ਵਾਪਸ ਅ; }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਜੇ ਪਹਿਲਾਚੁਣ(ਸੱਚ, 42) { ਵਾਪਸ 42; } ਵਾਪਸ 0; }",
            "cannot infer",
        );
        // Payload-less variant cannot infer.
        reject(
            "ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਹਾਲਤ::ਖਾਲੀਰੂਪ; ਵਾਪਸ 42; }",
            "cannot infer",
        );
        // Bare generic struct type position stays explicit.
        reject(
            "ਬਣਤਰ ਜੋੜਾ<T> { ਪਹਿਲਾ: T } ਕੰਮ f(p: ਜੋੜਾ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "never guessed",
        );
    }

    #[test]
    fn v04_raw_pointer_unsafe_subset() {
        // v0.4-13: valid unsafe pointer operation. Creation from
        // &ਬਦਲ x is safe; dereference/arithmetic inside ਅਸੁਰੱਖਿਅਤ.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 40;
                ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x;
                ਰੱਖ q = p;
                ਅਸੁਰੱਖਿਅਤ {
                    *p = *q + 1;
                    ਰੱਖ r = p + 1;
                    ਰੱਖ s = r - 1;
                    *s = *s + 1;
                }
                ਵਾਪਸ x;
            }",
        );
        // Null raw pointer + safe address equality (ਖਾਲੀਪਤਾ).
        valid(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਤਰਕ {
                ਰੱਖ n: *ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ;
                ਵਾਪਸ p == ਖਾਲੀਪਤਾ || n == p;
            }",
        );
        // Reference -> raw downgrade is safe; raw -> reference only
        // inside ਅਸੁਰੱਖਿਅਤ (v0.4-20 alignment/liveness contract).
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 42;
                ਰੱਖ r = &x;
                ਰੱਖ p: *ਪੂਰਨ੩੨ = r;
                ਅਸੁਰੱਖਿਅਤ {
                    ਰੱਖ s: &ਪੂਰਨ੩੨ = p;
                    ਵਾਪਸ *s;
                }
            }",
        );
        // v0.4-12: dereference / write / arithmetic / raw-to-ref
        // outside unsafe are all rejected.
        reject("ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *p; }", "outside unsafe");
        reject("ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) { *p = 1; }", "outside unsafe");
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> *ਪੂਰਨ੩੨ { ਵਾਪਸ p + 1; }",
            "outside unsafe",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> &ਪੂਰਨ੩੨ { ਰੱਖ r: &ਪੂਰਨ੩੨ = p; ਵਾਪਸ r; }",
            "outside unsafe",
        );
        // Unsafe does not bypass ordinary type checking.
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { *p = 1; } }",
            "mutation through shared pointer",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &x; }",
            "cannot create",
        );
        reject(
            "ਕੰਮ f() { ਰੱਖ x = 1; ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x; }",
            "immutable",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ r: &ਬਦਲ ਪੂਰਨ੩੨ = p; } }",
            "type mismatch",
        );
        // A safe reference is never null; null needs raw context.
        reject("ਕੰਮ f() { ਰੱਖ r: &ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ; }", "never null");
        reject("ਕੰਮ f() { ਰੱਖ n = ਖਾਲੀਪਤਾ; }", "never null");
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨, q: *ਪੂਰਨ੩੨) -> ਤਰਕ { ਵਾਪਸ p < q; }",
            "only + - == !=",
        );
    }

    #[test]
    fn v01236_raw_aggregate_text_pointer() {
        // v0.12-36: *ਬਣਤਰ / *ਬਦਲ ਬਣਤਰ / *ਲਿਖਤ / *ਬਦਲ ਲਿਖਤ
        // over a plain (non-droppable, non-ਸੀਬਣਤਰ) aggregate
        // or text. Address-of, dereference load/store of the
        // whole value and pointer arithmetic are unsafe-only;
        // null and address equality stay safe, as for scalars.
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਬਦਲ b = ਬਿੰਦੂ { x: 40, y: 1 }; \
                 ਬਦਲ t = \"ਅ\"; \
                 ਰੱਖ n: *ਬਿੰਦੂ = ਖਾਲੀਪਤਾ; \
                 ਜੇ n != ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } \
                 ਅਸੁਰੱਖਿਅਤ { \
                     ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = &ਬਦਲ b; \
                     ਰੱਖ q: *ਬਿੰਦੂ = p; \
                     ਜੇ q == ਖਾਲੀਪਤਾ { ਵਾਪਸ 2; } \
                     *p = ਬਿੰਦੂ { x: 40, y: 2 }; \
                     ਰੱਖ r = p + 1; \
                     ਰੱਖ s = r - 1; \
                     ਰੱਖ v = *s; \
                     ਰੱਖ tp: *ਬਦਲ ਲਿਖਤ = &ਬਦਲ t; \
                     *tp = \"ਪੰ\"; \
                     ਰੱਖ u = *tp; \
                     ਜੇ ਲੰਬਾਈ(u) != 6 { ਵਾਪਸ 3; } \
                     ਵਾਪਸ v.x + v.y; \
                 } \
             }",
        );
        // Parameter/result/field/payload positions, generic
        // instantiation inner, nested plain aggregate inner.
        valid(
            "ਬਣਤਰ ਅੰਦਰ { x: ਪੂਰਨ੩੨ } \
             ਬਣਤਰ ਬਾਹਰ { inner: ਅੰਦਰ, s: ਲਿਖਤ } \
             ਬਣਤਰ ਡੱਬਾ<T> { v: T } \
             ਬਣਤਰ ਧਾਰਕ { p: *ਬਦਲ ਬਾਹਰ, t: *ਲਿਖਤ } \
             ਚੋਣ ਚੋਣਪਤਾ { ਕੁਝ(*ਬਦਲ ਬਾਹਰ), ਕੁਝਨਹੀਂ } \
             ਕੰਮ ਵੇਖੋ(p: *ਬਾਹਰ) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ v = *p; ਵਾਪਸ v.inner.x; } } \
             ਕੰਮ ਦੇਓ(p: *ਬਦਲ ਡੱਬਾ<ਪੂਰਨ੩੨>) -> *ਬਦਲ ਡੱਬਾ<ਪੂਰਨ੩੨> { ਵਾਪਸ p; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
        );
        // *ਬਦਲ T -> *T downgrade of a raw binding is safe in
        // every context position (bind above, assign, argument,
        // return), for aggregate and scalar inners alike; the
        // shared -> exclusive upgrade still rejects.
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਵੇਖੋ(p: *ਬਿੰਦੂ) -> *ਬਿੰਦੂ { ਵਾਪਸ p; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਬਦਲ b = ਬਿੰਦੂ { x: 42 }; \
                 ਬਦਲ q: *ਬਿੰਦੂ = ਖਾਲੀਪਤਾ; \
                 ਅਸੁਰੱਖਿਅਤ { \
                     ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = &ਬਦਲ b; \
                     q = p; \
                     ਰੱਖ r = ਵੇਖੋ(p); \
                     ਜੇ r == ਖਾਲੀਪਤਾ { ਵਾਪਸ 1; } \
                     ਰੱਖ v = *q; \
                     ਵਾਪਸ v.x; \
                 } \
             }",
        );
        valid(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) -> *ਪੂਰਨ੩੨ { ਰੱਖ q: *ਪੂਰਨ੩੨ = p; ਜੇ q == ਖਾਲੀਪਤਾ { ਵਾਪਸ q; } ਵਾਪਸ p; }",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਿੰਦੂ) { ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ = p; }",
            "type mismatch",
        );
        // Address-of aggregate/text outside unsafe rejects;
        // scalar address-of stays safe (v04 test above).
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f() { ਬਦਲ b = ਬਿੰਦੂ { x: 1 }; ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = &ਬਦਲ b; }",
            "outside unsafe",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ t = \"ਅ\"; ਰੱਖ p: *ਬਦਲ ਲਿਖਤ = &ਬਦਲ t; }",
            "outside unsafe",
        );
        // Dereference/arithmetic outside unsafe, shared write,
        // immutable owner, shared-to-exclusive upgrade.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਿੰਦੂ) -> ਬਿੰਦੂ { ਵਾਪਸ *p; }",
            "outside unsafe",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਲਿਖਤ) { *p = \"ਅ\"; }",
            "outside unsafe",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਿੰਦੂ) -> *ਬਿੰਦੂ { ਵਾਪਸ p + 1; }",
            "outside unsafe",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { *p = ਬਿੰਦੂ { x: 1 }; } }",
            "mutation through shared pointer",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f() { ਰੱਖ b = ਬਿੰਦੂ { x: 1 }; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = &ਬਦਲ b; } }",
            "immutable",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f() { ਬਦਲ b = ਬਿੰਦੂ { x: 1 }; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = &b; } }",
            "cannot create",
        );
        // Droppable / ਸੀਬਣਤਰ inner rejects in every position,
        // including a parameter declared before the destructor.
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਕੰਮ f(p: *ਬਦਲ ਸਾਧਨ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {}",
            "plain ਬਣਤਰ",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ a = ਸਾਧਨ { ਮੁੱਲ: 1 }; ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਸਾਧਨ = &ਬਦਲ a; } ਵਾਪਸ 42; }",
            "plain ਬਣਤਰ",
        );
        reject(
            "ਸੀਬਣਤਰ ਜੋੜੀ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ f(p: *ਬਦਲ ਜੋੜੀ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }",
            "plain ਬਣਤਰ",
        );
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਬਣਤਰ ਧਾਰਕ { p: *ਬਦਲ ਸਾਧਨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "plain ਬਣਤਰ",
        );
        // Enum / reference / unit / fn-pointer / DMA / raw
        // inners have no raw code and reject at parse time.
        for bad in [
            "ਚੋਣ ਹਾਲਤ { ਚਾਲੂ(ਪੂਰਨ੩੨), ਬੰਦ } ਕੰਮ f(p: *ਬਦਲ ਹਾਲਤ) {}",
            "ਕੰਮ f(p: *ਬਦਲ &ਪੂਰਨ੩੨) {}",
            "ਕੰਮ f(p: *ਬਦਲ ਖਾਲੀ) {}",
            "ਕੰਮ f(p: *ਬਦਲ ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) {}",
            "ਕੰਮ f(p: *ਬਦਲ ਡੀਐਮਏ<ਪੂਰਨ੩੨>) {}",
            "ਕੰਮ f(p: *ਬਦਲ *ਪੂਰਨ੩੨) {}",
        ] {
            reject(bad, "raw pointer inner type");
        }
        // Safe references stay scalar-only: &ਬਣਤਰ / &ਲਿਖਤ and
        // raw-to-reference conversion to an aggregate reject.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(r: &ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "reference inner type",
        );
        reject(
            "ਕੰਮ f(r: &ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
            "reference inner type",
        );
        // No forged pointers: checked conversion and free
        // stay scalar/byte-pointer only, atomics stay integer.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(n: ਪੂਰਨ੬੪) { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(n); }",
            "cannot convert",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਯਾਦਛੱਡੋ(p); } }",
            "type mismatch",
        );
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(p, ਬਿੰਦੂ { x: 1 }, ਰਿਹਾਈ); } }",
            "not an integer width",
        );
        // Returning a fresh address-of a local rejects, as
        // for scalars; returning the raw pointer binding
        // itself is the caller's unsafe obligation.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f() -> *ਬਦਲ ਬਿੰਦੂ { ਬਦਲ b = ਬਿੰਦੂ { x: 1 }; ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ &ਬਦਲ b; } }",
            "returning a reference to local",
        );
    }

    #[test]
    fn v01238_pointer_cast_and_resizing_vec_shape() {
        // v0.12-38: ਜਾਂਚਬਦਲੀ pointer form. Exclusive raw
        // <-> exclusive raw and exclusive raw <->
        // ਕੁਦਰਤੀਆਕਾਰ, unsafe-only, target from context.
        // This is the cast ਯਾਦਵੰਡ (*ਬਦਲ ਕੁਦਰਤੀ੮) -> *ਬਦਲ T
        // and back for ਯਾਦਛੱਡੋ, plus address bits for a
        // handle table in scalar storage.
        valid(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(16); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { \
                         ਅਸੁਰੱਖਿਅਤ { \
                             ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(p); \
                             *q = ਬਿੰਦੂ { x: 40, y: 2 }; \
                             ਰੱਖ bits: ਕੁਦਰਤੀਆਕਾਰ = ਜਾਂਚਬਦਲੀ(q); \
                             ਰੱਖ back: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(bits); \
                             ਰੱਖ v = *back; \
                             ਰੱਖ raw: *ਬਦਲ ਕੁਦਰਤੀ੮ = ਪਰਖਬਦਲੀ(back); \
                             ਯਾਦਛੱਡੋ(raw); \
                             ਵਾਪਸ v.x + v.y; \
                         } \
                     } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } \
                 } }",
        );
        // Text inner and scalar inner cast the same way;
        // the generic miniature is the lib/alloc
        // ਪਤਾਵਧਦੀਸੂਚੀ<T> allocation shape.
        valid(
            "ਕੰਮ ਵੰਡੋ<T>(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ T { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); } } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ ਖਾਲੀਪਤਾ; } \
                 } } \
             ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ a: *ਬਦਲ ਬਿੰਦੂ = ਵੰਡੋ<ਬਿੰਦੂ>(4); \
                 ਰੱਖ b: *ਬਦਲ ਲਿਖਤ = ਵੰਡੋ<ਲਿਖਤ>(16); \
                 ਜੇ a == ਖਾਲੀਪਤਾ || b == ਖਾਲੀਪਤਾ { ਵਾਪਸ 0; } \
                 ਵਾਪਸ 42; }",
        );
        // Outside unsafe every pointer pair rejects.
        for bad in [
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਕੁਦਰਤੀ੮) -> *ਬਦਲ ਬਿੰਦੂ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); }",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) -> ਕੁਦਰਤੀਆਕਾਰ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); }",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ ਬਿੰਦੂ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(n); }",
        ] {
            reject(bad, "outside unsafe");
        }
        // Shared pointers neither cast nor are produced: no
        // shared-to-exclusive upgrade through a cast.
        for bad in [
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(p); } }",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(p); } }",
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ n: ਕੁਦਰਤੀਆਕਾਰ = ਜਾਂਚਬਦਲੀ(p); } }",
            "ਕੰਮ f(n: ਕੁਦਰਤੀਆਕਾਰ) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(n); } }",
        ] {
            reject(bad, "cannot convert");
        }
        // No other integer width forges or receives an
        // address; text/struct values do not convert.
        for bad in [
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(n: ਪੂਰਨ੬੪) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(n); } }",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ n: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(p); } }",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ n: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(p); } }",
            "ਕੰਮ f(t: ਲਿਖਤ) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ p: *ਬਦਲ ਲਿਖਤ = ਜਾਂਚਬਦਲੀ(t); } }",
        ] {
            reject(bad, "cannot convert");
        }
        // Droppable / ਸੀਬਣਤਰ inners fail closed on either
        // side of the cast, exactly as at a declaration;
        // this is what rejects a droppable Vec element T.
        reject(
            "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } \
             ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
             ਕੰਮ ਵੰਡੋ<T>(n: ਕੁਦਰਤੀਆਕਾਰ) -> *ਬਦਲ T { \
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n); \
                 ਮਿਲਾਨ r { \
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p); } } \
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ ਖਾਲੀਪਤਾ; } \
                 } } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਰੱਖ a: *ਬਦਲ ਸਾਧਨ = ਵੰਡੋ<ਸਾਧਨ>(4); \
                 ਵਾਪਸ 42; }",
            "plain ਬਣਤਰ",
        );
        reject(
            "ਸੀਬਣਤਰ ਜੋੜੀ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ f(p: *ਬਦਲ ਕੁਦਰਤੀ੮) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਜੋੜੀ = ਜਾਂਚਬਦਲੀ(p); } }",
            "plain ਬਣਤਰ",
        );
        // Target is never guessed and arity is exact.
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਕੁਦਰਤੀ੮) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q = ਜਾਂਚਬਦਲੀ(p); } }",
            "never guessed",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਕੁਦਰਤੀ੮) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q: *ਬਦਲ ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(p, p); } }",
            "wrong argument count",
        );
        // ਯਾਦਛੱਡੋ itself still takes only *ਬਦਲ ਕੁਦਰਤੀ੮:
        // the cast back is explicit, never implicit.
        reject(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ } ਕੰਮ f(p: *ਬਦਲ ਬਿੰਦੂ) { ਅਸੁਰੱਖਿਅਤ { ਯਾਦਛੱਡੋ(p); } }",
            "type mismatch",
        );
    }

    #[test]
    fn v05_function_pointer_subset() {
        // v0.5-16: exact signature, alias spelling, pass/return,
        // indirect call through local and parameter.
        valid(
            "ਕੰਮ ਦੁੱਗਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 2; }
             ਕੰਮ ਲਾਗੂ(f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(x); }
             ਕੰਮ ਚੁਣ() -> ਕਾਰਜਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਦੁੱਗਣਾ; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                 ਰੱਖ g: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਦੁੱਗਣਾ;
                 ਰੱਖ h = g;
                 ਰੱਖ k = ਚੁਣ();
                 ਵਾਪਸ ਲਾਗੂ(h, 10) + k(11);
             }",
        );
        // Invalid signatures rejected, never converted.
        reject(
            "ਕੰਮ ਦੁੱਗਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }
             ਕੰਮ f() { ਰੱਖ g: ਕੰਮਪਤਾ(ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ = ਦੁੱਗਣਾ; }",
            "invalid function pointer signature",
        );
        reject(
            "ਕੰਮ ਦੁੱਗਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }
             ਕੰਮ f() { ਰੱਖ g: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਦੁੱਗਣਾ; }",
            "invalid function pointer signature",
        );
        reject(
            "ਕੰਮ ਦੁੱਗਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }
             ਕੰਮ f() { ਰੱਖ g = ਦੁੱਗਣਾ; }",
            "never guessed",
        );
        // Indirect call argument checking.
        reject(
            "ਕੰਮ f(g: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ g(ਸੱਚ); }",
            "type mismatch",
        );
        reject(
            "ਕੰਮ f(g: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ g(1, 2); }",
            "wrong argument count",
        );
        // Safe function pointer is never null.
        reject(
            "ਕੰਮ f() { ਰੱਖ g: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ; }",
            "never null",
        );
    }

    #[test]
    fn v06_hardware_intrinsics_subset() {
        // v0.6-05/06/07/08: volatile MMIO + fence inside unsafe,
        // canonical and alias spellings both resolve.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 40;
                ਰੱਖ p: *ਬਦਲ ਪੂਰਨ੩੨ = &ਬਦਲ x;
                ਅਸੁਰੱਖਿਅਤ {
                    ਅਸਥਿਰਲਿਖੋ(p, ਅਸਥਿਰਪੜ੍ਹੋ(p) + 1);
                    ਅਸਥਿਰਲਿਖ(p, ਅਸਥਿਰਪੜ੍ਹ(p) + 1);
                    ਅੜਿੱਕਾ();
                    ਰੁਕਾਵਟ();
                }
                ਵਾਪਸ x;
            }",
        );
        // Atomics with every valid order pairing.
        valid(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ {
                ਅਸੁਰੱਖਿਅਤ {
                    ਪਰਮਾਣੂਲਿਖੋ(p, 1, ਢਿੱਲਾ);
                    ਪਰਮਾਣੂਲਿਖ(p, 2, ਰਿਹਾਈ);
                    ਪਰਮਾਣੂਲਿਖੋ(p, 3, ਕ੍ਰਮਬੱਧ);
                    ਰੱਖ a = ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਨਰਮ);
                    ਰੱਖ b = ਪਰਮਾਣੂਪੜ੍ਹ(p, ਗ੍ਰਹਿਣ);
                    ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਪੱਕਾ) + a + b;
                }
            }",
        );
        // Safe code can never issue them (v0.6-05/06).
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਸਥਿਰਪੜ੍ਹੋ(p); }",
            "outside unsafe",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) { ਪਰਮਾਣੂਲਿਖੋ(p, 1, ਕ੍ਰਮਬੱਧ); }",
            "outside unsafe",
        );
        reject("ਕੰਮ f() { ਅੜਿੱਕਾ(); }", "outside unsafe");
        // E133 ordered fence: every ordering valid inside
        // unsafe; relaxed/unknown/guessed orders rejected.
        valid(
            "ਕੰਮ f() { ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(ਗ੍ਰਹਿਣ); ਅੜਿੱਕਾ(ਰਿਹਾਈ); ਰੁਕਾਵਟ(ਗ੍ਰਹਿਣਛੱਡ); ਅੜਿੱਕਾ(ਕ੍ਰਮਬੱਧ); } }",
        );
        reject(
            "ਕੰਮ f() { ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(ਢਿੱਲਾ); } }",
            "relaxed fence",
        );
        reject(
            "ਕੰਮ f() { ਅਸੁਰੱਖਿਅਤ { ਅੜਿੱਕਾ(ਅਣਜਾਣ); } }",
            "unknown fence order",
        );
        reject("ਕੰਮ f() { ਅੜਿੱਕਾ(ਗ੍ਰਹਿਣ); }", "outside unsafe");
        // Invalid orders (v0.6-09/10), unknown order, guessed order.
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਰਿਹਾਈ); } }",
            "invalid atomic load order",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣਛੱਡ); } }",
            "invalid atomic load order",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(p, 1, ਗ੍ਰਹਿਣ); } }",
            "invalid atomic store order",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { ਪਰਮਾਣੂਲਿਖੋ(p, 1, ਗ੍ਰਹਿਣਛੱਡ); } }",
            "invalid atomic store order",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, x); } }",
            "unknown atomic order",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, 1); } }",
            "never guessed",
        );
        // Unsupported width diagnosed, no lock fallback (v0.6-11);
        // shared pointer cannot write; safe reference is not MMIO.
        reject(
            "ਕੰਮ f(p: *ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਕ੍ਰਮਬੱਧ); } }",
            "unsupported atomic/volatile width",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { ਅਸਥਿਰਲਿਖੋ(p, 1); } }",
            "mutation through shared pointer",
        );
        reject(
            "ਕੰਮ f(r: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਅਸਥਿਰਪੜ੍ਹੋ(r); } }",
            "expected a raw pointer",
        );
        // Unsafe does not bypass type checking.
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { ਅਸਥਿਰਲਿਖੋ(p, ਸੱਚ); } }",
            "type mismatch",
        );
    }

    #[test]
    fn v04_borrow_checker_lexical_subset() {
        // v0.4-05: shared borrows coexist; owner readable meanwhile.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 40;
                ਰੱਖ a = &x;
                ਰੱਖ b = &x;
                ਰੱਖ c = a;
                ਵਾਪਸ *a + *b + *c - x;
            }",
        );
        // Exclusive borrow: mutate through it, then owner usable again
        // after the reference scope ends.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 1;
                ਜੇ ਸੱਚ { ਰੱਖ r = &ਬਦਲ x; *r = 41; }
                ਵਾਪਸ x + 1;
            }",
        );
        // v0.4-06/07: overlapping exclusive conflicts.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &x; ਰੱਖ b = &ਬਦਲ x; }",
            "conflicts with an active shared borrow",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਰੱਖ b = &ਬਦਲ x; }",
            "conflicts with an active exclusive borrow",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਰੱਖ b = &x; }",
            "conflicts with an active exclusive borrow",
        );
        // Owner read/assign during exclusive borrow; assign during shared.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਰੱਖ y = x; }",
            "conflicts",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &x; x = 2; }",
            "while it is borrowed",
        );
        // v0.4-08: mutation through shared pointer.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &x; *a = 2; }",
            "mutation through shared pointer",
        );
        // Exclusive borrow needs a mutable owner.
        reject("ਕੰਮ f() { ਰੱਖ x = 1; ਰੱਖ a = &ਬਦਲ x; }", "immutable");
    }

    #[test]
    fn v04_move_and_return_local_rules() {
        // v0.4-01/04: exclusive reference moves; read after move rejected.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਰੱਖ b = a; ਰੱਖ y = *a; }",
            "moved value",
        );
        // v0.4-02: reinitialization after move accepted.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 1;
                ਬਦਲ y = 2;
                ਬਦਲ a = &ਬਦਲ x;
                ਰੱਖ b = a;
                a = &ਬਦਲ y;
                ਵਾਪਸ *a + *b;
            }",
        );
        // v0.4-03: copy scalar retains the original.
        valid("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 21; ਰੱਖ y = x; ਵਾਪਸ x + y; }");
        // v0.4-09: returning a local reference rejected; returning a
        // reference parameter (caller-owned) accepted.
        reject("ਕੰਮ f() -> &ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਵਾਪਸ &x; }", "local");
        reject(
            "ਕੰਮ f() -> &ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ a = &x; ਵਾਪਸ a; }",
            "local",
        );
        valid("ਕੰਮ f(a: &ਪੂਰਨ੩੨) -> &ਪੂਰਨ੩੨ { ਵਾਪਸ a; }");
        // v0.4-10: borrow assigned to an outer-scope holder would
        // outlive the inner owner.
        reject(
            "ਕੰਮ f(p: &ਪੂਰਨ੩੨) {
                ਬਦਲ a = p;
                ਜੇ ਸੱਚ { ਬਦਲ x = 1; a = &x; }
            }",
            "outlive its owner",
        );
        // v0.4-11: no null safe reference.
        reject("ਕੰਮ f() { ਰੱਖ a: &ਪੂਰਨ੩੨ = 0; }", "type mismatch");
    }

    #[test]
    fn v04_destructor_owner_is_move_only() {
        // v0.4-16: ਸਫਾਈ owner moves, never copies; read after
        // move rejected, reinitialization accepted. ਛੱਡੋ alias
        // is the same canonical meaning.
        valid(
            "ਬਣਤਰ ਸ { x: ਪੂਰਨ੩੨ }
             ਛੱਡੋ ਕੰਮ ਸ(ਆਪ: ਸ) {}
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ a = ਸ { x: 1 }; ਰੱਖ b = a; a = ਸ { x: 2 }; ਵਾਪਸ b.x + a.x; }",
        );
        reject(
            "ਬਣਤਰ ਸ { x: ਪੂਰਨ੩੨ }
             ਸਫਾਈ ਕੰਮ ਸ(ਆਪ: ਸ) {}
             ਕੰਮ f() { ਰੱਖ a = ਸ { x: 1 }; ਰੱਖ b = a; ਰੱਖ y = a.x; }",
            "moved value",
        );
        reject(
            "ਬਣਤਰ ਸ { x: ਪੂਰਨ੩੨ }
             ਸਫਾਈ ਕੰਮ ਸ(ਆਪ: ਸ) {}
             ਸਫਾਈ ਕੰਮ ਸ(ਆਪ: ਸ) {}",
            "duplicate",
        );
        reject("ਸਫਾਈ ਕੰਮ ਅਣਜਾਣ(ਆਪ: ਅਣਜਾਣ) {}", "unknown struct");
        // E146: bare droppable temporary / owner statement
        // rejected (emitter parity); binding it is fine.
        reject(
            "ਬਣਤਰ ਸ { x: ਪੂਰਨ੩੨ }
             ਸਫਾਈ ਕੰਮ ਸ(ਆਪ: ਸ) {}
             ਕੰਮ f() { ਸ { x: 1 }; }",
            "bare droppable",
        );
        reject(
            "ਬਣਤਰ ਸ { x: ਪੂਰਨ੩੨ }
             ਸਫਾਈ ਕੰਮ ਸ(ਆਪ: ਸ) {}
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਸ { x: 1 }; a; ਵਾਪਸ a.x; }",
            "bare droppable",
        );
        // Plain ਬਣਤਰ without ਸਫਾਈ stays copyable.
        valid(
            "ਬਣਤਰ ਸ { x: ਪੂਰਨ੩੨ }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਸ { x: 21 }; ਰੱਖ b = a; ਵਾਪਸ a.x + b.x; }",
        );
    }

    #[test]
    fn v05_move_and_borrow_across_calls() {
        // v0.5-06: exclusive reference moved into a call; read
        // after the call rejected, owner usable again.
        reject(
            "ਕੰਮ ਲਵੋ(a: &ਬਦਲ ਪੂਰਨ੩੨) {}
             ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਲਵੋ(a); ਰੱਖ y = *a; }",
            "moved value",
        );
        valid(
            "ਕੰਮ ਲਵੋ(a: &ਬਦਲ ਪੂਰਨ੩੨) { *a = 41; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਲਵੋ(a); ਵਾਪਸ x + 1; }",
        );
        // Same exclusive reference twice in one call: second read
        // is after the move.
        reject(
            "ਕੰਮ ਦੋ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) {}
             ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; ਦੋ(a, a); }",
            "moved value",
        );
        // v0.5-07: conflicting borrowed arguments rejected;
        // shared+shared accepted.
        reject(
            "ਕੰਮ ਦੋ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) {}
             ਕੰਮ f() { ਬਦਲ x = 1; ਦੋ(&ਬਦਲ x, &ਬਦਲ x); }",
            "conflicting borrowed arguments",
        );
        reject(
            "ਕੰਮ ਦੋ(a: &ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) {}
             ਕੰਮ f() { ਬਦਲ x = 1; ਦੋ(&x, &ਬਦਲ x); }",
            "conflicting borrowed arguments",
        );
        valid(
            "ਕੰਮ ਦੋ(a: &ਪੂਰਨ੩੨, b: &ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *a + *b; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 21; ਵਾਪਸ ਦੋ(&x, &x); }",
        );
        // A nested call's borrow ends before the next argument.
        valid(
            "ਕੰਮ ਲਵੋ(a: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ *a; }
             ਕੰਮ ਦੋ(a: ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + *b; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 21; ਵਾਪਸ ਦੋ(ਲਵੋ(&ਬਦਲ x), &ਬਦਲ x); }",
        );
    }

    #[test]
    fn c05_reborrow_suspends_parent() {
        // Exclusive parameter passed on repeatedly by reborrow,
        // never moved; parent usable between calls.
        valid(
            "ਕੰਮ ਵਧਾਓ(r: &ਬਦਲ ਪੂਰਨ੩੨) { *r = *r + 1; }
             ਕੰਮ ਦੋਵਾਰ(r: &ਬਦਲ ਪੂਰਨ੩੨) { ਵਧਾਓ(&ਬਦਲ *r); ਵਧਾਓ(&ਬਦਲ *r); }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 40; ਦੋਵਾਰ(&ਬਦਲ x); ਵਾਪਸ x; }",
        );
        // Lexical child: parent suspended inside, resumes after.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 1;
                ਰੱਖ r = &ਬਦਲ x;
                ਜੇ ਸੱਚ { ਰੱਖ a = &ਬਦਲ *r; *a = 41; }
                *r = *r + 1;
                ਵਾਪਸ *r;
            }",
        );
        // Shared children of an exclusive parent coexist; shared
        // parent + shared children coexist with parent reads.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 21;
                ਰੱਖ r = &ਬਦਲ x;
                ਰੱਖ a = &*r;
                ਰੱਖ b = &*r;
                ਵਾਪਸ *a + *b;
            }",
        );
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 21;
                ਰੱਖ r = &x;
                ਰੱਖ a = &*r;
                ਵਾਪਸ *a + *r;
            }",
        );
        // Nested reborrow, child moved to a new holder, and a
        // reborrow of caller storage returned.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 42;
                ਰੱਖ r = &ਬਦਲ x;
                ਰੱਖ a = &ਬਦਲ *r;
                ਰੱਖ b = &ਬਦਲ *a;
                ਵਾਪਸ *b;
            }",
        );
        valid("ਕੰਮ f(r: &ਬਦਲ ਪੂਰਨ੩੨) -> &ਬਦਲ ਪੂਰਨ੩੨ { ਵਾਪਸ &ਬਦਲ *r; }");
        // Parent use while an exclusive child lives: read, write,
        // move into a call, and a second conflicting child.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ a = &ਬਦਲ *r; ਰੱਖ y = *r; }",
            "active reborrow",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ a = &*r; *r = 2; }",
            "active reborrow",
        );
        reject(
            "ਕੰਮ ਲਵੋ(a: &ਬਦਲ ਪੂਰਨ੩੨) {}
             ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ a = &*r; ਲਵੋ(r); }",
            "active reborrow",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ a = &*r; ਰੱਖ b = &ਬਦਲ *r; }",
            "conflicts with an active reborrow",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ a = &ਬਦਲ *r; ਰੱਖ b = &*r; }",
            "conflicts with an active reborrow",
        );
        // A shared reference cannot grant exclusive access; a
        // plain value cannot be reborrowed; self-assignment of a
        // reborrow is rejected (bind a child name instead).
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &x; ਰੱਖ a = &ਬਦਲ *r; }",
            "shared reference cannot grant exclusive",
        );
        reject("ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ a = &*x; }", "needs a reference");
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਬਦਲ r = &ਬਦਲ x; r = &ਬਦਲ *r; }",
            "bind the child to a new name",
        );
        // Reborrow over a local owner still cannot be returned,
        // and conflicting temporary reborrows in one call reject.
        reject(
            "ਕੰਮ f() -> &ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r = &x; ਵਾਪਸ &*r; }",
            "local",
        );
        reject(
            "ਕੰਮ ਦੋ(a: &ਬਦਲ ਪੂਰਨ੩੨, b: &ਬਦਲ ਪੂਰਨ੩੨) {}
             ਕੰਮ f(r: &ਬਦਲ ਪੂਰਨ੩੨) { ਦੋ(&ਬਦਲ *r, &ਬਦਲ *r); }",
            "conflicting borrowed arguments",
        );
        // Owner stays protected while a child lives.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &ਬਦਲ x; ਰੱਖ a = &*r; ਰੱਖ y = x; }",
            "conflicts",
        );
    }

    #[test]
    fn v04_allocation_failure_explicit() {
        // v0.4-17: failure is the ਕੁਝਨਹੀਂ variant, handled by
        // exhaustive ਮਿਲਾਨ; alias ਥਾਂਵੰਡ same canonical meaning.
        valid(
            "ਕੰਮ f(n: ਕੁਦਰਤੀਆਕਾਰ) -> ਪੂਰਨ੩੨ {
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n);
                 ਮਿਲਾਨ r {
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { *p = 42; ਯਾਦਛੱਡੋ(p); } ਵਾਪਸ 42; }
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; }
                 }
             }",
        );
        valid("ਕੰਮ f() -> ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> { ਵਾਪਸ ਥਾਂਵੰਡ(16); }");
        // No context: never guessed, failure cannot be ignored.
        reject("ਕੰਮ f() { ਰੱਖ r = ਯਾਦਵੰਡ(16); }", "never guessed");
        reject("ਕੰਮ f() { ਰੱਖ r: ਪੂਰਨ੩੨ = ਯਾਦਵੰਡ(16); }", "never guessed");
        // Signed size rejected; free needs unsafe + exact pointer.
        reject(
            "ਕੰਮ f(n: ਪੂਰਨ੬੪) -> ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> { ਵਾਪਸ ਯਾਦਵੰਡ(n); }",
            "type mismatch",
        );
        reject("ਕੰਮ f(p: *ਬਦਲ ਕੁਦਰਤੀ੮) { ਯਾਦਛੱਡੋ(p); }", "outside unsafe");
        reject(
            "ਕੰਮ f(p: *ਕੁਦਰਤੀ੮) { ਅਸੁਰੱਖਿਅਤ { ਯਾਦਛੱਡੋ(p); } }",
            "type mismatch",
        );
    }

    #[test]
    fn v06_register_operand_diagnosed() {
        // v0.6-04: valid GPR read inside unsafe; invalid operands
        // diagnosed statically, never guessed or lowered.
        valid("ਕੰਮ f() -> ਕੁਦਰਤੀ੬੪ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਰਜਿਸਟਰਪੜ੍ਹੋ(\"rsp\"); } }");
        valid("ਕੰਮ f() -> ਕੁਦਰਤੀ੬੪ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਰਜਿਸਟਰਪੜ੍ਹ(\"r15\"); } }");
        reject(
            "ਕੰਮ f() -> ਕੁਦਰਤੀ੬੪ { ਵਾਪਸ ਰਜਿਸਟਰਪੜ੍ਹੋ(\"rsp\"); }",
            "outside unsafe",
        );
        for bad in ["eax", "xmm0", "cr0", "rip", "zz"] {
            reject(
                &format!("ਕੰਮ f() -> ਕੁਦਰਤੀ੬੪ {{ ਅਸੁਰੱਖਿਅਤ {{ ਵਾਪਸ ਰਜਿਸਟਰਪੜ੍ਹੋ(\"{bad}\"); }} }}"),
                "invalid register operand",
            );
        }
        reject(
            "ਕੰਮ f(r: ਲਿਖਤ) -> ਕੁਦਰਤੀ੬੪ { ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਰਜਿਸਟਰਪੜ੍ਹੋ(r); } }",
            "static text literal",
        );
    }

    #[test]
    fn explicit_entry_signature() {
        let functions = parse(
            "ਕੰਮ a() {} ਕੰਮ b() -> ਪੂਰਨ32 { ਵਾਪਸ 0; }
                               ਕੰਮ c(x: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ x; }",
        )
        .unwrap();
        check(&functions).unwrap();
        assert_eq!(entry_index(&functions, "b"), Ok(1));
        for name in ["a", "c", "missing"] {
            assert!(entry_index(&functions, name).is_err());
        }
    }

    #[test]
    fn v0419_threaded_storage_is_atomic_only() {
        // Spawn + atomic storage access is safe code, no
        // ਅਸੁਰੱਖਿਅਤ and no --single-core promise needed.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1];
             ਕੰਮ w() { ਪਰਮਾਣੂਵਧਾਓ(a[0], 1, ਕ੍ਰਮਬੱਧ); }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
                 ਰੱਖ h = ਧਾਗਾਚਲਾਓ(w);
                 ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; }
                 ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(a[0], ਗ੍ਰਹਿਣ);
             }",
        );
        // Plain read/write in a threaded module is the
        // conflicting unsynchronized access v0.4-19 prohibits,
        // in the worker and in the spawning function alike.
        reject(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1];
             ਕੰਮ w() { a[0] = 1; }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(w); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
            "unsynchronized storage access",
        );
        reject(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1];
             ਕੰਮ w() { ਪਰਮਾਣੂਵਧਾਓ(a[0], 1, ਕ੍ਰਮਬੱਧ); }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(w); ਵਾਪਸ a[0]; }",
            "unsynchronized storage access",
        );
        // Volatile is not synchronization.
        reject(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1];
             ਕੰਮ w() { ਅਸਥਿਰਲਿਖੋ(a[0], 1); }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(w); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
            "unsynchronized",
        );
        // Spawn target shape is exact, never guessed.
        reject(
            "ਕੰਮ w(x: ਪੂਰਨ੩੨) { }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(w); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
            "no parameters",
        );
        reject(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਧਾਗਾਚਲਾਓ(ਅਣਜਾਣ); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
            "unknown function",
        );
        reject(
            "ਕੰਮ w() { }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 42; ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(x); }",
            "type mismatch",
        );
        // Fetch-add on a raw pointer still needs ਅਸੁਰੱਖਿਅਤ and
        // an exclusive pointer; every named order is valid.
        valid(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
                 ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਵਧਾਓ(p, 1, ਰਿਹਾਈ); }
             }",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਰਮਾਣੂਵਧਾਓ(p, 1, ਕ੍ਰਮਬੱਧ); }",
            "outside unsafe",
        );
        reject(
            "ਕੰਮ f(p: *ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
                 ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ ਪਰਮਾਣੂਵਧਾਓ(p, 1, ਕ੍ਰਮਬੱਧ); }
             }",
            "mutation through shared pointer",
        );
    }

    #[test]
    fn v01222_owned_capture_spawn() {
        // One owned ਪੂਰਨ੩੨ capture by value; alias same.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; \
             ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਪਰਮਾਣੂਵਧਾਓ(a[0], v, ਕ੍ਰਮਬੱਧ); } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, x); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ(w, 50); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h2); }",
        );
        // Capture shape is exact, never guessed: text view,
        // bool and reference captures do not cross threads.
        for (bad, needle) in [
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, \"x\"); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, ਸੱਚ); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r: &ਪੂਰਨ੩੨ = &x; ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, r); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            // Worker shape: text/ref/two params, wrong result,
            // no params (that is plain ਧਾਗਾਚਲਾਓ) all reject.
            (
                "ਕੰਮ w(v: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "only one owned ਪੂਰਨ੩੨ capture",
            ),
            (
                "ਕੰਮ w(v: &ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "only one owned ਪੂਰਨ੩੨ capture",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "only one owned ਪੂਰਨ੩੨ capture",
            ),
            (
                "ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "only one owned ਪੂਰਨ੩੨ capture",
            ),
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) -> ਲਿਖਤ { ਵਾਪਸ \"x\"; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "only one owned ਪੂਰਨ੩੨ capture",
            ),
            // Bare name only, known, arity exact.
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(ਅਣਜਾਣ, 1); ਵਾਪਸ 42; }",
                "unknown function",
            ),
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "bare function name",
            ),
            // Interrupt handler cannot be value-spawned, and
            // value spawn is banned inside interrupt context.
            // The handler itself must keep the () signature:
            // a parameterised handler is rejected earlier, in
            // check_module, before the spawn target is seen.
            (
                "ਰੁਕਾਵਟ ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "cannot be spawned",
            ),
            (
                "ਰੁਕਾਵਟ ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "must have signature",
            ),
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); }",
                "thread spawn",
            ),
            // Mixing with partition spawn would break the
            // masked-partition disjointness proof.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            // Plain storage in a value-spawned module is still
            // unsynchronized access (atomic-only rule applies).
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; ਕੰਮ w(v: ਪੂਰਨ੩੨) { a[0] = v; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "unsynchronized storage access",
            ),
        ] {
            reject(bad, needle);
        }
        // A user function with the builtin's name wins.
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸੌਂਪਚਲਾਓ(42); }",
        );
    }

    #[test]
    fn v01227_pair_capture_spawn() {
        // Two owned ਪੂਰਨ੩੨ captures by value; alias same,
        // ਖਾਲੀ and ਪੂਰਨ੩੨ worker results both allowed, and
        // directly calling the worker is an ordinary call.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 2]; \
             ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) { \
             ਪਰਮਾਣੂਵਧਾਓ(a[0], x, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(a[1], y, ਕ੍ਰਮਬੱਧ); } \
             ਕੰਮ r(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 50, x); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੨(r, 20, 22); \
             ਜੇ r(1, 2) != 3 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 2; } ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h2); }",
        );
        // Each capture shape is exact, never guessed: text,
        // bool and reference in either position reject.
        for (bad, needle) in [
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, \"x\", 1); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, \"x\"); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, ਸੱਚ, 1); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, ਸੱਚ); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r: &ਪੂਰਨ੩੨ = &x; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, r); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            // Worker shape: 0/1/3 params, text/ref second
            // param, wrong result all reject; the
            // one-capture spelling keeps rejecting a
            // two-parameter worker (v0.12-22 exact).
            (
                "ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: &ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਲਿਖਤ { ਵਾਪਸ \"x\"; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1, 2); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            // Bare name only, known, arity exact both ways.
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(ਅਣਜਾਣ, 1, 2); ਵਾਪਸ 42; }",
                "unknown function",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "bare function name",
            ),
            // Interrupt handler cannot be pair-spawned, and
            // pair spawn is banned inside interrupt context,
            // directly and through a helper (transitive).
            (
                "ਰੁਕਾਵਟ ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "cannot be spawned",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); }",
                "thread spawn",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮਦਦ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); } \
                 ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(); }",
                "thread spawn",
            ),
            // Mixing with partition spawn would break the
            // masked-partition disjointness proof, in either
            // order.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            // Plain storage in a pair-spawned module is still
            // unsynchronized access (atomic-only rule).
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) { a[0] = x + y; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "unsynchronized storage access",
            ),
        ] {
            reject(bad, needle);
        }
        // A user function with the builtin's name wins, per
        // spelling: defining ਸੌਂਪਚਲਾਓ੨ shadows only itself,
        // and defining ਸੌਂਪਚਲਾਓ leaves the pair builtin (and
        // its partition-mixing rejection) live.
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ੨(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਸੌਂਪਚਲਾਓ੨(42); }",
        );
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ ਸੌਂਪਚਲਾਓ(42); }",
        );
        reject(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
             ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
            "both partition-spawned",
        );
    }

    #[test]
    fn v01232_box_capture_spawn() {
        // Three/four owned ਪੂਰਨ੩੨ captures by value,
        // heap-boxed; aliases same, ਖਾਲੀ and ਪੂਰਨ੩੨
        // worker results both allowed, direct call is
        // an ordinary call.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 4]; \
             ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨) { \
             ਪਰਮਾਣੂਵਧਾਓ(a[0], x, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(a[1], y, ਕ੍ਰਮਬੱਧ); \
             ਪਰਮਾਣੂਵਧਾਓ(a[2], z, ਕ੍ਰਮਬੱਧ); } \
             ਕੰਮ r(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, t: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y + z + t; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 50, x, 1); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੪(r, 20, 22, 0, 0); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓ੪(r, 1, 2, 3, 4); \
             ਜੇ r(1, 2, 3, 4) != 10 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 2; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 3; } ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        );
        for (bad, needle) in [
            // Capture shape exact in every position:
            // text/bool/ref/droppable reject, never boxed.
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, \"x\", 1, 2); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, ਸੱਚ, 2); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r: &ਪੂਰਨ੩੨ = &x; ਰੱਖ h = ਮੁੱਲਚਲਾਓ੩(w, 1, 2, r); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, \"x\"); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓ੪(w, ਸੱਚ, 2, 3, 4); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
                 ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਸਾਧਨ { ਮੁੱਲ: 3 }; \
                 ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, s); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            // Worker shape: wrong param count either way,
            // text/ref param, wrong result; narrower
            // spellings keep rejecting wider workers.
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "exactly three owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "exactly three owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "exactly three owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); ਵਾਪਸ 42; }",
                "exactly four owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: &ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); ਵਾਪਸ 42; }",
                "exactly four owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) -> ਲਿਖਤ { ਵਾਪਸ \"x\"; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "exactly three owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); ਵਾਪਸ 42; }",
                "exactly two owned ਪੂਰਨ੩੨ captures",
            ),
            // Bare name only, known, arity exact both ways.
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(ਅਣਜਾਣ, 1, 2, 3); ਵਾਪਸ 42; }",
                "unknown function",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3, 4); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "bare function name",
            ),
            // Interrupt target, and banned in interrupt
            // context directly and transitively (the box
            // allocation must never run in a handler).
            (
                "ਰੁਕਾਵਟ ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "cannot be spawned",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); }",
                "thread spawn",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮਦਦ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); } \
                 ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(); }",
                "thread spawn",
            ),
            // Partition mixing, either order, either width.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            // Plain storage in a box-spawned module is
            // still unsynchronized (atomic-only rule).
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨) { a[0] = x + y + z; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "unsynchronized storage access",
            ),
        ] {
            reject(bad, needle);
        }
        // Namesake wins per spelling: defining ਸੌਂਪਚਲਾਓ੩
        // shadows only itself; ਸੌਂਪਚਲਾਓ੪ stays builtin,
        // and defining ਸੌਂਪਚਲਾਓ leaves the box-spawn
        // partition-mixing rejection live.
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ੩(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ ਸੌਂਪਚਲਾਓ੩(42); }",
        );
        reject(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
             ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); ਵਾਪਸ 42; }",
            "both partition-spawned",
        );
    }

    #[test]
    fn v01246_box5_capture_spawn() {
        // Five/six owned ਪੂਰਨ੩੨ captures by value,
        // heap-boxed like v0.12-32; aliases same, ਖਾਲੀ
        // and ਪੂਰਨ੩੨ worker results both allowed,
        // direct call is an ordinary call.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 5]; \
             ਕੰਮ w(p: ਪੂਰਨ੩੨, q: ਪੂਰਨ੩੨, r: ਪੂਰਨ੩੨, s: ਪੂਰਨ੩੨, t: ਪੂਰਨ੩੨) { \
             ਪਰਮਾਣੂਵਧਾਓ(a[0], p, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(a[1], q, ਕ੍ਰਮਬੱਧ); \
             ਪਰਮਾਣੂਵਧਾਓ(a[2], r, ਕ੍ਰਮਬੱਧ); ਪਰਮਾਣੂਵਧਾਓ(a[3], s, ਕ੍ਰਮਬੱਧ); \
             ਪਰਮਾਣੂਵਧਾਓ(a[4], t, ਕ੍ਰਮਬੱਧ); } \
             ਕੰਮ r(p: ਪੂਰਨ੩੨, q: ਪੂਰਨ੩੨, r: ਪੂਰਨ੩੨, s: ਪੂਰਨ੩੨, t: ਪੂਰਨ੩੨, u: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p + q + r + s + t + u; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 50, x, 1, 2, 3); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੬(r, 20, 22, 0, 0, 0, 0); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓ੬(r, 1, 2, 3, 4, 5, 6); \
             ਜੇ r(1, 2, 3, 4, 5, 6) != 21 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 2; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 3; } ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        );
        for (bad, needle) in [
            // Capture shape exact in every position,
            // last positions included: text/bool/ref/
            // droppable reject, never boxed.
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, \"x\", 1, 2, 3, 4); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, ਸੱਚ); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r: &ਪੂਰਨ੩੨ = &x; ਰੱਖ h = ਮੁੱਲਚਲਾਓ੫(w, 1, 2, 3, r, 5); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, \"x\"); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓ੬(w, ਸੱਚ, 2, 3, 4, 5, 6); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            (
                "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
                 ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਸਾਧਨ { ਮੁੱਲ: 3 }; \
                 ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, s); ਵਾਪਸ 42; }",
                "owned ਪੂਰਨ੩੨",
            ),
            // Worker shape: wrong param count either way,
            // text/ref param in the last position, wrong
            // result; narrower spellings keep rejecting
            // wider workers (੪ rejects five-param, ੫
            // rejects six-param).
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "exactly five owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "exactly five owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "exactly five owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42; }",
                "exactly six owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: &ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42; }",
                "exactly six owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) -> ਲਿਖਤ { ਵਾਪਸ \"x\"; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42; }",
                "exactly six owned ਪੂਰਨ੩੨ captures",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); ਵਾਪਸ 42; }",
                "exactly four owned ਪੂਰਨ੩੨ captures",
            ),
            // Bare name only, known, arity exact both
            // ways both widths; seven captures have no
            // spelling and stay rejected as unknown.
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(ਅਣਜਾਣ, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "unknown function",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6, 7); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੭(w, 1, 2, 3, 4, 5, 6, 7); ਵਾਪਸ 42; }",
                "never guessed",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "bare function name",
            ),
            // Interrupt target, and banned in interrupt
            // context directly and transitively (the box
            // allocation must never run in a handler).
            (
                "ਰੁਕਾਵਟ ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "cannot be spawned",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) {} ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); }",
                "thread spawn",
            ),
            (
                "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} ਕੰਮ ਮਦਦ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); } \
                 ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(); }",
                "thread spawn",
            ),
            // Partition mixing, either order, either width.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            // Plain storage in a box5-spawned module is
            // still unsynchronized (atomic-only rule).
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; ਕੰਮ w(p: ਪੂਰਨ੩੨, q: ਪੂਰਨ੩੨, r: ਪੂਰਨ੩੨, s: ਪੂਰਨ੩੨, t: ਪੂਰਨ੩੨) { a[0] = p + q + r + s + t; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 1, 2, 3, 4, 5); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "unsynchronized storage access",
            ),
        ] {
            reject(bad, needle);
        }
        // Namesake wins per spelling: defining
        // ਸੌਂਪਚਲਾਓ੫ shadows only itself; ਸੌਂਪਚਲਾਓ੬
        // stays builtin, and defining ਸੌਂਪਚਲਾਓ leaves
        // the box5-spawn partition-mixing rejection
        // live.
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ੫(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ ਸੌਂਪਚਲਾਓ੫(42); }",
        );
        reject(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
             ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓ੬(w, 1, 2, 3, 4, 5, 6); ਵਾਪਸ 42; }",
            "both partition-spawned",
        );
    }

    #[test]
    fn v01237_text_capture_spawn() {
        // One owned ਲਿਖਤ capture copied to the thread;
        // alias same, ਖਾਲੀ and ਪੂਰਨ੩੨ worker results both
        // allowed, direct call is an ordinary call, and a
        // helper that only reads the view (atomics copy
        // scalar data out) is fine transitively.
        valid(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 2]; \
             ਕੰਮ ਮਦਦ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s); } \
             ਕੰਮ w(s: ਲਿਖਤ) { ਪਰਮਾਣੂਵਧਾਓ(a[0], ਮਦਦ(s), ਕ੍ਰਮਬੱਧ); } \
             ਕੰਮ r(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅੱਖਰਗਿਣਤੀ(s); } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ t: ਲਿਖਤ = \"ਨਿਰਮਲ\"; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, t); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓਲਿਖਤ(r, \"\"); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓਲਿਖਤ(r, ਟੁਕੜਾ(t, 0, 3)); \
             ਜੇ r(\"ਅ\") != 1 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 2; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 3; } ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        );
        for (bad, needle) in [
            // Capture shape exact: i32/bool/ref/droppable
            // reject, never boxed as text.
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, 1); ਵਾਪਸ 42; }",
                "owned ਲਿਖਤ",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, ਸੱਚ); ਵਾਪਸ 42; }",
                "owned ਲਿਖਤ",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; ਰੱਖ r: &ਪੂਰਨ੩੨ = &x; ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, r); ਵਾਪਸ 42; }",
                "owned ਲਿਖਤ",
            ),
            (
                "ਬਣਤਰ ਸਾਧਨ { ਮੁੱਲ: ਪੂਰਨ੩੨ } ਸਫਾਈ ਕੰਮ ਸਾਧਨ(ਆਪ: ਸਾਧਨ) {} \
                 ਕੰਮ w(s: ਲਿਖਤ) {} \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = ਸਾਧਨ { ਮੁੱਲ: 3 }; \
                 ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, s); ਵਾਪਸ 42; }",
                "owned ਲਿਖਤ",
            ),
            // Worker shape: exactly one ਲਿਖਤ parameter,
            // ਖਾਲੀ/ਪੂਰਨ੩੨ result (a ਲਿਖਤ result could
            // return the view itself past the free).
            (
                "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "exactly one owned ਲਿਖਤ capture",
            ),
            (
                "ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "exactly one owned ਲਿਖਤ capture",
            ),
            (
                "ਕੰਮ w(a: ਲਿਖਤ, b: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "exactly one owned ਲਿਖਤ capture",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ s; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "exactly one owned ਲਿਖਤ capture",
            ),
            (
                "ਕੰਮ w(s: &ਪੂਰਨ੩੨) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "exactly one owned ਲਿਖਤ capture",
            ),
            // The i32 forms keep rejecting a text worker.
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); ਵਾਪਸ 42; }",
                "only one owned ਪੂਰਨ੩੨ capture",
            ),
            // Bare name only, known, arity exact both ways.
            (
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(ਅਣਜਾਣ, \"x\"); ਵਾਪਸ 42; }",
                "unknown function",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\", \"y\"); ਵਾਪਸ 42; }",
                "wrong argument count",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ w = 1; ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "bare function name",
            ),
            // Escape: storage write in the worker, in a
            // transitive helper, and in a destructor the
            // worker triggers; dereference write; extern
            // and indirect callees whose bodies could
            // retain the view.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਲਿਖਤ; 1]; ਕੰਮ w(s: ਲਿਖਤ) { a[0] = s; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਲਿਖਤ; 1]; ਕੰਮ ਮਦਦ(s: ਲਿਖਤ) { a[0] = s; } \
                 ਕੰਮ w(s: ਲਿਖਤ) { ਮਦਦ(s); } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਲਿਖਤ; 1]; ਬਣਤਰ ਰੱਖਕ { s: ਲਿਖਤ } \
                 ਸਫਾਈ ਕੰਮ ਰੱਖਕ(ਆਪ: ਰੱਖਕ) { a[0] = ਆਪ.s; } \
                 ਕੰਮ w(s: ਲਿਖਤ) { ਰੱਖ k = ਰੱਖਕ { s: s }; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            (
                "ਕੰਮ ਮਦਦ(p: &ਬਦਲ ਪੂਰਨ੩੨, s: ਲਿਖਤ) { *p = ਲੰਬਾਈ(s); } \
                 ਕੰਮ w(s: ਲਿਖਤ) { ਬਦਲ x = 0; ਮਦਦ(&ਬਦਲ x, s); } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            (
                "ਬਾਹਰੀ ਕੰਮ ਰੱਖੋ(s: ਲਿਖਤ); \
                 ਕੰਮ w(s: ਲਿਖਤ) { ਰੱਖੋ(s); } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            (
                "ਕੰਮ ਮਦਦ(f: ਕੰਮਪਤਾ(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(ਲੰਬਾਈ(s)); } \
                 ਕੰਮ ਦੁੱਗਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 2; } \
                 ਕੰਮ w(s: ਲਿਖਤ) { ਰੱਖ y = ਮਦਦ(ਦੁੱਗਣਾ, s); } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            // Interrupt target, and banned in interrupt
            // context directly and transitively (the box
            // allocation must never run in a handler).
            (
                "ਰੁਕਾਵਟ ਕੰਮ w() {} ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "cannot be spawned",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); }",
                "thread spawn",
            ),
            (
                "ਕੰਮ w(s: ਲਿਖਤ) {} ਕੰਮ ਮਦਦ() { ਰੱਖ h = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, \"x\"); } \
                 ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਮਦਦ(); }",
                "thread spawn",
            ),
            // Partition mixing, either order: the
            // module-level mixing check runs before the
            // per-call worker-shape check, so text-spawning
            // a partition worker (itself shape-invalid for
            // the text form) surfaces as the mixing error,
            // exactly as for the i32 value-spawn forms.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(v: ਪੂਰਨ੩੨) { ਟਾਇਲ[(v << 2) + (0 & 3)] = 1; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਰੱਖ b = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਟਾਇਲ: [ਪੂਰਨ੩੨; 16]; \
                 ਕੰਮ w(s: ਲਿਖਤ) {} \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ b = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਰੱਖ a = ਵੰਡਚਲਾਓ(w, 0); ਵਾਪਸ 42; }",
                "both partition-spawned",
            ),
            // Plain storage in a text-spawned module: a
            // storage write in the worker is caught first
            // by the no-escape pre-scan (any storage write,
            // scalar included, could retain the view), so
            // it surfaces as an escape; a plain storage
            // read, which cannot retain the view, still
            // hits the atomic-only unsynchronized rule.
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; ਕੰਮ w(s: ਲਿਖਤ) { a[0] = ਲੰਬਾਈ(s); } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "must not escape",
            ),
            (
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 1]; ਕੰਮ w(s: ਲਿਖਤ) { ਰੱਖ y = a[0] + ਲੰਬਾਈ(s); } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
                "unsynchronized storage access",
            ),
        ] {
            reject(bad, needle);
        }
        // Namesake wins per spelling: defining
        // ਸੌਂਪਚਲਾਓਲਿਖਤ shadows only itself; the i32
        // box form stays builtin, and defining
        // ਸੌਂਪਚਲਾਓ leaves the text form live.
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓਲਿਖਤ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 1, 2, 3); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ ਸੌਂਪਚਲਾਓਲਿਖਤ(42); }",
        );
        valid(
            "ਕੰਮ ਸੌਂਪਚਲਾਓ(v: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ v; } \
             ਕੰਮ w(s: ਲਿਖਤ) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, \"x\"); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } ਵਾਪਸ ਸੌਂਪਚਲਾਓ(42); }",
        );
    }

    #[test]
    fn v06_dma_buffer_ownership_transfer() {
        // v0.6-19: transfer, completion, then CPU reuse is fine.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 41;
                ਰੱਖ r = &ਬਦਲ x;
                ਰੱਖ t: ਡੀਐਮਏ<ਪੂਰਨ੩੨> = ਡੀਐਮਏਸੌਂਪੋ(r);
                ਜੇ ਸੱਚ { ਰੱਖ back = ਡੀਐਮਏਮੁਕੰਮਲ(t); *back = *back + 1; }
                ਵਾਪਸ x;
            }",
        );
        // Dialect aliases resolve to the same canonical meaning.
        valid(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 42;
                ਰੱਖ t: ਯੰਤਰਬਫਰ<ਪੂਰਨ੩੨> = ਯੰਤਰਸੌਂਪੋ(&ਬਦਲ x);
                ਰੱਖ back = ਯੰਤਰਮੁਕੰਮਲ(t);
                ਵਾਪਸ *back;
            }",
        );
        // CPU reuse while transferred to the device is rejected:
        // owner read, owner assign, and re-borrow all conflict.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); ਰੱਖ y = x; }",
            "conflicts",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); x = 2; }",
            "while it is borrowed",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); ਰੱਖ r = &x; }",
            "conflicts with an active exclusive borrow",
        );
        // The token is move-only and cannot be dereferenced.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x);
                       ਰੱਖ a = ਡੀਐਮਏਮੁਕੰਮਲ(t); ਰੱਖ b = ਡੀਐਮਏਮੁਕੰਮਲ(t); }",
            "moved value",
        );
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); ਰੱਖ y = *t; }",
            "reference or raw pointer",
        );
        // Shared references and raw pointers prove no ownership.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = &x; ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(r); }",
            "exclusive reference",
        );
        reject(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) { ਰੱਖ t = ਡੀਐਮਏਸੌਂਪੋ(p); }",
            "exclusive reference",
        );
        // Completion needs a token; a local token cannot escape.
        reject(
            "ਕੰਮ f() { ਬਦਲ x = 1; ਰੱਖ r = ਡੀਐਮਏਮੁਕੰਮਲ(x); }",
            "ਡੀਐਮਏ<T> token",
        );
        reject(
            "ਕੰਮ f() -> ਡੀਐਮਏ<ਪੂਰਨ੩੨> { ਬਦਲ x = 1; ਵਾਪਸ ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ x); }",
            "local",
        );
    }

    #[test]
    fn v01239_closure_slice1() {
        // One explicit ਪੂਰਨ੩੨/ਲਿਖਤ capture by value, stored
        // in a ਬੰਦਕੰਮ local/parameter, called indirectly;
        // pair construction with a named worker; copy and
        // reassignment of the pair value.
        valid(
            "ਕੰਮ ਲਾਗੂ(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ c(y); } \
             ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; \
             ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; \
             x = 100; ਰੱਖ d = c; c = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); \
             ਰੱਖ s = \"ਪੰਜਾਬੀ\"; \
             ਰੱਖ e: ਬੰਦਕੰਮ<ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + y; }; \
             ਜੇ d(2) != 22 { ਵਾਪਸ 1; } ਜੇ e(24) != 42 { ਵਾਪਸ 2; } \
             ਵਾਪਸ ਲਾਗੂ(c, 22); }",
        );
        // Zero call params, unit result, nested literal,
        // five scalar params.
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 40; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>() -> ਖਾਲੀ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] () { }; c(); \
             ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = \
             ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + a + b + e + f + g; }; \
             ਵਾਪਸ d(1, 1, 0, 0, 0); }",
        );
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { \
             ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [y: ਪੂਰਨ੩੨] (z: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y + z; }; \
             ਵਾਪਸ x + d(0); }; ਵਾਪਸ c(22); }",
        );
        for (bad, needle) in [
            // No context: never guessed.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ 42; }", "never guessed"),
            // Implicit capture: outer local unknown in body.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y + z; }; ਵਾਪਸ c(22); }", "unknown"),
            // Unknown capture source.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(42); }", "unknown"),
            // Capture type mismatch with the source local.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = ਸੱਚ; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(42); }", "type"),
            // Capture parameter is immutable inside the body.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { x = y; ਵਾਪਸ x; }; ਵਾਪਸ c(22); }", "immutable"),
            // Escape: result type, extern, struct field,
            // enum payload, storage element.
            ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c; }", "escape"),
            ("ਬਾਹਰੀ ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "extern/C closure"),
            ("ਬਣਤਰ A { c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "unsupported type"),
            ("ਚੋਣ A { ਕੁਝ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "unsupported payload"),
            // Worker shape / unknown / shadow / interrupt.
            ("ਕੰਮ w(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22); }", "does not match"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਅਣਜਾਣ, 20); ਵਾਪਸ c(22); }", "unknown closure worker"),
            ("ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ w = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22); }", "shadowed"),
            // Call arity/type, equality, arithmetic, field,
            // borrow, sizeof.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(1, 2); }", "argument"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(ਸੱਚ); }", "type"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਜੇ c == c { ਵਾਪਸ 42; } ਵਾਪਸ 0; }", "cannot be compared"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c + 1; }", "type"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c.ਖੇਤਰ; }", "type"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਰੱਖ r = &c; ਵਾਪਸ c(22); }", "type"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਆਕਾਰ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨); }", "no defined layout"),
            // Indirect call inside an interrupt handler.
            ("ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਰੱਖ z = c(22); } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "interrupt"),
        ] {
            reject(bad, needle);
        }
    }

    #[test]
    fn v01242_closure_two_captures() {
        // Two by-value captures in every ਪੂਰਨ੩੨/ਲਿਖਤ
        // combination/order, literal and pair form, pass
        // as parameter, copy/reassign, zero call params,
        // four call params (captures + params = 6).
        valid(
            "ਕੰਮ ਲਾਗੂ(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ c(y); } \
             ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 2; \
             ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; \
             x = 100; z = 100; ਰੱਖ d = c; c = ਬੰਦਕੰਮ(ਜੋੜੋ, 20, 2); x = 20; z = 2; \
             ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਰੱਖ t = \"ਅ\"; \
             ਰੱਖ e: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + y; }; \
             ਰੱਖ f: ਬੰਦਕੰਮ<ਲਿਖਤ, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + z + y; }; \
             ਰੱਖ g: ਬੰਦਕੰਮ<ਲਿਖਤ, ਲਿਖਤ>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ, t: ਲਿਖਤ] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + ਲੰਬਾਈ(t); }; \
             ਰੱਖ h: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = \
             ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, i: ਪੂਰਨ੩੨, j: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b + i + j; }; \
             ਜੇ d(20) != 42 { ਵਾਪਸ 1; } ਜੇ e(24) != 42 { ਵਾਪਸ 2; } \
             ਜੇ f(22) != 42 { ਵਾਪਸ 3; } ਜੇ g() != 21 { ਵਾਪਸ 4; } \
             ਜੇ h(1, 1, 1, 1) != 4 { ਵਾਪਸ 5; } \
             ਵਾਪਸ ਲਾਗੂ(e, 24); }",
        );
        for (bad, needle) in [
            // Wrong capture count: literal vs annotation,
            // pair form one/three captures for a two type,
            // two captures for a one type.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c(21); }", "capture expression"),
            ("ਕੰਮ w(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20); ਵਾਪਸ c(22); }", "capture expression"),
            ("ਕੰਮ w(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20, 1, 1); ਵਾਪਸ c(21); }", "capture expression"),
            ("ਕੰਮ w(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20, 1); ਵਾਪਸ c(21); }", "capture expression"),
            // Wrong capture type/order: text where i32 is
            // declared and the swapped pair worker.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ s = \"ਅ\"; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; ਵਾਪਸ c(22); }", "does not match"),
            ("ਕੰਮ w(s: ਲਿਖਤ, x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, 20, \"ਅ\"); ਵਾਪਸ c(22); }", "does not match"),
            ("ਕੰਮ w(x: ਪੂਰਨ੩੨, s: ਲਿਖਤ, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(w, \"ਅ\", 20); ਵਾਪਸ c(22); }", "type"),
            // Assign to either capture inside the body;
            // implicit third local; unknown second capture.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { z = y; ਵਾਪਸ x + z; }; ਵਾਪਸ c(21); }", "immutable"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ q = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y + q; }; ਵਾਪਸ c(20); }", "unknown"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c(21); }", "unknown"),
            // Escape with a two-capture type: result,
            // extern, struct field, storage; equality,
            // borrow, sizeof, interrupt indirect call.
            ("ਕੰਮ f(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨) -> ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c; }", "escape"),
            ("ਬਾਹਰੀ ਕੰਮ f(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "extern/C closure"),
            ("ਬਣਤਰ A { c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "unsupported type"),
            ("ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨; 1]; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "storage"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਜੇ c == c { ਵਾਪਸ 42; } ਵਾਪਸ 0; }", "cannot be compared"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਰੱਖ r = &c; ਵਾਪਸ c(21); }", "type"),
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਆਕਾਰ(ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨); }", "no defined layout"),
            ("ਰੁਕਾਵਟ ਕੰਮ ਘੜੀ() { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਰੱਖ q = c(21); } ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "interrupt"),
            // Call arity: captures are not call arguments.
            ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; ਵਾਪਸ c(1, 2); }", "argument"),
        ] {
            let err = check_source(bad).unwrap_err();
            assert!(err.contains(needle), "assertion needle {needle:?} err {err}");
        }
    }
}
