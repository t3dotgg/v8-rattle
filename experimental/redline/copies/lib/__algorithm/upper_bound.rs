//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::experimental::redline::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_7eff, __invoke_Lambda_ref_d9ee};
use crate::experimental::redline::core_::builder::Builder_Slot;
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_pair_Slot_Statement_ptr_ptr};
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_u32_ref_u32_ref_88, __invoke___identity_ref};
use crate::lib::__utility::pair::pair;

#[inline]
pub unsafe fn __upper_bound_f0e9(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __value: *const u32,
    __comp: *mut RarityState_OnAdded_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut u32> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<u32>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<u32>(__first, half_len);
        if __invoke_Lambda_ref_u32_ref_u32_ref_88(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut u32>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_653e(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut len =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<pair<Builder_Slot, *mut Statement>>(
            __first, half_len,
        );
        if __invoke_Lambda_ref_7eff(
            __comp,
            __value,
            __invoke___identity_ref::<*mut pair<Builder_Slot, *mut Statement>>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_6756(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair<Builder_Slot, *mut Statement>,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut len =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<Builder_Slot, *mut Statement>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<pair<Builder_Slot, *mut Statement>>(
            __first, half_len,
        );
        if __invoke_Lambda_ref_d9ee(
            __comp,
            __value,
            __invoke___identity_ref::<*mut pair<Builder_Slot, *mut Statement>>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_pair_Slot_Statement_ptr_ptr::__Cr_op_inc_0be8d(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
