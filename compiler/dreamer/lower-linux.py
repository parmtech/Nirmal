# SPDX-License-Identifier: Apache-2.0
"""Attach the bounded native primitives to the Nirmal-emitted Dreamer module."""
from pathlib import Path
import re
import sys

raw, output = map(Path, sys.argv[1:])
ir = raw.read_text()
word = 'pub31910572'
bit = 'pub24199841'
for decl in (f'declare i64 @{word}(%x,i32) noredzone nounwind',
             f'declare i32 @{bit}(i64) noredzone nounwind'):
    if ir.count(decl) != 1:
        raise SystemExit(f'Dreamer emitter ABI mismatch for {decl}')
    ir = ir.replace(decl, '')

# Retain the measured Linux layout of solver routines and cold state.
minsize = {11, *range(13, 32), 35, 36, 37, *range(43, 52), 57, 59, 61, 63}
noinline = {36, 46, 47, 48, 49, 59, 61, 63}
alwaysinline = {60, 62}

def attributes(match):
    index = int(match[2])
    hints = (' minsize' if index in minsize else '') + (' noinline' if index in noinline else '')
    return match[1] + hints + (' alwaysinline' if index in alwaysinline else '') + ' {'

ir = re.sub(r'^(define [^\n]*?@f(\d+)\([^\n]*? nounwind) \{$', attributes, ir, flags=re.M)
ir, count = re.subn(r'^(@g(?:21|22|23|24|27)=internal global \[\d+ x i(?:32|64)\] zeroinitializer)(,align \d+)$',
                    r'\1,section ".bss.dream_cold"\2', ir, flags=re.M)
if count != 5:
    raise SystemExit('Dreamer cold-state layout does not match this emitter')

output.write_text(ir + f'''
; Return a zero word unless all four bytes are inside the text object.
define internal i64 @{word}(%x %text,i32 %start) alwaysinline noredzone nounwind {{
entry:
  %length = extractvalue %x %text,1
  %sizeok = icmp sge i32 %length,4
  %last = sub i32 %length,4
  %inrange = icmp ule i32 %start,%last
  %ok = and i1 %sizeok,%inrange
  br i1 %ok,label %load_word,label %tail
load_word:
  %base = extractvalue %x %text,0
  %offset = zext i32 %start to i64
  %pointer = getelementptr i8,ptr %base,i64 %offset
  %value = load i32,ptr %pointer,align 1
  %word = zext i32 %value to i64
  ret i64 %word
tail:
  ret i64 0
}}

declare i64 @llvm.cttz.i64(i64,i1 immarg)

; Bit 63 leaves the first set bit unchanged and defines the zero case.
define internal i32 @{bit}(i64 %bits) alwaysinline noredzone nounwind {{
entry:
  %nonzero = or i64 %bits, -9223372036854775808
  %offset = call i64 @llvm.cttz.i64(i64 %nonzero, i1 true)
  %result = trunc i64 %offset to i32
  ret i32 %result
}}
''')
