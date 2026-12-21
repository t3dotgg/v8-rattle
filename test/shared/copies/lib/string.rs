// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::lib::iterator::{__wrap_iter, reverse_iterator};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

impl string {
    #[inline]
    pub unsafe fn rbegin_mut(&self) -> reverse_iterator<__wrap_iter<Ptr<i8>>> { reverse_iterator::new(self.end_mut()) }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<__wrap_iter<Ptr<i8>>> { reverse_iterator::new(self.begin_mut()) }
}
