// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/search.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::src::copies::lib::__iterator::wrap_iter::op_sub_const_i8_ptr;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_06f42, __invoke___identity_ref_i8_ref,
};
use crate::src::copies::lib::__utility::pair::pair_6dbd;
use crate::test_::common::copies::lib::__utility::pair::{make_pair_6728, make_pair_e286};

#[inline]
pub unsafe fn __search_random_access_impl_89d9(
    mut __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_6dbd {
    let s: __wrap_iter_const_i8_ptr = __first1.op_add(__size1).op_sub(__size2.wrapping_sub(1));
    loop {
        loop {
            if op_eq___wrap_iter_const_i8_ptr_ref(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_const_i8_ptr(&raw mut __first1, __last1);
                return make_pair_e286(__first1, __first1);
            }
            if __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_06f42(
                *__pred,
                *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                    *__proj1,
                    __first1.__Cr_op_deref_const_ec9da(),
                ),
                *__invoke___identity_ref_i8_ref(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair_6728(__first1, __first1.op_add(__size2));
            }
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut m1);
            if !__Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_06f42(
                *__pred,
                *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                    *__proj1,
                    m1.__Cr_op_deref_const_ec9da(),
                ),
                *__invoke___identity_ref_i8_ref(*__proj2, m2),
            ) {
                __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl_e029(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_6dbd {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair_e286(__first1, __first1);
    }
    let size1 = op_sub_const_i8_ptr(__last1, __first1);
    if size1 < size2 {
        return make_pair_e286(__last1, __last1);
    }
    __search_random_access_impl_89d9(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn search_5fee(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut i8,
    __last2: *mut i8,
    mut __pred: __equal_to,
) -> __wrap_iter_const_i8_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_e029(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search___wrap_iter_const_i8_ptr_i8_ptr(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut i8,
    __last2: *mut i8,
) -> __wrap_iter_const_i8_ptr {
    search_5fee(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
