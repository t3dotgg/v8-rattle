// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/equal.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__functional::identity::__identity;
use crate::lib::__utility::element_count::__element_count;
use crate::src::torque::copies::lib::__algorithm::unwrap_iter::{__unwrap_iter_ad54, __unwrap_iter_afa1};
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Type_ptr_ptr;
use crate::src::torque::copies::lib::__string::constexpr_c_functions::__constexpr_memcmp_equal_const_Type_ptr_const_Type_ptr;
use crate::src::torque::copies::lib::__tree::{
    __tree_const_iterator_const_Type_ptr_01d5, op_ne___tree_const_iterator_const_Type_ptr_01d5_ref,
};
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_b9a75, __invoke___equal_to_ref_c4e6,
};
use crate::src::torque::types::Type;

#[inline]
pub unsafe fn __equal_iter_impl_const_Type_ptr_8c74(
    __first1: *const *const Type,
    __last1: *const *const Type,
    __first2: *const *const Type,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_const_Type_ptr_const_Type_ptr(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __equal_iter_impl_e61c(
    mut __first1: __tree_const_iterator_const_Type_ptr_01d5,
    __last1: __tree_const_iterator_const_Type_ptr_01d5,
    mut __first2: __tree_const_iterator_const_Type_ptr_01d5,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_const_Type_ptr_01d5_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_c4e6(
            __pred,
            *__Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_b9a75(
                __proj1,
                __tree_const_iterator_const_Type_ptr_01d5::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_b9a75(
                __proj2,
                __tree_const_iterator_const_Type_ptr_01d5::op_deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut __first1);
        __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn equal_454f(
    __first1: __tree_const_iterator_const_Type_ptr_01d5,
    __last1: __tree_const_iterator_const_Type_ptr_01d5,
    __first2: __tree_const_iterator_const_Type_ptr_01d5,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_e61c(
        __unwrap_iter_afa1(__first1),
        __unwrap_iter_afa1(__last1),
        __unwrap_iter_afa1(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_180f(
    __first1: __wrap_iter_const_Type_ptr_ptr,
    __last1: __wrap_iter_const_Type_ptr_ptr,
    __first2: __wrap_iter_const_Type_ptr_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_Type_ptr_8c74(
        __unwrap_iter_ad54(__first1),
        __unwrap_iter_ad54(__last1),
        __unwrap_iter_ad54(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_25cc(
    __first1: __tree_const_iterator_const_Type_ptr_01d5,
    __last1: __tree_const_iterator_const_Type_ptr_01d5,
    __first2: __tree_const_iterator_const_Type_ptr_01d5,
) -> bool {
    equal_454f(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_6a0a(
    __first1: __wrap_iter_const_Type_ptr_ptr,
    __last1: __wrap_iter_const_Type_ptr_ptr,
    __first2: __wrap_iter_const_Type_ptr_ptr,
) -> bool {
    equal_180f(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}
