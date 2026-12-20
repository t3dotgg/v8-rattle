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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__split_buffer::__Cr___split_buffer_pointer_layout_dd893;
use crate::lib::deque::__Cr_deque_04573;
use crate::src::d8::async_hooks_wrapper::AsyncContext;

impl __Cr_deque_04573<AsyncContext> {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const AsyncContext {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1589: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut AsyncContext>::begin_const(&raw const (*this).__map_.base)
            .add(p / 32))
        .add(p % 32)
    }
}
