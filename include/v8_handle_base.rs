// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-handle-base.h

use crate::include::v8_internal::ValueHelper;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackAllocated {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct no_checking_tag {
    pub _empty: u8,
}

impl StackAllocated {
    pub const DO_NOT_CHECK: no_checking_tag = no_checking_tag { _empty: 0 };

    #[inline(always)]
    pub unsafe fn new(p1: no_checking_tag) -> Self { Self { _empty: 0 } }
}

/// A base class for abstract handles containing indirect pointers.
/// These are useful regardless of whether direct local support is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectHandleBase {
    pub location: Ptr<usize>,
}

impl IndirectHandleBase {
    /// Returns true if the handle is empty.
    #[inline(always)]
    pub unsafe fn is_empty(self) -> bool { self.location.is_null() }

    /// Sets the handle to be empty. is_empty() will then return true.
    #[inline(always)]
    pub unsafe fn clear(&self) { self.m().location = Ptr::null(); }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { location: Ptr::null() } }

    #[inline(always)]
    pub unsafe fn with_location(location: Ptr<usize>) -> Self { Self { location } }

    /// Returns the address of the actual heap object (tagged).
    /// This method must be called only if the handle is not empty, otherwise it
    /// will crash.
    #[inline(always)]
    pub unsafe fn ptr(self) -> usize { *self.location }

    /// Returns a reference to the slot (indirect pointer).
    #[inline(always)]
    pub unsafe fn slot(&self) -> Ptr<Ptr<usize>> { self.location.p() }

    #[inline(always)]
    pub unsafe fn slot_mut(&self) -> Ptr<Ptr<usize>> { self.location.p() }

    /// Returns the handler's "value" (direct or indirect pointer, depending on
    /// whether direct local support is enabled).
    #[inline(always)]
    pub unsafe fn value<T: Copy>(&self) -> Ptr<T> { ValueHelper::slot_as_value::<T>(*self.slot()) }
}
