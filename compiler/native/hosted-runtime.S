# Hosted runtime for pure-kit executables (Linux x86-64, no libc).
# State lives in a backend-appended BSS block referenced as STATE.
# Layout: 0 argc, 8 argv, 16 envp, 24 read_used, 28 net_lock,
# 32 malloc_lock, 36 write_lock, 40 malloc_free, 48 arena_cur,
# 56 arena_end, 64 net_tids[64], 576 net_lens[64],
# 1024 path_buf[8192], 9216 tmp_buf[8192], 17408 line_buf[8192],
# 25600 name_buf[2048], 27648 proc_buf[20485], 49152 read_arena[65536],
# 131072 net_bufs[64][65536], 4329472 udp_senders[64][8],
# 4329984 bin_stage ptr/len/cap, 4330496 proc_slots[9][4097]
# (STATE total 4395008). STATE+900 is a permanent zero byte.
    .intel_syntax noprefix
    .text
    .globl nirmal_write
    .globl nirmal_read
    .globl nirmal_argc
    .globl nirmal_arg
    .globl nirmal_read_file
    .globl nirmal_write_file
    .globl nirmal_append_file
    .globl nirmal_env
    .globl nirmal_env_has
    .globl nirmal_time_unix
    .globl nirmal_time_mono_ns
    .globl nirmal_sleep_ms
    .globl nirmal_random_byte
    .globl nirmal_pid
    .globl nirmal_process_run
    .globl nirmal_process_run4
    .globl nirmal_net_listen
    .globl nirmal_net_port
    .globl nirmal_net_accept
    .globl nirmal_net_connect
    .globl nirmal_net_send
    .globl nirmal_net_recv
    .globl nirmal_net_byte
    .globl nirmal_net_close
    .globl pthread_create
    .globl pthread_join
    .globl malloc
    .globl free
    .globl nirmal_net_connect_ip
    .globl nirmal_net_udp_bind
    .globl nirmal_net_udp_send
    .globl nirmal_net_udp_recv
    .globl nirmal_net_udp_sender
    .globl nirmal_bin_read
    .globl nirmal_bin_stage
    .globl nirmal_bin_write
    .globl nirmal_bin_clear
    .globl nirmal_process_run8
    .globl nirmal_bin_text
    .globl nirmal_bin_exists
    .globl nirmal_bin_chunk

# spinlock at STATE+edi
lock_state:
    lea rcx, [rip + STATE]
    add rcx, rdi
1:  xor eax, eax
    mov edx, 1
    lock cmpxchg [rcx], edx
    je 2f
    pause
    jmp 1b
2:  ret
unlock_state:
    lea rax, [rip + STATE]
    mov dword ptr [rax + rdi], 0
    ret

# strlen rdi -> rax
h_strlen:
    xor eax, eax
1:  cmp byte ptr [rdi + rax], 0
    je 2f
    inc rax
    jmp 1b
2:  ret
# memcpy rdi dst rsi src rdx len
h_memcpy:
    mov rax, rdi
    mov rcx, rdx
    cld
    rep movsb
    ret
# utf8_valid rdi ptr rsi len -> eax 1/0
utf8_valid:
    test rsi, rsi
    je 9f
    test rdi, rdi
    je 8f
    xor ecx, ecx
1:  cmp rcx, rsi
    jae 9f
    movzx eax, byte ptr [rdi + rcx]
    inc rcx
    cmp eax, 0x80
    jb 1b
    cmp eax, 0xc2
    jb 8f
    cmp eax, 0xf4
    ja 8f
    mov edx, 1
    cmp eax, 0xe0
    jb 2f
    mov edx, 2
    cmp eax, 0xf0
    jb 2f
    mov edx, 3
2:  mov r8, rsi
    sub r8, rcx
    cmp r8, rdx
    jb 8f
    movzx r8d, byte ptr [rdi + rcx]
    cmp eax, 0xe0
    jne 3f
    cmp r8d, 0xa0
    jb 8f
3:  cmp eax, 0xed
    jne 4f
    cmp r8d, 0xa0
    jae 8f
4:  cmp eax, 0xf0
    jne 5f
    cmp r8d, 0x90
    jb 8f
5:  cmp eax, 0xf4
    jne 6f
    cmp r8d, 0x90
    jae 8f
6:  test edx, edx
    je 1b
    movzx eax, byte ptr [rdi + rcx]
    inc rcx
    and eax, 0xc0
    cmp eax, 0x80
    jne 8f
    dec edx
    jmp 6b
8:  xor eax, eax
    ret
9:  mov eax, 1
    ret

# empty text pointer -> rax
empty_text:
    lea rax, [rip + STATE + 900]
    ret

nirmal_write:
    test esi, esi
    js 8f
    je 7f
    test rdi, rdi
    je 8f
    push rbx
    push r12
    push r13
    mov rbx, rdi
    mov r12d, esi
    xor r13d, r13d
    mov edi, 36
    call lock_state
1:  cmp r13d, r12d
    jae 6f
    mov edi, 1
    lea rsi, [rbx + r13]
    mov edx, r12d
    sub edx, r13d
    mov eax, 1
    syscall
    cmp rax, -4
    je 1b
    test rax, rax
    jle 5f
    add r13, rax
    jmp 1b
5:  mov edi, 36
    call unlock_state
    pop r13
    pop r12
    pop rbx
8:  mov eax, -1
    ret
6:  mov edi, 36
    call unlock_state
    mov eax, r12d
    pop r13
    pop r12
    pop rbx
    ret
7:  xor eax, eax
    ret

nirmal_argc:
    mov rax, [rip + STATE]
    ret

# nirmal_arg(index, out_len) -> ptr
nirmal_arg:
    mov dword ptr [rsi], 0
    test edi, edi
    js empty_text
    mov rax, [rip + STATE]
    cmp rdi, rax
    jae empty_text
    mov rax, [rip + STATE + 8]
    mov rdi, [rax + rdi*8]
    test rdi, rdi
    je empty_text
    push rbx
    push r12
    mov rbx, rdi
    mov r12, rsi
    call h_strlen
    cmp rax, 2147483647
    ja 1f
    mov rdi, rbx
    mov rsi, rax
    push rax
    call utf8_valid
    pop rcx
    test eax, eax
    je 1f
    test ecx, ecx
    je 1f
    mov [r12], ecx
    mov rax, rbx
    pop r12
    pop rbx
    ret
1:  pop r12
    pop rbx
    jmp empty_text

# input_error: write message to stderr, exit 65. rdi=msg rsi=len
input_error:
    mov rdx, rsi
    mov rsi, rdi
    mov edi, 2
    mov eax, 1
    syscall
    mov edi, 65
    mov eax, 60
    syscall
    ud2

# nirmal_read(out_len) -> ptr ; one line, max 4096, UTF-8, arena copy
nirmal_read:
    test rdi, rdi
    je 90f
    push rbx
    push r12
    push r13
    push r14
    mov rbx, rdi
    lea r12, [rip + STATE + 17408]
    xor r13d, r13d
1:  lea rsi, [r12 + r13]
    cmp r13d, 8192
    jae 91f
    mov edi, 0
    mov edx, 1
    xor eax, eax
    syscall
    cmp rax, -4
    je 1b
    test rax, rax
    je 2f
    jl 92f
    cmp byte ptr [r12 + r13], 10
    je 3f
    inc r13d
    cmp r13d, 4097
    ja 91f
    jmp 1b
2:  test r13d, r13d
    je 93f
    jmp 4f
3:  test r13d, r13d
    je 4f
    cmp byte ptr [r12 + r13 - 1], 13
    jne 4f
    dec r13d
4:  cmp r13d, 4096
    ja 91f
    mov rdi, r12
    mov esi, r13d
    call utf8_valid
    test eax, eax
    je 94f
    mov edi, 24
    # lock arena via write_lock? use net_lock offset 28? dedicated: use 36
    mov edi, 36
    call lock_state
    mov eax, [rip + STATE + 24]
    mov ecx, 65536
    sub ecx, eax
    cmp r13d, ecx
    ja 95f
    lea r14, [rip + STATE + 49152]
    add r14, rax
    add eax, r13d
    mov [rip + STATE + 24], eax
    mov rdi, r14
    mov rsi, r12
    mov edx, r13d
    call h_memcpy
    mov edi, 36
    call unlock_state
    mov [rbx], r13d
    test r13d, r13d
    je 5f
    mov rax, r14
    jmp 6f
