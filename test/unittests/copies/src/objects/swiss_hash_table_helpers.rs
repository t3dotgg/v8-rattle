// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-hash-table-helpers.h

use crate::src::copies::base::bits::CountTrailingZerosNonZero_usize_64;
use crate::src::objects::swiss_hash_table_helpers::BitMask_usize_8_3;

impl BitMask_usize_8_3 {
    #[inline]
    pub unsafe fn swiss_table_op_inc_8ec50(this: *mut Self) -> *mut Self {
        // Clear the least significant bit that is set.
        (*this).mask_ &= (*this).mask_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn swiss_table_to_bool_const_ef0c3(self) -> bool { self.mask_ != 0 }

    #[inline]
    pub unsafe fn swiss_table_op_deref_const_616fa(self) -> i32 { self.swiss_table_LowestBitSet_const_7578e() }

    #[inline]
    pub unsafe fn swiss_table_LowestBitSet_const_7578e(self) -> i32 { self.swiss_table_TrailingZeros_const_e7504() }

    #[inline]
    pub unsafe fn swiss_table_end_const_7247f(self) -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn swiss_table_TrailingZeros_const_e7504(self) -> i32 {
        (CountTrailingZerosNonZero_usize_64(self.mask_) >> 3) as i32
    }
}

#[inline]
pub unsafe fn op_ne(a: BitMask_usize_8_3, b: BitMask_usize_8_3) -> bool { a.mask_ != b.mask_ }
