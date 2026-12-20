//! `memcpy` and its relatives.
//!
//! `memcpy` and the others with the names of C are the C library's, as for V8's C++. Our own were never faster: glibc has them for each kind of
//! processor, with AVX-512 too (`tests/rt/bench_mem.rs`). Those with `_inline` in their names are for a number of bytes that is a constant, where
//! clang writes a few moves instead. For a large number they call the others, as clang does.

pub use crate::direct::{memchr, memcmp, memcpy, memmove, memset, strlen};

use crate::c_void;

#[inline(always)]
pub unsafe fn bcmp(a: *const c_void, b: *const c_void, n: usize) -> i32 {
    memcmp(a, b, n)
}

/// Up to how many bytes a copy is as short as clang's.
const SMALL_COPY: usize = 128;

/// `memcpy` of a constant number of bytes.
#[inline(always)]
pub unsafe fn memcpy_inline<A, B>(to: *mut A, from: *const B, n: usize) -> *mut A {
    // C++ copies an array onto itself if its object is assigned to itself. No compiler makes harm of that, but the tools that look for overlaps report it.
    if cfg!(any(sanitizer, feature = "interpret")) && to.cast::<u8>().cast_const() == from.cast::<u8>() {
        return to;
    }
    if n <= SMALL_COPY {
        core::ptr::copy_nonoverlapping(from.cast::<u8>(), to.cast::<u8>(), n);
    } else {
        memcpy(to.cast(), from.cast(), n);
    }
    to
}

/// `memmove` of a constant number of bytes.
#[inline(always)]
pub unsafe fn memmove_inline<A, B>(to: *mut A, from: *const B, n: usize) -> *mut A {
    if n <= SMALL_COPY {
        core::ptr::copy(from.cast::<u8>(), to.cast::<u8>(), n);
    } else {
        memmove(to.cast(), from.cast(), n);
    }
    to
}

/// Fills up to 16 bytes, for which Rattle's `write_bytes` is a loop. An odd number is done as two parts that overlap.
#[inline(always)]
unsafe fn fill_few(to: *mut u8, byte: u8, n: usize) {
    if n >= 8 {
        let word = (byte as u64).wrapping_mul(0x0101_0101_0101_0101);
        to.cast::<u64>().write_unaligned(word);
        to.add(n - 8).cast::<u64>().write_unaligned(word);
    } else if n >= 4 {
        let word = (byte as u32).wrapping_mul(0x0101_0101);
        to.cast::<u32>().write_unaligned(word);
        to.add(n - 4).cast::<u32>().write_unaligned(word);
    } else if n > 0 {
        to.write(byte);
        to.add(n >> 1).write(byte);
        to.add(n - 1).write(byte);
    }
}

/// `memset` of a constant number of bytes.
#[inline(always)]
pub unsafe fn memset_inline<A>(to: *mut A, byte: i32, n: usize) -> *mut A {
    if n <= 16 {
        fill_few(to.cast(), byte as u8, n);
    } else if n <= 256 {
        core::ptr::write_bytes(to.cast::<u8>(), byte as u8, n);
    } else {
        memset(to.cast(), byte, n);
    }
    to
}

/// Copies the fields of a class that has room at its end, where a derived class may have put its own. Both may be the same object.
#[inline(always)]
pub unsafe fn copy_bytes(to: *mut u8, from: *const u8, n: usize) {
    memmove_inline(to, from, n);
}
