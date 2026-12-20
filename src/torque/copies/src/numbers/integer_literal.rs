// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::numbers::integer_literal::IntegerLiteral;

impl IntegerLiteral {
    #[inline]
    pub unsafe fn new_i32(value: i32) -> Self { Self::new_i32_bool(value, true) }

    #[inline]
    pub unsafe fn IsRepresentableAs_i32(self) -> bool {
        self.Compare(Self::new_i32_bool(i32::MIN, false)) >= 0 && self.Compare(Self::new_i32_bool(i32::MAX, false)) <= 0
    }

    #[inline]
    pub unsafe fn IsRepresentableAs_usize(self) -> bool {
        self.Compare(Self::new_usize_bool(usize::MIN, false)) >= 0
            && self.Compare(Self::new_usize_bool(usize::MAX, false)) <= 0
    }

    #[inline]
    pub unsafe fn TryTo_i32(self) -> __Cr_optional_15d95<i32> {
        if !self.IsRepresentableAs_i32() {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(self.To_i32())
    }

    #[inline]
    pub unsafe fn TryTo_usize(self) -> __Cr_optional_15d95<usize> {
        if !self.IsRepresentableAs_usize() {
            return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        }
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(self.To_usize())
    }

    #[inline]
    pub unsafe fn new_i32_bool(value: i32, perform_dcheck: bool) -> Self {
        let mut this = Self { negative_: false, absolute_value_: value as usize };
        if value < 0 {
            this.negative_ = true;
            this.absolute_value_ = (!this.absolute_value_).wrapping_add(1);
        }
        this
    }
}
