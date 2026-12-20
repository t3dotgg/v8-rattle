// The ways between machine code that V8 makes and Rattle's plain functions. `machine_code.rs` explains and uses them.
//
// A plain `fn` takes words in the registers that C uses and gives up to two back in rax and rdx, and it keeps what C keeps. What is
// different:
//   - A pointer to it is the address of a record, with the code's address in the word before. r10 has to hold that pointer in the call.
//   - A call through a pointer passes floats as words.
//   - r14 is the distance to this thread's own thread locals. It stays the same as long as the thread lives.
//   - r15 is the lowest address that a function may use on the stack. Here it is 0, so there is no such check, as in C++. So a
//     stub works on every stack, also on those of WebAssembly and in a signal handler.
// In a finished program (machine_code.rs, `FREE`) no function needs these three. Then most stubs are never used, and r14 may have anything, so rt_r14
// stays as `rt_prepare_thread` has set it.

.intel_syntax noprefix

// The same numbers are in machine_code.rs.
.set SHORT_STUBS, 4096
.set WORD_STUBS, 4096
.set FLOAT_STUBS, 64
.set OTHER_STUBS, 1024

.section .tdata.rt_r14, "awT", @progbits
.globl rt_r14                            // thread.c sets it as well
.hidden rt_r14
.balign 8
rt_r14: .quad -1                        // a thread that hasn't said it. The main thread's is 0

.section .bss.rt_stubs, "aw", @nobits
.balign 64
rt_functions: .zero 8 * (SHORT_STUBS + WORD_STUBS + FLOAT_STUBS)      // pointers to plain functions, one for each stub
rt_is_free: .zero 8
rt_records: .zero 24 * OTHER_STUBS                      // machine_code.rs: `Other`

.macro begin name
.globl \name
.hidden \name
.type \name, @function
.p2align 4
\name:
.endm

.macro end name
.size \name, . - \name
.endm

// What the tables of frames (`.eh_frame`) say in a library, whose stubs C and C++ call: with them `backtrace()`, gdb and perf find who called. In a program V8's machine code
// needs no stubs, and for all other functions tools/layout/unwind.rs works the tables out from the code. It can't for a row of stubs with one name, nor for rt_edge, where one goes on.
#ifdef RT_LIBRARY
.macro frame what:vararg
  .cfi_\what
.endm
#else
.macro frame what:vararg
.endm
#endif
.macro put word:vararg
  push \word
  frame adjust_cfa_offset 8
.endm
.macro take register
  pop \register
  frame adjust_cfa_offset -8
.endm
.macro save register
  put \register
  frame rel_offset \register, 0
.endm
.macro restore register
  take \register
  frame restore \register
.endm

// This thread's r14. A shared library may be loaded when there is no more room beside the program's own thread locals, so there the loader's function, which
// changes only rax, says where it is.
#ifdef RT_LIBRARY
.macro r14_place
  .att_syntax
  leaq rt_r14@tlsdesc(%rip), %rax
  call *rt_r14@tlscall(%rax)
  .intel_syntax noprefix
.endm
.macro load_r14
  r14_place
  mov r14, fs:[rax]
.endm
.macro store_r14
  r14_place
  mov fs:[rax], r14
.endm
#else
.macro load_r14
  mov r14, fs:[rt_r14@tpoff]
.endm
.macro store_r14
  mov fs:[rt_r14@tpoff], r14
.endm
#endif

// Where C may call a stub before this returns.
.macro keep_r14
  cmp byte ptr [rip + rt_is_free], 0
  jne 9f
  store_r14
9:
.endm

.section .text.rt_stubs, "ax", @progbits

// Leaves the function's pointer in r10 and moves to the next index.
.macro load_function
  .att_syntax
  movq rt_functions + 8 * index(%rip), %r10
  .intel_syntax noprefix
  .set index, index + 1
.endm

// For functions of up to six words, which are all in registers.
.p2align 6
begin rt_short_stubs
.set index, 0
.rept SHORT_STUBS / 64            // each 64 have a table, which has to be read from its start
frame startproc
.rept 64
  .p2align 4
  save r14
  save r15
  put rax                         // only for the stack's alignment
  load_r14
  xor r15d, r15d
  load_function
  call [r10 - 8]
  take rcx
  restore r15
  restore r14
  ret
.endr
frame endproc
.endr
end rt_short_stubs

