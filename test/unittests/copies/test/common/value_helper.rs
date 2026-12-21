// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/value-helper.h

use crate::lib::math::{isnan, isnan_f64};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::test_::common::value_helper::FloatCompareWrapper;
use rt::{Place as _, Ptr, Text as _};

impl FloatCompareWrapper<f64> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if isnan_f64(self.value) {
            isnan_f64(other.value)
        } else {
            self.value == other.value && signbit_f64(self.value) == signbit_f64(other.value)
        }
    }
}

impl FloatCompareWrapper<f32> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if isnan(self.value) {
            isnan(other.value)
        } else {
            self.value == other.value && signbit(self.value) == signbit(other.value)
        }
    }
}
