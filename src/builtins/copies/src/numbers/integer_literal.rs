// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::src::numbers::integer_literal::IntegerLiteral;
use rt::{Place as _, Ptr, Text as _};

impl IntegerLiteral {
    #[inline]
    pub unsafe fn to_i8(self) -> i8 {
        // DCHECK(IsRepresentableAs<T>());
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v as i8
    }

    #[inline]
    pub unsafe fn to_u8(self) -> u8 {
        // DCHECK(IsRepresentableAs<T>());
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v as u8
    }

    #[inline]
    pub unsafe fn to_u32(self) -> u32 {
        // DCHECK(IsRepresentableAs<T>());
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v as u32
    }

    #[inline]
    pub unsafe fn with_perform_dcheck_isize(value: isize, perform_dcheck: bool) -> Self {
        let mut this = Self { negative: false, absolute_value: value as usize };
        if value < 0 {
            this.negative = true;
            this.absolute_value = (!this.absolute_value).wrapping_add(1);
        }
        this
    }
}
