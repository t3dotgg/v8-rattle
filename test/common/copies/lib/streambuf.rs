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
    /// 27.6.2.2.4 Putback:
    #[inline]
    pub unsafe fn sputbackc(this: *mut Self, __c: i8) -> i32 {
        let mut guard = rt::room!(__scope_guard<streambuf_sputbackc_Lambda>);
        __make_scope_guard::<streambuf_sputbackc_Lambda>(&raw mut guard, streambuf_sputbackc_Lambda { this_: this });
        if Self::eback(this) == Self::gptr(this) || !char_traits_i8::__Cr_eq_i8_i8_c43fb(__c, *Self::gptr(this).sub(1))
        {
            return ((**(this as *const *const streambuf_vtable)).pbackfail)(
                this,
                char_traits_i8::__Cr_to_int_type_i8_ce7f6(__c),
            );
        }
        Self::gbump(this, -1);
        char_traits_i8::__Cr_to_int_type_i8_ce7f6(*Self::gptr(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_sputbackc_Lambda {
    pub this_: *mut streambuf,
}
