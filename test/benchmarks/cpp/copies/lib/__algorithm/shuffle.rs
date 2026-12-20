//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/shuffle.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::lib::__random::uniform_int_distribution::{
    uniform_int_distribution_isize, uniform_int_distribution_isize_param_type,
};
use crate::src::copies::lib::__iterator::wrap_iter::op_sub_usize_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::op_cmp_usize_ptr;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;

pub unsafe fn __shuffle_b0d1(
    mut __first: __wrap_iter_usize_ptr,
    __last_sentinel: __wrap_iter_usize_ptr,
    __g: *mut mt19937,
) -> __wrap_iter_usize_ptr {
    let original_last = _IterOps__ClassicAlgPolicy::next___wrap_iter_usize_ptr(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = op_sub_usize_ptr(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution_isize::new();
        __wrap_iter_usize_ptr::op_dec(&raw mut last);
        d = d.wrapping_sub(1);
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_usize_ptr(__first, last),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let i = uniform_int_distribution_isize::call_mt19937(
                &raw mut uid,
                __g,
                &uniform_int_distribution_isize_param_type::new(0, d),
            );
            if i != 0 {
                _IterOps__ClassicAlgPolicy::iter_swap_68af(__first, __first.op_add(i));
            }
            __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

pub unsafe fn shuffle_e4f0(__first: __wrap_iter_usize_ptr, __last: __wrap_iter_usize_ptr, __g: *mut mt19937) {
    __shuffle_b0d1(__first, __last, __g);
}
