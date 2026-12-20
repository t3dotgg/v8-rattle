//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_bc23d;
use crate::lib::__vector::vector::{
    vector_DebugSideTableEntry, vector_JsType, vector_NumberFormatSpan, vector_Tagged_Object, vector_TestClass1,
    vector_pair_i32_i32,
};
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_1550, equal_7da0, equal_8b8b, equal_9855, equal_b922};

#[inline]
pub unsafe fn op_eq_pair_i32_i32_4880(__x: *const vector_pair_i32_i32, __y: *const vector_pair_i32_i32) -> bool {
    let sz = vector_pair_i32_i32::size(__x);
    sz == vector_pair_i32_i32::size(__y)
        && equal_b922(
            vector_pair_i32_i32::begin_const(__x),
            vector_pair_i32_i32::end_const(__x),
            vector_pair_i32_i32::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_u8_allocator_u8(__x: *const vector_JsType, __y: *const vector_JsType) -> bool {
    let sz = vector_JsType::size(__x);
    sz == vector_JsType::size(__y)
        && __Cr_equal_T_T_T_258_bc23d::<u8>(
            vector_JsType::begin_const(__x),
            vector_JsType::end_const(__x),
            vector_JsType::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_TestClass1_allocator_TestClass1(
    __x: *const vector_TestClass1,
    __y: *const vector_TestClass1,
) -> bool {
    let sz = vector_TestClass1::size(__x);
    sz == vector_TestClass1::size(__y)
        && equal_1550(
            vector_TestClass1::begin_const(__x),
            vector_TestClass1::end_const(__x),
            vector_TestClass1::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_NumberFormatSpan_bf6a(
    __x: *const vector_NumberFormatSpan,
    __y: *const vector_NumberFormatSpan,
) -> bool {
    let sz = vector_NumberFormatSpan::size(__x);
    sz == vector_NumberFormatSpan::size(__y)
        && equal_8b8b(
            vector_NumberFormatSpan::begin_const(__x),
            vector_NumberFormatSpan::end_const(__x),
            vector_NumberFormatSpan::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_Tagged_Object_6db0(__x: *const vector_Tagged_Object, __y: *const vector_Tagged_Object) -> bool {
    let sz = vector_Tagged_Object::size(__x);
    sz == vector_Tagged_Object::size(__y)
        && equal_7da0(
            vector_Tagged_Object::begin_const(__x),
            vector_Tagged_Object::end_const(__x),
            vector_Tagged_Object::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_9f9b(__x: *const vector_DebugSideTableEntry, __y: *const vector_DebugSideTableEntry) -> bool {
    let sz = vector_DebugSideTableEntry::size(__x);
    sz == vector_DebugSideTableEntry::size(__y)
        && equal_9855(
            vector_DebugSideTableEntry::begin_const(__x),
            vector_DebugSideTableEntry::end_const(__x),
            vector_DebugSideTableEntry::begin_const(__y),
        )
}
