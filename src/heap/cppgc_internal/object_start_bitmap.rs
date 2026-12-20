// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-start-bitmap.h

use crate::lib::__algorithm::fill::fill___wrap_iter_u8_ptr_i32;
use crate::lib::__atomic::atomic_ref::atomic_ref_u8;
use crate::lib::__atomic::memory_order::{memory_order, memory_order_relaxed};
use crate::src::copies::base::bits::CountLeadingZeros_u8_8;
use crate::src::copies::lib::array::array_u8_2048;
use crate::src::heap::cppgc_internal::globals::{
    access_mode, kAllocationGranularity, kAllocationMask, kPageBaseMask, kPageOffsetMask, kPageSize,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

// A bitmap for recording object starts. Objects have to be allocated at
// minimum granularity of kGranularity.
//
// Depends on internals such as:
// - kBlinkPageSize
// - kAllocationGranularity
//
// ObjectStartBitmap supports concurrent reads from multiple threads but
// only a single mutator thread can write to it. ObjectStartBitmap relies on
// being allocated inside the same normal page.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmap {
    // `fully_populated_` is used to denote that the bitmap is populated with all
    // currently allocated objects on the page and is in a consistent state. It is
    // used to guard against using the bitmap for finding headers during
    // concurrent sweeping.
    //
    // Although this flag can be used by both the main thread and concurrent
    // sweeping threads, it is not atomic. The flag should never be accessed by
    // multiple threads at the same time. If data races are observed on this flag,
    // it likely means that the bitmap is queried while concurrent sweeping is
    // active, which is not supported and should be avoided.
    pub fully_populated_: bool,
    // The bitmap contains a bit for every kGranularity aligned address on a
    // a NormalPage, i.e., for a page of size kBlinkPageSize.
    pub object_start_bit_map_: array_u8_2048,
}

impl ObjectStartBitmap {
    // Granularity of addresses added to the bitmap.
    #[inline]
    pub unsafe fn Granularity() -> usize { kAllocationGranularity }

    // Maximum number of entries in the bitmap.
    #[inline]
    pub unsafe fn MaxEntries() -> usize { Self::kReservedForBitmap * Self::kBitsPerCell }

    pub const kBitsPerCell: usize = size_of::<u8>() * 8;

    pub const kCellMask: usize = Self::kBitsPerCell - 1;

    pub const kBitmapSize: usize =
        (kPageSize + (Self::kBitsPerCell * kAllocationGranularity - 1)) / (Self::kBitsPerCell * kAllocationGranularity);

