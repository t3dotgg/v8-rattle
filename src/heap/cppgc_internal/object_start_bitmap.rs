// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-start-bitmap.h

use std::ptr;
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, atomic_ref};
use crate::src::copies::base::bits::{count_leading_zeros_u8, count_trailing_zeros_u8};
use crate::src::copies::lib::algorithm::fill_u8_wrap_iter;
use crate::src::heap::cppgc_internal::globals::{
    ALLOCATION_GRANULARITY, ALLOCATION_MASK, AccessMode, PAGE_BASE_MASK, PAGE_OFFSET_MASK, PAGE_SIZE,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

/// A bitmap for recording object starts. Objects have to be allocated at
/// minimum granularity of kGranularity.
///
/// Depends on internals such as:
/// - kBlinkPageSize
/// - ALLOCATION_GRANULARITY
///
/// ObjectStartBitmap supports concurrent reads from multiple threads but
/// only a single mutator thread can write to it. ObjectStartBitmap relies on
/// being allocated inside the same normal page.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmap {
    /// `fully_populated` is used to denote that the bitmap is populated with all
    /// currently allocated objects on the page and is in a consistent state. It is
    /// used to guard against using the bitmap for finding headers during
    /// concurrent sweeping.
    ///
    /// Although this flag can be used by both the main thread and concurrent
    /// sweeping threads, it is not atomic. The flag should never be accessed by
    /// multiple threads at the same time. If data races are observed on this flag,
    /// it likely means that the bitmap is queried while concurrent sweeping is
    /// active, which is not supported and should be avoided.
    pub fully_populated: bool,
    /// The bitmap contains a bit for every kGranularity aligned address on a
    /// a NormalPage, i.e., for a page of size kBlinkPageSize.
    pub object_start_bit_map: array<u8, 2048>,
}

impl ObjectStartBitmap {
    /// Granularity of addresses added to the bitmap.
    #[inline]
    pub unsafe fn granularity() -> usize { ALLOCATION_GRANULARITY }

    /// Maximum number of entries in the bitmap.
    #[inline]
    pub unsafe fn max_entries() -> usize { Self::RESERVED_FOR_BITMAP * Self::BITS_PER_CELL }

    pub const BITS_PER_CELL: usize = size_of::<u8>() * 8;

    pub const CELL_MASK: usize = Self::BITS_PER_CELL - 1;

    pub const BITMAP_SIZE: usize = (PAGE_SIZE + (Self::BITS_PER_CELL * ALLOCATION_GRANULARITY - 1))
        / (Self::BITS_PER_CELL * ALLOCATION_GRANULARITY);

