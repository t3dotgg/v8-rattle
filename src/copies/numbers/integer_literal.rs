// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::src::numbers::integer_literal::IntegerLiteral;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

impl IntegerLiteral {
    #[inline]
    pub unsafe fn to_isize(self) -> isize {
        // DCHECK(IsRepresentableAs<T>());
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v as isize
    }
}