// For functions of up to ten words. C has the seventh and later ones above the return address, and Rattle wants them there too, so
// they are copied, whether there are any or not. The return address stays where it is: V8 looks for it there.
// Above the return address there may be nothing at all, at the top of one of WebAssembly's stacks. So the words are only read if they lie in
// the return address's page, which is so in 254 of 256 cases.
.p2align 6
begin rt_word_stubs
.rept WORD_STUBS / 64
frame startproc
.rept 64
  .p2align 4
  save r14
  save r15
  put rax
  load_function
  lea eax, [rsp + 48]             // the third word
  test eax, 0xfe0                 // is it at the start of a page, or the one before the last?
  jz rt_edge
  put [rsp + 56]                  // the fourth, and then the others
  put [rsp + 56]
  put [rsp + 56]
  put [rsp + 56]
  load_r14
  xor r15d, r15d
  call [r10 - 8]
  add rsp, 40
  frame adjust_cfa_offset -40
  restore r15
  restore r14
  ret
.endr
frame endproc
.endr
end rt_word_stubs

// The rest of a word stub, if the ninth and tenth words or all four are in the next page. It asks the kernel whether that can be read:
// rt_sigprocmask(-1, page, null, 8) first reads the new mask and then refuses the -1, so it never changes anything. (abseil's
// AddressIsReadable does the same.)
.p2align 4
begin rt_edge
  frame startproc
  frame def_cfa_offset 32
  frame offset r14, -16
  frame offset r15, -24
  put rdi
  put rsi
  put rdx
  put rcx
  put r8
  put r9
  put r10
  lea rsi, [rsp + 104]            // the ninth word
  and rsi, -4096
  mov edi, -1
  xor edx, edx
  mov r10d, 8
  mov eax, 14
  syscall
  take r10
  take r9
  take r8
  take rcx
  take rdx
  take rsi
  take rdi
  cmp eax, -14                    // EFAULT
  je 1f
  put [rsp + 56]
  put [rsp + 56]
  put [rsp + 56]
  put [rsp + 56]
  jmp 3f
1:
  frame def_cfa_offset 32
  sub rsp, 16                     // no ninth and tenth
  frame adjust_cfa_offset 16
  lea eax, [rsp + 48]             // the seventh
  test eax, 0xfff
  jz 2f
  put [rsp + 56]
  put [rsp + 56]
  jmp 3f
2:
  frame def_cfa_offset 48
  sub rsp, 16                     // none at all
  frame adjust_cfa_offset 16
3:
  load_r14
  xor r15d, r15d
  call [r10 - 8]
  add rsp, 40
  frame adjust_cfa_offset -40
  restore r15
  restore r14
  ret
  frame endproc
end rt_edge

// For functions of one or two floats that give a word or a float.
.p2align 6
begin rt_float_stubs
frame startproc
.rept FLOAT_STUBS
  .p2align 6
  save r14
  save r15
  sub rsp, 8
  frame adjust_cfa_offset 8
  load_r14
  xor r15d, r15d
  movq rdi, xmm0
  movq rsi, xmm1
  load_function
  call [r10 - 8]
  movq xmm0, rax
  add rsp, 8
  frame adjust_cfa_offset -8
  restore r15
  restore r14
  ret
.endr
frame endproc
end rt_float_stubs

// For everything else.
.p2align 4
begin rt_other_stubs
.set index, 0
.rept OTHER_STUBS
  .p2align 4
  .att_syntax
  leaq rt_records + 24 * index(%rip), %r11
  .intel_syntax noprefix
  jmp rt_any
  .set index, index + 1
.endr
end rt_other_stubs

.text

// r11: the function, how many arguments it has, and a bit for each of the first 62 that is a float. Bit 63: it gives a float.
begin rt_any
  push rbp
  mov rbp, rsp
  push rbx
  push r12
  push r14
  push r15
  sub rsp, 112                    // the six words and eight floats that came in registers
  mov [rsp], rdi
  mov [rsp + 8], rsi
  mov [rsp + 16], rdx
  mov [rsp + 24], rcx
  mov [rsp + 32], r8
  mov [rsp + 40], r9
  movsd [rsp + 48], xmm0
  movsd [rsp + 56], xmm1
  movsd [rsp + 64], xmm2
  movsd [rsp + 72], xmm3
  movsd [rsp + 80], xmm4
  movsd [rsp + 88], xmm5
  movsd [rsp + 96], xmm6
  movsd [rsp + 104], xmm7
  mov rdi, rsp                    // the next word
  lea rsi, [rsp + 48]             // and what is after the last
  mov rdx, rsi                    // the next float
  lea rcx, [rsp + 112]
  lea r8, [rbp + 16]              // the next argument on the stack
  mov rbx, r11
  mov r9, [rbx + 8]
  mov r12, [rbx + 16]
  lea rax, [r9 * 8 + 48 + 8]      // room for all arguments as words, at least six
  and rax, -16
  sub rsp, rax
  mov r11, rsp                    // where the next argument goes
  xor eax, eax
