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

use crate::imports::basic_ofstream_vtt;
use crate::lib::fstream::{basic_filebuf, basic_ofstream};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::ostream::basic_ostream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::basic_string;
use rt::offset_of;

impl basic_filebuf {
    /// 27.9.1.4 Members:
    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { !(*this).__file.is_null() }
}

// basic_ofstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicOfstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut basic_ofstream),
    pub delete: unsafe extern "C" fn(*mut basic_ofstream),
}

impl basic_ofstream {
    /// extension
    #[inline]
    pub unsafe fn construct_with_s_string(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base_with_s_string(this, basic_ofstream_vtt.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_with_s_string(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __mode: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::construct(&raw mut (*this).__sb);
        if basic_filebuf::open_string(&raw mut (*this).__sb, __s, __mode | ios_base::OUT).is_null() {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { basic_filebuf::is_open(&raw const (*this).__sb) }
}
