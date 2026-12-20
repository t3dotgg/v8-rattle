// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::objects::js_number_format::IntlMathematicalValue;

impl Maybe<IntlMathematicalValue> {
    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn to_checked_intl_mathematical_value(this: *const Self) -> IntlMathematicalValue {
        Self::from_just_3(this)
    }
}

impl Maybe<vector<u8, allocator<u8>>> {
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn to_u8(this: *const Self, out: *mut vector<u8, allocator<u8>>) -> bool {
        if Self::is_just_2(this) {
            vector::<u8, allocator<u8>>::assign_x_vector(out, &raw const (*this).value);
        }
        Self::is_just_2(this)
    }
}

impl Maybe<i32> {
    #[inline(always)]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).is_just() == (*other).is_just()
            && (!(*this).is_just() || Self::from_just(this) == Self::from_just(other))
    }
}
