//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__exception/exception_ptr.h

use crate::imports::std__dtor_4e3d4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exception_ptr {
    pub __ptr_: *mut rt::c_void,
}

impl rt::Destroy for exception_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut exception_ptr) { std__dtor_4e3d4(this) }
}

impl exception_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr_: std::ptr::null_mut::<rt::c_void>() } }

    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<rt::c_void>() } }
}

#[inline]
pub unsafe fn op_eq(__x: *const exception_ptr, __y: *const exception_ptr) -> bool { (*__x).__ptr_ == (*__y).__ptr_ }

#[inline]
pub unsafe fn op_ne(__x: *const exception_ptr, __y: *const exception_ptr) -> bool { !op_eq(__x, __y) }
