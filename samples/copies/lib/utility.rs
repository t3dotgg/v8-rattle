//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::string;
use crate::lib::utility::pair;
use rt::{Place as _, Ptr, Text as _};

impl pair<string, string> {
    #[inline]
    pub unsafe fn from_pair_copy(__p: Ptr<pair<string, string>>) -> Self {
        Self { first: string::new_copy(__p.first.p()), second: string::new_copy(__p.second.p()) }
    }
}
