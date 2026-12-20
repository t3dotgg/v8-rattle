//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/merge.h

use crate::include::v8_unwinder::MemoryRange;
use crate::src::copies::lib::__algorithm::copy::{copy_14cb, copy_MemoryRange_ptr_33fe};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_MemoryRange;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_MemoryRange_ptr, op_eq___wrap_iter_MemoryRange_ptr_ref};
use crate::src::execution::isolate::Isolate_AddCodeMemoryRange_Lambda;

#[inline]
pub unsafe fn __merge_Lambda_ref_fd2f(
    mut __first1: __wrap_iter_MemoryRange_ptr,
    __last1: __wrap_iter_MemoryRange_ptr,
    mut __first2: *mut MemoryRange,
    __last2: *mut MemoryRange,
    mut __result: back_insert_iterator_vector_MemoryRange,
    __comp: *mut Isolate_AddCodeMemoryRange_Lambda,
) -> back_insert_iterator_vector_MemoryRange {
    while !op_eq___wrap_iter_MemoryRange_ptr_ref(__first1, __last1) {
        if __first2 == __last2 {
            return copy_14cb(__first1, __last1, __result);
        }
        if Isolate_AddCodeMemoryRange_Lambda::call(__comp, *__first2, *__first1.op_deref()) {
            back_insert_iterator_vector_MemoryRange::op_assign(
                back_insert_iterator_vector_MemoryRange::op_deref(&raw mut __result),
                __first2,
            );
            __first2 = __first2.add(1);
        } else {
            back_insert_iterator_vector_MemoryRange::op_assign(
                back_insert_iterator_vector_MemoryRange::op_deref(&raw mut __result),
                __first1.op_deref(),
            );
            __wrap_iter_MemoryRange_ptr::op_inc(&raw mut __first1);
        }
    }
    copy_MemoryRange_ptr_33fe(__first2, __last2, __result)
}

#[inline]
pub unsafe fn merge_e808(
    __first1: __wrap_iter_MemoryRange_ptr,
    __last1: __wrap_iter_MemoryRange_ptr,
    __first2: *mut MemoryRange,
    __last2: *mut MemoryRange,
    __result: back_insert_iterator_vector_MemoryRange,
    mut __comp: Isolate_AddCodeMemoryRange_Lambda,
) -> back_insert_iterator_vector_MemoryRange {
    __merge_Lambda_ref_fd2f(__first1, __last1, __first2, __last2, __result, &raw mut __comp)
}
