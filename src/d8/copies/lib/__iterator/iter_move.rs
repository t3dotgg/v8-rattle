// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iter_move.h

use crate::lib::__iterator::iter_move::__fn;
use crate::src::d8::async_hooks_wrapper::AsyncContext;

impl __fn {
    #[inline]
    pub unsafe fn call_AsyncContext_ptr_ptr_ref(self, __i: *mut *mut AsyncContext) -> *mut *mut AsyncContext { __i }
}
