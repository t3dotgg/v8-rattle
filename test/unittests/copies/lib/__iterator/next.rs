// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::lib::__iterator::advance::advance_c92b;
use crate::src::copies::lib::__iterator::wrap_iter::{__Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_i32_ptr};
use crate::src::copies::lib::__tree::__tree_const_iterator_i32_50d3;
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::copies::lib::__iterator::advance::{
    advance_0d28, advance_18e0, advance_256c, advance_25c7, advance_2eb4, advance_36d9, advance_3914, advance_4302,
    advance_5639, advance_5d90, advance_6e7f, advance_8ef3, advance_8fd3, advance_98cd, advance_a157, advance_a39c,
    advance_a526, advance_a75f, advance_adc4, advance_c588, advance_d9aa, advance_dd8d, advance_e60f, advance_e97e,
    advance_eae4, advance_f11f, advance_f54b, advance_f5a5, advance_fdd7, advance_ff8c, advance_ffd5,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_ASTNode_ptr, __wrap_iter_Edge_ptr,
    __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_ValType_ptr, __wrap_iter_const_i16_ptr,
    __wrap_iter_pair_usize_i32_ptr, __wrap_iter_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__tree::__tree_const_iterator_6732;
use crate::test_::unittests::copies::lib::list::{
    __list_iterator_0a15, __list_iterator_199d, __list_iterator_2401, __list_iterator_47e2, __list_iterator_8479,
    __list_iterator_CopyableAny_void_ptr, __list_iterator_ElementOfImplCorpusType_void_ptr, __list_iterator_c9d6,
    __list_iterator_cbf7, __list_iterator_e52d, __list_iterator_f661, __list_iterator_fa09,
    __list_iterator_i32_void_ptr, __list_iterator_tuple_i8_void_ptr,
};

#[inline]
pub unsafe fn next_const_ValueType_ptr_0(mut __x: *const ValueType, __n: isize) -> *const ValueType {
    advance_a75f(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_c3c9(
    mut __x: __list_iterator_CopyableAny_void_ptr,
    __n: isize,
) -> __list_iterator_CopyableAny_void_ptr {
    advance_18e0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_b3d9(
    mut __x: __list_iterator_ElementOfImplCorpusType_void_ptr,
    __n: isize,
) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
    advance_5d90(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___list_iterator_i32_void_ptr_0(
    mut __x: __list_iterator_i32_void_ptr,
    __n: isize,
) -> __list_iterator_i32_void_ptr {
    advance_f11f(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_e10d(mut __x: __list_iterator_tuple_i8_void_ptr, __n: isize) -> __list_iterator_tuple_i8_void_ptr {
    advance_0d28(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_8d83(mut __x: __list_iterator_e52d, __n: isize) -> __list_iterator_e52d {
    advance_c588(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_3cc6(mut __x: __list_iterator_199d, __n: isize) -> __list_iterator_199d {
    advance_3914(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_0d9f(mut __x: __list_iterator_cbf7, __n: isize) -> __list_iterator_cbf7 {
    advance_fdd7(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_7118(mut __x: __list_iterator_fa09, __n: isize) -> __list_iterator_fa09 {
    advance_e60f(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_09d3(mut __x: __list_iterator_0a15, __n: isize) -> __list_iterator_0a15 {
    advance_dd8d(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_9c27(mut __x: __list_iterator_2401, __n: isize) -> __list_iterator_2401 {
    advance_f54b(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_38b3(mut __x: __list_iterator_8479, __n: isize) -> __list_iterator_8479 {
    advance_f5a5(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_2b57(mut __x: __list_iterator_47e2, __n: isize) -> __list_iterator_47e2 {
    advance_eae4(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_6109(mut __x: __list_iterator_c9d6, __n: isize) -> __list_iterator_c9d6 {
    advance_4302(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_e6d2(mut __x: __list_iterator_f661, __n: isize) -> __list_iterator_f661 {
    advance_8ef3(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_95fa(mut __x: __tree_const_iterator_i32_50d3, __n: isize) -> __tree_const_iterator_i32_50d3 {
    advance_d9aa(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_f5e4(mut __x: __tree_const_iterator_6732, __n: isize) -> __tree_const_iterator_6732 {
    advance_ffd5(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_34bf(mut __x: __wrap_iter_const_CopyableAny_ptr, __n: isize) -> __wrap_iter_const_CopyableAny_ptr {
    advance_e97e(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_892c(
    mut __x: __wrap_iter_const_DictionaryEntry_string_ptr,
    __n: isize,
) -> __wrap_iter_const_DictionaryEntry_string_ptr {
    advance_25c7(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_18b3(mut __x: __wrap_iter_761e, __n: isize) -> __wrap_iter_761e {
    advance_adc4(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_8a80(mut __x: __wrap_iter_37a1, __n: isize) -> __wrap_iter_37a1 {
    advance_a39c(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_3fa3(mut __x: __wrap_iter_85cb, __n: isize) -> __wrap_iter_85cb {
    advance_8fd3(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_i16_ptr_0(
    mut __x: __wrap_iter_const_i16_ptr,
    __n: isize,
) -> __wrap_iter_const_i16_ptr {
    advance_256c(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_6785(mut __x: __wrap_iter_const_FieldType_ptr, __n: isize) -> __wrap_iter_const_FieldType_ptr {
    advance_ff8c(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_ValType_ptr_0(
    mut __x: __wrap_iter_const_ValType_ptr,
    __n: isize,
) -> __wrap_iter_const_ValType_ptr {
    advance_6e7f(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_Edge_ptr_0(mut __x: __wrap_iter_Edge_ptr, __n: isize) -> __wrap_iter_Edge_ptr {
    advance_36d9(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_ASTNode_ptr_0(mut __x: __wrap_iter_ASTNode_ptr, __n: isize) -> __wrap_iter_ASTNode_ptr {
    advance_2eb4(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_i32_ptr_0(mut __x: __wrap_iter_i32_ptr, __n: isize) -> __wrap_iter_i32_ptr {
    advance_c92b(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_raw_view_ptr_0(
    mut __x: __wrap_iter_raw_view_ptr,
    __n: isize,
) -> __wrap_iter_raw_view_ptr {
    advance_a526(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_pair_usize_i32_ptr_0(
    mut __x: __wrap_iter_pair_usize_i32_ptr,
    __n: isize,
) -> __wrap_iter_pair_usize_i32_ptr {
    advance_98cd(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_u16_ptr_0(
    mut __x: __Cr___wrap_iter_u16_ptr_d44c5,
    __n: isize,
) -> __Cr___wrap_iter_u16_ptr_d44c5 {
    advance_a157(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_dcac(mut __x: __wrap_iter_Handle_FixedArray_ptr, __n: isize) -> __wrap_iter_Handle_FixedArray_ptr {
    advance_5639(&raw mut __x, __n);
    __x
}
