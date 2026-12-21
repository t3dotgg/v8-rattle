// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/ios

use crate::imports::{__call_callbacks, basic_ios_vtable, copyfmt};
use crate::lib::ios::{ios, ios_base};
use crate::lib::streambuf::streambuf;
use rt::{Place as _, Ptr, Text as _};

impl ios {
    #[inline]
    pub unsafe fn not(&self) -> bool { self.fail() }

    #[inline]
    pub unsafe fn eof(&self) -> bool { ios_base::eof(self) }

    #[inline]
    pub unsafe fn exceptions_with_iostate(&self, __iostate: u32) { ios_base::exceptions_with_iostate(self, __iostate); }

    /// 27.5.4.1 Constructor/destructor:
    #[inline]
    pub unsafe fn construct_with_sb(&self, __sb: Ptr<streambuf>) {
        ios_base::construct(self);
        self.m().vptr = basic_ios_vtable.p().cast::<usize>().add(2).cast();
        self.init(__sb);
    }

    #[inline]
    pub unsafe fn rdbuf_with_sb(&self, __sb: Ptr<streambuf>) -> Ptr<streambuf> {
        let r = self.rdbuf();
        ios_base::rdbuf_with_sb(self, __sb.cast());
        r
    }

    pub unsafe fn copyfmt(&self, __rhs: Ptr<Self>) -> Ptr<Self> {
        if self.p() != __rhs {
            __call_callbacks(self.p().raw() as *mut ios_base, ios_base::ERASE_EVENT);
            copyfmt(self.p().raw() as *mut ios_base, __rhs.raw() as *const ios_base);
            self.m().__tie = __rhs.__tie;
            self.m().__fill = __rhs.__fill;
            __call_callbacks(self.p().raw() as *mut ios_base, ios_base::COPYFMT_EVENT);
            self.exceptions_with_iostate(__rhs.exceptions());
        }
        self.p()
    }
}
