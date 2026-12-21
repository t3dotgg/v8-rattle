// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/size.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::array::{array_0, array_0_3};
use crate::lib::bit_reference::{__bit_iterator, sub};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin, end, input_iterator_tag};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotSourceScopeData;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn begin_u8(__c: array_0<u8, 1>) -> __wrap_iter<Ptr<u8>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_string(__c: Ptr<string>) -> __wrap_iter<Ptr<i8>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_string_view(__c: string_view) -> __wrap_iter<Ptr<i8>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end_u8(__c: array_0<u8, 1>) -> __wrap_iter<Ptr<u8>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_string(__c: Ptr<string>) -> __wrap_iter<Ptr<i8>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_string_view(__c: string_view) -> __wrap_iter<Ptr<i8>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn cbegin(__c: Ptr<[usize; 5]>) -> Ptr<usize> { begin(__c) }

#[inline]
pub unsafe fn cend(__c: Ptr<[usize; 5]>) -> Ptr<usize> { end(__c) }

#[inline]
pub unsafe fn __advance(
    __i: Ptr<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>,
    mut __n: isize,
    p3: input_iterator_tag,
) {
    while __n > 0 {
        __i.inc();
        __n -= 1;
    }
}

#[inline]
pub unsafe fn advance(__i: Ptr<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>, __orig_n: i32) {
    let n = __orig_n as isize;
    rt::check!(n >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr() as *mut i8));
    __advance(__i, n, input_iterator_tag { _empty: 0 });
}

#[inline]
pub unsafe fn data(__c: Ptr<array_0_3<NonTrivial, 8>>) -> Ptr<NonTrivial> { __c.data() }

#[inline]
pub unsafe fn __distance(__first: __bit_iterator<VectorBool, true>, __last: __bit_iterator<VectorBool, true>) -> isize {
    sub(__last, __first)
}

#[inline]
pub unsafe fn __distance_sparse_bit_vector_iterator(
    __first: SparseBitVectorIterator,
    __last: SparseBitVectorIterator,
) -> isize {
    let mut r: isize = 0;
    while __first.ne(__last) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn size_i32(__c: array_0_3<NonTrivial, 8>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_snapshot_source_scope_data(__c: initializer_list<Ptr<SnapshotSourceScopeData>>) -> usize {
    __c.size()
}
