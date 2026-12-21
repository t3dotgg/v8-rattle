// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parallel-work-item.h

use crate::lib::atomic::{AtomicBaseFalse, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWorkItem {
    pub acquire: bool,
}

impl ParallelWorkItem {
    #[inline]
    pub unsafe fn new() -> Self { Self { acquire: false } }

    #[inline]
    pub unsafe fn try_acquire(&self) -> bool {
        // memory_order_relaxed is sufficient as the work item's state itself hasn't
        // been modified since the beginning of its associated job. This is only
        // atomically acquiring the right to work on it.
        self.acquire
            .p()
            .cast::<AtomicBaseFalse<bool, __cxx_atomic_base_impl<bool>>>()
            .exchange(true, MEMORY_ORDER_RELAXED)
            == false
    }
}
