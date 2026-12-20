//! Memory from the heap that the C and C++ libraries use too, so that either side can free what the other made: Rattle's own (heap.rs), or libc's.

pub use crate::zap::{free, malloc, operator_new_aligned_nothrow, operator_new_nothrow, realloc};

use crate::hint::trap;
use crate::c_void;
#[cfg(not(feature = "heap"))]
use crate::direct as heap;
#[cfg(feature = "heap")]
use crate::heap;

pub use heap::{calloc, malloc_usable_size};
#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
use crate::libc;

#[cfg(feature = "swap")]
pub use crate::swap::{
    new_aligned_nothrow, new_nothrow, operator_delete, operator_delete_aligned, operator_delete_array, operator_delete_array_aligned, operator_new, operator_new_aligned, operator_new_array,
    operator_new_array_aligned, operator_new_array_aligned_nothrow, operator_new_array_nothrow,
};

/// `operator new`
#[cfg(not(feature = "swap"))]
#[inline]
pub unsafe fn operator_new(size: usize) -> *mut c_void {
    let room = crate::zap::new(heap::new(size), size);
    // heap.rs has ended the program before it gives null.
    if cfg!(not(feature = "heap")) && room.is_null() {
        out_of_memory();
    }
    room
}

/// `operator new(size, std::nothrow)`, which gives null if there is no room, for the builds in which direct.c doesn't look for the program's own.
#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
#[inline(always)]
pub unsafe fn new_nothrow(size: usize) -> *mut c_void {
    malloc(size)
}
#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
pub use aligned as new_aligned_nothrow;
#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
pub use aligned as new_aligned;
#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
pub use crate::libc::{free as delete, malloc as new};
#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
pub unsafe fn delete_aligned(p: *mut c_void, _align: usize) {
    libc::free(p);
}
#[cfg(feature = "swap")]
pub use crate::swap::{operator_delete as delete, operator_delete_aligned as delete_aligned, operator_new as new, operator_new_aligned as new_aligned};

/// With a `std::align_val_t`.
#[cfg(not(feature = "swap"))]
#[inline]
pub unsafe fn operator_new_aligned(size: usize, align: usize) -> *mut c_void {
    let room = crate::zap::new(heap::new_aligned(size, align), size);
    if room.is_null() {
        out_of_memory();
    }
    room
}

#[cfg(any(feature = "interpret", not(any(feature = "swap", feature = "rattle"))))]
pub unsafe fn aligned(size: usize, align: usize) -> *mut c_void {
    let mut room = core::ptr::null_mut::<c_void>();
    let align = if align < 8 { 8 } else { align };
    if libc::posix_memalign(&raw mut room, align, if size == 0 { 1 } else { size }) != 0 {
        return core::ptr::null_mut();
    }
    room
}

/// `operator delete`, also with a size.
#[cfg(not(feature = "swap"))]
#[inline(always)]
pub unsafe fn operator_delete(p: *mut c_void) {
    crate::zap::ended(p);
    heap::delete(p);
}

/// With a `std::align_val_t`.
#[cfg(not(feature = "swap"))]
#[inline(always)]
pub unsafe fn operator_delete_aligned(p: *mut c_void, align: usize) {
    crate::zap::ended(p);
    heap::delete_aligned(p, align);
}

// `operator new[]` and `operator delete[]`. In a program they are those for one object. A library calls the ones of the program that has loaded it, which may keep the
// two kinds apart, as a sanitizer's do.
#[cfg(all(any(feature = "heap", feature = "zap", feature = "interpret", not(feature = "rattle")), not(feature = "swap")))]
pub use self::{
    operator_delete as operator_delete_array, operator_delete_aligned as operator_delete_array_aligned, operator_new as operator_new_array,
    operator_new_aligned as operator_new_array_aligned, operator_new_aligned_nothrow as operator_new_array_aligned_nothrow, operator_new_nothrow as operator_new_array_nothrow,
};
#[cfg(not(any(feature = "heap", feature = "zap", feature = "swap", feature = "interpret", not(feature = "rattle"))))]
pub use crate::direct::{
    operator_delete_array, operator_delete_array_aligned, operator_new_array, operator_new_array_aligned, operator_new_array_aligned_nothrow, operator_new_array_nothrow,
};

#[cold]
#[inline(never)]
fn out_of_memory() -> ! {
    trap()
}
