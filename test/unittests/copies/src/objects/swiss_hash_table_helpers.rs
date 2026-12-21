// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-hash-table-helpers.h

use crate::src::copies::base::bits::count_trailing_zeros_non_zero_usize;
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use rt::{Place as _, Ptr, Text as _};

impl BitMask<usize, 8, 3> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        // Clear the least significant bit that is set.
        self.m().mask &= self.mask.wrapping_sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.mask != 0 }

    #[inline]
    pub unsafe fn end(self) -> Self { Self::new(0) }

    #[inline]
    // DCHECK_NE(mask, 0);
    pub unsafe fn trailing_zeros(self) -> i32 { (count_trailing_zeros_non_zero_usize(self.mask) >> 3) as i32 }
}

#[inline]
pub unsafe fn ne(a: BitMask<usize, 8, 3>, b: BitMask<usize, 8, 3>) -> bool { a.mask != b.mask }
