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

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::test_::unittests::heap::cppgc::free_list_unittest::{Block, FreeListTestAddTestTestBodyClosure};
use crate::test_::unittests::heap::cppgc::heap_unittest::GCHeapTestObjectPayloadSizeTestTestBodyClosure_2;

#[inline]
pub unsafe fn accumulate_usize(
    mut __first: *const usize,
    __last: *const usize,
    mut __init: u32,
    __binary_op: GCHeapTestObjectPayloadSizeTestTestBodyClosure_2,
) -> u32 {
    while __first != __last {
        __init =
            GCHeapTestObjectPayloadSizeTestTestBodyClosure_2::call(&raw const __binary_op, __init as usize, *__first)
                as u32;
        __first = __first.add(1);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_block(
    mut __first: __wrap_iter<*const Block>,
    __last: __wrap_iter<*const Block>,
    mut __init: u32,
    __binary_op: FreeListTestAddTestTestBodyClosure,
) -> u32 {
    while !eq_wrap_iter_wrap_iter::<Block>(__first, __last) {
        __init =
            FreeListTestAddTestTestBodyClosure::call(&raw const __binary_op, __init as usize, __first.deref()) as u32;
        __wrap_iter::<*const Block>::inc(&raw mut __first);
    }
    __init
}