1:
  cmp rax, r9
  jae 5f
  cmp rax, 16
  jne 2f
  lea r10, [r11 + 8]              // Rattle takes the seventeenth and later ones as a tuple by its address
  mov [r11], r10
  mov r11, r10
2:
  cmp rax, 62
  jae 3f                          // later ones are words
  bt r12, rax
  jnc 3f
  cmp rdx, rcx
  je 4f
  mov r10, [rdx]
  add rdx, 8
  jmp 6f
3:
  cmp rdi, rsi
  je 4f
  mov r10, [rdi]
  add rdi, 8
  jmp 6f
4:
  mov r10, [r8]
  add r8, 8
6:
  mov [r11], r10
  add r11, 8
  inc rax
  jmp 1b
5:
  pop rdi
  pop rsi
  pop rdx
  pop rcx
  pop r8
  pop r9
  load_r14
  xor r15d, r15d
  mov r10, [rbx]
  call [r10 - 8]
  bt r12, 63
  jnc 1f
  movq xmm0, rax
1:
  lea rsp, [rbp - 32]
  pop r15
  pop r14
  pop r12
  pop rbx
  pop rbp
  ret
end rt_any

// Rattle calls this as a plain `fn` whose record we made: r10 points at the machine code's address. The arguments are where C wants
// them. From here on, stubs on this thread find its r14.
begin rt_enter
  store_r14
  jmp [r10]
end rt_enter

// A plain call of a function of C with floats, or with narrow numbers on the stack. r10 points to border.rs's record: the function, how many arguments it has
// (16 at most), a bit for each that is a float (bit 63: it gives one), and four bits for each: 1 for an `i8`, 2 for a `u8`, 3 for an `i16`, 4 for a `u16`.
begin rt_plain_to_c
  push rbp
  mov rbp, rsp
  sub rsp, 64                     // what rt_enter_any reads
  mov rax, [r10 + 8]
  mov r11, rax
1:
  cmp r11, 6
  jbe 2f
  push [rbp + r11 * 8 - 40]       // the seventh argument is above the return address
  dec r11
  jmp 1b
2:
  push r9
  push r8
  push rcx
  push rdx
  push rsi
  push rdi
  mov [rbp - 56], rsp
  mov [rbp - 48], rax
  mov rax, [r10 + 24]
  mov rcx, rsp
3:
  test rax, rax
  jz 5f
  mov edx, eax
  and edx, 15
  jz 4f
  mov rsi, [rcx]
  movsx edi, sil
  cmp edx, 2
  jb 6f
  movzx edi, sil
  je 6f
  movsx edi, si
  cmp edx, 4
  jb 6f
  movzx edi, si
6:
  mov [rcx], rdi
4:
  shr rax, 4
  add rcx, 8
  jmp 3b
5:
  mov rax, [r10]
  mov [rbp - 64], rax
  mov rax, [r10 + 16]
  mov [rbp - 40], rax
  lea rdi, [rbp - 64]
  and rsp, -16
  call rt_enter_any
  mov rax, [rbp - 32]
  mov rdx, [rbp - 24]
  bt qword ptr [rbp - 40], 63
  jnc 7f
  mov rax, [rbp - 16]             // the float
7:
  leave
  ret
end rt_plain_to_c

// The same for a function without floats whose narrow numbers are all in registers.
.macro widen low8, low16, all
  mov r11d, eax
  and r11d, 15
  jz 5f
  cmp r11d, 2
  jb 1f
  je 2f
  cmp r11d, 3
  je 3f
  movzx \all, \low16
  jmp 5f
1:
  movsx \all, \low8
  jmp 5f
2:
  movzx \all, \low8
  jmp 5f
3:
  movsx \all, \low16
5:
  shr rax, 4
.endm
begin rt_narrow_to_c
  mov rax, [r10 + 24]
  widen dil, di, edi
  widen sil, si, esi
  widen dl, dx, edx
  widen cl, cx, ecx
  widen r8b, r8w, r8d
  widen r9b, r9w, r9d
  jmp [r10]
