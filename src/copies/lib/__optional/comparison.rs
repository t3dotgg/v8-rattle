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
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_CFunctionWithSignature_1,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit_Value, temporal_rs_Unit,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::templates::CFunctionWithSignature;

// [optional.relops] Relational operators

#[inline]
pub unsafe fn op_eq_bool_bool_0(__x: *const __Cr_optional_15d95<bool>, __y: *const __Cr_optional_15d95<bool>) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    *__Cr_optional_15d95::<bool>::__Cr_op_deref_const_d5249(__x)
        == *__Cr_optional_15d95::<bool>::__Cr_op_deref_const_d5249(__y)
}

#[inline]
pub unsafe fn op_eq_6cbd(__x: *const __Cr_optional_15d95<u8>, __y: *const __Cr_optional_15d95<u8>) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    *__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(__x)
        == *__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(__y)
}

#[inline]
pub unsafe fn op_eq_Type_Type_0(__x: *const __Cr_optional_15d95<Type>, __y: *const __Cr_optional_15d95<Type>) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    (*__Cr_optional_15d95::<Type>::__Cr_op_deref_const_d5249(__x))
        .op_eq(*__Cr_optional_15d95::<Type>::__Cr_op_deref_const_d5249(__y))
}

#[inline]
pub unsafe fn op_ne_bool_bool_0_optional_bool_ref(
    __x: *const __Cr_optional_15d95<bool>,
    __y: *const __Cr_optional_15d95<bool>,
) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return true;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return false;
    }
    *__Cr_optional_15d95::<bool>::__Cr_op_deref_const_d5249(__x)
        != *__Cr_optional_15d95::<bool>::__Cr_op_deref_const_d5249(__y)
}

#[inline]
pub unsafe fn op_ne_u32_u32_0(__x: *const __Cr_optional_15d95<u32>, __y: *const __Cr_optional_15d95<u32>) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return true;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return false;
    }
    *__Cr_optional_15d95::<u32>::__Cr_op_deref_const_d5249(__x)
        != *__Cr_optional_15d95::<u32>::__Cr_op_deref_const_d5249(__y)
}

// [optional.nullops] Comparison with nullopt

#[inline]
pub unsafe fn op_eq_CFunctionWithSignature(
    __x: *const __Cr_optional_695cf<CFunctionWithSignature, __optional_move_base_CFunctionWithSignature_1>,
    p2: nullopt_t,
) -> bool {
    !__Cr_optional_695cf::<CFunctionWithSignature, __optional_move_base_CFunctionWithSignature_1>::__Cr_to_bool_const_f2ef7(__x)
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn op_eq_Unit_Unit_0(
    __x: *const __Cr_optional_15d95<temporal_rs_Unit>,
    __v: *const temporal_rs_Unit,
) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return (*__Cr_optional_15d95::<temporal_rs_Unit>::__Cr_op_deref_const_d5249(__x)).to_Value()
            == (*__v).to_Value();
    }
    false
}

#[inline]
pub unsafe fn op_eq_Unit_Value_0(__x: *const __Cr_optional_15d95<temporal_rs_Unit>, __v: *const Unit_Value) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return (*__Cr_optional_15d95::<temporal_rs_Unit>::__Cr_op_deref_const_d5249(__x)).to_Value() == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_i32_i32_0(__v: *const i32, __x: *const __Cr_optional_15d95<i32>) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__v == *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(__x);
    }
    false
}

#[inline]
pub unsafe fn op_ne_bool_bool_0(__x: *const __Cr_optional_15d95<bool>, __v: *const bool) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<bool>::__Cr_op_deref_const_d5249(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn op_ne_CodeKind_CodeKind_0(__x: *const __Cr_optional_15d95<u8>, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn op_ne_i32_i32_0(__v: *const i32, __x: *const __Cr_optional_15d95<i32>) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__v != *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(__x);
    }
    true
}

#[inline]
pub unsafe fn op_lt_isize_i32_0(__x: *const __Cr_optional_15d95<isize>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<isize>::__Cr_op_deref_const_d5249(__x) < *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn op_lt_usize_usize_0(__x: *const __Cr_optional_15d95<usize>, __v: *const usize) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(__x) < *__v;
    }
    true
}

#[inline]
pub unsafe fn op_le_isize_i32_0(__x: *const __Cr_optional_15d95<isize>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<isize>::__Cr_op_deref_const_d5249(__x) <= *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn op_ge_isize_i32_0(__x: *const __Cr_optional_15d95<isize>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<isize>::__Cr_op_deref_const_d5249(__x) >= *__v as isize;
    }
    false
}

#[inline]
pub unsafe fn op_ge_CodeKind_CodeKind_0(__x: *const __Cr_optional_15d95<u8>, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(__x) >= *__v;
    }
    false
}
