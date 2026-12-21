// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h

use crate::imports;
use crate::src::base::logging::{cmp_ne_impl_i32_usize, v8_fatal};
#[cfg(feature = "v8")]
use crate::imports::posix_memalign;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn malloc(size: usize) -> Ptr<rt::c_void> { rt::malloc(size) }

pub unsafe fn malloc_plain(p0: usize) -> *mut rt::c_void { malloc(p0).raw() }

#[inline]
pub unsafe fn realloc(memory: Ptr<rt::c_void>, size: usize) -> Ptr<rt::c_void> {
    // The result of realloc with zero size is implementation dependent.
    // Disallow it.
    let _cmp = cmp_ne_impl_i32_usize(0, size);
    rt::check!(_cmp, v8_fatal, c"0 != size");
    rt::realloc(memory, size)
}

#[inline]
pub unsafe fn free(memory: Ptr<rt::c_void>) { rt::free(memory); }

#[inline]
pub unsafe fn calloc(count: usize, size: usize) -> Ptr<rt::c_void> { rt::calloc(count, size) }

/// Aligned allocation. Memory must be freed with `aligned_free()` as not all
/// platforms support using general free for aligned allocations.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn aligned_alloc(size: usize, alignment: usize) -> Ptr<rt::c_void> {
    rt::dcheck!(align_of::<Ptr<rt::c_void>>() <= alignment);
    let mut ptr = Ptr::<rt::c_void>::null();
    if posix_memalign(ptr.p().raw(), alignment, size) != 0 {
        ptr = Ptr::null();
    }
    ptr
}

#[inline]
pub unsafe fn aligned_free(ptr: Ptr<rt::c_void>) {
    // Using regular free() is not correct in general. For most platforms,
    // including V8_LIBC_BIONIC, it is though.
    free(ptr);
}

/// Note that the use of additional bytes that deviate from the original
/// `malloc()` request returned by `malloc_usable_size()` is not UBSan-safe. Use
/// `AllocateAtLeast()` for a safe version.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn malloc_usable_size(ptr: Ptr<rt::c_void>) -> usize { imports::malloc_usable_size(ptr.raw()) }

/// Mimics C++23 `allocation_result`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult<Pointer> {
    pub ptr: Pointer,
    pub count: usize,
}
