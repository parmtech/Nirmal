#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""AArch64 backend codegen slice for NIR-CODE-04 (Android priority).

First codegen slice toward the blueprint's AArch64 Linux AAPCS64 /
freestanding little-endian target, shaped for Android `arm64-v8a`:
it compiles a small typed integer IR to real AArch64 machine code and
wraps it in an ELF64 `ET_DYN` shared object with no `DT_NEEDED`, the
exact container `mobile/android/apk_pack.py` places at
`lib/arm64-v8a/*.so`. A static `ET_EXEC` Linux form (raw `svc` exit)
is emitted from the same code for emulator runs when one is available.

This is a *codegen slice*, not the finished backend and not an Android
support claim:

* Proven here (see test_aarch64_codegen.py): every instruction
  encoding matches clang's integrated AArch64 assembler byte for byte;
  generated code semantics match a reference interpreter over the
  emitted instruction subset; ELF structure, exported symbols, SysV
  hash lookup and byte determinism.
* Not proven: execution on an emulator or physical ARM64/Android
  device (none on the build host), AAPCS64 differential against C,
  atomics/traps under an OS, signing/install. Those are NIR-CODE-04
  exit criteria and remain open.

Design mirrors the existing x86-64 native backend's model
(`compiler/native/x86-64.nirmal`): every value lives in a frame slot,
two scratch registers (x9/x10) carry operands, checked signed
division traps (`brk`) on a zero divisor instead of silently
producing the hardware result. AAPCS64: arguments x0-x7, result x0,
x29 frame pointer, x30 link register, 16-byte stack alignment.
All slots are 64-bit; i32 parameters are sign-extended on entry and
an i32 result is the low half of x0. Shift counts use the hardware
mod-64 masking. Signed-division overflow (INT64_MIN / -1) is not yet
trapped; it yields the hardware result and is listed as a gap.

