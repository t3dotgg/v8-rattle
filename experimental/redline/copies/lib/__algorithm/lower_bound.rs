//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::experimental::redline::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_a59d, __invoke_Lambda_ref_cc0f};
use crate::experimental::redline::core_::builder::Builder_Slot;
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_pair_Slot_Statement_ptr_ptr};
use crate::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_u32_ref_u32_ref_88, __invoke___identity_ref, __invoke___less_ref_u32_ref_u32_ref_88,
};
use crate::lib::__utility::pair::pair;

#[inline]
pub unsafe fn __lower_bound_bisecting_1ed5(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    mut __len: isize,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<Builder_Slot, *mut Statement>>(&raw mut m, l2);
        if __invoke_Lambda_ref_cc0f(
            __comp,
            __invoke___identity_ref::<*mut pair<Builder_Slot, *mut Statement>>(*__proj, m.op_deref()),
            __value,
        ) {
            __first = *__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_4ec3(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    mut __len: isize,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<Builder_Slot, *mut Statement>>(&raw mut m, l2);
        if __invoke_Lambda_ref_a59d(
            __comp,
            __invoke___identity_ref::<*mut pair<Builder_Slot, *mut Statement>>(*__proj, m.op_deref()),
            __value,
        ) {
            __first = *__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_031f(
    mut __first: __wrap_iter<*mut u32>,
    __value: *const u32,
    mut __len: isize,
    __comp: *mut RarityState_OnAdded_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut u32> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<u32>(&raw mut m, l2);
        if __invoke_Lambda_ref_u32_ref_u32_ref_88(
            __comp,
            *__invoke___identity_ref::<*mut u32>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_d5c3(
    mut __first: __wrap_iter<*mut u32>,
    __value: *const u32,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*mut u32> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<u32>(&raw mut m, l2);
        if __invoke___less_ref_u32_ref_u32_ref_88(
            *__comp,
            *__invoke___identity_ref::<*mut u32>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut m);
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
pub unsafe fn __lower_bound_onesided_0276(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __value: *const u32,
    __comp: *mut __Cr___less_9257e,
) -> __wrap_iter<*mut u32> {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if __Cr_op_eq_T_T_bc68b::<u32>(__first, __last)
        || !__invoke___less_ref_u32_ref_u32_ref_88(*__comp, *__first.op_deref(), *__value)
    {
        return __first;
    }
    let mut step: isize = 1;
    while !__Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        let mut it = __first;
        let dist =
            step.wrapping_sub(_IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_u32_ptr(&raw mut it, step, __last));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if __Cr_op_eq_T_T_bc68b::<u32>(it, __last)
            || !__invoke___less_ref_u32_ref_u32_ref_88(*__comp, *it.op_deref(), *__value)
        {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting_d5c3(__first, __value, dist, __comp, &raw mut proj);
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_f63e(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let dist =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(__first, __last);
    __lower_bound_bisecting_1ed5(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_d0cd(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let dist =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(__first, __last);
    __lower_bound_bisecting_4ec3(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_7f2e(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __value: *const u32,
    __comp: *mut RarityState_OnAdded_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut u32> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<u32>(__first, __last);
    __lower_bound_bisecting_031f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_4962(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    mut __comp: ExploreMutator_Mutate_Lambda,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f63e(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_4062(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    mut __comp: ProbingMutator_Mutate_Lambda_250,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_d0cd(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound___wrap_iter_u32_ptr_u32_Lambda(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __value: *const u32,
    mut __comp: RarityState_OnAdded_Lambda,
) -> __wrap_iter<*mut u32> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_7f2e(__first, __last, __value, &raw mut __comp, &raw mut proj)
}