end rt_narrow_to_c

// void rt_enter_any(struct { void *code; const uint64_t *words; size_t count; uint64_t floats, rax, rdx, xmm0; } *)
// Calls C code with any arguments. Those with a bit in `floats` go where C has floats.
begin rt_enter_any
  push rbp
  mov rbp, rsp
  push rbx
  push r12
  keep_r14
  mov rbx, rdi
  mov rsi, [rbx + 8]
  mov rcx, [rbx + 16]
  mov r12, [rbx + 24]
  sub rsp, 112
  mov rdi, rsp                    // where the next word goes
  lea rdx, [rsp + 48]             // where the next float goes
  lea r8, [rsp + 48]
  lea r9, [rsp + 112]
  lea rax, [rcx * 8 + 8]
  and rax, -16
  sub rsp, rax
  mov r10, rsp                    // where the next argument on the stack goes
  xor eax, eax
1:
  cmp rax, rcx
  jae 5f
  mov r11, [rsi + rax * 8]
  cmp rax, 63
  jae 2f
  bt r12, rax
  jc 3f
2:
  cmp rdi, r8
  je 4f
  mov [rdi], r11
  add rdi, 8
  inc rax
  jmp 1b
3:
  cmp rdx, r9
  je 4f
  mov [rdx], r11
  add rdx, 8
  inc rax
  jmp 1b
4:
  mov [r10], r11
  add r10, 8
  inc rax
  jmp 1b
5:
  mov rdi, [rbp - 128]
  mov rsi, [rbp - 120]
  mov rdx, [rbp - 112]
  mov rcx, [rbp - 104]
  mov r8, [rbp - 96]
  mov r9, [rbp - 88]
  movsd xmm0, [rbp - 80]
  movsd xmm1, [rbp - 72]
  movsd xmm2, [rbp - 64]
  movsd xmm3, [rbp - 56]
  movsd xmm4, [rbp - 48]
  movsd xmm5, [rbp - 40]
  movsd xmm6, [rbp - 32]
  movsd xmm7, [rbp - 24]
  mov eax, 8                      // for a variadic function: how many xmm registers may be in use
  call [rbx]
  mov [rbx + 32], rax
  mov [rbx + 40], rdx
  movsd [rbx + 48], xmm0
  lea rsp, [rbp - 16]
  pop r12
  pop rbx
  pop rbp
  ret
end rt_enter_any

#ifdef RT_LIBRARY
// The stub of an exported function calls this on a thread that is here for the first time. It keeps all registers in which C may have arguments.
begin rt_adopt
  push rdi
  push rsi
  push rdx
  push rcx
  push r8
  push r9
  sub rsp, 72
  movsd [rsp], xmm0
  movsd [rsp + 8], xmm1
  movsd [rsp + 16], xmm2
  movsd [rsp + 24], xmm3
  movsd [rsp + 32], xmm4
  movsd [rsp + 40], xmm5
  movsd [rsp + 48], xmm6
  movsd [rsp + 56], xmm7
  call rt_adopt_thread
  mov r14, rax
  movsd xmm0, [rsp]
  movsd xmm1, [rsp + 8]
  movsd xmm2, [rsp + 16]
  movsd xmm3, [rsp + 24]
  movsd xmm4, [rsp + 32]
  movsd xmm5, [rsp + 40]
  movsd xmm6, [rsp + 48]
  movsd xmm7, [rsp + 56]
  add rsp, 72
  pop r9
  pop r8
  pop rcx
  pop rdx
  pop rsi
  pop rdi
  ret
end rt_adopt
#endif

// void rt_prepare_thread(bool is_free): Rattle's runtime has just set r14 for this thread, on the way to `main` or to an `extern "C" fn`.
begin rt_prepare_thread
  mov byte ptr [rip + rt_is_free], dil
  store_r14
  ret
end rt_prepare_thread

// const struct { ... } *rt_stub_places(void): what machine_code.rs needs to know of this file.
begin rt_stub_places
  lea rax, [rip + places]
  ret
end rt_stub_places

.section .data.rel.ro.rt_stubs, "aw"
.balign 8
places:
  .quad rt_short_stubs, rt_word_stubs, rt_float_stubs, rt_other_stubs, rt_functions, rt_records, rt_enter, rt_plain_to_c, rt_narrow_to_c

.section .note.GNU-stack, "", @progbits
