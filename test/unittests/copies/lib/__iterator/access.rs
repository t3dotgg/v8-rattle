// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::array::array_i32_4;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::vector::Vector_i32;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i32_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr,
};
use crate::src::copies::lib::array::array_u8_4;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_SubType_ptr, __wrap_iter_const_ValType_ptr,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_FieldType, vector_SubType, vector_ValType};
use crate::test_::unittests::copies::lib::array::{
    array_i8_4, array_u32_4, array_u8_0, array_u8_1, array_u8_19, array_u8_2, array_u8_5, array_u8_6, array_u8_7,
};
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_NonTrivial_i32;
use crate::test_::unittests::copies::src::base::vector::{Vector_Float32, Vector_Simd128};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::OldSignalHandler;

#[inline]
pub unsafe fn begin_const_i8_44(__array: *const [i8; 44]) -> *const i8 { __array as *const i8 }

#[inline]
pub unsafe fn begin_const_u8_12(__array: *const [u8; 12]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn begin_const_u8_4(__array: *const [u8; 4]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn begin_const_usize_5(__array: *const [usize; 5]) -> *const usize { __array as *const usize }

#[inline]
pub unsafe fn begin_const_ValueType_35(__array: *const [ValueType; 35]) -> *const ValueType {
    __array as *const ValueType
}

#[inline]
pub unsafe fn begin_const_ValueType_7(__array: *const [ValueType; 7]) -> *const ValueType {
    __array as *const ValueType
}

#[inline]
pub unsafe fn begin_OldSignalHandler_6(__array: *mut [OldSignalHandler; 6]) -> *mut OldSignalHandler {
    __array as *mut OldSignalHandler
}

#[inline]
pub unsafe fn begin_u8_8(__array: *mut [u8; 8]) -> *mut u8 { __array as *mut u8 }

#[inline]
pub unsafe fn begin_usize_5(__array: *mut [usize; 5]) -> *mut usize { __array as *mut usize }

#[inline]
pub unsafe fn end_const_i8_44(__array: *const [i8; 44]) -> *const i8 { (__array as *const i8).add(44) }

#[inline]
pub unsafe fn end_const_u8_4(__array: *const [u8; 4]) -> *const u8 { (__array as *const u8).add(4) }

#[inline]
pub unsafe fn end_const_usize_5(__array: *const [usize; 5]) -> *const usize { (__array as *const usize).add(5) }

#[inline]
pub unsafe fn end_const_ValueType_35(__array: *const [ValueType; 35]) -> *const ValueType {
    (__array as *const ValueType).add(35)
}

#[inline]
pub unsafe fn end_const_ValueType_7(__array: *const [ValueType; 7]) -> *const ValueType {
    (__array as *const ValueType).add(7)
}

#[inline]
pub unsafe fn end_OldSignalHandler_6(__array: *mut [OldSignalHandler; 6]) -> *mut OldSignalHandler {
    (__array as *mut OldSignalHandler).add(6)
}

#[inline]
pub unsafe fn end_u8_8(__array: *mut [u8; 8]) -> *mut u8 { (__array as *mut u8).add(8) }

#[inline]
pub unsafe fn end_CopyAssignable_1(__array: *mut [CopyAssignable; 1]) -> *mut CopyAssignable {
    (__array as *mut CopyAssignable).add(1)
}

#[inline]
pub unsafe fn end_CopyAssignable_2(__array: *mut [CopyAssignable; 2]) -> *mut CopyAssignable {
    (__array as *mut CopyAssignable).add(2)
}

#[inline]
pub unsafe fn end_CopyAssignable_4(__array: *mut [CopyAssignable; 4]) -> *mut CopyAssignable {
    (__array as *mut CopyAssignable).add(4)
}

#[inline]
pub unsafe fn end_MoveAssignable_1(__array: *mut [MoveAssignable; 1]) -> *mut MoveAssignable {
    (__array as *mut MoveAssignable).add(1)
}

#[inline]
pub unsafe fn end_MoveAssignable_2(__array: *mut [MoveAssignable; 2]) -> *mut MoveAssignable {
    (__array as *mut MoveAssignable).add(2)
}

#[inline]
pub unsafe fn end_MoveAssignable_4(__array: *mut [MoveAssignable; 4]) -> *mut MoveAssignable {
    (__array as *mut MoveAssignable).add(4)
}

#[inline]
pub unsafe fn end_NotAssignable_1(__array: *mut [NotAssignable; 1]) -> *mut NotAssignable {
    (__array as *mut NotAssignable).add(1)
}

#[inline]
pub unsafe fn end_NotAssignable_2(__array: *mut [NotAssignable; 2]) -> *mut NotAssignable {
    (__array as *mut NotAssignable).add(2)
}

#[inline]
pub unsafe fn end_NotAssignable_4(__array: *mut [NotAssignable; 4]) -> *mut NotAssignable {
    (__array as *mut NotAssignable).add(4)
}

#[inline]
pub unsafe fn end_Trivial_1(__array: *mut [Trivial; 1]) -> *mut Trivial { (__array as *mut Trivial).add(1) }

#[inline]
pub unsafe fn end_Trivial_2(__array: *mut [Trivial; 2]) -> *mut Trivial { (__array as *mut Trivial).add(2) }

#[inline]
pub unsafe fn end_Trivial_4(__array: *mut [Trivial; 4]) -> *mut Trivial { (__array as *mut Trivial).add(4) }

#[inline]
pub unsafe fn begin_array_i8_4(__c: *const array_i8_4) -> __wrap_iter_const_i8_ptr { array_i8_4::begin(__c) }

#[inline]
pub unsafe fn begin_array_i32_4(__c: *const array_i32_4) -> __wrap_iter_const_i32_ptr { array_i32_4::begin_const(__c) }

#[inline]
pub unsafe fn begin_array_u8_0(__c: array_u8_0) -> __wrap_iter_const_u8_ptr { __c.begin() }

#[inline]
pub unsafe fn begin_array_u8_19(__c: *const array_u8_19) -> __wrap_iter_const_u8_ptr { array_u8_19::begin(__c) }

#[inline]
pub unsafe fn begin_array_u8_1(__c: *const array_u8_1) -> __wrap_iter_const_u8_ptr { array_u8_1::begin(__c) }

#[inline]
pub unsafe fn begin_array_u8_2(__c: *const array_u8_2) -> __wrap_iter_const_u8_ptr { array_u8_2::begin(__c) }

#[inline]
pub unsafe fn begin_array_u8_4(__c: *const array_u8_4) -> __wrap_iter_const_u8_ptr { array_u8_4::begin_const(__c) }

#[inline]
pub unsafe fn begin_array_u8_5(__c: *const array_u8_5) -> __wrap_iter_const_u8_ptr { array_u8_5::begin(__c) }

#[inline]
pub unsafe fn begin_array_u8_6(__c: *const array_u8_6) -> __wrap_iter_const_u8_ptr { array_u8_6::begin(__c) }

#[inline]
pub unsafe fn begin_array_u8_7(__c: *const array_u8_7) -> __wrap_iter_const_u8_ptr { array_u8_7::begin(__c) }

#[inline]
pub unsafe fn begin_array_u32_4(__c: *const array_u32_4) -> __wrap_iter_const_u32_ptr { array_u32_4::begin(__c) }

#[inline]
pub unsafe fn begin_initializer_list_i32(__c: initializer_list_i32) -> *const i32 { __c.begin() }

#[inline]
pub unsafe fn begin_initializer_list_NonTrivial_i32(__c: initializer_list_NonTrivial_i32) -> *const NonTrivial_i32 {
    __c.begin()
}

#[inline]
pub unsafe fn begin_string(__c: *const string) -> __wrap_iter_const_i8_ptr { string::begin_const(__c) }

#[inline]
pub unsafe fn begin_string_view(__c: string_view) -> __wrap_iter_const_i8_ptr { __c.__Cr_begin_const_61e5c() }

#[inline]
pub unsafe fn begin_vector_FieldType(__c: *const vector_FieldType) -> __wrap_iter_const_FieldType_ptr {
    vector_FieldType::begin_const(__c)
}

#[inline]
pub unsafe fn begin_vector_SubType(__c: *const vector_SubType) -> __wrap_iter_const_SubType_ptr {
    vector_SubType::begin_const(__c)
}

#[inline]
pub unsafe fn begin_vector_ValType(__c: *const vector_ValType) -> __wrap_iter_const_ValType_ptr {
    vector_ValType::begin_const(__c)
}

#[inline]
pub unsafe fn begin_Vector_i32(__c: Vector_i32) -> *mut i32 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_Float32(__c: Vector_Float32) -> *mut Float32 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_Simd128(__c: Vector_Simd128) -> *mut Simd128 { __c.begin() }

#[inline]
pub unsafe fn end_array_i8_4(__c: *const array_i8_4) -> __wrap_iter_const_i8_ptr { array_i8_4::end(__c) }

#[inline]
pub unsafe fn end_array_i32_4(__c: *const array_i32_4) -> __wrap_iter_const_i32_ptr { array_i32_4::end(__c) }

#[inline]
pub unsafe fn end_array_u8_0(__c: array_u8_0) -> __wrap_iter_const_u8_ptr { __c.end() }

#[inline]
pub unsafe fn end_array_u8_19(__c: *const array_u8_19) -> __wrap_iter_const_u8_ptr { array_u8_19::end(__c) }

#[inline]
pub unsafe fn end_array_u8_1(__c: *const array_u8_1) -> __wrap_iter_const_u8_ptr { array_u8_1::end(__c) }

#[inline]
pub unsafe fn end_array_u8_2(__c: *const array_u8_2) -> __wrap_iter_const_u8_ptr { array_u8_2::end(__c) }

#[inline]
pub unsafe fn end_array_u8_4(__c: *const array_u8_4) -> __wrap_iter_const_u8_ptr { array_u8_4::end_const(__c) }

#[inline]
pub unsafe fn end_array_u8_5(__c: *const array_u8_5) -> __wrap_iter_const_u8_ptr { array_u8_5::end(__c) }

#[inline]
pub unsafe fn end_array_u8_6(__c: *const array_u8_6) -> __wrap_iter_const_u8_ptr { array_u8_6::end(__c) }

#[inline]
pub unsafe fn end_array_u8_7(__c: *const array_u8_7) -> __wrap_iter_const_u8_ptr { array_u8_7::end(__c) }

#[inline]
pub unsafe fn end_array_u32_4(__c: *const array_u32_4) -> __wrap_iter_const_u32_ptr { array_u32_4::end(__c) }

#[inline]
pub unsafe fn end_initializer_list_i32(__c: initializer_list_i32) -> *const i32 { __c.end() }

#[inline]
pub unsafe fn end_initializer_list_NonTrivial_i32(__c: initializer_list_NonTrivial_i32) -> *const NonTrivial_i32 {
    __c.end()
}

#[inline]
pub unsafe fn end_string(__c: *const string) -> __wrap_iter_const_i8_ptr { string::end_const(__c) }

#[inline]
pub unsafe fn end_string_view(__c: string_view) -> __wrap_iter_const_i8_ptr { __c.__Cr_end_const_25be7() }

#[inline]
pub unsafe fn end_vector_FieldType(__c: *const vector_FieldType) -> __wrap_iter_const_FieldType_ptr {
    vector_FieldType::end_const(__c)
}

#[inline]
pub unsafe fn end_vector_SubType(__c: *const vector_SubType) -> __wrap_iter_const_SubType_ptr {
    vector_SubType::end_const(__c)
}

#[inline]
pub unsafe fn end_vector_ValType(__c: *const vector_ValType) -> __wrap_iter_const_ValType_ptr {
    vector_ValType::end_const(__c)
}

#[inline]
pub unsafe fn end_Vector_i32(__c: Vector_i32) -> *mut i32 { __c.end() }

#[inline]
pub unsafe fn end_Vector_Float32(__c: Vector_Float32) -> *mut Float32 { __c.end() }

#[inline]
pub unsafe fn end_Vector_Simd128(__c: Vector_Simd128) -> *mut Simd128 { __c.end() }

#[inline]
pub unsafe fn cbegin_usize_array(__c: *const [usize; 5]) -> *const usize { begin_const_usize_5(__c) }

#[inline]
pub unsafe fn cend_usize_array(__c: *const [usize; 5]) -> *const usize { end_const_usize_5(__c) }