5:  call empty_text
6:  pop r14
    pop r13
    pop r12
    pop rbx
    ret
90: lea rdi, [rip + msg_badlen]
    mov esi, offset msg_badlen_end - msg_badlen
    jmp input_error
91: lea rdi, [rip + msg_toolong]
    mov esi, offset msg_toolong_end - msg_toolong
    jmp input_error
92: lea rdi, [rip + msg_inputerr]
    mov esi, offset msg_inputerr_end - msg_inputerr
    jmp input_error
93: lea rdi, [rip + msg_eof]
    mov esi, offset msg_eof_end - msg_eof
    jmp input_error
94: lea rdi, [rip + msg_utf8]
    mov esi, offset msg_utf8_end - msg_utf8
    jmp input_error
95: lea rdi, [rip + msg_arena]
    mov esi, offset msg_arena_end - msg_arena
    jmp input_error
msg_badlen: .ascii "read: invalid length pointer\n"
msg_badlen_end:
msg_toolong: .ascii "read: line exceeds 4096 bytes\n"
msg_toolong_end:
msg_inputerr: .ascii "read: input error\n"
msg_inputerr_end:
msg_eof: .ascii "read: end of input\n"
msg_eof_end:
msg_utf8: .ascii "read: invalid UTF-8\n"
msg_utf8_end:
msg_arena: .ascii "read: text storage exhausted\n"
msg_arena_end:

# copy_path(rdi src, esi len, rdx dst) -> eax 1 ok / 0 bad (len 1..4096, no NUL)
copy_path:
    test esi, esi
    jle 8f
    cmp esi, 4096
    ja 8f
    test rdi, rdi
    je 8f
    xor ecx, ecx
1:  cmp ecx, esi
    jae 2f
    cmp byte ptr [rdi + rcx], 0
    je 8f
    inc ecx
    jmp 1b
2:  push rdx
    push rsi
    mov rsi, rdi
    mov rdi, rdx
    mov edx, [rsp]
    call h_memcpy
    pop rcx
    pop rdx
    mov byte ptr [rdx + rcx], 0
    mov eax, 1
    ret
8:  xor eax, eax
    ret

# mmap_anon(rdi len) -> rax ptr or 0
mmap_anon:
    mov rsi, rdi
    xor edi, edi
    mov edx, 3
    mov r10d, 0x22
    mov r8, -1
    xor r9d, r9d
    mov eax, 9
    syscall
    test rax, rax
    jns 1f
    xor eax, eax
1:  ret

# nirmal_read_file(path,len,out) -> ptr
nirmal_read_file:
    mov dword ptr [rdx], 0
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov rbx, rdx
    lea rdx, [rip + STATE + 1024]
    call copy_path
    test eax, eax
    je 90f
    lea rdi, [rip + STATE + 1024]
    xor esi, esi
    xor edx, edx
    mov eax, 2
    syscall
    test rax, rax
    js 90f
    mov r12, rax
    mov r13d, 65536
    mov rdi, r13
    call mmap_anon
    test rax, rax
    je 91f
    mov r14, rax
    xor r15d, r15d
1:  cmp r15, r13
    jb 2f
    cmp r13, 268435456
    jae 92f
    lea rdi, [r13*2]
    call mmap_anon
    test rax, rax
    je 92f
    mov rdi, rax
    mov rsi, r14
    mov rdx, r15
    push rax
    call h_memcpy
    pop rax
    push rax
    mov rdi, r14
    mov rsi, r13
    mov eax, 11
    syscall
    pop r14
    add r13, r13
2:  mov rdi, r12
    lea rsi, [r14 + r15]
    mov rdx, r13
    sub rdx, r15
    xor eax, eax
    syscall
    cmp rax, -4
    je 2b
    test rax, rax
    je 3f
    jl 92f
    add r15, rax
    jmp 1b
3:  mov rdi, r12
    mov eax, 3
    syscall
    mov rdi, r14
    mov rsi, r15
    call utf8_valid
    test eax, eax
    je 93f
    test r15, r15
    je 93f
    mov [rbx], r15d
    mov rax, r14
    jmp 99f
90: call empty_text
    jmp 99f
91: mov rdi, r12
    mov eax, 3
    syscall
    call empty_text
    jmp 99f
92: mov rdi, r12
    mov eax, 3
    syscall
93: mov rdi, r14
    mov rsi, r13
    mov eax, 11
    syscall
    call empty_text
99: pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# write_all_fd(edi fd, rsi data, edx len) -> eax 0 ok / -1
write_all_fd:
    push rbx
    push r12
    push r13
    mov ebx, edi
    mov r12, rsi
    mov r13d, edx
    xor ecx, ecx
1:  cmp ecx, r13d
    jae 6f
    mov edi, ebx
    lea rsi, [r12 + rcx]
    mov edx, r13d
    sub edx, ecx
    push rcx
    mov eax, 1
    syscall
    pop rcx
    cmp rax, -4
    je 1b
    test rax, rax
    jle 8f
    add rcx, rax
    jmp 1b
6:  xor eax, eax
    jmp 9f
8:  mov eax, -1
9:  pop r13
    pop r12
    pop rbx
    ret

# nirmal_write_file(path,plen,data,len) -> len or -1 ; atomic via temp+rename
nirmal_write_file:
    test ecx, ecx
    js 90f
    test rdx, rdx
    jne 1f
    test ecx, ecx
    jne 90f
1:  push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 216
    mov rbx, rdx
    mov r12d, ecx
    mov r13d, esi
    lea rdx, [rip + STATE + 1024]
    call copy_path
    test eax, eax
    je 91f
    # lstat existing
    lea rdi, [rip + STATE + 1024]
    mov rsi, rsp
    mov eax, 6
    syscall
    mov r14d, 0x1a4
    test rax, rax
    je 2f
    cmp rax, -2
    jne 91f
    jmp 3f
2:  mov eax, [rsp + 24]
    and eax, 61440
    cmp eax, 32768
    jne 91f
    mov r14d, [rsp + 24]
    and r14d, 511
3:  # tmp = path + ".nirmal-XXXXXX" with random suffix digits
    lea rdi, [rip + STATE + 9216]
    lea rsi, [rip + STATE + 1024]
    mov edx, r13d
    call h_memcpy
    lea rdi, [rip + STATE + 9216]
    add rdi, r13
    lea rsi, [rip + tmp_suffix]
    mov edx, 14
    call h_memcpy
    # randomize XXXXXX (offset r13+8 .. r13+13)
    lea r15, [rip + STATE + 9216]
    add r15, r13
    add r15, 8
    xor ecx, ecx
4:  cmp ecx, 6
    jae 5f
    push rcx
    lea rdi, [rsp + 200]
    mov esi, 1
    xor edx, edx
    mov eax, 318
    syscall
    pop rcx
    movzx eax, byte ptr [rsp + 200]
    and eax, 15
    cmp eax, 10
    jb 41f
    add eax, 87
    jmp 42f
41: add eax, 48
42: mov [r15 + rcx], al
    inc ecx
    jmp 4b
5:  lea rax, [rip + STATE + 9216]
    mov byte ptr [rax + r13 + 14], 0
    lea rdi, [rip + STATE + 9216]
    mov esi, 0xc1
    mov edx, 384
    mov eax, 2
    syscall
    test rax, rax
    js 91f
    mov r15, rax
    mov rdi, rax
    mov esi, r14d
    mov eax, 91
    syscall
    test rax, rax
    jne 92f
    mov edi, r15d
    mov rsi, rbx
    mov edx, r12d
    call write_all_fd
    test eax, eax
    jne 92f
    mov rdi, r15
    mov eax, 74
    syscall
    test rax, rax
    jne 92f
    mov rdi, r15
    mov eax, 3
    syscall
    test rax, rax
    jne 93f
    lea rdi, [rip + STATE + 9216]
    lea rsi, [rip + STATE + 1024]
    mov eax, 82
    syscall
    test rax, rax
    jne 93f
    # fsync directory
    lea rdi, [rip + STATE + 1024]
    xor ecx, ecx
    mov rdx, -1
