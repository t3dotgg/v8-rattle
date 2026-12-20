// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h

use crate::imports;
use crate::src::base::logging::v8_fatal;
#[cfg(feature = "v8")]
use crate::imports::posix_memalign;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::cmp_ne_impl_i32_usize;

#[inline]
pub unsafe fn malloc(size: usize) -> *mut rt::c_void { rt::malloc(size) }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn realloc(memory: *mut rt::c_void, size: usize) -> *mut rt::c_void {
    // The result of realloc with zero size is implementation dependent.
    // Disallow it.
    let _cmp = cmp_ne_impl_i32_usize(0, size);
    rt::check!(_cmp, v8_fatal, c"0 != size");
    rt::realloc(memory, size)
}

#[inline]
pub unsafe fn free(memory: *mut rt::c_void) { rt::free(memory); }

/// Aligned allocation. Memory must be freed with `aligned_free()` as not all
/// platforms support using general free for aligned allocations.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn aligned_alloc(size: usize, alignment: usize) -> *mut rt::c_void {
    let mut ptr = std::ptr::null_mut::<rt::c_void>();
    if posix_memalign(&raw mut ptr, alignment, size) != 0 {
        ptr = std::ptr::null_mut::<rt::c_void>();
    }
    ptr
}

#[inline]
pub unsafe fn aligned_free(ptr: *mut rt::c_void) {
    // Using regular Free() is not correct in general. For most platforms,
    // including V8_LIBC_BIONIC, it is though.
    free(ptr);
}

/// Note that the use of additional bytes that deviate from the original
/// `malloc()` request returned by `malloc_usable_size()` is not UBSan-safe. Use
/// `allocate_at_least()` for a safe version.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn malloc_usable_size(ptr: *mut rt::c_void) -> usize { imports::malloc_usable_size(ptr) }

/// Mimics C++23 `allocation_result`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult<Pointer> {
    pub ptr: Pointer,
    pub count: usize,
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/base/platform/memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