    pub const RESERVED_FOR_BITMAP: usize = (Self::BITMAP_SIZE + ALLOCATION_MASK) & !ALLOCATION_MASK;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).fully_populated = false;
        Self::clear(this);
        Self::mark_as_fully_populated(this);
    }

    /// Finds an object header based on an
    /// address_maybe_pointing_to_the_middle_of_object. Will search for an object
    /// start in decreasing address order.
    #[inline]
    pub unsafe fn find_header<const MODE: u8>(
        this: *const Self,
        address_maybe_pointing_to_the_middle_of_object: *const u8,
    ) -> *mut HeapObjectHeader {
        // DCHECK(fully_populated);
        let page_base = address_maybe_pointing_to_the_middle_of_object as usize & PAGE_BASE_MASK;
        // DCHECK_EQ(page_base, reinterpret_cast<uintptr_t>(this) & PAGE_BASE_MASK);
        let mut object_offset = address_maybe_pointing_to_the_middle_of_object as usize & PAGE_OFFSET_MASK;
        let mut object_start_number = object_offset / ALLOCATION_GRANULARITY;
        let mut cell_index = object_start_number / Self::BITS_PER_CELL;
        // DCHECK_GT(object_start_bit_map.size(), cell_index);
        let bit = object_start_number & Self::CELL_MASK;
        let mut byte = Self::load::<MODE>(this, cell_index) & ((1i32 << (bit + 1)) as u8).wrapping_sub(1);
        while byte == 0 && cell_index != 0 {
            // DCHECK_LT(0u, cell_index);
            cell_index -= 1;
            byte = Self::load::<MODE>(this, cell_index);
        }
        if byte == 0 {
            return ptr::null_mut();
        }
        let leading_zeroes = count_leading_zeros_u8(byte) as i32;
        object_start_number = cell_index
            .wrapping_mul(Self::BITS_PER_CELL)
            .wrapping_add(Self::BITS_PER_CELL - 1)
            .wrapping_sub(leading_zeroes as usize);
        object_offset = object_start_number.wrapping_mul(ALLOCATION_GRANULARITY);
        page_base.wrapping_add(object_offset) as *mut HeapObjectHeader
    }

    #[inline]
    pub unsafe fn set_bit<const MODE: u8>(this: *mut Self, header_address: *const u8) {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::object_start_index_and_bit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        // Only a single mutator thread can write to the bitmap, so no need for CAS.
        Self::store::<MODE>(
            this,
            cell_index,
            Self::load::<{ AccessMode::NonAtomic as u8 }>(this, cell_index)
                | 1i32.wrapping_shl(object_bit as u32) as u8,
        );
    }

    #[inline]
    pub unsafe fn clear_bit<const MODE: u8>(this: *mut Self, header_address: *const u8) {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::object_start_index_and_bit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        Self::store::<MODE>(
            this,
            cell_index,
            Self::load::<{ AccessMode::NonAtomic as u8 }>(this, cell_index)
                & !(1i32.wrapping_shl(object_bit as u32) as u8),
        );
    }

    #[inline]
    pub unsafe fn store<const A0: u8>(this: *mut Self, cell_index: usize, value: u8) {
        if A0 == AccessMode::NonAtomic as u8 {
            *array::index_mut(&raw mut (*this).object_start_bit_map, cell_index) = value;
            return;
        }
        let memory_order = MEMORY_ORDER_RELAXED;
        atomic_ref::new::<1>(array::index_mut(&raw mut (*this).object_start_bit_map, cell_index))
            .base
            .store(value, memory_order);
    }

    #[inline]
    pub unsafe fn load<const A0: u8>(this: *const Self, cell_index: usize) -> u8 {
        if A0 == AccessMode::NonAtomic as u8 {
            return *array::index(&raw const (*this).object_start_bit_map, cell_index);
        }
        let memory_order = MEMORY_ORDER_RELAXED;
        atomic_ref::new::<1>(array::index(&raw const (*this).object_start_bit_map, cell_index) as *mut u8)
            .base
            .load(memory_order)
    }

    /// Iterates all object starts recorded in the bitmap.
    ///
    /// The callback is of type
    ///   void(Address)
    /// and is passed the object start address as parameter.
    #[inline]
    pub unsafe fn iterate(this: *const Self, callback: impl Fn(*mut u8) + Copy) {
        let page_base = (this as usize & PAGE_BASE_MASK) as *mut u8;
        for cell_index in 0..Self::RESERVED_FOR_BITMAP {
            if *array::index(&raw const (*this).object_start_bit_map, cell_index) == 0 {
                continue;
            }
            let mut value = *array::index(&raw const (*this).object_start_bit_map, cell_index);
            while value != 0 {
                let trailing_zeroes = count_trailing_zeros_u8(value) as i32;
                let object_start_number = (cell_index * Self::BITS_PER_CELL).wrapping_add(trailing_zeroes as usize);
                let object_address = page_base.add(ALLOCATION_GRANULARITY.wrapping_mul(object_start_number));
                callback(object_address);
                // Clear current object bit in temporary value to advance iteration.
                value &= !(1i32 << (object_start_number & Self::CELL_MASK)) as u8;
            }
        }
    }

    #[inline]
    pub unsafe fn object_start_index_and_bit(
        this: *const Self,
        header_address: *const u8,
        cell_index: *mut usize,
        bit: *mut usize,
    ) {
        let object_offset = header_address as usize & PAGE_OFFSET_MASK;
        rt::dcheck!((object_offset & ALLOCATION_MASK) == 0);
        let object_start_number = object_offset / ALLOCATION_GRANULARITY;
        *cell_index = object_start_number / Self::BITS_PER_CELL;
        rt::dcheck!(Self::BITMAP_SIZE > *cell_index);
        *bit = object_start_number & Self::CELL_MASK;
    }

    /// Marks the bitmap as fully populated. Unpopulated bitmaps are in an
    /// inconsistent state and must be populated before they can be used to find
    /// object headers.
    #[inline]
    pub unsafe fn mark_as_fully_populated(this: *mut Self) {
        rt::dcheck!(!(*this).fully_populated);
        (*this).fully_populated = true;
    }

    /// Clear the object start bitmap.
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).fully_populated = false;
        fill_u8_wrap_iter(
            array::begin_mut(&raw mut (*this).object_start_bit_map),
            array::end_mut(&raw mut (*this).object_start_bit_map),
            &0,
        );
    }
}
