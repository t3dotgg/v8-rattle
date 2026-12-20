// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h

use crate::src::base::platform::memory::{Malloc, MallocUsableSize};

// Mimics C++23 `allocation_result`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult_i8_ptr {
    pub ptr: *mut i8,
    pub count: usize,
}

impl AllocationResult_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<i8>(), count: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult_void_ptr {
    pub ptr: *mut rt::c_void,
    pub count: usize,
}

impl AllocationResult_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: std::ptr::null_mut::<rt::c_void>(), count: 0 } }
}

// Allocates at least `n * sizeof(T)` uninitialized storage but may allocate
// more which is indicated by the return value. Mimics C++23
// `allocate_at_least()`.
pub unsafe fn AllocateAtLeast_i8(n: usize) -> AllocationResult_i8_ptr {
    let min_wanted_size: usize = n.wrapping_mul(size_of::<i8>());
    let memory = Malloc(min_wanted_size) as *mut i8;
    let usable_size = MallocUsableSize(memory as *mut rt::c_void);
    AllocationResult_i8_ptr { ptr: memory, count: usable_size }
}
