// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/active-system-pages.cc, src/heap/base/active-system-pages.h

use crate::lib::bitset::{__bitset_1, bitand, bitset};
use crate::src::base::macros::{round_down_usize, round_up_usize};

/// Class implements a bitset of system pages on a heap page.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPages {
    pub value: bitset<64, __bitset_1<64>>,
}

impl ActiveSystemPages {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: bitset::new() } }

    /// Defines the maximum number of system pages that can be tracked in one
    /// instance.
    pub const MAX_PAGES: usize = 64;

    pub unsafe fn init(this: *mut Self, header_size: usize, page_size_bits: usize, user_page_size: usize) -> usize {
        Self::clear(this);
        Self::add(this, 0, header_size, page_size_bits)
    }

    pub unsafe fn add(this: *mut Self, start: usize, end: usize, page_size_bits: usize) -> usize {
        let page_size = 1i32.wrapping_shl(page_size_bits as u32) as usize;
        rt::dcheck!(start <= end);
        rt::dcheck!(end <= Self::MAX_PAGES.wrapping_mul(page_size));
        // Make sure we actually get the bitcount as argument.
        rt::dcheck!(page_size_bits < size_of::<usize>() * 8);
        let start_page_bit = round_down_usize(start, page_size as isize).wrapping_shr(page_size_bits as u32);
        let end_page_bit = round_up_usize(end, page_size as isize).wrapping_shr(page_size_bits as u32);
        rt::dcheck!(start_page_bit <= end_page_bit);
        let bits = end_page_bit.wrapping_sub(start_page_bit);
        rt::dcheck!(bits <= Self::MAX_PAGES);
        let mask = bitset::<64, __bitset_1<64>>::from_u64(if bits == Self::MAX_PAGES {
            usize::MAX
        } else {
            1usize.wrapping_shl(bits as u32).wrapping_sub(1).wrapping_shl(start_page_bit as u32)
        } as u64);
        let added_pages = bitand((*this).value.bitnot(), mask);
        bitset::<64, __bitset_1<64>>::bitor_assign(&raw mut (*this).value, mask);
        added_pages.count()
    }

    pub unsafe fn reduce(this: *mut Self, updated_value: Self) -> usize {
        // DCHECK_EQ(~value & updated_value.value, 0);
        let removed_pages = bitand((*this).value, updated_value.value.bitnot());
        (*this).value = updated_value.value;
        removed_pages.count()
    }

    pub unsafe fn clear(this: *mut Self) -> usize {
        let removed_pages = (*this).value.count();
        (*this).value = bitset::<64, __bitset_1<64>>::from_u64(0);
        removed_pages
    }

    pub unsafe fn size(this: *const Self, page_size_bits: usize) -> usize {
        // Make sure we don't get the full page size as argument.
        rt::dcheck!(page_size_bits < size_of::<usize>() * 8);
        (*this).value.count().wrapping_mul(1usize.wrapping_shl(page_size_bits as u32))
    }
}
