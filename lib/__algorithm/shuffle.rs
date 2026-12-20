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
use crate::lib::__iterator::wrap_iter::{__Cr_op_cmp_T_T_200_76589, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::__random::uniform_int_distribution::{uniform_int_distribution, uniform_int_distribution_param_type};

pub unsafe fn __shuffle<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last_sentinel: __wrap_iter<*mut T>,
    __g: *mut mt19937,
) -> __wrap_iter<*mut T> {
    let original_last = _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut T>>(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = __Cr_op_sub_T_T_218_cf9af::<T>(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution::<isize>::new();
        __wrap_iter::<*mut T>::__Cr_op_dec_62b7f(&raw mut last);
        d = d.wrapping_sub(1);
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            __Cr_op_cmp_T_T_200_76589::<T>(__first, last),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let i = uniform_int_distribution::<isize>::__Cr_call_mt19937_mt19937_ref_param_type_ref_210_88bb0(
                &raw mut uid,
                __g,
                &uniform_int_distribution_param_type::<isize>::new(0, d),
            );
            if i != 0 {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<T>(
                    __first,
                    __first.__Cr_op_add_isize_const_972f5(i),
                );
            }
            __wrap_iter::<*mut T>::__Cr_op_inc_0be8d(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

pub unsafe fn shuffle<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>, __g: *mut mt19937) {
    __shuffle::<T>(__first, __last, __g);
}
