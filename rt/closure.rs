//! A closure in a `std::function`. That has room for two words, a function that calls what it keeps, and a policy: how to copy and destroy what didn't fit in the room.
//!
//! libc++ makes a policy for each type. Rust has no `extern "C"` function that is generic, but a closure here is only bytes (it is `Copy`): so there are two policies, and
//! a closure that lies elsewhere has its size before it.

use crate::c_void;

/// libc++'s `__function::__policy`.
#[repr(C)]
pub struct Policy {
    copy: Option<unsafe extern "C" fn(*const c_void) -> *mut c_void>,
    destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    is_empty: bool,
    type_info: *const c_void,
}

unsafe impl Sync for Policy {}

static IN_ROOM: Policy = Policy { copy: None, destroy: None, is_empty: false, type_info: core::ptr::null() };
static ELSEWHERE: Policy = Policy { copy: Some(copy), destroy: Some(destroy), is_empty: false, type_info: core::ptr::null() };

/// Where the closure starts behind its size.
const START: usize = 16;

const fn fits<F>() -> bool {
    size_of::<F>() <= 16 && align_of::<F>() <= 8
}

unsafe extern "C" fn copy(from: *const c_void) -> *mut c_void {
    let size = *from.cast::<usize>();
    let to = crate::alloc::operator_new(size);
    core::ptr::copy_nonoverlapping(from.cast::<u8>(), to.cast::<u8>(), size);
    to
}

unsafe extern "C" fn destroy(p: *mut c_void) {
    crate::alloc::operator_delete(p);
}

/// Puts a closure into a `std::function`'s room, or says there where it is. Gives the policy for it.
#[inline]
pub unsafe fn keep_closure<F: Copy>(room: *mut c_void, f: F) -> *const c_void {
    if fits::<F>() {
        room.cast::<F>().write(f);
        return (&raw const IN_ROOM).cast();
    }
    let size = START + size_of::<F>();
    let to = crate::alloc::operator_new(size);
    to.cast::<usize>().write(size);
    to.cast::<u8>().add(START).cast::<F>().write(f);
    room.cast::<*mut c_void>().write(to);
    (&raw const ELSEWHERE).cast()
}

/// Where `keep_closure` has put it.
#[inline(always)]
pub unsafe fn kept_closure<F>(room: *const c_void) -> *const F {
    if fits::<F>() { room.cast() } else { (*room.cast::<*const u8>()).add(START).cast() }
}
