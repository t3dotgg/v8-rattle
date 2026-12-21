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

use crate::lib::iterator::distance;
use crate::lib::regex::{NO_UPDATE_POS, bitand_match_flag_type, cmatch, match_flag_type, regex, smatch, ssub_match};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

impl ssub_match {
    #[inline]
    pub unsafe fn length(&self) -> isize { if self.matched { distance(self.first, self.second) } else { 0 } }

    #[inline]
    pub unsafe fn to_string_type(&self, ret: Ptr<string>) { self.str(ret); }
}

#[inline]
pub unsafe fn regex_search(__s: Ptr<string>, __m: Ptr<smatch>, __e: Ptr<regex>, __flags: match_flag_type) -> bool {
    rt::scoped!(cmatch, mc = cmatch::new());
    let r = __e.__search(__s.data(), __s.data().add(__s.size()), mc.p(), __flags);
    __m.__assign(__s.begin(), __s.end(), mc.p(), bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0);
    r
}
