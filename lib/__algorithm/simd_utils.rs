//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/simd_utils.h

use crate::src::copies::lib::__bit::countr::{__countr_zero_u16, __countr_zero_u32, __countr_zero_u8};
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1_2_3, integer_sequence_usize_0_1_2_3_4_4fe6, integer_sequence_usize_0_1_2_3_4_5e86,
};

// This isn't inlined without always_inline when loading chars.
#[inline(always)]
pub unsafe fn __load_vector_i8x32_const_i8_ptr(__iter: *const i8) -> rt::Vector<i8, 32> {
    __load_vector_i8x32_const_i8_ptr_Lambda::call_0_1_2_3_4_5_6_7_4734(
        &__load_vector_i8x32_const_i8_ptr_Lambda { __iter },
        integer_sequence_usize_0_1_2_3_4_5e86 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_08b61(__iter: *const u16) -> rt::Vector<u16, 16> {
    __Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_02d80::call_0_1_2_3_4_5_6_7_7053(
        &__Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_02d80 { __iter },
        integer_sequence_usize_0_1_2_3_4_4fe6 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4_const_usize_ptr(__iter: *const usize) -> rt::Vector<u64, 4> {
    __load_vector_usizex4_const_usize_ptr_Lambda::call_0_1_2_3(
        &__load_vector_usizex4_const_usize_ptr_Lambda { __iter },
        integer_sequence_usize_0_1_2_3 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4_usize_ptr(__iter: *mut usize) -> rt::Vector<u64, 4> {
    __load_vector_usizex4_usize_ptr_Lambda::call_0_1_2_3(
        &__load_vector_usizex4_usize_ptr_Lambda { __iter },
        integer_sequence_usize_0_1_2_3 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __Cr___load_vector_u16x16_const_u16_ptr_u16_ptr_114_38e37(__iter: *const u16) -> rt::Vector<u16, 16> {
    __Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_b6e33::call_0_1_2_3_4_5_6_7_5862(
        &__Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_b6e33 { __iter },
        integer_sequence_usize_0_1_2_3_4_4fe6 { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __load_vector_i8x32_const_i8_ptr_Lambda {
    pub __iter: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_02d80 {
    pub __iter: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_b6e33 {
    pub __iter: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __load_vector_usizex4_const_usize_ptr_Lambda {
    pub __iter: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __load_vector_usizex4_usize_ptr_Lambda {
    pub __iter: *mut usize,
}

impl __load_vector_i8x32_const_i8_ptr_Lambda {
    #[inline(always)]
    pub unsafe fn call_0_1_2_3_4_5_6_7_4734(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_5e86,
    ) -> rt::Vector<i8, 32> {
        rt::vector::of([
            *(*this).__iter.add(0),
            *(*this).__iter.add(1),
            *(*this).__iter.add(2),
            *(*this).__iter.add(3),
            *(*this).__iter.add(4),
            *(*this).__iter.add(5),
            *(*this).__iter.add(6),
            *(*this).__iter.add(7),
            *(*this).__iter.add(8),
            *(*this).__iter.add(9),
            *(*this).__iter.add(10),
            *(*this).__iter.add(11),
            *(*this).__iter.add(12),
            *(*this).__iter.add(13),
            *(*this).__iter.add(14),
            *(*this).__iter.add(15),
            *(*this).__iter.add(16),
            *(*this).__iter.add(17),
            *(*this).__iter.add(18),
            *(*this).__iter.add(19),
            *(*this).__iter.add(20),
            *(*this).__iter.add(21),
            *(*this).__iter.add(22),
            *(*this).__iter.add(23),
            *(*this).__iter.add(24),
            *(*this).__iter.add(25),
            *(*this).__iter.add(26),
            *(*this).__iter.add(27),
            *(*this).__iter.add(28),
            *(*this).__iter.add(29),
            *(*this).__iter.add(30),
            *(*this).__iter.add(31),
        ])
    }
}

impl __Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_02d80 {
    #[inline(always)]
    pub unsafe fn call_0_1_2_3_4_5_6_7_7053(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_4fe6,
    ) -> rt::Vector<u16, 16> {
        rt::vector::of([
            *(*this).__iter.add(0),
            *(*this).__iter.add(1),
            *(*this).__iter.add(2),
            *(*this).__iter.add(3),
            *(*this).__iter.add(4),
            *(*this).__iter.add(5),
            *(*this).__iter.add(6),
            *(*this).__iter.add(7),
            *(*this).__iter.add(8),
            *(*this).__iter.add(9),
            *(*this).__iter.add(10),
            *(*this).__iter.add(11),
            *(*this).__iter.add(12),
            *(*this).__iter.add(13),
            *(*this).__iter.add(14),
            *(*this).__iter.add(15),
        ])
    }
}

impl __load_vector_usizex4_const_usize_ptr_Lambda {
    #[inline(always)]
    pub unsafe fn call_0_1_2_3(this: *const Self, p1: integer_sequence_usize_0_1_2_3) -> rt::Vector<u64, 4> {
        rt::vector::of([
            *(*this).__iter.add(0) as u64,
            *(*this).__iter.add(1) as u64,
            *(*this).__iter.add(2) as u64,
            *(*this).__iter.add(3) as u64,
        ])
    }
}

impl __Cr___load_vector_u16x16_const_u16_ptr_Lambda_115_b6e33 {
    #[inline(always)]
    pub unsafe fn call_0_1_2_3_4_5_6_7_5862(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_4fe6,
    ) -> rt::Vector<u16, 16> {
        rt::vector::of([
            *(*this).__iter.add(0),
            *(*this).__iter.add(1),
            *(*this).__iter.add(2),
            *(*this).__iter.add(3),
            *(*this).__iter.add(4),
            *(*this).__iter.add(5),
            *(*this).__iter.add(6),
            *(*this).__iter.add(7),
            *(*this).__iter.add(8),
            *(*this).__iter.add(9),
            *(*this).__iter.add(10),
            *(*this).__iter.add(11),
            *(*this).__iter.add(12),
            *(*this).__iter.add(13),
            *(*this).__iter.add(14),
            *(*this).__iter.add(15),
        ])
    }
}

impl __load_vector_usizex4_usize_ptr_Lambda {
    #[inline(always)]
    pub unsafe fn call_0_1_2_3(this: *const Self, p1: integer_sequence_usize_0_1_2_3) -> rt::Vector<u64, 4> {
        rt::vector::of([
            *(*this).__iter.add(0) as u64,
            *(*this).__iter.add(1) as u64,
            *(*this).__iter.add(2) as u64,
            *(*this).__iter.add(3) as u64,
        ])
    }
}

pub unsafe fn __any_of_isize_4(__vec: rt::x86::__m256i) -> bool { rt::vector::bits(__vec) as u8 != 0 }

pub unsafe fn __any_of_i16_16(__vec: rt::Vector<i16, 16>) -> bool { rt::vector::bits(__vec) as u16 != 0 }

pub unsafe fn __all_of_i8_32(__vec: rt::Vector<i8, 32>) -> bool { rt::vector::bits(__vec) as u32 == u32::MAX }

pub unsafe fn __all_of_i16_16(__vec: rt::Vector<i16, 16>) -> bool { rt::vector::bits(__vec) as u16 == 65535 }

pub unsafe fn __find_first_set_i8_32(mut __vec: rt::Vector<i8, 32>) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = __find_first_set_i8_32_Lambda { __vec: &raw mut __vec };
    __find_first_set_i8_32_Lambda::call_u32(&raw const impl_, 0)
}

pub unsafe fn __find_first_set_isize_4(mut __vec: rt::x86::__m256i) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = __find_first_set_isize_4_Lambda { __vec: &raw mut __vec };
    __find_first_set_isize_4_Lambda::call_u8(&raw const impl_, 0)
}

pub unsafe fn __find_first_set_i16_16(mut __vec: rt::Vector<i16, 16>) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = __find_first_set_i16_16_Lambda { __vec: &raw mut __vec };
    __find_first_set_i16_16_Lambda::call_u16(&raw const impl_, 0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_first_set_i16_16_Lambda {
    pub __vec: *mut rt::Vector<i16, 16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_first_set_i8_32_Lambda {
    pub __vec: *mut rt::Vector<i8, 32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_first_set_isize_4_Lambda {
    pub __vec: *mut rt::x86::__m256i,
}

impl __find_first_set_i8_32_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, p1: u32) -> usize {
        (__countr_zero_u32(rt::vector::bits(*(*this).__vec) as u32) as usize).min(32)
    }
}

impl __find_first_set_isize_4_Lambda {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, p1: u8) -> usize {
        (__countr_zero_u8(rt::vector::bits(*(*this).__vec) as u8) as usize).min(4)
    }
}

impl __find_first_set_i16_16_Lambda {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, p1: u16) -> usize {
        (__countr_zero_u16(rt::vector::bits(*(*this).__vec) as u16) as usize).min(16)
    }
}

pub unsafe fn __find_first_not_set_i8_32(__vec: rt::Vector<i8, 32>) -> usize { __find_first_set_i8_32(!__vec) }

pub unsafe fn __find_first_not_set_i16_16(__vec: rt::Vector<i16, 16>) -> usize { __find_first_set_i16_16(!__vec) }
