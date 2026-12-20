// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h

use std::ptr;
use crate::src::base::platform::memory::{AllocationResult, malloc, malloc_usable_size};

impl AllocationResult<*mut i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: ptr::null_mut(), count: 0 } }
}

/// Allocates at least `n * sizeof(T)` uninitialized storage but may allocate
/// more which is indicated by the return value. Mimics C++23
/// `allocate_at_least()`.
pub unsafe fn allocate_at_least(n: usize) -> AllocationResult<*mut i8> {
    let min_wanted_size = n.wrapping_mul(size_of::<i8>());
    let memory = malloc(min_wanted_size) as *mut i8;
    let usable_size = malloc_usable_size(memory as *mut rt::c_void);
    AllocationResult::<*mut i8> { ptr: memory, count: usable_size }
}
