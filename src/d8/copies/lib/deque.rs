// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort;
use crate::lib::deque::deque;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use rt::{Place as _, Ptr, Text as _};

impl deque<AsyncContext> {
    #[inline]
    pub unsafe fn back(&self) -> Ptr<AsyncContext> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1589: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.size().wrapping_add(self.__start).wrapping_sub(1);
        (*self.__map.begin().add(p / 32)).add(p % 32)
    }
}
