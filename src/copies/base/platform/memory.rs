// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h

use crate::src::base::platform::memory::{AllocationResult, malloc, malloc_usable_size};
use rt::{Place as _, Ptr, Text as _};

impl AllocationResult<Ptr<i8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: Ptr::null(), count: 0 } }
}

/// Allocates at least `n * sizeof(T)` uninitialized storage but may allocate
/// more which is indicated by the return value. Mimics C++23
/// `allocate_at_least()`.
pub unsafe fn allocate_at_least(n: usize) -> AllocationResult<Ptr<i8>> {
    let min_wanted_size = n.wrapping_mul(size_of::<i8>());
    let memory = malloc(min_wanted_size).cast::<i8>();
    let usable_size = malloc_usable_size(memory.cast());
    AllocationResult::<Ptr<i8>> { ptr: memory, count: usable_size }
}
