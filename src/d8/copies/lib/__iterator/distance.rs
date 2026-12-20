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

use crate::src::d8::copies::lib::__iterator::move_iterator::{move_iterator_AsyncContext_ptr_ptr, op_sub_b702};
use crate::src::d8::copies::lib::unordered_map::{__hash_map_iterator_a77a, op_eq};

#[inline]
pub unsafe fn __distance_cf23(
    __first: move_iterator_AsyncContext_ptr_ptr,
    __last: move_iterator_AsyncContext_ptr_ptr,
) -> isize {
    op_sub_b702(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_fa92(mut __first: __hash_map_iterator_a77a, __last: __hash_map_iterator_a77a) -> isize {
    let mut r: isize = 0;
    while !op_eq(__first, __last) {
        r = r.wrapping_add(1);
        __hash_map_iterator_a77a::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_81b2(__first: __hash_map_iterator_a77a, __last: __hash_map_iterator_a77a) -> isize {
    __distance_fa92(__first, __last)
}

#[inline]
pub unsafe fn distance_c5b8(
    __first: move_iterator_AsyncContext_ptr_ptr,
    __last: move_iterator_AsyncContext_ptr_ptr,
) -> isize {
    __distance_cf23(__first, __last)
}
