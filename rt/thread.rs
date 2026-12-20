//! Threads that libc starts and that run a plain `fn`.
//!
//! An `extern "C" fn` moves to a stack of its own when it is called on a thread that Rattle didn't start. So `pthread_getattr_np` would describe
//! another stack than the one in use, which V8 has to scan. The functions here stay where they are called, as C++ does.
//!
//! C code that starts threads itself can do the same with the functions of native/thread.c: `rt_look_at_runtime` before it starts one, and
//! `rt_thread_begins` first on the new one.

use crate::libc::{self, pthread_attr_t};
use crate::{Global, Pointer, c_void, fn_address, prepare_thread, stub_for};
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

unsafe extern "C" {
    // native/thread.c
    fn rt_look_at_runtime(prepare: extern "C" fn() -> usize);
    /// What a new thread runs first, with a `Beginning`.
    safe fn rt_begin() -> *const c_void;
    safe fn rt_libc_stack_end() -> *mut c_void;

    #[link_name = "pthread_create"]
    fn libc_pthread_create(thread: *mut usize, attributes: *const pthread_attr_t, start: *const c_void, argument: *mut c_void) -> i32;
}

/// What a new thread has to do. It copies this at once, so a few places are enough. They aren't from `malloc`, because the `free` would be the first thing that
/// glibc's allocator hears of on the new thread, and it maps a whole arena for that.
#[repr(C)]
struct Beginning {
    is_taken: AtomicU32,
    stack_size: usize,
    start: usize,
    argument: *mut c_void,
}
const PLACES: usize = 64;
static BEGINNINGS: Global<[Beginning; PLACES]> = Global::zeroed();

/// libc's `pthread_create`. `start` is an `unsafe fn(*mut c_void) -> *mut c_void`, or an `Option` of one. It runs on the thread's own stack, and
/// machine code, C libraries and signal handlers on that thread may call stubs from the start. Its end is libc's guard page: nothing else
/// checks for a full stack.
#[inline]
pub unsafe fn pthread_create<F: Copy>(thread: *mut usize, attributes: *const c_void, start: F, argument: *mut c_void) -> i32 {
    create(thread, attributes.cast(), stub_for(fn_address(start)), argument)
}

unsafe fn create(thread: *mut usize, attributes: *const pthread_attr_t, start: usize, argument: *mut c_void) -> i32 {
    let first = Pointer::address(BEGINNINGS.p()).cast::<Beginning>();
    let mut at = 0;
    while (*first.add(at)).is_taken.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
        at += 1;
        if at == PLACES {
            at = 0;
            libc::sched_yield();
        }
    }
    let it = first.add(at);
    (*it).stack_size = stack_size(attributes);
    (*it).start = start;
    (*it).argument = argument;
    look_at_runtime();
    let error = libc_pthread_create(thread, attributes, rt_begin(), it.cast());
    if error != 0 {
        (*it).is_taken.store(0, Ordering::Release);
    }
    error
}

/// The size of a new thread's stack.
unsafe fn stack_size(attributes: *const pthread_attr_t) -> usize {
    static USUAL: AtomicUsize = AtomicUsize::new(0);
    let mut size = 0;
    if !attributes.is_null() {
        libc::pthread_attr_getstacksize(attributes, &raw mut size);
        return size;
    }
    size = USUAL.load(Ordering::Relaxed);
    if size == 0 {
        let mut fresh = crate::zeroed!(pthread_attr_t);
        libc::pthread_attr_init(&raw mut fresh);
        libc::pthread_attr_getstacksize(&raw const fresh, &raw mut size);
        USUAL.store(size, Ordering::Relaxed);
    }
    size
}

/// What the first thread has to do before there is a second one.
pub(crate) fn look_at_runtime() {
    unsafe { rt_look_at_runtime(begin_thread) };
}

crate::thread_local! {
    static SOME_LOCAL: u64;
}
/// Its adapter gives a thread its thread locals, and `prepare_thread` tells the stubs. Gives the address of one of them. native/thread.c calls it once, to
/// see what the runtime does, and then does the same for each new thread, but cheaper.
pub extern "C" fn begin_thread() -> usize {
    prepare_thread();
    Pointer::address(SOME_LOCAL.p()) as usize
}

/// glibc's `__libc_stack_end`: where the main thread's stack began.
#[inline]
pub fn libc_stack_end() -> *mut c_void {
    rt_libc_stack_end()
}
