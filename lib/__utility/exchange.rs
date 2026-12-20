//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

#[inline(always)]
pub unsafe fn __exchange_isize_i32(__obj: *mut isize, __new_value: i32) -> isize {
    let old_value = *__obj;
    *__obj = __new_value as isize;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_usize_ptr_mutrtcvoid(__obj: *mut *mut usize, __new_value: *mut *mut rt::c_void) -> *mut usize {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<usize>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_usize_i32(__obj: *mut usize, __new_value: i32) -> usize {
    let old_value = *__obj;
    *__obj = __new_value as usize;
    old_value
}

#[inline]
pub unsafe fn exchange_isize_i32(__obj: *mut isize, __new_value: i32) -> isize {
    __exchange_isize_i32(__obj, __new_value)
}
