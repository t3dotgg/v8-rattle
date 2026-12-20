// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parallel-work-item.h

use crate::lib::__atomic::atomic::__atomic_base_bool_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWorkItem {
    pub acquire_: bool,
}

impl ParallelWorkItem {
    #[inline]
    pub unsafe fn new() -> Self { Self { acquire_: false } }

    #[inline]
    pub unsafe fn TryAcquire(this: *mut Self) -> bool {
        // memory_order_relaxed is sufficient as the work item's state itself hasn't
        // been modified since the beginning of its associated job. This is only
        // atomically acquiring the right to work on it.
        __atomic_base_bool_0::exchange(
            &raw mut (*this).acquire_ as *mut __atomic_base_bool_0,
            true,
            memory_order_relaxed,
        ) == false
    }
}
