//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__exception/exception.h, third_party/libc++/src/include/__exception/exception_ptr.h

use crate::imports::{dispose_36, exception_vtable};
#[cfg(feature = "unittests")]
use crate::imports::dispose_37;

// On all other platforms, we define our own std::exception and std::bad_exception types
// regardless of whether exceptions are turned on as a language feature.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exception {
    pub vptr: *const rt::Table,
}

impl exception {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: (exception_vtable.p() as *const usize).add(2) as *const rt::Table } }
}

impl rt::Destroy for exception {
    #[inline(always)]
    unsafe fn destroy(this: *mut exception) { dispose_36(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exception_ptr {
    pub __ptr: *mut rt::c_void,
}

impl exception_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr: std::ptr::null_mut::<rt::c_void>() } }

    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { __ptr: std::ptr::null_mut::<rt::c_void>() } }
}

#[inline]
pub unsafe fn eq(__x: *const exception_ptr, __y: *const exception_ptr) -> bool { (*__x).__ptr == (*__y).__ptr }

#[inline]
pub unsafe fn ne(__x: *const exception_ptr, __y: *const exception_ptr) -> bool { !eq(__x, __y) }

#[cfg(feature = "unittests")]
impl rt::Destroy for exception_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut exception_ptr) { dispose_37(this) }
}
