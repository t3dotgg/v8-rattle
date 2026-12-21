// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::functional::not_equal_to;
use crate::lib::string::{eq, string};
use rt::{Place as _, Ptr, Text as _};

impl not_equal_to {
    #[inline]
    pub unsafe fn call_i32(self, __t: i32, __u: i32) -> bool { __t != __u }

    #[inline]
    pub unsafe fn call_string(self, __t: Ptr<string>, __u: Ptr<string>) -> bool { !eq(__t, __u) }
}
