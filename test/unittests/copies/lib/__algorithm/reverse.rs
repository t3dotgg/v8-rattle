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
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Edge_ptr, op_cmp_Edge_ptr, op_eq___wrap_iter_Edge_ptr_ref,
};

#[inline]
pub unsafe fn __reverse_impl_de6f(
    mut __first: __wrap_iter_Edge_ptr,
    mut __last: __wrap_iter_Edge_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_Edge_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter_Edge_ptr::op_dec(&raw mut __last) as *const __wrap_iter_Edge_ptr;
                op_cmp_Edge_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_138e(__first, __last);
            __wrap_iter_Edge_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_e101(__first: __wrap_iter_Edge_ptr, __last: __wrap_iter_Edge_ptr) {
    __reverse_impl_de6f(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse___wrap_iter_Edge_ptr(__first: __wrap_iter_Edge_ptr, __last: __wrap_iter_Edge_ptr) {
    __reverse_e101(__first, __last);
}