    pub const kReservedForBitmap: usize = (Self::kBitmapSize + kAllocationMask) & !kAllocationMask;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).fully_populated_ = false;
        Self::Clear(this);
        Self::MarkAsFullyPopulated(this);
    }

    #[inline]
    pub unsafe fn FindHeader_1(
        this: *const Self,
        address_maybe_pointing_to_the_middle_of_object: *const u8,
    ) -> *mut HeapObjectHeader {
        let page_base: usize = address_maybe_pointing_to_the_middle_of_object as usize & kPageBaseMask;
        let mut object_offset: usize = address_maybe_pointing_to_the_middle_of_object as usize & kPageOffsetMask;
        let mut object_start_number: usize = object_offset / kAllocationGranularity;
        let mut cell_index: usize = object_start_number / Self::kBitsPerCell;
        let bit: usize = object_start_number & Self::kCellMask;
        let mut byte: u8 =
            Self::load_1(this, cell_index) & (1i32.wrapping_shl(bit.wrapping_add(1) as u32) as u8).wrapping_sub(1);
        while byte == 0 && cell_index != 0 {
            cell_index = cell_index.wrapping_sub(1);
            byte = Self::load_1(this, cell_index);
        }
        if byte == 0 {
            return std::ptr::null_mut::<HeapObjectHeader>();
        }
        let leading_zeroes = CountLeadingZeros_u8_8(byte) as i32;
        object_start_number = cell_index
            .wrapping_mul(Self::kBitsPerCell)
            .wrapping_add(Self::kBitsPerCell - 1)
            .wrapping_sub(leading_zeroes as usize);
        object_offset = object_start_number.wrapping_mul(kAllocationGranularity);
        page_base.wrapping_add(object_offset) as *mut HeapObjectHeader
    }

    #[inline]
    pub unsafe fn FindHeader_0(
        this: *const Self,
        address_maybe_pointing_to_the_middle_of_object: *const u8,
    ) -> *mut HeapObjectHeader {
        let page_base: usize = address_maybe_pointing_to_the_middle_of_object as usize & kPageBaseMask;
        let mut object_offset: usize = address_maybe_pointing_to_the_middle_of_object as usize & kPageOffsetMask;
        let mut object_start_number: usize = object_offset / kAllocationGranularity;
        let mut cell_index: usize = object_start_number / Self::kBitsPerCell;
        let bit: usize = object_start_number & Self::kCellMask;
        let mut byte: u8 =
            Self::load_0(this, cell_index) & (1i32.wrapping_shl(bit.wrapping_add(1) as u32) as u8).wrapping_sub(1);
        while byte == 0 && cell_index != 0 {
            cell_index = cell_index.wrapping_sub(1);
            byte = Self::load_0(this, cell_index);
        }
        if byte == 0 {
            return std::ptr::null_mut::<HeapObjectHeader>();
        }
        let leading_zeroes = CountLeadingZeros_u8_8(byte) as i32;
        object_start_number = cell_index
            .wrapping_mul(Self::kBitsPerCell)
            .wrapping_add(Self::kBitsPerCell - 1)
            .wrapping_sub(leading_zeroes as usize);
        object_offset = object_start_number.wrapping_mul(kAllocationGranularity);
        page_base.wrapping_add(object_offset) as *mut HeapObjectHeader
    }

    #[inline]
    pub unsafe fn SetBit_1(this: *mut Self, header_address: *const u8) {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::ObjectStartIndexAndBit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        // Only a single mutator thread can write to the bitmap, so no need for CAS.
        Self::store_1(this, cell_index, Self::load_0(this, cell_index) | 1i32.wrapping_shl(object_bit as u32) as u8);
    }

    #[inline]
    pub unsafe fn SetBit_0(this: *mut Self, header_address: *const u8) {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::ObjectStartIndexAndBit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        // Only a single mutator thread can write to the bitmap, so no need for CAS.
        Self::store_0(this, cell_index, Self::load_0(this, cell_index) | 1i32.wrapping_shl(object_bit as u32) as u8);
    }

    #[inline]
    pub unsafe fn ClearBit_1(this: *mut Self, header_address: *const u8) {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::ObjectStartIndexAndBit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        Self::store_1(this, cell_index, Self::load_0(this, cell_index) & !(1i32.wrapping_shl(object_bit as u32) as u8));
    }

    #[inline]
    pub unsafe fn ClearBit_0(this: *mut Self, header_address: *const u8) {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::ObjectStartIndexAndBit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        Self::store_0(this, cell_index, Self::load_0(this, cell_index) & !(1i32.wrapping_shl(object_bit as u32) as u8));
    }

    #[inline]
    pub unsafe fn store_1(this: *mut Self, cell_index: usize, value: u8) {
        if 1 == access_mode::kNonAtomic {
            *array_u8_2048::op_index(&raw mut (*this).object_start_bit_map_, cell_index) = value;
            return;
        }
        let kMemoryOrder: memory_order = memory_order_relaxed;
        atomic_ref_u8::new(array_u8_2048::op_index(&raw mut (*this).object_start_bit_map_, cell_index))
            .base
            .store(value, kMemoryOrder);
    }

    #[inline]
    pub unsafe fn store_0(this: *mut Self, cell_index: usize, value: u8) {
        if 0 == access_mode::kNonAtomic {
            *array_u8_2048::op_index(&raw mut (*this).object_start_bit_map_, cell_index) = value;
            return;
        }
        let kMemoryOrder: memory_order = memory_order_relaxed;
        atomic_ref_u8::new(array_u8_2048::op_index(&raw mut (*this).object_start_bit_map_, cell_index))
            .base
            .store(value, kMemoryOrder);
    }

    #[inline]
    pub unsafe fn load_1(this: *const Self, cell_index: usize) -> u8 {
        if 1 == access_mode::kNonAtomic {
            return *array_u8_2048::op_index_const(&raw const (*this).object_start_bit_map_, cell_index);
        }
        let kMemoryOrder: memory_order = memory_order_relaxed;
        atomic_ref_u8::new(
            array_u8_2048::op_index_const(&raw const (*this).object_start_bit_map_, cell_index) as *mut u8
        )
        .base
        .load(kMemoryOrder)
    }

    #[inline]
    pub unsafe fn load_0(this: *const Self, cell_index: usize) -> u8 {
        if 0 == access_mode::kNonAtomic {
            return *array_u8_2048::op_index_const(&raw const (*this).object_start_bit_map_, cell_index);
        }
        let kMemoryOrder: memory_order = memory_order_relaxed;
        atomic_ref_u8::new(
            array_u8_2048::op_index_const(&raw const (*this).object_start_bit_map_, cell_index) as *mut u8
        )
        .base
        .load(kMemoryOrder)
    }

    #[inline]
    pub unsafe fn ObjectStartIndexAndBit(
        this: *const Self,
        header_address: *const u8,
        cell_index: *mut usize,
        bit: *mut usize,
    ) {
        let object_offset: usize = header_address as usize & kPageOffsetMask;
        let object_start_number: usize = object_offset / kAllocationGranularity;
        *cell_index = object_start_number / Self::kBitsPerCell;
        *bit = object_start_number & Self::kCellMask;
    }

    #[inline]
    pub unsafe fn MarkAsFullyPopulated(this: *mut Self) { (*this).fully_populated_ = true; }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).fully_populated_ = false;
        fill___wrap_iter_u8_ptr_i32(
            array_u8_2048::begin(&raw mut (*this).object_start_bit_map_),
            array_u8_2048::end(&raw mut (*this).object_start_bit_map_),
            &0,
        );
    }
}
