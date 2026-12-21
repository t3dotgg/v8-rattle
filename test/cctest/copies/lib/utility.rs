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
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
use rt::{Place as _, Ptr, Text as _};

impl pair<string, SymbolInfo> {
    #[inline]
    pub unsafe fn destroy_symbol_info(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<Ptr<rt::c_void>, CodeEventEntry> {
    #[inline]
    pub unsafe fn from_pair(__p: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>) -> Self {
        Self { first: __p.first, second: CodeEventEntry::new_move(__p.second.p()) }
    }
}

impl rt::Destroy for pair<Ptr<rt::c_void>, CodeEventEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Ptr<rt::c_void>, CodeEventEntry>) {
        pair::<Ptr<rt::c_void>, CodeEventEntry>::destroy(&*this)
    }
}
