// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/fstream

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::ofstream_VTT;
use crate::lib::fstream::{filebuf, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use rt::offset_of;

impl filebuf {
    /// 27.9.1.4 Members:
    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { !(*this).__file_.is_null() }
}

// basic_ofstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ofstream_vtable {
    pub destroy: unsafe extern "C" fn(*mut ofstream),
    pub delete: unsafe extern "C" fn(*mut ofstream),
}

impl ofstream {
    /// extension
    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base_string_ref(this, ofstream_VTT.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn ctor_base_string_ref(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __mode: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::ctor(&raw mut (*this).__sb_);
        if filebuf::open_string_ref(&raw mut (*this).__sb_, __s, __mode | ios_base::out).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { filebuf::is_open(&raw const (*this).__sb_) }
}
