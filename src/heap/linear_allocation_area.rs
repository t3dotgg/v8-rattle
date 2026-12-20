// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/linear-allocation-area.h

use crate::include::v8_internal::NULL_ADDRESS;
use rt::offset_of;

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
    pub unsafe fn reset(this: *mut Self, top: usize, limit: usize) {
        (*this).start = top;
        (*this).top = top;
        (*this).limit = limit;
    }

    #[inline]
    pub unsafe fn reset_start(this: *mut Self) { (*this).start = (*this).top; }

    #[inline(always)]
    pub unsafe fn can_increment_top(this: *const Self, bytes: usize) -> bool {
        (*this).top.wrapping_add(bytes) <= (*this).limit
    }

    #[inline(always)]
    pub unsafe fn increment_top(this: *mut Self, bytes: usize) -> usize {
        let old_top = (*this).top;
        (*this).top = (*this).top.wrapping_add(bytes);
        old_top
    }

    #[inline(always)]
    pub unsafe fn decrement_top_if_adjacent(this: *mut Self, new_top: usize, bytes: usize) -> bool {
        if new_top.wrapping_add(bytes) == (*this).top {
            (*this).top = new_top;
            if (*this).start > (*this).top {
                Self::reset_start(this);
            }
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn set_limit(this: *mut Self, limit: usize) { (*this).limit = limit; }

    #[inline(always)]
    pub unsafe fn start(this: *const Self) -> usize { (*this).start }

    #[inline(always)]
    pub unsafe fn top(this: *const Self) -> usize { (*this).top }

    #[inline(always)]
    pub unsafe fn limit(this: *const Self) -> usize { (*this).limit }

    #[inline]
    pub unsafe fn top_address(this: *mut Self) -> *mut usize { &raw mut (*this).top }

    #[inline]
    pub unsafe fn start_offset() -> i32 { offset_of!(Self, start) as i32 }

    #[inline]
    pub unsafe fn top_offset() -> i32 { offset_of!(Self, top) as i32 }

    #[inline]
    pub unsafe fn limit_offset() -> i32 { offset_of!(Self, limit) as i32 }
}
