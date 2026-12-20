// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/active-system-pages.cc, src/heap/base/active-system-pages.h

use crate::lib::bitset::{bitset_64, op_and_64};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};

impl ActiveSystemPages {
    pub unsafe fn Init(this: *mut Self, header_size: usize, page_size_bits: usize, user_page_size: usize) -> usize {
        Self::Clear(this);
        Self::Add(this, 0, header_size, page_size_bits)
    }

    pub unsafe fn Add(this: *mut Self, start: usize, end: usize, page_size_bits: usize) -> usize {
        let page_size = 1i32.wrapping_shl(page_size_bits as u32) as usize;
        // Make sure we actually get the bitcount as argument.
        let start_page_bit = RoundDown_usize(start, page_size as isize).wrapping_shr(page_size_bits as u32);
        let end_page_bit = RoundUp_usize(end, page_size as isize).wrapping_shr(page_size_bits as u32);
        let bits = end_page_bit.wrapping_sub(start_page_bit);
        let mask = bitset_64::__Cr_new_u64_ca97f(if bits == Self::kMaxPages {
            usize::MAX
        } else {
            1usize.wrapping_shl(bits as u32).wrapping_sub(1).wrapping_shl(start_page_bit as u32)
        } as u64);
        let added_pages = op_and_64((*this).value_.op_not(), mask);
        bitset_64::op_or_assign(&raw mut (*this).value_, mask);
        added_pages.count()
    }

    pub unsafe fn Reduce(this: *mut Self, updated_value: Self) -> usize {
        let removed_pages = op_and_64((*this).value_, updated_value.value_.op_not());
        (*this).value_ = updated_value.value_;
        removed_pages.count()
    }

    pub unsafe fn Clear(this: *mut Self) -> usize {
        let removed_pages = (*this).value_.count();
        (*this).value_ = bitset_64::__Cr_new_u64_ca97f(0);
        removed_pages
    }

    pub unsafe fn Size(this: *const Self, page_size_bits: usize) -> usize {
        // Make sure we don't get the full page size as argument.
        (*this).value_.count().wrapping_mul(1usize.wrapping_shl(page_size_bits as u32))
    }
}

/// Class implements a bitset of system pages on a heap page.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPages {
    pub value_: bitset_64,
}

impl ActiveSystemPages {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: bitset_64::__Cr_new_6746e() } }

    /// Defines the maximum number of system pages that can be tracked in one
    /// instance.
    pub const kMaxPages: usize = 64;
}
