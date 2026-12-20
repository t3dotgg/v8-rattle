// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/address-region.h

use crate::lib::ostream::{basic_ostream, print_str};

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

pub trait New<T, U>: Sized {
    unsafe fn new(object: T, isolate: U) -> Self;
}

impl New<usize, usize> for AddressRegion {
    #[inline(always)]
    unsafe fn new(address: usize, size: usize) -> Self { AddressRegion::with_address(address, size) }
}

pub trait PrintOpcode<T>: Sized {
    unsafe fn print_opcode(os: *mut basic_ostream, opcode: T) -> *mut basic_ostream;
}

#[inline]
pub unsafe fn print_address_region(out: *mut basic_ostream, region: AddressRegion) -> *mut basic_ostream {
    print_str(
        basic_ostream::shl_usize(
            print_str(
                basic_ostream::shl_void(print_str(out, c"[".as_ptr()), region.begin() as *mut rt::c_void),
                c"+".as_ptr(),
            ),
            region.size(),
        ),
        c"]".as_ptr(),
    )
}

impl PrintOpcode<AddressRegion> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(out: Self, region: AddressRegion) -> Self { print_address_region(out, region) }
}
