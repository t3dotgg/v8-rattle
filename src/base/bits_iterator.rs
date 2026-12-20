// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits-iterator.h

use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::iterator::{iterator_range, make_iterator_range};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitsIterator {
    pub bits: usize,
}

impl BitsIterator {
    #[inline]
    pub unsafe fn new(bits: usize) -> Self { Self { bits } }

    #[inline]
    pub unsafe fn deref(self) -> i32 { count_trailing_zeros(self.bits) as i32 }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).bits &= !1usize.wrapping_shl((*this).deref() as u32);
        this
    }

    #[inline]
    pub unsafe fn eq(this: *mut Self, other: Self) -> bool { (*this).bits == other.bits }
}

/// Returns an iterable over the bits in {bits}, from LSB to MSB.
pub unsafe fn iterate_bits(bits: usize) -> iterator_range<BitsIterator> {
    make_iterator_range::<BitsIterator>(BitsIterator::new(bits), BitsIterator::new(0))
}
