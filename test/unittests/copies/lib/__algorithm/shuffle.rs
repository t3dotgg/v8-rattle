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
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::__random::uniform_int_distribution::{
    uniform_int_distribution_isize, uniform_int_distribution_isize_param_type,
};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_i32_ptr, op_cmp_string_ptr, op_sub_i32_ptr, op_sub_string_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::op_cmp_i32_ptr;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AllocatedOperand_ptr, __wrap_iter_Input_ptr, op_cmp_AllocatedOperand_ptr, op_cmp_Input_ptr,
    op_sub_AllocatedOperand_ptr, op_sub_Input_ptr,
};

pub unsafe fn __shuffle_0ac3(
    mut __first: __wrap_iter_Input_ptr,
    __last_sentinel: __wrap_iter_Input_ptr,
    __g: *mut BitGenRef,
) -> __wrap_iter_Input_ptr {
    let original_last = _IterOps__ClassicAlgPolicy::next___wrap_iter_Input_ptr(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = op_sub_Input_ptr(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution_isize::new();
        __wrap_iter_Input_ptr::op_dec(&raw mut last);
        d = d.wrapping_sub(1);
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_Input_ptr(__first, last),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let i = uniform_int_distribution_isize::call_BitGenRef(
                &raw mut uid,
                __g,
                &uniform_int_distribution_isize_param_type::new(0, d),
            );
            if i != 0 {
                _IterOps__ClassicAlgPolicy::iter_swap_0190(__first, __first.op_add(i));
            }
            __wrap_iter_Input_ptr::op_inc(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

pub unsafe fn __shuffle_52dd(
    mut __first: __wrap_iter_i32_ptr,
    __last_sentinel: __wrap_iter_i32_ptr,
    __g: *mut mt19937,
) -> __wrap_iter_i32_ptr {
    let original_last = _IterOps__ClassicAlgPolicy::next___wrap_iter_i32_ptr(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = op_sub_i32_ptr(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution_isize::new();
        __wrap_iter_i32_ptr::op_dec(&raw mut last);
        d = d.wrapping_sub(1);
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_i32_ptr(__first, last),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let i = uniform_int_distribution_isize::call_mt19937(
                &raw mut uid,
                __g,
                &uniform_int_distribution_isize_param_type::new(0, d),
            );
            if i != 0 {
                _IterOps__ClassicAlgPolicy::iter_swap_6fbc(__first, __first.op_add(i));
            }
            __wrap_iter_i32_ptr::op_inc(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

pub unsafe fn __shuffle_9a90(
    mut __first: __wrap_iter_string_ptr,
    __last_sentinel: __wrap_iter_string_ptr,
    __g: *mut BitGenRef,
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
            let i = uniform_int_distribution_isize::call_BitGenRef(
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

pub unsafe fn __shuffle_6cd7(
    mut __first: __wrap_iter_string_ptr,
    __last_sentinel: __wrap_iter_string_ptr,
    __g: *mut mt19937,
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
            let i = uniform_int_distribution_isize::call_mt19937(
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

pub unsafe fn __shuffle_52d1(
    mut __first: __wrap_iter_AllocatedOperand_ptr,
    __last_sentinel: __wrap_iter_AllocatedOperand_ptr,
    __g: *mut RandomNumberGenerator,
) -> __wrap_iter_AllocatedOperand_ptr {
    let original_last = _IterOps__ClassicAlgPolicy::next___wrap_iter_AllocatedOperand_ptr(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = op_sub_AllocatedOperand_ptr(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution_isize::new();
        __wrap_iter_AllocatedOperand_ptr::op_dec(&raw mut last);
        d = d.wrapping_sub(1);
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_AllocatedOperand_ptr(__first, last),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let i = uniform_int_distribution_isize::call_RandomNumberGenerator(
                &raw mut uid,
                __g,
                &uniform_int_distribution_isize_param_type::new(0, d),
            );
            if i != 0 {
                _IterOps__ClassicAlgPolicy::iter_swap_8248(__first, __first.op_add(i));
            }
            __wrap_iter_AllocatedOperand_ptr::op_inc(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

pub unsafe fn shuffle_07aa(__first: __wrap_iter_Input_ptr, __last: __wrap_iter_Input_ptr, __g: *mut BitGenRef) {
    __shuffle_0ac3(__first, __last, __g);
}

pub unsafe fn shuffle___wrap_iter_i32_ptr_mt19937_ref(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __g: *mut mt19937,
) {
    __shuffle_52dd(__first, __last, __g);
}

pub unsafe fn shuffle_105e(__first: __wrap_iter_string_ptr, __last: __wrap_iter_string_ptr, __g: *mut BitGenRef) {
    __shuffle_9a90(__first, __last, __g);
}

pub unsafe fn shuffle_efdf(__first: __wrap_iter_string_ptr, __last: __wrap_iter_string_ptr, __g: *mut mt19937) {
    __shuffle_6cd7(__first, __last, __g);
}

pub unsafe fn shuffle_5802(
    __first: __wrap_iter_AllocatedOperand_ptr,
    __last: __wrap_iter_AllocatedOperand_ptr,
    __g: *mut RandomNumberGenerator,
) {
    __shuffle_52d1(__first, __last, __g);
}
