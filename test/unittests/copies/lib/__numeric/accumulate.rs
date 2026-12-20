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

use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Block_ptr, op_eq___wrap_iter_const_Block_ptr_ref,
};
use crate::test_::unittests::heap::cppgc::free_list_unittest::FreeListTest_Add_Test_TestBody_Lambda;
use crate::test_::unittests::heap::cppgc::heap_unittest::GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_159;

#[inline]
pub unsafe fn accumulate_const_usize_ptr_u32_Lambda(
    mut __first: *const usize,
    __last: *const usize,
    mut __init: u32,
    __binary_op: GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_159,
) -> u32 {
    while __first != __last {
        __init = GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_159::call(
            &raw const __binary_op,
            __init as usize,
            *__first,
        ) as u32;
        __first = __first.add(1);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_12ac(
    mut __first: __wrap_iter_const_Block_ptr,
    __last: __wrap_iter_const_Block_ptr,
    mut __init: u32,
    __binary_op: FreeListTest_Add_Test_TestBody_Lambda,
) -> u32 {
    while !op_eq___wrap_iter_const_Block_ptr_ref(__first, __last) {
        __init =
            FreeListTest_Add_Test_TestBody_Lambda::call(&raw const __binary_op, __init as usize, __first.op_deref())
                as u32;
        __wrap_iter_const_Block_ptr::op_inc(&raw mut __first);
    }
    __init
}
