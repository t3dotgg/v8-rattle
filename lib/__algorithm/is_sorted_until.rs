//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/is_sorted_until.h

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::test_::unittests::codegen::code_pages_unittest::CodePagesTest_Sorted_Test_TestBody_Lambda;

#[inline]
pub unsafe fn __is_sorted_until_Lambda_ref_9abf(
    mut __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    __comp: *mut CodePagesTest_Sorted_Test_TestBody_Lambda,
) -> __wrap_iter<*mut MemoryRange> {
    if !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 =
                __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut MemoryRange>;
            __Cr_op_eq_T_T_bc68b::<MemoryRange>(*p_1, __last)
        } {
            if CodePagesTest_Sorted_Test_TestBody_Lambda::call(__comp, *i.op_deref(), *__first.op_deref()) {
                return i;
            }
            __first = i;
        }
    }
    __last
}
