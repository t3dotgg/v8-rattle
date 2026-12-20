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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::scope_guard::{__make_scope_guard, __scope_guard};
use crate::lib::streambuf::{streambuf, streambuf_vtable};

impl streambuf {
    /// 27.6.2.2.5 Put area:
    #[inline]
    pub unsafe fn sputc(this: *mut Self, __c: i8) -> i32 {
        let mut guard = rt::room!(__scope_guard<streambuf_sputc_Lambda>);
        __make_scope_guard::<streambuf_sputc_Lambda>(&raw mut guard, streambuf_sputc_Lambda { this_: this });
        if Self::pptr(this) == Self::epptr(this) {
            return ((**(this as *const *const streambuf_vtable)).overflow)(
                this,
                char_traits_i8::__Cr_to_int_type_i8_ce7f6(__c),
            );
        }
        *Self::pptr(this) = __c;
        Self::pbump(this, 1);
        char_traits_i8::__Cr_to_int_type_i8_ce7f6(__c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_sputc_Lambda {
    pub this_: *mut streambuf,
}
