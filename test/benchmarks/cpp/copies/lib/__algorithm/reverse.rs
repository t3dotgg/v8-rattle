//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_i32_ptr, __wrap_iter_isize_ptr, op_eq___wrap_iter_i32_ptr_ref,
};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::op_cmp_isize_ptr;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{op_cmp_i32_ptr, op_eq};

#[inline]
pub unsafe fn __reverse_impl_6dfc(
    mut __first: __wrap_iter_i32_ptr,
    mut __last: __wrap_iter_i32_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_i32_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter_i32_ptr::op_dec(&raw mut __last) as *const __wrap_iter_i32_ptr;
                op_cmp_i32_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_9b47(__first, __last);
            __wrap_iter_i32_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_fa06(
    mut __first: __wrap_iter_isize_ptr,
    mut __last: __wrap_iter_isize_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter_isize_ptr::op_dec(&raw mut __last) as *const __wrap_iter_isize_ptr;
                op_cmp_isize_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_8257(__first, __last);
            __wrap_iter_isize_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_4665(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) {
    __reverse_impl_6dfc(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_2654(__first: __wrap_iter_isize_ptr, __last: __wrap_iter_isize_ptr) {
    __reverse_impl_fa06(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse___wrap_iter_i32_ptr(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) {
    __reverse_4665(__first, __last);
}

#[inline]
pub unsafe fn reverse___wrap_iter_isize_ptr(__first: __wrap_iter_isize_ptr, __last: __wrap_iter_isize_ptr) {
    __reverse_2654(__first, __last);
}
