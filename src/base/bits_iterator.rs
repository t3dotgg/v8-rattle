// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bits-iterator.h

use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().bits &= !1usize.wrapping_shl((*self).deref() as u32);
        self.p()
    }

    #[inline]
    pub unsafe fn eq(&self, other: Self) -> bool { self.bits == other.bits }
}

/// Returns an iterable over the bits in {bits}, from LSB to MSB.
pub unsafe fn iterate_bits(bits: usize) -> iterator_range<BitsIterator> {
    make_iterator_range(BitsIterator::new(bits), BitsIterator::new(0))
}
