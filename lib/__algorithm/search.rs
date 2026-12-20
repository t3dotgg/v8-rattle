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
use crate::lib::__type_traits::invoke::{__invoke___equal_to_ref_i8_ref_i8_ref_88, __invoke___identity_ref};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};

#[inline]
pub unsafe fn __search_random_access_impl_f022(
    mut __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair<*const i8, *const i8> {
    let s = __first1.offset(__size1).offset(__size2.wrapping_sub(1).wrapping_neg()); // Start of pattern match can't go beyond here
    loop {
        loop {
            if __first1 == s {
                _IterOps__ClassicAlgPolicy::__advance_to::<*const i8>(&raw mut __first1, __last1);
                return __Cr_make_pair_T_T_525_9be21::<*const i8, *const i8>(__first1, __first1);
            }
            if __invoke___equal_to_ref_i8_ref_i8_ref_88(
                *__pred,
                *__invoke___identity_ref::<*const i8>(*__proj1, __first1),
                *__invoke___identity_ref::<*mut i8>(*__proj2, __first2),
            ) {
                break;
            }
            __first1 = __first1.add(1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return __Cr_make_pair_T_T_525_9be21::<*const i8, *const i8>(__first1, __first1.offset(__size2));
            }
            m1 = m1.add(1); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke___equal_to_ref_i8_ref_i8_ref_88(
                *__pred,
                *__invoke___identity_ref::<*const i8>(*__proj1, m1),
                *__invoke___identity_ref::<*mut i8>(*__proj2, m2),
            ) {
                __first1 = __first1.add(1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl_const_i8_ptr_0a03(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair<*const i8, *const i8> {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return __Cr_make_pair_T_T_525_9be21::<*const i8, *const i8>(__first1, __first1);
    }
    let size1: isize = rt::ptr_diff(__last1, __first1);
    if size1 < size2 {
        return __Cr_make_pair_T_T_525_9be21::<*const i8, *const i8>(__last1, __last1);
    }
    __search_random_access_impl_f022(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn search_const_i8_ptr_i8_ptr___equal_to(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
    __last2: *mut i8,
    mut __pred: __equal_to,
) -> *const i8 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_const_i8_ptr_0a03(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj)
        .first
}

#[inline]
pub unsafe fn search_const_i8_ptr_i8_ptr(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut i8,
    __last2: *mut i8,
) -> *const i8 {
    search_const_i8_ptr_i8_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