The eventual home is a pure-Nirmal `compiler/native/aarch64.nirmal`
consuming emitter IR like the x86-64 backend; this slice pins the
encodings, ABI and container in testable form first, following the
`compiler/cross/` prototype precedent.
"""
import hashlib
import struct
import sys

MASK64 = (1 << 64) - 1
CONDS = {"eq": 0, "ne": 1, "cs": 2, "cc": 3, "mi": 4, "pl": 5,
         "vs": 6, "vc": 7, "hi": 8, "ls": 9, "ge": 10, "lt": 11,
         "gt": 12, "le": 13, "al": 14}
XZR, X29, X30, SP = 31, 29, 30, 31


def _reg(r):
    if not 0 <= r <= 31:
        raise ValueError(f"register out of range: {r}")
    return r


def _check(value, lo, hi, what):
    if not lo <= value <= hi:
        raise ValueError(f"{what} out of range: {value} not in [{lo},{hi}]")
    return value


# ---------------------------------------------------------- encoders
# Every encoder fails closed on out-of-range fields; nothing is
# silently truncated. Differential-tested against clang --target=
# aarch64-linux-gnu integrated assembler output.

def nop():
    return 0xD503201F


def ret(rn=X30):
    return 0xD65F0000 | (_reg(rn) << 5)


def svc(imm=0):
    return 0xD4000001 | (_check(imm, 0, 0xFFFF, "svc imm") << 5)


def brk(imm):
    return 0xD4200000 | (_check(imm, 0, 0xFFFF, "brk imm") << 5)


def mov_wide(rd, imm16, shift=0, kind="z", wide=True):
    base = {"z": 0xD2800000, "k": 0xF2800000, "n": 0x92800000}[kind]
    if not wide:
        base &= ~0x80000000
        _check(shift, 0, 16, "mov wide shift (32-bit)")
    _check(shift, 0, 48, "mov wide shift")
    if shift % 16:
        raise ValueError("mov wide shift must be a multiple of 16")
    return (base | ((shift // 16) << 21)
            | (_check(imm16, 0, 0xFFFF, "mov imm16") << 5) | _reg(rd))


def add_imm(rd, rn, imm, wide=True, subtract=False, set_flags=False):
    if imm < 0:
        imm, subtract = -imm, not subtract
    _check(imm, 0, 0xFFF << 12, "add/sub imm")
    if imm > 0xFFF:
        if imm & 0xFFF:
            raise ValueError("add/sub imm > 4095 must be 4096-aligned")
        imm12, sh = imm >> 12, 1
    else:
        imm12, sh = imm, 0
    base = 0x91000000
    if subtract:
        base |= 0x40000000
    if set_flags:
        base |= 0x20000000
    if not wide:
        base &= ~0x80000000
    return base | (sh << 22) | (imm12 << 10) | (_reg(rn) << 5) | _reg(rd)


def _reg3(base, rd, rn, rm, wide=True):
    if not wide:
        base &= ~0x80000000
    return base | (_reg(rm) << 16) | (_reg(rn) << 5) | _reg(rd)


def add_reg(rd, rn, rm, wide=True):
    return _reg3(0x8B000000, rd, rn, rm, wide)


def sub_reg(rd, rn, rm, wide=True, set_flags=False):
    return _reg3(0xEB000000 if set_flags else 0xCB000000, rd, rn, rm, wide)


def and_reg(rd, rn, rm, wide=True):
    return _reg3(0x8A000000, rd, rn, rm, wide)


def orr_reg(rd, rn, rm, wide=True):
    return _reg3(0xAA000000, rd, rn, rm, wide)


def eor_reg(rd, rn, rm, wide=True):
    return _reg3(0xCA000000, rd, rn, rm, wide)


def mov_reg(rd, rn, wide=True):
    return orr_reg(rd, XZR, rn, wide)


def mul(rd, rn, rm, wide=True):
    base = 0x9B007C00 if wide else 0x1B007C00
    return base | (_reg(rm) << 16) | (_reg(rn) << 5) | _reg(rd)


def msub(rd, rn, rm, ra, wide=True):
    base = 0x9B008000 if wide else 0x1B008000
    return (base | (_reg(rm) << 16) | (_reg(ra) << 10)
            | (_reg(rn) << 5) | _reg(rd))


def sdiv(rd, rn, rm, wide=True):
    base = 0x9AC00C00 if wide else 0x1AC00C00
    return base | (_reg(rm) << 16) | (_reg(rn) << 5) | _reg(rd)


def udiv(rd, rn, rm, wide=True):
    base = 0x9AC00800 if wide else 0x1AC00800
    return base | (_reg(rm) << 16) | (_reg(rn) << 5) | _reg(rd)


def shift_reg(rd, rn, rm, kind, wide=True):
    base = {"lsl": 0x9AC02000, "lsr": 0x9AC02400, "asr": 0x9AC02800}[kind]
    if not wide:
        base &= ~0x80000000
    return base | (_reg(rm) << 16) | (_reg(rn) << 5) | _reg(rd)


def sxtw(rd, rn):
    return 0x93407C00 | (_reg(rn) << 5) | _reg(rd)


def adrp(rd, page_offset):
    """adrp rd, page_offset (signed byte offset, page aligned)."""
    if page_offset % 0x1000:
        raise ValueError("adrp offset must be page-aligned")
    imm = _check(page_offset // 0x1000, -(1 << 20), (1 << 20) - 1,
                 "adrp range")
    immlo, immhi = imm & 3, (imm >> 2) & 0x7FFFF
    return 0x90000000 | (immlo << 29) | (immhi << 5) | _reg(rd)


def _scaled_shift(shift, wide):
    scale = 3 if wide else 2
    if shift not in (0, scale):
        raise ValueError(f"reg-offset shift must be 0 or {scale}: {shift}")
    return 1 if shift else 0


def ldr_reg(rd, rn, rm, wide=True, shift=0):
    """ldr rd, [rn, rm, lsl #shift]; shift is 0 or the access-size
    scale (2 for w, 3 for x), encoded in the single S bit."""
    s = _scaled_shift(shift, wide)
    base = 0xF8606800 if wide else 0xB8606800
    return (base | (_reg(rm) << 16) | (s << 12)
            | (_reg(rn) << 5) | _reg(rd))


def str_reg(rd, rn, rm, wide=True, shift=0):
    """str rd, [rn, rm, lsl #shift]."""
    s = _scaled_shift(shift, wide)
    base = 0xF8206800 if wide else 0xB8206800
    return (base | (_reg(rm) << 16) | (s << 12)
            | (_reg(rn) << 5) | _reg(rd))


def cset(rd, cond, wide=True):
    base = 0x9A9F07E0 if wide else 0x1A9F07E0
    return base | ((CONDS[cond] ^ 1) << 12) | _reg(rd)


def _branch(base, offset, bits):
    if offset % 4:
        raise ValueError("branch offset must be 4-aligned")
    words = offset // 4
    _check(words, -(1 << (bits - 1)), (1 << (bits - 1)) - 1, "branch range")
    return base | (words & ((1 << bits) - 1))


def b(offset):
    return _branch(0x14000000, offset, 26)


def bl(offset):
    return _branch(0x94000000, offset, 26)


def b_cond(cond, offset):
    if offset % 4:
        raise ValueError("branch offset must be 4-aligned")
    words = _check(offset // 4, -(1 << 18), (1 << 18) - 1, "b.cond range")
    return 0x54000000 | ((words & 0x7FFFF) << 5) | CONDS[cond]


def ldr(rd, rn, offset, wide=True):
    scale = 8 if wide else 4
    if offset % scale or offset < 0:
        raise ValueError("ldr unsigned offset must be scaled, >= 0")
    _check(offset // scale, 0, 0xFFF, "ldr offset")
    base = 0xF9400000 if wide else 0xB9400000
    return base | ((offset // scale) << 10) | (_reg(rn) << 5) | _reg(rd)


def str_(rd, rn, offset, wide=True):
    scale = 8 if wide else 4
    if offset % scale or offset < 0:
        raise ValueError("str unsigned offset must be scaled, >= 0")
    _check(offset // scale, 0, 0xFFF, "str offset")
    base = 0xF9000000 if wide else 0xB9000000
    return base | ((offset // scale) << 10) | (_reg(rn) << 5) | _reg(rd)


def _pair(base, rt, rt2, rn, offset):
    if offset % 8:
        raise ValueError("ldp/stp offset must be 8-aligned")
    imm7 = _check(offset // 8, -64, 63, "ldp/stp offset")
    return (base | ((imm7 & 0x7F) << 15) | (_reg(rt2) << 10)
            | (_reg(rn) << 5) | _reg(rt))


def stp_pre(rt, rt2, rn, offset):
    return _pair(0xA9800000, rt, rt2, rn, offset)


def ldp_post(rt, rt2, rn, offset):
    return _pair(0xA8C00000, rt, rt2, rn, offset)


def stp_off(rt, rt2, rn, offset):
    return _pair(0xA9000000, rt, rt2, rn, offset)


def ldp_off(rt, rt2, rn, offset):
    return _pair(0xA9400000, rt, rt2, rn, offset)


def load_const(rd, value):
    """Shortest movz/movn + movk sequence for a 64-bit constant."""
    value &= MASK64
    chunks = [(value >> s) & 0xFFFF for s in (0, 16, 32, 48)]
    nz = [i for i, c in enumerate(chunks) if c]
    inv = (~value) & MASK64
    ichunks = [(inv >> s) & 0xFFFF for s in (0, 16, 32, 48)]
    inz = [i for i, c in enumerate(ichunks) if c]
    if not inz:
        return [mov_wide(rd, 0, 0, "n")]
    if len(inz) < len(nz):
        first, rest = inz[0], inz[1:]
        words = [mov_wide(rd, ichunks[first], first * 16, "n")]
        words += [mov_wide(rd, ichunks[i], i * 16, "k") for i in rest]
        return words
    if not nz:
        return [mov_wide(rd, 0, 0, "z")]
    first, rest = nz[0], nz[1:]
    words = [mov_wide(rd, chunks[first], first * 16, "z")]
    words += [mov_wide(rd, chunks[i], i * 16, "k") for i in rest]
    return words


# ---------------------------------------------------------- codegen
# IR ops (tuples); locals are named slots, allocated on first write.
#   ("const", dst, imm)            ("param", dst, index)
#   ("bin", dst, op, a, b)        op: add sub mul sdiv srem udiv
#                                  and or xor shl shr_s shr_u
#   ("cmp", dst, cond, a, b)      dst = 0/1
#   ("copy", dst, a)
#   ("call", dst, func, [args])    <= 8 args, AAPCS64 x0-x7
#   ("label", name) ("goto", name) ("branch_if", cond, a, b, name)
#   ("ret", a) ("ret_const", imm)
#   ("sxtw", dst, a)               dst = sign-extend low 32 bits of a
#   ("gload", dst, global, index)  dst = global[index] (i32, sign-ext.)
#   ("gstore", global, index, src) global[index] = low 32 bits of src
# Function: {"name", "export", "params": ["i32"|"i64", ...],
#            "result": "i32"|"i64", "body": [ops]}
# Globals: {name: element_count} of zero-initialised i32 arrays in a
# separate RW (BSS) page after the code, addressed PC-relative with
# adrp+add, so the .so still needs no relocations and no DT_NEEDED.
# Index bounds are the source program's contract (as in mobile.nirmal,
# whose queue indices are range-checked before every access); the
# codegen does not insert bounds traps in this slice.

_BIN = {
    "add": add_reg, "sub": sub_reg, "mul": mul, "and": and_reg,
    "or": orr_reg, "xor": eor_reg,
    "shl": lambda d, n, m: shift_reg(d, n, m, "lsl"),
    "shr_u": lambda d, n, m: shift_reg(d, n, m, "lsr"),
    "shr_s": lambda d, n, m: shift_reg(d, n, m, "asr"),
}


class _Func:
    def __init__(self, spec):
        self.spec = spec
        self.words = []          # int, or ("fix", kind, label/func, cond)
        self.labels = {}
        self.slots = {}
        for op in spec["body"]:
            if op[0] in ("const", "param", "bin", "cmp", "copy", "call",
                         "sxtw", "gload"):
                if op[1] not in self.slots:
                    self.slots[op[1]] = len(self.slots)
        self.frame = (16 + 8 * len(self.slots) + 15) & ~15
        self.small_frame = self.frame <= 512

    def slot_off(self, name):
        if name not in self.slots:
            raise ValueError(f"undefined local {name!r} in {self.spec['name']}")
        return 16 + 8 * self.slots[name]

    def emit(self, word):
        self.words.append(word)

    def load(self, reg, name):
        self.emit(ldr(reg, X29, self.slot_off(name)))

    def store(self, reg, name):
        self.emit(str_(reg, X29, self.slot_off(name)))

    def prologue(self):
        if self.small_frame:
            self.emit(stp_pre(X29, X30, SP, -self.frame))
        else:
            self.emit(add_imm(SP, SP, self.frame, subtract=True))
            self.emit(stp_off(X29, X30, SP, 0))
        self.emit(add_imm(X29, SP, 0))          # mov x29, sp
        # store params immediately: an i32 sign-extension into x9 must
        # not be clobbered by the next parameter before its store.
        param_dsts = {}
        for op in self.spec["body"]:
            if op[0] == "param":
                param_dsts[op[2]] = op[1]
        for i, kind in enumerate(self.spec["params"]):
            if kind == "i32":
                self.emit(sxtw(9, i))
                reg = 9
            elif kind == "i64":
                reg = i
            else:
                raise ValueError(f"bad param kind {kind!r}")
            if i in param_dsts:
                self.store(reg, param_dsts[i])

    def epilogue_ret(self):
        if self.small_frame:
            self.emit(ldp_post(X29, X30, SP, self.frame))
        else:
            self.emit(ldp_off(X29, X30, SP, 0))
            self.emit(add_imm(SP, SP, self.frame))
        self.emit(ret())


def _compile_func(spec, func_names):
    f = _Func(spec)
    if len(spec["params"]) > 8:
        raise ValueError("more than 8 params: stack args not in this slice")
    f.prologue()
    for op in spec["body"]:
        tag = op[0]
        if tag == "const":
            for w in load_const(9, op[2]):
                f.emit(w)
            f.store(9, op[1])
        elif tag == "param":
            if not 0 <= op[2] < len(spec["params"]):
                raise ValueError(f"param index {op[2]} out of range")
            # already stored by the prologue
        elif tag == "copy":
            f.load(9, op[2]); f.store(9, op[1])
        elif tag == "bin":
            _, dst, kind, a, bname = op
            f.load(9, a); f.load(10, bname)
            if kind in _BIN:
                f.emit(_BIN[kind](9, 9, 10))
            elif kind in ("sdiv", "srem", "udiv"):
                # checked division: trap on zero divisor (brk #1)
                f.emit(sub_reg(XZR, 10, XZR, set_flags=True))  # cmp x10, xzr
                f.emit(("fix", "b_cond", f"__divok_{len(f.words)}", "ne"))
                f.emit(brk(1))
                f.labels[f"__divok_{len(f.words) - 2}"] = len(f.words)
                if kind == "sdiv":
                    f.emit(sdiv(9, 9, 10))
                elif kind == "udiv":
                    f.emit(udiv(9, 9, 10))
                else:  # srem: q = a/b; r = a - q*b
                    f.emit(sdiv(11, 9, 10))
                    f.emit(msub(9, 11, 10, 9))
            else:
                raise ValueError(f"bad bin op {kind!r}")
            f.store(9, dst)
        elif tag == "cmp":
            _, dst, cond, a, bname = op
            f.load(9, a); f.load(10, bname)
            f.emit(sub_reg(XZR, 9, 10, set_flags=True))
            f.emit(cset(9, cond))
            f.store(9, dst)
        elif tag == "call":
            _, dst, callee, args = op
            if callee not in func_names:
                raise ValueError(f"call to undefined function {callee!r}")
            if len(args) > 8:
                raise ValueError("more than 8 call args not in this slice")
            # stage via slots first so arg regs never clobber sources:
            # load each arg straight to its register is safe because
            # sources are frame slots, not registers.
            for i, a in enumerate(args):
                f.load(i, a)
            f.emit(("fix", "bl", callee, None))
            f.store(0, dst)
        elif tag == "sxtw":
            f.load(9, op[2]); f.emit(sxtw(9, 9)); f.store(9, op[1])
        elif tag == "gload":
            _, dst, gname, index = op
            f.load(10, index)
            f.emit(("fix", "adrp", gname, None))
            f.emit(("fix", "gaddr_add", gname, None))
            f.emit(ldr_reg(9, 11, 10, wide=False, shift=2))
            f.emit(sxtw(9, 9))
            f.store(9, dst)
        elif tag == "gstore":
            _, gname, index, src = op
            f.load(9, src); f.load(10, index)
            f.emit(("fix", "adrp", gname, None))
            f.emit(("fix", "gaddr_add", gname, None))
            f.emit(str_reg(9, 11, 10, wide=False, shift=2))
        elif tag == "label":
            if op[1] in f.labels:
                raise ValueError(f"duplicate label {op[1]!r}")
            f.labels[op[1]] = len(f.words)
        elif tag == "goto":
            f.emit(("fix", "b", op[1], None))
        elif tag == "branch_if":
            _, cond, a, bname, label = op
            f.load(9, a); f.load(10, bname)
            f.emit(sub_reg(XZR, 9, 10, set_flags=True))
            f.emit(("fix", "b_cond", label, cond))
        elif tag == "ret":
            f.load(0, op[1])
            f.epilogue_ret()
        elif tag == "ret_const":
            for w in load_const(0, op[1]):
                f.emit(w)
            f.epilogue_ret()
        else:
            raise ValueError(f"bad op {tag!r}")
    if not f.words or f.words[-1] != ret():
        raise ValueError(f"function {spec['name']} must end in ret")
    return f


def compile_program_ex(functions, globals=None, text_vaddr=0x1000,
                       page_size=0x1000, data_prefix=0):
    """Compile with optional i32-array globals.

    Returns a dict: code, exports{name: offset}, offsets,
    global_offsets{name: byte offset in BSS}, bss_size, data_vaddr
    (first RW page after the code; None when no globals), text_vaddr.
    The adrp+add pair is fixed-size, so code length does not depend
    on the data address and one layout pass is exact."""
    if page_size < 0x1000 or page_size & (page_size - 1):
        raise ValueError(f"page_size {page_size:#x} not a power of two >= 4096")
    if data_prefix < 0 or data_prefix % 8:
        raise ValueError("data_prefix must be a non-negative multiple of 8")
    globals = dict(globals or {})
    global_offsets, cursor = {}, data_prefix
    for gname, count in globals.items():
        if not isinstance(count, int) or count <= 0:
            raise ValueError(f"global {gname!r} count must be positive")
        global_offsets[gname] = cursor
        cursor += 4 * count
    bss_size = cursor - data_prefix
    names = [fn["name"] for fn in functions]
    if len(set(names)) != len(names):
        raise ValueError("duplicate function name")
    compiled = [_compile_func(fn, set(names)) for fn in functions]
    offsets, cursor = {}, 0
    for fn, cf in zip(functions, compiled):
        offsets[fn["name"]] = cursor
        cursor += 4 * len(cf.words)
    code_len = cursor
    data_vaddr = None
    if globals or data_prefix:
        data_vaddr = _align(text_vaddr + code_len, page_size)
    words = []
    for fn, cf in zip(functions, compiled):
        base = offsets[fn["name"]]
        for i, w in enumerate(cf.words):
            if isinstance(w, int):
                words.append(w)
                continue
            _, kind, target, cond = w
            here = base + 4 * i
            if kind == "bl":
                words.append(bl(offsets[target] - here))
            elif kind in ("b", "b_cond"):
                if target not in cf.labels:
                    raise ValueError(f"undefined label {target!r}")
                dest = base + 4 * cf.labels[target]
                words.append(b(dest - here) if kind == "b"
                             else b_cond(cond, dest - here))
            elif kind in ("adrp", "gaddr_add"):
                if target not in global_offsets:
                    raise ValueError(f"undefined global {target!r}")
                gaddr = data_vaddr + global_offsets[target]
                if kind == "adrp":
                    pc = text_vaddr + here
                    words.append(adrp(11, (gaddr & ~0xFFF)
                                      - (pc & ~0xFFF)))
                else:
                    words.append(add_imm(11, 11, gaddr & 0xFFF))
            else:
                raise ValueError(kind)
    code = b"".join(struct.pack("<I", w) for w in words)
    exports = {fn["name"]: offsets[fn["name"]]
               for fn in functions if fn.get("export")}
    return {"code": code, "exports": exports, "offsets": offsets,
            "global_offsets": global_offsets, "bss_size": bss_size,
            "data_prefix": data_prefix, "page_size": page_size,
            "data_vaddr": data_vaddr, "text_vaddr": text_vaddr}


def compile_program(functions):
    """Return (code_bytes, exports{name: offset}, func_offsets)."""
    out = compile_program_ex(functions)
    return out["code"], out["exports"], out["offsets"]


# ---------------------------------------------------------- ELF64
def _sysv_hash(name):
    h = 0
    for c in name.encode():
        h = (h << 4) + c
        g = h & 0xF0000000
        if g:
            h ^= g >> 24
        h &= ~g
    return h & 0xFFFFFFFF


def _align(v, a):
    return (v + a - 1) // a * a


R_AARCH64_RELATIVE = 1027


def build_shared_object(code, exports, bss_size=0, data_vaddr=None,
                        soname=None, page_size=0x4000, text_vaddr=None,
                        data_bytes=b"", relocations=(),
                        data_symbols=None):
    """ELF64 ET_DYN, e_machine=183, no DT_NEEDED.

    Layout (16 KiB pages by default, the Android 15+ page size):
    metadata in page 0, code at text_vaddr (one page), then a
    separate R+W PT_LOAD at data_vaddr holding data_bytes
    (file-backed, e.g. a relocated callback table) followed by
    bss_size zero bytes for globals: W^X, code is never writable.
    relocations are (data_offset, type, addend) R_AARCH64_RELATIVE
    entries the loader applies to data_bytes slots; anything else
    is rejected rather than silently mis-linked. data_symbols maps
    name -> (vaddr, size) for exported objects in the data page.
    Invalid layout inputs raise ValueError with the exact reason.
    """
    if page_size < 0x1000 or page_size & (page_size - 1):
        raise ValueError(f"page_size {page_size:#x} not a power of two >= 4096")
    if text_vaddr is None:
        text_vaddr = page_size
    if text_vaddr % page_size:
        raise ValueError(f"text_vaddr {text_vaddr:#x} not {page_size:#x}-aligned")
    if len(code) % 4:
        raise ValueError("code length is not a multiple of 4")
    for name, off in exports.items():
        if not 0 <= off < max(len(code), 1) or off % 4:
            raise ValueError(f"export {name!r} offset {off} outside code")
    data_symbols = dict(data_symbols or {})
    relocations = list(relocations)
    if (bss_size or data_bytes or relocations or data_symbols) \
            and data_vaddr is None:
        raise ValueError("data/bss/relocations need data_vaddr from "
                         "compile_program_ex")
    if data_vaddr is not None:
        if data_vaddr % page_size:
            raise ValueError(
                f"data_vaddr {data_vaddr:#x} not {page_size:#x}-aligned")
        if data_vaddr < text_vaddr + len(code):
            raise ValueError("data_vaddr overlaps code")
    for off, rtype, addend in relocations:
        if rtype != R_AARCH64_RELATIVE:
            raise ValueError(f"unsupported relocation type {rtype} "
                             "(only R_AARCH64_RELATIVE in this slice)")
        if off % 8 or not 0 <= off + 8 <= len(data_bytes):
            raise ValueError(f"relocation offset {off} outside data_bytes")
        if not text_vaddr <= addend < text_vaddr + len(code):
            raise ValueError(f"relocation addend {addend:#x} outside code")
    names = sorted(exports)
    data_names = sorted(data_symbols)
    dynstr = b"\x00"
    name_off = {}
    for n in names + data_names:
        name_off[n] = len(dynstr)
        dynstr += n.encode() + b"\x00"
    soname_off = None
    if soname:
        soname_off = len(dynstr)
        dynstr += soname.encode() + b"\x00"
    has_data = bool(bss_size or data_bytes)
    nphdr = 3 if has_data else 2
    # layout in page 0: ehdr phdrs hash dynsym dynstr rela dynamic
    hash_off = 64 + nphdr * 56
    nbucket = 16
    all_names = names + data_names
    nsym = 1 + len(all_names)
    hash = struct.pack("<II", nbucket, nsym)
    buckets = [0] * nbucket
    chains = [0] * nsym
    for i, n in enumerate(all_names, start=1):
        bkt = _sysv_hash(n) % nbucket
        chains[i] = buckets[bkt]
        buckets[bkt] = i
    hash += b"".join(struct.pack("<I", x) for x in buckets + chains)
    dynsym_off = _align(hash_off + len(hash), 8)
    # section indices: 0 null 1 hash 2 dynsym 3 dynstr 4 rela
    # 5 dynamic 6 text 7 data 8 bss 9 shstrtab
    dynsym = b"\x00" * 24
    for n in names:
        dynsym += struct.pack("<IBBHQQ", name_off[n], 0x12, 0, 6,
                              text_vaddr + exports[n], 0)
    for n in data_names:
        vaddr, size = data_symbols[n]
        if data_vaddr is None or not data_vaddr <= vaddr \
                or vaddr + size > data_vaddr + len(data_bytes) + bss_size:
            raise ValueError(f"data symbol {n!r} outside data segment")
        dynsym += struct.pack("<IBBHQQ", name_off[n], 0x11, 0, 7,
                              vaddr, size)
    dynstr_off = dynsym_off + len(dynsym)
    rela_off = _align(dynstr_off + len(dynstr), 8)
    rela = b"".join(
        struct.pack("<QQq", data_vaddr + off, R_AARCH64_RELATIVE, addend)
        for off, _rtype, addend in relocations)
    dynamic_off = _align(rela_off + len(rela), 8)
    dyn_entries = [(4, hash_off), (5, dynstr_off), (6, dynsym_off),
                   (10, len(dynstr)), (11, 24)]
    if relocations:
        dyn_entries += [(7, rela_off), (8, len(rela)), (9, 24),
                        (0x6FFFFFF9, len(relocations))]  # RELACOUNT
    if soname:
        dyn_entries.append((14, soname_off))  # DT_SONAME
    dyn_entries.append((0, 0))
    dynamic = b"".join(struct.pack("<qQ", tag, val)
                       for tag, val in dyn_entries)
    page0_end = dynamic_off + len(dynamic)
    if page0_end > text_vaddr:
        raise ValueError("metadata exceeds first page")
    shstr = (b"\x00.hash\x00.dynsym\x00.dynstr\x00.rela.dyn\x00"
             b".dynamic\x00.text\x00.data\x00.bss\x00.shstrtab\x00")
    sh_name = {s: shstr.index(s.encode()) for s in
               [".hash", ".dynsym", ".dynstr", ".rela.dyn", ".dynamic",
                ".text", ".data", ".bss", ".shstrtab"]}
    total = text_vaddr + len(code)
    data_end = (data_vaddr or 0) + len(data_bytes)
    shoff = _align(max(total, data_end), 8)
    sections = [
        (0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        (sh_name[".hash"], 5, 2, hash_off, hash_off, len(hash), 2, 0, 8, 4),
        (sh_name[".dynsym"], 11, 2, dynsym_off, dynsym_off, len(dynsym),
         3, 1, 8, 24),
        (sh_name[".dynstr"], 3, 2, dynstr_off, dynstr_off, len(dynstr),
         0, 0, 1, 0),
        (sh_name[".rela.dyn"], 4, 2, rela_off, rela_off, len(rela),
         2, 0, 8, 24),
        (sh_name[".dynamic"], 6, 3, dynamic_off, dynamic_off, len(dynamic),
         3, 0, 8, 16),
        (sh_name[".text"], 1, 6, text_vaddr, text_vaddr, len(code),
         0, 0, 16, 0),
        (sh_name[".data"], 1, 3, data_vaddr or 0, data_vaddr or 0,
         len(data_bytes), 0, 0, 8, 0),
        (sh_name[".bss"], 8, 3, (data_vaddr or 0) + len(data_bytes),
         (data_vaddr or 0) + len(data_bytes), bss_size, 0, 0, 8, 0),
        (sh_name[".shstrtab"], 3, 0, 0, shoff + 10 * 64, len(shstr),
         0, 0, 1, 0),
    ]
    ehdr = struct.pack(
        "<16sHHIQQQIHHHHHH",
        b"\x7fELF" + bytes([2, 1, 1, 0]) + b"\x00" * 8,
        3, 183, 1, 0, 64, shoff, 0, 64, 56, nphdr, 64,
        len(sections), 9)
    phdrs = struct.pack("<IIQQQQQQ", 1, 5, 0, 0, 0, total, total,
                        page_size)
    if has_data:
        phdrs += struct.pack(
            "<IIQQQQQQ", 1, 6, data_vaddr, data_vaddr, data_vaddr,
            len(data_bytes), len(data_bytes) + bss_size, page_size)
    phdrs += struct.pack("<IIQQQQQQ", 2, 4, dynamic_off, dynamic_off,
                         dynamic_off, len(dynamic), len(dynamic), 8)
    out = bytearray(text_vaddr)
    out[0:64] = ehdr
    out[64:64 + len(phdrs)] = phdrs
    out[hash_off:hash_off + len(hash)] = hash
    out[dynsym_off:dynsym_off + len(dynsym)] = dynsym
    out[dynstr_off:dynstr_off + len(dynstr)] = dynstr
    if rela:
        out[rela_off:rela_off + len(rela)] = rela
    out[dynamic_off:dynamic_off + len(dynamic)] = dynamic
    out += code
    if has_data:
        out += b"\x00" * (data_vaddr - len(out))
        out += data_bytes
    out += b"\x00" * (shoff - len(out))
    for sec in sections:
        out += struct.pack("<IIQQQQIIQQ", *sec)
    out += shstr
    return bytes(out)


def build_static_exec(code, entry_offset, bss_size=0, data_vaddr=None):
    """ELF64 ET_EXEC for AArch64 Linux; entry is a generated _start
    wrapper (already part of `code` at entry_offset). With globals,
    code must have been compiled with text_vaddr=0x401000 and the RW
    BSS segment is added on its own page (W^X)."""
    if bss_size and data_vaddr is None:
        raise ValueError("bss_size needs data_vaddr from compile_program_ex")
    base = 0x400000
    text_off = 0x1000
    total = text_off + len(code)
    nphdr = 2 if bss_size else 1
    ehdr = struct.pack(
        "<16sHHIQQQIHHHHHH",
        b"\x7fELF" + bytes([2, 1, 1, 0]) + b"\x00" * 8,
        2, 183, 1, base + text_off + entry_offset, 64, 0, 0,
        64, 56, nphdr, 64, 0, 0)
    phdr = struct.pack("<IIQQQQQQ", 1, 5, 0, base, base, total, total,
                       0x1000)
    if bss_size:
        phdr += struct.pack("<IIQQQQQQ", 1, 6, data_vaddr - base,
                            data_vaddr, data_vaddr, 0, bss_size, 0x1000)
    out = bytearray(text_off)
    out[0:64] = ehdr
    out[64:64 + len(phdr)] = phdr
    out += code
    if bss_size:
        out += b"\x00" * (data_vaddr - base - len(out))
    return bytes(out)


def start_wrapper(main_offset):
    """_start: call main (offset relative to wrapper), exit(result)
    via Linux AArch64 exit syscall 93. Wrapper is placed after the
    program code, so the bl offset is negative."""
    words = [bl(main_offset - 0),          # bl main (patched by caller
             mov_wide(8, 93, 0, "z"),      # mov x8, #93 (exit)
             svc(0)]
    return words


# ---------------------------------------------------------- sample
# Mirrors the mobile contract shape: a tap counter over lifecycle
# states plus an arithmetic probe with a loop and an internal call.
SAMPLE_PROGRAM = [
    {"name": "square_add", "export": False, "params": ["i64", "i64"],
     "result": "i64", "body": [
         ("param", "a", 0), ("param", "b", 1),
         ("bin", "sq", "mul", "a", "a"),
         ("bin", "r", "add", "sq", "b"),
         ("ret", "r")]},
    {"name": "nirmal_aarch64_probe", "export": True, "params": ["i32"],
     "result": "i32", "body": [
         ("param", "n", 0),
         ("const", "zero", 0), ("const", "one", 1),
         ("branch_if", "ge", "n", "zero", "ok"),
         ("ret_const", -1),
         ("label", "ok"),
         ("const", "i", 1), ("const", "sum", 0),
         ("label", "loop"),
         ("branch_if", "gt", "i", "n", "done"),
         ("call", "t", "square_add", ["i", "one"]),
         ("bin", "sum", "add", "sum", "t"),
         ("bin", "i", "add", "i", "one"),
         ("goto", "loop"),
         ("label", "done"),
         ("ret", "sum")]},
    {"name": "nirmal_mobile_tap", "export": True,
     "params": ["i32", "i32"], "result": "i32", "body": [
         # (taps, lifecycle) -> taps+1 only while resumed (2), else taps
         ("param", "taps", 0), ("param", "state", 1),
         ("const", "resumed", 2), ("const", "one", 1),
         ("branch_if", "ne", "state", "resumed", "keep"),
         ("bin", "taps", "add", "taps", "one"),
         ("label", "keep"),
         ("ret", "taps")]},
    {"name": "main", "export": False, "params": [], "result": "i32",
     "body": [
         ("const", "n", 4),
         ("call", "r", "nirmal_aarch64_probe", ["n"]),
         # probe(4) = (1+1)+(4+1)+(9+1)+(16+1) = 34; exit 42 iff exact
         ("const", "want", 34), ("const", "ok_code", 42),
         ("const", "bad_code", 1),
         ("branch_if", "ne", "r", "want", "bad"),
         ("ret", "ok_code"),
         ("label", "bad"),
         ("ret", "bad_code")]},
]


def build_sample():
    code, exports, offsets = compile_program(SAMPLE_PROGRAM)
    so = build_shared_object(code, exports)
    wrapper_at = len(code)
    words = start_wrapper(offsets["main"] - wrapper_at)
    exec_code = code + b"".join(struct.pack("<I", w) for w in words)
    exe = build_static_exec(exec_code, wrapper_at)
    return so, exe, exports, offsets


def main(argv):
    out_dir = argv[1] if len(argv) > 1 else "."
    so, exe, exports, offsets = build_sample()
    import os
    os.makedirs(out_dir, exist_ok=True)
    for name, blob in [("libnirmal_aarch64.so", so),
                       ("nirmal_aarch64_probe_exec", exe)]:
        path = os.path.join(out_dir, name)
        with open(path, "wb") as fh:
            fh.write(blob)
        print(f"{path} {len(blob)} bytes sha256 "
              f"{hashlib.sha256(blob).hexdigest()}")
    print("exports:", {k: hex(0x4000 + v) for k, v in sorted(exports.items())})
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
