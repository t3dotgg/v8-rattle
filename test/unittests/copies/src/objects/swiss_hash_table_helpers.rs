// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-hash-table-helpers.h

use crate::src::copies::base::bits::CountTrailingZerosNonZero_usize_64;

// An abstraction over a bitmask. It provides an easy way to iterate through the
// indexes of the set bits of a bitmask. When Shift=0 (platforms with SSE),
// this is a true bitmask.
// When Shift=3 (used on non-SSE platforms), we obtain a "byte mask", where each
// logical bit is represented by a full byte. The logical bit 0 is represented
// as 0x00, whereas 1 is represented as 0x80. Other values must not appear.
//
// For example:
//   for (int i : BitMask<uint32_t, 16>(0x5)) -> yields 0, 2
//   for (int i : BitMask<uint64_t, 8, 3>(0x0000000080800000)) -> yields 2, 3
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitMask_usize_8_3 {
    pub mask_: usize,
}

impl BitMask_usize_8_3 {
    #[inline]
    pub unsafe fn new(mask: usize) -> Self { Self { mask_: mask } }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        // Clear the least significant bit that is set.
        (*this).mask_ &= (*this).mask_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.mask_ != 0 }

    #[inline]
    pub unsafe fn op_deref(self) -> i32 { self.LowestBitSet() }

    #[inline]
    pub unsafe fn LowestBitSet(self) -> i32 { self.TrailingZeros() }

    #[inline]
    pub unsafe fn begin(self) -> Self { self }

    #[inline]
    pub unsafe fn end(self) -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn TrailingZeros(self) -> i32 { (CountTrailingZerosNonZero_usize_64(self.mask_) >> 3) as i32 }
}

#[inline]
pub unsafe fn op_ne(a: BitMask_usize_8_3, b: BitMask_usize_8_3) -> bool { a.mask_ != b.mask_ }
