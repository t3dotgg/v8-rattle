//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__exception/exception.h

use crate::imports::{exception_VTABLE, std__dtor_3cda0};

// On all other platforms, we define our own std::exception and std::bad_exception types
// regardless of whether exceptions are turned on as a language feature.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct exception {
    pub vptr: *const rt::Table,
}

impl rt::Destroy for exception {
    #[inline(always)]
    unsafe fn destroy(this: *mut exception) { std__dtor_3cda0(this) }
}

impl exception {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: (exception_VTABLE.p() as *const usize).add(2) as *const rt::Table } }
}
