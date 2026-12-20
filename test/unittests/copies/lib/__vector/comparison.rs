//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::src::copies::lib::__algorithm::equal::equal_cd9a;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_NumberFormatSpan, vector_Tagged_Object, vector_i32, vector_pair_i32_i32, vector_u8,
};
use crate::test_::unittests::copies::lib::__algorithm::equal::{
    equal_019e, equal_1550, equal_7da0, equal_8b8b, equal_9855, equal_b922, equal_ccd1, equal_db20, equal_f4eb,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_DebugSideTableEntry, vector_ScopeType, vector_SnapshotScopeId, vector_TestClass1,
};

#[inline]
pub unsafe fn op_eq_i32_allocator_i32(__x: *const vector_i32, __y: *const vector_i32) -> bool {
    let sz = vector_i32::size(__x);
    sz == vector_i32::size(__y)
        && equal_019e(vector_i32::begin_const(__x), vector_i32::end_const(__x), vector_i32::begin_const(__y))
}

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
pub unsafe fn op_eq_u8_allocator_u8(__x: *const vector_u8, __y: *const vector_u8) -> bool {
    let sz = vector_u8::size(__x);
    sz == vector_u8::size(__y)
        && equal_cd9a(vector_u8::begin_const(__x), vector_u8::end_const(__x), vector_u8::begin_const(__y))
}

#[inline]
pub unsafe fn op_eq_u16_allocator_u16(__x: *const __Cr_vector_u16_afb8d, __y: *const __Cr_vector_u16_afb8d) -> bool {
    let sz = __Cr_vector_u16_afb8d::size(__x);
    sz == __Cr_vector_u16_afb8d::size(__y)
        && equal_ccd1(
            __Cr_vector_u16_afb8d::begin_const(__x),
            __Cr_vector_u16_afb8d::end_const(__x),
            __Cr_vector_u16_afb8d::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_TestClass1_allocator_TestClass1(
    __x: *const vector_TestClass1,
    __y: *const vector_TestClass1,
) -> bool {
    let sz = vector_TestClass1::size(__x);
    sz == vector_TestClass1::size(__y)
        && equal_1550(vector_TestClass1::begin(__x), vector_TestClass1::end(__x), vector_TestClass1::begin(__y))
}

#[inline]
pub unsafe fn op_eq_ScopeType_allocator_ScopeType(__x: *const vector_ScopeType, __y: *const vector_ScopeType) -> bool {
    let sz = vector_ScopeType::size(__x);
    sz == vector_ScopeType::size(__y)
        && equal_f4eb(vector_ScopeType::begin(__x), vector_ScopeType::end_const(__x), vector_ScopeType::begin(__y))
}

#[inline]
pub unsafe fn op_eq_SnapshotScopeId_fde8(
    __x: *const vector_SnapshotScopeId,
    __y: *const vector_SnapshotScopeId,
) -> bool {
    let sz = vector_SnapshotScopeId::size(__x);
    sz == vector_SnapshotScopeId::size(__y)
        && equal_db20(
            vector_SnapshotScopeId::begin_const(__x),
            vector_SnapshotScopeId::end_const(__x),
            vector_SnapshotScopeId::begin_const(__y),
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
            vector_DebugSideTableEntry::begin(__x),
            vector_DebugSideTableEntry::end_const(__x),
            vector_DebugSideTableEntry::begin(__y),
        )
}
