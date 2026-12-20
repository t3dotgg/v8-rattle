//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_intersection.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::{bidirectional_iterator_tag, forward_iterator_tag};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_usize_1501, op_eq___tree_const_iterator_usize_1501_ref,
    op_ne___tree_const_iterator_usize_1501_ref,
};
use crate::test_::common::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_usize;
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::__lower_bound_onesided_16b3;
use crate::test_::unittests::copies::lib::__utility::swap::swap_3ccb;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_intersection_result_3317 {
    pub __in1_: __tree_const_iterator_usize_1501,
    pub __in2_: __tree_const_iterator_usize_1501,
    pub __out_: back_insert_iterator_vector_usize,
}

impl __set_intersection_result_3317 {
    #[inline]
    pub unsafe fn new(
        __in_iter1: __tree_const_iterator_usize_1501,
        __in_iter2: __tree_const_iterator_usize_1501,
        __out_iter: back_insert_iterator_vector_usize,
    ) -> Self {
        Self { __in1_: __in_iter1, __in2_: __in_iter2, __out_: __out_iter }
    }
}

// Helper for __set_intersection() with one-sided binary search: populate result and advance input iterators if they
// are found to potentially contain the same value in two consecutive calls. This function is very intimately related to
// the way it is used and doesn't attempt to abstract that, it's not appropriate for general usage outside of its
// context.
#[inline]
pub unsafe fn __set_intersection_add_output_if_equal_a323(
    __may_be_equal: bool,
    __first1: *mut __tree_const_iterator_usize_1501,
    __first2: *mut __tree_const_iterator_usize_1501,
    __result: *mut back_insert_iterator_vector_usize,
    __prev_may_be_equal: *mut bool,
) {
    if __may_be_equal && *__prev_may_be_equal {
        back_insert_iterator_vector_usize::op_assign(
            back_insert_iterator_vector_usize::op_deref(__result),
            __tree_const_iterator_usize_1501::op_deref(__first1),
        );
        __tree_const_iterator_usize_1501::op_inc(__first1);
        __tree_const_iterator_usize_1501::op_inc(__first2);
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
pub unsafe fn __set_intersection_2947(
    mut __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    mut __first2: __tree_const_iterator_usize_1501,
    __last2: __tree_const_iterator_usize_1501,
    mut __result: back_insert_iterator_vector_usize,
    __comp: *mut __less,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> __set_intersection_result_3317 {
    let mut prev_may_be_equal: bool = false;
    while op_ne___tree_const_iterator_usize_1501_ref(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided_16b3(
            __first1,
            __last1,
            __tree_const_iterator_usize_1501::op_deref(&raw const __first2),
            __comp,
        );
        swap_3ccb(&raw mut first1_next, &raw mut __first1);
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal_a323(
            op_eq___tree_const_iterator_usize_1501_ref(__first1, first1_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
        if op_eq___tree_const_iterator_usize_1501_ref(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided_16b3(
            __first2,
            __last2,
            __tree_const_iterator_usize_1501::op_deref(&raw const __first1),
            __comp,
        );
        swap_3ccb(&raw mut first2_next, &raw mut __first2);
        __set_intersection_add_output_if_equal_a323(
            op_eq___tree_const_iterator_usize_1501_ref(__first2, first2_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
    }
    __set_intersection_result_3317::new(
        _IterOps__ClassicAlgPolicy::next_2768(__first1, __last1),
        _IterOps__ClassicAlgPolicy::next_2768(__first2, __last2),
        __result,
    )
}

#[inline]
pub unsafe fn __set_intersection_a93a(
    __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    __first2: __tree_const_iterator_usize_1501,
    __last2: __tree_const_iterator_usize_1501,
    __result: back_insert_iterator_vector_usize,
    __comp: *mut __less,
) -> __set_intersection_result_3317 {
    __set_intersection_2947(
        __first1,
        __last1,
        __first2,
        __last2,
        __result,
        __comp,
        *(&mut rt::zeroed!(bidirectional_iterator_tag) as *mut bidirectional_iterator_tag as *mut forward_iterator_tag),
        *(&mut rt::zeroed!(bidirectional_iterator_tag) as *mut bidirectional_iterator_tag as *mut forward_iterator_tag),
    )
}

#[inline]
pub unsafe fn set_intersection_5152(
    __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    __first2: __tree_const_iterator_usize_1501,
    __last2: __tree_const_iterator_usize_1501,
    __result: back_insert_iterator_vector_usize,
) -> back_insert_iterator_vector_usize {
    __set_intersection_a93a(__first1, __last1, __first2, __last2, __result, &mut rt::zeroed!(__less)).__out_
}
