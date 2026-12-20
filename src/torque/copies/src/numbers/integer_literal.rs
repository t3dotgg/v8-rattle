// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_usize};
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
    pub unsafe fn TryTo_i32(self) -> optional_i32 {
        if !self.IsRepresentableAs_i32() {
            return optional_i32::__Cr_new_nullopt_t_1f7fd(nullopt);
        }
        optional_i32::__Cr_new_i32_0_i32_ref_389_48383(self.To_i32())
    }

    #[inline]
    pub unsafe fn TryTo_usize(self) -> optional_usize {
        if !self.IsRepresentableAs_usize() {
            return optional_usize::__Cr_new_nullopt_t_8d86b(nullopt);
        }
        optional_usize::__Cr_new_usize_0_usize_ref_389_e8f9c(self.To_usize())
    }

    #[inline]
    pub unsafe fn new_i32_bool(value: i32, perform_dcheck: bool) -> Self {
        let mut this = Self { negative_: false, absolute_value_: value as usize };
        if value < 0 {
            this.negative_ = true;
            this.absolute_value_ = (!this.absolute_value_).wrapping_add(1);
        }
        if perform_dcheck {}
        this
    }
}
