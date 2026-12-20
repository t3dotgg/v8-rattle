// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::src::base::vector::Vector_u16;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::__vector::vector::vector_Value;
use crate::src::copies::lib::span::span_const_i32;
use crate::src::handles::handles::DirectHandle_Object;
use crate::test_::unittests::copies::lib::array::{
    array_DirectHandle_Object_3, array_DirectHandle_Object_4, array_NonTrivial_i32_0, array_NonTrivial_i32_10,
    array_NonTrivial_i32_15, array_NonTrivial_i32_17, array_NonTrivial_i32_19, array_NonTrivial_i32_2,
    array_NonTrivial_i32_5, array_NonTrivial_i32_7, array_NonTrivial_i32_9, array_RegisterRepresentation_4,
};
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_d56c;
use crate::test_::unittests::copies::src::base::small_vector::{
    SmallVector_Float32_5, SmallVector_Float32_9, SmallVector_RegisterRepresentation_1,
    SmallVector_RegisterRepresentation_3, SmallVector_RegisterRepresentation_9, SmallVector_u8_10, SmallVector_u8_16,
    SmallVector_u8_220, SmallVector_u8_232, SmallVector_u8_255, SmallVector_u8_402, SmallVector_u8_652,
};
use crate::test_::unittests::copies::src::zone::zone_containers::ZoneVector_Case;

#[inline]
pub unsafe fn size_array_NonTrivial_i32_0(__c: array_NonTrivial_i32_0) -> usize { __c.size() }

#[inline]
pub unsafe fn size_array_NonTrivial_i32_10(__c: *const array_NonTrivial_i32_10) -> usize {
    array_NonTrivial_i32_10::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_15(__c: *const array_NonTrivial_i32_15) -> usize {
    array_NonTrivial_i32_15::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_17(__c: *const array_NonTrivial_i32_17) -> usize {
    array_NonTrivial_i32_17::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_19(__c: *const array_NonTrivial_i32_19) -> usize {
    array_NonTrivial_i32_19::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_2(__c: *const array_NonTrivial_i32_2) -> usize {
    array_NonTrivial_i32_2::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_5(__c: *const array_NonTrivial_i32_5) -> usize {
    array_NonTrivial_i32_5::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_7(__c: *const array_NonTrivial_i32_7) -> usize {
    array_NonTrivial_i32_7::size(__c)
}

#[inline]
pub unsafe fn size_array_NonTrivial_i32_9(__c: *const array_NonTrivial_i32_9) -> usize {
    array_NonTrivial_i32_9::size(__c)
}

#[inline]
pub unsafe fn size_array_DirectHandle_Object_3(__c: *const array_DirectHandle_Object_3) -> usize {
    array_DirectHandle_Object_3::size(__c)
}

#[inline]
pub unsafe fn size_array_DirectHandle_Object_4(__c: *const array_DirectHandle_Object_4) -> usize {
    array_DirectHandle_Object_4::size(__c)
}

#[inline]
pub unsafe fn size_array_RegisterRepresentation_4(__c: array_RegisterRepresentation_4) -> usize { __c.size() }

#[inline]
pub unsafe fn size_a626(__c: initializer_list_d56c) -> usize { __c.size() }

#[inline]
pub unsafe fn size_span_const_i32(__c: span_const_i32) -> usize { __c.size() }

#[inline]
pub unsafe fn size_vector_Value(__c: *const vector_Value) -> usize { vector_Value::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_10(__c: *const SmallVector_u8_10) -> usize { SmallVector_u8_10::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_16(__c: *const SmallVector_u8_16) -> usize { SmallVector_u8_16::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_220(__c: *const SmallVector_u8_220) -> usize { SmallVector_u8_220::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_232(__c: *const SmallVector_u8_232) -> usize { SmallVector_u8_232::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_255(__c: *const SmallVector_u8_255) -> usize { SmallVector_u8_255::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_402(__c: *const SmallVector_u8_402) -> usize { SmallVector_u8_402::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_u8_652(__c: *const SmallVector_u8_652) -> usize { SmallVector_u8_652::size(__c) }

#[inline]
pub unsafe fn size_SmallVector_Float32_5(__c: *const SmallVector_Float32_5) -> usize {
    SmallVector_Float32_5::size(__c)
}

#[inline]
pub unsafe fn size_SmallVector_Float32_9(__c: *const SmallVector_Float32_9) -> usize {
    SmallVector_Float32_9::size(__c)
}

#[inline]
pub unsafe fn size_f008(__c: *const SmallVector_RegisterRepresentation_1) -> usize {
    SmallVector_RegisterRepresentation_1::size(__c)
}

#[inline]
pub unsafe fn size_fd18(__c: *const SmallVector_RegisterRepresentation_3) -> usize {
    SmallVector_RegisterRepresentation_3::size(__c)
}

#[inline]
pub unsafe fn size_49b0(__c: *const SmallVector_RegisterRepresentation_9) -> usize {
    SmallVector_RegisterRepresentation_9::size(__c)
}

#[inline]
pub unsafe fn size_Vector_u16(__c: Vector_u16) -> usize { __c.size() }

#[inline]
pub unsafe fn size_ZoneVector_Case(__c: *const ZoneVector_Case) -> usize { ZoneVector_Case::size(__c) }

#[inline]
pub unsafe fn size_i32_3(p1: *const [i32; 3]) -> usize { 3 }

#[inline]
pub unsafe fn size_u8_115(p1: *const [u8; 115]) -> usize { 115 }

#[inline]
pub unsafe fn size_u8_12(p1: *const [u8; 12]) -> usize { 12 }

#[inline]
pub unsafe fn size_u8_22(p1: *const [u8; 22]) -> usize { 22 }

#[inline]
pub unsafe fn size_u8_23(p1: *const [u8; 23]) -> usize { 23 }

#[inline]
pub unsafe fn size_u8_24(p1: *const [u8; 24]) -> usize { 24 }

#[inline]
pub unsafe fn size_u8_25(p1: *const [u8; 25]) -> usize { 25 }

#[inline]
pub unsafe fn size_u8_26(p1: *const [u8; 26]) -> usize { 26 }

#[inline]
pub unsafe fn size_u8_33(p1: *const [u8; 33]) -> usize { 33 }

#[inline]
pub unsafe fn size_u8_37(p1: *const [u8; 37]) -> usize { 37 }

#[inline]
pub unsafe fn size_u8_45(p1: *const [u8; 45]) -> usize { 45 }

#[inline]
pub unsafe fn size_u8_46(p1: *const [u8; 46]) -> usize { 46 }

#[inline]
pub unsafe fn size_u8_61(p1: *const [u8; 61]) -> usize { 61 }

#[inline]
pub unsafe fn size_DirectHandle_Object_6(p1: *const [DirectHandle_Object; 6]) -> usize { 6 }

#[inline]
pub unsafe fn size_Simd128_3(p1: *const [Simd128; 3]) -> usize { 3 }

#[inline]
pub unsafe fn size_Simd128_5(p1: *const [Simd128; 5]) -> usize { 5 }

#[inline]
pub unsafe fn size_Simd128_6(p1: *const [Simd128; 6]) -> usize { 6 }
