// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_end.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__type_traits::invoke::{__Cr___invoke_fn_ref_T_T_88_e6805, __invoke___identity_ref};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};

#[inline]
pub unsafe fn __Cr___find_end_impl_T_T_T_T_fn_ref___identity_ref___identity_ref_ra_f52dd<T: Copy>(
    __first1: *const T,
    __sent1: *const T,
    __first2: *const T,
    __sent2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair<*const T, *const T> {
    let last1: *const T = _IterOps__ClassicAlgPolicy::next::<*const T>(__first1, __sent1);
    let last2: *const T = _IterOps__ClassicAlgPolicy::next::<*const T>(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(last1, last1);
            }
            l1 = l1.sub(1);
            let p_2 = __invoke___identity_ref::<*const T>(*__proj1, l1);
            let p_3 = __invoke___identity_ref::<*const T>(*__proj2, l2);
            if __Cr___invoke_fn_ref_T_T_88_e6805::<T, T, bool>(__pred, *p_2, *p_3) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a_8 = m1;
            let p_9 = __invoke___identity_ref::<*const T>(*__proj1, a_8);
            let p_10 = __invoke___identity_ref::<*const T>(*__proj2, m2);
            if !__Cr___invoke_fn_ref_T_T_88_e6805::<T, T, bool>(__pred, *p_9, *p_10) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __Cr___find_end_impl_T_T_T_T_fn_ref___identity_ref___identity_ref_ra_b98ab<T: Copy>(
    __first1: *const T,
    __sent1: *const T,
    __first2: *const T,
    __sent2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair<*const T, *const T> {
    let last1 = _IterOps__ClassicAlgPolicy::next::<*const T>(__first1, __sent1);
    let last2 = _IterOps__ClassicAlgPolicy::next::<*const T>(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(last1, last1);
            }
            l1 = l1.sub(1);
            let p_2 = __invoke___identity_ref::<*const T>(*__proj1, l1);
            let p_3 = __invoke___identity_ref::<*const T>(*__proj2, l2);
            if __Cr___invoke_fn_ref_T_T_88_e6805::<T, T, bool>(__pred, *p_2, *p_3) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return __Cr_make_pair_T_T_525_9be21::<*const T, *const T>(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a_8 = m1;
            let p_9 = __invoke___identity_ref::<*const T>(*__proj1, a_8);
            let p_10 = __invoke___identity_ref::<*const T>(*__proj2, m2);
            if !__Cr___invoke_fn_ref_T_T_88_e6805::<T, T, bool>(__pred, *p_9, *p_10) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __Cr___find_end_classic_T_T_T_T_fn_ref_185_96353<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> *const T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___find_end_impl_T_T_T_T_fn_ref___identity_ref___identity_ref_ra_f52dd::<T>(
        __first1,
        __last1,
        __first2,
        __last2,
        __pred,
        &raw mut proj,
        &raw mut proj,
        rt::zeroed!(random_access_iterator_tag),
        rt::zeroed!(random_access_iterator_tag),
    )
    .first
}

#[inline]
pub unsafe fn __Cr___find_end_classic_T_T_T_T_fn_ref_185_a724b<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> *const T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___find_end_impl_T_T_T_T_fn_ref___identity_ref___identity_ref_ra_b98ab::<T>(
        __first1,
        __last1,
        __first2,
        __last2,
        __pred,
        &raw mut proj,
        &raw mut proj,
        rt::zeroed!(random_access_iterator_tag),
        rt::zeroed!(random_access_iterator_tag),
    )
    .first
}
