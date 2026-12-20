// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::lib::__functional::identity::__identity;
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

impl __identity {
    #[inline]
    pub unsafe fn call_SymbolVectorElem_ref(
        self,
        __t: *mut RegexParser_SymbolVectorElem,
    ) -> *mut RegexParser_SymbolVectorElem {
        __t
    }
}