6:  cmp ecx, r13d
    jae 7f
    cmp byte ptr [rdi + rcx], 47
    jne 61f
    mov rdx, rcx
61: inc ecx
    jmp 6b
7:  cmp rdx, -1
    je 71f
    test rdx, rdx
    je 72f
    mov byte ptr [rdi + rdx], 0
    jmp 73f
71: lea rdi, [rip + dot_path]
    jmp 73f
72: lea rdi, [rip + slash_path]
73: mov esi, 0x10000
    xor edx, edx
    mov eax, 2
    syscall
    test rax, rax
    js 91f
    mov r15, rax
    mov rdi, rax
    mov eax, 74
    syscall
    mov rbx, rax
    mov rdi, r15
    mov eax, 3
    syscall
    test rbx, rbx
    jne 91f
    test rax, rax
    jne 91f
    mov eax, r12d
    jmp 99f
92: mov rdi, r15
    mov eax, 3
    syscall
93: lea rdi, [rip + STATE + 9216]
    mov eax, 87
    syscall
91: mov eax, -1
99: add rsp, 216
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret
90: mov eax, -1
    ret
tmp_suffix: .ascii ".nirmal-XXXXXX"
dot_path: .asciz "."
slash_path: .asciz "/"

nirmal_append_file:
    test ecx, ecx
    js 90f
    test rdx, rdx
    jne 1f
    test ecx, ecx
    jne 90f
1:  push rbx
    push r12
    push r13
    sub rsp, 160
    mov rbx, rdx
    mov r12d, ecx
    lea rdx, [rip + STATE + 1024]
    call copy_path
    test eax, eax
    je 91f
    lea rdi, [rip + STATE + 1024]
    mov esi, 0x2411
    mov edx, 0x1a4
    mov eax, 2
    syscall
    test rax, rax
    js 91f
    mov r13, rax
    mov rdi, rax
    mov rsi, rsp
    mov eax, 5
    syscall
    test rax, rax
    jne 92f
    mov eax, [rsp + 24]
    and eax, 61440
    cmp eax, 32768
    jne 92f
    mov edi, r13d
    mov rsi, rbx
    mov edx, r12d
    call write_all_fd
    test eax, eax
    jne 92f
    mov rdi, r13
    mov eax, 74
    syscall
    test rax, rax
    jne 92f
    mov rdi, r13
    mov eax, 3
    syscall
    test rax, rax
    jne 91f
    mov eax, r12d
    jmp 99f
92: mov rdi, r13
    mov eax, 3
    syscall
91: mov eax, -1
99: add rsp, 160
    pop r13
    pop r12
    pop rbx
    ret
90: mov eax, -1
    ret

# env lookup: rdi name esi len -> rax value ptr or 0 (name validated)
env_lookup:
    test esi, esi
    jle 8f
    cmp esi, 1024
    ja 8f
    test rdi, rdi
    je 8f
    xor ecx, ecx
1:  cmp ecx, esi
    jae 2f
    movzx eax, byte ptr [rdi + rcx]
    test eax, eax
    je 8f
    cmp eax, 61
    je 8f
    inc ecx
    jmp 1b
2:  mov rax, [rip + STATE + 16]
    test rax, rax
    je 8f
    xor edx, edx
3:  mov rcx, [rax + rdx*8]
    test rcx, rcx
    je 8f
    xor r8d, r8d
4:  cmp r8d, esi
    jae 5f
    movzx r9d, byte ptr [rcx + r8]
    cmp r9b, [rdi + r8]
    jne 6f
    inc r8d
    jmp 4b
5:  cmp byte ptr [rcx + r8], 61
    jne 6f
    lea rax, [rcx + r8 + 1]
    ret
6:  inc rdx
    jmp 3b
8:  xor eax, eax
    ret

nirmal_env:
    mov dword ptr [rdx], 0
    push rbx
    mov rbx, rdx
    call env_lookup
    test rax, rax
    je 8f
    mov rdi, rax
    push rax
    call h_strlen
    pop rdi
    test rax, rax
    je 8f
    cmp rax, 2147483647
    ja 8f
    push rax
    push rdi
    mov rsi, rax
    call utf8_valid
    pop rsi
    pop rcx
    test eax, eax
    je 8f
    push rcx
    push rsi
    mov rdi, rcx
    call mmap_anon
    pop rsi
    pop rcx
    test rax, rax
    je 8f
    mov rdi, rax
    mov rdx, rcx
    push rcx
    push rax
    call h_memcpy
    pop rax
    pop rcx
    mov [rbx], ecx
    pop rbx
    ret
8:  pop rbx
    jmp empty_text

nirmal_env_has:
    call env_lookup
    test rax, rax
    je 1f
    mov eax, 1
    ret
1:  xor eax, eax
    ret

nirmal_time_unix:
    sub rsp, 24
    xor edi, edi
    mov rsi, rsp
    mov eax, 228
    syscall
    test rax, rax
    jne 1f
    mov rax, [rsp]
    add rsp, 24
    ret
1:  mov rax, -1
    add rsp, 24
    ret

nirmal_time_mono_ns:
    sub rsp, 24
    mov edi, 1
    mov rsi, rsp
    mov eax, 228
    syscall
    test rax, rax
    jne 1f
    mov rax, [rsp]
    mov rcx, 1000000000
    imul rax, rcx
    jo 1f
    add rax, [rsp + 8]
    jo 1f
    add rsp, 24
    ret
1:  mov rax, -1
    add rsp, 24
    ret

# now_ms -> rax or -1
now_ms:
    sub rsp, 24
    mov edi, 1
    mov rsi, rsp
    mov eax, 228
    syscall
    test rax, rax
    jne 1f
    mov rax, [rsp]
    imul rax, rax, 1000
    mov rcx, [rsp + 8]
    xor edx, edx
    mov r8, 1000000
    mov rax, [rsp]
    imul rax, rax, 1000
    push rax
    mov rax, rcx
    xor edx, edx
    div r8
    pop rcx
    add rax, rcx
    add rsp, 24
    ret
1:  mov rax, -1
    add rsp, 24
    ret

nirmal_sleep_ms:
    test edi, edi
    js 8f
    cmp edi, 3600000
    ja 8f
    sub rsp, 32
    mov eax, edi
    xor edx, edx
    mov ecx, 1000
    div ecx
    mov [rsp], rax
    mov eax, edx
    imul rax, rax, 1000000
    mov [rsp + 8], rax
1:  mov rdi, rsp
    lea rsi, [rsp + 16]
    mov eax, 35
    syscall
    test rax, rax
    je 6f
    cmp rax, -4
    jne 7f
    mov rax, [rsp + 16]
    mov [rsp], rax
    mov rax, [rsp + 24]
    mov [rsp + 8], rax
    jmp 1b
6:  xor eax, eax
    add rsp, 32
    ret
7:  mov eax, -1
    add rsp, 32
    ret
8:  mov eax, -1
    ret

nirmal_random_byte:
    sub rsp, 24
1:  mov rdi, rsp
    mov esi, 1
    xor edx, edx
    mov eax, 318
    syscall
    cmp rax, -4
    je 1b
    cmp rax, 1
    jne 2f
    movzx eax, byte ptr [rsp]
    add rsp, 24
    ret
2:  mov eax, -1
    add rsp, 24
    ret

nirmal_pid:
    mov eax, 39
    syscall
    ret

# process_run_slots: rdi path esi plen, rdx args array ptr (ptr,len pairs on stack
# built by wrappers in proc_buf), ecx slots. Args already copied to proc_buf
# slots of 4097: slot0=path, slot1..4 args, lens at rsp frame of wrapper.
# Simpler: wrappers copy and set globals via stack; see below.
# Internal: rdi=argc (number of args), argv pointers built from proc_buf.
process_exec:
    # rdi = number of arguments (0..4)
    push rbx
    push r12
    push r13
    sub rsp, 160
    mov rbx, rdi
    lea rax, [rsp + 32]
    lea rcx, [rip + STATE + 4330496]
    mov [rax], rcx
    xor ecx, ecx
