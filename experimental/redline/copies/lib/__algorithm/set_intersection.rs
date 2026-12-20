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
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::set_intersection::__set_intersection_result_d2c9;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::iterator_traits::forward_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_BigO;

/// Helper for __set_intersection() with one-sided binary search: populate result and advance input iterators if they
/// are found to potentially contain the same value in two consecutive calls. This function is very intimately related to
/// the way it is used and doesn't attempt to abstract that, it's not appropriate for general usage outside of its
/// context.
#[inline]
pub unsafe fn __set_intersection_add_output_if_equal_bfdc(
    __may_be_equal: bool,
    __first1: *mut __wrap_iter<*mut u32>,
    __first2: *mut __wrap_iter<*mut u32>,
    __result: *mut back_insert_iterator<vector_BigO>,
    __prev_may_be_equal: *mut bool,
) {
    if __may_be_equal && *__prev_may_be_equal {
        back_insert_iterator::<vector_BigO>::__Cr_op_assign_T_6d661(
            back_insert_iterator::<vector_BigO>::op_deref(__result),
            *(*__first1).op_deref(),
        );
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(__first1);
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(__first2);
        *__prev_may_be_equal = false;
    } else {
        *__prev_may_be_equal = __may_be_equal;
    }
}

/// With forward iterators we can make multiple passes over the data, allowing the use of one-sided binary search to
/// reduce best-case complexity to log(N). Understanding how we can use binary search and still respect complexity
/// guarantees is _not_ straightforward: the guarantee is "at most 2*(N+M)-1 comparisons", and one-sided binary search
/// will necessarily overshoot depending on the position of the needle in the haystack -- for instance, if we're
/// searching for 3 in (1, 2, 3, 4), we'll check if 3<1, then 3<2, then 3<4, and, finally, 3<3, for a total of 4
/// comparisons, when linear search would have yielded 3. However, because we won't need to perform the intervening
/// reciprocal comparisons (ie 1<3, 2<3, 4<3), that extra comparison doesn't run afoul of the guarantee. Additionally,
/// this type of scenario can only happen for match distances of up to 5 elements, because 2*log2(8) is 6, and we'll
/// still be worse-off at position 5 of an 8-element set. From then onwards these scenarios can't happen. TL;DR: we'll be
/// 1 comparison worse-off compared to the classic linear-searching algorithm if matching position 3 of a set with 4
/// elements, or position 5 if the set has 7 or 8 elements, but we'll never exceed the complexity guarantees from the
/// standard.
#[inline]
pub unsafe fn __set_intersection_f806(
    mut __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    mut __result: back_insert_iterator<vector_BigO>,
    __comp: *mut __Cr___less_9257e,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> __set_intersection_result_d2c9 {
    let mut prev_may_be_equal = false;
    while !__Cr_op_eq_T_T_bc68b::<u32>(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided_0276(__first1, __last1, __first2.op_deref(), __comp);
        __Cr_swap_T_T_41_4e003::<__wrap_iter<*mut u32>>(&raw mut first1_next, &raw mut __first1);
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal_bfdc(
            __Cr_op_eq_T_T_bc68b::<u32>(__first1, first1_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
        if __Cr_op_eq_T_T_bc68b::<u32>(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided_0276(__first2, __last2, __first1.op_deref(), __comp);
        __Cr_swap_T_T_41_4e003::<__wrap_iter<*mut u32>>(&raw mut first2_next, &raw mut __first2);
        __set_intersection_add_output_if_equal_bfdc(
            __Cr_op_eq_T_T_bc68b::<u32>(__first2, first2_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
    }
    __set_intersection_result_d2c9::new(
        _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut u32>>(__first1, __last1),
        _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut u32>>(__first2, __last2),
        __result,
    )
}

#[inline]
pub unsafe fn __set_intersection_5811(
    __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    __result: back_insert_iterator<vector_BigO>,
    __comp: *mut __Cr___less_9257e,
) -> __set_intersection_result_d2c9 {
    __set_intersection_f806(
        __first1,
        __last1,
        __first2,
        __last2,
        __result,
        __comp,
        forward_iterator_tag { _empty: 0 },
        forward_iterator_tag { _empty: 0 },
    )
}

#[inline]
pub unsafe fn set_intersection_8470(
    __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    __result: back_insert_iterator<vector_BigO>,
) -> back_insert_iterator<vector_BigO> {
    __set_intersection_5811(__first1, __last1, __first2, __last2, __result, &mut rt::zeroed!(__Cr___less_9257e)).__out_
}
