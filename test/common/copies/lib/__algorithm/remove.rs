//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove.h

use crate::include::v8_local_handle::Local_Context;
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::test_::common::copies::lib::__algorithm::find::find_6101;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Global_Context_ptr, op_eq___wrap_iter_Global_Context_ptr_ref,
};

#[inline]
pub unsafe fn remove_3722(
    mut __first: __wrap_iter_Global_Context_ptr,
    __last: __wrap_iter_Global_Context_ptr,
    __value: *const Local_Context,
) -> __wrap_iter_Global_Context_ptr {
    __first = find_6101(__first, __last, __value);
    if !op_eq___wrap_iter_Global_Context_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_Global_Context_ptr::op_inc(&raw mut i) as *const __wrap_iter_Global_Context_ptr;
            op_eq___wrap_iter_Global_Context_ptr_ref(*p_1, __last)
        } {
            if !PersistentBase_Context::op_eq_Context(i.op_deref() as *const PersistentBase_Context, __value) {
                Global_Context::op_assign_Context(__first.op_deref(), i.op_deref());
                __wrap_iter_Global_Context_ptr::op_inc(&raw mut __first);
            }
        }
    }
    __first
}
