//! Threads that libc starts and that run a plain `fn`.
//!
//! An `extern "C" fn` moves to a stack of its own when it is called on a thread that Rattle didn't start. So `pthread_getattr_np` would describe
//! another stack than the one in use, which V8 has to scan. The functions here stay where they are called, as C++ does.
//!
//! C code that starts threads itself can do the same with the functions of native/thread.c: `rt_look_at_runtime` before it starts one, and
//! `rt_thread_begins` first on the new one.

use crate::{fn_address, c_void, prepare_thread, stub_for};

unsafe extern "C" {
    fn rt_pthread_create(
        thread: *mut usize,
        attributes: *const c_void,
        prepare: extern "C" fn() -> usize,
        start: usize,
        argument: *mut c_void,
    ) -> i32;
    safe fn rt_libc_stack_end() -> *mut c_void;
}

/// libc's `pthread_create`. `start` is an `unsafe fn(*mut c_void) -> *mut c_void`, or an `Option` of one. It runs on the thread's own stack, and
/// machine code, C libraries and signal handlers on that thread may call stubs from the start. Its end is libc's guard page: nothing else
/// checks for a full stack.
#[inline]
pub unsafe fn pthread_create<F: Copy>(thread: *mut usize, attributes: *const c_void, start: F, argument: *mut c_void) -> i32 {
    rt_pthread_create(thread, attributes, begin_thread, stub_for(fn_address(start)), argument)
}

crate::thread_local! {
    static SOME_LOCAL: u64;
}
/// Its adapter gives a thread its thread locals, and `prepare_thread` tells the stubs. Gives the address of one of them. native/thread.c calls it once, to
/// see what the runtime does, and then does the same for each new thread, but cheaper.
pub extern "C" fn begin_thread() -> usize {
    prepare_thread();
    crate::Pointer::address(SOME_LOCAL.p()) as usize
}

/// glibc's `__libc_stack_end`: where the main thread's stack began.
#[inline]
pub fn libc_stack_end() -> *mut c_void {
    rt_libc_stack_end()
}
