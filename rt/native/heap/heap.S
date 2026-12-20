// `malloc` and its like for the C and C++ libraries of a program with the feature `heap`: doors to the functions of rt/heap.rs. machine_code.S says what a
// function of Rattle needs. A thread without thread locals of Rattle goes to heap.c.
.intel_syntax noprefix

.macro door name, index
.section .text.\name, "ax", @progbits
.globl \name
.type \name, @function
.p2align 4
\name:
  mov r10, fs:[rt_r14@tpoff]
  cmp r10, -1
  je rt_early_\name
  push r14
  push r15
  push rax                        // only for the stack's alignment
  mov r14, r10
  xor r15d, r15d
  .att_syntax
  call *rt_heap + 8 * \index(%rip)
  .intel_syntax noprefix
  pop rcx
  pop r15
  pop r14
  ret
.size \name, . - \name
.endm

door malloc, 0
door free, 1
door calloc, 2
door realloc, 3
door rt_aligned, 4
door malloc_usable_size, 5

.section .note.GNU-stack, "", @progbits
