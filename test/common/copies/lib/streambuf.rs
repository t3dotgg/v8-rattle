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
    /// 27.6.2.2.4 Putback:
    #[inline]
    pub unsafe fn sputbackc(this: *mut Self, __c: i8) -> i32 {
        let mut guard = rt::room!(__scope_guard<SputbackcClosure>);
        __make_scope_guard::<SputbackcClosure>(&raw mut guard, SputbackcClosure { this_: this });
        if Self::eback(this) == Self::gptr(this) || !CharTraitsI8::eq_2(__c, *Self::gptr(this).sub(1)) {
            return ((**(this as *const *const BasicStreambufVtable)).pbackfail)(
                this,
                CharTraitsI8::to_int_type_2(__c),
            );
        }
        Self::gbump(this, -1);
        CharTraitsI8::to_int_type_2(*Self::gptr(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SputbackcClosure {
    pub this_: *mut basic_streambuf,
}
