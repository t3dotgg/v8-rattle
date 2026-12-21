// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/accumulate.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn accumulate_usize(
    mut __first: Ptr<usize>,
    __last: Ptr<usize>,
    mut __init: u32,
    __binary_op: impl Fn(usize, usize) -> usize + Copy,
) -> u32 {
    while __first != __last {
        __init = __binary_op(__init as usize, *__first) as u32;
        __first = __first.add(1);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_block(
    __first: __wrap_iter<Ptr<Block>>,
    __last: __wrap_iter<Ptr<Block>>,
    mut __init: u32,
    __binary_op: impl Fn(usize, Ptr<Block>) -> usize + Copy,
) -> u32 {
    while !eq_wrap_iter(__first, __last) {
        __init = __binary_op(__init as usize, __first.deref()) as u32;
        __first.inc();
    }
    __init
}
