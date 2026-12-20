//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_string};
use crate::lib::string::op_eq_i8_char_traits_i8_allocator_i8_string_ref;
use crate::src::torque::types::{StructType, Type};
use crate::src::torque::utils::StackRange;

// [optional.relops] Relational operators

#[inline]
pub unsafe fn op_eq_const_Type_ptr_const_Type_ptr_0(
    __x: *const __Cr_optional_15d95<*const Type>,
    __y: *const __Cr_optional_15d95<*const Type>,
) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(__x)
        == *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(__y)
}

#[inline]
pub unsafe fn op_eq_string_string_0(__x: *const optional_string, __y: *const optional_string) -> bool {
    if optional_string::__Cr_to_bool_const_a5a8d(__x) != optional_string::__Cr_to_bool_const_a5a8d(__y) {
        return false;
    }
    if !optional_string::__Cr_to_bool_const_a5a8d(__x) {
        return true;
    }
    op_eq_i8_char_traits_i8_allocator_i8_string_ref(
        optional_string::__Cr_op_deref_const_09ebd(__x),
        optional_string::__Cr_op_deref_const_09ebd(__y),
    )
}

#[inline]
pub unsafe fn op_eq_StackRange_StackRange_0(
    __x: *const __Cr_optional_15d95<StackRange>,
    __y: *const __Cr_optional_15d95<StackRange>,
) -> bool {
    if __Cr_optional_15d95::<StackRange>::__Cr_to_bool_const_7821f(__x)
        != __Cr_optional_15d95::<StackRange>::__Cr_to_bool_const_7821f(__y)
    {
        return false;
    }
    if !__Cr_optional_15d95::<StackRange>::__Cr_to_bool_const_7821f(__x) {
        return true;
    }
    (*__Cr_optional_15d95::<StackRange>::__Cr_op_deref_const_b74bd(__x))
        .op_eq(*__Cr_optional_15d95::<StackRange>::__Cr_op_deref_const_b74bd(__y))
}

#[inline]
pub unsafe fn op_ne_const_Type_ptr_const_Type_ptr_0(
    __x: *const __Cr_optional_15d95<*const Type>,
    __y: *const __Cr_optional_15d95<*const Type>,
) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return true;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return false;
    }
    *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(__x)
        != *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(__y)
}

#[inline]
pub unsafe fn op_ne_f6c6(__x: *const __Cr_optional_15d95<*const StructType>, __v: *const *const Type) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_const_d5249(__x) as *const Type != *__v;
    }
    true
}
