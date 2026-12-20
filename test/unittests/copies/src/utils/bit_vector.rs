// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/bit-vector.h

use crate::src::utils::bit_vector::{BitVector, BitVector_CopyFrom_Lambda_220, BitVector_CopyFrom_Lambda_224};

impl BitVector {
    #[inline]
    pub unsafe fn internal_ForRange_Lambda_Lambda_i32_i32_Lambda_Lambda_391_feaa3(
        this: *mut Self,
        index: i32,
        count: i32,
        word_op: BitVector_CopyFrom_Lambda_220,
        full_words_op: BitVector_CopyFrom_Lambda_224,
    ) {
        if count == 0 {
            return;
        }
        let start_word = Self::word(index);
        let start_bit: i32 = index & (Self::kDataBits - 1);
        if start_bit.wrapping_add(count) <= Self::kDataBits {
            let mask: usize =
                (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(count) as u32).wrapping_shl(start_bit as u32);
            BitVector_CopyFrom_Lambda_220::call(&raw const word_op, start_word, mask);
            return;
        }
        let first_mask: usize = (!0usize).wrapping_shl(start_bit as u32);
        BitVector_CopyFrom_Lambda_220::call(&raw const word_op, start_word, first_mask);
        let mut remaining: i32 = count.wrapping_sub(Self::kDataBits.wrapping_sub(start_bit));
        let mut current_word: i32 = start_word.wrapping_add(1);
        let full_words: i32 = remaining.wrapping_shr(Self::kDataBitShift as u32);
        BitVector_CopyFrom_Lambda_224::call(&raw const full_words_op, current_word, full_words);
        remaining &= Self::kDataBits - 1;
        if remaining > 0 {
            current_word = current_word.wrapping_add(full_words);
            let last_mask: usize = (!0usize).wrapping_shr(Self::kDataBits.wrapping_sub(remaining) as u32);
            BitVector_CopyFrom_Lambda_220::call(&raw const word_op, current_word, last_mask);
        }
    }
}
