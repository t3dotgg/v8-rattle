//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_string;
use crate::lib::string::op_eq_i8_char_traits_i8_allocator_i8_string_ref;
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Block_ptr, optional_StackRange, optional_Stack_DefinitionLocation, optional_Stack_const_Type_ptr,
    optional_const_StructType_ptr, optional_const_Type_ptr,
};
use crate::src::torque::types::Type;

#[inline]
pub unsafe fn op_eq_const_Type_ptr_const_Type_ptr_0(
    __x: *const optional_const_Type_ptr,
    __y: *const optional_const_Type_ptr,
) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional_const_Type_ptr::op_deref_const(__x) == *optional_const_Type_ptr::op_deref_const(__y)
}

#[inline]
pub unsafe fn op_eq_string_string_0(__x: *const optional_string, __y: *const optional_string) -> bool {
    if optional_string::__Cr_to_bool_const_cd2ea(__x) != optional_string::__Cr_to_bool_const_cd2ea(__y) {
        return false;
    }
    if !optional_string::__Cr_to_bool_const_cd2ea(__x) {
        return true;
    }
    op_eq_i8_char_traits_i8_allocator_i8_string_ref(
        optional_string::__Cr_op_deref_const_e516a(__x),
        optional_string::__Cr_op_deref_const_e516a(__y),
    )
}

#[inline]
pub unsafe fn op_eq_StackRange_StackRange_0(__x: *const optional_StackRange, __y: *const optional_StackRange) -> bool {
    if optional_StackRange::to_bool(__x) != optional_StackRange::to_bool(__y) {
        return false;
    }
    if !optional_StackRange::to_bool(__x) {
        return true;
    }
    (*optional_StackRange::op_deref(__x)).op_eq(*optional_StackRange::op_deref(__y))
}

#[inline]
pub unsafe fn op_ne_const_Type_ptr_const_Type_ptr_0(
    __x: *const optional_const_Type_ptr,
    __y: *const optional_const_Type_ptr,
) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return true;
    }
    if !(*__x).to_bool() {
        return false;
    }
    *optional_const_Type_ptr::op_deref_const(__x) != *optional_const_Type_ptr::op_deref_const(__y)
}

#[inline]
pub unsafe fn op_eq_Block_ptr(__x: optional_Block_ptr, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Stack_const_Type_ptr(__x: *const optional_Stack_const_Type_ptr, p2: nullopt_t) -> bool {
    !optional_Stack_const_Type_ptr::to_bool(__x)
}

#[inline]
pub unsafe fn op_eq_Stack_DefinitionLocation(__x: *const optional_Stack_DefinitionLocation, p2: nullopt_t) -> bool {
    !optional_Stack_DefinitionLocation::to_bool(__x)
}

#[inline]
pub unsafe fn op_eq_StackRange(__x: *const optional_StackRange, p2: nullopt_t) -> bool {
    !optional_StackRange::to_bool(__x)
}

#[inline]
pub unsafe fn op_ne_f6c6(__x: *const optional_const_StructType_ptr, __v: *const *const Type) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_const_StructType_ptr::op_deref_const(__x) as *const Type != *__v;
    }
    true
}
