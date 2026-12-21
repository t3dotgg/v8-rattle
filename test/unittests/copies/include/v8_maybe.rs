// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::objects::js_number_format::IntlMathematicalValue;
use rt::{Place as _, Ptr, Text as _};

impl Maybe<IntlMathematicalValue> {
    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn to_checked_intl_mathematical_value(&self) -> IntlMathematicalValue { self.from_just_2() }
}

impl Maybe<vector<u8, allocator<u8>>> {
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn to_u8(&self, out: Ptr<vector<u8, allocator<u8>>>) -> bool {
        if self.is_just_2() {
            out.assign_value_vector_2(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<i32> {
    #[inline(always)]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.is_just() == other.is_just() && (!self.is_just() || self.from_just() == other.from_just())
    }
}
