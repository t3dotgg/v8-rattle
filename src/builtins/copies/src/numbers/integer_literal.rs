// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::src::numbers::integer_literal::IntegerLiteral;

impl IntegerLiteral {
    #[inline]
    pub unsafe fn new_isize(value: isize) -> Self { Self::new_isize_bool(value, true) }

    #[inline]
    pub unsafe fn To_i8(self) -> i8 {
        let mut v = self.absolute_value_;
        if self.negative_ {
            v = (!v).wrapping_add(1);
        }
        v as i8
    }

    #[inline]
    pub unsafe fn To_u8(self) -> u8 {
        let mut v = self.absolute_value_;
        if self.negative_ {
            v = (!v).wrapping_add(1);
        }
        v as u8
    }

    #[inline]
    pub unsafe fn To_u32(self) -> u32 {
        let mut v = self.absolute_value_;
        if self.negative_ {
            v = (!v).wrapping_add(1);
        }
        v as u32
    }

    #[inline]
    pub unsafe fn new_isize_bool(value: isize, perform_dcheck: bool) -> Self {
        let mut this = Self { negative_: false, absolute_value_: value as usize };
        if value < 0 {
            this.negative_ = true;
            this.absolute_value_ = (!this.absolute_value_).wrapping_add(1);
        }
        if perform_dcheck {}
        this
    }
}
