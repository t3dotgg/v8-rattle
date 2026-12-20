//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Variable_ptr, op_cmp_Variable_ptr, op_eq___wrap_iter_Variable_ptr_ref,
};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;

#[inline]
pub unsafe fn __reverse_impl_98c9(
    mut __first: __wrap_iter_Variable_ptr,
    mut __last: __wrap_iter_Variable_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_Variable_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter_Variable_ptr::op_dec(&raw mut __last) as *const __wrap_iter_Variable_ptr;
                op_cmp_Variable_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_290b(__first, __last);
            __wrap_iter_Variable_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_5769(__first: __wrap_iter_Variable_ptr, __last: __wrap_iter_Variable_ptr) {
    __reverse_impl_98c9(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse___wrap_iter_Variable_ptr(__first: __wrap_iter_Variable_ptr, __last: __wrap_iter_Variable_ptr) {
    __reverse_5769(__first, __last);
}
