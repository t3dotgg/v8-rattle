// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits-iterator.h

use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::copies::base::iterator::{iterator_range_BitsIterator_usize, make_iterator_range_BitsIterator_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsIterator_usize {
    pub bits_: usize,
}

impl BitsIterator_usize {
    #[inline]
    pub unsafe fn new(bits: usize) -> Self { Self { bits_: bits } }

    #[inline]
    pub unsafe fn op_deref(self) -> i32 { CountTrailingZeros_usize_64(self.bits_) as i32 }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).bits_ &= !1usize.wrapping_shl((*this).op_deref() as u32);
        this
    }

    #[inline]
    pub unsafe fn op_eq(this: *mut Self, other: Self) -> bool { (*this).bits_ == other.bits_ }
}

// Returns an iterable over the bits in {bits}, from LSB to MSB.
pub unsafe fn IterateBits_usize(bits: usize) -> iterator_range_BitsIterator_usize {
    make_iterator_range_BitsIterator_usize(BitsIterator_usize::new(bits), BitsIterator_usize::new(0))
}
