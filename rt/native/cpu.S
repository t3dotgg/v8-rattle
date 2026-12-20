// What Rattle has no instruction for.

.intel_syntax noprefix
.text

.macro function name
.globl \name
.hidden \name
.type \name, @function
.p2align 4
\name:
.endm

.macro done name
.size \name, . - \name
.endm

// unsigned long rt_rdtsc(void)
function rt_rdtsc
  rdtsc
  shl rdx, 32
  or rax, rdx
  ret
done rt_rdtsc

// void rt_cpuid(unsigned leaf, unsigned sub, unsigned result[4])
function rt_cpuid
  push rbx
  mov r8, rdx
  mov eax, edi
  mov ecx, esi
  cpuid
  mov [r8], eax
  mov [r8 + 4], ebx
  mov [r8 + 8], ecx
  mov [r8 + 12], edx
  pop rbx
  ret
done rt_cpuid

// unsigned long rt_xgetbv(unsigned register)
function rt_xgetbv
  mov ecx, edi
  xgetbv
  shl rdx, 32
  or rax, rdx
  ret
done rt_xgetbv

// unsigned long rt_stack_pointer(void): the caller's stack pointer before the call.
function rt_stack_pointer
  lea rax, [rsp + 8]
  ret
done rt_stack_pointer

// void rt_break(void)
function rt_break
  int3
  ret
done rt_break

// void rt_push_registers(void *a, void *b, void (*f)(void *a, void *b, const void *stack))
function rt_push_registers
  push rbp
  mov rbp, rsp
  push rbx
  push r12
  push r13
  push r14
  push r15
  push 0                          // only for the stack's alignment
  mov rax, rdx
  mov rdx, rsp
  call rax
  add rsp, 48                     // f has kept them
  pop rbp
  ret
done rt_push_registers

// void rt_clobber_floats(void)
function rt_clobber_floats
  .irp n, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15
  xorps xmm\n, xmm\n
  .endr
  ret
done rt_clobber_floats

// The 16-byte atomics. x86-64 has only the compare-exchange, which loads and stores are made of.

// void rt_atomic_load_16(void *p, void *result)
function rt_atomic_load_16
  push rbx
  mov r8, rsi
  xor eax, eax
  xor edx, edx
  xor ecx, ecx
  xor ebx, ebx
  lock cmpxchg16b [rdi]
  mov [r8], rax
  mov [r8 + 8], rdx
  pop rbx
  ret
done rt_atomic_load_16

// void rt_atomic_exchange_16(void *p, const void *value, void *old)
function rt_atomic_exchange_16
  push rbx
  mov r8, rdx
  mov rbx, [rsi]
  mov rcx, [rsi + 8]
  mov rax, [rdi]
  mov rdx, [rdi + 8]
1:
  lock cmpxchg16b [rdi]
  jne 1b
  mov [r8], rax
  mov [r8 + 8], rdx
  pop rbx
  ret
done rt_atomic_exchange_16

// bool rt_atomic_compare_exchange_16(void *p, void *expected, const void *desired)
function rt_atomic_compare_exchange_16
  push rbx
  mov r8, rsi
  mov rbx, [rdx]
  mov rcx, [rdx + 8]
  mov rax, [rsi]
  mov rdx, [rsi + 8]
  lock cmpxchg16b [rdi]
  mov [r8], rax
  mov [r8 + 8], rdx
  sete al
  movzx eax, al
  pop rbx
  ret
done rt_atomic_compare_exchange_16

.section .note.GNU-stack, "", @progbits
