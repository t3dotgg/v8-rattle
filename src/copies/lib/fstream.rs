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
use crate::lib::fstream::{filebuf, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::ostream::ostream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use rt::offset_of;

impl filebuf {
    /// 27.9.1.4 Members:
    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { !(*this).__file.is_null() }
}

// basic_ofstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OfstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut ofstream),
    pub delete: unsafe extern "C" fn(*mut ofstream),
}

impl ofstream {
    /// extension
    #[inline]
    pub unsafe fn construct_with_s_string(this: *mut Self, __s: *const string, __mode: u32) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base_with_s_string(this, basic_ofstream_vtt.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_with_s_string(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const string,
        __mode: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::construct_base_with_sb(this as *mut ostream, vtt.add(1), &raw mut (*this).__sb as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::construct(&raw mut (*this).__sb);
        if filebuf::open_string(&raw mut (*this).__sb, __s, __mode | ios_base::OUT).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { filebuf::is_open(&raw const (*this).__sb) }
}
