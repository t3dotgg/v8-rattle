// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::array::{Array0, Array0_3};
use crate::lib::bit_reference::{__bit_iterator, sub};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    __advance, __wrap_iter, back_insert_iterator, begin_const, end_const, input_iterator_tag, reverse_iterator,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringMatcherAllocator;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotSourceScopeData;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;

#[inline]
pub unsafe fn begin_u8(__c: Array0<u8, 1>) -> __wrap_iter<*const u8> {
    // --------
    __c.begin_const()
}

#[inline]
pub unsafe fn begin_string_view(__c: basic_string_view<i8, CharTraitsI8>) -> __wrap_iter<*const i8> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end_u8(__c: Array0<u8, 1>) -> __wrap_iter<*const u8> {
    // --------
    __c.end_const()
}

#[inline]
pub unsafe fn end_string_view(__c: basic_string_view<i8, CharTraitsI8>) -> __wrap_iter<*const i8> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn cbegin(__c: *const [usize; 5]) -> *const usize { begin_const::<usize, 5>(__c) }

#[inline]
pub unsafe fn cend(__c: *const [usize; 5]) -> *const usize { end_const::<usize, 5>(__c) }

#[inline]
pub unsafe fn advance(__i: *mut ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, __orig_n: i32) {
    let n = __orig_n as isize;
    rt::check!(n >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance::<ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>>(__i, n, input_iterator_tag { _empty: 0 });
}

impl back_insert_iterator<VectorStringMatcherAllocator> {
    #[inline]
    pub unsafe fn assign_move_string_matcher_vector(this: *mut Self, __value: *mut MatcherString) -> *mut Self {
        VectorStringMatcherAllocator::push_back_move_string_matcher((*this).container, __value);
        this
    }
}

#[inline]
pub unsafe fn __distance(
    __first: __bit_iterator<VectorBoolAllocator, true>,
    __last: __bit_iterator<VectorBoolAllocator, true>,
) -> isize {
    sub::<VectorBoolAllocator>(__last, __first)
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

#[inline]
pub unsafe fn size_i32(__c: Array0_3<NonTrivial, 8>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_snapshot_source_scope_data(__c: initializer_list<*const SnapshotSourceScopeData>) -> usize {
    __c.size()
}
