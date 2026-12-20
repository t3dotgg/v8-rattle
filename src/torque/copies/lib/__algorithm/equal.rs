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
use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_4b333;
use crate::lib::__functional::identity::__identity;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_const_Type_ptr_01d5};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::src::torque::copies::lib::__type_traits::invoke::__invoke___equal_to_ref_c4e6;
use crate::src::torque::types::Type;

#[inline]
pub unsafe fn __equal_iter_impl_e61c(
    mut __first1: __tree_const_iterator_const_Type_ptr_01d5,
    __last1: __tree_const_iterator_const_Type_ptr_01d5,
    mut __first2: __tree_const_iterator_const_Type_ptr_01d5,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(__first1, __last1) {
        if !__invoke___equal_to_ref_c4e6(
            __pred,
            *__invoke___identity_ref::<*const *const Type>(
                __proj1,
                __tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const __first1),
            ),
            *__invoke___identity_ref::<*const *const Type>(
                __proj2,
                __tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const __first2),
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
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_const_Type_ptr_01d5>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_const_Type_ptr_01d5>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_const_Type_ptr_01d5>(__first2),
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
