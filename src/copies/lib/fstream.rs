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
use crate::lib::string::string;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl filebuf {
    /// 27.9.1.4 Members:
    #[inline]
    pub unsafe fn is_open(&self) -> bool { !self.__file.is_null() }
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
    pub unsafe fn construct_with_string(&self, __s: Ptr<string>, __mode: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base_with_string(basic_ofstream_vtt.p().cast(), __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_with_string(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<string>, __mode: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.__sb.p().cast());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct();
        if self.__sb.open_string(__s, __mode | ios_base::OUT).is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn is_open(&self) -> bool { self.__sb.is_open() }
}
