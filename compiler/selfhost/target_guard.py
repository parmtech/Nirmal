"""Conservative guard for Nirmal's experimental cross-object probes.

The shipping Nirmal compiler is x86-64 only. This helper is NOT a general
LLVM IR parser or cross-platform compiler. It rejects the x86-specific
constructs emitted by Nirmal before calling a non-x86 backend. Raw LLVM
backend acceptance is not an architecture safety guarantee.
"""
import re

PROBE_TARGETS = frozenset({"aarch64-linux-gnu", "riscv64-linux-gnu"})


class UnsupportedRetarget(ValueError):
    pass


def require_portable_ir(ir: bytes, target: str) -> None:
    if target not in PROBE_TARGETS:
        raise UnsupportedRetarget(f"unsupported experimental target: {target}")
    if not ir.strip():
        raise ValueError("empty IR")
    # Match actual emitted instructions/definitions, not an unused intrinsic
    # declaration. Conservatively reject inline assembly on the probe path.
    patterns = (
        (rb"(?m)^\s*(?:define|declare)\b[^\r\n]*\bx86_intrcc\b", "x86 interrupt calling convention"),
        (rb"(?m)\b(?:call|invoke|callbr)\b[^\r\n]*@llvm\.read_register\.", "register read"),
        (rb"(?m)\b(?:call|invoke|callbr)\b[^\r\n]*@llvm\.x86\.", "x86 intrinsic"),
        (rb"(?m)^\s*module\s+asm\b|\b(?:call|invoke|callbr)\b[^\r\n]*\basm\b", "inline assembly"),
    )
    for pattern, reason in patterns:
        if re.search(pattern, ir):
            raise UnsupportedRetarget(f"{reason} is not supported on {target}")
