//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_Slot_Statement_ptr_ptr;
use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_u32_ref_u32_ref_Lambda_ref_u32_ref_u32_ref_88_dcdbc, __invoke_Lambda_ref_7eff,
    __invoke_Lambda_ref_d9ee, __invoke___identity_ref_60af,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
use crate::experimental::redline::mutators::explore::ExploreMutator_Mutate_Lambda;
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_250;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac;

#[inline]
pub unsafe fn __upper_bound_f0e9(
    mut __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __value: *const u32,
    __comp: *mut RarityState_OnAdded_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_u32_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_u32_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr_ref(__first, half_len);
        if __Cr___invoke_Lambda_ref_u32_ref_u32_ref_Lambda_ref_u32_ref_u32_ref_88_dcdbc(
            __comp,
            *__value,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_u32_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_653e(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair_Slot_Statement_ptr,
    __comp: *mut ExploreMutator_Mutate_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_fc73(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_46d5(__first, half_len);
        if __invoke_Lambda_ref_7eff(__comp, __value, __invoke___identity_ref_60af(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_6756(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __value: *const pair_Slot_Statement_ptr,
    __comp: *mut ProbingMutator_Mutate_Lambda_250,
    __proj: *mut __identity,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_fc73(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_46d5(__first, half_len);
        if __invoke_Lambda_ref_d9ee(__comp, __value, __invoke___identity_ref_60af(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
