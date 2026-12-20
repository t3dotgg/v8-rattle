// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/address-region.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};

// Helper class representing an address region of certain size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegion {
    pub address_: usize,
    pub size_: usize,
}

// Function object that compares the start address of two regions. Usable as
// compare function on std data structures and algorithms.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegion_StartAddressLess {
    pub _empty: u8,
}

impl AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn call(self, a: AddressRegion, b: AddressRegion) -> bool { a.begin() < b.begin() }
}

impl AddressRegion {
    #[inline]
    pub unsafe fn new() -> Self { Self { address_: 0, size_: 0 } }

    #[inline]
    pub unsafe fn new_usize(address: usize, size: usize) -> Self { Self { address_: address, size_: size } }

    #[inline]
    pub unsafe fn begin(self) -> usize { self.address_ }

    #[inline]
    pub unsafe fn end(self) -> usize { self.address_.wrapping_add(self.size_) }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size_ }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) { (*this).size_ = size; }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.size_ == 0 }

    #[inline]
    pub unsafe fn contains(self, address: usize) -> bool { address.wrapping_sub(self.begin()) < self.size() }

    #[inline]
    pub unsafe fn contains_usize(self, address: usize, size: usize) -> bool {
        let offset: usize = address.wrapping_sub(self.begin());
        offset < self.size_ && offset.wrapping_add(size) <= self.size_
    }

    #[inline]
    pub unsafe fn contains_AddressRegion(self, region: Self) -> bool {
        self.contains_usize(region.address_, region.size_)
    }

    #[inline]
    pub unsafe fn GetOverlap(self, region: Self) -> Self {
        let overlap_start: usize = self.begin().max(region.begin());
        let overlap_end: usize = overlap_start.max(self.end().min(region.end()));
        Self::new_usize(overlap_start, overlap_end.wrapping_sub(overlap_start))
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.address_ == other.address_ && self.size_ == other.size_ }
}

#[inline]
pub unsafe fn op_shl(out: *mut ostream, region: AddressRegion) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_void_ptr(
                    op_shl_char_traits_i8_i8_ptr(out, c"[".as_ptr()),
                    region.begin() as *mut rt::c_void,
                ),
                c"+".as_ptr(),
            ),
            region.size(),
        ),
        c"]".as_ptr(),
    )
}
