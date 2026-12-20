// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/address-region.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::flags::Eq;
use crate::src::base::small_map::Call;
use crate::src::codegen::compiler::New;
use crate::src::compiler::operator::OpShl;

/// Helper class representing an address region of certain size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegion {
    pub address: usize,
    pub size: usize,
}

/// Function object that compares the start address of two regions. Usable as
/// compare function on std data structures and algorithms.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartAddressLess {
    pub _empty: u8,
}

impl StartAddressLess {
    #[inline]
    pub unsafe fn call(self, a: AddressRegion, b: AddressRegion) -> bool { a.begin() < b.begin() }
}

impl AddressRegion {
    #[inline]
    pub unsafe fn new() -> Self { Self { address: 0, size: 0 } }

    #[inline]
    pub unsafe fn with_address(address: usize, size: usize) -> Self { Self { address, size } }

    #[inline]
    pub unsafe fn begin(self) -> usize { self.address }

    #[inline]
    pub unsafe fn end(self) -> usize { self.address.wrapping_add(self.size) }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) { (*this).size = size; }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn contains(self, address: usize) -> bool { address.wrapping_sub(self.begin()) < self.size() }

    #[inline]
    pub unsafe fn contains_with_size(self, address: usize, size: usize) -> bool {
        let offset = address.wrapping_sub(self.begin());
        offset < self.size && offset.wrapping_add(size) <= self.size
    }

    #[inline]
    pub unsafe fn contains_address_region(self, region: Self) -> bool {
        self.contains_with_size(region.address, region.size)
    }

    #[inline]
    pub unsafe fn get_overlap(self, region: Self) -> Self {
        let overlap_start = self.begin().max(region.begin());
        let overlap_end = overlap_start.max(self.end().min(region.end()));
        Self::with_address(overlap_start, overlap_end.wrapping_sub(overlap_start))
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.address == other.address && self.size == other.size }
}

rt::forward!(StartAddressLess as Call<AddressRegion, AddressRegion>: call(this: Self, a: AddressRegion, b: AddressRegion) -> bool = Self::call);
rt::forward!(AddressRegion as New<usize, usize>: new(address: usize, size: usize) -> Self = Self::with_address);
rt::forward!(AddressRegion as Eq<AddressRegion>: eq(this: Self, other: Self) -> bool = Self::eq);

#[inline]
pub unsafe fn print_address_region(out: *mut ostream, region: AddressRegion) -> *mut ostream {
    print_str(
        ostream::shl_usize(
            print_str(
                ostream::shl_void(print_str(out, c"[".as_ptr()), region.begin() as *mut rt::c_void),
                c"+".as_ptr(),
            ),
            region.size(),
        ),
        c"]".as_ptr(),
    )
}

rt::forward!(*mut ostream as OpShl<AddressRegion>: op_shl(out: Self, region: AddressRegion) -> Self = print_address_region);
