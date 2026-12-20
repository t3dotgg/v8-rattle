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

use crate::lib::__bit_reference::{__bit_iterator, op_sub};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;

#[inline]
pub unsafe fn __distance___bit_iterator_vector_bool_1_0(
    __first: __bit_iterator<vector_bool, true>,
    __last: __bit_iterator<vector_bool, true>,
) -> isize {
    op_sub::<vector_bool>(__last, __first)
}

#[inline]
pub unsafe fn __distance_Iterator__Iterator_(
    mut __first: SparseBitVector_Iterator_,
    __last: SparseBitVector_Iterator_,
) -> isize {
    let mut r: isize = 0;
    while __first.op_ne(__last) {
        r = r.wrapping_add(1);
        SparseBitVector_Iterator_::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance___bit_iterator_vector_bool_1(
    __first: __bit_iterator<vector_bool, true>,
    __last: __bit_iterator<vector_bool, true>,
) -> isize {
    __distance___bit_iterator_vector_bool_1_0(__first, __last)
}

#[inline]
pub unsafe fn distance_Iterator_(__first: SparseBitVector_Iterator_, __last: SparseBitVector_Iterator_) -> isize {
    __distance_Iterator__Iterator_(__first, __last)
}
