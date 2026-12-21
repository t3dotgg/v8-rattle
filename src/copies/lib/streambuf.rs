// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/streambuf

use crate::lib::streambuf::{StreambufVtable, streambuf};
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::{__make_scope_guard, __scope_guard};
use rt::{Place as _, Ptr, Text as _};

impl streambuf {
    /// 27.6.2.2.5 Put area:
    #[inline]
    pub unsafe fn sputc(&self, __c: i8) -> i32 {
        rt::local!(__scope_guard<SputcClosure>, mut guard = __make_scope_guard::<SputcClosure>(SputcClosure { this_: self.p() }));
        if self.pptr() == self.epptr() {
            return ((*self.p().cast::<Ptr<StreambufVtable>>()).overflow)(
                self.p().raw(),
                CharTraitsI8::to_int_type_2(__c),
            );
        }
        *self.pptr().m() = __c;
        self.pbump(1);
        CharTraitsI8::to_int_type_2(__c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SputcClosure {
    pub this_: Ptr<streambuf>,
}