1:  cmp rcx, rbx
    jae 2f
    lea rdx, [rip + STATE + 4330496 + 4097]
    mov rax, rcx
    imul rax, rax, 4097
    add rdx, rax
    lea rax, [rsp + 32]
    mov [rax + rcx*8 + 8], rdx
    inc rcx
    jmp 1b
2:  lea rax, [rsp + 32]
    mov qword ptr [rax + rbx*8 + 8], 0
    # pipe2 cloexec
    mov rdi, rsp
    mov esi, 0x80000
    mov eax, 293
    syscall
    test rax, rax
    jne 90f
    mov eax, 57
    syscall
    test rax, rax
    js 91f
    je 3f
    mov r12, rax
    mov edi, [rsp + 4]
    mov eax, 3
    syscall
    xor r13d, r13d
4:  cmp r13d, 4
    jae 5f
    mov edi, [rsp]
    lea rsi, [rsp + 16]
    add rsi, r13
    mov edx, 4
    sub edx, r13d
    xor eax, eax
    syscall
    cmp rax, -4
    je 4b
    test rax, rax
    jle 5f
    add r13, rax
    jmp 4b
5:  mov edi, [rsp]
    mov eax, 3
    syscall
6:  mov rdi, r12
    lea rsi, [rsp + 24]
    xor edx, edx
    xor r10d, r10d
    mov eax, 61
    syscall
    cmp rax, -4
    je 6b
    cmp rax, r12
    jne 90f
    cmp r13d, 4
    je 90f
    mov eax, [rsp + 24]
    mov ecx, eax
    and ecx, 127
    je 7f
    cmp ecx, 127
    je 90f
    mov eax, -2
    jmp 99f
7:  shr eax, 8
    and eax, 255
    jmp 99f
3:  mov edi, [rsp]
    mov eax, 3
    syscall
    lea rdi, [rip + STATE + 4330496]
    lea rsi, [rsp + 32]
    mov rdx, [rip + STATE + 16]
    mov eax, 59
    syscall
    mov r13, rax
    mov edi, [rsp + 4]
    lea rsi, [rsp + 16]
    mov [rsi], r13d
    mov edx, 4
    mov eax, 1
    syscall
    mov edi, 127
    mov eax, 60
    syscall
    ud2
91: mov edi, [rsp]
    mov eax, 3
    syscall
    mov edi, [rsp + 4]
    mov eax, 3
    syscall
90: mov eax, -1
99: add rsp, 160
    pop r13
    pop r12
    pop rbx
    ret

# copy one proc slot: rdi src esi len edx slot -> eax 1/0 (len 0..4096 no NUL)
copy_proc_slot:
    test esi, esi
    js 8f
    cmp esi, 4096
    ja 8f
    test rdi, rdi
    jne 1f
    test esi, esi
    jne 8f
1:  xor ecx, ecx
2:  cmp ecx, esi
    jae 3f
    cmp byte ptr [rdi + rcx], 0
    je 8f
    inc ecx
    jmp 2b
3:  lea rax, [rip + STATE + 4330496]
    mov ecx, edx
    imul rcx, rcx, 4097
    add rax, rcx
    push rax
    push rsi
    mov rdx, rsi
    mov rsi, rdi
    mov rdi, rax
    call h_memcpy
    pop rcx
    pop rax
    mov byte ptr [rax + rcx], 0
    mov eax, 1
    ret
8:  xor eax, eax
    ret

# Shared validation/copy for run/run4. Stack args (ptr,len) pairs are
# passed by wrappers in registers rdi.. ; here custom: rdi path esi plen
# rdx arg1 ecx len1 r8 arg2 r9 len2, stack: len3? -- too messy.
# Wrappers below do their own copying then call process_exec.

nirmal_process_run:
    # rdi path esi plen rdx arg ecx alen
    push rbx
    push r12
    push r13
    mov rbx, rdx
    mov r12d, ecx
    test esi, esi
    jle 90f
    cmp esi, 4096
    ja 90f
    xor edx, edx
    call copy_proc_slot
    test eax, eax
    je 90f
    mov rdi, rbx
    mov esi, r12d
    mov edx, 1
    call copy_proc_slot
    test eax, eax
    je 90f
    xor edi, edi
    test r12d, r12d
    je 1f
    mov edi, 1
1:  call process_exec
    jmp 99f
90: mov eax, -1
99: pop r13
    pop r12
    pop rbx
    ret

nirmal_process_run4:
    # rdi path esi plen rdx a1 ecx l1 r8 a2 r9 l2 [rsp+8] a3 [rsp+16] l3
    # [rsp+24] a4 [rsp+32] l4
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov rbx, rdx
    mov r12d, ecx
    mov r13, r8
    mov r14d, r9d
    test esi, esi
    jle 90f
    cmp esi, 4096
    ja 90f
    xor edx, edx
    call copy_proc_slot
    test eax, eax
    je 90f
    # validate gap rule + copy each
    xor r15d, r15d
    mov rdi, rbx
    mov esi, r12d
    mov edx, 1
    call copy_proc_slot
    test eax, eax
    je 90f
    test r12d, r12d
    je 1f
    mov r15d, 1
1:  mov rdi, r13
    mov esi, r14d
    mov edx, 2
    call copy_proc_slot
    test eax, eax
    je 90f
    test r14d, r14d
    je 2f
    test r12d, r12d
    je 90f
    mov r15d, 2
2:  mov rdi, [rsp + 48]
    mov esi, [rsp + 56]
    mov edx, 3
    call copy_proc_slot
    test eax, eax
    je 90f
    cmp dword ptr [rsp + 56], 0
    je 3f
    test r14d, r14d
    je 90f
    mov r15d, 3
3:  mov rdi, [rsp + 64]
    mov esi, [rsp + 72]
    mov edx, 4
    call copy_proc_slot
    test eax, eax
    je 90f
    cmp dword ptr [rsp + 72], 0
    je 4f
    cmp dword ptr [rsp + 56], 0
    je 90f
    mov r15d, 4
4:  mov edi, r15d
    call process_exec
    jmp 99f
90: mov eax, -1
99: pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# ---- net ----
# net_socket_ok(edi fd) -> eax 1/0
net_socket_ok:
    test edi, edi
    js 8f
    push rbx
    sub rsp, 48
    mov ebx, edi
    mov dword ptr [rsp + 32], 4
    mov rdi, rbx
    mov esi, 1
    mov edx, 3
    lea r10, [rsp + 16]
    lea r8, [rsp + 32]
    mov eax, 55
    syscall
    test rax, rax
    jne 7f
    cmp dword ptr [rsp + 32], 4
    jne 7f
    cmp dword ptr [rsp + 16], 1
    je 61f
    cmp dword ptr [rsp + 16], 2
    jne 7f
61:
    mov dword ptr [rsp + 32], 16
    mov rdi, rbx
    mov rsi, rsp
    lea rdx, [rsp + 32]
    mov eax, 51
    syscall
    test rax, rax
    jne 7f
    cmp dword ptr [rsp + 32], 16
    jne 7f
    cmp word ptr [rsp], 2
    jne 7f
    mov eax, 1
    jmp 9f
7:  xor eax, eax
9:  add rsp, 48
    pop rbx
    ret
8:  xor eax, eax
    ret

# net_wait(edi fd, esi events, rdx deadline_ms) -> eax 1 ready 0 timeout -1 err
net_wait:
    push rbx
    push r12
    push r13
    sub rsp, 24
    mov ebx, edi
    mov r12d, esi
    mov r13, rdx
1:  call now_ms
    cmp rax, -1
    je 8f
    mov rcx, r13
    sub rcx, rax
    mov [rsp], ebx
    mov [rsp + 4], r12w
    mov word ptr [rsp + 6], 0
    mov rdi, rsp
    mov esi, 1
    mov rdx, rcx
    test rcx, rcx
    jg 2f
    xor edx, edx
2:  mov eax, 7
    syscall
    cmp rax, -4
    je 3f
    test rax, rax
    je 7f
    jl 8f
    movzx eax, word ptr [rsp + 6]
    test eax, 32
    jne 8f
    mov ecx, r12d
    or ecx, 24
    test eax, ecx
    jne 6f
    cmp qword ptr [rsp + 8], 0
    # remain<=0 check: recompute
    call now_ms
    cmp rax, r13
    jae 7f
    jmp 1b
