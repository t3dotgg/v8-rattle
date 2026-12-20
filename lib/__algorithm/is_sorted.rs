//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/is_sorted.h

use crate::lib::__algorithm::is_sorted_until::__is_sorted_until_Lambda_ref_9abf;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_MemoryRange_ptr, op_eq___wrap_iter_MemoryRange_ptr_ref};
use crate::test_::unittests::codegen::code_pages_unittest::CodePagesTest_Sorted_Test_TestBody_Lambda;

#[inline]
pub unsafe fn is_sorted_9952(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    mut __comp: CodePagesTest_Sorted_Test_TestBody_Lambda,
) -> bool {
    op_eq___wrap_iter_MemoryRange_ptr_ref(__is_sorted_until_Lambda_ref_9abf(__first, __last, &raw mut __comp), __last)
}
