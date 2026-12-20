//! Signal handlers that send their thread to another place.
//!
//! A handler gets the registers of what it interrupted, and the thread goes on with those that it leaves. It may write the address of a function
//! into `REG_RIP`. For the kernel that has to be the address of code, and `fn_address` gives another one. So the kernel calls `run_with_registers`,
//! and that puts the function's stub there.

use crate::libc::{self, REG_RIP, SA_SIGINFO, siginfo_t, ucontext_t};
use crate::{Signature, c_void, fn_address, fn_from_word, is_mark, plain_address, stub, stub_for};
use core::sync::atomic::{AtomicUsize, Ordering};

unsafe extern "C" {
    fn rt_warm_up_backtrace();
}

/// After this, `backtrace` neither loads a library nor gets memory, so a handler may call it (native/backtrace.c).
pub fn warm_up_backtrace() {
    unsafe { rt_warm_up_backtrace() }
}

type Handler = unsafe fn(i32);
type HandlerWithRegisters = unsafe fn(i32, *mut siginfo_t, *mut ucontext_t);

/// The program's handler for each signal, as a plain function.
static HANDLERS: [AtomicUsize; 65] = [const { AtomicUsize::new(0) }; 65];

/// The kernel's handler for each signal that isn't of this program: where this is a library, the one that uses it has some. Who puts it back means the same address.
static FOUND: [AtomicUsize; 65] = [const { AtomicUsize::new(0) }; 65];

unsafe fn run(signal: i32) {
    fn_from_word::<Handler>(HANDLERS[signal as usize].load(Ordering::Relaxed))(signal);
}

unsafe fn run_with_registers(signal: i32, info: *mut siginfo_t, context: *mut ucontext_t) {
    fn_from_word::<HandlerWithRegisters>(HANDLERS[signal as usize].load(Ordering::Relaxed))(signal, info, context);
    // In rustc's build a function's address is that of its code.
    if cfg!(feature = "rattle") {
        let next = &raw mut (*context).uc_mcontext.gregs[REG_RIP as usize];
        *next = stub(*next as usize) as i64;
    }
}

/// What the kernel calls, for these `sa_flags`.
fn ours(flags: i32) -> usize {
    stub_for(if flags & SA_SIGINFO != 0 { fn_address(run_with_registers as HandlerWithRegisters) } else { fn_address(run as Handler) })
}
fn is_ours(address: usize) -> bool {
    address == ours(0) || address == ours(SA_SIGINFO)
}

/// libc's `sigaction`. The two structs have libc's layout.
pub unsafe fn sigaction(signal: i32, action: *const c_void, old: *mut c_void) -> i32 {
    let (action, old) = (action.cast::<libc::sigaction>(), old.cast::<libc::sigaction>());
    let Some(last) = HANDLERS.get(signal as usize) else { return libc::sigaction(signal, action, old) };
    let mut before = last.load(Ordering::Relaxed);
    let found = &FOUND[signal as usize];
    let result = if action.is_null() || is_mark((*action).sa_sigaction) || (*action).sa_sigaction == found.load(Ordering::Relaxed) {
        libc::sigaction(signal, action, old)
    } else {
        // First the handler: the signal may come as soon as the kernel knows.
        before = last.swap(plain_address((*action).sa_sigaction, Signature::WORDS), Ordering::Relaxed);
        libc::sigaction(signal, &libc::sigaction { sa_sigaction: ours((*action).sa_flags), ..*action }, old)
    };
    if result == 0 && !old.is_null() {
        if is_ours((*old).sa_sigaction) {
            (*old).sa_sigaction = stub(before);
        } else {
            found.store((*old).sa_sigaction, Ordering::Relaxed);
        }
    }
    result
}

/// libc's `signal`.
pub unsafe fn signal(signal: i32, handler: Option<Handler>) -> Option<Handler> {
    let handler = fn_address(handler);
    let Some(last) = HANDLERS.get(signal as usize) else { return fn_from_word(libc::signal(signal, handler)) };
    let mut before = last.load(Ordering::Relaxed);
    let old = if is_mark(handler) {
        libc::signal(signal, handler)
    } else {
        before = last.swap(handler, Ordering::Relaxed);
        libc::signal(signal, ours(0))
    };
    fn_from_word(if is_ours(old) { before } else { plain_address(old, Signature::WORDS) })
}
