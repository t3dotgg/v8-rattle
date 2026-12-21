// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::src::numbers::integer_literal::IntegerLiteral;
use rt::{Place as _, Ptr, Text as _};

impl IntegerLiteral {
    #[inline]
    pub unsafe fn is_representable_as_i32(self) -> bool {
        self.compare(Self::with_perform_dcheck_i32(i32::MIN, false)) >= 0
            && self.compare(Self::with_perform_dcheck_i32(i32::MAX, false)) <= 0
    }

    #[inline]
    pub unsafe fn is_representable_as_usize(self) -> bool {
        self.compare(Self::with_perform_dcheck_usize(usize::MIN, false)) >= 0
            && self.compare(Self::with_perform_dcheck_usize(usize::MAX, false)) <= 0
    }

    #[inline]
    pub unsafe fn with_perform_dcheck_i32(value: i32, perform_dcheck: bool) -> Self {
        let mut this = Self { negative: false, absolute_value: value as usize };
        if value < 0 {
            this.negative = true;
            this.absolute_value = (!this.absolute_value).wrapping_add(1);
        }
        this
    }
}
