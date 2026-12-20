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
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};
use crate::src::copies::lib::__utility::pair::pair_f3c4;

#[inline]
pub unsafe fn __swap_ranges_2d7d(
    mut __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    mut __first2: __wrap_iter_u32_ptr,
) -> pair_f3c4 {
    while !op_eq___wrap_iter_u32_ptr_ref(__first1, __last1) {
        _IterOps__ClassicAlgPolicy::iter_swap_4b3b(__first1, __first2);
        __wrap_iter_u32_ptr::op_inc(&raw mut __first1);
        __wrap_iter_u32_ptr::op_inc(&raw mut __first2);
    }
    pair_f3c4::new_3898(__first1, __first2)
}
