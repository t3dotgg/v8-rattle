// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/data.h

use crate::src::base::unique_array::UniqueArray_const_u8;
use crate::src::base::vector::Vector_u16;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::lib::__vector::vector::vector_Value;
use crate::src::copies::lib::span::span_const_i32;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::array::{
    array_DirectHandle_Object_3, array_DirectHandle_Object_4, array_NonTrivial_i32_0, array_NonTrivial_i32_10,
    array_NonTrivial_i32_15, array_NonTrivial_i32_17, array_NonTrivial_i32_19, array_NonTrivial_i32_2,
    array_NonTrivial_i32_5, array_NonTrivial_i32_7, array_NonTrivial_i32_9, array_RegisterRepresentation_4,
};
use crate::test_::unittests::copies::src::base::small_vector::{
    SmallVector_Float32_5, SmallVector_Float32_9, SmallVector_RegisterRepresentation_1,
    SmallVector_RegisterRepresentation_3, SmallVector_RegisterRepresentation_9, SmallVector_u8_10, SmallVector_u8_16,
    SmallVector_u8_220, SmallVector_u8_232, SmallVector_u8_255, SmallVector_u8_402, SmallVector_u8_652,
};
use crate::test_::unittests::copies::src::zone::zone_containers::ZoneVector_Case;

#[inline]
pub unsafe fn data_array_NonTrivial_i32_0(__c: *mut array_NonTrivial_i32_0) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_0::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_10(__c: *mut array_NonTrivial_i32_10) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_10::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_15(__c: *mut array_NonTrivial_i32_15) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_15::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_17(__c: *mut array_NonTrivial_i32_17) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_17::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_19(__c: *mut array_NonTrivial_i32_19) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_19::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_2(__c: *mut array_NonTrivial_i32_2) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_2::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_5(__c: *mut array_NonTrivial_i32_5) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_5::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_7(__c: *mut array_NonTrivial_i32_7) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_7::data(__c)
}

#[inline]
pub unsafe fn data_array_NonTrivial_i32_9(__c: *mut array_NonTrivial_i32_9) -> *mut NonTrivial_i32 {
    array_NonTrivial_i32_9::data(__c)
}

#[inline]
pub unsafe fn data_array_DirectHandle_Object_3(__c: *mut array_DirectHandle_Object_3) -> *mut DirectHandle_Object {
    array_DirectHandle_Object_3::data(__c)
}

#[inline]
pub unsafe fn data_array_DirectHandle_Object_4(__c: *mut array_DirectHandle_Object_4) -> *mut DirectHandle_Object {
    array_DirectHandle_Object_4::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_u8_10(__c: *mut SmallVector_u8_10) -> *mut u8 { SmallVector_u8_10::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_16(__c: *mut SmallVector_u8_16) -> *mut u8 { SmallVector_u8_16::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_220(__c: *mut SmallVector_u8_220) -> *mut u8 { SmallVector_u8_220::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_232(__c: *mut SmallVector_u8_232) -> *mut u8 { SmallVector_u8_232::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_255(__c: *mut SmallVector_u8_255) -> *mut u8 { SmallVector_u8_255::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_402(__c: *mut SmallVector_u8_402) -> *mut u8 { SmallVector_u8_402::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_u8_652(__c: *mut SmallVector_u8_652) -> *mut u8 { SmallVector_u8_652::data(__c) }

#[inline]
pub unsafe fn data_SmallVector_Float32_5(__c: *mut SmallVector_Float32_5) -> *mut Float32 {
    SmallVector_Float32_5::data(__c)
}

#[inline]
pub unsafe fn data_SmallVector_Float32_9(__c: *mut SmallVector_Float32_9) -> *mut Float32 {
    SmallVector_Float32_9::data(__c)
}

#[inline]
pub unsafe fn data_d0a3(__c: *mut SmallVector_RegisterRepresentation_1) -> *mut RegisterRepresentation {
    SmallVector_RegisterRepresentation_1::data(__c)
}

#[inline]
pub unsafe fn data_f586(__c: *mut SmallVector_RegisterRepresentation_3) -> *mut RegisterRepresentation {
    SmallVector_RegisterRepresentation_3::data(__c)
}

#[inline]
pub unsafe fn data_04e2(__c: *mut SmallVector_RegisterRepresentation_9) -> *mut RegisterRepresentation {
    SmallVector_RegisterRepresentation_9::data(__c)
}

#[inline]
pub unsafe fn data_ZoneVector_Case(__c: *mut ZoneVector_Case) -> *mut SwitchOp_Case { ZoneVector_Case::data(__c) }

#[inline]
pub unsafe fn data_array_RegisterRepresentation_4(
    __c: *const array_RegisterRepresentation_4,
) -> *const RegisterRepresentation {
    array_RegisterRepresentation_4::data(__c)
}

#[inline]
pub unsafe fn data_span_const_i32(__c: span_const_i32) -> *const i32 { __c.data() }

#[inline]
pub unsafe fn data_vector_Value(__c: *const vector_Value) -> *const DebugSideTable_Entry_Value {
    vector_Value::data(__c)
}

#[inline]
pub unsafe fn data_UniqueArray_const_u8(__c: *const UniqueArray_const_u8) -> *const u8 {
    UniqueArray_const_u8::data(__c)
}

#[inline]
pub unsafe fn data_Vector_u16(__c: Vector_u16) -> *mut u16 { __c.data() }

#[inline]
pub unsafe fn data_const_i32_3(__array: *const [i32; 3]) -> *const i32 { __array as *const i32 }

#[inline]
pub unsafe fn data_const_u8_22(__array: *const [u8; 22]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_23(__array: *const [u8; 23]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_24(__array: *const [u8; 24]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_25(__array: *const [u8; 25]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_33(__array: *const [u8; 33]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_45(__array: *const [u8; 45]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_46(__array: *const [u8; 46]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_const_u8_61(__array: *const [u8; 61]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn data_i32_3(__array: *mut [i32; 3]) -> *mut i32 { __array as *mut i32 }

#[inline]
pub unsafe fn data_u8_115(__array: *mut [u8; 115]) -> *mut u8 { __array as *mut u8 }

#[inline]
pub unsafe fn data_u8_12(__array: *mut [u8; 12]) -> *mut u8 { __array as *mut u8 }

#[inline]
pub unsafe fn data_u8_26(__array: *mut [u8; 26]) -> *mut u8 { __array as *mut u8 }

#[inline]
pub unsafe fn data_u8_37(__array: *mut [u8; 37]) -> *mut u8 { __array as *mut u8 }

#[inline]
pub unsafe fn data_DirectHandle_Object_6(__array: *mut [DirectHandle_Object; 6]) -> *mut DirectHandle_Object {
    __array as *mut DirectHandle_Object
}

#[inline]
pub unsafe fn data_Simd128_3(__array: *mut [Simd128; 3]) -> *mut Simd128 { __array as *mut Simd128 }

#[inline]
pub unsafe fn data_Simd128_5(__array: *mut [Simd128; 5]) -> *mut Simd128 { __array as *mut Simd128 }

#[inline]
pub unsafe fn data_Simd128_6(__array: *mut [Simd128; 6]) -> *mut Simd128 { __array as *mut Simd128 }
