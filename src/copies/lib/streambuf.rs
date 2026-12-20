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

use crate::lib::streambuf::{BasicStreambufVtable, basic_streambuf};
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::{__make_scope_guard, __scope_guard};

impl basic_streambuf {
    /// 27.6.2.2.5 Put area:
    #[inline]
    pub unsafe fn sputc(this: *mut Self, __c: i8) -> i32 {
        let mut guard = rt::room!(__scope_guard<SputcClosure>);
        __make_scope_guard::<SputcClosure>(&raw mut guard, SputcClosure { this_: this });
        if Self::pptr(this) == Self::epptr(this) {
            return ((**(this as *const *const BasicStreambufVtable)).overflow)(this, CharTraitsI8::to_int_type_2(__c));
        }
        *Self::pptr(this) = __c;
        Self::pbump(this, 1);
        CharTraitsI8::to_int_type_2(__c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SputcClosure {
    pub this_: *mut basic_streambuf,
}