3:  call now_ms
    cmp rax, -1
    je 8f
    cmp rax, r13
    jae 7f
    jmp 1b
6:  mov eax, 1
    jmp 9f
7:  xor eax, eax
    jmp 9f
8:  mov eax, -1
9:  add rsp, 24
    pop r13
    pop r12
    pop rbx
    ret

# deadline(edi timeout) -> rax deadline or -1 ; validates range first by caller
net_deadline:
    push rbx
    mov ebx, edi
    call now_ms
    cmp rax, -1
    je 1f
    add rax, rbx
1:  pop rbx
    ret

timeout_ok:
    test edi, edi
    js 1f
    cmp edi, 3600000
    ja 1f
    mov eax, 1
    ret
1:  xor eax, eax
    ret

nirmal_net_listen:
    test edi, edi
    js 8f
    cmp edi, 65535
    ja 8f
    push rbx
    push r12
    sub rsp, 32
    mov ebx, edi
    mov edi, 2
    mov esi, 0x80801
    xor edx, edx
    mov eax, 41
    syscall
    test rax, rax
    js 7f
    mov r12, rax
    mov word ptr [rsp], 2
    mov eax, ebx
    xchg al, ah
    mov [rsp + 2], ax
    mov dword ptr [rsp + 4], 0x0100007f
    mov qword ptr [rsp + 8], 0
    mov rdi, r12
    mov rsi, rsp
    mov edx, 16
    mov eax, 49
    syscall
    test rax, rax
    jne 6f
    mov rdi, r12
    mov esi, 16
    mov eax, 50
    syscall
    test rax, rax
    jne 6f
    mov rax, r12
    jmp 9f
6:  mov rdi, r12
    mov eax, 3
    syscall
7:  mov eax, -1
9:  add rsp, 32
    pop r12
    pop rbx
    ret
8:  mov eax, -1
    ret

nirmal_net_port:
    push rbx
    sub rsp, 32
    mov ebx, edi
    call net_socket_ok
    test eax, eax
    je 8f
    mov dword ptr [rsp + 16], 16
    mov edi, ebx
    mov rsi, rsp
    lea rdx, [rsp + 16]
    mov eax, 51
    syscall
    test rax, rax
    jne 8f
    cmp dword ptr [rsp + 16], 16
    jne 8f
    movzx eax, word ptr [rsp + 2]
    xchg al, ah
    test eax, eax
    je 8f
    jmp 9f
8:  mov eax, -1
9:  add rsp, 32
    pop rbx
    ret

nirmal_net_accept:
    push rbx
    push r12
    push r13
    sub rsp, 32
    mov ebx, edi
    mov r12d, esi
    call net_socket_ok
    test eax, eax
    je 90f
    mov edi, r12d
    call timeout_ok
    test eax, eax
    je 90f
    mov edi, ebx
    mov esi, 3
    xor edx, edx
    mov eax, 72
    syscall
    test rax, rax
    js 90f
    test eax, 0x800
    je 90f
    mov dword ptr [rsp + 16], 4
    mov edi, ebx
    mov esi, 1
    mov edx, 30
    lea r10, [rsp + 8]
    lea r8, [rsp + 16]
    mov eax, 55
    syscall
    test rax, rax
    jne 90f
    cmp dword ptr [rsp + 8], 0
    je 90f
    mov edi, r12d
    call net_deadline
    cmp rax, -1
    je 90f
    mov r13, rax
1:  mov edi, ebx
    mov esi, 1
    mov rdx, r13
    call net_wait
    cmp eax, 1
    jne 90f
    mov edi, ebx
    xor esi, esi
    xor edx, edx
    mov r10d, 0x80000
    mov eax, 288
    syscall
    test rax, rax
    jns 99f
    cmp rax, -4
    je 2f
    cmp rax, -11
    je 2f
    jmp 90f
2:  call now_ms
    cmp rax, -1
    je 90f
    cmp rax, r13
    jae 90f
    jmp 1b
90: mov eax, -1
99: add rsp, 32
    pop r13
    pop r12
    pop rbx
    ret

nirmal_net_connect:
    test edi, edi
    jle 90f
    cmp edi, 65535
    ja 90f
    push rbx
    push r12
    push r13
    push r14
    sub rsp, 48
    mov ebx, edi
    mov r12d, esi
    mov edi, esi
    call timeout_ok
    test eax, eax
    je 91f
    mov edi, 2
    mov esi, 0x80001
    xor edx, edx
    mov eax, 41
    syscall
    test rax, rax
    js 91f
    mov r13, rax
    mov rdi, rax
    mov esi, 3
    xor edx, edx
    mov eax, 72
    syscall
    test rax, rax
    js 92f
    mov r14, rax
    mov rdi, r13
    mov esi, 4
    mov rdx, r14
    or rdx, 0x800
    mov eax, 72
    syscall
    test rax, rax
    jne 92f
    mov word ptr [rsp], 2
    mov eax, ebx
    xchg al, ah
    mov [rsp + 2], ax
    mov dword ptr [rsp + 4], 0x0100007f
    mov qword ptr [rsp + 8], 0
    mov rdi, r13
    mov rsi, rsp
    mov edx, 16
    mov eax, 42
    syscall
    test rax, rax
    je 5f
    cmp rax, -115
    jne 92f
    mov edi, r12d
    call net_deadline
    cmp rax, -1
    je 92f
    mov edi, r13d
    mov esi, 4
    mov rdx, rax
    call net_wait
    cmp eax, 1
    jne 92f
    mov dword ptr [rsp + 32], 4
    mov rdi, r13
    mov esi, 1
    mov edx, 4
    lea r10, [rsp + 24]
    lea r8, [rsp + 32]
    mov eax, 55
    syscall
    test rax, rax
    jne 92f
    cmp dword ptr [rsp + 24], 0
    jne 92f
5:  mov rdi, r13
    mov esi, 4
    mov rdx, r14
    mov eax, 72
    syscall
    test rax, rax
    jne 92f
    mov edi, r13d
    call net_socket_ok
    test eax, eax
    je 92f
    mov rax, r13
    jmp 99f
92: mov rdi, r13
    mov eax, 3
    syscall
91: mov eax, -1
99: add rsp, 48
    pop r14
    pop r13
    pop r12
    pop rbx
    ret
90: mov eax, -1
    ret

nirmal_net_send:
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 16
    mov [rsp], edi
    mov r12, rsi
    mov r13d, edx
    mov r14d, ecx
    call net_socket_ok
    test eax, eax
    je 90f
    test r12, r12
    je 90f
    cmp r13d, 1
    jl 90f
    cmp r13d, 65536
    ja 90f
    mov edi, r14d
    call timeout_ok
    test eax, eax
    je 90f
    mov edi, r14d
    call net_deadline
    cmp rax, -1
    je 90f
    mov r15, rax
    xor ebx, ebx
1:  cmp ebx, r13d
    jae 6f
    mov edi, [rsp]
    mov esi, 4
    mov rdx, r15
    call net_wait
    cmp eax, 1
    jne 90f
    mov edi, [rsp]
    lea rsi, [r12 + rbx]
    mov edx, r13d
    sub edx, ebx
    mov r10d, 0x4040
    xor r8d, r8d
    xor r9d, r9d
    mov eax, 44
    syscall
    cmp rax, -4
    je 2f
    cmp rax, -11
    je 2f
    test rax, rax
    jle 90f
    add rbx, rax
    cmp ebx, r13d
    jae 6f
2:  call now_ms
    cmp rax, -1
    je 90f
    cmp rax, r15
    jae 90f
    jmp 1b
6:  mov eax, r13d
    jmp 99f
90: mov eax, -1
99: add rsp, 16
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# net_slot -> rax index 0..63 for this thread (allocates), or -1
net_slot:
    push rbx
    push r12
    mov eax, 186
    syscall
    mov rbx, rax
    mov edi, 28
    call lock_state
    lea r12, [rip + STATE + 64]
    xor ecx, ecx
1:  cmp ecx, 64
    jae 5f
    cmp [r12 + rcx*8], rbx
    je 6f
    inc ecx
    jmp 1b
