// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/linear-allocation-area.h

use crate::include::v8_internal::kNullAddress;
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
    /// The start of the LAB. Initially coincides with `top_`. As top is moved
    /// ahead, the area [start_, top_[ denotes a range of new objects. This range
    /// is reset with `ResetStart()`.
    pub start_: usize,
    /// The top of the LAB that is used for allocation.
    pub top_: usize,
    /// Limit of the LAB the denotes the end of the valid range for allocation.
    pub limit_: usize,
}

impl LinearAllocationArea {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_: kNullAddress, top_: kNullAddress, limit_: kNullAddress } }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, top: usize, limit: usize) {
        (*this).start_ = top;
        (*this).top_ = top;
        (*this).limit_ = limit;
    }

    #[inline]
    pub unsafe fn ResetStart(this: *mut Self) { (*this).start_ = (*this).top_; }

    #[inline(always)]
    pub unsafe fn CanIncrementTop(this: *const Self, bytes: usize) -> bool {
        (*this).top_.wrapping_add(bytes) <= (*this).limit_
    }

    #[inline(always)]
    pub unsafe fn IncrementTop(this: *mut Self, bytes: usize) -> usize {
        let old_top = (*this).top_;
        (*this).top_ = (*this).top_.wrapping_add(bytes);
        old_top
    }

    #[inline(always)]
    pub unsafe fn DecrementTopIfAdjacent(this: *mut Self, new_top: usize, bytes: usize) -> bool {
        if new_top.wrapping_add(bytes) == (*this).top_ {
            (*this).top_ = new_top;
            if (*this).start_ > (*this).top_ {
                Self::ResetStart(this);
            }
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn SetLimit(this: *mut Self, limit: usize) { (*this).limit_ = limit; }

    #[inline(always)]
    pub unsafe fn start(this: *const Self) -> usize { (*this).start_ }

    #[inline(always)]
    pub unsafe fn top(this: *const Self) -> usize { (*this).top_ }

    #[inline(always)]
    pub unsafe fn limit(this: *const Self) -> usize { (*this).limit_ }

    #[inline]
    pub unsafe fn top_address(this: *mut Self) -> *mut usize { &raw mut (*this).top_ }

    #[inline]
    pub unsafe fn StartOffset() -> i32 { offset_of!(Self, start_) as i32 }

    #[inline]
    pub unsafe fn TopOffset() -> i32 { offset_of!(Self, top_) as i32 }

    #[inline]
    pub unsafe fn LimitOffset() -> i32 { offset_of!(Self, limit_) as i32 }
}
