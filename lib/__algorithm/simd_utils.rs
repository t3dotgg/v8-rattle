//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/simd_utils.h

use crate::lib::__bit::countr::__countr_zero;
use crate::lib::__utility::integer_sequence::__Cr_integer_sequence_6d1a1;
use crate::src::copies::lib::__bit::countr::{__countr_zero_u16, __countr_zero_u8};
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1_2_3_4_4fe6, integer_sequence_usize_0_1_2_3_4_5e86,
};

/// This isn't inlined without always_inline when loading chars.
#[inline(always)]
pub unsafe fn __load_vector_i8x32_const_i8_ptr(__iter: *const i8) -> rt::Vector<i8, 32> {
    __load_vector_Lambda::<rt::Vector<i8, 32>, *const i8>::call_0_1_2_3_4_5_6_7_4734(
        &__load_vector_Lambda::<rt::Vector<i8, 32>, *const i8> { __iter, _of: std::marker::PhantomData },
        integer_sequence_usize_0_1_2_3_4_5e86 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __load_vector(__iter: *const u16) -> rt::Vector<u16, 16> {
    __load_vector_Lambda::<rt::Vector<u16, 16>, *const u16>::call(
        &__load_vector_Lambda::<rt::Vector<u16, 16>, *const u16> { __iter, _of: std::marker::PhantomData },
        integer_sequence_usize_0_1_2_3_4_4fe6 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4_const_usize_ptr(__iter: *const usize) -> rt::Vector<u64, 4> {
    __load_vector_Lambda::<rt::Vector<u64, 4>, *const usize>::__Cr_call_0_1_2_3_integer_sequence_usize_0_1_2_3_const_115_04a82(&__load_vector_Lambda::<rt::Vector<u64, 4>, *const usize> { __iter, _of: std::marker::PhantomData }, __Cr_integer_sequence_6d1a1::<usize> { _empty: 0, _of: std::marker::PhantomData })
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4_usize_ptr(__iter: *mut usize) -> rt::Vector<u64, 4> {
    __load_vector_Lambda::<rt::Vector<u64, 4>, *mut usize>::__Cr_call_0_1_2_3_integer_sequence_usize_0_1_2_3_const_115_9db6f(&__load_vector_Lambda::<rt::Vector<u64, 4>, *mut usize> { __iter, _of: std::marker::PhantomData }, __Cr_integer_sequence_6d1a1::<usize> { _empty: 0, _of: std::marker::PhantomData })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __load_vector_Lambda<_VecT, _Iter> {
    pub __iter: _Iter,
    pub _of: std::marker::PhantomData<_VecT>,
}

impl __load_vector_Lambda<rt::Vector<i8, 32>, *const i8> {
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

impl __load_vector_Lambda<rt::Vector<u16, 16>, *const u16> {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_4fe6) -> rt::Vector<u16, 16> {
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

impl __load_vector_Lambda<rt::Vector<u64, 4>, *const usize> {
    #[inline(always)]
    pub unsafe fn __Cr_call_0_1_2_3_integer_sequence_usize_0_1_2_3_const_115_04a82(
        this: *const Self,
        p1: __Cr_integer_sequence_6d1a1<usize>,
    ) -> rt::Vector<u64, 4> {
        rt::vector::of([
            *(*this).__iter.add(0) as u64,
            *(*this).__iter.add(1) as u64,
            *(*this).__iter.add(2) as u64,
            *(*this).__iter.add(3) as u64,
        ])
    }
}

impl __load_vector_Lambda<rt::Vector<u64, 4>, *mut usize> {
    #[inline(always)]
    pub unsafe fn __Cr_call_0_1_2_3_integer_sequence_usize_0_1_2_3_const_115_9db6f(
        this: *const Self,
        p1: __Cr_integer_sequence_6d1a1<usize>,
    ) -> rt::Vector<u64, 4> {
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
    let impl_ = __find_first_set_i8_32_Lambda { __vec: &raw mut __vec, _of: std::marker::PhantomData };
    __find_first_set_i8_32_Lambda::call_u32(&raw const impl_, 0)
}

pub unsafe fn __find_first_set_isize_4(mut __vec: rt::x86::__m256i) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = __find_first_set_isize_4_Lambda { __vec: &raw mut __vec, _of: std::marker::PhantomData };
    __find_first_set_isize_4_Lambda::call_u8(&raw const impl_, 0)
}

pub unsafe fn __find_first_set_i16_16(mut __vec: rt::Vector<i16, 16>) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = __find_first_set_i16_16_Lambda { __vec: &raw mut __vec, _of: std::marker::PhantomData };
    __find_first_set_i16_16_Lambda::call_u16(&raw const impl_, 0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_first_set_Lambda<_Tp, const _Np: usize, T> {
    pub __vec: *mut T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __find_first_set_i16_16_Lambda = __find_first_set_Lambda<i16, 16, rt::Vector<i16, 16>>;

pub type __find_first_set_i8_32_Lambda = __find_first_set_Lambda<i8, 32, rt::Vector<i8, 32>>;

pub type __find_first_set_isize_4_Lambda = __find_first_set_Lambda<isize, 4, rt::x86::__m256i>;

impl __find_first_set_i8_32_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, p1: u32) -> usize {
        (__countr_zero(rt::vector::bits(*(*this).__vec) as u32) as usize).min(32)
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
