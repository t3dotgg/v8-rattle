//! The processor. What Rattle has no instruction for is in `native/cpu.S`.

use crate::{c_void, fn_address, stub_for};

#[cfg(feature = "swap")]
use crate::libc::*;

#[cfg(not(feature = "swap"))]
unsafe extern "C" {
    fn rt_rdtsc() -> u64;
    fn rt_cpuid(leaf: u32, sub: u32, result: *mut u32);
    fn rt_xgetbv(register: u32) -> u64;
    fn rt_stack_pointer() -> usize;
    fn rt_break();
    fn rt_push_registers(a: *mut c_void, b: *mut c_void, f: usize);
    fn rt_clobber_floats();
    fn rt_set_jump(target: *mut c_void, save: i32, first: usize, data: *mut c_void) -> i32;
}

#[inline(always)]
pub fn rdtsc() -> u64 {
    unsafe { rt_rdtsc() }
}

/// eax, ebx, ecx and edx.
#[inline(always)]
pub fn cpuid(leaf: u32, sub: u32) -> [u32; 4] {
    let mut result = [0u32; 4];
    unsafe { rt_cpuid(leaf, sub, (&raw mut result).cast()) };
    result
}

#[inline(always)]
pub fn xgetbv(register: u32) -> u64 {
    unsafe { rt_xgetbv(register) }
}

/// The `pause` instruction, for loops that wait.
#[inline(always)]
pub fn pause() {
    core::hint::spin_loop();
}

/// `__builtin_debugtrap`
#[inline(always)]
pub fn debug_break() {
    unsafe { rt_break() };
}

/// `__builtin_frame_address(0)`, for code that wants to know how deep the stack is. Rattle has no frame pointers, so it is an address in the
/// caller's frame, as aligned as a frame is, and some of the caller's variables may lie above it. V8's collector scans a stack in whole words from such an address on.
#[cfg(not(sanitizer))]
#[inline(always)]
pub fn frame_address() -> *mut c_void {
    let here = crate::Align16(0u8);
    (&raw const here).cast_mut().cast()
}

/// AddressSanitizer has our variables on a stack of its own, so here it is the lowest address of the caller's frame.
#[cfg(sanitizer)]
#[inline(always)]
pub fn frame_address() -> *mut c_void {
    let here;
    unsafe { core::arch::asm!("mov {}, rsp", out(reg) here, options(nomem, nostack, preserves_flags)) };
    here
}

/// `rep stosq`
#[inline]
pub unsafe fn store_words(to: *mut u64, word: u64, count: usize) {
    for i in 0..count {
        *to.add(i) = word;
    }
}

/// The stack pointer, from a call of C.
#[inline(always)]
pub fn stack_pointer() -> usize {
    unsafe { rt_stack_pointer() }
}

/// Calls `f(a, b, stack)`. Between `stack` and the caller's frame lie the registers that a function has to keep, so whoever scans the stack
/// from there on finds all pointers of the callers.
#[inline]
pub unsafe fn push_registers<A, F: StackCallback>(a: *mut A, b: *mut c_void, f: F) {
    rt_push_registers(a.cast(), b, f.code());
}

/// The function that `push_registers` calls. In a library for programs in C++ it can be one of theirs.
pub trait StackCallback {
    /// Where C calls it.
    fn code(self) -> usize;
}

impl<A> StackCallback for Option<unsafe fn(*mut A, *mut c_void, *const c_void)> {
    #[inline]
    fn code(self) -> usize {
        stub_for(fn_address(self))
    }
}

impl<A> StackCallback for Option<unsafe extern "C" fn(*mut A, *mut c_void, *const c_void)> {
    #[inline]
    fn code(self) -> usize {
        fn_address(self)
    }
}

/// Writes zeros into all registers for floats, to find machine code that relies on them over a call.
#[inline]
pub fn clobber_floats() {
    unsafe { rt_clobber_floats() }
}

/// `if (!sigsetjmp(target, save)) first();`, and what `sigsetjmp` gave last. It returns a second time when something calls `siglongjmp`, which works only as
/// long as its caller runs. So `first` runs inside. As in C++, a jump doesn't drop what the functions that it leaves have on the stack.
pub unsafe fn set_jump<F: FnMut()>(target: *mut c_void, save: i32, mut first: F) -> i32 {
    unsafe fn run<F: FnMut()>(first: *mut c_void) {
        (*first.cast::<F>())();
    }
    rt_set_jump(target, save, stub_for(fn_address(run::<F> as unsafe fn(*mut c_void))), (&raw mut first).cast())
}
