// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parallel-work-item.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWorkItem {
    pub acquire: bool,
}

impl ParallelWorkItem {
    #[inline]
    pub unsafe fn new() -> Self { Self { acquire: false } }

    #[inline]
    pub unsafe fn try_acquire(this: *mut Self) -> bool {
        // memory_order_relaxed is sufficient as the work item's state itself hasn't
        // been modified since the beginning of its associated job. This is only
        // atomically acquiring the right to work on it.
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &raw mut (*this).acquire as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            true,
            MEMORY_ORDER_RELAXED,
        ) == false
    }
}
