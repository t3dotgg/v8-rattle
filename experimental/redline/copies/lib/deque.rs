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

use crate::lib::deque::deque;
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

impl deque<string> {
    pub unsafe fn push_back_copy_string(&self, __v: Ptr<string>) {
        let a = self.__alloc();
        if self.__back_spare::<21>() == 0 {
            self.__add_back_capacity::<21>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<string>>::construct_with_arg::<_, Ptr<string>, _, _, 0, 0, false>(
            *a,
            self.end_mut::<21>().deref(),
            __v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }
}
