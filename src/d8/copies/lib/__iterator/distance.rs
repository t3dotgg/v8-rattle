// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__hash_table::__hash_iterator_9f7a;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator};
use crate::src::d8::d8::Counter;

#[inline]
pub unsafe fn __distance_fa92(
    mut __first: __hash_map_iterator<__hash_iterator_9f7a>,
    __last: __hash_map_iterator<__hash_iterator_9f7a>,
) -> isize {
    let mut r: isize = 0;
    while !__Cr_op_eq_T_T_95895::<basic_string<i8>, *mut Counter>(__first, __last) {
        r = r.wrapping_add(1);
        __hash_map_iterator::<__hash_iterator_9f7a>::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_81b2(
    __first: __hash_map_iterator<__hash_iterator_9f7a>,
    __last: __hash_map_iterator<__hash_iterator_9f7a>,
) -> isize {
    __distance_fa92(__first, __last)
}
