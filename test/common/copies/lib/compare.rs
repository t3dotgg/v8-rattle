//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::compare::{Closure, strong_ordering};
use rt::{Place as _, Ptr, Text as _};

impl Closure {
    #[inline]
    pub unsafe fn call_u16(&self, __t: u16, __u: u16) -> strong_ordering {
        if __t < __u {
            strong_ordering::LESS
        } else if __t > __u {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }
}
