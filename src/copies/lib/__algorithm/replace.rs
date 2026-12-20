//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/replace.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167, op_eq___wrap_iter_BasicBlock_ptr_ptr_ref, op_eq___wrap_iter_i8_ptr_ref,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;

#[inline]
pub unsafe fn replace___wrap_iter_i8_ptr_i8(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __old_value: *const i8,
    __new_value: *const i8,
) {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        if *__first.__Cr_op_deref_const_31ed8() == *__old_value {
            *__first.__Cr_op_deref_const_31ed8() = *__new_value;
        }
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
    }
}

#[inline]
pub unsafe fn replace_ba9c(
    mut __first: __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167,
    __last: __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167,
    __old_value: *const *mut BasicBlock,
    __new_value: *const *mut BasicBlock,
) {
    while !op_eq___wrap_iter_BasicBlock_ptr_ptr_ref(__first, __last) {
        if *__first.op_deref() == *__old_value {
            *__first.op_deref() = *__new_value;
        }
        __Cr___wrap_iter_BasicBlock_ptr_ptr_9a167::op_inc(&raw mut __first);
    }
}
