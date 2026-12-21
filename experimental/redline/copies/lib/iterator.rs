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

use crate::lib::deque::{__deque_iterator, sub};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne_const_iterator_2, raw_hash_set_const_iterator,
};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __distance(__first: __deque_iterator<string>, __last: __deque_iterator<string>) -> isize {
    sub::<_, 21>(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_iterator(
    __first: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
    __last: raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
) -> isize {
    let mut r: isize = 0;
    while ne_const_iterator_2(__first.p(), __last.p()) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}
