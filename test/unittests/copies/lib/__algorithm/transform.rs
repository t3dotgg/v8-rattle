//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::test_::unittests::heap::cppgc::heap_unittest::GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_154;

#[inline]
pub unsafe fn transform_const_usize_ptr_usize_ptr_Lambda(
    mut __first: *const usize,
    __last: *const usize,
    mut __result: *mut usize,
    __op: GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_154,
) -> *mut usize {
    while __first != __last {
        *__result = GCHeapTest_ObjectPayloadSize_Test_TestBody_Lambda_154::call(&raw const __op, *__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}
