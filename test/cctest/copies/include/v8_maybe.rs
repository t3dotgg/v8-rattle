// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe;
use crate::src::api::api::from_just_is_nothing;
use rt::{Place as _, Ptr, Text as _};

impl Maybe<f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self { Self { has_value: false, value: 0.0 } }
}

impl Maybe<Ptr<rt::c_void>> {
    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn to_checked_ptrrtcvoid(&self) -> Ptr<rt::c_void> { self.from_just_ptrrtcvoid() }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_ptrrtcvoid(&self) -> Ptr<rt::c_void> {
        if !self.is_just() {
            from_just_is_nothing();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn with_move_ptrrtcvoid(t: Ptr<Ptr<rt::c_void>>) -> Self { Self { has_value: true, value: Ptr::null() } }
}

impl Maybe<u32> {
    #[inline(always)]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.is_just() == other.is_just() && (!self.is_just() || self.from_just() == other.from_just())
    }
}

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn just(t: Ptr<Ptr<rt::c_void>>) -> Maybe<Ptr<rt::c_void>> {
    Maybe::<Ptr<rt::c_void>>::with_move_ptrrtcvoid(t)
}
