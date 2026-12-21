// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/regex

use crate::lib::regex::{cmatch, match_flag_type, regex};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn regex_search(__s: Ptr<string>, __e: Ptr<regex>, __flags: match_flag_type) -> bool {
    rt::scoped!(cmatch, mc = cmatch::new());
    __e.__search(__s.data(), __s.data().add(__s.size()), mc.p(), __flags)
}