5:  xor ecx, ecx
2:  cmp ecx, 64
    jae 8f
    cmp qword ptr [r12 + rcx*8], 0
    je 3f
    inc ecx
    jmp 2b
3:  mov [r12 + rcx*8], rbx
6:  mov eax, ecx
    push rax
    mov edi, 28
    call unlock_state
    pop rax
    pop r12
    pop rbx
    ret
8:  mov edi, 28
    call unlock_state
    mov rax, -1
    pop r12
    pop rbx
    ret

nirmal_net_recv:
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 16
    mov [rsp], edi
    mov r12d, esi
    mov r13d, edx
    call net_slot
    cmp rax, -1
    je 90f
    mov r14, rax
    lea rcx, [rip + STATE + 576]
    mov dword ptr [rcx + r14*4], 0
    mov edi, [rsp]
    call net_socket_ok
    test eax, eax
    je 90f
    cmp r12d, 1
    jl 90f
    cmp r12d, 65536
    ja 90f
    mov edi, r13d
    call timeout_ok
    test eax, eax
    je 90f
    mov edi, r13d
    call net_deadline
    cmp rax, -1
    je 90f
    mov r15, rax
1:  mov edi, [rsp]
    mov esi, 1
    mov rdx, r15
    call net_wait
    cmp eax, 1
    jne 90f
    lea rsi, [rip + STATE + 131072]
    mov rax, r14
    imul rax, rax, 65536
    add rsi, rax
    mov edi, [rsp]
    mov edx, r12d
    mov r10d, 0x40
    xor r8d, r8d
    xor r9d, r9d
    mov eax, 45
    syscall
    cmp rax, -4
    je 2f
    cmp rax, -11
    je 2f
    test rax, rax
    jl 90f
    lea rcx, [rip + STATE + 576]
    mov [rcx + r14*4], eax
    jmp 99f
2:  call now_ms
    cmp rax, -1
    je 90f
    cmp rax, r15
    jae 90f
    jmp 1b
90: mov eax, -1
99: add rsp, 16
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

nirmal_net_byte:
    push rbx
    mov ebx, edi
    call net_slot
    cmp rax, -1
    je 8f
    lea rcx, [rip + STATE + 576]
    cmp ebx, 0
    jl 8f
    cmp ebx, [rcx + rax*4]
    jae 8f
    lea rcx, [rip + STATE + 131072]
    imul rax, rax, 65536
    add rcx, rax
    movzx eax, byte ptr [rcx + rbx]
    pop rbx
    ret
8:  mov eax, -1
    pop rbx
    ret

nirmal_net_close:
    push rbx
    mov ebx, edi
    call net_socket_ok
    test eax, eax
    je 8f
    mov edi, ebx
    mov eax, 3
    syscall
    test rax, rax
    jne 8f
    xor eax, eax
    pop rbx
    ret
8:  mov eax, -1
    pop rbx
    ret

# ---- threads ----
# control block (mmap 4096): 0 tid word (cleartid), 8 stack base, 16 stack len
pthread_create:
    # rdi thread_out rsi attr rdx start rcx arg
    test rdi, rdi
    je 90f
    test rdx, rdx
    je 90f
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov rbx, rdi
    mov r12, rdx
    mov r13, rcx
    mov edi, 4096
    call mmap_anon
    test rax, rax
    je 91f
    mov r14, rax
    mov edi, 8388608
    call mmap_anon
    test rax, rax
    je 92f
    mov r15, rax
    mov dword ptr [r14], 1
    mov [r14 + 8], rax
    mov qword ptr [r14 + 16], 8388608
    lea rax, [r15 + 8388608 - 32]
    mov [rax], r12
    mov [rax + 8], r13
    mov [rax + 16], r14
    # clone(flags, stack, parent_tid, child_tid, tls)
    mov edi, 0x250f00
    lea rsi, [r15 + 8388608 - 32]
    xor edx, edx
    mov r10, r14
    xor r8d, r8d
    mov eax, 56
    syscall
    test rax, rax
    je 1f
    js 93f
    mov [rbx], r14
    xor eax, eax
    jmp 99f
1:  # child: rsp = stack top-32, [rsp]=start [rsp+8]=arg
    mov rdi, [rsp + 8]
    call qword ptr [rsp]
    xor edi, edi
    mov eax, 60
    syscall
    ud2
93: mov rdi, r15
    mov esi, 8388608
    mov eax, 11
    syscall
92: mov rdi, r14
    mov esi, 4096
    mov eax, 11
    syscall
91: mov eax, 11
    jmp 99f
90: mov eax, 22
    ret
99: pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

pthread_join:
    # rdi handle rsi retval_out (ignored, must be null or writable; we store 0)
    test rdi, rdi
    je 90f
    push rbx
    push r12
    mov rbx, rdi
    mov r12, rsi
1:  mov eax, [rbx]
    test eax, eax
    je 2f
    mov rdi, rbx
    xor esi, esi
    mov edx, eax
    xor r10d, r10d
    mov eax, 202
    syscall
    jmp 1b
2:  test r12, r12
    je 3f
    mov qword ptr [r12], 0
3:  mov rdi, [rbx + 8]
    mov rsi, [rbx + 16]
    mov eax, 11
    syscall
    mov rdi, rbx
    mov esi, 4096
    mov eax, 11
    syscall
    xor eax, eax
    pop r12
    pop rbx
    ret
90: mov eax, 22
    ret

# ---- malloc/free: free-list over mmap arena, 16-byte header ----
malloc:
    test rdi, rdi
    jle 1f
    cmp rdi, 1073741824
    ja 90f
    jmp 2f
1:  mov edi, 16
2:  add rdi, 15
    and rdi, -16
    push rbx
    push r12
    mov rbx, rdi
    mov edi, 32
    call lock_state
    lea r12, [rip + STATE + 40]
    mov rax, [r12]
    xor ecx, ecx
3:  test rax, rax
    je 4f
    cmp [rax], rbx
    jae 5f
    mov rcx, rax
    mov rax, [rax + 8]
    jmp 3b
5:  mov rdx, [rax + 8]
    test rcx, rcx
    je 51f
    mov [rcx + 8], rdx
    jmp 52f
51: mov [r12], rdx
52: lea rax, [rax + 16]
    push rax
    mov edi, 32
    call unlock_state
    pop rax
    pop r12
    pop rbx
    ret
4:  mov rax, [rip + STATE + 48]
    mov rcx, [rip + STATE + 56]
    lea rdx, [rax + rbx + 16]
    cmp rdx, rcx
    jbe 6f
    mov rdi, rbx
    add rdi, 1048576
    and rdi, -4096
    push rdi
    call mmap_anon
    pop rcx
    test rax, rax
    je 91f
    mov [rip + STATE + 48], rax
    lea rdx, [rax + rcx]
    mov [rip + STATE + 56], rdx
    lea rdx, [rax + rbx + 16]
6:  mov [rax], rbx
    mov [rip + STATE + 48], rdx
    lea rax, [rax + 16]
    push rax
    mov edi, 32
    call unlock_state
    pop rax
    pop r12
    pop rbx
    ret
91: mov edi, 32
    call unlock_state
    xor eax, eax
    pop r12
    pop rbx
    ret
90: xor eax, eax
    ret

free:
    test rdi, rdi
    je 9f
    lea rax, [rdi - 16]
    push rax
    mov edi, 32
    call lock_state
    pop rax
    lea rcx, [rip + STATE + 40]
    mov rdx, [rcx]
    mov [rax + 8], rdx
    mov [rcx], rax
    mov edi, 32
    call unlock_state
9:  ret


