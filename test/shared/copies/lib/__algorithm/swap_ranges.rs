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
use crate::src::copies::lib::__utility::pair::pair_i8_ptr_i8_ptr;

#[inline]
pub unsafe fn __swap_ranges_d508(mut __first1: *mut i8, __last1: *mut i8, mut __first2: *mut i8) -> pair_i8_ptr_i8_ptr {
    while __first1 != __last1 {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_137_f917a(
            __first1, __first2,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair_i8_ptr_i8_ptr::new_i8_ptr_i8_ptr_0(__first1, __first2)
}
