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

use crate::experimental::redline::copies::lib::__iterator::advance::{
    advance_1394, advance_36ca, advance_386d, advance_8702, advance_8c5a, advance_9690, advance_b27a, advance_c233,
    advance_da4c, advance_dd1d, advance_f8ca, advance_fc74,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

#[inline]
pub unsafe fn next___wrap_iter_const_string_ptr_0(
    mut __x: __wrap_iter_const_string_ptr,
    __n: isize,
) -> __wrap_iter_const_string_ptr {
    advance_da4c(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_JsType_ptr_0(mut __x: __wrap_iter_JsType_ptr, __n: isize) -> __wrap_iter_JsType_ptr {
    advance_386d(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_WasmType_ptr_0(
    mut __x: __wrap_iter_WasmType_ptr,
    __n: isize,
) -> __wrap_iter_WasmType_ptr {
    advance_fc74(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_Expression_ptr_ptr_0(
    mut __x: __wrap_iter_Expression_ptr_ptr,
    __n: isize,
) -> __wrap_iter_Expression_ptr_ptr {
    advance_8702(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_Node_ptr_ptr_0(
    mut __x: __wrap_iter_Node_ptr_ptr,
    __n: isize,
) -> __wrap_iter_Node_ptr_ptr {
    advance_c233(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_Statement_ptr_ptr_0(
    mut __x: __wrap_iter_Statement_ptr_ptr,
    __n: isize,
) -> __wrap_iter_Statement_ptr_ptr {
    advance_dd1d(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_02c4(
    mut __x: __wrap_iter_const_Statement_ptr_ptr,
    __n: isize,
) -> __wrap_iter_const_Statement_ptr_ptr {
    advance_36ca(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_SwitchCase_ptr_ptr_0(
    mut __x: __wrap_iter_SwitchCase_ptr_ptr,
    __n: isize,
) -> __wrap_iter_SwitchCase_ptr_ptr {
    advance_8c5a(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_1958(
    mut __x: __wrap_iter_VariableDeclarator_ptr_ptr,
    __n: isize,
) -> __wrap_iter_VariableDeclarator_ptr_ptr {
    advance_1394(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_26a2(
    mut __x: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __n: isize,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    advance_b27a(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_string_ptr_0(mut __x: __wrap_iter_string_ptr, __n: isize) -> __wrap_iter_string_ptr {
    advance_f8ca(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_u32_ptr_0(mut __x: __wrap_iter_u32_ptr, __n: isize) -> __wrap_iter_u32_ptr {
    advance_9690(&raw mut __x, __n);
    __x
}
