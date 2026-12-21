// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tick-counter.cc, src/codegen/tick-counter.h

use crate::src::heap::local_heap::LocalHeap;
use rt::{Place as _, Ptr, Text as _};

/// This method generates a tick. Also makes the current thread to enter a
/// safepoint iff it was required to do so. The tick is used as a deterministic
/// correlate of time to detect performance or divergence bugs in Turbofan.
/// tick_and_maybe_enter_safepoint() should be called frequently thoughout the
/// compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickCounter {
    pub ticks: usize,
    pub local_heap: Ptr<LocalHeap>,
}

impl TickCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { ticks: 0, local_heap: Ptr::null() } }

    #[inline]
    pub unsafe fn tick_and_maybe_enter_safepoint(&self) {
        self.m().ticks = self.ticks.wrapping_add(1);
        // Magical number to detect performance bugs or compiler divergence.
        // Selected as being roughly 10x of what's needed frequently.
        // DCHECK_LT(ticks, kMaxTicks);
        if !self.local_heap.is_null() {
            self.local_heap.safepoint();
        }
    }

    #[inline]
    pub unsafe fn current_ticks(self) -> usize { self.ticks }

    pub unsafe fn attach_local_heap(&self, local_heap: Ptr<LocalHeap>) {
        rt::dcheck!(self.local_heap.is_null());
        self.m().local_heap = local_heap;
        rt::dcheck!(!self.local_heap.is_null());
    }

    pub unsafe fn detach_local_heap(&self) { self.m().local_heap = Ptr::null(); }
}
