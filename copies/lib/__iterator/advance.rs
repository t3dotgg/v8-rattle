// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::lib::__iterator::iterator_traits::bidirectional_iterator_tag;
use crate::lib::__tree::__tree_const_iterator_Region_ptr_f53d;
use crate::lib::__utility::convert_to_integral::__Cr___convert_to_integral_isize_0cb1d;

#[inline]
pub unsafe fn __advance_63a7(
    __i: *mut __tree_const_iterator_Region_ptr_f53d,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_Region_ptr_f53d::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_Region_ptr_f53d::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn advance_b54c(__i: *mut __tree_const_iterator_Region_ptr_f53d, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_63a7(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}
