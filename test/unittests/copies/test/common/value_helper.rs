// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/value-helper.h

use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::test_::common::value_helper::FloatCompareWrapper;

impl FloatCompareWrapper<f64> {
    #[inline]
    pub unsafe fn op_eq_FloatCompareWrapper_f64_ref(self, other: Self) -> bool {
        if isnan_f64(self.value) {
            isnan_f64(other.value)
        } else {
            self.value == other.value && signbit_void_f64(self.value) == signbit_void_f64(other.value)
        }
    }
}

impl FloatCompareWrapper<f32> {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if isnan(self.value) {
            isnan(other.value)
        } else {
            self.value == other.value && signbit_void(self.value) == signbit_void(other.value)
        }
    }
}
