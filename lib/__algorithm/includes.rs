//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/includes.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_usize_1501, __tree_const_iterator_void_ptr_6bc2, op_eq___tree_const_iterator_usize_1501_ref,
    op_eq___tree_const_iterator_void_ptr_6bc2_ref, op_ne___tree_const_iterator_usize_1501_ref,
    op_ne___tree_const_iterator_void_ptr_6bc2_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc, __invoke___less_ref_usize_ref_usize_ref,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc, __invoke___less_ref_1d27,
};

#[inline]
pub unsafe fn __includes_84d1(
    mut __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    mut __first2: __tree_const_iterator_usize_1501,
    __last2: __tree_const_iterator_usize_1501,
    __comp: __less,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_usize_1501_ref(__first2, __last2) {
        if op_eq___tree_const_iterator_usize_1501_ref(__first1, __last1)
            || __invoke___less_ref_usize_ref_usize_ref(
                __comp,
                *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                    __proj2,
                    __tree_const_iterator_usize_1501::op_deref(&raw const __first2),
                ),
                *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                    __proj1,
                    __tree_const_iterator_usize_1501::op_deref(&raw const __first1),
                ),
            )
        {
            return false;
        }
        if !__invoke___less_ref_usize_ref_usize_ref(
            __comp,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                __proj1,
                __tree_const_iterator_usize_1501::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                __proj2,
                __tree_const_iterator_usize_1501::op_deref(&raw const __first2),
            ),
        ) {
            __tree_const_iterator_usize_1501::op_inc(&raw mut __first2);
        }
        __tree_const_iterator_usize_1501::op_inc(&raw mut __first1);
    }
    true
}

#[inline]
pub unsafe fn __includes_f4a6(
    mut __first1: __tree_const_iterator_void_ptr_6bc2,
    __last1: __tree_const_iterator_void_ptr_6bc2,
    mut __first2: __tree_const_iterator_void_ptr_6bc2,
    __last2: __tree_const_iterator_void_ptr_6bc2,
    __comp: __less,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_void_ptr_6bc2_ref(__first2, __last2) {
        if op_eq___tree_const_iterator_void_ptr_6bc2_ref(__first1, __last1)
            || __invoke___less_ref_1d27(
                __comp,
                *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc(
                    __proj2,
                    __tree_const_iterator_void_ptr_6bc2::op_deref(&raw const __first2),
                ),
                *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc(
                    __proj1,
                    __tree_const_iterator_void_ptr_6bc2::op_deref(&raw const __first1),
                ),
            )
        {
            return false;
        }
        if !__invoke___less_ref_1d27(
            __comp,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc(
                __proj1,
                __tree_const_iterator_void_ptr_6bc2::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc(
                __proj2,
                __tree_const_iterator_void_ptr_6bc2::op_deref(&raw const __first2),
            ),
        ) {
            __tree_const_iterator_void_ptr_6bc2::op_inc(&raw mut __first2);
        }
        __tree_const_iterator_void_ptr_6bc2::op_inc(&raw mut __first1);
    }
    true
}

#[inline]
pub unsafe fn includes_e9a3(
    __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    __first2: __tree_const_iterator_usize_1501,
    __last2: __tree_const_iterator_usize_1501,
    __comp: __less,
) -> bool {
    __includes_84d1(__first1, __last1, __first2, __last2, __comp, rt::zeroed!(__identity), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn includes_0b29(
    __first1: __tree_const_iterator_void_ptr_6bc2,
    __last1: __tree_const_iterator_void_ptr_6bc2,
    __first2: __tree_const_iterator_void_ptr_6bc2,
    __last2: __tree_const_iterator_void_ptr_6bc2,
    __comp: __less,
) -> bool {
    __includes_f4a6(__first1, __last1, __first2, __last2, __comp, rt::zeroed!(__identity), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn includes_da0f(
    __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    __first2: __tree_const_iterator_usize_1501,
    __last2: __tree_const_iterator_usize_1501,
) -> bool {
    includes_e9a3(__first1, __last1, __first2, __last2, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn includes_e7be(
    __first1: __tree_const_iterator_void_ptr_6bc2,
    __last1: __tree_const_iterator_void_ptr_6bc2,
    __first2: __tree_const_iterator_void_ptr_6bc2,
    __last2: __tree_const_iterator_void_ptr_6bc2,
) -> bool {
    includes_0b29(__first1, __last1, __first2, __last2, rt::zeroed!(__less))
}
