// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string_view

use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

impl string_view {
    #[inline]
    pub unsafe fn copy(self, __s: Ptr<i8>, __n: usize, __pos: usize) -> usize {
        if __pos > self.size() {
            __throw_out_of_range_2(c"string_view::copy".p());
        }
        let rlen = __n.min(self.size().wrapping_sub(__pos));
        CharTraitsI8::copy_2(__s, self.data().add(__pos), rlen);
        rlen
    }
}
