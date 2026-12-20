//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/shuffle.h

use crate::experimental::redline::copies::lib::__random::mersenne_twister_engine::mt19937_64;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::__random::uniform_int_distribution::{
    uniform_int_distribution_isize, uniform_int_distribution_isize_param_type,
};
use crate::src::copies::lib::__iterator::wrap_iter::{op_cmp_string_ptr, op_sub_string_ptr};

pub unsafe fn __shuffle_8ab6(
    mut __first: __wrap_iter_string_ptr,
    __last_sentinel: __wrap_iter_string_ptr,
    __g: *mut mt19937_64,
) -> __wrap_iter_string_ptr {
    let original_last = _IterOps__ClassicAlgPolicy::next___wrap_iter_string_ptr(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = op_sub_string_ptr(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution_isize::new();
        __wrap_iter_string_ptr::__Cr_op_dec_9a447(&raw mut last);
        d = d.wrapping_sub(1);
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_string_ptr(__first, last),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let i = uniform_int_distribution_isize::call_mt19937_64(
                &raw mut uid,
                __g,
                &uniform_int_distribution_isize_param_type::new(0, d),
            );
            if i != 0 {
                _IterOps__ClassicAlgPolicy::iter_swap_fecd(__first, __first.__Cr_op_add_isize_const_20106(i));
            }
            __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

pub unsafe fn shuffle_82f6(__first: __wrap_iter_string_ptr, __last: __wrap_iter_string_ptr, __g: *mut mt19937_64) {
    __shuffle_8ab6(__first, __last, __g);
}
