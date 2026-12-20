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
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f, __invoke_fn_ref_i8_ref_i8_ref,
    __invoke_fn_ref_u16_ref_u16_ref,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_1bfab, __Cr_pair_const_u16_ptr_const_u16_ptr_df0da,
    make_pair_u16_ptr_ref_u16_ptr_ref,
};

#[inline]
pub unsafe fn __find_end_impl_f747(
    __first1: *const i8,
    __sent1: *const i8,
    __first2: *const i8,
    __sent2: *const i8,
    __pred: Option<unsafe fn(i8, i8) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair_const_i8_ptr_const_i8_ptr {
    let last1 = _IterOps__ClassicAlgPolicy::__Cr_next_const_i8_ptr_i8_ptr_i8_ptr_143_9e310(__first1, __sent1);
    let last2 = _IterOps__ClassicAlgPolicy::__Cr_next_const_i8_ptr_i8_ptr_i8_ptr_143_9e310(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return __Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_1bfab(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return __Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_1bfab(last1, last1);
    }
    let s: *const i8 = __first1.offset(len2.wrapping_sub(1));
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return __Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_1bfab(last1, last1);
            }
            l1 = l1.sub(1);
            let p_2 = __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(*__proj1, l1);
            let p_3 = __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(*__proj2, l2);
            if __invoke_fn_ref_i8_ref_i8_ref(__pred, *p_2, *p_3) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return __Cr_make_pair_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_525_1bfab(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a_8 = m1;
            let p_9 = __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(*__proj1, a_8);
            let p_10 = __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(*__proj2, m2);
            if !__invoke_fn_ref_i8_ref_i8_ref(__pred, *p_9, *p_10) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __find_end_impl_68e4(
    __first1: *const u16,
    __sent1: *const u16,
    __first2: *const u16,
    __sent2: *const u16,
    __pred: Option<unsafe fn(u16, u16) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_df0da {
    let last1 = _IterOps__ClassicAlgPolicy::next_const_u16_ptr(__first1, __sent1);
    let last2 = _IterOps__ClassicAlgPolicy::next_const_u16_ptr(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair_u16_ptr_ref_u16_ptr_ref(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair_u16_ptr_ref_u16_ptr_ref(last1, last1);
    }
    let s: *const u16 = __first1.offset(len2.wrapping_sub(1));
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair_u16_ptr_ref_u16_ptr_ref(last1, last1);
            }
            l1 = l1.sub(1);
            let p_2 = __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f(*__proj1, l1);
            let p_3 = __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f(*__proj2, l2);
            if __invoke_fn_ref_u16_ref_u16_ref(__pred, *p_2, *p_3) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair_u16_ptr_ref_u16_ptr_ref(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a_8 = m1;
            let p_9 = __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f(*__proj1, a_8);
            let p_10 = __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f(*__proj2, m2);
            if !__invoke_fn_ref_u16_ref_u16_ref(__pred, *p_9, *p_10) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __find_end_classic_const_i8_ptr_const_i8_ptr_fn(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
    __pred: Option<unsafe fn(i8, i8) -> bool>,
) -> *const i8 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __find_end_impl_f747(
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
pub unsafe fn __find_end_classic_const_u16_ptr_const_u16_ptr_fn(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
    __pred: Option<unsafe fn(u16, u16) -> bool>,
) -> *const u16 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __find_end_impl_68e4(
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
