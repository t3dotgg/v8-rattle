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

use crate::imports::istringstream_VTT;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::sstream::stringbuf;
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::src::copies::lib::sstream::istringstream;
use rt::offset_of;

impl istringstream {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_u32_f03a5(this: *mut Self, __s: *mut basic_string<i8>, __wch: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::__Cr_ctor_base_string_ref_u32_ff967(this, istringstream_VTT.p() as *const *const rt::Table, __s, __wch);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_base_string_ref_u32_ff967(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *mut basic_string<i8>,
        __wch: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        istream::ctor_base(this as *mut istream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        stringbuf::__Cr_ctor_string_ref_u32_2a4f2(&raw mut (*this).__sb_, __s, __wch | ios_base::in_);
    }
}
