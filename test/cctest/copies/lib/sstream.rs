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

use crate::copies::lib::istream::basic_istream;
use crate::imports::basic_istringstream_vtt;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::sstream::basic_stringbuf;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::basic_string;
use crate::src::copies::lib::sstream::basic_istringstream;
use rt::offset_of;

impl basic_istringstream {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __s: *mut basic_string<i8>, __wch: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base_move(this, basic_istringstream_vtt.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base_move(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *mut basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_istream::construct_base(
            this as *mut basic_istream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_stringbuf::construct_with_s_move(&raw mut (*this).__sb, __s, __wch | ios_base::IN);
    }
}
