; SPDX-License-Identifier: Apache-2.0
; Byte I/O adapter for pack-elf.nirmal. ELF parsing and layout live in Nirmal.
declare i32 @getchar()
declare i32 @putchar(i32)
declare i64 @lseek(i32, i64, i32)
declare i32 @fflush(ptr)

define i32 @pub27660041() {
  %byte = call i32 @getchar()
  ret i32 %byte
}

define i32 @pub10148855(i32 %byte) {
  %status = call i32 @putchar(i32 %byte)
  ret i32 %status
}

define i64 @pub28253744() {
  %length = call i64 @lseek(i32 0, i64 0, i32 2)
  %position = call i64 @lseek(i32 0, i64 0, i32 0)
  %rewound = icmp eq i64 %position, 0
  %result = select i1 %rewound, i64 %length, i64 -1
  ret i64 %result
}

define i32 @pub31290506() {
  %status = call i32 @fflush(ptr null)
  ret i32 %status
}