# ---- slice C4: non-loopback TCP, UDP, binary IO, run8 ----
# ip halves: hi = a*256+b, lo = c*256+d (each 0..65535)
nirmal_net_connect_ip:
    test edi, edi
    js 90f
    cmp edi, 65535
    ja 90f
    test esi, esi
    js 90f
    cmp esi, 65535
    ja 90f
    test edx, edx
    jle 90f
    cmp edx, 65535
    ja 90f
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 48
    mov ebx, edi
    mov r12d, esi
    mov r15d, edx
    mov edi, ecx
    mov [rsp + 40], ecx
    call timeout_ok
    test eax, eax
    je 91f
    mov edi, 2
    mov esi, 0x80001
    xor edx, edx
    mov eax, 41
    syscall
    test rax, rax
    js 91f
    mov r13, rax
    mov rdi, rax
    mov esi, 3
    xor edx, edx
    mov eax, 72
    syscall
    test rax, rax
    js 92f
    mov r14, rax
    mov rdi, r13
    mov esi, 4
    mov rdx, r14
    or rdx, 0x800
    mov eax, 72
    syscall
    test rax, rax
    jne 92f
    mov word ptr [rsp], 2
    mov eax, r15d
    xchg al, ah
    mov [rsp + 2], ax
    mov eax, ebx
    shr eax, 8
    mov [rsp + 4], al
    mov [rsp + 5], bl
    mov eax, r12d
    shr eax, 8
    mov [rsp + 6], al
    mov [rsp + 7], r12b
    mov qword ptr [rsp + 8], 0
    mov rdi, r13
    mov rsi, rsp
    mov edx, 16
    mov eax, 42
    syscall
    test rax, rax
    je 5f
    cmp rax, -115
    jne 92f
    mov edi, [rsp + 40]
    call net_deadline
    cmp rax, -1
    je 92f
    mov edi, r13d
    mov esi, 4
    mov rdx, rax
    call net_wait
    cmp eax, 1
    jne 92f
    mov dword ptr [rsp + 32], 4
    mov rdi, r13
    mov esi, 1
    mov edx, 4
    lea r10, [rsp + 24]
    lea r8, [rsp + 32]
    mov eax, 55
    syscall
    test rax, rax
    jne 92f
    cmp dword ptr [rsp + 24], 0
    jne 92f
5:  mov rdi, r13
    mov esi, 4
    mov rdx, r14
    mov eax, 72
    syscall
    test rax, rax
    jne 92f
    mov edi, r13d
    call net_socket_ok
    test eax, eax
    je 92f
    mov rax, r13
    jmp 99f
92: mov rdi, r13
    mov eax, 3
    syscall
91: mov eax, -1
99: add rsp, 48
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret
90: mov eax, -1
    ret

nirmal_net_udp_bind:
    test edi, edi
    js 8f
    cmp edi, 65535
    ja 8f
    push rbx
    push r12
    sub rsp, 32
    mov ebx, edi
    mov edi, 2
    mov esi, 0x80802
    xor edx, edx
    mov eax, 41
    syscall
    test rax, rax
    js 7f
    mov r12, rax
    mov word ptr [rsp], 2
    mov eax, ebx
    xchg al, ah
    mov [rsp + 2], ax
    mov dword ptr [rsp + 4], 0
    mov qword ptr [rsp + 8], 0
    mov rdi, r12
    mov rsi, rsp
    mov edx, 16
    mov eax, 49
    syscall
    test rax, rax
    jne 6f
    mov rax, r12
    jmp 9f
6:  mov rdi, r12
    mov eax, 3
    syscall
7:  mov eax, -1
9:  add rsp, 32
    pop r12
    pop rbx
    ret
8:  mov eax, -1
    ret

# udp_send(fd,hi,lo,port,ptr,len,timeout) one datagram
nirmal_net_udp_send:
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 48
    mov [rsp + 32], edi
    mov ebx, esi
    mov r12d, edx
    mov r13d, ecx
    mov r14, r8
    mov r15d, r9d
    mov eax, [rsp + 96]
    mov [rsp + 36], eax
    call net_socket_ok
    test eax, eax
    je 90f
    test ebx, ebx
    js 90f
    cmp ebx, 65535
    ja 90f
    test r12d, r12d
    js 90f
    cmp r12d, 65535
    ja 90f
    test r13d, r13d
    jle 90f
    cmp r13d, 65535
    ja 90f
    test r14, r14
    je 90f
    cmp r15d, 1
    jl 90f
    cmp r15d, 65536
    ja 90f
    mov edi, [rsp + 36]
    call timeout_ok
    test eax, eax
    je 90f
    mov edi, [rsp + 36]
    call net_deadline
    cmp rax, -1
    je 90f
    mov [rsp + 40], rax
    mov word ptr [rsp], 2
    mov eax, r13d
    xchg al, ah
    mov [rsp + 2], ax
    mov eax, ebx
    shr eax, 8
    mov [rsp + 4], al
    mov [rsp + 5], bl
    mov eax, r12d
    shr eax, 8
    mov [rsp + 6], al
    mov [rsp + 7], r12b
    mov qword ptr [rsp + 8], 0
1:  mov edi, [rsp + 32]
    mov esi, 4
    mov rdx, [rsp + 40]
    call net_wait
    cmp eax, 1
    jne 90f
    mov edi, [rsp + 32]
    mov rsi, r14
    mov edx, r15d
    mov r10d, 0x4040
    mov r8, rsp
    mov r9d, 16
    mov eax, 44
    syscall
    cmp rax, -4
    je 2f
    cmp rax, -11
    je 2f
    cmp eax, r15d
    jne 90f
    mov eax, r15d
    jmp 99f
2:  call now_ms
    cmp rax, -1
    je 90f
    cmp rax, [rsp + 40]
    jae 90f
    jmp 1b
90: mov eax, -1
99: add rsp, 48
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# udp_recv(fd,max,timeout) datagram into thread net buf
nirmal_net_udp_recv:
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 48
    mov [rsp + 32], edi
    mov r12d, esi
    mov r13d, edx
    call net_slot
    cmp rax, -1
    je 90f
    mov r14, rax
    lea rcx, [rip + STATE + 576]
    mov dword ptr [rcx + r14*4], 0
    lea rcx, [rip + STATE + 4329472]
    mov qword ptr [rcx + r14*8], 0
    mov edi, [rsp + 32]
    call net_socket_ok
    test eax, eax
    je 90f
    cmp r12d, 1
    jl 90f
    cmp r12d, 65536
    ja 90f
    mov edi, r13d
    call timeout_ok
    test eax, eax
    je 90f
    mov edi, r13d
    call net_deadline
    cmp rax, -1
    je 90f
    mov r15, rax
1:  mov edi, [rsp + 32]
    mov esi, 1
    mov rdx, r15
    call net_wait
    cmp eax, 1
    jne 90f
    lea rsi, [rip + STATE + 131072]
    mov rax, r14
    imul rax, rax, 65536
    add rsi, rax
    mov dword ptr [rsp + 16], 16
    mov edi, [rsp + 32]
    mov edx, r12d
    mov r10d, 0x40
    mov r8, rsp
    lea r9, [rsp + 16]
    mov eax, 45
    syscall
    cmp rax, -4
    je 2f
    cmp rax, -11
    je 2f
    test rax, rax
    jl 90f
    lea rcx, [rip + STATE + 576]
    mov [rcx + r14*4], eax
    mov ebx, eax
    lea rcx, [rip + STATE + 4329472]
    mov eax, [rsp + 4]
    mov [rcx + r14*8], eax
    movzx eax, word ptr [rsp + 2]
    xchg al, ah
    mov [rcx + r14*8 + 4], ax
    mov eax, ebx
    jmp 99f
2:  call now_ms
    cmp rax, -1
    je 90f
    cmp rax, r15
    jae 90f
    jmp 1b
90: mov eax, -1
99: add rsp, 48
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# udp_sender(which) 0 hi 1 lo 2 port, or -1
nirmal_net_udp_sender:
    push rbx
    mov ebx, edi
    call net_slot
    cmp rax, -1
    je 8f
    lea rcx, [rip + STATE + 4329472]
    lea rcx, [rcx + rax*8]
    cmp ebx, 2
    je 2f
    cmp ebx, 1
    je 1f
    test ebx, ebx
    jne 8f
    movzx eax, byte ptr [rcx]
    shl eax, 8
    movzx edx, byte ptr [rcx + 1]
    or eax, edx
    jmp 9f
1:  movzx eax, byte ptr [rcx + 2]
    shl eax, 8
    movzx edx, byte ptr [rcx + 3]
    or eax, edx
    jmp 9f
2:  movzx eax, word ptr [rcx + 4]
    test eax, eax
    je 8f
9:  pop rbx
    ret
