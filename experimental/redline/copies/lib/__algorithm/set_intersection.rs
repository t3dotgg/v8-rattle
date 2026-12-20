//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_intersection.h

use crate::experimental::redline::copies::lib::__algorithm::lower_bound::__lower_bound_onesided_0276;
use crate::experimental::redline::copies::lib::__utility::swap::swap___wrap_iter_u32_ptr;
use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::{forward_iterator_tag, random_access_iterator_tag};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_intersection_result_d2c9 {
    pub __in1_: __wrap_iter_u32_ptr,
    pub __in2_: __wrap_iter_u32_ptr,
    pub __out_: back_insert_iterator_vector_u32,
}

impl __set_intersection_result_d2c9 {
    #[inline]
    pub unsafe fn new(
        __in_iter1: __wrap_iter_u32_ptr,
        __in_iter2: __wrap_iter_u32_ptr,
        __out_iter: back_insert_iterator_vector_u32,
    ) -> Self {
        Self { __in1_: __in_iter1, __in2_: __in_iter2, __out_: __out_iter }
    }
}

// Helper for __set_intersection() with one-sided binary search: populate result and advance input iterators if they
// are found to potentially contain the same value in two consecutive calls. This function is very intimately related to
// the way it is used and doesn't attempt to abstract that, it's not appropriate for general usage outside of its
// context.
#[inline]
pub unsafe fn __set_intersection_add_output_if_equal_bfdc(
    __may_be_equal: bool,
    __first1: *mut __wrap_iter_u32_ptr,
    __first2: *mut __wrap_iter_u32_ptr,
    __result: *mut back_insert_iterator_vector_u32,
    __prev_may_be_equal: *mut bool,
) {
    if __may_be_equal && *__prev_may_be_equal {
        back_insert_iterator_vector_u32::op_assign(
            back_insert_iterator_vector_u32::op_deref(__result),
            (*__first1).op_deref(),
        );
        __wrap_iter_u32_ptr::op_inc(__first1);
        __wrap_iter_u32_ptr::op_inc(__first2);
        *__prev_may_be_equal = false;
    } else {
        *__prev_may_be_equal = __may_be_equal;
    }
}

// With forward iterators we can make multiple passes over the data, allowing the use of one-sided binary search to
// reduce best-case complexity to log(N). Understanding how we can use binary search and still respect complexity
// guarantees is _not_ straightforward: the guarantee is "at most 2*(N+M)-1 comparisons", and one-sided binary search
// will necessarily overshoot depending on the position of the needle in the haystack -- for instance, if we're
// searching for 3 in (1, 2, 3, 4), we'll check if 3<1, then 3<2, then 3<4, and, finally, 3<3, for a total of 4
// comparisons, when linear search would have yielded 3. However, because we won't need to perform the intervening
// reciprocal comparisons (ie 1<3, 2<3, 4<3), that extra comparison doesn't run afoul of the guarantee. Additionally,
// this type of scenario can only happen for match distances of up to 5 elements, because 2*log2(8) is 6, and we'll
// still be worse-off at position 5 of an 8-element set. From then onwards these scenarios can't happen. TL;DR: we'll be
// 1 comparison worse-off compared to the classic linear-searching algorithm if matching position 3 of a set with 4
// elements, or position 5 if the set has 7 or 8 elements, but we'll never exceed the complexity guarantees from the
// standard.
#[inline]
pub unsafe fn __set_intersection_f806(
    mut __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    mut __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    mut __result: back_insert_iterator_vector_u32,
    __comp: *mut __less,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> __set_intersection_result_d2c9 {
    let mut prev_may_be_equal: bool = false;
    while !op_eq___wrap_iter_u32_ptr_ref(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided_0276(__first1, __last1, __first2.op_deref(), __comp);
        swap___wrap_iter_u32_ptr(&raw mut first1_next, &raw mut __first1);
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal_bfdc(
            op_eq___wrap_iter_u32_ptr_ref(__first1, first1_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
        if op_eq___wrap_iter_u32_ptr_ref(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided_0276(__first2, __last2, __first1.op_deref(), __comp);
        swap___wrap_iter_u32_ptr(&raw mut first2_next, &raw mut __first2);
        __set_intersection_add_output_if_equal_bfdc(
            op_eq___wrap_iter_u32_ptr_ref(__first2, first2_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
    }
    __set_intersection_result_d2c9::new(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr(__first1, __last1),
        _IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr(__first2, __last2),
        __result,
    )
}

#[inline]
pub unsafe fn __set_intersection_5811(
    __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    __result: back_insert_iterator_vector_u32,
    __comp: *mut __less,
) -> __set_intersection_result_d2c9 {
    __set_intersection_f806(
        __first1,
        __last1,
        __first2,
        __last2,
        __result,
        __comp,
        *(&mut rt::zeroed!(random_access_iterator_tag) as *mut random_access_iterator_tag as *mut forward_iterator_tag),
        *(&mut rt::zeroed!(random_access_iterator_tag) as *mut random_access_iterator_tag as *mut forward_iterator_tag),
    )
}

#[inline]
pub unsafe fn set_intersection_8470(
    __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    __result: back_insert_iterator_vector_u32,
) -> back_insert_iterator_vector_u32 {
    __set_intersection_5811(__first1, __last1, __first2, __last2, __result, &mut rt::zeroed!(__less)).__out_
}
