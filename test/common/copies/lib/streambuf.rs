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
    /// 27.6.2.2.4 Putback:
    #[inline]
    pub unsafe fn sputbackc(&self, __c: i8) -> i32 {
        rt::local!(__scope_guard<SputbackcClosure>, mut guard = __make_scope_guard::<SputbackcClosure>(SputbackcClosure { this_: self.p() }));
        if self.eback() == self.gptr() || !CharTraitsI8::eq_2(__c, *self.gptr().sub(1)) {
            return ((*self.p().cast::<Ptr<StreambufVtable>>()).pbackfail)(
                self.p().raw(),
                CharTraitsI8::to_int_type_2(__c),
            );
        }
        self.gbump(-1);
        CharTraitsI8::to_int_type_2(*self.gptr())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SputbackcClosure {
    pub this_: Ptr<streambuf>,
}
