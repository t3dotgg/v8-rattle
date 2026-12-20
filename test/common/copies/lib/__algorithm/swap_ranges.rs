//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/swap_ranges.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_TestInfo_ptr_ptr, op_eq___wrap_iter_TestInfo_ptr_ptr_ref,
};
use crate::test_::common::copies::lib::__utility::pair::pair_502c;

#[inline]
pub unsafe fn __swap_ranges_a39b(
    mut __first1: __wrap_iter_TestInfo_ptr_ptr,
    __last1: __wrap_iter_TestInfo_ptr_ptr,
    mut __first2: __wrap_iter_TestInfo_ptr_ptr,
) -> pair_502c {
    while !op_eq___wrap_iter_TestInfo_ptr_ptr_ref(__first1, __last1) {
        _IterOps__ClassicAlgPolicy::iter_swap_548e(__first1, __first2);
        __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __first1);
        __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __first2);
    }
    pair_502c::new_f82d(__first1, __first2)
}
