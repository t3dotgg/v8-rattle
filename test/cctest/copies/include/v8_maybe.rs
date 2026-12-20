// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe;
use crate::src::api::api::from_just_is_nothing;

impl Maybe<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { has_value: false, value: 0.0 } }
}

impl Maybe<*mut rt::c_void> {
    /// *
    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn to_checked_mutrtcvoid(this: *const Self) -> *mut rt::c_void { Self::from_just_mutrtcvoid(this) }

    /// *
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_mutrtcvoid(this: *const Self) -> *mut rt::c_void {
        if !(*this).is_just() {
            from_just_is_nothing();
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn with_t_move_mutrtcvoid(t: *mut *mut rt::c_void) -> Self {
        Self { has_value: true, value: std::ptr::null_mut::<rt::c_void>() }
    }
}

impl Maybe<u32> {
    #[inline(always)]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).is_just() == (*other).is_just()
            && (!(*this).is_just() || Self::from_just(this) == Self::from_just(other))
    }
}

#[inline]
pub unsafe fn nothing() -> Maybe<f32> { Maybe::<f32>::new_f32() }

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn just(t: *mut *mut rt::c_void) -> Maybe<*mut rt::c_void> {
    Maybe::<*mut rt::c_void>::with_t_move_mutrtcvoid(t)
}
