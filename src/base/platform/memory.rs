// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h

use crate::src::base::logging::{CmpNEImpl_i32_usize, V8_Fatal};
#[cfg(feature = "v8")]
use crate::imports::{malloc_usable_size, posix_memalign};

#[inline]
pub unsafe fn Malloc(size: usize) -> *mut rt::c_void { rt::malloc(size) }

#[inline]
pub unsafe fn Realloc(memory: *mut rt::c_void, size: usize) -> *mut rt::c_void {
    // The result of realloc with zero size is implementation dependent.
    // Disallow it.
    let _cmp = CmpNEImpl_i32_usize(0, size);
    rt::check!(_cmp, V8_Fatal, c"0 != size");
    rt::realloc(memory, size)
}

#[inline]
pub unsafe fn Free(memory: *mut rt::c_void) { rt::free(memory); }

/// Aligned allocation. Memory must be freed with `AlignedFree()` as not all
/// platforms support using general free for aligned allocations.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn AlignedAlloc(size: usize, alignment: usize) -> *mut rt::c_void {
    let mut ptr = std::ptr::null_mut::<rt::c_void>();
    if posix_memalign(&raw mut ptr, alignment, size) != 0 {
        ptr = std::ptr::null_mut::<rt::c_void>();
    }
    ptr
}

#[inline]
pub unsafe fn AlignedFree(ptr: *mut rt::c_void) {
    // Using regular Free() is not correct in general. For most platforms,
    // including V8_LIBC_BIONIC, it is though.
    Free(ptr);
}

/// Note that the use of additional bytes that deviate from the original
/// `Malloc()` request returned by `MallocUsableSize()` is not UBSan-safe. Use
/// `AllocateAtLeast()` for a safe version.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn MallocUsableSize(ptr: *mut rt::c_void) -> usize { malloc_usable_size(ptr) }

/// Mimics C++23 `allocation_result`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult<Pointer> {
    pub ptr: Pointer,
    pub count: usize,
}
