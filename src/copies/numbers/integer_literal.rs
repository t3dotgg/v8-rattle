// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal.h

use crate::src::numbers::integer_literal::IntegerLiteral;

impl IntegerLiteral {
    #[inline]
    pub unsafe fn To_isize(self) -> isize {
        let mut v = self.absolute_value_;
        if self.negative_ {
            v = (!v).wrapping_add(1);
        }
        v as isize
    }
}