8:  mov eax, -1
    pop rbx
    ret

# bin_read(path,len,out) -> ptr, arbitrary bytes, empty ok
nirmal_bin_read:
    mov dword ptr [rdx], 0
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov rbx, rdx
    lea rdx, [rip + STATE + 1024]
    call copy_path
    test eax, eax
    je 90f
    lea rdi, [rip + STATE + 1024]
    xor esi, esi
    xor edx, edx
    mov eax, 2
    syscall
    test rax, rax
    js 90f
    mov r12, rax
    mov r13d, 65536
    mov rdi, r13
    call mmap_anon
    test rax, rax
    je 91f
    mov r14, rax
    xor r15d, r15d
1:  cmp r15, r13
    jb 2f
    cmp r13, 268435456
    jae 92f
    lea rdi, [r13*2]
    call mmap_anon
    test rax, rax
    je 92f
    mov rdi, rax
    mov rsi, r14
    mov rdx, r15
    push rax
    call h_memcpy
    pop rax
    push rax
    mov rdi, r14
    mov rsi, r13
    mov eax, 11
    syscall
    pop r14
    add r13, r13
2:  mov rdi, r12
    lea rsi, [r14 + r15]
    mov rdx, r13
    sub rdx, r15
    xor eax, eax
    syscall
    cmp rax, -4
    je 2b
    test rax, rax
    je 3f
    jl 92f
    add r15, rax
    jmp 1b
3:  mov rdi, r12
    mov eax, 3
    syscall
    mov [rbx], r15d
    mov rax, r14
    jmp 99f
90: call empty_text
    jmp 99f
91: mov rdi, r12
    mov eax, 3
    syscall
    call empty_text
    jmp 99f
92: mov rdi, r12
    mov eax, 3
    syscall
    mov rdi, r14
    mov rsi, r13
    mov eax, 11
    syscall
    call empty_text
99: pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# bin_stage(byte) -> staged len or -1 (cap 256MiB)
nirmal_bin_stage:
    test edi, edi
    js 90f
    cmp edi, 255
    ja 90f
    push rbx
    push r12
    push r13
    mov ebx, edi
    lea r12, [rip + STATE + 4329984]
    mov rax, [r12 + 8]
    cmp rax, [r12 + 16]
    jb 5f
    mov r13, [r12 + 16]
    test r13, r13
    jne 1f
    mov r13d, 65536
    jmp 2f
1:  cmp r13, 268435456
    jae 91f
    add r13, r13
2:  mov rdi, r13
    call mmap_anon
    test rax, rax
    je 91f
    mov rdi, rax
    mov rsi, [r12]
    mov rdx, [r12 + 8]
    test rsi, rsi
    je 3f
    push rax
    call h_memcpy
    pop rax
    push rax
    mov rdi, [r12]
    mov rsi, [r12 + 16]
    mov eax, 11
    syscall
    pop rax
3:  mov [r12], rax
    mov [r12 + 16], r13
5:  mov rax, [r12]
    mov rcx, [r12 + 8]
    mov [rax + rcx], bl
    inc rcx
    mov [r12 + 8], rcx
    mov eax, ecx
    pop r13
    pop r12
    pop rbx
    ret
91: pop r13
    pop r12
    pop rbx
90: mov eax, -1
    ret

# bin_write(path,len,append) staged bytes -> len or -1
nirmal_bin_write:
    mov r8d, edx
    lea rax, [rip + STATE + 4329984]
    mov rcx, [rax + 8]
    mov rdx, [rax]
    test rdx, rdx
    jne 1f
    lea rdx, [rip + STATE + 900]
1:  test r8d, r8d
    jne 2f
    jmp nirmal_write_file
2:  jmp nirmal_append_file

nirmal_bin_clear:
    lea rax, [rip + STATE + 4329984]
    mov qword ptr [rax + 8], 0
    xor eax, eax
    ret

# process_run8(path,plen, a1,l1 .. a8,l8) gap rule like run4
nirmal_process_run8:
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, 16
    mov [rsp], rdx
    mov [rsp + 8], ecx
    mov rbx, r8
    mov r12d, r9d
    test esi, esi
    jle 90f
    cmp esi, 4096
    ja 90f
    xor edx, edx
    call copy_proc_slot
    test eax, eax
    je 90f
    xor r15d, r15d
    # arg1 slot1
    mov rdi, [rsp]
    mov esi, [rsp + 8]
    mov edx, 1
    call copy_proc_slot
    test eax, eax
    je 90f
    cmp dword ptr [rsp + 8], 0
    je 1f
    mov r15d, 1
1:  mov rdi, rbx
    mov esi, r12d
    mov edx, 2
    call copy_proc_slot
    test eax, eax
    je 90f
    test r12d, r12d
    je 2f
    cmp dword ptr [rsp + 8], 0
    je 90f
    mov r15d, 2
2:  # stack args a3..a8 at rsp+64.. (16 frame+40 pushes+8 ret)
    lea r13, [rsp + 64]
    mov r14d, 3
3:  cmp r14d, 8
    ja 4f
    mov rdi, [r13]
    mov esi, [r13 + 8]
    mov edx, r14d
    call copy_proc_slot
    test eax, eax
    je 90f
    cmp dword ptr [r13 + 8], 0
    je 31f
    cmp r15d, r14d
    jae 31f
    lea eax, [r14 - 1]
    cmp r15d, eax
    jne 90f
    mov r15d, r14d
31: add r13, 16
    inc r14d
    jmp 3b
4:  mov edi, r15d
    call process_exec
    jmp 99f
90: mov eax, -1
99: add rsp, 16
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

# bin_text(out_len) -> ptr to staged bytes as text view
nirmal_bin_text:
    lea rax, [rip + STATE + 4329984]
    mov rcx, [rax + 8]
    mov [rdi], ecx
    mov rax, [rax]
    test rax, rax
    jne 1f
    lea rax, [rip + STATE + 900]
1:  ret

# bin_exists(path,len) -> 1 if openable regular readable, else 0
nirmal_bin_exists:
    push rbx
    lea rdx, [rip + STATE + 1024]
    call copy_path
    test eax, eax
    je 8f
    lea rdi, [rip + STATE + 1024]
    xor esi, esi
    xor edx, edx
    mov eax, 2
    syscall
    test rax, rax
    js 8f
    mov rdi, rax
    mov eax, 3
    syscall
    mov eax, 1
    pop rbx
    ret
8:  xor eax, eax
    pop rbx
    ret

# bin_chunk(path,len,offset,cap,out_len) -> ptr to at most
# cap bytes at offset (cap 1..1048576, offset >= 0);
# *out_len = bytes read (0 at EOF), -1 on error. Chunked
# file IO for files past the whole-file read cap.
nirmal_bin_chunk:
    mov dword ptr [r8], -1
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov rbx, r8
    mov r13d, ecx
    mov r15d, edx
    test edx, edx
    js 90f
    cmp ecx, 1
    jl 90f
    cmp ecx, 1048576
    ja 90f
    lea rdx, [rip + STATE + 1024]
    call copy_path
    test eax, eax
    je 90f
    lea rdi, [rip + STATE + 1024]
    xor esi, esi
    xor edx, edx
    mov eax, 2
    syscall
    test rax, rax
    js 90f
    mov r12, rax
    mov rdi, r12
    mov esi, r15d
    xor edx, edx
    mov eax, 8
    syscall
    cmp rax, r15
    jne 91f
    mov rdi, r13
    call mmap_anon
    test rax, rax
    je 91f
    mov r14, rax
    xor r15d, r15d
1:  cmp r15, r13
    jae 3f
    mov rdi, r12
    lea rsi, [r14 + r15]
    mov rdx, r13
    sub rdx, r15
    xor eax, eax
    syscall
    cmp rax, -4
    je 1b
    test rax, rax
    je 3f
    jl 92f
    add r15, rax
    jmp 1b
3:  mov rdi, r12
    mov eax, 3
    syscall
    mov [rbx], r15d
    mov rax, r14
    jmp 99f
92: mov rdi, r14
    mov rsi, r13
    mov eax, 11
    syscall
91: mov rdi, r12
    mov eax, 3
    syscall
90: call empty_text
99: pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret
