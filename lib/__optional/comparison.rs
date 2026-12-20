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
    __Cr___optional_destruct_base_85709, __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf,
};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

// [optional.relops] Relational operators

#[inline]
pub unsafe fn op_eq_i32_i32_0(__x: *const __Cr_optional_15d95<i32>, __y: *const __Cr_optional_15d95<i32>) -> bool {
    if (*__x).__Cr_to_bool_const_b2e93() != (*__y).__Cr_to_bool_const_b2e93() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_b2e93() {
        return true;
    }
    *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(__x)
        == *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(__y)
}

// [optional.nullops] Comparison with nullopt

#[inline]
pub unsafe fn __Cr_op_eq_T_nullopt_t_129_c3e91<_Tp: Copy>(__x: __Cr_optional_15d95<_Tp>, p2: nullopt_t) -> bool {
    !__x.__Cr_to_bool_const_b2e93()
}

#[inline]
pub unsafe fn __Cr_op_eq_T_nullopt_t_129_e9f71<_Tp: Copy>(
    __x: *const __Cr_optional_695cf<
        _Tp,
        __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
    >,
    p2: nullopt_t,
) -> bool {
    !__Cr_optional_695cf::<_Tp, __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>>::__Cr_to_bool_const_a5a8d(__x)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_nullopt_t_129_142c9<_Tp: Copy>(__x: *const __Cr_optional_15d95<_Tp>, p2: nullopt_t) -> bool {
    !__Cr_optional_15d95::<_Tp>::__Cr_to_bool_const_7821f(__x)
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn __Cr_op_eq_T_T_206_3472d(__x: *const __Cr_optional_15d95<i32>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_206_ee55d(__x: *const __Cr_optional_15d95<u8>, __v: *const u8) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(__x) == *__v;
    }
    false
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_op_eq_T_T_206_2ee73<T: Copy>(
    __x: *const __Cr_optional_15d95<internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    __v: *const internal_Tagged_c3d49<T, Tagged_HeapObject>,
) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return (*__Cr_optional_15d95::<internal_Tagged_c3d49<T, Tagged_HeapObject>>::__Cr_op_deref_const_d5249(__x))
            .base
            .base
            .op_eq::<1>((*__v).base.base);
    }
    false
}

#[inline]
pub unsafe fn op_ne(__x: *const __Cr_optional_15d95<i32>, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(__x) != *__v;
    }
    true
}
