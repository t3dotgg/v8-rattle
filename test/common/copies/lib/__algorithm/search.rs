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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::__type_traits::invoke::{__invoke___equal_to_ref_i8_ref_i8_ref_88, __invoke___identity_ref};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_6dbd};

#[inline]
pub unsafe fn __search_random_access_impl_89d9(
    mut __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_6dbd {
    let s = __first1.__Cr_op_add_isize_const_3e81d(__size1).__Cr_op_sub_isize_const_2c247(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if __Cr_op_eq_T_T_1f82b::<i8>(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to::<__wrap_iter<*const i8>>(&raw mut __first1, __last1);
                return __Cr_make_pair_T_T_525_9be21::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(
                    __first1, __first1,
                );
            }
            if __invoke___equal_to_ref_i8_ref_i8_ref_88(
                *__pred,
                *__invoke___identity_ref::<*const i8>(*__proj1, __first1.op_deref()),
                *__invoke___identity_ref::<*mut i8>(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return __Cr_make_pair_T_T_525_9be21::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(
                    __first1,
                    __first1.__Cr_op_add_isize_const_3e81d(__size2),
                );
            }
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut m1); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke___equal_to_ref_i8_ref_i8_ref_88(
                *__pred,
                *__invoke___identity_ref::<*const i8>(*__proj1, m1.op_deref()),
                *__invoke___identity_ref::<*mut i8>(*__proj2, m2),
            ) {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl_e029(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_6dbd {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return __Cr_make_pair_T_T_525_9be21::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(__first1, __first1);
    }
    let size1 = __Cr_op_sub_T_T_218_d2053::<i8>(__last1, __first1);
    if size1 < size2 {
        return __Cr_make_pair_T_T_525_9be21::<__wrap_iter<*const i8>, __wrap_iter<*const i8>>(__last1, __last1);
    }
    __search_random_access_impl_89d9(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn search_5fee(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut i8,
    __last2: *mut i8,
    mut __pred: __equal_to,
) -> __wrap_iter<*const i8> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_e029(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search___wrap_iter_const_i8_ptr_i8_ptr(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut i8,
    __last2: *mut i8,
) -> __wrap_iter<*const i8> {
    search_5fee(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
