// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::set::SetStringVoid;
use crate::lib::string_view::string_view;
use crate::lib::utility::PairStringTreeConstIterator;
use rt::{Place as _, Ptr, Text as _};

impl SetStringVoid {
    // modifiers:

    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<string_view>) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair(self.__tree.__emplace_unique_string_basic_string(__args))
    }
}
