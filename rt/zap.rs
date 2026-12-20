//! With the feature `zap`, no memory is what it happens to be: room for an object and memory from `malloc` have one byte everywhere until something is
//! written there, and an object after its destructor and memory after `free` have another one. So a program that reads what it never wrote, or what is
//! gone, goes wrong, and in the same way each time. In other builds a local object starts as zeros, which hides a constructor that forgets a field.
//!
//! `tools/port/build.py PROGRAM --how zap` makes such a program. `V8R_ZAP=55dd` in its environment chooses the bytes for new and for dead memory, two
//! digits each (default: aadd). What two different choices don't agree in is a bug.

#[cfg(feature = "zap")]
mod on {
    use crate::libc::getenv;
    use crate::{Global, c_void, direct};
    use core::ffi::CStr;
    use core::mem::{MaybeUninit, size_of};

    unsafe extern "C" {
        fn malloc_usable_size(room: *mut c_void) -> usize;
    }

    /// The byte for new memory and the one for dead memory, or 0 before the first question.
    static BYTES: Global<u32> = Global::new(0);

    #[inline(always)]
    unsafe fn byte(which: usize) -> i32 {
        if *BYTES.p() == 0 {
            *BYTES.p() = chosen();
        }
        (*BYTES.p() >> (8 - 8 * which) & 255) as i32
    }

    #[cold]
    #[inline(never)]
    unsafe fn chosen() -> u32 {
        let text = getenv(c"V8R_ZAP".as_ptr());
        let given = if text.is_null() { None } else { CStr::from_ptr(text).to_str().ok().and_then(|it| u32::from_str_radix(it, 16).ok()) };
        1 << 16 | given.unwrap_or(0xaadd)
    }

    /// Memory for an object that isn't made yet.
    #[inline(always)]
    pub unsafe fn blank_at<T>(room: *mut T) {
        direct::memset(room.cast(), byte(0), size_of::<T>());
    }

    /// The object there is destroyed.
    #[inline(always)]
    pub unsafe fn dead<T>(object: *mut T) {
        direct::memset(object.cast(), byte(1), size_of::<T>());
    }

    /// Room for a local object.
    #[inline(never)]
    pub fn blank<T>() -> T {
        let mut room = MaybeUninit::<T>::uninit();
        unsafe {
            blank_at(room.as_mut_ptr());
            room.assume_init()
        }
    }

    #[inline(never)]
    pub unsafe fn new(room: *mut c_void, size: usize) -> *mut c_void {
        if !room.is_null() {
            direct::memset(room, byte(0), size);
        }
        room
    }

    pub unsafe fn malloc(size: usize) -> *mut c_void {
        new(direct::malloc(size), size)
    }

    pub unsafe fn operator_new_nothrow(size: usize) -> *mut c_void {
        new(direct::new_nothrow(size), size)
    }

    pub unsafe fn operator_new_aligned_nothrow(size: usize, align: usize) -> *mut c_void {
        new(direct::new_aligned_nothrow(size, align), size)
    }

    /// Memory that goes back now.
    #[inline(never)]
    pub unsafe fn ended(room: *mut c_void) {
        if !room.is_null() {
            direct::memset(room, byte(1), malloc_usable_size(room));
        }
    }

    pub unsafe fn free(room: *mut c_void) {
        ended(room);
        direct::free(room);
    }

    /// Always moves, so that no pointer to the old place stays right.
    #[inline(never)]
    pub unsafe fn realloc(room: *mut c_void, size: usize) -> *mut c_void {
        if room.is_null() || size == 0 {
            return direct::realloc(room, size);
        }
        let to = malloc(size);
        if !to.is_null() {
            let old = malloc_usable_size(room);
            direct::memcpy(to, room, if old < size { old } else { size });
            free(room);
        }
        to
    }
}
#[cfg(feature = "zap")]
pub use on::*;

#[cfg(not(feature = "zap"))]
mod off {
    #[cfg(not(feature = "heap"))]
    pub use crate::direct as heap;
    #[cfg(feature = "heap")]
    pub use crate::heap;
    pub use heap::{free, malloc, new_aligned_nothrow as operator_new_aligned_nothrow, new_nothrow as operator_new_nothrow, realloc};

    #[inline(always)]
    pub unsafe fn blank_at<T>(_room: *mut T) {}

    #[inline(always)]
    pub unsafe fn dead<T>(_object: *mut T) {}

    #[inline(always)]
    pub unsafe fn new(room: *mut crate::c_void, _size: usize) -> *mut crate::c_void {
        room
    }

    #[inline(always)]
    pub unsafe fn ended(_room: *mut crate::c_void) {}
}
#[cfg(not(feature = "zap"))]
pub use off::*;
