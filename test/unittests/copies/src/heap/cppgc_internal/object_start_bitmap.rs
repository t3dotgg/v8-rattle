// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-start-bitmap.h

use crate::lib::array::__Cr_array_b7f31;
use crate::src::copies::base::bits::CountTrailingZeros_u8_8;
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kPageBaseMask};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::test_::unittests::heap::cppgc::object_start_bitmap_unittest::{
    ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_TestBody_Lambda,
    ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_Lambda, ObjectStartBitmapTest_IsEmpty_Lambda,
};

impl ObjectStartBitmap {
    #[inline]
    pub unsafe fn CheckBit_0(this: *const Self, header_address: *const u8) -> bool {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::ObjectStartIndexAndBit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        (Self::load::<0>(this, cell_index) as i32 & 1i32.wrapping_shl(object_bit as u32)) != 0
    }

    /// Iterates all object starts recorded in the bitmap.
    ///
    /// The callback is of type
    ///   void(Address)
    /// and is passed the object start address as parameter.
    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_const_219_31a36(
        this: *const Self,
        callback: ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_TestBody_Lambda,
    ) {
        let page_base = (this as usize & kPageBaseMask) as *mut u8;
        for cell_index in 0..Self::kReservedForBitmap {
            if *__Cr_array_b7f31::<u8, 2048>::op_index_const(&raw const (*this).object_start_bit_map_, cell_index) == 0
            {
                continue;
            }
            let mut value =
                *__Cr_array_b7f31::<u8, 2048>::op_index_const(&raw const (*this).object_start_bit_map_, cell_index);
            while value != 0 {
                let trailing_zeroes = CountTrailingZeros_u8_8(value) as i32;
                let object_start_number =
                    cell_index.wrapping_mul(Self::kBitsPerCell).wrapping_add(trailing_zeroes as usize);
                let object_address = page_base.add(kAllocationGranularity.wrapping_mul(object_start_number));
                ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_TestBody_Lambda::call(
                    &raw const callback,
                    object_address,
                );
                // Clear current object bit in temporary value to advance iteration.
                value &= !1i32.wrapping_shl((object_start_number & Self::kCellMask) as u32) as u8;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_const_219_a8ab2(
        this: *const Self,
        callback: ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_Lambda,
    ) {
        let page_base = (this as usize & kPageBaseMask) as *mut u8;
        for cell_index in 0..Self::kReservedForBitmap {
            if *__Cr_array_b7f31::<u8, 2048>::op_index_const(&raw const (*this).object_start_bit_map_, cell_index) == 0
            {
                continue;
            }
            let mut value =
                *__Cr_array_b7f31::<u8, 2048>::op_index_const(&raw const (*this).object_start_bit_map_, cell_index);
            while value != 0 {
                let trailing_zeroes = CountTrailingZeros_u8_8(value) as i32;
                let object_start_number =
                    cell_index.wrapping_mul(Self::kBitsPerCell).wrapping_add(trailing_zeroes as usize);
                let object_address = page_base.add(kAllocationGranularity.wrapping_mul(object_start_number));
                ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_Lambda::call(
                    &raw const callback,
                    object_address,
                );
                // Clear current object bit in temporary value to advance iteration.
                value &= !1i32.wrapping_shl((object_start_number & Self::kCellMask) as u32) as u8;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Iterate_Lambda_Lambda_const_219_d80f7(
        this: *const Self,
        callback: ObjectStartBitmapTest_IsEmpty_Lambda,
    ) {
        let page_base = (this as usize & kPageBaseMask) as *mut u8;
        for cell_index in 0..Self::kReservedForBitmap {
            if *__Cr_array_b7f31::<u8, 2048>::op_index_const(&raw const (*this).object_start_bit_map_, cell_index) == 0
            {
                continue;
            }
            let mut value =
                *__Cr_array_b7f31::<u8, 2048>::op_index_const(&raw const (*this).object_start_bit_map_, cell_index);
            while value != 0 {
                let trailing_zeroes = CountTrailingZeros_u8_8(value) as i32;
                let object_start_number =
                    cell_index.wrapping_mul(Self::kBitsPerCell).wrapping_add(trailing_zeroes as usize);
                let object_address = page_base.add(kAllocationGranularity.wrapping_mul(object_start_number));
                ObjectStartBitmapTest_IsEmpty_Lambda::call(&raw const callback, object_address);
                // Clear current object bit in temporary value to advance iteration.
                value &= !1i32.wrapping_shl((object_start_number & Self::kCellMask) as u32) as u8;
            }
        }
    }
}
