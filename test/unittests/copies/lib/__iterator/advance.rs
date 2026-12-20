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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::iterator_traits::input_iterator_tag;
use crate::src::base::threaded_list::ThreadedListBase_Iterator_;
use crate::test_::unittests::base::threaded_list_unittest::{ThreadedListTestNode, ThreadedListTestNode_OtherTraits};

#[inline]
pub unsafe fn __advance_Iterator_(
    __i: *mut ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    mut __n: isize,
    p3: input_iterator_tag,
) {
    while __n > 0 {
        ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(__i);
        __n = __n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn advance_Iterator__i32_i32_0(
    __i: *mut ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    __orig_n: i32,
) {
    let n = __orig_n as isize;
    rt::check!(n >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance_Iterator_(__i, n, input_iterator_tag { _empty: 0 });
}
