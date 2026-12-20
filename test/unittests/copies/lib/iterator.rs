// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::bit_reference::{__bit_iterator, sub};
use crate::lib::iterator::{__advance, begin_const, end_const, input_iterator_tag, reverse_iterator};
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;

#[inline]
pub unsafe fn cbegin(__c: *const [usize; 5]) -> *const usize { begin_const(__c) }

#[inline]
pub unsafe fn cend(__c: *const [usize; 5]) -> *const usize { end_const(__c) }

#[inline]
pub unsafe fn advance(__i: *mut ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, __orig_n: i32) {
    let n = __orig_n as isize;
    rt::check!(n >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance(__i, n, input_iterator_tag { _empty: 0 });
}

#[inline]
pub unsafe fn __distance(__first: __bit_iterator<VectorBool, true>, __last: __bit_iterator<VectorBool, true>) -> isize {
    sub(__last, __first)
}

#[inline]
pub unsafe fn __distance_sparse_bit_vector_iterator(
    mut __first: SparseBitVectorIterator,
    __last: SparseBitVectorIterator,
) -> isize {
    let mut r: isize = 0;
    while __first.ne(__last) {
        r = r.wrapping_add(1);
        SparseBitVectorIterator::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance(__first: SparseBitVectorIterator, __last: SparseBitVectorIterator) -> isize {
    __distance_sparse_bit_vector_iterator(__first, __last)
}

impl reverse_iterator<*mut NonTrivial> {
    #[inline]
    pub unsafe fn arrow_i32(self) -> *mut NonTrivial {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}
