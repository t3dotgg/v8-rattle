// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-handle-base.h

use crate::include::v8_internal::ValueHelper;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackAllocated_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackAllocated_0_no_checking_tag {
    pub _empty: u8,
}

impl StackAllocated_0 {
    pub const do_not_check: StackAllocated_0_no_checking_tag = StackAllocated_0_no_checking_tag { _empty: 0 };

    #[inline(always)]
    pub unsafe fn new(p1: StackAllocated_0_no_checking_tag) -> Self { Self { _empty: 0 } }
}

/// *
/// A base class for abstract handles containing indirect pointers.
/// These are useful regardless of whether direct local support is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectHandleBase {
    pub location_: *mut usize,
}

impl IndirectHandleBase {
    /// Returns true if the handle is empty.
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.location_.is_null() }

    /// Sets the handle to be empty. IsEmpty() will then return true.
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) { (*this).location_ = std::ptr::null_mut::<usize>(); }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { location_: std::ptr::null_mut::<usize>() } }

    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { location_: location } }

    /// Returns the address of the actual heap object (tagged).
    /// This method must be called only if the handle is not empty, otherwise it
    /// will crash.
    #[inline(always)]
    pub unsafe fn ptr(self) -> usize { *self.location_ }

    /// Returns a reference to the slot (indirect pointer).
    #[inline(always)]
    pub unsafe fn slot_const(this: *const Self) -> *const *mut usize { &raw const (*this).location_ }

    #[inline(always)]
    pub unsafe fn slot(this: *mut Self) -> *mut *mut usize { &raw mut (*this).location_ }

    /// Returns the handler's "value" (direct or indirect pointer, depending on
    /// whether direct local support is enabled).
    #[inline(always)]
    pub unsafe fn value<T: Copy>(this: *const Self) -> *mut T { ValueHelper::SlotAsValue::<T>(*Self::slot_const(this)) }
}
