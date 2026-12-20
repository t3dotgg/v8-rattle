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
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__vector::vector::vector_MemoryRange;
use crate::src::copies::lib::__algorithm::copy::{copy_14cb, copy_MemoryRange_ptr_33fe};
use crate::src::execution::isolate::Isolate_AddCodeMemoryRange_Lambda;

#[inline]
pub unsafe fn __merge_Lambda_ref_f7d0(
    mut __first1: __wrap_iter<*mut MemoryRange>,
    __last1: __wrap_iter<*mut MemoryRange>,
    mut __first2: *mut MemoryRange,
    __last2: *mut MemoryRange,
    mut __result: back_insert_iterator<vector_MemoryRange>,
    __comp: *mut Isolate_AddCodeMemoryRange_Lambda,
) -> back_insert_iterator<vector_MemoryRange> {
    while !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first1, __last1) {
        if __first2 == __last2 {
            return copy_14cb(__first1, __last1, __result);
        }
        if Isolate_AddCodeMemoryRange_Lambda::call(__comp, *__first2, *__first1.op_deref()) {
            back_insert_iterator::<vector_MemoryRange>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_MemoryRange>::op_deref(&raw mut __result),
                *__first2,
            );
            __first2 = __first2.add(1);
        } else {
            back_insert_iterator::<vector_MemoryRange>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_MemoryRange>::op_deref(&raw mut __result),
                *__first1.op_deref(),
            );
            __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut __first1);
        }
    }
    copy_MemoryRange_ptr_33fe(__first2, __last2, __result)
}

#[inline]
pub unsafe fn merge_9893(
    __first1: __wrap_iter<*mut MemoryRange>,
    __last1: __wrap_iter<*mut MemoryRange>,
    __first2: *mut MemoryRange,
    __last2: *mut MemoryRange,
    __result: back_insert_iterator<vector_MemoryRange>,
    mut __comp: Isolate_AddCodeMemoryRange_Lambda,
) -> back_insert_iterator<vector_MemoryRange> {
    __merge_Lambda_ref_f7d0(__first1, __last1, __first2, __last2, __result, &raw mut __comp)
}
