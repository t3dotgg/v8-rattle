// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tick-counter.cc, src/codegen/tick-counter.h

use crate::src::heap::local_heap::LocalHeap;

impl TickCounter {
    pub unsafe fn AttachLocalHeap(this: *mut Self, local_heap: *mut LocalHeap) { (*this).local_heap_ = local_heap; }

    pub unsafe fn DetachLocalHeap(this: *mut Self) { (*this).local_heap_ = std::ptr::null_mut::<LocalHeap>(); }
}

/// This method generates a tick. Also makes the current thread to enter a
/// safepoint iff it was required to do so. The tick is used as a deterministic
/// correlate of time to detect performance or divergence bugs in Turbofan.
/// TickAndMaybeEnterSafepoint() should be called frequently thoughout the
/// compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickCounter {
    pub ticks_: usize,
    pub local_heap_: *mut LocalHeap,
}

impl TickCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { ticks_: 0, local_heap_: std::ptr::null_mut::<LocalHeap>() } }

    #[inline]
    pub unsafe fn TickAndMaybeEnterSafepoint(this: *mut Self) {
        (*this).ticks_ = (*this).ticks_.wrapping_add(1);
        // Magical number to detect performance bugs or compiler divergence.
        // Selected as being roughly 10x of what's needed frequently.
        if !(*this).local_heap_.is_null() {
            LocalHeap::Safepoint((*this).local_heap_);
        }
    }

    #[inline]
    pub unsafe fn CurrentTicks(self) -> usize { self.ticks_ }
}
