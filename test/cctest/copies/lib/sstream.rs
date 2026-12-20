// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/sstream

use crate::copies::lib::istream::istream;
use crate::imports::basic_istringstream_vtt;
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::stringbuf;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::src::copies::lib::sstream::istringstream;
use rt::offset_of;

impl istringstream {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __s: *mut string, __wch: u32) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base(this, basic_istringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, __s: *mut string, __wch: u32) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        istream::construct_base(this as *mut istream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::construct_with_value(&raw mut (*this).__sb, __s, __wch | ios_base::IN);
    }
}
