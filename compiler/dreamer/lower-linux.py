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

# Favor size in solver and output helpers while keeping the packed row loop hot.
minsize = {11, *range(13, 32), 35, 36, 37, *range(43, 60), 61, 63}
noinline = {36, 46, 47, 48, 49, 59, 61, 63}
alwaysinline = {60, 62}

def attributes(match):
    index = int(match[2])
    hints = (' minsize' if index in minsize else '') + (' noinline' if index in noinline else '')
    hints += {k: ' ' + v for k, v in {54: 'noinline', 66: 'cold noinline minsize', 67: 'cold noinline minsize'}.items()}.get(index, '')
    overrides = {54: 'alwaysinline'}
    if index in overrides:
        hints = hints.replace(' noinline', '')
        if overrides[index]:
            hints += ' ' + overrides[index]
    return match[1] + hints + (' alwaysinline' if index in alwaysinline else '') + ' {'

ir = re.sub(r'^(define [^\n]*?@f(\d+)\([^\n]*? nounwind) \{$', attributes, ir, flags=re.M)
ir = ir.replace('define i32 @nirmal_entry() noredzone nounwind {', 'define i32 @nirmal_entry() noredzone nounwind minsize {')
ir, count = re.subn(r'^(@g(?:21|22|23|24|27)=internal global \[\d+ x i(?:32|64)\] zeroinitializer)(,align \d+)$',
                    r'\1,section ".bss.dream_cold"\2', ir, flags=re.M)
if count != 5:
    raise SystemExit('Dreamer cold-state layout does not match this emitter')

# Only this helper has the two-argument text-to-i32 host signature.
newline_decl = re.findall(r'^declare i32 @(pub\d+)\(%x,i32\) noredzone nounwind$', ir, re.M)
if len(newline_decl) != 1:
    raise SystemExit(f'Dreamer newline ABI mismatch: {newline_decl}')
newline_symbol = newline_decl[0]
ir = ir.replace(f'declare i32 @{newline_symbol}(%x,i32) noredzone nounwind', '')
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

declare i32 @llvm.cttz.i32(i32,i1 immarg)
; Return the width up to the first newline, or the number of remaining bytes.
define internal i32 @{newline_symbol}(%x %text,i32 %start) alwaysinline noredzone nounwind {{
entry:
  %length = extractvalue %x %text,1
  %data = extractvalue %x %text,0
  %nonnegative = icmp sge i32 %start,0
  %inside = icmp sle i32 %start,%length
  %valid = and i1 %nonnegative,%inside
  br i1 %valid,label %vector_test,label %invalid
vector_test:
  %offset = phi i32 [ %start,%entry ], [ %next,%vector_advance ]
  %remaining = sub i32 %length,%offset
  %has_vector = icmp uge i32 %remaining,32
  br i1 %has_vector,label %vector_read,label %tail_test
vector_read:
  %pointer = getelementptr i8,ptr %data,i32 %offset
  %bytes = load <32 x i8>,ptr %pointer,align 1
  %equals = icmp eq <32 x i8> %bytes,<i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10, i8 10>
  %mask = bitcast <32 x i1> %equals to i32
  %any = icmp ne i32 %mask,0
  br i1 %any,label %vector_hit,label %vector_advance
vector_hit:
  %lane_raw = call i32 @llvm.cttz.i32(i32 %mask,i1 true)
  %lane = add i32 %lane_raw,0
  %absolute = add i32 %offset,%lane
  %width = sub i32 %absolute,%start
  ret i32 %width
vector_advance:
  %next = add i32 %offset,32
  br label %vector_test
tail_test:
  %index = phi i32 [ %offset,%vector_test ], [ %following,%tail_advance ]
  %has_byte = icmp slt i32 %index,%length
  br i1 %has_byte,label %tail_read,label %tail_done
tail_read:
  %address = getelementptr i8,ptr %data,i32 %index
  %byte = load i8,ptr %address,align 1
  %newline = icmp eq i8 %byte,10
  br i1 %newline,label %tail_done,label %tail_advance
tail_advance:
  %following = add i32 %index,1
  br label %tail_test
tail_done:
  %rest = sub i32 %index,%start
  ret i32 %rest
invalid:
  ret i32 0
}}

''')
