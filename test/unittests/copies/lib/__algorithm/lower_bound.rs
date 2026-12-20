//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_pair_usize_i32_ptr};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __Cr_op_ne_T_T_76893, __tree_const_iterator_usize_1501,
};
use crate::lib::__type_traits::invoke::{__invoke___identity_ref, __invoke___less_ref_pair_usize_i32_ref_pair_usize_i32_re};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_i16;
use crate::src::copies::lib::__type_traits::invoke::__invoke___less_ref_usize_ref_usize_ref;
use crate::test_::unittests::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_96a4;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_NextState_Lambda, RegexpDFA_State_StateTransition,
};

#[inline]
pub unsafe fn __lower_bound_bisecting_81f6(
    mut __first: __tree_const_iterator_usize_1501,
    __value: *const usize,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __tree_const_iterator_usize_1501 {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_594e(&raw mut m, l2);
        if __invoke___less_ref_usize_ref_usize_ref(
            *__comp,
            *__invoke___identity_ref::<*const usize>(
                *__proj,
                __tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const m),
            ),
            *__value,
        ) {
            __first = *__tree_const_iterator_usize_1501::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_cabe(
    mut __first: __wrap_iter<*const RegexpDFA_State_StateTransition>,
    __value: *const vector_i16,
    mut __len: isize,
    __comp: *mut RegexpDFA_NextState_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const RegexpDFA_State_StateTransition> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<RegexpDFA_State_StateTransition>(&raw mut m, l2);
        if __invoke_Lambda_ref_96a4(
            __comp,
            __invoke___identity_ref::<*const RegexpDFA_State_StateTransition>(*__proj, m.op_deref()),
            __value,
        ) {
            __first = *__wrap_iter::<*const RegexpDFA_State_StateTransition>::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_92d9(
    mut __first: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair<usize, i32>,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter_pair_usize_i32_ptr {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<usize, i32>>(&raw mut m, l2);
        if __invoke___less_ref_pair_usize_i32_ref_pair_usize_i32_re(
            *__comp,
            *__invoke___identity_ref::<*mut pair<usize, i32>>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

/// One-sided binary search, aka meta binary search, has been in the public domain for decades, and has the general
/// advantage of being \Omega(1) rather than the classic algorithm's \Omega(log(n)), with the downside of executing at
/// most 2*log(n) comparisons vs the classic algorithm's exact log(n). There are two scenarios in which it really shines:
/// the first one is when operating over non-random-access iterators, because the classic algorithm requires knowing the
/// container's size upfront, which adds \Omega(n) iterator increments to the complexity. The second one is when you're
/// traversing the container in order, trying to fast-forward to the next value: in that case, the classic algorithm
/// would yield \Omega(n*log(n)) comparisons and, for non-random-access iterators, \Omega(n^2) iterator increments,
/// whereas the one-sided version will yield O(n) operations on both counts, with a \Omega(log(n)) bound on the number of
/// comparisons.
#[inline]
pub unsafe fn __lower_bound_onesided_16b3(
    mut __first: __tree_const_iterator_usize_1501,
    __last: __tree_const_iterator_usize_1501,
    __value: *const usize,
    __comp: *mut __Cr___less_9257e,
) -> __tree_const_iterator_usize_1501 {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if __Cr_op_eq_T_T_750d1::<usize, __Cr___tree_node_c55ed<usize, usize>>(__first, __last)
        || !__invoke___less_ref_usize_ref_usize_ref(
            *__comp,
            *__tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const __first),
            *__value,
        )
    {
        return __first;
    }
    let mut step: isize = 1;
    while __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(__first, __last) {
        let mut it = __first;
        let dist =
            step.wrapping_sub(_IterOps__ClassicAlgPolicy::__advance_to_c954(&raw mut it, step, &raw const __last));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if __Cr_op_eq_T_T_750d1::<usize, __Cr___tree_node_c55ed<usize, usize>>(it, __last)
            || !__invoke___less_ref_usize_ref_usize_ref(
                *__comp,
                *__tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const it),
                *__value,
            )
        {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting_81f6(__first, __value, dist, __comp, &raw mut proj);
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_f399(
    __first: __wrap_iter<*const RegexpDFA_State_StateTransition>,
    __last: __wrap_iter<*const RegexpDFA_State_StateTransition>,
    __value: *const vector_i16,
    __comp: *mut RegexpDFA_NextState_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const RegexpDFA_State_StateTransition> {
    let dist =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<RegexpDFA_State_StateTransition>(__first, __last);
    __lower_bound_bisecting_cabe(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_6449(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair<usize, i32>,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter_pair_usize_i32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<usize, i32>>(__first, __last);
    __lower_bound_bisecting_92d9(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_7de0(
    __first: __wrap_iter<*const RegexpDFA_State_StateTransition>,
    __last: __wrap_iter<*const RegexpDFA_State_StateTransition>,
    __value: *const vector_i16,
    mut __comp: RegexpDFA_NextState_Lambda,
) -> __wrap_iter<*const RegexpDFA_State_StateTransition> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f399(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_4f59(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair<usize, i32>,
    mut __comp: __Cr___less_9257e,
) -> __wrap_iter_pair_usize_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_6449(__first, __last, __value, &raw mut __comp, &raw mut proj)
}
