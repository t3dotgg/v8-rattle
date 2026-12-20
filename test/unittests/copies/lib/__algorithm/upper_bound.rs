//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_pair_usize_i32_ptr;
use crate::lib::__type_traits::invoke::{__invoke___identity_ref, __invoke___less_ref_pair_usize_i32_ref_pair_usize_i32_re};
use crate::lib::__utility::pair::pair;

#[inline]
pub unsafe fn __upper_bound_6707(
    mut __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __value: *const pair<usize, i32>,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter_pair_usize_i32_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<usize, i32>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<pair<usize, i32>>(__first, half_len);
        if __invoke___less_ref_pair_usize_i32_ref_pair_usize_i32_re(
            *__comp,
            *__value,
            *__invoke___identity_ref::<*mut pair<usize, i32>>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
