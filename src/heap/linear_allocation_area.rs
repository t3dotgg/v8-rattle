// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/linear-allocation-area.h

use crate::include::v8_internal::NULL_ADDRESS;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// This header file is included outside of src/heap/.
// Avoid including src/heap/ internals.

/// A linear allocation area to allocate objects from.
///
/// Invariant that must hold at all times:
///   start <= top <= limit
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearAllocationArea {
    /// The start of the LAB. Initially coincides with `top`. As top is moved
    /// ahead, the area [start, top[ denotes a range of new objects. This range
    /// is reset with `reset_start()`.
    pub start: usize,
    /// The top of the LAB that is used for allocation.
    pub top: usize,
    /// Limit of the LAB the denotes the end of the valid range for allocation.
    pub limit: usize,
}

impl LinearAllocationArea {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: NULL_ADDRESS, top: NULL_ADDRESS, limit: NULL_ADDRESS } }

    #[inline]
    pub unsafe fn reset(&self, top: usize, limit: usize) {
        self.m().start = top;
        self.m().top = top;
        self.m().limit = limit;
    }

    #[inline]
    pub unsafe fn reset_start(&self) { self.m().start = self.top; }

    #[inline(always)]
    pub unsafe fn can_increment_top(&self, bytes: usize) -> bool { self.top.wrapping_add(bytes) <= self.limit }

    #[inline(always)]
    pub unsafe fn increment_top(&self, bytes: usize) -> usize {
        let old_top = self.top;
        self.m().top = self.top.wrapping_add(bytes);
        old_top
    }

    #[inline(always)]
    pub unsafe fn decrement_top_if_adjacent(&self, new_top: usize, bytes: usize) -> bool {
        if new_top.wrapping_add(bytes) == self.top {
            self.m().top = new_top;
            if self.start > self.top {
                self.reset_start();
            }
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn set_limit(&self, limit: usize) { self.m().limit = limit; }

    #[inline(always)]
    pub unsafe fn start(&self) -> usize { self.start }

    #[inline(always)]
    pub unsafe fn top(&self) -> usize { self.top }

    #[inline(always)]
    pub unsafe fn limit(&self) -> usize { self.limit }

    #[inline]
    pub unsafe fn top_address(&self) -> Ptr<usize> { self.top.p() }

    #[inline]
    pub unsafe fn start_offset() -> i32 { offset_of!(Self, start) as i32 }

    #[inline]
    pub unsafe fn top_offset() -> i32 { offset_of!(Self, top) as i32 }

    #[inline]
    pub unsafe fn limit_offset() -> i32 { offset_of!(Self, limit) as i32 }
}
